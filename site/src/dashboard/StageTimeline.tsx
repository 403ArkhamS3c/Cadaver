import type { NoticeEvent } from "./api";

type StageState = "pending" | "active" | "done";

interface StageTimelineProps {
  stages: Map<number, StageState>;
  /** Names from the engine's stage_start events; empty until they arrive. */
  names: Map<number, string>;
  notices: NoticeEvent[];
}

/**
 * The 8-stage live timeline. Stage names come from the server's wire
 * events (the engine's own Stage vocabulary); the static list is only a
 * label for stages whose event has not arrived yet — or history entries
 * replayed without their event stream.
 */
export function StageTimeline({ stages, names, notices }: StageTimelineProps) {
  // Render in stage order; a stage absent from the map is still pending.
  const ordered = [...stages.entries()].sort((a, b) => a[0] - b[0]);

  return (
    <div className="rounded-md border border-cinema-border bg-cinema-card p-lg flex flex-col gap-md">
      <div className="flex items-center justify-between">
        <h2 className="font-display text-headline-md text-cinema-text">
          Pipeline
        </h2>
        <span className="font-mono text-mono-xs text-cinema-muted uppercase">
          live · sse
        </span>
      </div>

      <ol className="flex flex-col gap-sm" aria-label="Analysis stages">
        {ordered.map(([index, state]) => {
          // Wire events carry the name/category when the stage has started;
          // before that we only know the index (server names are the source
          // of truth, never invented client-side).
          return (
            <li key={index} className="flex items-center gap-sm">
              <StageDot state={state} />
              <span
                className={`font-mono text-mono-sm ${
                  state === "active"
                    ? "text-primary"
                    : state === "done"
                      ? "text-cinema-text"
                      : "text-cinema-muted/70"
                }`}
              >
                {index.toString().padStart(2, "0")}
              </span>
              <span
                className={`font-mono text-mono-sm truncate ${
                  state === "active"
                    ? "text-primary"
                    : state === "done"
                      ? "text-cinema-text"
                      : "text-cinema-muted/70"
                }`}
                data-stage-index={index}
              >
                {names.get(index) ?? stageName(index)}
              </span>
            </li>
          );
        })}
      </ol>

      {notices.length > 0 && (
        <div className="border-t border-cinema-border pt-md flex flex-col gap-xs max-h-52 overflow-y-auto">
          <span className="font-mono text-mono-xs text-cinema-muted uppercase">
            notices
          </span>
          {notices.map((n, i) => (
            <p
              key={i}
              className={`font-mono text-mono-xs break-words ${
                n.level === "warn" ? "text-warning" : "text-cinema-muted"
              }`}
            >
              <span aria-hidden="true">
                {n.level === "warn" ? "⚠ " : "· "}
              </span>
              {n.message}
            </p>
          ))}
        </div>
      )}
    </div>
  );
}

function StageDot({ state }: { state: StageState }) {
  if (state === "active") {
    return (
      <span
        className="w-3 h-3 rounded-full bg-primary animate-pulse flex-shrink-0"
        aria-label="running"
      />
    );
  }
  if (state === "done") {
    return (
      <span
        className="w-3 h-3 rounded-full bg-primary/80 flex-shrink-0"
        aria-label="done"
      />
    );
  }
  return (
    <span
      className="w-3 h-3 rounded-full border border-cinema-border flex-shrink-0"
      aria-label="pending"
    />
  );
}

/**
 * Fallback labels shown until the server's stage_start event arrives with
 * the engine's real name. Kept in sync with `TOTAL_STAGES = 8` in the
 * engine (src/loader/event.rs); the wire event always wins when present.
 */
const STAGE_FALLBACK = [
  "FILE IDENTIFICATION",
  "PE STRUCTURE ANALYSIS",
  "IMPORT ANALYSIS",
  "STRING ANALYSIS",
  "ENTROPY ANALYSIS",
  "STRUCTURAL ANOMALY ANALYSIS",
  "INDICATOR CORRELATION",
  "REPORT GENERATION",
];

function stageName(index: number): string {
  return STAGE_FALLBACK[index - 1] ?? `STAGE ${index}`;
}
