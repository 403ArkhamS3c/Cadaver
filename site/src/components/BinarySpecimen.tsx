import { useEffect, useMemo, useRef, useState } from "react";
import type { ParallaxState } from "../hooks/useMouseParallax";
import { useReducedMotion } from "../hooks/useReducedMotion";
import type { SpecimenHandle } from "../three/specimen";

const PARTICLE_COUNT = 26;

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
    left: `${(rand() * 97).toFixed(1)}%`,
    top: `${(rand() * 96).toFixed(1)}%`,
    dx: `${((rand() - 0.5) * 30).toFixed(1)}px`,
    dy: `${((rand() - 0.5) * 34).toFixed(1)}px`,
    dur: `${(6 + rand() * 7).toFixed(1)}s`,
    delay: `${(rand() * -10).toFixed(1)}s`,
    size: rand() > 0.6 ? 9 : 7,
  }));
}

interface BinarySpecimenProps {
  /** 0..1 hero scroll progress — drives the cinematic exit. */
  progress: number;
  /** Shared parallax output: this component feeds it to the 3D camera. */
  parallaxState: React.RefObject<ParallaxState>;
}

/**
 * Full-bleed Binary Specimen layer for the hero section. Renders behind the
 * hero text (the host section positions it absolute inset-0) with no box or
 * border — the sphere floats directly on the page background.
 *
 * Layers:
 *   - WebGL wireframe sphere (dynamic-imported three.js) or static PNG
 *     fallback with a radial mask so its edges dissolve into the background
 *   - ambient hexadecimal particles across the whole section (CSS)
 *   - scanning beam (CSS)
 *   - forensic HUD telemetry labels, corner-anchored, parallax-depth
 */
export function BinarySpecimen({ progress, parallaxState }: BinarySpecimenProps) {
  const reduced = useReducedMotion();
  const layerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const sceneHandle = useRef<SpecimenHandle | null>(null);
  const [webglReady, setWebglReady] = useState(false);
  const [webglFailed, setWebglFailed] = useState(false);
  const particles = useMemo(buildParticles, []);

  // Parallax is owned by the host Hero (CSS vars + camera ref both originate
  // there); this layer only consumes the vars via inherited custom properties.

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

  // Feed parallax state into the scene's camera (the scene interpolates
  // internally, so a plain per-frame write is enough).
  useEffect(() => {
    if (!webglReady) return;
    let raf = 0;
    const push = () => {
      sceneHandle.current?.setParallax(parallaxState.current.x, parallaxState.current.y);
      raf = requestAnimationFrame(push);
    };
    raf = requestAnimationFrame(push);
    return () => cancelAnimationFrame(raf);
  }, [webglReady, parallaxState]);

  // Scroll exit: the whole specimen layer scales down, lifts and fades.
  const scale = 1 - progress * 0.1;
  const lift = progress * -36;
  const fade = 1 - progress * 0.9;

  const webglActive = webglReady && !reduced;

  return (
    <div
      ref={layerRef}
      aria-hidden="true"
      className="absolute inset-0 z-0 pointer-events-none overflow-hidden"
      data-webgl-state={webglActive ? "ready" : "pending"}
      style={
        reduced
          ? undefined
          : {
              transform: `translate3d(0, ${lift.toFixed(1)}px, 0) scale(${scale.toFixed(3)})`,
              opacity: Math.max(fade, 0),
            }
      }
    >
      {/* Ambient hex fragments across the entire section */}
      {!reduced && (
        <div className="absolute inset-0 z-10">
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

      {/* Main specimen: WebGL canvas over a radially-masked PNG fallback */}
      <div className="absolute inset-0 z-0">
        <img
          src="/specimen.webp"
          alt=""
          width={1080}
          height={1080}
          className={`absolute inset-0 w-full h-full object-cover object-center transition-opacity duration-500 lg:translate-x-[15%] lg:scale-[1.12] ${
            webglActive ? "opacity-0" : "opacity-100"
          }`}
          style={{
            // Dissolve the image edges into the page background — no box.
            maskImage: "radial-gradient(ellipse 58% 62% at 50% 50%, black 40%, transparent 76%)",
            WebkitMaskImage: "radial-gradient(ellipse 58% 62% at 50% 50%, black 40%, transparent 76%)",
          }}
          loading="eager"
          decoding="async"
        />
        <canvas
          ref={canvasRef}
          className={`absolute inset-0 w-full h-full transition-opacity duration-500 ${
            webglActive ? "opacity-100" : "opacity-0"
          }`}
        />
      </div>

      {/* Scanning beam — a full-height sweep with a crisp bright core, masked
          horizontally (see .scan-beam) so it concentrates over the specimen
          and dissolves at the section edges instead of showing a hard
          vertical cut. On mobile the mask re-centers behind the sphere. */}
      {!reduced && (
        <div className="absolute inset-0 z-20 overflow-hidden">
          <div
            className="scan-beam absolute inset-0"
            style={{
              background:
                "linear-gradient(to bottom, transparent 0%, rgba(54,201,143,0.06) 34%, rgba(54,201,143,0.16) 45%, rgba(101,184,197,0.42) 49%, rgba(207,255,240,0.85) 50%, rgba(101,184,197,0.42) 51%, rgba(54,201,143,0.16) 55%, rgba(54,201,143,0.06) 66%, transparent 100%)",
            }}
          />
        </div>
      )}

      {/* Forensic HUD telemetry — corner-anchored, own parallax depth */}
      <div
        className="absolute top-md right-xl lg:top-xl z-30 px-sm py-xs rounded-xs bg-cinema-bg/85 border border-cinema-border font-mono text-mono-xs text-primary"
        style={reduced ? undefined : { transform: "translate3d(var(--par-x, 0px), var(--par-y, 0px), 0)" }}
      >
        SPECIMEN: PE32+ // 0x5A4D
      </div>
      <div
        className="absolute bottom-md right-xl lg:bottom-xl z-30 px-sm py-xs rounded-xs bg-cinema-bg/85 border border-cinema-border font-mono text-mono-xs text-cinema-cyan"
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
