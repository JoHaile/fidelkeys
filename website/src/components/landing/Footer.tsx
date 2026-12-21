import { site } from "@/lib/site";
import { GitHubIcon } from "@/components/icons";

const links = [
  { href: site.github, label: "GitHub", external: true },
  { href: site.releases, label: "Releases", external: true },
  { href: site.issues, label: "Issues", external: true },
  { href: site.license, label: "MIT License", external: true },
  { href: "#contact", label: "Contact", external: false },
];

export function Footer() {
  return (
    <footer className="border-t border-white/[0.06] bg-night-950/60">
      <div className="mx-auto flex w-full max-w-6xl flex-col gap-8 px-5 py-10 md:flex-row md:items-center md:justify-between">
        <div className="flex items-start gap-3">
          <img src="/icons/fidelkeys.png" alt="" width={36} height={36} className="h-9 w-9 rounded-lg" />
          <div>
            <p className="font-display text-sm font-bold tracking-tight text-fog-50">FidelKeys</p>
            <p className="mt-0.5 text-[13px] text-fog-400">
              Made for everyone who writes Amharic on Windows.{" "}
              <span className="amharic text-mint-300">ኢትዮጵያ ለዘላለም!</span>
            </p>
          </div>
        </div>

        <nav aria-label="Footer" className="flex flex-wrap items-center gap-x-6 gap-y-2 text-sm text-fog-400">
          {links.map((link) => (
            <a
              key={link.label}
              href={link.href}
              {...(link.external ? { target: "_blank", rel: "noreferrer" } : {})}
              className="inline-flex items-center gap-1.5 transition hover:text-mint-300"
            >
              {link.label === "GitHub" ? <GitHubIcon className="h-3.5 w-3.5" /> : null}
              {link.label}
            </a>
          ))}
        </nav>
      </div>
      <div className="border-t border-white/[0.05]">
        <div className="mx-auto flex w-full max-w-6xl flex-col gap-1 px-5 py-5 text-xs text-fog-500 sm:flex-row sm:items-center sm:justify-between">
          <p>© {new Date().getFullYear()} FidelKeys · Released under the MIT License.</p>
          <p>No trackers on this site either.</p>
        </div>
      </div>
    </footer>
  );
}
