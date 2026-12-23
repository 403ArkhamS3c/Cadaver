import type { SVGProps } from "react";

/**
 * Minimal stroke-based icon set. Replaces the Material Symbols webfont from
 * the design (which required a CDN) with inline SVG — zero network, zero
 * extra font payload. All icons share a 24x24 grid and use currentColor.
 */

const PATHS = {
  // code brackets — nav "GitHub"
  code: <path d="M8.5 7.5 4 12l4.5 4.5M15.5 7.5 20 12l-4.5 4.5" />,
  // arrow_forward — CTA
  arrowForward: <path d="M4.5 12h14M13 6.5 18.5 12 13 17.5" />,
  // menu_book — documentation
  menuBook: (
    <>
      <path d="M12 6.5C10.5 5.3 8.6 4.8 6 5v13c2.6-.2 4.5.3 6 1.5 1.5-1.2 3.4-1.7 6-1.5V5c-2.6-.2-4.5.3-6 1.5Z" />
      <path d="M12 6.5v13" />
    </>
  ),
  // check — feature bullets
  check: <path d="m5 12.5 4.5 4.5L19 7.5" />,
  // open_in_new — external links
  openInNew: (
    <>
      <path d="M14 5h5v5M19 5l-8 8" />
      <path d="M18 14v4.5A1.5 1.5 0 0 1 16.5 20h-11A1.5 1.5 0 0 1 4 18.5v-11A1.5 1.5 0 0 1 5.5 6H10" />
    </>
  ),
  // data_array — stage 01
  dataArray: (
    <>
      <path d="M7 4C5.5 4 5 5 5 8s-.5 4-2 4c1.5 0 2 1 2 4s.5 4 2 4" />
      <path d="M17 4c1.5 0 2 1 2 4s.5 4 2 4c-1.5 0-2 1-2 4s-.5 4-2 4" />
      <path d="M9.5 9.5h5M9.5 14.5h5" />
    </>
  ),
  // account_tree — stage 02
  accountTree: (
    <>
      <rect x="9" y="4" width="6" height="5" rx="1" />
      <rect x="3.5" y="15" width="6" height="5" rx="1" />
      <rect x="14.5" y="15" width="6" height="5" rx="1" />
      <path d="M12 9v3M6.5 15v-3h11v3" />
    </>
  ),
  // hub — import inspection
  hub: (
    <>
      <circle cx="12" cy="12" r="2.5" />
      <circle cx="12" cy="4.5" r="2" />
      <circle cx="5" cy="17.5" r="2" />
      <circle cx="19" cy="17.5" r="2" />
      <path d="M12 6.5v3M10 13.5 6.4 16M14 13.5l3.6 2.5" />
    </>
  ),
  // fact_check — stage 04
  factCheck: (
    <>
      <path d="M5 6.5A1.5 1.5 0 0 1 6.5 5H14l4 4v9.5A1.5 1.5 0 0 1 16.5 20h-10A1.5 1.5 0 0 1 5 18.5Z" />
      <path d="M13.5 5v4.5H18" />
      <path d="m8.5 14 2 2 4-4" />
    </>
  ),
  // developer_board — PE structure
  developerBoard: (
    <>
      <rect x="4" y="5.5" width="16" height="13" rx="1.5" />
      <path d="M8 9h3v3H8zM13 9h3M13 12h3M8 15h8" />
      <path d="M9 3v2.5M15 3v2.5M9 18.5V21M15 18.5V21" />
    </>
  ),
  // view_column — section analysis
  viewColumn: (
    <>
      <rect x="4" y="5" width="16" height="14" rx="1.5" />
      <path d="M9.3 5v14M14.7 5v14" />
    </>
  ),
  // text_snippet — string extraction
  textSnippet: (
    <>
      <path d="M6 4.5h8.5L19 9v10.5H6Z" />
      <path d="M14 4.5V9h4.5" />
      <path d="M8.5 12.5h7M8.5 15.5h7M8.5 18h4" />
    </>
  ),
  // flag — static indicators
  flag: <path d="M6 20V4.5m0 .5h11l-2.5 4L17 13H6" />,
  // description — structured reporting
  description: (
    <>
      <path d="M6 4.5h12v15H6z" />
      <path d="M9 8.5h6M9 11.5h6M9 14.5h6M9 17.5h3.5" />
    </>
  ),
} as const;

export type IconName = keyof typeof PATHS;

interface IconProps extends SVGProps<SVGSVGElement> {
  name: IconName;
}

export function Icon({ name, ...props }: IconProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.6}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
      {...props}
    >
      {PATHS[name]}
    </svg>
  );
}
