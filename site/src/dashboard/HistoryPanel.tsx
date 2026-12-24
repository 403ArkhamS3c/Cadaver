import type { HistorySummary } from "./api";

interface HistoryPanelProps {
  entries: HistorySummary[];
  onOpen: (id: string) => void;
  disabled: boolean;
}

/** Local analysis history (SQLite, one row per completed run). */
export function HistoryPanel({ entries, onOpen, disabled }: HistoryPanelProps) {
  if (entries.length === 0) {
    return (
      <p className="font-mono text-mono-sm text-cinema-muted">
        No completed analyses yet — upload a sample to start building local
        history.
      </p>
    );
  }

  return (
    <ul className="flex flex-col gap-sm max-h-[480px] overflow-y-auto">
      {entries.map((e) => (
        <li key={e.id}>
          <button
            type="button"
            onClick={() => onOpen(e.id)}
            disabled={disabled}
            className="w-full text-left rounded-sm border border-cinema-border bg-cinema-surface p-md hover:border-cinema-cyan transition-colors disabled:opacity-50 flex flex-col gap-xs"
          >
            <span className="flex items-center justify-between gap-sm">
              <span className="font-mono text-mono-sm text-cinema-text truncate">
                {e.filename}
              </span>
              <span className="font-mono text-mono-xs text-primary flex-shrink-0">
                {e.format}
              </span>
            </span>
            <span className="flex items-center justify-between gap-sm font-mono text-mono-xs text-cinema-muted">
              <span>{e.created_at}</span>
              <span className="truncate" title={e.sha256}>
                {e.sha256.slice(0, 12)}… · {e.size.toLocaleString()} B
              </span>
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
