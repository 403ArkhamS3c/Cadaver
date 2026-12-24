/**
 * Typed client for the `cadaver serve` API.
 *
 * Every shape here mirrors a document the Rust server actually serves:
 * report JSON is byte-identical to `cadaver analyze --format json`, and
 * SSE events carry the pipeline's own stage vocabulary. Nothing is
 * fabricated client-side.
 */

// --- report document (serde shape of reporting::Report) -----------------------

export interface FileMetadata {
  path: string;
  size: number;
  sha256: string;
  format: string;
  machine: string;
  sections: number;
  entry_point: string;
}

export type Severity = "info" | "low" | "medium" | "high";

export interface Indicator {
  id: string;
  severity: Severity;
  message: string;
  evidence: string[];
}

export interface SectionEntropy {
  name: string;
  size: number;
  entropy: number;
}

export interface ImportedDll {
  name: string;
  functions: string[];
}

export interface ImportTable {
  dlls: ImportedDll[];
  warnings: string[];
}

export interface StringSample {
  offset: number;
  value: string;
  encoding: string;
}

export interface AnalysisReport {
  indicators: Indicator[];
  section_entropy: SectionEntropy[];
  imports: ImportTable;
  strings: StringSample[];
  anomalies: string[];
}

export interface Report {
  tool: string;
  version: string;
  file: FileMetadata;
  analysis: AnalysisReport;
}

// --- jobs ---------------------------------------------------------------------

export type JobStatus = "running" | "done" | "error";

export interface JobView {
  id: string;
  filename: string;
  status: JobStatus;
  error: string | null;
  report?: Report;
}

// --- SSE wire events (serde tag = "type") --------------------------------------

export interface StageStartEvent {
  type: "stage_start";
  index: number;
  name: string;
  category: string;
}

export interface StageEndEvent {
  type: "stage_end";
  index: number;
  name: string;
}

export interface NoticeEvent {
  type: "notice";
  level: "info" | "warn";
  message: string;
}

export type WireEvent = StageStartEvent | StageEndEvent | NoticeEvent;

// --- history --------------------------------------------------------------------

export interface HistorySummary {
  id: string;
  filename: string;
  sha256: string;
  size: number;
  format: string;
  created_at: string;
}

export interface HistoryEntry extends HistorySummary {
  report: Report;
}

// --- client ----------------------------------------------------------------------

export interface Health {
  status: string;
  name: string;
  version: string;
}

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message);
  }
}

async function readError(res: Response): Promise<string> {
  try {
    const body = (await res.json()) as { error?: string };
    return body.error ?? `HTTP ${res.status}`;
  } catch {
    return `HTTP ${res.status}`;
  }
}

export const api = {
  async health(signal?: AbortSignal): Promise<Health> {
    const res = await fetch("/api/health", { signal });
    if (!res.ok) throw new ApiError(await readError(res), res.status);
    return (await res.json()) as Health;
  },

  /** Upload a sample; the server starts the pipeline and returns a job. */
  async upload(file: File, signal?: AbortSignal): Promise<JobView> {
    const form = new FormData();
    form.append("file", file, file.name);
    const res = await fetch("/api/analyses", {
      method: "POST",
      body: form,
      signal,
    });
    if (!res.ok) throw new ApiError(await readError(res), res.status);
    return (await res.json()) as JobView;
  },

  async job(id: string, signal?: AbortSignal): Promise<JobView> {
    const res = await fetch(`/api/analyses/${encodeURIComponent(id)}`, { signal });
    if (!res.ok) throw new ApiError(await readError(res), res.status);
    return (await res.json()) as JobView;
  },

  /**
   * Consume the SSE stream for a job via fetch (EventSource cannot POST and
   * gives up on non-standard events; a reader gives us full control and
   * clean teardown).
   */
  async *events(id: string, signal?: AbortSignal): AsyncGenerator<WireEvent | { type: "report"; report: Report } | { type: "error"; error: string } | { type: "done" }> {
    const res = await fetch(`/api/analyses/${encodeURIComponent(id)}/events`, {
      signal,
      headers: { accept: "text/event-stream" },
    });
    if (!res.ok || !res.body) throw new ApiError(await readError(res), res.status);

    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    let buffer = "";
    try {
      for (;;) {
        const { done, value } = await reader.read();
        if (done) break;
        buffer += decoder.decode(value, { stream: true });

        // SSE frames are separated by a blank line.
        let sep: number;
        while ((sep = buffer.indexOf("\n\n")) !== -1) {
          const frame = buffer.slice(0, sep);
          buffer = buffer.slice(sep + 2);
          const parsed = parseFrame(frame);
          if (parsed) yield parsed;
        }
      }
    } finally {
      reader.releaseLock();
    }
  },

  async history(signal?: AbortSignal): Promise<HistorySummary[]> {
    const res = await fetch("/api/history?limit=50", { signal });
    if (!res.ok) throw new ApiError(await readError(res), res.status);
    return (await res.json()) as HistorySummary[];
  },

  async historyEntry(id: string, signal?: AbortSignal): Promise<HistoryEntry> {
    const res = await fetch(`/api/history/${encodeURIComponent(id)}`, { signal });
    if (!res.ok) throw new ApiError(await readError(res), res.status);
    return (await res.json()) as HistoryEntry;
  },

  reportDownloadUrl(id: string, format: "json" | "html"): string {
    return `/api/history/${encodeURIComponent(id)}/report?format=${format}`;
  },
};

type SsePayload =
  | WireEvent
  | { type: "report"; report: Report }
  | { type: "error"; error: string }
  | { type: "done" };

/** Parse one `event:`/`data:` SSE frame into a typed payload. */
function parseFrame(frame: string): SsePayload | null {
  let event = "";
  const dataLines: string[] = [];
  for (const line of frame.split("\n")) {
    if (line.startsWith("event:")) event = line.slice(6).trim();
    else if (line.startsWith("data:")) dataLines.push(line.slice(5).trimStart());
    // comments (": keep-alive") ignored
  }
  if (!event || dataLines.length === 0) return null;
  const raw = dataLines.join("\n");
  try {
    const data = JSON.parse(raw) as Record<string, unknown>;
    switch (event) {
      case "stage":
      case "notice":
        return data as unknown as WireEvent;
      case "report":
        return { type: "report", report: data as unknown as Report };
      case "error":
        return { type: "error", error: String(data.error ?? "analysis failed") };
      case "done":
        return { type: "done" };
      default:
        return null;
    }
  } catch {
    return null;
  }
}
