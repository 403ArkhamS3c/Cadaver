import { useCallback, useRef, useState, type DragEvent } from "react";
import { Icon } from "../components/Icon";

interface DropzoneProps {
  disabled: boolean;
  dragOver: boolean;
  onDragOver: (v: boolean) => void;
  onFile: (file: File) => void;
  busy: boolean;
  filename: string | null;
}

/**
 * File picker + drag-and-drop for a single Windows PE sample.
 * The file is handed to the parent, which uploads it to `cadaver serve`
 * — the browser never parses or analyzes it.
 */
export function Dropzone({
  disabled,
  dragOver,
  onDragOver,
  onFile,
  busy,
  filename,
}: DropzoneProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [invalid, setInvalid] = useState(false);

  const pick = useCallback(
    (file: File | undefined | null) => {
      if (!file || disabled) return;
      // Client-side sanity check only (extension/type); real validation is
      // the engine's job on the server.
      const name = file.name.toLowerCase();
      const ok =
        name.endsWith(".exe") ||
        name.endsWith(".dll") ||
        name.endsWith(".sys") ||
        file.type === "application/x-msdownload" ||
        file.type === "application/octet-stream";
      if (!ok) {
        setInvalid(true);
        window.setTimeout(() => setInvalid(false), 3000);
        return;
      }
      onFile(file);
    },
    [disabled, onFile],
  );

  const onDrop = useCallback(
    (e: DragEvent<HTMLDivElement>) => {
      e.preventDefault();
      onDragOver(false);
      pick(e.dataTransfer.files?.[0]);
    },
    [onDragOver, pick],
  );

  return (
    <div
      onDragOver={(e) => {
        e.preventDefault();
        if (!disabled) onDragOver(true);
      }}
      onDragLeave={() => onDragOver(false)}
      onDrop={onDrop}
      className={`relative rounded-md border-2 border-dashed transition-colors ${
        dragOver
          ? "border-primary bg-primary/5"
          : invalid
            ? "border-critical bg-critical/5"
            : "border-cinema-border bg-cinema-card hover:border-cinema-cyan/60"
      }`}
    >
      <input
        ref={inputRef}
        type="file"
        accept=".exe,.dll,.sys,application/octet-stream"
        className="sr-only"
        onChange={(e) => pick(e.target.files?.[0])}
        disabled={disabled}
      />

      <div className="p-xl flex flex-col items-center gap-md text-center">
        {busy ? (
          <>
            <span
              className="w-9 h-9 rounded-full border-2 border-primary border-t-transparent animate-spin"
              aria-hidden="true"
            />
            <div className="flex flex-col gap-xs">
              <span className="font-mono text-mono-sm text-primary uppercase">
                Analyzing
              </span>
              <span className="font-mono text-mono-sm text-cinema-muted break-all max-w-full">
                {filename}
              </span>
            </div>
            <p className="font-body text-body-sm text-cinema-muted max-w-md">
              The pipeline runs inside <b className="text-cinema-text">cadaver serve</b>{" "}
              on this machine — the timeline on the left streams its real
              stage events.
            </p>
          </>
        ) : (
          <>
            <span className="text-primary" aria-hidden="true">
              <Icon name="description" width="34" height="34" />
            </span>
            <div className="flex flex-col gap-xs">
              <span className="font-display text-headline-md text-cinema-text">
                Drop a Windows PE sample
              </span>
              <span className="font-body text-body-sm text-cinema-muted">
                .exe · .dll · .sys — up to 50 MB
              </span>
            </div>
            <button
              type="button"
              onClick={() => inputRef.current?.click()}
              disabled={disabled}
              className="inline-flex items-center gap-sm px-xl py-md rounded-sm bg-primary text-on-primary font-label text-label-lg hover:opacity-90 transition-opacity disabled:opacity-50"
            >
              Choose file
              <Icon name="arrowForward" width="18" height="18" />
            </button>
            <p className="font-mono text-mono-xs text-cinema-muted max-w-md">
              Static analysis only — the sample is never executed, and it is
              deleted right after analysis.{" "}
              <span
                role={invalid ? "alert" : undefined}
                className={invalid ? "text-critical" : "hidden"}
              >
                {" "}
                Not a recognized PE file.
              </span>
            </p>
          </>
        )}
      </div>
    </div>
  );
}
