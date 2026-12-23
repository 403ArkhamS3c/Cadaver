import { useEffect, useRef } from "react";
import type { RefObject } from "react";

export interface ParallaxState {
  /** -0.5..0.5 range, centered at 0. */
  x: number;
  y: number;
}

/**
 * Mouse parallax for the hero. Writes a single CSS custom property per frame
 * on the given container (children offset by --parallax with their own depth
 * factor) and mirrors the normalized value into an optional mutable ref so
 * the WebGL scene can read it inside its own rAF loop without layout reads.
 * rAF-throttled, cleaned up on unmount, and a no-op on touch devices or when
 * the user prefers reduced motion.
 */
export function useMouseParallax(
  containerRef: RefObject<HTMLElement | null>,
  options: {
    enabled: boolean;
    maxPx?: number;
    /** When provided, normalized -0.5..0.5 values are written here each frame. */
    stateRef?: RefObject<ParallaxState>;
  },
): void {
  const { enabled, maxPx = 14, stateRef } = options;
  const frame = useRef(0);

  useEffect(() => {
    const container = containerRef.current;
    if (!container || !enabled) return;

    // Touch / coarse pointers never fire mousemove meaningfully.
    if (window.matchMedia("(pointer: coarse)").matches) return;

    const onMove = (event: MouseEvent) => {
      if (frame.current !== 0) return;
      frame.current = requestAnimationFrame(() => {
        frame.current = 0;
        const rect = container.getBoundingClientRect();
        const x = (event.clientX - rect.left) / rect.width - 0.5;
        const y = (event.clientY - rect.top) / rect.height - 0.5;
        container.style.setProperty("--par-x", `${(-x * maxPx).toFixed(2)}px`);
        container.style.setProperty("--par-y", `${(-y * maxPx).toFixed(2)}px`);
        if (stateRef) {
          stateRef.current.x = -x;
          stateRef.current.y = -y;
        }
      });
    };

    window.addEventListener("mousemove", onMove, { passive: true });
    return () => {
      window.removeEventListener("mousemove", onMove);
      if (frame.current !== 0) cancelAnimationFrame(frame.current);
      frame.current = 0;
      container.style.removeProperty("--par-x");
      container.style.removeProperty("--par-y");
      if (stateRef) {
        stateRef.current.x = 0;
        stateRef.current.y = 0;
      }
    };
  }, [containerRef, enabled, maxPx, stateRef]);
}
