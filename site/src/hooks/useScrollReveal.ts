import { useEffect } from "react";

/**
 * Reveals every [data-reveal] element as it scrolls into view.
 * One shared IntersectionObserver for the whole page — no per-element listeners,
 * no scroll handlers, no layout reads outside the initial observation pass.
 */
export function useScrollReveal(enabled: boolean): void {
  useEffect(() => {
    const nodes = Array.from(document.querySelectorAll<HTMLElement>("[data-reveal]"));
    if (nodes.length === 0) return;

    if (!enabled) {
      nodes.forEach((node) => node.classList.add("is-visible"));
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-visible");
            observer.unobserve(entry.target);
          }
        }
      },
      { rootMargin: "0px 0px -8% 0px", threshold: 0.12 },
    );

    for (const node of nodes) observer.observe(node);
    return () => observer.disconnect();
  }, [enabled]);
}
