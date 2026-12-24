import { useCallback, useEffect, useRef, useState } from "react";
import {
  api,
  ApiError,
  type HistorySummary,
  type NoticeEvent,
  type Report,
  type WireEvent,
} from "./api";
import { Dropzone } from "./Dropzone";
import { StageTimeline } from "./StageTimeline";
import { ResultsPanel } from "./ResultsPanel";
import { HistoryPanel } from "./HistoryPanel";
import { Icon } from "../components/Icon";

type Phase =
  | { kind: "idle" }
  | { kind: "uploading"; filename: string }
  | { kind: "running"; filename: string; jobId: string }
  | { kind: "done"; jobId: string; report: Report }
  | { kind: "error"; message: string };

interface RunState {
  stages: Map<number, "pending" | "active" | "done">;
  /** Stage names as emitted by the engine's stage_start events (source of truth). */
  names: Map<number, string>;
  notices: NoticeEvent[];
}

const EMPTY_RUN: RunState = {
  stages: new Map(),
  names: new Map(),
  notices: [],
};

/**
 * The dashboard: upload a PE sample, watch the real 8-stage pipeline over
 * SSE, inspect the resulting report, browse local history.
 *
 * Analysis runs in `cadaver serve` on this machine — the browser only
 * renders events the engine actually emitted.
 */
