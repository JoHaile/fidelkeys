import type { ComponentType, SVGProps } from "react";
import {
  BoltIcon,
  CodeIcon,
  KeyboardIcon,
  LayersIcon,
  PanelIcon,
  ShieldIcon,
} from "@/components/icons";

type Feature = {
  icon: ComponentType<SVGProps<SVGSVGElement>>;
  title: string;
  body: string;
};

const features: Feature[] = [
  {
    icon: LayersIcon,
    title: "Two real Amharic layouts",
    body: "Phonetic (SERA) for typing the way words sound, and Power Ge'ez for the original one-key-per-order layout. Switch whenever you like.",
  },
  {
    icon: KeyboardIcon,
    title: "Silent, clever buffering",
    body: "FidelKeys holds an ambiguous consonant until the next key settles its vowel. No provisional characters, no Backspace tricks in your document.",
  },
  {
    icon: BoltIcon,
    title: "Tiny and instant",
    body: "A single portable executable of about 330 KB. No installer, no background services, no admin rights — and effectively 0% idle CPU.",
  },
  {
    icon: PanelIcon,
    title: "A native control panel",
    body: "Try both layouts side by side, search the full key map, record a new hotkey and tune the commit delay, all in one dark, crisp Windows panel.",
  },
  {
    icon: ShieldIcon,
    title: "Works everywhere you type",
    body: "Notepad, browsers, chat apps, IDEs, search boxes — anything that accepts keyboard input. FidelKeys simply types the Ethiopic text for you.",
  },
  {
    icon: CodeIcon,
    title: "Open source, MIT licensed",
    body: "The typing engine is OS-independent and covered by a golden corpus. The layouts come from MIT-licensed upstream keyboard projects.",
  },
];

export function Features() {
  return (
    <section id="features" className="py-24 sm:py-28">
      <div className="mx-auto w-full max-w-6xl px-5">
        <div className="mx-auto max-w-2xl text-center">
          <p className="section-kicker">Why FidelKeys</p>
          <h2 className="section-title">Small app. Serious typing.</h2>
          <p className="mt-4 text-[15px] leading-relaxed text-fog-400">
            Everything you need to type Amharic naturally on Windows — and nothing that phones home.
          </p>
        </div>

        <div className="mt-14 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {features.map(({ icon: Icon, title, body }) => (
            <article
              key={title}
              className="group rounded-2xl border border-white/[0.07] bg-white/[0.02] p-6 transition duration-300 hover:-translate-y-0.5 hover:border-mint-400/30 hover:bg-mint-400/[0.04]"
            >
              <span className="flex h-10 w-10 items-center justify-center rounded-xl border border-mint-400/20 bg-mint-400/10 text-mint-300">
                <Icon className="h-5 w-5" />
              </span>
              <h3 className="mt-5 font-display text-lg font-semibold tracking-tight text-fog-50">{title}</h3>
              <p className="mt-2 text-sm leading-relaxed text-fog-400">{body}</p>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
