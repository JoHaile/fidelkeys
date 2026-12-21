const stats = [
  { value: "~330 KB", label: "Single portable .exe" },
  { value: "0", label: "Network calls" },
  { value: "3", label: "Typing modes" },
  { value: "93", label: "Automated tests passing" },
];

export function Stats() {
  return (
    <section className="relative mx-auto w-full max-w-6xl px-5">
      <dl className="panel grid grid-cols-2 gap-y-8 px-6 py-8 sm:px-8 md:grid-cols-4 md:divide-x md:divide-white/[0.07] md:py-7">
        {stats.map((stat) => (
          <div key={stat.label} className="text-center md:px-4">
            <dt className="sr-only">{stat.label}</dt>
            <dd className="font-display text-3xl font-bold tracking-tight text-fog-50">{stat.value}</dd>
            <dd className="mt-1.5 text-xs font-medium tracking-wide text-fog-400">{stat.label}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
