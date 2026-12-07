import type { SVGProps } from "react";

type BrandIconProps = SVGProps<SVGSVGElement> & { size?: number };

/**
 * Official dotfn vector mark (dot + fn in Urbanist 600 proportions).
 * Tightly cropped to the exact optical bounding box (2:1 aspect ratio)
 * so it renders crisp and legible at every size with zero wasted padding.
 */
export function DotfnMark({ size = 16, ...props }: BrandIconProps) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="6 18 52 26"
      width={size * 2}
      height={size}
      aria-hidden="true"
      focusable="false"
      {...props}
    >
      <circle cx="14.93" cy="31.8" r="7.4" fill="currentColor" />
      <path
        fill="currentColor"
        d="M36.58 24.10L36.58 27.50L40.81 27.50L40.81 30.62L36.58 30.62L36.58 42.50L33.46 42.50L33.46 30.62L31.68 30.62L31.68 27.50L33.46 27.50L33.46 24.10Q33.46 22.87 34.06 21.85Q34.66 20.84 35.68 20.24Q36.69 19.64 37.93 19.64Q38.83 19.64 39.69 20Q40.54 20.36 41.22 21.11L38.98 23.32Q38.82 23.05 38.53 22.90Q38.23 22.76 37.93 22.76Q37.38 22.76 36.98 23.15Q36.58 23.54 36.58 24.10ZM57.07 33.09L57.07 42.50L53.95 42.50L53.95 33.86Q53.950 32.86 53.47 32.03Q52.98 31.20 52.16 30.72Q51.34 30.23 50.32 30.23Q49.33 30.23 48.51 30.72Q47.68 31.20 47.19 32.03Q46.69 32.86 46.69 33.86L46.69 42.50L43.57 42.50L43.57 27.50L46.69 27.50L46.69 29.09Q47.47 28.16 48.61 27.62Q49.75 27.08 51.070 27.08Q52.74 27.08 54.10 27.89Q55.47 28.70 56.27 30.07Q57.07 31.43 57.07 33.09Z"
      />
    </svg>
  );
}

export function GithubIcon({ size = 14, ...props }: BrandIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="currentColor"
      aria-hidden="true"
      focusable="false"
      {...props}
    >
      <path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12" />
    </svg>
  );
}

export function LinkedInIcon({ size = 14, ...props }: BrandIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="currentColor"
      aria-hidden="true"
      focusable="false"
      {...props}
    >
      <path d="M20.447 20.452h-3.554v-5.569c0-1.328-.027-3.037-1.852-3.037-1.853 0-2.136 1.445-2.136 2.939v5.667H9.351V9h3.414v1.561h.046c.477-.9 1.637-1.85 3.37-1.85 3.601 0 4.267 2.37 4.267 5.455v6.286zM5.337 7.433a2.062 2.062 0 0 1-2.063-2.065 2.064 2.064 0 1 1 2.063 2.065zm1.782 13.019H3.555V9h3.564v11.452zM22.225 0H1.771C.792 0 0 .774 0 1.729v20.542C0 23.227.792 24 1.771 24h20.451C23.2 24 24 23.227 24 22.271V1.729C24 .774 23.2 0 22.222 0h.003z" />
    </svg>
  );
}

export function XIcon({ size = 13, ...props }: BrandIconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="currentColor"
      aria-hidden="true"
      focusable="false"
      {...props}
    >
      <path d="M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z" />
    </svg>
  );
}
