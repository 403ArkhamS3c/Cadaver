import { useEffect, useRef, useState } from "react";

/**
 * Returns a 0..1 progress value for how far an element has scrolled through
 * the viewport. rAF-throttled; the value only updates when it actually changes
 * by >= 0.005 to avoid needless renders. Used for the cinematic hero exit
 * (scale down + fade as the next section arrives).
 */
export function useScrollProgress(
  ref: React.RefObject<HTMLElement | null>,
  enabled: boolean,
): number {
  const [progress, setProgress] = useState(0);
  const frame = useRef(0);

  useEffect(() => {
    const element = ref.current;
    if (!element || !enabled) {
      setProgress(0);
      return;
    }

    const update = () => {
      frame.current = 0;
      const rect = element.getBoundingClientRect();
      // 0 while the element top is at viewport top, 1 once it has fully left.
      const raw = -rect.top / Math.max(rect.height, 1);
      const next = Math.min(1, Math.max(0, raw));
      setProgress((prev) => (Math.abs(prev - next) >= 0.005 ? next : prev));
    };

    const onScroll = () => {
      if (frame.current === 0) frame.current = requestAnimationFrame(update);
    };

    update();
    window.addEventListener("scroll", onScroll, { passive: true });
    window.addEventListener("resize", onScroll, { passive: true });
    return () => {
      window.removeEventListener("scroll", onScroll);
      window.removeEventListener("resize", onScroll);
      if (frame.current !== 0) cancelAnimationFrame(frame.current);
      frame.current = 0;
    };
  }, [ref, enabled]);

  return progress;
}
