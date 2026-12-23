import { Icon } from "./Icon";
import type { IconName } from "./Icon";

interface Capability {
  icon: IconName;
  accent: string;
  title: string;
  description: string;
}

const CAPABILITIES: readonly Capability[] = [
  {
    icon: "developerBoard",
    accent: "text-primary",
    title: "PE Structure Parsing",
    description:
      "Parses DOS, NT, COFF, and Optional headers plus Data Directories across PE32 and PE32+ executables.",
  },
  {
    icon: "viewColumn",
    accent: "text-cinema-cyan",
    title: "Section Analysis",
    description:
      "Measures virtual/raw size ratios, memory permissions, Shannon entropy, and structural anomalies per section.",
  },
  {
    icon: "hub",
    accent: "text-primary",
    title: "Import Inspection",
    description:
      "Enumerates imported DLLs and APIs, categorizing memory injection, persistence, and network primitives.",
  },
  {
    icon: "textSnippet",
    accent: "text-cinema-cyan",
    title: "String Extraction",
    description:
      "Extracts ASCII and UTF-16LE strings with exact file offsets, surfacing URLs, IPs, file paths, and registry keys.",
  },
  {
    icon: "flag",
    accent: "text-warning",
    title: "Static Indicators",
    description:
      "Evaluates suspicious binary traits with confidence levels, false-positive notes, and direct evidence links.",
  },
  {
    icon: "description",
    accent: "text-primary",
    title: "Structured Reporting",
    description:
      "Exports deterministic JSON and HTML reports for archival, triage pipelines, and team handoff.",
  },
];

export function CapabilitiesSection() {
  return (
    <section id="capabilities" className="scroll-mt-20 bg-cinema-surface border-b border-cinema-border py-2xl">
      <div className="max-w-[1280px] mx-auto px-xl flex flex-col gap-2xl">
        <header className="flex flex-col gap-sm max-w-2xl" data-reveal>
          <span className="font-mono text-mono-xs text-primary uppercase">CORE CAPABILITIES</span>
          <h2 className="font-display text-display-lg-mobile lg:text-display-lg text-cinema-text">
            Built for Binary Investigation
          </h2>
        </header>

        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-lg items-stretch">
          {CAPABILITIES.map((capability, i) => (
            <article
              key={capability.title}
              className="tilt-card bg-cinema-card border border-cinema-border rounded-md p-lg flex flex-col gap-md"
              data-reveal
              style={{ "--reveal-delay": `${(i % 3) * 100}ms` } as React.CSSProperties}
            >
              <Icon name={capability.icon} width="24" height="24" className={capability.accent} />
              <h3 className="font-headline text-headline-md text-cinema-text">{capability.title}</h3>
              <p className="font-body text-body-md text-cinema-muted">{capability.description}</p>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
