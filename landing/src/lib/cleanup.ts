/**
 * Deterministic ES + EN transcript cleanup mirrored from src-tauri/src/pipeline/cleanup.rs.
 * Runs instantaneously (< 1 ms) in the browser after runonweb/stt produces raw Whisper text.
 */

export type CleanupLevel = "off" | "light" | "medium";

const FILLER_PATTERNS: RegExp[] = [
  // Spanish fillers (preserving meaningful "este" unless followed by hesitation ellipsis)
  /(?:\b(?:eh+|emm+|mmm+|esteee+|bueno,\s*nada|o\s+sea)\b[,:]?|\beste\.{2,3})/gi,
  // English fillers
  /\b(?:um+|uh+|uhm+|er+|ah+)\b[,.]?/gi,
  /(?:^|\s)you know,?\s+/gi,
];

const SELF_CORRECTION_PATTERNS: Array<[RegExp, string]> = [
  // "a las dos, mejor a las tres" / "a las dos... no, mejor a las tres" -> "a las tres"
  [
    /\b(?:a\s+las\s+\w+|el\s+\w+|mañana|hoy)\s*(?:,|\.{2,3}|—|-)?\s*(?:no,?\s*)?(?:mejor|digo|perdón|o\s+mejor)\s+/gi,
    "",
  ],
  // "at two, actually at three" / "on Friday, no wait make it Monday"
  [
    /\b(?:at\s+\w+|on\s+\w+|tomorrow|today)\s*(?:,|\.{2,3}|—|-)?\s*(?:no,?\s*)?(?:actually|wait|make\s+it|make\s+that|i\s+mean)\s+/gi,
    "",
  ],
];

export function cleanTranscript(raw: string, level: CleanupLevel): string {
  const trimmed = raw.replace(/\s+/g, " ").trim();
  if (!trimmed) return "";
  if (level === "off") return trimmed;

  let text = trimmed;

  for (const pattern of FILLER_PATTERNS) {
    text = text.replace(pattern, " ");
  }

  if (level === "medium") {
    for (const [pattern, replacement] of SELF_CORRECTION_PATTERNS) {
      text = text.replace(pattern, replacement);
    }
    // Collapse immediate repeated words ("the the", "que que")
    text = text.replace(/\b(\p{L}+)\s+\1\b/giu, "$1");
  }

  // Normalize ellipses & stray leading punctuation
  text = text
    .replace(/\.{2,}/g, " ")
    .replace(/\s+([,.;:!?])/g, "$1")
    .replace(/^[,.;:\s]+/, "")
    .replace(/\s{2,}/g, " ")
    .trim();

  // Ensure space after sentence punctuation without breaking URLs/domains/versions (e.g. dotfn.dev, v1.2)
  text = text.replace(/([.!?])([A-ZÁÉÍÓÚÑ][a-záéíóúñ]+)/g, "$1 $2");

  if (!text) return trimmed;

  // Capitalize first letter and close sentence with period if unpunctuated
  text = text.charAt(0).toUpperCase() + text.slice(1);
  if (!/[.!?…]$/.test(text)) {
    text = `${text}.`;
  }

  return text;
}
