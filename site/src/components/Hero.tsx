import { useRef } from "react";
import { BinarySpecimen } from "./BinarySpecimen";
import { Icon } from "./Icon";
import { useScrollProgress } from "../hooks/useScrollProgress";
import { useReducedMotion } from "../hooks/useReducedMotion";

const BADGES = [
  { label: "RUST ENGINE", className: "border-primary text-primary" },
  { label: "STATIC ANALYSIS", className: "border-cinema-cyan text-cinema-cyan" },
  { label: "PE32 / PE32+", className: "border-cinema-border text-cinema-muted" },
] as const;

export function Hero() {
  const sectionRef = useRef<HTMLElement>(null);
  const reduced = useReducedMotion();
  const progress = useScrollProgress(sectionRef, !reduced);

  // Hero text fades and slides up as the specimen scales away.
  const textOpacity = 1 - progress * 1.1;
  const textLift = progress * -32;

  return (
    <section
      ref={sectionRef}
      className="relative overflow-hidden border-b border-cinema-border bg-cinema-bg"
    >
      <div className="max-w-[1280px] mx-auto px-xl py-2xl lg:py-2xl grid grid-cols-1 lg:grid-cols-12 gap-xl items-center min-h-[680px]">
        {/* Left Column: Typography & CTAs */}
        <div
          className="lg:col-span-6 flex flex-col gap-lg z-10"
          style={
            reduced
              ? undefined
              : {
                  opacity: Math.max(textOpacity, 0),
                  transform: `translate3d(0, ${textLift.toFixed(1)}px, 0)`,
                }
          }
        >
          <div className="flex flex-wrap items-center gap-sm">
            {BADGES.map((badge) => (
              <span
                key={badge.label}
                className={`px-sm py-xs rounded-xs bg-cinema-card border font-mono text-mono-xs uppercase ${badge.className}`}
              >
                {badge.label}
              </span>
            ))}
          </div>

          <h1 className="font-display text-display-xl-mobile lg:text-display-xl text-cinema-text text-balance">
            Understand the Binary. Uncover the Evidence.
          </h1>

          <p className="font-body text-headline-sm text-cinema-muted max-w-xl text-pretty leading-relaxed font-normal">
            A security-focused static analysis engine for Windows PE binaries. Inspect structures,
            analyze indicators, and investigate suspicious executables without executing them.
          </p>

          <div className="flex flex-wrap items-center gap-md pt-sm">
            <a
              href="https://github.com/403ArkhamS3c/Cadaver#getting-started"
              className="inline-flex items-center justify-center gap-sm px-xl py-md rounded-sm bg-primary text-on-primary font-label text-label-lg hover:opacity-90 transition-opacity duration-100"
            >
              <span>Get Started</span>
              <Icon name="arrowForward" width="16" height="16" />
            </a>
            <a
              href="#pipeline"
              className="inline-flex items-center justify-center gap-sm px-xl py-md rounded-sm bg-cinema-elevated text-cinema-text border border-cinema-border hover:border-cinema-cyan font-label text-label-lg transition-colors duration-100"
            >
              <Icon name="menuBook" width="16" height="16" className="text-cinema-cyan" />
              <span>Explore Documentation</span>
            </a>
          </div>
        </div>

        {/* Right Column: Digital Binary Specimen */}
        <div className="lg:col-span-6 relative flex items-center justify-center">
          <BinarySpecimen progress={reduced ? 0 : progress} />
        </div>
      </div>
    </section>
  );
}
