import Link from "next/link";
import { headers } from "next/headers";
import { redirect } from "next/navigation";
import { auth } from "@/lib/auth";
import { SignupForm } from "@/components/admin/SignupForm";
import { LockIcon } from "@/components/icons";

export const dynamic = "force-dynamic";

export default async function AdminSignupPage() {
  const session = await auth.api.getSession({ headers: await headers() }).catch(() => null);
  if (session?.user) redirect("/admin");

  const signupConfigured = Boolean(process.env.ADMIN_SIGNUP_SECRET);

  return (
    <div className="flex min-h-screen flex-col items-center justify-center px-5 py-16">
      <Link href="/" className="mb-8 flex items-center gap-3">
        <img src="/icons/fidelkeys.png" alt="" width={36} height={36} className="h-9 w-9 rounded-lg" />
        <span className="font-display text-lg font-bold tracking-tight text-fog-50">FidelKeys</span>
      </Link>

      <div className="panel w-full max-w-lg p-7 sm:p-8">
        <p className="section-kicker mb-2">Admin · hidden</p>
        <h1 className="font-display text-2xl font-bold tracking-tight text-fog-50">Create an admin account</h1>
        <p className="mt-1.5 mb-6 text-sm leading-relaxed text-fog-400">
          Signup is closed to the public. You need the phrase from{" "}
          <code className="mono text-fog-300">ADMIN_SIGNUP_SECRET</code> to create an account.
        </p>

        {signupConfigured ? (
          <SignupForm />
        ) : (
          <div className="flex items-start gap-3 rounded-xl border border-amber-400/20 bg-amber-400/[0.06] px-4 py-3.5 text-sm leading-relaxed text-amber-100/90">
            <LockIcon className="mt-0.5 h-4 w-4 shrink-0 text-amber-200" />
            <span>
              Signup is closed. Set <code className="mono">ADMIN_SIGNUP_SECRET</code> in the environment and
              restart the app to enable it.
            </span>
          </div>
        )}

        <p className="mt-6 text-center text-xs text-fog-500">
          Already have an account?{" "}
          <Link href="/admin/login" className="text-mint-300 hover:underline">
            Sign in
          </Link>
        </p>
      </div>
    </div>
  );
}
