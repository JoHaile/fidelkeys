"use server";

import { createHash } from "node:crypto";
import { headers } from "next/headers";
import { and, count, eq, gt } from "drizzle-orm";
import { db } from "@/lib/db";
import { contactMessages } from "@/lib/db/schema";
import { contactSchema, firstIssue } from "@/lib/validation";

export type ContactState = {
  status: "idle" | "success" | "error";
  message: string;
};

const MAX_MESSAGES_PER_HOUR = 3;

function hashIp(ip: string): string {
  const salt = process.env.BETTER_AUTH_SECRET ?? "fidelkeys";
  return createHash("sha256").update(`${ip}:${salt}`).digest("hex");
}

export async function submitContact(_prev: ContactState, formData: FormData): Promise<ContactState> {
  // Honeypot: hidden from people, tempting to bots. Pretend it worked.
  if (String(formData.get("website") ?? "").trim() !== "") {
    return { status: "success", message: "Thanks! Your message has been sent." };
  }

  const parsed = contactSchema.safeParse({
    name: String(formData.get("name") ?? ""),
    email: String(formData.get("email") ?? ""),
    subject: String(formData.get("subject") ?? ""),
    message: String(formData.get("message") ?? ""),
  });

  if (!parsed.success) {
    return { status: "error", message: firstIssue(parsed.error) };
  }

  const requestHeaders = await headers();
  const forwarded = requestHeaders.get("x-forwarded-for") ?? "";
  const ip = (forwarded.split(",")[0] || requestHeaders.get("x-real-ip") || "unknown").trim();
  const ipHash = hashIp(ip);

  try {
    const since = new Date(Date.now() - 60 * 60 * 1000);
    const [recent] = await db
      .select({ total: count() })
      .from(contactMessages)
      .where(and(eq(contactMessages.ipHash, ipHash), gt(contactMessages.createdAt, since)));

    if ((recent?.total ?? 0) >= MAX_MESSAGES_PER_HOUR) {
      return {
        status: "error",
        message: "You've sent several messages in the last hour. Please try again a little later.",
      };
    }

    await db.insert(contactMessages).values({
      name: parsed.data.name,
      email: parsed.data.email,
      subject: parsed.data.subject,
      message: parsed.data.message,
      ipHash,
    });
  } catch (error) {
    // Never log the message itself — only the failure kind.
    console.error("contact: could not store message:", error instanceof Error ? error.message : "unknown error");
    return {
      status: "error",
      message: "Something went wrong on my side. Please try again, or open an issue on GitHub.",
    };
  }

  return {
    status: "success",
    message: "Thanks! Your message is in — I'll reply to the email you left.",
  };
}
