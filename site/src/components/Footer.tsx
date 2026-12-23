import { Logo } from "./Logo";

export function Footer() {
  return (
    <footer className="bg-cinema-bg py-2xl">
      <div className="max-w-[1280px] mx-auto px-xl flex flex-col md:flex-row items-start md:items-center justify-between gap-xl">
        <div className="flex flex-col gap-sm max-w-md">
          <div className="flex items-center gap-md">
            <Logo size={22} />
            <span className="font-display text-headline-sm text-cinema-text">CADAVER</span>
          </div>
          <p className="font-body text-body-sm text-cinema-muted">
            Open-source Rust-based static malware analysis engine for Windows PE32 and PE32+
            executables.
          </p>
        </div>

        <nav aria-label="Footer links" className="flex flex-wrap items-center gap-xl font-label text-label-lg text-cinema-muted">
          <a
            href="https://github.com/403ArkhamS3c/Cadaver"
            target="_blank"
            rel="noopener noreferrer"
            className="hover:text-cinema-text transition-colors duration-100"
          >
            GitHub Repository
          </a>
          <a href="#pipeline" className="hover:text-cinema-text transition-colors duration-100">
            Documentation
          </a>
          <a
            href="https://github.com/403ArkhamS3c/Cadaver#cli-usage"
            target="_blank"
            rel="noopener noreferrer"
            className="hover:text-cinema-text transition-colors duration-100"
          >
            CLI Reference
          </a>
        </nav>
      </div>
    </footer>
  );
}
