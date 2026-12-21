"use server";

import { revalidatePath } from "next/cache";
import { headers } from "next/headers";
import { redirect } from "next/navigation";
import { eq } from "drizzle-orm";
import { z } from "zod";
import { auth, safeEqual, SIGNUP_SECRET_HEADER } from "@/lib/auth";
import { db } from "@/lib/db";
import { contactMessages } from "@/lib/db/schema";
import { firstIssue, signupSchema } from "@/lib/validation";

export type SignupState = { error: string | null };

/** Every admin action calls this first. The UI is never the security boundary. */
async function requireAdmin(): Promise<void> {
  const session = await auth.api.getSession({ headers: await headers() });
  if (!session?.user) {
    redirect("/admin/login");
  }
}

export async function createAdmin(_prev: SignupState, formData: FormData): Promise<SignupState> {
  const parsed = signupSchema.safeParse({
    secret: String(formData.get("secret") ?? ""),
    name: String(formData.get("name") ?? ""),
    email: String(formData.get("email") ?? ""),
    password: String(formData.get("password") ?? ""),
  });

  if (!parsed.success) {
    return { error: firstIssue(parsed.error) };
  }

  const expected = process.env.ADMIN_SIGNUP_SECRET ?? "";
  if (!expected || !safeEqual(parsed.data.secret, expected)) {
    // Deliberately vague: do not help anyone guess the phrase.
    return { error: "That signup phrase is not valid." };
  }

  try {
    const normalizedEmail = parsed.data.email.trim().toLowerCase();
    const result = await auth.api.signUpEmail({
      body: {
        name: parsed.data.name,
        email: normalizedEmail,
        password: parsed.data.password,
      },
      // The only caller that knows the secret is this server-side action, so
      // the auth hook accepts the sign-up for exactly this request.
      headers: new Headers({ [SIGNUP_SECRET_HEADER]: expected }),
    });

    if (!result?.user) {
      return { error: "Could not create that account. Try a different email address." };
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : "";
    if (/already|exist|duplicate/i.test(message)) {
      return { error: "That email is already registered. Sign in from /admin/login." };
    }
    console.error("admin: account creation failed:", message || "unknown error");
    return { error: "Could not create that account. Please try again." };
  }

  redirect("/admin/login?created=1");
}

const idSchema = z.uuid();

export async function setMessageRead(id: string, read: boolean): Promise<void> {
  await requireAdmin();

  const parsed = idSchema.safeParse(id);
  if (!parsed.success) return;

  await db
    .update(contactMessages)
    .set({ readAt: read ? new Date() : null })
    .where(eq(contactMessages.id, parsed.data));

  revalidatePath("/admin");
}

export async function deleteMessage(id: string): Promise<void> {
  await requireAdmin();

  const parsed = idSchema.safeParse(id);
  if (!parsed.success) return;

  await db.delete(contactMessages).where(eq(contactMessages.id, parsed.data));

  revalidatePath("/admin");
}
