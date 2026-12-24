interface LogoProps {
  size?: number;
  className?: string;
}

/** The Cadaver mark — the brand PNG (hexagonal C in a targeting frame). */
export function Logo({ size = 28, className }: LogoProps) {
  return (
    <img
      src="/cadaver_logo.png"
      alt=""
      aria-hidden="true"
      width={size}
      height={size}
      className={`shrink-0 object-contain rounded-[4px] ${className ?? ""}`}
    />
  );
}
