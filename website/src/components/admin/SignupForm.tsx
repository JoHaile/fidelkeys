"use client";

import { useActionState, useState } from "react";
import { createAdmin, type SignupState } from "@/app/actions/admin";
import { AlertIcon, LockIcon } from "@/components/icons";

const initialState: SignupState = { error: null };

export function SignupForm() {
  const [state, formAction, pending] = useActionState(createAdmin, initialState);
  const [confirmError, setConfirmError] = useState<string | null>(null);
  const error = confirmError ?? state.error;

  function onSubmit(event: React.FormEvent<HTMLFormElement>) {
    const data = new FormData(event.currentTarget);
    if (String(data.get("password") ?? "") !== String(data.get("confirm") ?? "")) {
      event.preventDefault();
      setConfirmError("The two passwords do not match.");
      return;
    }
    setConfirmError(null);
  }

  return (
    <form action={formAction} onSubmit={onSubmit} className="space-y-5">
      <div>
        <label htmlFor="secret" className="field-label">
          Signup phrase
        </label>
        <input
          id="secret"
          name="secret"
          type="password"
          required
          autoComplete="off"
          placeholder="From ADMIN_SIGNUP_SECRET"
          className="field"
        />
        <p className="mt-1.5 text-xs text-fog-500">Required. Without it, signup stays closed.</p>
      </div>

      <div>
        <label htmlFor="name" className="field-label">
          Name
        </label>
        <input id="name" name="name" type="text" required maxLength={100} autoComplete="name" className="field" />
      </div>

      <div>
        <label htmlFor="email" className="field-label">
          Email
        </label>
        <input
          id="email"
          name="email"
          type="email"
          required
          maxLength={254}
          autoComplete="email"
          className="field"
        />
      </div>

      <div className="grid gap-5 sm:grid-cols-2">
        <div>
          <label htmlFor="password" className="field-label">
            Password
          </label>
          <input
            id="password"
            name="password"
            type="password"
            required
            minLength={10}
            maxLength={128}
            autoComplete="new-password"
            className="field"
          />
        </div>
        <div>
          <label htmlFor="confirm" className="field-label">
            Confirm password
          </label>
          <input
            id="confirm"
            name="confirm"
            type="password"
            required
            minLength={10}
            maxLength={128}
            autoComplete="new-password"
            className="field"
          />
        </div>
      </div>
      <p className="-mt-2 text-xs text-fog-500">Use at least 10 characters. A long passphrase works best.</p>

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
        {pending ? "Creating account…" : "Create admin account"}
      </button>
    </form>
  );
}
