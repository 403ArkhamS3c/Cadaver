import { useRef } from "react";
import { BinarySpecimen } from "./BinarySpecimen";
import { Icon } from "./Icon";
import { useScrollProgress } from "../hooks/useScrollProgress";
import { useMouseParallax } from "../hooks/useMouseParallax";
import type { ParallaxState } from "../hooks/useMouseParallax";
import { useReducedMotion } from "../hooks/useReducedMotion";

const BADGES = [
  { label: "RUST ENGINE", className: "border-primary text-primary" },
  { label: "STATIC ANALYSIS", className: "border-cinema-cyan text-cinema-cyan" },
  { label: "PE32 / PE32+", className: "border-cinema-border text-cinema-muted" },
  { label: "LOCAL WEB INTERFACE", className: "border-warning text-warning" },
] as const;

export function Hero() {
  const sectionRef = useRef<HTMLElement>(null);
  const parallaxState = useRef<ParallaxState>({ x: 0, y: 0 });
  const reduced = useReducedMotion();
  const progress = useScrollProgress(sectionRef, !reduced);

  // Parallax lives on the section itself: the specimen layer reads the CSS
  // vars, and the ref feeds the WebGL camera.
  useMouseParallax(sectionRef, {
    enabled: !reduced,
    stateRef: parallaxState,
  });

  // Hero text fades and slides up as the specimen scales away.
  const textOpacity = 1 - progress * 1.1;
  const textLift = progress * -32;

  return (
    <section
      ref={sectionRef}
      className="relative overflow-hidden border-b border-cinema-border bg-cinema-bg"
    >
      {/* Full-bleed specimen layer — behind the text, no box or border */}
      <BinarySpecimen progress={reduced ? 0 : progress} parallaxState={parallaxState} />

      {/* Readability scrim: fades the left side of the specimen layer so the
          headline always sits on a quiet background. */}
      <div
        aria-hidden="true"
        className="absolute inset-y-0 left-0 w-full lg:w-[62%] z-[5] pointer-events-none"
        style={{
          background:
            "linear-gradient(to right, rgba(8,13,11,0.94) 0%, rgba(8,13,11,0.82) 45%, rgba(8,13,11,0) 100%)",
        }}
      />

      <div className="relative z-10 max-w-[1280px] mx-auto px-xl py-2xl lg:py-2xl grid grid-cols-1 lg:grid-cols-12 gap-xl items-center min-h-[680px]">
        {/* Left Column: Typography & CTAs */}
        <div
          className="lg:col-span-6 flex flex-col gap-lg"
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

        {/* Right column intentionally empty — the specimen owns this space. */}
        <div className="lg:col-span-6" aria-hidden="true" />
      </div>
    </section>
  );
}
