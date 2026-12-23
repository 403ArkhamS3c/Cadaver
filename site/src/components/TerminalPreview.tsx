import { useEffect, useRef, useState } from "react";
import { useReducedMotion } from "../hooks/useReducedMotion";

/**
 * Real `cadaver analyze` output (verified against the CLI's report format),
 * typed out one line at a time. Under reduced motion the finished transcript
 * renders immediately — content is never hidden behind animation.
 */
const LINES = [
  { text: "$ cadaver analyze ./svc_loader_x64.exe --report json", className: "text-primary" },
  { text: "[+] Parsing PE32+ headers (Machine: 0x8664, 5 sections)", className: "text-cinema-muted" },
  { text: "[+] Inspecting 4 imported DLLs (42 symbols)", className: "text-cinema-muted" },
  { text: "[!] Indicator: VirtualAllocEx + CreateRemoteThread (HIGH)", className: "text-warning" },
  { text: "[+] Report written: ./reports/svc_loader_x64.json", className: "text-cinema-cyan" },
] as const;

const CHARS_PER_TICK = 2;
const TICK_MS = 16;

export function TerminalPreview() {
  const reduced = useReducedMotion();
  const [typedChars, setTypedChars] = useState(0);
  const containerRef = useRef<HTMLDivElement>(null);
  const started = useRef(false);

  const totalChars = LINES.reduce((sum, line) => sum + line.text.length + 1, 0);

  // Start typing only when the terminal scrolls into view.
  useEffect(() => {
    const container = containerRef.current;
    if (!container || reduced || started.current) return;
    started.current = true;

    let timer = 0;
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer.disconnect();
        timer = window.setInterval(() => {
          setTypedChars((count) => {
            const next = count + CHARS_PER_TICK;
            if (next >= totalChars) {
              window.clearInterval(timer);
              return totalChars;
            }
            return next;
          });
        }, TICK_MS);
      },
      { threshold: 0.3 },
    );
    observer.observe(container);
    return () => {
      observer.disconnect();
      window.clearInterval(timer);
    };
  }, [reduced, totalChars]);

  const visibleChars = reduced ? totalChars : typedChars;

  let consumed = 0;
  const rendered = LINES.map((line) => {
    const start = consumed;
    consumed += line.text.length + 1;
    const visible = Math.max(0, Math.min(line.text.length, visibleChars - start));
    return { ...line, shown: line.text.slice(0, visible) };
  });

  const done = visibleChars >= totalChars;

  return (
    <div
      ref={containerRef}
      className="rounded-sm bg-cinema-bg border border-cinema-border p-md flex flex-col gap-sm font-mono text-mono-xs"
    >
      <div className="flex items-center justify-between border-b border-cinema-border pb-sm text-cinema-muted">
        <span>local workstation — zsh</span>
        <span>cadaver-cli v{__CADVER_VERSION__}</span>
      </div>
      <div className="flex flex-col gap-xs leading-relaxed min-h-[104px]" aria-label="Example cadaver analyze terminal output">
        {rendered.map((line, i) => (
          <p key={i} className={line.className}>
            {line.shown}
          </p>
        ))}
        {done && (
          <p className="text-primary">
            ${" "}
            <span className="blink-cursor inline-block w-2 h-3.5 bg-primary align-middle" />
          </p>
        )}
      </div>
    </div>
  );
}
