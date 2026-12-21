type Mode = {
  glyph: string;
  glyphClass: string;
  name: string;
  tag: string;
  description: string;
  examples: { keys: string; out: string }[];
  amharicOut?: boolean;
};

const modes: Mode[] = [
  {
    glyph: "A",
    glyphClass: "border-white/15 bg-white/[0.06] text-fog-200",
    name: "English",
    tag: "Off",
    description: "US QWERTY passes straight through. Toggle off whenever you're not typing Amharic.",
    examples: [{ keys: "selam", out: "selam" }],
  },
  {
    glyph: "ሰ",
    glyphClass: "border-mint-400/30 bg-mint-400/15 text-mint-300",
    name: "Phonetic (SERA)",
    tag: "Default",
    description: "Type as you hear it. The way most people start on day one.",
    examples: [
      { keys: "selam", out: "ሰላም" },
      { keys: "sA", out: "ሳ" },
      { keys: "amarNa", out: "አማርኛ" },
      { keys: "kremt", out: "ክረምት" },
    ],
    amharicOut: true,
  },
  {
    glyph: "ግ",
    glyphClass: "border-amber-400/30 bg-amber-400/15 text-amber-300",
    name: "Power Ge'ez",
    tag: "Original",
    description: "The compatibility layout: one key per order, the classic Ethiopic keyboard.",
    examples: [
      { keys: "slame", out: "ሰላም" },
      { keys: "xmareNa", out: "አማርኛ" },
      { keys: "kermete", out: "ክረምት" },
    ],
    amharicOut: true,
  },
];

const switchMethods = [
  {
    title: "Toggle hotkey",
    body: "Ctrl+Shift+Space switches English ↔ the Amharic layout you used last. The key is swallowed and never auto-repeats.",
  },
  {
    title: "Left-click the tray icon",
    body: "Cycles every mode in order: English → Phonetic (SERA) → Power Ge'ez → English.",
  },
  {
    title: "Right-click the tray icon",
    body: "Opens the menu: Settings…, each mode directly, Switch, and Exit.",
  },
];

const typingRules = [
  "A consonant waits until the next key settles its vowel — then the syllable is committed.",
  "Space, Enter and Tab commit the pending syllable and pass through.",
  "Backspace edits the pending keys first; Escape cancels them.",
  "Shift works mid-word. Caps Lock is ignored in Amharic modes.",
  "Ctrl, Alt and Win shortcuts flush pending text and pass through untouched.",
  "Pause 500 ms and a lone letter commits — adjustable from 200 to 1000 ms.",
  "A mouse click commits pending text before the click moves the caret.",
];

export function Modes() {
  return (
    <section id="modes" className="relative py-24 sm:py-28">
      <div className="mx-auto w-full max-w-6xl px-5">
        <div className="max-w-2xl">
          <p className="section-kicker">Layouts &amp; modes</p>
          <h2 className="section-title">Three modes. One hotkey.</h2>
          <p className="mt-4 text-[15px] leading-relaxed text-fog-400">
            Type a few keys and watch them become Ethiopic text. FidelKeys silently buffers the shortest
            ambiguous prefix and commits as soon as it is certain.
          </p>
        </div>

        <div className="mt-12 grid gap-4 lg:grid-cols-3">
          {modes.map((mode) => (
            <article
              key={mode.name}
              className={`rounded-2xl border p-6 ${
                mode.tag === "Default"
                  ? "border-mint-400/25 bg-mint-400/[0.045]"
                  : "border-white/[0.07] bg-white/[0.02]"
              }`}
            >
              <div className="flex items-center gap-3">
                <span
                  className={`flex h-11 w-11 items-center justify-center rounded-xl border font-amharic text-xl font-semibold ${mode.glyphClass}`}
                >
                  {mode.glyph}
                </span>
                <div className="min-w-0">
                  <h3 className="font-display text-base font-semibold tracking-tight text-fog-50">{mode.name}</h3>
                  <span className="text-xs text-fog-500">{mode.tag}</span>
                </div>
              </div>

              <p className="mt-4 text-sm leading-relaxed text-fog-400">{mode.description}</p>

              <ul className="mt-5 space-y-2 border-t border-white/[0.06] pt-5">
                {mode.examples.map((example) => (
                  <li key={example.keys} className="flex items-center gap-2.5 text-sm">
                    <code className="mono rounded-md bg-night-950/80 px-2 py-1 text-[13px] text-fog-200">
                      {example.keys}
                    </code>
                    <span aria-hidden="true" className="text-fog-500">
                      →
                    </span>
                    <span
                      className={`text-[15px] font-medium text-fog-50 ${mode.amharicOut ? "amharic text-mint-200" : "mono text-fog-300"}`}
                    >
                      {example.out}
                    </span>
                  </li>
                ))}
              </ul>
            </article>
          ))}
        </div>

        <div className="mt-6 grid gap-4 lg:grid-cols-[1.05fr_0.95fr]">
          <div className="panel p-6 sm:p-8">
            <h3 className="font-display text-lg font-semibold tracking-tight text-fog-50">Switching modes</h3>
            <div className="mt-5 grid gap-5 sm:grid-cols-3">
              {switchMethods.map((method) => (
                <div key={method.title}>
                  <p className="text-sm font-semibold text-mint-300">{method.title}</p>
                  <p className="mt-1.5 text-[13px] leading-relaxed text-fog-400">{method.body}</p>
                </div>
              ))}
            </div>
            <div className="mt-6 flex flex-col gap-4 rounded-xl border border-white/[0.06] bg-night-950/50 p-4 sm:flex-row sm:items-center">
              <img
                src="/icons/tray-icons.png"
                alt="Tray icons: grey A for English, green ሰ for Phonetic (SERA), amber ግ for Power Ge'ez"
                width={300}
                height={96}
                className="h-auto w-full max-w-[230px] shrink-0"
              />
              <p className="text-[13px] leading-relaxed text-fog-400">
                The tray icon and its tooltip always show the active mode: grey <strong className="text-fog-200">A</strong>{" "}
                = English, green <span className="amharic text-mint-300">ሰ</span> = Phonetic (SERA), amber{" "}
                <span className="amharic text-amber-300">ግ</span> = Power Ge&apos;ez.
              </p>
            </div>
          </div>

          <div className="panel p-6 sm:p-8">
            <h3 className="font-display text-lg font-semibold tracking-tight text-fog-50">While you type</h3>
            <ul className="mt-5 space-y-3">
              {typingRules.map((rule) => (
                <li key={rule} className="flex gap-3 text-[13px] leading-relaxed text-fog-300">
                  <span aria-hidden="true" className="mt-[7px] h-1.5 w-1.5 shrink-0 rounded-full bg-mint-400" />
                  <span>{rule}</span>
                </li>
              ))}
            </ul>
          </div>
        </div>
      </div>
    </section>
  );
}
