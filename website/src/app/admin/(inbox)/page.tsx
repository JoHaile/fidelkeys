import { desc } from "drizzle-orm";
import { db } from "@/lib/db";
import { contactMessages, type ContactMessage } from "@/lib/db/schema";
import { MessageActions } from "@/components/admin/MessageActions";
import { AlertIcon, InboxIcon, MailIcon } from "@/components/icons";

export const dynamic = "force-dynamic";

const dateFormatter = new Intl.DateTimeFormat("en-GB", {
  day: "numeric",
  month: "short",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
  timeZone: "UTC",
});

function formatDate(value: Date): string {
  return `${dateFormatter.format(value)} UTC`;
}

export default async function AdminInboxPage() {
  let messages: ContactMessage[] = [];
  let loadError: string | null = null;

  try {
    messages = await db.select().from(contactMessages).orderBy(desc(contactMessages.createdAt)).limit(200);
  } catch (error) {
    console.error("admin: could not load messages:", error instanceof Error ? error.message : "unknown error");
    loadError =
      "Could not load messages from the database. Check DATABASE_URL and run `npm run db:push` to create the tables.";
  }

  const unread = messages.filter((message) => !message.readAt).length;

  return (
    <div>
      <p className="section-kicker mb-2">Inbox</p>
      <h1 className="font-display text-3xl font-bold tracking-tight text-fog-50">Contact messages</h1>
      <p className="mt-2 text-sm text-fog-400">
        {loadError
          ? "Inbox unavailable"
          : messages.length === 0
            ? "No messages yet."
            : `${messages.length} message${messages.length === 1 ? "" : "s"} · ${unread} unread`}
      </p>

      {loadError ? (
        <div className="mt-8 flex items-start gap-3 rounded-2xl border border-red-400/25 bg-red-400/10 px-5 py-4 text-sm leading-relaxed text-red-100">
          <AlertIcon className="mt-0.5 h-4 w-4 shrink-0 text-red-300" />
          <span>{loadError}</span>
        </div>
      ) : messages.length === 0 ? (
        <div className="panel mt-8 flex flex-col items-center px-6 py-16 text-center">
          <span className="flex h-12 w-12 items-center justify-center rounded-2xl border border-mint-400/20 bg-mint-400/10 text-mint-300">
            <InboxIcon className="h-6 w-6" />
          </span>
          <h2 className="mt-4 font-display text-lg font-semibold text-fog-50">Inbox zero</h2>
          <p className="mt-1.5 max-w-sm text-sm leading-relaxed text-fog-400">
            When someone uses the contact form on the site, their message appears here.
          </p>
        </div>
      ) : (
        <div className="mt-8 space-y-3">
          {messages.map((message) => {
            const read = Boolean(message.readAt);
            const replyHref = `mailto:${message.email}?subject=${encodeURIComponent(`Re: ${message.subject}`)}`;
            return (
              <article
                key={message.id}
                className={`panel p-5 sm:p-6 ${read ? "" : "border-mint-400/25"}`}
              >
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2.5">
                      {read ? null : (
                        <span className="h-2 w-2 shrink-0 rounded-full bg-mint-400" aria-label="Unread" />
                      )}
                      <h2 className="break-words font-display text-base font-semibold tracking-tight text-fog-50">
                        {message.subject}
                      </h2>
                      {read ? null : (
                        <span className="rounded-md bg-mint-400/15 px-1.5 py-0.5 text-[10px] font-bold tracking-wide text-mint-300">
                          NEW
                        </span>
                      )}
                    </div>
                    <p className="mt-1.5 text-xs text-fog-400">
                      From <span className="text-fog-200">{message.name}</span> ·{" "}
                      <a href={`mailto:${message.email}`} className="text-mint-300 hover:underline">
                        {message.email}
                      </a>{" "}
                      · {formatDate(message.createdAt)}
                    </p>
                  </div>
                  <a
                    href={replyHref}
                    className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 px-3 py-1.5 text-xs font-medium text-fog-200 transition hover:border-mint-400/40 hover:text-mint-200"
                  >
                    <MailIcon className="h-3.5 w-3.5" />
                    Reply
                  </a>
                </div>

                <p className="mt-4 whitespace-pre-wrap break-words text-sm leading-relaxed text-fog-200">
                  {message.message}
                </p>

                <div className="mt-5 border-t border-white/[0.06] pt-4">
                  <MessageActions id={message.id} read={read} />
                </div>
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}
