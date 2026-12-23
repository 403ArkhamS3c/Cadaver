import { useEffect, useMemo, useRef, useState } from "react";
import { useMouseParallax } from "../hooks/useMouseParallax";
import type { ParallaxState } from "../hooks/useMouseParallax";
import { useReducedMotion } from "../hooks/useReducedMotion";
import type { SpecimenHandle } from "../three/specimen";

const PARTICLE_COUNT = 18;

interface Particle {
  left: string;
  top: string;
  dx: string;
  dy: string;
  dur: string;
  delay: string;
  size: number;
}

/**
 * Deterministic pseudo-random generator (mulberry32) so the particle field is
 * stable across re-renders and between reloads — no hydration-style jumps.
 */
function mulberry32(seed: number): () => number {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function buildParticles(): Particle[] {
  const rand = mulberry32(0x5a4d); // MZ magic — the specimen's own seed
  return Array.from({ length: PARTICLE_COUNT }, () => ({
    left: `${(rand() * 96).toFixed(1)}%`,
    top: `${(rand() * 96).toFixed(1)}%`,
    dx: `${((rand() - 0.5) * 28).toFixed(1)}px`,
    dy: `${((rand() - 0.5) * 32).toFixed(1)}px`,
    dur: `${(6 + rand() * 7).toFixed(1)}s`,
    delay: `${(rand() * -10).toFixed(1)}s`,
    size: rand() > 0.6 ? 9 : 7,
  }));
}

/**
 * The hero's Binary Specimen, layered as:
 *   L2 ambient  — floating hexadecimal particles (CSS-only, 18 nodes)
 *   L3 main     — the WebGL wireframe sphere (dynamic-imported three.js),
 *                 with a static PNG fallback when WebGL is unavailable
 *   L4 overlay  — scan beam + forensic telemetry labels
 * Mouse parallax feeds both the CSS vars (overlay depth) and the 3D camera.
 */
export function BinarySpecimen({ progress }: { progress: number }) {
  const reduced = useReducedMotion();
  const containerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const parallaxState = useRef<ParallaxState>({ x: 0, y: 0 });
  const sceneHandle = useRef<SpecimenHandle | null>(null);
  const [webglReady, setWebglReady] = useState(false);
  const [webglFailed, setWebglFailed] = useState(false);
  const particles = useMemo(buildParticles, []);

  useMouseParallax(containerRef, {
    enabled: !reduced,
    stateRef: parallaxState,
  });

  // Load three.js only when the hero is on screen; fall back to the static
  // specimen image if WebGL is unavailable or the module fails to load.
  useEffect(() => {
    const canvas = canvasRef.current;
    // Reduced motion gets the static PNG — no reason to pull the WebGL bundle.
    if (!canvas || webglFailed || reduced) return;

    // Feature-detect before pulling the bundle.
    const probe = document.createElement("canvas");
    const gl =
      probe.getContext("webgl2") ??
      probe.getContext("webgl") ??
      probe.getContext("experimental-webgl");
    if (!gl) {
      setWebglFailed(true);
      return;
    }

    let cancelled = false;
    let handle: SpecimenHandle | null = null;

    import("../three/specimen")
      .then(({ createSpecimenScene }) => {
        if (cancelled || !canvasRef.current) return;
        try {
          handle = createSpecimenScene(canvasRef.current);
          sceneHandle.current = handle;
          setWebglReady(true);
        } catch {
          setWebglFailed(true);
        }
      })
      .catch(() => {
        if (!cancelled) setWebglFailed(true);
      });

    return () => {
      cancelled = true;
      handle?.dispose();
      sceneHandle.current = null;
      setWebglReady(false);
    };
  }, [webglFailed, reduced]);

  // Feed parallax state into the scene's camera each frame-ish (cheap write,
  // the scene interpolates internally).
  useEffect(() => {
    if (!webglReady) return;
    let raf = 0;
    const push = () => {
      sceneHandle.current?.setParallax(parallaxState.current.x, parallaxState.current.y);
      raf = requestAnimationFrame(push);
    };
    raf = requestAnimationFrame(push);
    return () => cancelAnimationFrame(raf);
  }, [webglReady]);

  // Scroll exit: specimen scales down and lifts as the next section arrives.
  const scale = 1 - progress * 0.12;
  const lift = progress * -40;
  const fade = 1 - progress * 0.85;

  return (
    <div
      ref={containerRef}
      className="relative w-full max-w-[540px] aspect-square rounded-md border border-cinema-border bg-cinema-bg overflow-hidden"
      style={
        reduced
          ? undefined
          : {
              transform: `translate3d(0, ${lift.toFixed(1)}px, 0) scale(${scale.toFixed(3)})`,
              opacity: Math.max(fade, 0),
            }
      }
    >
      {/* L2 — ambient hexadecimal fragments */}
      {!reduced && (
        <div className="absolute inset-0 z-10 pointer-events-none" aria-hidden="true">
          {particles.map((p, i) => (
            <span
              key={i}
              className="hex-particle absolute font-mono text-primary select-none"
              style={
                {
                  left: p.left,
                  top: p.top,
                  fontSize: p.size,
                  "--dx": p.dx,
                  "--dy": p.dy,
                  "--dur": p.dur,
                  "--delay": p.delay,
                } as React.CSSProperties
              }
            >
              {i % 3 === 0 ? "0x" : ""}
              {i % 2 === 0 ? "1" : "0"}
            </span>
          ))}
        </div>
      )}

      {/* L3 — main specimen: WebGL canvas, static PNG fallback beneath it */}
      <div className="absolute inset-0" data-webgl-state={webglReady ? "ready" : "pending"}>
        {/* Soft emerald bloom behind the specimen — cheap CSS, no post-processing. */}
        <div
          className="absolute inset-0"
          aria-hidden="true"
          style={{
            background:
              "radial-gradient(circle at 50% 46%, rgba(54,201,143,0.16) 0%, rgba(54,201,143,0.06) 34%, transparent 62%)",
          }}
        />
        <img
          src="/specimen.webp"
          alt="Abstract emerald wireframe sphere representing a Windows binary under static forensic inspection"
          width={1080}
          height={1080}
          className={`absolute inset-0 w-full h-full object-cover transition-opacity duration-500 ${
            webglReady && !reduced ? "opacity-0" : "opacity-100"
          }`}
          loading="eager"
          decoding="async"
        />
        <canvas
          ref={canvasRef}
          aria-hidden="true"
          className={`absolute inset-0 w-full h-full transition-opacity duration-500 ${
            webglReady && !reduced ? "opacity-100" : "opacity-0"
          }`}
        />
      </div>

      {/* L4 — scanning beam (CSS, works over both canvas and fallback) */}
      {!reduced && (
        <div className="absolute inset-0 z-20 pointer-events-none overflow-hidden" aria-hidden="true">
          <div
            className="scan-beam absolute left-0 w-full h-[28%]"
            style={{
              background:
                "linear-gradient(to bottom, transparent, rgba(54,201,143,0.16) 45%, rgba(101,184,197,0.22) 50%, rgba(54,201,143,0.16) 55%, transparent)",
            }}
          />
        </div>
      )}

      {/* Telemetry labels — foreground layer, own parallax depth */}
      <div
        className="absolute top-md left-md px-sm py-xs rounded-xs bg-cinema-bg/85 border border-cinema-border font-mono text-mono-xs text-primary z-30"
        style={reduced ? undefined : { transform: "translate3d(var(--par-x, 0px), var(--par-y, 0px), 0)" }}
      >
        SPECIMEN: PE32+ // 0x5A4D
      </div>
      <div
        className="absolute bottom-md right-md px-sm py-xs rounded-xs bg-cinema-bg/85 border border-cinema-border font-mono text-mono-xs text-cinema-cyan z-30"
        style={
          reduced
            ? undefined
            : { transform: "translate3d(calc(var(--par-x, 0px) * -0.6), calc(var(--par-y, 0px) * -0.6), 0)" }
        }
      >
        ISOLATED STATIC INSPECTION
      </div>
    </div>
  );
}