export function Dashboard() {
  const [phase, setPhase] = useState<Phase>({ kind: "idle" });
  const [run, setRun] = useState<RunState>(EMPTY_RUN);
  const [history, setHistory] = useState<HistorySummary[]>([]);
  const [health, setHealth] = useState<"checking" | "ok" | "down">("checking");
  const [healthVersion, setHealthVersion] = useState("");
  const [dragOver, setDragOver] = useState(false);
  const abortRef = useRef<AbortController | null>(null);

  // Liveness + initial history (a down server is shown honestly, not faked).
  useEffect(() => {
    const ctrl = new AbortController();
    (async () => {
      try {
        const h = await api.health(ctrl.signal);
        setHealth("ok");
        setHealthVersion(h.version);
        const list = await api.history(ctrl.signal);
        setHistory(list);
      } catch {
        setHealth("down");
      }
    })();
    return () => ctrl.abort();
  }, []);

  const refreshHistory = useCallback(async () => {
    try {
      setHistory(await api.history());
    } catch {
      /* server went away mid-session; keep the stale list */
    }
  }, []);

  const startAnalysis = useCallback(
    async (file: File) => {
      abortRef.current?.abort();
      const ctrl = new AbortController();
      abortRef.current = ctrl;

      // Reset the timeline: stage 1..8 all pending.
      const stages = new Map<number, "pending" | "active" | "done">();
      for (let i = 1; i <= 8; i++) stages.set(i, "pending");
      setRun({ stages, names: new Map(), notices: [] });
      setPhase({ kind: "uploading", filename: file.name });

      try {
        const job = await api.upload(file, ctrl.signal);
        setPhase({ kind: "running", filename: file.name, jobId: job.id });

        let report: Report | null = null;
        let failure: string | null = null;

        for await (const payload of api.events(job.id, ctrl.signal)) {
          if ("type" in payload) {
            switch (payload.type) {
              case "report":
                report = payload.report;
                break;
              case "error":
                failure = payload.error;
                break;
              case "done":
                break;
              default:
                break;
            }
          } else {
            applyWireEvent(payload, setRun);
          }
        }

        if (report) {
          // Mark any stages the stream may have skipped as done.
          setRun((prev) => {
            const stages = new Map(prev.stages);
            for (const [k, v] of stages) if (v !== "done") stages.set(k, "done");
            return { ...prev, stages };
          });
          setPhase({ kind: "done", jobId: job.id, report });
          void refreshHistory();
        } else {
          setPhase({
            kind: "error",
            message: failure ?? "stream ended without a report",
          });
        }
      } catch (err) {
        if (err instanceof DOMException && err.name === "AbortError") return;
        setPhase({
          kind: "error",
          message: err instanceof ApiError ? err.message : String(err),
        });
      }
    },
    [refreshHistory],
  );

  const loadHistoryEntry = useCallback(async (id: string) => {
    try {
      const entry = await api.historyEntry(id);
      const stages = new Map<number, "pending" | "active" | "done">();
      for (let i = 1; i <= 8; i++) stages.set(i, "done");
      setRun({ stages, names: new Map(), notices: [] });
      setPhase({ kind: "done", jobId: id, report: entry.report });
    } catch (err) {
      setPhase({
        kind: "error",
        message: err instanceof ApiError ? err.message : String(err),
      });
    }
  }, []);

  const reset = useCallback(() => {
    abortRef.current?.abort();
    setPhase({ kind: "idle" });
    setRun(EMPTY_RUN);
  }, []);

  const busy = phase.kind === "uploading" || phase.kind === "running";

  return (
    <div className="min-h-screen flex flex-col tech-grid-bg">
      {/* --- top bar ------------------------------------------------------- */}
      <header className="border-b border-cinema-border bg-cinema-bg/95 backdrop-blur-sm sticky top-0 z-40">
        <div className="max-w-[1280px] mx-auto px-xl py-md flex items-center justify-between gap-md">
          <div className="flex items-center gap-sm">
            <a href="/" aria-label="Cadaver home" className="text-primary">
              <Icon name="developerBoard" width="22" height="22" />
            </a>
            <span className="font-display font-semibold text-cinema-text tracking-wide">
              CADAVER
            </span>
            <span className="font-mono text-mono-xs text-cinema-muted px-sm py-xs rounded-xs border border-cinema-border">
              DASHBOARD
            </span>
          </div>
          <div className="flex items-center gap-md">
            <span
              className={`flex items gap-xs font-mono text-mono-xs ${
                health === "ok"
                  ? "text-primary"
                  : health === "down"
                    ? "text-critical"
                    : "text-cinema-muted"
              }`}
              title={
                health === "ok"
                  ? `cadaver serve v${healthVersion} on this machine`
                  : health === "down"
                    ? "cadaver serve is not reachable"
                    : "checking…"
              }
            >
              <span
                className={`w-2 h-2 rounded-full ${
                  health === "ok"
                    ? "bg-primary"
                    : health === "down"
                      ? "bg-critical"
                      : "bg-cinema-muted"
                }`}
                aria-hidden="true"
              />
              {health === "ok"
                ? `LOCAL · v${healthVersion}`
                : health === "down"
                  ? "SERVER DOWN"
                  : "…"}
            </span>
            <a
              href="/"
              className="font-mono text-mono-xs text-cinema-muted hover:text-cinema-text transition-colors"
            >
              ← landing
            </a>
          </div>
        </div>
      </header>

      {/* --- server-down notice -------------------------------------------- */}
      {health === "down" && (
        <div
          role="alert"
          className="border-b border-critical/40 bg-critical/10 px-xl py-sm"
        >
          <div className="max-w-[1280px] mx-auto font-mono text-mono-sm text-critical">
            cadaver serve is not reachable — start it with{" "}
            <code className="px-xs rounded-xs bg-cinema-bg border border-cinema-border text-cinema-text">
              cadaver serve
            </code>{" "}
            and reload this page. Analysis never runs in the browser.
          </div>
        </div>
      )}

      <main className="flex-1 max-w-[1280px] w-full mx-auto px-xl py-xl">
        {health === "down" ? (
          <GettingStarted />
        ) : (
          <div className="grid grid-cols-1 lg:grid-cols-12 gap-xl items-start">
            {/* --- left: upload + timeline ---------------------------------- */}
            <section className="lg:col-span-5 flex flex-col gap-lg">
              <Dropzone
                disabled={busy}
                dragOver={dragOver}
                onDragOver={setDragOver}
                onFile={startAnalysis}
                busy={busy}
                filename={phase.kind === "uploading" || phase.kind === "running" ? phase.filename : null}
              />

              {(busy || phase.kind === "done" || phase.kind === "error") && (
                <StageTimeline
                  stages={run.stages}
                  names={run.names}
                  notices={run.notices}
                />
              )}

              {(phase.kind === "error" || (phase.kind === "done" && false)) && (
                <div
                  role="alert"
                  className="rounded-md border border-critical/50 bg-critical/10 p-lg flex flex-col gap-sm"
                >
                  <span className="font-mono text-mono-sm text-critical uppercase">
                    Analysis failed
                  </span>
                  <p className="font-mono text-mono-sm text-cinema-text break-words">
                    {phase.kind === "error" ? phase.message : ""}
                  </p>
                  <button
                    onClick={reset}
                    className="self-start font-label text-label-sm px-md py-sm rounded-sm border border-cinema-border text-cinema-text hover:border-cinema-cyan transition-colors"
                  >
                    Try another file
                  </button>
                </div>
              )}

              {phase.kind === "idle" && (
                <div className="rounded-md border border-cinema-border bg-cinema-card p-lg font-mono text-mono-sm text-cinema-muted">
                  The sample is analyzed by{" "}
                  <span className="text-cinema-cyan">cadaver serve</span> on this
                  machine. Files are removed right after analysis; only the
                  report is kept in your local history.
                </div>
              )}
            </section>

            {/* --- right: results / history --------------------------------- */}
            <section className="lg:col-span-7 flex flex-col gap-lg">
              {phase.kind === "done" && (
                <ResultsPanel report={phase.report} jobId={phase.jobId} />
              )}
              <div className="rounded-md border border-cinema-border bg-cinema-card p-lg">
                <div className="flex items-center justify-between mb-sm">
                  <h2 className="font-display text-headline-md text-cinema-text">
                    Local history
                  </h2>
                  {phase.kind === "done" && (
                    <button
                      onClick={reset}
                      className="font-label text-label-sm px-md py-sm rounded-sm border border-cinema-border text-cinema-text hover:border-cinema-cyan transition-colors"
                    >
                      Analyze another
                    </button>
                  )}
                </div>
                <HistoryPanel
                  entries={history}
                  onOpen={loadHistoryEntry}
                  disabled={busy}
                />
              </div>
            </section>
          </div>
        )}
      </main>

      <footer className="border-t border-cinema-border py-md">
        <div className="max-w-[1280px] mx-auto px-xl flex flex-wrap justify-between gap-sm font-mono text-mono-xs text-cinema-muted">
          <span>Static analysis only — samples are never executed.</span>
          <span>cadaver serve · 127.0.0.1</span>
        </div>
      </footer>
    </div>
  );
}

