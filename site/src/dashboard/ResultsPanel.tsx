import { useMemo } from "react";
import { api, type Report, type Severity } from "./api";

interface ResultsPanelProps {
  report: Report;
  jobId: string;
}

const SEVERITY_STYLE: Record<Severity, string> = {
  info: "border-cinema-cyan/50 text-cinema-cyan",
  low: "border-primary/50 text-primary",
  medium: "border-warning/50 text-warning",
  high: "border-critical/60 text-critical",
};

const SEVERITY_ORDER: Record<Severity, number> = {
  high: 0,
  medium: 1,
  low: 2,
  info: 3,
};

/**
 * Renders the report document the server returned — the same structure
 * `cadaver analyze --format json` produces. Every number is the engine's.
 */
export function ResultsPanel({ report, jobId }: ResultsPanelProps) {
  const { file, analysis } = report;

  const indicators = useMemo(
    () =>
      [...analysis.indicators].sort(
        (a, b) => SEVERITY_ORDER[a.severity] - SEVERITY_ORDER[b.severity],
      ),
    [analysis.indicators],
  );

  const maxEntropy = useMemo(
    () => Math.max(1, ...analysis.section_entropy.map((s) => s.entropy)),
    [analysis.section_entropy],
  );

  return (
    <div className="flex flex-col gap-lg">
      {/* --- file facts ---------------------------------------------------- */}
      <div className="rounded-md border border-cinema-border bg-cinema-card p-lg">
        <div className="flex flex-wrap items-start justify-between gap-md mb-md">
          <div className="min-w-0">
            <h2 className="font-display text-headline-md text-cinema-text break-all">
              {file.path}
            </h2>
            <p className="font-mono text-mono-xs text-cinema-muted mt-xs">
              {file.format} · {file.machine} · {file.sections} section
              {file.sections === 1 ? "" : "s"} · entry {file.entry_point}
            </p>
          </div>
          <div className="flex gap-sm flex-shrink-0">
            <a
              href={api.reportDownloadUrl(jobId, "json")}
              className="inline-flex items-center gap-xs px-md py-sm rounded-sm border border-cinema-border font-mono text-mono-xs text-cinema-text hover:border-cinema-cyan transition-colors"
              download
            >
              JSON
            </a>
            <a
              href={api.reportDownloadUrl(jobId, "html")}
              className="inline-flex items-center gap-xs px-md py-sm rounded-sm border border-cinema-border font-mono text-mono-xs text-cinema-text hover:border-cinema-cyan transition-colors"
              download
            >
              HTML
            </a>
          </div>
        </div>
        <dl className="grid grid-cols-1 sm:grid-cols-2 gap-sm font-mono text-mono-xs">
          <Fact label="size" value={`${file.size.toLocaleString()} bytes`} />
          <Fact label="sha256" value={file.sha256} mono />
        </dl>
      </div>

      {/* --- indicators ------------------------------------------------------ */}
      <div className="rounded-md border border-cinema-border bg-cinema-card p-lg">
        <h2 className="font-display text-headline-md text-cinema-text mb-md">
          Indicators{" "}
          <span className="font-mono text-mono-sm text-cinema-muted">
            ({indicators.length})
          </span>
        </h2>
        {indicators.length === 0 ? (
          <p className="font-mono text-mono-sm text-cinema-muted">
            No indicators reported.
          </p>
        ) : (
          <ul className="flex flex-col gap-sm">
            {indicators.map((ind, i) => (
              <li
                key={`${ind.id}-${i}`}
                className="rounded-sm border border-cinema-border bg-cinema-surface p-md"
              >
                <div className="flex items-center gap-sm flex-wrap">
                  <span
                    className={`px-sm py-xs rounded-xs border font-mono text-mono-xs uppercase ${SEVERITY_STYLE[ind.severity]}`}
                  >
                    {ind.severity}
                  </span>
                  <span className="font-mono text-mono-xs text-cinema-muted">
                    {ind.id}
                  </span>
                </div>
                <p className="font-body text-body-sm text-cinema-text mt-xs">
                  {ind.message}
                </p>
                {ind.evidence.length > 0 && (
                  <ul className="mt-xs flex flex-col gap-1">
                    {ind.evidence.map((ev, j) => (
                      <li
                        key={j}
                        className="font-mono text-mono-xs text-cinema-muted break-all"
                      >
                        → {ev}
                      </li>
                    ))}
                  </ul>
                )}
              </li>
            ))}
          </ul>
        )}
      </div>

      {/* --- section entropy -------------------------------------------------- */}
      <div className="rounded-md border border-cinema-border bg-cinema-card p-lg">
        <h2 className="font-display text-headline-md text-cinema-text mb-md">
          Section entropy
        </h2>
        <ul className="flex flex-col gap-sm">
          {analysis.section_entropy.map((s) => (
            <li key={s.name} className="flex items-center gap-md">
              <span className="font-mono text-mono-sm text-cinema-text w-24 truncate flex-shrink-0">
                {s.name}
              </span>
              <span className="flex-1 h-3 bg-cinema-bg rounded-xs overflow-hidden border border-cinema-border">
                <span
                  className={`block h-full ${entropyColor(s.entropy)}`}
                  style={{
                    width: `${Math.round((s.entropy / maxEntropy) * 100)}%`,
                  }}
                />
              </span>
              <span className="font-mono text-mono-xs text-cinema-muted w-28 text-right flex-shrink-0">
                {s.entropy.toFixed(4)} · {s.size.toLocaleString()} B
              </span>
            </li>
          ))}
        </ul>
      </div>

      {/* --- imports + anomalies ---------------------------------------------- */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-lg">
        <div className="rounded-md border border-cinema-border bg-cinema-card p-lg">
          <h2 className="font-display text-headline-md text-cinema-text mb-md">
            Imports{" "}
            <span className="font-mono text-mono-sm text-cinema-muted">
              ({analysis.imports.dlls.length} dll)
            </span>
          </h2>
          {analysis.imports.warnings.length > 0 && (
            <ul className="mb-sm">
              {analysis.imports.warnings.map((w, i) => (
                <li key={i} className="font-mono text-mono-xs text-warning">
                  ⚠ {w}
                </li>
              ))}
            </ul>
          )}
          {analysis.imports.dlls.length === 0 ? (
            <p className="font-mono text-mono-sm text-cinema-muted">
              No imports found.
            </p>
          ) : (
            <ul className="flex flex-col gap-xs max-h-72 overflow-y-auto">
              {analysis.imports.dlls.map((dll) => (
                <li key={dll.name} className="font-mono text-mono-xs">
                  <span className="text-cinema-cyan">{dll.name}</span>{" "}
                  <span className="text-cinema-muted">
                    ({dll.functions.length})
                  </span>
                  <span className="text-cinema-muted/80 block break-all">
                    {dll.functions.join(", ")}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div className="rounded-md border border-cinema-border bg-cinema-card p-lg">
          <h2 className="font-display text-headline-md text-cinema-text mb-md">
            Anomalies{" "}
            <span className="font-mono text-mono-sm text-cinema-muted">
              ({analysis.anomalies.length})
            </span>
          </h2>
          {analysis.anomalies.length === 0 ? (
            <p className="font-mono text-mono-sm text-cinema-muted">
              None reported.
            </p>
          ) : (
            <ul className="flex flex-col gap-xs">
              {analysis.anomalies.map((a, i) => (
                <li key={i} className="font-mono text-mono-xs text-cinema-text">
                  · {a}
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>

      {/* --- strings ----------------------------------------------------------- */}
      <div className="rounded-md border border-cinema-border bg-cinema-card p-lg">
        <h2 className="font-display text-headline-md text-cinema-text mb-md">
          Strings{" "}
          <span className="font-mono text-mono-sm text-cinema-muted">
            ({analysis.strings.length})
          </span>
        </h2>
        <div className="max-h-72 overflow-y-auto rounded-sm border border-cinema-border bg-cinema-surface p-md">
          <table className="w-full font-mono text-mono-xs">
            <tbody>
              {analysis.strings.map((s, i) => (
                <tr key={i}>
                  <td className="text-cinema-muted w-24 pr-md align-top">
                    0x{s.offset.toString(16)}
                  </td>
                  <td className="text-cinema-text break-all">{s.value}</td>
                  <td className="text-cinema-muted w-16 text-right align-top">
                    {s.encoding}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}

function Fact({ label, value, mono }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="flex gap-sm min-w-0">
      <dt className="text-cinema-muted uppercase flex-shrink-0">{label}</dt>
      <dd
        className={`text-cinema-text min-w-0 break-all ${mono ? "" : ""}`}
      >
        {value}
      </dd>
    </div>
  );
}

function entropyColor(entropy: number): string {
  if (entropy >= 7.0) return "bg-critical";
  if (entropy >= 6.0) return "bg-warning";
  return "bg-primary";
}
