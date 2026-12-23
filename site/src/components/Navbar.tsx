import { useState } from "react";
import { Logo } from "./Logo";
import { Icon } from "./Icon";
import { useActiveSection } from "../hooks/useActiveSection";

const NAV_LINKS = [
  { label: "Overview", href: "#workflows" },
  { label: "Capabilities", href: "#capabilities" },
  { label: "How It Works", href: "#how-it-works" },
  { label: "Documentation", href: "#pipeline" },
] as const;

const SECTION_IDS = ["workflows", "capabilities", "how-it-works", "pipeline"] as const;

export function Navbar() {
  const [menuOpen, setMenuOpen] = useState(false);
  const active = useActiveSection([...SECTION_IDS]);

  const isActive = (href: string) => active !== "" && href === `#${active}`;

  return (
    <header className="sticky top-0 z-50 w-full bg-cinema-bg/80 backdrop-blur-md border-b border-cinema-border">
      <div className="max-w-[1280px] mx-auto px-xl h-16 flex items-center justify-between gap-lg">
        <a href="#top" className="flex items-center gap-md shrink-0">
          <Logo />
          <span className="font-display text-headline-md text-cinema-text tracking-tight">CADAVER</span>
        </a>

        <nav aria-label="Primary site navigation" className="hidden md:flex items-center gap-xl">
          {NAV_LINKS.map((link) => (
            <a
              key={link.href}
              href={link.href}
              aria-current={isActive(link.href) ? "true" : undefined}
              className={`font-label text-label-lg transition-colors duration-100 ${
                isActive(link.href)
                  ? "text-cinema-text"
                  : "text-cinema-muted hover:text-cinema-text"
              }`}
            >
              {link.label}
            </a>
          ))}
        </nav>

        <div className="flex items-center gap-md shrink-0">
          <a
            href="https://github.com/403ArkhamS3c/Cadaver"
            target="_blank"
            rel="noopener noreferrer"
            className="hidden sm:inline-flex items-center gap-xs px-md py-sm font-label text-label-lg text-cinema-muted hover:text-cinema-text transition-colors duration-100"
          >
            <Icon name="code" width="16" height="16" />
            <span>GitHub</span>
          </a>
          <a
            href="#workflows"
            className="inline-flex items-center justify-center px-lg py-sm rounded-sm bg-primary text-on-primary font-label text-label-lg hover:opacity-90 transition-opacity duration-100"
          >
            Get Started
          </a>
          <button
            type="button"
            aria-label={menuOpen ? "Close menu" : "Open menu"}
            aria-expanded={menuOpen}
            onClick={() => setMenuOpen((open) => !open)}
            className="md:hidden inline-flex items-center justify-center p-sm text-cinema-muted hover:text-cinema-text transition-colors duration-100"
          >
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden="true">
              {menuOpen ? <path d="M6 6l12 12M18 6 6 18" /> : <path d="M4 7h16M4 12h16M4 17h16" />}
            </svg>
          </button>
        </div>
      </div>

      {menuOpen && (
        <nav aria-label="Mobile navigation" className="md:hidden border-t border-cinema-border bg-cinema-bg/95 backdrop-blur-md">
          <div className="max-w-[1280px] mx-auto px-xl py-md flex flex-col gap-md">
            {NAV_LINKS.map((link) => (
              <a
                key={link.href}
                href={link.href}
                onClick={() => setMenuOpen(false)}
                className={`font-label text-label-lg py-xs ${isActive(link.href) ? "text-primary" : "text-cinema-muted hover:text-cinema-text"}`}
              >
                {link.label}
              </a>
            ))}
            <a
              href="https://github.com/403ArkhamS3c/Cadaver"
              target="_blank"
              rel="noopener noreferrer"
              className="font-label text-label-lg py-xs text-cinema-muted hover:text-cinema-text"
            >
              GitHub
            </a>
          </div>
        </nav>
      )}
    </header>
  );
}
