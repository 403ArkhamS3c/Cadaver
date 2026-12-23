import { Icon } from "./Icon";
import { TerminalPreview } from "./TerminalPreview";

function FeatureList({ items }: { items: readonly string[] }) {
  return (
    <ul className="grid grid-cols-1 sm:grid-cols-2 gap-sm font-body text-body-sm text-cinema-text">
      {items.map((item) => (
        <li key={item} className="flex items-center gap-sm">
          <Icon name="check" width="16" height="16" className="text-primary shrink-0" />
          <span>{item}</span>
        </li>
      ))}
    </ul>
  );
}

const DASHBOARD_FEATURES = [
  "Upload PE samples",
  "Explore binary structures",
  "Inspect analysis findings",
  "Investigate suspicious indicators",
  "Generate reports",
] as const;

const CLI_FEATURES = [
  "Local binary inspection",
  "Direct terminal execution",
  "JSON and HTML reports",
  "Scriptable workflows",
  "No web dashboard required",
] as const;

export function UsageSection() {
  return (
    <section id="workflows" className="scroll-mt-20 bg-cinema-surface border-b border-cinema-border py-2xl">
      <div className="max-w-[1280px] mx-auto px-xl flex flex-col gap-2xl">
        <header className="flex flex-col gap-sm max-w-2xl" data-reveal>
          <span className="font-mono text-mono-xs text-primary uppercase">ONE ENGINE. TWO WORKFLOWS.</span>
          <h2 className="font-display text-display-lg-mobile lg:text-display-lg text-cinema-text">
            Choose Your Workflow
          </h2>
          <p className="font-body text-headline-sm text-cinema-muted font-normal">
            One analysis engine. Two ways to investigate.
          </p>
        </header>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-xl items-stretch">
          {/* LEFT PANEL — DASHBOARD */}
          <article
            className="tilt-card bg-cinema-card border border-cinema-border rounded-md p-xl flex flex-col justify-between gap-xl"
            data-reveal
            style={{ "--reveal-delay": "0ms" } as React.CSSProperties}
          >
            <div className="flex flex-col gap-lg">
              <div className="flex items-center justify-between gap-md">
                <span className="font-mono text-mono-md text-cinema-cyan">01</span>
                <span className="px-sm py-xs rounded-xs bg-cinema-elevated border border-cinema-cyan text-cinema-cyan font-mono text-mono-xs uppercase">
                  WEB INTERFACE · PREVIEW
                </span>
              </div>
              <div className="flex flex-col gap-sm">
                <h3 className="font-display text-display-md text-cinema-text">Visual Investigation</h3>
                <p className="font-body text-body-md text-cinema-muted">
                  Analyze and investigate Windows PE binaries through an interactive visual environment.
                </p>
              </div>

              {/* Miniature forensic dashboard preview — illustrative UI, not a live result */}
              <div className="rounded-sm bg-cinema-bg border border-cinema-border p-md flex flex-col gap-md" aria-hidden="true">
                <div className="flex items-center justify-between border-b border-cinema-border pb-sm">
                  <span className="font-mono text-mono-xs text-cinema-text">sample.exe</span>
                  <span className="px-xs py-xs rounded-xs bg-cinema-elevated border border-primary text-primary font-mono text-mono-xs">
                    PREVIEW
                  </span>
                </div>
                <div className="grid grid-cols-3 gap-sm font-mono text-mono-xs">
                  <div className="p-sm rounded-xs bg-cinema-card border border-cinema-border">
                    <div className="text-cinema-muted">ARCH</div>
                    <div className="text-cinema-cyan">PE32+</div>
                  </div>
                  <div className="p-sm rounded-xs bg-cinema-card border border-cinema-border">
                    <div className="text-cinema-muted">SECTIONS</div>
                    <div className="text-cinema-text">—</div>
                  </div>
                  <div className="p-sm rounded-xs bg-cinema-card border border-cinema-border">
                    <div className="text-cinema-muted">INDICATORS</div>
                    <div className="text-warning">—</div>
                  </div>
                </div>
                <div className="border border-cinema-border rounded-xs overflow-hidden font-mono text-mono-xs">
                  <div className="grid grid-cols-3 bg-cinema-elevated px-sm py-xs text-cinema-muted border-b border-cinema-border">
                    <span>SECTION</span>
                    <span>ENTROPY</span>
                    <span>PERMS</span>
                  </div>
                  <div className="grid grid-cols-3 px-sm py-xs text-cinema-muted">
                    <span>.text</span>
                    <span>—</span>
                    <span>—</span>
                  </div>
                  <div className="grid grid-cols-3 px-sm py-xs text-cinema-muted">
                    <span>.rsrc</span>
                    <span>—</span>
                    <span>—</span>
                  </div>
                </div>
                <p className="font-mono text-mono-xs text-cinema-muted">
                  Dashboard not connected — no analysis is performed in this preview.
                </p>
              </div>

              <FeatureList items={DASHBOARD_FEATURES} />
            </div>

            <div className="pt-md border-t border-cinema-border">
              <span
                className="inline-flex items-center justify-center gap-sm w-full sm:w-auto px-xl py-md rounded-sm bg-cinema-elevated text-cinema-muted border border-cinema-border font-label text-label-lg cursor-not-allowed"
                aria-disabled="true"
                title="The visual dashboard is under development. Use the CLI for analysis today."
              >
                <span>Explore Dashboard — Coming Soon</span>
                <Icon name="arrowForward" width="16" height="16" />
              </span>
            </div>
          </article>

          {/* RIGHT PANEL — CLI */}
          <article
            className="tilt-card bg-cinema-card border border-cinema-border rounded-md p-xl flex flex-col justify-between gap-xl"
            data-reveal
            style={{ "--reveal-delay": "90ms" } as React.CSSProperties}
          >
            <div className="flex flex-col gap-lg">
              <div className="flex items-center justify-between gap-md">
                <span className="font-mono text-mono-md text-primary">02</span>
                <span className="px-sm py-xs rounded-xs bg-cinema-elevated border border-primary text-primary font-mono text-mono-xs uppercase">
                  LOCAL ENVIRONMENT
                </span>
              </div>
              <div className="flex flex-col gap-sm">
                <h3 className="font-display text-display-md text-cinema-text">Local Analysis</h3>
                <p className="font-body text-body-md text-cinema-muted">
                  Install Cadaver on your own computer and run static analysis directly from your
                  terminal. Execution happens locally — never in a browser.
                </p>
              </div>

              <TerminalPreview />

              <FeatureList items={CLI_FEATURES} />
            </div>

            <div className="pt-md border-t border-cinema-border">
              <a
                href="https://github.com/403ArkhamS3c/Cadaver"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center justify-center gap-sm w-full sm:w-auto px-xl py-md rounded-sm bg-cinema-elevated text-cinema-text border border-cinema-border hover:border-primary font-label text-label-lg transition-colors duration-100"
              >
                <span>View on GitHub</span>
                <Icon name="openInNew" width="16" height="16" />
              </a>
            </div>
          </article>
        </div>
      </div>
    </section>
  );
}
