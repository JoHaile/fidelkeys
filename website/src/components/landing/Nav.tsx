import { site } from "@/lib/site";
import { DownloadIcon, GitHubIcon } from "@/components/icons";

const links = [
  { href: "#features", label: "Features" },
  { href: "#modes", label: "Modes" },
  { href: "#screenshots", label: "Screenshots" },
  { href: "#privacy", label: "Privacy" },
  { href: "#contact", label: "Contact" },
];

export function Nav() {
  return (
    <header className="fixed inset-x-0 top-0 z-50 border-b border-white/[0.06] bg-night-950/70 backdrop-blur-xl">
      <div className="mx-auto flex h-16 w-full max-w-6xl items-center justify-between px-5">
        <a href="#top" className="flex items-center gap-3">
          <img src="/icons/fidelkeys.png" alt="" width={32} height={32} className="h-8 w-8 rounded-lg" />
          <span className="leading-tight">
            <span className="block font-display text-[15px] font-bold tracking-tight text-fog-50">FidelKeys</span>
            <span className="block text-[11px] text-fog-500">Amharic keyboard</span>
          </span>
        </a>

        <nav aria-label="Main" className="hidden items-center gap-7 md:flex">
          {links.map((link) => (
            <a
              key={link.href}
              href={link.href}
              className="text-sm text-fog-300 transition hover:text-mint-300"
            >
              {link.label}
            </a>
          ))}
        </nav>

        <div className="flex items-center gap-2">
          <a
            href={site.github}
            target="_blank"
            rel="noreferrer"
            aria-label="FidelKeys on GitHub"
            className="hidden h-10 w-10 items-center justify-center rounded-xl border border-white/10 text-fog-300 transition hover:border-mint-400/40 hover:text-mint-300 sm:inline-flex"
          >
            <GitHubIcon className="h-[18px] w-[18px]" />
          </a>
          <a
            href={site.downloadExe}
            className="inline-flex items-center gap-2 rounded-xl bg-mint-400 px-4 py-2.5 text-sm font-semibold text-night-950 transition hover:bg-mint-300"
          >
            <DownloadIcon className="h-4 w-4" />
            Download
          </a>
        </div>
      </div>
    </header>
  );
}
