"use client";

import { useActionState } from "react";
import { submitContact, type ContactState } from "@/app/actions/contact";
import { AlertIcon, CheckIcon, SendIcon } from "@/components/icons";

const initialState: ContactState = { status: "idle", message: "" };

export function ContactForm() {
  const [state, formAction, pending] = useActionState(submitContact, initialState);

  return (
    <form action={formAction} className="space-y-5" noValidate>
      {/* Honeypot — hidden from people, filled by bots. */}
      <div className="hidden" aria-hidden="true">
        <label htmlFor="website">Website</label>
        <input id="website" name="website" type="text" tabIndex={-1} autoComplete="off" />
      </div>

      <div className="grid gap-5 sm:grid-cols-2">
        <div>
          <label htmlFor="name" className="field-label">
            Name
          </label>
          <input
            id="name"
            name="name"
            type="text"
            required
            maxLength={100}
            autoComplete="name"
            placeholder="Your name"
            className="field"
          />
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
            placeholder="you@example.com"
            className="field"
          />
        </div>
      </div>

      <div>
        <label htmlFor="subject" className="field-label">
          Subject
        </label>
        <input
          id="subject"
          name="subject"
          type="text"
          required
          maxLength={150}
          placeholder="Bug report, idea, or just hello"
          className="field"
        />
      </div>

      <div>
        <label htmlFor="message" className="field-label">
          Message
        </label>
        <textarea
          id="message"
          name="message"
          required
          rows={6}
          maxLength={4000}
          placeholder="Tell me what happened, what you expected, and which Windows version you're on…"
          className="field resize-y"
        />
      </div>

      {state.status !== "idle" ? (
        <p
          role="status"
          aria-live="polite"
          className={`flex items-start gap-2.5 rounded-xl border px-4 py-3 text-sm leading-relaxed ${
            state.status === "success"
              ? "border-mint-400/25 bg-mint-400/10 text-mint-200"
              : "border-red-400/25 bg-red-400/10 text-red-100"
          }`}
        >
          {state.status === "success" ? (
            <CheckIcon className="mt-0.5 h-4 w-4 shrink-0 text-mint-300" />
          ) : (
            <AlertIcon className="mt-0.5 h-4 w-4 shrink-0 text-red-300" />
          )}
          <span>{state.message}</span>
        </p>
      ) : null}

      <div className="flex flex-wrap items-center justify-between gap-4 pt-1">
        <p className="text-xs leading-relaxed text-fog-500">
          Your name, email and message are stored so I can reply. Nothing else is collected.
        </p>
        <button type="submit" disabled={pending} className="btn-primary min-w-40">
          {pending ? (
            "Sending…"
          ) : (
            <>
              <SendIcon className="h-4 w-4" />
              Send message
            </>
          )}
        </button>
      </div>
    </form>
  );
}
