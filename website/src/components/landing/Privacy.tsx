import { CheckIcon, ShieldIcon } from "@/components/icons";

const promises = [
  {
    title: "No network calls of any kind",
    body: "No telemetry, no update checks, no crash reporting. The release binary contains no networking code — a raw scan finds no ws2_32, winhttp, wininet or dnsapi.",
  },
  {
    title: "Never logs or stores typed text",
    body: "Nothing you type is recorded, saved or sent anywhere. The typing engine only ever emits characters into the app that already has focus.",
  },
  {
    title: "Only your settings are stored",
    body: "The active mode, last Amharic layout, hotkey, panel preferences and Start-with-Windows choice go in one plain text file.",
  },
  {
    title: "One optional registry value",
    body: "Turning on Start with Windows writes a single value under HKCU\\…\\Run and removes it when turned off. Nothing is written unless you flip that switch.",
  },
];

const settings = `mode=sera                  # english | sera | power
last_amharic=sera          # sera | power
hotkey=ctrl+shift+space
commit_delay_ms=500        # 200-1000 ms
commit_on_click=on
notify_on_switch=on
start_with_windows=off
panel_size=860x660`;

export function Privacy() {
  return (
    <section id="privacy" className="relative py-24 sm:py-28">
      <div className="mx-auto grid w-full max-w-6xl items-start gap-12 px-5 lg:grid-cols-[0.95fr_1.05fr]">
        <div>
          <p className="section-kicker">Privacy by design</p>
          <h2 className="section-title">No network. No telemetry. No typing history.</h2>
          <p className="mt-4 max-w-lg text-[15px] leading-relaxed text-fog-400">
            FidelKeys is built around a strict privacy contract. It is a local keyboard tool: it sits in your
            notification area, turns keystrokes into Ethiopic text and stays out of your way.
          </p>

          <ul className="mt-8 space-y-5">
            {promises.map((promise) => (
              <li key={promise.title} className="flex gap-4">
                <span className="mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-full border border-mint-400/25 bg-mint-400/10 text-mint-300">
                  <CheckIcon className="h-3.5 w-3.5" />
                </span>
                <div>
                  <p className="text-sm font-semibold text-fog-50">{promise.title}</p>
                  <p className="mt-1 text-[13px] leading-relaxed text-fog-400">{promise.body}</p>
                </div>
              </li>
            ))}
          </ul>
        </div>

        <div className="panel overflow-hidden">
          <div className="flex items-center justify-between border-b border-white/[0.06] bg-night-850/80 px-5 py-3.5">
            <div className="flex items-center gap-2.5">
              <ShieldIcon className="h-4 w-4 text-mint-300" />
              <span className="text-xs font-semibold tracking-wide text-fog-200">
                %APPDATA%\FidelKeys\settings.txt
              </span>
            </div>
            <span className="pill border-mint-400/20 bg-mint-400/10 px-2.5 py-1 text-[10px] text-mint-200">
              ALL THAT IS STORED
            </span>
          </div>
          <pre className="mono overflow-x-auto px-5 py-5 text-[12.5px] leading-[1.9] text-fog-300 sm:text-[13px]">
            {settings.split("\n").map((line) => {
              const [value, comment] = line.split("#");
              return (
                <span key={line} className="block whitespace-pre">
                  <span className="text-mint-200">{value.trimEnd()}</span>
                  {comment ? <span className="text-fog-500"> #{comment}</span> : null}
                </span>
              );
            })}
          </pre>
          <div className="border-t border-white/[0.06] bg-night-950/40 px-5 py-4 text-xs leading-relaxed text-fog-500">
            Every value is validated on load. A missing or invalid value falls back to its default and never stops
            FidelKeys from starting.
          </div>
        </div>
      </div>
    </section>
  );
}
