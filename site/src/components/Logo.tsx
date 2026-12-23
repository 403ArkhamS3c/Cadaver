interface LogoProps {
  size?: number;
  className?: string;
}

/** The Cadaver mark: hexagonal specimen outline with a cyan core. */
export function Logo({ size = 28, className }: LogoProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 28 28"
      fill="none"
      aria-hidden="true"
      className={`shrink-0 ${className ?? ""}`}
    >
      <rect x="1" y="1" width="26" height="26" rx="4" fill="#121A16" stroke="#36C98F" strokeWidth="1.25" />
      <path d="M14 6L21 10V18L14 22L7 18V10L14 6Z" stroke="#36C98F" strokeWidth="1.25" />
      <circle cx="14" cy="14" r="2.5" fill="#65B8C5" />
      <path d="M14 6V11.5M14 16.5V22M7 10L11.8 12.8M16.2 15.2L21 18" stroke="#29372F" strokeWidth="1" />
    </svg>
  );
}
