"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { authClient } from "@/lib/auth-client";
import { AlertIcon, CheckIcon, LockIcon } from "@/components/icons";

export function LoginForm({ created }: { created: boolean }) {
  const router = useRouter();
  const [error, setError] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  async function onSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError(null);
    setPending(true);

    const data = new FormData(event.currentTarget);
    const email = String(data.get("email") ?? "").trim();
    const password = String(data.get("password") ?? "");

    try {
      const result = await authClient.signIn.email({ email, password, rememberMe: true });
      if (result.error) {
        setPending(false);
        if (result.error.status === 429) {
          setError("Too many attempts. Please wait a few minutes and try again.");
        } else {
          setError("That email and password don't match an account.");
        }
        return;
      }
      router.replace("/admin");
      router.refresh();
    } catch {
      setPending(false);
      setError("Could not reach the server. Please try again.");
    }
  }

  return (
    <form onSubmit={onSubmit} className="space-y-5">
      {created ? (
        <p className="flex items-start gap-2.5 rounded-xl border border-mint-400/25 bg-mint-400/10 px-4 py-3 text-sm text-mint-200">
          <CheckIcon className="mt-0.5 h-4 w-4 shrink-0 text-mint-300" />
          <span>Account created. Sign in to open your inbox.</span>
        </p>
      ) : null}

      <div>
        <label htmlFor="email" className="field-label">
          Email
        </label>
        <input
          id="email"
          name="email"
          type="email"
          required
          autoComplete="email"
          autoFocus
          placeholder="you@example.com"
          className="field"
        />
      </div>

      <div>
        <label htmlFor="password" className="field-label">
          Password
        </label>
        <input
          id="password"
          name="password"
          type="password"
          required
          autoComplete="current-password"
          placeholder="••••••••••"
          className="field"
        />
      </div>

      {error ? (
        <p
          role="alert"
          className="flex items-start gap-2.5 rounded-xl border border-red-400/25 bg-red-400/10 px-4 py-3 text-sm text-red-100"
        >
          <AlertIcon className="mt-0.5 h-4 w-4 shrink-0 text-red-300" />
          <span>{error}</span>
        </p>
      ) : null}

      <button type="submit" disabled={pending} className="btn-primary w-full">
        <LockIcon className="h-4 w-4" />
        {pending ? "Signing in…" : "Sign in"}
      </button>
    </form>
  );
}