/** Fold one wire event into the timeline state. */
function applyWireEvent(
  ev: WireEvent,
  setRun: React.Dispatch<React.SetStateAction<RunState>>,
) {
  setRun((prev) => {
    const stages = new Map(prev.stages);
    const names = prev.names;
    const notices = prev.notices;
    if (ev.type === "stage_start") {
      // Everything before this stage is finished.
      for (const [i, v] of stages) {
        if (i < ev.index && v !== "done") stages.set(i, "done");
      }
      stages.set(ev.index, "active");
      names.set(ev.index, ev.name); // engine's own stage vocabulary
      return { stages, names, notices };
    }
    if (ev.type === "stage_end") {
      stages.set(ev.index, "done");
      names.set(ev.index, ev.name);
      return { stages, names, notices };
    }
    // notice — cap the feed so a huge file cannot grow it unbounded
    const capped =
      notices.length >= 200
        ? [...notices.slice(-199), ev]
        : [...notices, ev];
    return { stages, names, notices: capped };
  });
}

function GettingStarted() {
  return (
    <div className="max-w-2xl mx-auto flex flex-col gap-lg py-2xl">
      <h1 className="font-display text-display-lg text-cinema-text">
        Start the dashboard
      </h1>
      <p className="font-body text-body-md text-cinema-muted">
        This page is served by <b className="text-cinema-text">cadaver serve</b>,
        a local process on your machine. Run it from the Cadaver repository:
      </p>
      <pre className="rounded-md border border-cinema-border bg-cinema-card p-lg font-mono text-mono-sm text-primary overflow-x-auto">
        {`cargo build --release
./target/release/cadaver serve`}
      </pre>
      <p className="font-body text-body-sm text-cinema-muted">
        Then open{" "}
        <code className="px-xs rounded-xs bg-cinema-card border border-cinema-border text-cinema-text">
          http://127.0.0.1:7331/dashboard.html
        </code>
        . The server binds to loopback only — nothing is exposed to the
        network, and no analysis ever runs in this browser.
      </p>
      <a
        href="/"
        className="self-start inline-flex items-center gap-sm px-xl py-md rounded-sm bg-primary text-on-primary font-label text-label-lg hover:opacity-90 transition-opacity"
      >
        Back to landing page
      </a>
    </div>
  );
}
