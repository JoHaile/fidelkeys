import { site } from "@/lib/site";
import { ArrowUpRightIcon, CheckIcon, DownloadIcon } from "@/components/icons";

const points = ["Single portable .exe", "No installer or admin rights", "SHA256 checksums every release", "MIT licensed"];

const steps = [
  {
    title: "Download FidelKeys.exe",
    body: "Grab the executable from the latest GitHub release.",
  },
  {
    title: "Optional — verify the checksum",
    body: "Run this in PowerShell and compare it with SHA256SUMS.txt:",
    code: "Get-FileHash .\\FidelKeys.exe -Algorithm SHA256",
  },
  {
    title: "Run it and start typing",
    body: "It starts in the notification area. Click into any text box and type:",
    code: "selam  →  ሰላም",
  },
];

export function Download() {
  return (
    <section id="download" className="py-24 sm:py-28">
      <div className="mx-auto w-full max-w-6xl px-5">
        <div className="panel relative overflow-hidden border-mint-400/20 p-8 sm:p-12">
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -top-32 -left-24 h-[420px] w-[420px] rounded-full bg-mint-500/20 blur-[110px]"
          />
          <div className="relative grid items-center gap-10 lg:grid-cols-[1fr_0.95fr]">
            <div>
              <div className="flex items-center gap-3">
                <img src="/icons/fidelkeys.png" alt="" width={48} height={48} className="h-12 w-12 rounded-xl" />
                <div>
                  <p className="section-kicker mb-0">Download</p>
                  <h2 className="font-display text-3xl font-bold tracking-tight text-fog-50 sm:text-4xl">
                    Get FidelKeys {site.version}
                  </h2>
                </div>
              </div>

              <p className="mt-5 max-w-lg text-[15px] leading-relaxed text-fog-300">
                One portable executable for Windows 10 and 11. No background services, no account, no
                telemetry — just put it on your desktop and run it.
              </p>

              <ul className="mt-6 grid gap-2.5 sm:grid-cols-2">
                {points.map((point) => (
                  <li key={point} className="flex items-center gap-2.5 text-sm text-fog-200">
                    <span className="flex h-5 w-5 items-center justify-center rounded-full bg-mint-400/15 text-mint-300">
                      <CheckIcon className="h-3 w-3" />
                    </span>
                    {point}
                  </li>
                ))}
              </ul>

              <div className="mt-8 flex flex-wrap gap-3">
                <a href={site.downloadExe} className="btn-primary">
                  <DownloadIcon className="h-[18px] w-[18px]" />
                  Download FidelKeys.exe
                </a>
                <a href={site.checksums} target="_blank" rel="noreferrer" className="btn-ghost">
                  SHA256SUMS.txt
                  <ArrowUpRightIcon className="h-4 w-4" />
                </a>
              </div>

              <a
                href={site.releases}
                target="_blank"
                rel="noreferrer"
                className="mt-5 inline-flex items-center gap-1.5 text-xs text-fog-400 transition hover:text-mint-300"
              >
                Browse all releases and changelogs
                <ArrowUpRightIcon className="h-3.5 w-3.5" />
              </a>
            </div>

            <div className="rounded-2xl border border-white/[0.07] bg-night-950/60 p-6 sm:p-7">
              <ol className="space-y-5">
                {steps.map((step, index) => (
                  <li key={step.title} className="flex gap-4">
                    <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full border border-mint-400/30 bg-mint-400/10 font-mono text-xs font-semibold text-mint-300">
                      {index + 1}
                    </span>
                    <div className="min-w-0 flex-1">
                      <p className="text-sm font-semibold text-fog-50">{step.title}</p>
                      <p className="mt-1 text-[13px] leading-relaxed text-fog-400">{step.body}</p>
                      {step.code ? (
                        <pre className="mono mt-2.5 overflow-x-auto rounded-lg border border-white/[0.06] bg-night-950 px-3 py-2 text-xs text-mint-200">
                          {step.code}
                        </pre>
                      ) : null}
                    </div>
                  </li>
                ))}
              </ol>

              <p className="mt-6 rounded-xl border border-amber-400/20 bg-amber-400/[0.06] px-4 py-3 text-[13px] leading-relaxed text-amber-100/90">
                <strong className="font-semibold text-amber-200">Windows SmartScreen:</strong> FidelKeys is not
                code-signed yet, so the first run may say &ldquo;Windows protected your PC&rdquo;. Choose{" "}
                <strong className="font-semibold text-amber-200">More info → Run anyway</strong>, or build from
                source.
              </p>

              <p className="mt-4 text-xs leading-relaxed text-fog-500">
                To uninstall, quit FidelKeys from the tray menu and delete the executable. Settings live in{" "}
                <code className="mono text-fog-400">%APPDATA%\FidelKeys\settings.txt</code>.
              </p>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
