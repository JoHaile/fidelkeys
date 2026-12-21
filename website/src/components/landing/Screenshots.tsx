const shots = [
  {
    src: "/shots/panel-layouts.png",
    alt: "Layouts page with the key map browser",
    title: "Layouts",
    caption: "Compare the two layouts, set either as the hotkey default, and search the full key map by key, Ethiopic character or Latin output.",
  },
  {
    src: "/shots/panel-hotkey.png",
    alt: "Hotkey page with the shortcut recorder",
    title: "Hotkey",
    caption: "Click Change and press a new shortcut, or reset to Ctrl+Shift+Space. Combinations Windows already owns show a warning.",
  },
  {
    src: "/shots/panel-behavior.png",
    alt: "Behavior page with the pause-commit delay slider and toggles",
    title: "Behavior",
    caption: "Drag the pause-commit delay from 200 to 1000 ms, toggle click-to-commit and notifications, and choose whether FidelKeys starts with Windows.",
  },
  {
    src: "/shots/panel-about.png",
    alt: "About page with version, privacy summary and settings folder buttons",
    title: "About",
    caption: "Version, the privacy summary, and one-click buttons to open the settings folder or settings.txt.",
  },
];

export function Screenshots() {
  return (
    <section id="screenshots" className="relative py-24 sm:py-28">
      <div className="mx-auto w-full max-w-6xl px-5">
        <div className="mx-auto max-w-2xl text-center">
          <p className="section-kicker">Control panel</p>
          <h2 className="section-title">A panel that respects your desktop.</h2>
          <p className="mt-4 text-[15px] leading-relaxed text-fog-400">
            The panel lives in the same FidelKeys process — it is not a second app. Dark Windows 11 title bar,
            rounded cards, crisp at any DPI, and animations that follow your Windows settings.
          </p>
        </div>

        <div className="mt-14 grid gap-6 md:grid-cols-2">
          {shots.map((shot) => (
            <figure key={shot.title} className="group">
              <div className="overflow-hidden rounded-2xl border border-white/[0.07] bg-night-900 shadow-[0_24px_60px_-30px_rgba(0,0,0,0.9)] transition duration-300 group-hover:border-mint-400/25">
                <img
                  src={shot.src}
                  alt={shot.alt}
                  width={1000}
                  height={760}
                  loading="lazy"
                  className="block h-auto w-full"
                />
              </div>
              <figcaption className="mt-4 px-1">
                <span className="font-display text-base font-semibold tracking-tight text-fog-50">{shot.title}</span>
                <span className="mt-1 block text-[13px] leading-relaxed text-fog-400">{shot.caption}</span>
              </figcaption>
            </figure>
          ))}
        </div>
      </div>
    </section>
  );
}
