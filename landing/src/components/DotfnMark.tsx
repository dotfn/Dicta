interface DotfnMarkProps {
  /** Height in px; width scales cleanly at 2:1 to match the cropped mark bounds. */
  size?: number;
  className?: string;
}

/** Official dotfn vector mark (dot + fn in Urbanist 600 proportions, tightly cropped 2:1). */
export function DotfnMark({ size = 14, className = "" }: DotfnMarkProps) {
  const width = Math.round(size * 2);
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="6 18 52 26"
      width={width}
      height={size}
      className={className}
      aria-hidden="true"
    >
      <circle cx="14.93" cy="32" r="8" fill="currentColor" />
      <path
        fill="currentColor"
        d="M36.58 24.10L36.58 27.50L40.81 27.50L40.81 30.62L36.58 30.62L36.58 42.50L33.46 42.50L33.46 30.62L31.68 30.62L31.68 27.50L33.46 27.50L33.46 24.10Q33.46 22.87 34.06 21.85Q34.66 20.84 35.68 20.24Q36.69 19.64 37.93 19.64Q38.83 19.64 39.69 20Q40.54 20.36 41.22 21.11L38.98 23.32Q38.82 23.05 38.53 22.90Q38.23 22.76 37.93 22.76Q37.38 22.76 36.98 23.15Q36.58 23.54 36.58 24.10ZM57.07 33.09L57.07 42.50L53.95 42.50L53.95 33.86Q53.950 32.86 53.47 32.03Q52.98 31.20 52.16 30.72Q51.34 30.23 50.32 30.23Q49.33 30.23 48.51 30.72Q47.68 31.20 47.19 32.03Q46.69 32.86 46.69 33.86L46.69 42.50L43.57 42.50L43.57 27.50L46.69 27.50L46.69 29.09Q47.47 28.16 48.61 27.62Q49.75 27.08 51.070 27.08Q52.74 27.08 54.10 27.89Q55.47 28.70 56.27 30.07Q57.07 31.43 57.07 33.09Z"
      />
    </svg>
  );
}
