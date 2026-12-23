import { useMemo } from "react";
import { Icon } from "./Icon";
import { useReducedMotion } from "../hooks/useReducedMotion";

const PARTICLE_COUNT = 14;

/** Sparse cinematic particle field behind the closing statement. */
function CtaParticles() {
  const reduced = useReducedMotion();
  const dots = useMemo(() => {
    let seed = 0xc4da;
    const rand = () => {
      seed = (seed * 1664525 + 1013904223) >>> 0;
      return seed / 4294967296;
    };
    return Array.from({ length: PARTICLE_COUNT }, () => ({
      left: `${(rand() * 100).toFixed(1)}%`,
      top: `${(rand() * 100).toFixed(1)}%`,
      dx: `${((rand() - 0.5) * 24).toFixed(1)}px`,
      dy: `${((rand() - 0.5) * 28).toFixed(1)}px`,
      dur: `${(8 + rand() * 8).toFixed(1)}s`,
      delay: `${(rand() * -12).toFixed(1)}s`,
      size: rand() > 0.7 ? 8 : 6,
    }));
  }, []);

  if (reduced) return null;

  return (
    <div className="absolute inset-0 overflow-hidden pointer-events-none" aria-hidden="true">
      {dots.map((dot, i) => (
        <span
          key={i}
          className="hex-particle absolute font-mono text-primary"
          style={
            {
              left: dot.left,
              top: dot.top,
              fontSize: dot.size,
              "--dx": dot.dx,
              "--dy": dot.dy,
              "--dur": dot.dur,
              "--delay": dot.delay,
            } as React.CSSProperties
          }
        >
          {i % 2 === 0 ? "0" : "1"}
        </span>
      ))}
    </div>
  );
}

export function FinalCta() {
  return (
    <section className="relative overflow-hidden bg-cinema-surface tech-grid-bg border-b border-cinema-border py-2xl">
      <CtaParticles />
      <div className="relative max-w-[1280px] mx-auto px-xl py-xl flex flex-col items-center text-center gap-lg">
        <h2
          className="font-display text-display-lg-mobile lg:text-display-lg text-cinema-text max-w-2xl text-balance"
          data-reveal
        >
          Every Binary Has a Story. Start Investigating.
        </h2>
        <p className="font-body text-headline-sm text-cinema-muted max-w-xl text-pretty font-normal" data-reveal>
          Explore Cadaver through a visual dashboard or run the analysis engine locally.
        </p>
        <div className="flex flex-wrap items-center justify-center gap-md pt-sm" data-reveal>
          <span
            className="inline-flex items-center justify-center gap-sm px-xl py-md rounded-sm bg-primary text-on-primary font-label text-label-lg opacity-70 cursor-not-allowed"
            aria-disabled="true"
            title="The visual dashboard is under development."
          >
            <span>Explore Dashboard — Coming Soon</span>
            <Icon name="arrowForward" width="16" height="16" />
          </span>
          <a
            href="https://github.com/403ArkhamS3c/Cadaver"
            target="_blank"
            rel="noopener noreferrer"
            className="inline-flex items-center justify-center gap-sm px-xl py-md rounded-sm bg-cinema-elevated text-cinema-text border border-cinema-border hover:border-primary font-label text-label-lg transition-colors duration-100"
          >
            <span>Explore GitHub</span>
            <Icon name="openInNew" width="16" height="16" />
          </a>
        </div>
      </div>
    </section>
  );
}
