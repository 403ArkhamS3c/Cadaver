import { useCallback, useState } from "react";
import { Icon } from "./Icon";

const HEALTH_URL = "http://127.0.0.1:7331/api/health";
const SERVE_CMD = "cadaver serve";

type ProbeState = "idle" | "probing" | "alive" | "down";

interface DashboardCtaProps {
  /** Extra classes for the button in its resting state. */
  className?: string;
  label?: string;
}

/**
 * Landing CTA for the local dashboard.
 *
 * Honest by construction: clicking probes the real `cadaver serve`
 * health endpoint on loopback (800 ms budget). If it answers, we open
 * the dashboard; if not, we show how to start it — we never claim the
 * analysis (or the dashboard) runs in the browser.
 */
export function DashboardCta({ className = "", label = "Explore Dashboard" }: DashboardCtaProps) {
  const [state, setState] = useState<ProbeState>("idle");
  const [copied, setCopied] = useState(false);

  const probe = useCallback(async () => {
    if (state === "probing") return;
    setState("probing");
    try {
      // no-cors: an opaque response means something answered on loopback
      // (the server sets CORS headers anyway); a refused connection
      // rejects. This keeps a down server from logging CORS errors.
      await fetch(HEALTH_URL, {
        mode: "no-cors",
        signal: AbortSignal.timeout(800),
      });
      setState("alive");
      // Same-origin dashboard built into site/dist.
      window.location.assign("/dashboard.html");
    } catch {
      setState("down");
    }
  }, [state]);

  const copy = useCallback(async () => {
    try {
      await navigator.clipboard.writeText(SERVE_CMD);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      /* clipboard unavailable — the command is visible either way */
    }
  }, []);

  return (
    <div className="flex flex-col gap-md w-full sm:w-auto items-stretch sm:items-start">
      <button
        type="button"
        onClick={probe}
        disabled={state === "probing"}
        className={`inline-flex items-center justify-center gap-sm px-xl py-md rounded-sm font-label text-label-lg transition-colors duration-100 ${className}`}
      >
        <span>
          {state === "probing" ? "Checking for cadaver serve…" : label}
        </span>
        <Icon name="arrowForward" width="16" height="16" />
      </button>

      {state === "down" && (
        <div
          role="status"
          className="rounded-md border border-cinema-border bg-cinema-card p-md flex flex-col gap-sm text-left max-w-md"
        >
          <p className="font-body text-body-sm text-cinema-muted">
            No <b className="text-cinema-text">cadaver serve</b> found on
            127.0.0.1:7331. Start it locally, then this button opens the
            dashboard — analysis runs on your machine, never in the browser.
          </p>
          <div className="flex items-center gap-sm">
            <code className="flex-1 px-sm py-xs rounded-xs bg-cinema-bg border border-cinema-border font-mono text-mono-sm text-primary overflow-x-auto whitespace-nowrap">
              {SERVE_CMD}
            </code>
            <button
              type="button"
              onClick={copy}
              className="px-sm py-xs rounded-xs border border-cinema-border font-mono text-mono-xs text-cinema-text hover:border-cinema-cyan transition-colors"
            >
              {copied ? "copied ✓" : "copy"}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
