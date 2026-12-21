import { timingSafeEqual } from "node:crypto";
import { betterAuth } from "better-auth";
import { drizzleAdapter } from "better-auth/adapters/drizzle";
import { APIError, createAuthMiddleware } from "better-auth/api";
import { nextCookies } from "better-auth/next-js";
import { db } from "./db";
import * as schema from "./db/schema";

/** Custom header that unlocks the sign-up endpoint. Only sent by the server-side signup action. */
export const SIGNUP_SECRET_HEADER = "x-admin-signup-secret";

/** Constant-time string comparison that does not leak the expected length. */
export function safeEqual(a: string, b: string): boolean {
  const left = Buffer.from(a, "utf8");
  const right = Buffer.from(b, "utf8");
  const size = Math.max(left.length, right.length, 1);
  const leftPadded = Buffer.alloc(size);
  const rightPadded = Buffer.alloc(size);
  left.copy(leftPadded);
  right.copy(rightPadded);
  return timingSafeEqual(leftPadded, rightPadded) && left.length === right.length;
}

const trustedOrigins = [
  process.env.BETTER_AUTH_URL,
  process.env.BETTER_AUTH_TRUSTED_ORIGINS,
  "https://website-pied-five-77.vercel.app",
]
  .flatMap((value) => (value ?? "").split(","))
  .map((origin) => origin.trim().replace(/\/$/, ""))
  .filter(Boolean);

export const auth = betterAuth({
  appName: "FidelKeys",
  baseURL: process.env.BETTER_AUTH_URL ?? "http://localhost:3000",
  secret: process.env.BETTER_AUTH_SECRET,
  trustedOrigins: trustedOrigins.length > 0 ? trustedOrigins : undefined,
  database: drizzleAdapter(db, { provider: "pg", schema }),
  emailAndPassword: {
    enabled: true,
    minPasswordLength: 10,
    maxPasswordLength: 128,
    autoSignIn: false,
  },
  session: {
    expiresIn: 60 * 60 * 24 * 7, // 7 days
    updateAge: 60 * 60 * 24, // refresh once per day
    cookieCache: {
      enabled: true,
      maxAge: 60 * 5,
    },
  },
  rateLimit: {
    enabled: true,
    window: 60,
    max: 120,
    customRules: {
      "/sign-in/email": { window: 900, max: 10 },
      "/sign-up/email": { window: 900, max: 5 },
    },
  },
  advanced: {
    defaultCookieAttributes: {
      httpOnly: true,
      sameSite: "lax",
      secure: process.env.NODE_ENV === "production",
      path: "/",
    },
  },
  hooks: {
    before: createAuthMiddleware(async (ctx) => {
      // Close the public /api/auth/sign-up/email endpoint. The only way to
      // create an account is the hidden signup action, which proves knowledge
      // of ADMIN_SIGNUP_SECRET by sending it in this header server-to-server.
      if (ctx.path !== "/sign-up/email") return;

      const expected = process.env.ADMIN_SIGNUP_SECRET ?? "";
      const provided = ctx.headers?.get(SIGNUP_SECRET_HEADER) ?? "";
      if (!expected || !provided || !safeEqual(provided, expected)) {
        throw new APIError("FORBIDDEN", { message: "Sign-up is closed." });
      }
    }),
  },
  plugins: [nextCookies()],
});
