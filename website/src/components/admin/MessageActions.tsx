"use client";

import { useTransition } from "react";
import { deleteMessage, setMessageRead } from "@/app/actions/admin";
import { EyeIcon, EyeOffIcon, TrashIcon } from "@/components/icons";

export function MessageActions({ id, read }: { id: string; read: boolean }) {
  const [pending, startTransition] = useTransition();

  function toggleRead() {
    startTransition(async () => {
      await setMessageRead(id, !read);
    });
  }

  function remove() {
    if (!window.confirm("Delete this message permanently? This cannot be undone.")) return;
    startTransition(async () => {
      await deleteMessage(id);
    });
  }

  return (
    <div className="flex flex-wrap items-center gap-2">
      <button
        type="button"
        onClick={toggleRead}
        disabled={pending}
        className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 px-3 py-1.5 text-xs font-medium text-fog-300 transition hover:border-mint-400/40 hover:text-mint-200 disabled:opacity-50"
      >
        {read ? <EyeOffIcon className="h-3.5 w-3.5" /> : <EyeIcon className="h-3.5 w-3.5" />}
        {read ? "Mark unread" : "Mark read"}
      </button>
      <button
        type="button"
        onClick={remove}
        disabled={pending}
        className="inline-flex items-center gap-1.5 rounded-lg border border-red-400/20 px-3 py-1.5 text-xs font-medium text-red-300 transition hover:border-red-400/50 hover:bg-red-400/10 disabled:opacity-50"
      >
        <TrashIcon className="h-3.5 w-3.5" />
        Delete
      </button>
    </div>
  );
}
