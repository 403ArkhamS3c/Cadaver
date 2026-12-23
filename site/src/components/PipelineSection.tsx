import { Icon } from "./Icon";
import type { IconName } from "./Icon";

interface Stage {
  id: string;
  label: string;
  title: string;
  accent: string;
  codeClass: string;
  icon: IconName;
  lines: readonly string[];
  description: string;
  highlighted?: boolean;
}

const STAGES: readonly Stage[] = [
  {
    id: "stage-01",
    label: "STAGE 01",
    title: "BINARY INPUT",
    accent: "text-primary",
    codeClass: "text-cinema-muted",
    icon: "dataArray",
    lines: ["4D 5A 90 00 03 00 00 00", "04 00 00 00 FF FF 00 00", "B8 00 00 00 00 00 00 00"],
    description: "Untrusted PE bytes hashed and validated without execution.",
  },
  {
    id: "stage-02",
    label: "STAGE 02",
    title: "PE PARSING",
    accent: "text-cinema-cyan",
    codeClass: "text-cinema-cyan",
    icon: "accountTree",
    lines: ["DOS_HEADER -> 0x5A4D", "COFF_MACHINE -> AMD64", "SECTIONS -> .text .rsrc"],
    description: "Extracts headers, data directories, and section geometry.",
  },
  {
    id: "stage-03",
    label: "STAGE 03",
    title: "STATIC ANALYSIS",
    accent: "text-warning",
    codeClass: "text-warning",
    icon: "hub",
    lines: ["IAT: imported APIs", "STR: ASCII / UTF-16LE", "ENTROPY: per section"],
    description: "Inspects imported APIs, ASCII/UTF-16 strings, and entropy.",
  },
  {
    id: "stage-04",
    label: "STAGE 04",
    title: "EVIDENCE & REPORTS",
    accent: "text-primary",
    codeClass: "text-primary",
    icon: "factCheck",
    lines: ["FINDING: traceable indicator", "TRACE: exact file offset", "OUTPUT: JSON / HTML"],
    description: "Produces traceable findings and structured forensic reports.",
    highlighted: true,
  },
];

export function PipelineSection() {
  return (
    <section id="pipeline" className="scroll-mt-20 bg-cinema-bg tech-grid-bg border-b border-cinema-border py-2xl">
      <div className="max-w-[1280px] mx-auto px-xl flex flex-col gap-2xl">
        <header className="flex flex-col gap-sm max-w-2xl" data-reveal>
          <span className="font-mono text-mono-xs text-cinema-cyan uppercase">STATIC ANALYSIS PIPELINE</span>
          <h2 className="font-display text-display-lg-mobile lg:text-display-lg text-cinema-text">
            From Binary Structure to Evidence.
          </h2>
        </header>

        {/* Connecting line between stages (hidden on mobile) */}
        <div className="relative">
          <div
            className="hidden lg:block absolute top-[92px] left-[8%] right-[8%] h-px bg-gradient-to-r from-primary/10 via-primary/40 to-primary/10 origin-left"
            data-reveal
            aria-hidden="true"
          />
          <div className="relative grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-lg">
            {STAGES.map((stage, i) => (
              <div
                key={stage.id}
                className={`bg-cinema-card rounded-md p-lg flex flex-col gap-md transition-colors duration-100 ${
                  stage.highlighted ? "border border-primary" : "border border-cinema-border hover:border-primary"
                }`}
                data-reveal
                style={{ "--reveal-delay": `${i * 120}ms` } as React.CSSProperties}
              >
                <div className="flex items-center justify-between">
                  <span className={`font-mono text-mono-xs ${stage.accent}`}>{stage.label}</span>
                  <Icon name={stage.icon} width="18" height="18" className={stage.accent} />
                </div>
                <h3 className="font-headline text-headline-sm text-cinema-text">{stage.title}</h3>
                <div
                  className={`p-sm rounded-xs bg-cinema-bg border border-cinema-border font-mono text-mono-xs leading-relaxed ${stage.codeClass}`}
                >
                  {stage.lines.map((line) => (
                    <div key={line}>{line}</div>
                  ))}
                </div>
                <p className="font-body text-body-sm text-cinema-muted">{stage.description}</p>
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
