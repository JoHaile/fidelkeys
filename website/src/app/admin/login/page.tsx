import Link from "next/link";
import { headers } from "next/headers";
import { redirect } from "next/navigation";
import { auth } from "@/lib/auth";
import { LoginForm } from "@/components/admin/LoginForm";

export const dynamic = "force-dynamic";

export default async function AdminLoginPage({
  searchParams,
}: {
  searchParams: Promise<{ created?: string }>;
}) {
  const session = await auth.api.getSession({ headers: await headers() }).catch(() => null);
  if (session?.user) redirect("/admin");

  const { created } = await searchParams;

  return (
    <div className="flex min-h-screen flex-col items-center justify-center px-5 py-16">
      <Link href="/" className="mb-8 flex items-center gap-3">
        <img src="/icons/fidelkeys.png" alt="" width={36} height={36} className="h-9 w-9 rounded-lg" />
        <span className="font-display text-lg font-bold tracking-tight text-fog-50">FidelKeys</span>
      </Link>

      <div className="panel w-full max-w-md p-7 sm:p-8">
        <p className="section-kicker mb-2">Admin</p>
        <h1 className="font-display text-2xl font-bold tracking-tight text-fog-50">Sign in</h1>
        <p className="mt-1.5 mb-6 text-sm text-fog-400">Read and manage messages from the contact form.</p>
        <LoginForm created={created === "1"} />
      </div>

      <p className="mt-6 text-xs text-fog-500">Private area. Not indexed, not linked from the site.</p>
    </div>
  );
}
