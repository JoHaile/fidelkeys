"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { authClient } from "@/lib/auth-client";
import { LogOutIcon } from "@/components/icons";

export function SignOutButton() {
  const router = useRouter();
  const [pending, setPending] = useState(false);

  async function signOut() {
    setPending(true);
    try {
      await authClient.signOut();
    } finally {
      router.replace("/admin/login");
      router.refresh();
    }
  }

  return (
    <button
      type="button"
      onClick={signOut}
      disabled={pending}
      className="inline-flex items-center gap-2 rounded-xl border border-white/10 px-3.5 py-2 text-xs font-semibold text-fog-200 transition hover:border-mint-400/40 hover:text-mint-200 disabled:opacity-50"
    >
      <LogOutIcon className="h-4 w-4" />
      {pending ? "Signing out…" : "Sign out"}
    </button>
  );
}
