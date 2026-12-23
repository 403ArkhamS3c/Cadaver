interface Step {
  label: string;
  accent: string;
  description: string;
}

const STEPS: readonly Step[] = [
  {
    label: "01 — Input Binary",
    accent: "text-primary",
    description: "Provide a PE32 or PE32+ executable via the web workbench or local CLI.",
  },
  {
    label: "02 — Parse PE Structure",
    accent: "text-cinema-cyan",
    description: "Cadaver safely decodes headers, sections, and data directories in Rust.",
  },
  {
    label: "03 — Perform Static Analysis",
    accent: "text-warning",
    description: "Inspects imports, strings, entropy, and static indicators without execution.",
  },
  {
    label: "04 — Review Evidence",
    accent: "text-primary",
    description: "Trace every finding to exact offsets and export structured reports.",
  },
];

export function HowItWorksSection() {
  return (
    <section id="how-it-works" className="scroll-mt-20 bg-cinema-bg border-b border-cinema-border py-2xl">
      <div className="max-w-[1280px] mx-auto px-xl flex flex-col gap-xl">
        <header className="flex flex-col gap-sm" data-reveal>
          <span className="font-mono text-mono-xs text-cinema-cyan uppercase">INVESTIGATION FLOW</span>
          <h2 className="font-display text-display-lg-mobile lg:text-display-lg text-cinema-text">
            How It Works
          </h2>
        </header>

        <ol className="relative grid grid-cols-1 md:grid-cols-4 gap-lg">
          {/* Animated connecting line between the four stages */}
          <div
            className="hidden md:block absolute top-1/2 left-[4%] right-[4%] h-px bg-gradient-to-r from-primary/50 via-cinema-cyan/40 to-primary/50"
            data-reveal
            aria-hidden="true"
          />
          {STEPS.map((step, i) => (
            <li
              key={step.label}
              className="relative bg-cinema-card border border-cinema-border rounded-md p-lg flex flex-col gap-sm"
              data-reveal
              style={{ "--reveal-delay": `${i * 140}ms` } as React.CSSProperties}
            >
              <span className={`font-mono text-mono-sm ${step.accent}`}>{step.label}</span>
              <p className="font-body text-body-sm text-cinema-muted">{step.description}</p>
            </li>
          ))}
        </ol>
      </div>
    </section>
  );
}
