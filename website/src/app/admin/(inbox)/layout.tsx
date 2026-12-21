import Link from "next/link";
import { headers } from "next/headers";
import { redirect } from "next/navigation";
import { auth } from "@/lib/auth";
import { SignOutButton } from "@/components/admin/SignOutButton";

export const dynamic = "force-dynamic";

export default async function InboxLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  const session = await auth.api.getSession({ headers: await headers() });

  if (!session?.user) {
    redirect("/admin/login");
  }

  return (
    <div className="min-h-screen">
      <header className="sticky top-0 z-40 border-b border-white/[0.06] bg-night-950/80 backdrop-blur-xl">
        <div className="mx-auto flex h-16 w-full max-w-4xl items-center justify-between gap-4 px-5">
          <Link href="/admin" className="flex items-center gap-2.5">
            <img src="/icons/fidelkeys.png" alt="" width={28} height={28} className="h-7 w-7 rounded-lg" />
            <span className="font-display text-sm font-bold tracking-tight text-fog-50">FidelKeys</span>
            <span className="rounded-md border border-mint-400/25 bg-mint-400/10 px-2 py-0.5 text-[10px] font-bold tracking-wide text-mint-200">
              ADMIN
            </span>
          </Link>
          <div className="flex items-center gap-3">
            <span className="hidden max-w-52 truncate text-xs text-fog-400 sm:block">{session.user.email}</span>
            <SignOutButton />
          </div>
        </div>
      </header>
      <main className="mx-auto w-full max-w-4xl px-5 py-10">{children}</main>
    </div>
  );
}
