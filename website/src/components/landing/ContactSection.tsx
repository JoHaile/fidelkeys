import { site } from "@/lib/site";
import { ArrowUpRightIcon, MailIcon } from "@/components/icons";
import { ContactForm } from "./ContactForm";

export function ContactSection() {
  return (
    <section id="contact" className="relative py-24 sm:py-28">
      <div className="mx-auto grid w-full max-w-6xl items-start gap-12 px-5 lg:grid-cols-[0.8fr_1.2fr]">
        <div>
          <p className="section-kicker">Contact</p>
          <h2 className="section-title">Found a bug? Have an idea?</h2>
          <p className="mt-4 max-w-md text-[15px] leading-relaxed text-fog-400">
            Send a message and it lands straight in my inbox. Bug reports, layout suggestions, feature ideas
            and kind words are all welcome — I read everything.
          </p>

          <div className="mt-8 space-y-3">
            <a
              href={site.issues}
              target="_blank"
              rel="noreferrer"
              className="flex items-center justify-between gap-4 rounded-xl border border-white/[0.07] bg-white/[0.02] px-4 py-3.5 text-sm text-fog-200 transition hover:border-mint-400/30 hover:bg-mint-400/[0.04]"
            >
              <span>
                <span className="block font-semibold text-fog-50">GitHub Issues</span>
                <span className="mt-0.5 block text-xs text-fog-400">Public bug reports and feature requests</span>
              </span>
              <ArrowUpRightIcon className="h-4 w-4 shrink-0 text-fog-400" />
            </a>
            <a
              href={site.releases}
              target="_blank"
              rel="noreferrer"
              className="flex items-center justify-between gap-4 rounded-xl border border-white/[0.07] bg-white/[0.02] px-4 py-3.5 text-sm text-fog-200 transition hover:border-mint-400/30 hover:bg-mint-400/[0.04]"
            >
              <span>
                <span className="block font-semibold text-fog-50">Releases</span>
                <span className="mt-0.5 block text-xs text-fog-400">Download the latest FidelKeys.exe</span>
              </span>
              <ArrowUpRightIcon className="h-4 w-4 shrink-0 text-fog-400" />
            </a>
          </div>

          <p className="mt-6 flex items-start gap-2.5 text-xs leading-relaxed text-fog-500">
            <MailIcon className="mt-0.5 h-4 w-4 shrink-0" />
            Messages are private: only the site admin can read them, and your email is never shown publicly.
          </p>
        </div>

        <div className="panel p-6 sm:p-8">
          <ContactForm />
        </div>
      </div>
    </section>
  );
}
