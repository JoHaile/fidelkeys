import { site } from "@/lib/site";
import { DownloadIcon, GitHubIcon } from "@/components/icons";

const badges = ["Rust", "~330 KB portable", "No telemetry"];

export function Hero() {
  return (
    <section id="top" className="relative overflow-hidden pt-28 pb-14 sm:pt-36 sm:pb-20">
      {/* ambient glows */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute -top-48 -left-40 h-[620px] w-[620px] rounded-full bg-mint-500/20 blur-[130px]"
      />
      <div
        aria-hidden="true"
        className="pointer-events-none absolute top-24 right-[-10%] h-[520px] w-[520px] rounded-full bg-mint-500/10 blur-[120px]"
      />
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 opacity-[0.35] [background-image:linear-gradient(rgba(255,255,255,0.035)_1px,transparent_1px),linear-gradient(90deg,rgba(255,255,255,0.035)_1px,transparent_1px)] [background-size:56px_56px] [mask-image:radial-gradient(ellipse_70%_60%_at_50%_20%,black,transparent)]"
      />

      <div className="relative mx-auto grid w-full max-w-6xl items-center gap-14 px-5 lg:grid-cols-[1.04fr_0.96fr]">
        <div className="animate-rise">
          <span className="pill border-mint-400/25 bg-mint-400/10 text-mint-200">
            <span className="h-1.5 w-1.5 animate-pulse-soft rounded-full bg-mint-400" />
            NEW · v{site.version} · MIT
          </span>

          <h1 className="mt-6 bg-gradient-to-br from-white via-fog-100 to-mint-200 bg-clip-text font-display text-[clamp(3.4rem,8vw,5.6rem)] leading-[0.92] font-bold tracking-[-0.045em] text-transparent">
            FidelKeys
          </h1>

          <p className="mt-6 font-display text-2xl font-semibold tracking-tight text-fog-50 sm:text-[1.75rem]">
            Type Amharic on any Windows keyboard.
          </p>
          <p className="mt-4 max-w-xl text-[15px] leading-relaxed text-fog-400">
            A tiny native tray app that turns your normal US QWERTY into an Ethiopic keyboard — in any
            app you type in. It transliterates; it doesn&apos;t translate.
          </p>

          <ul className="mt-7 flex flex-wrap gap-2.5" aria-label="Highlights">
            {badges.map((badge) => (
              <li key={badge} className="pill border-mint-400/20 bg-mint-400/[0.07] text-mint-200">
                {badge}
              </li>
            ))}
          </ul>

          <div className="mt-8 flex flex-wrap items-center gap-x-2.5 gap-y-3 text-sm text-fog-400">
            <kbd className="kbd">Ctrl</kbd>
            <span className="text-fog-500">+</span>
            <kbd className="kbd">Shift</kbd>
            <span className="text-fog-500">+</span>
            <kbd className="kbd">Space</kbd>
            <span className="ml-1.5">to switch English ↔ Amharic</span>
          </div>

          <div className="mt-9 flex flex-wrap gap-3">
            <a href={site.downloadExe} className="btn-primary">
              <DownloadIcon className="h-[18px] w-[18px]" />
              Download for Windows
            </a>
            <a href={site.github} target="_blank" rel="noreferrer" className="btn-ghost">
              <GitHubIcon className="h-[18px] w-[18px]" />
              View on GitHub
            </a>
          </div>
          <p className="mt-4 text-xs text-fog-500">
            Windows 10 &amp; 11 · MIT · SHA256 checksums on every release
          </p>
        </div>

        {/* app preview */}
        <div className="relative animate-rise [animation-delay:120ms]">
          <div
            aria-hidden="true"
            className="absolute inset-x-6 top-10 bottom-10 rounded-[40px] bg-mint-500/25 blur-3xl"
          />
          <figure className="panel relative overflow-hidden rounded-[22px]">
            <div className="flex items-center gap-3 border-b border-white/[0.06] bg-night-850/90 px-4 py-3">
              <span className="flex gap-1.5" aria-hidden="true">
                <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                <span className="h-2.5 w-2.5 rounded-full bg-mint-400/60" />
              </span>
              <span className="flex-1 truncate text-center text-xs text-fog-500">
                FidelKeys — Amharic keyboard
              </span>
              <span className="w-8" aria-hidden="true" />
            </div>
            <img
              src="/shots/panel-general.png"
              alt="FidelKeys control panel showing the General page with the Try it box converting 'selam' to ሰላም in both Phonetic (SERA) and Power Ge'ez layouts"
              width={1000}
              height={760}
              className="block h-auto w-full"
            />
          </figure>

          {/* floating conversion card */}
          <div className="panel absolute -bottom-7 -left-3 flex items-center gap-3 rounded-2xl px-4 py-3 sm:-left-8">
            <span className="flex h-9 w-9 items-center justify-center rounded-xl border border-mint-400/25 bg-mint-400/10 font-amharic text-lg text-mint-300">
              ሰ
            </span>
            <span className="leading-tight">
              <span className="block font-mono text-xs text-fog-400">selam →</span>
              <span className="amharic block text-lg font-semibold text-fog-50">ሰላም</span>
            </span>
          </div>

          <div className="pill absolute -top-4 right-4 border-night-700 bg-night-900/95 px-3 py-1.5 text-[11px] text-fog-200">
            <span className="h-1.5 w-1.5 rounded-full bg-mint-400" />
            No network calls
          </div>
        </div>
      </div>
    </section>
  );
}
