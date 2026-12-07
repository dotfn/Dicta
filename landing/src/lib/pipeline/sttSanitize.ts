/**
 * Faithful TypeScript port of pre/post-STT logic from src-tauri/src/pipeline/stt.rs.
 *
 * - Rejects accidental micro-taps (< 180 ms / 2,880 samples at 16 kHz)
 * - Zero-pads short clips (< 1.1 s / 17,600 samples) because Whisper expects >= 1 s chunks
 * - Strips inline Whisper non-speech tags ([BLANK_AUDIO], (silencio), [Música], ♪/♫)
 * - Rejects zero-alphanumeric outputs and known Whisper subtitle silence hallucinations
 */

/** Minimum ~180 ms of audio at 16 kHz to avoid Whisper artifacts on micro-taps. */
export const MIN_STT_SAMPLES = 2_880;

/** Pad short clips (< 1.1 s at 16 kHz) with trailing silence for stable Whisper framing. */
export const SHORT_CLIP_PAD_SAMPLES = 17_600;

export type DictationLanguage = "auto" | "es" | "en";

export function dictationLanguageToWhisperCode(
  choice: DictationLanguage,
): "spanish" | "english" | undefined {
  if (choice === "es") return "spanish";
  if (choice === "en") return "english";
  return undefined;
}

/**
 * Applies dicta's exact minimum-length rejection and 1.1 s zero-padding before
 * passing 16 kHz PCM into Whisper.
 */
export function prepareSamplesForWhisper(
  samples16k: Float32Array,
): Float32Array | null {
  if (samples16k.length < MIN_STT_SAMPLES) {
    return null;
  }
  if (samples16k.length < SHORT_CLIP_PAD_SAMPLES) {
    const padded = new Float32Array(SHORT_CLIP_PAD_SAMPLES);
    padded.set(samples16k, 0);
    return padded;
  }
  return samples16k;
}

const RE_BRACKET_NOISE =
  /[\[\(]\s*(?:blank[_\s-]*audio|silence|silencio|sin\s+audio|music|m[uú]sica|applause|aplausos|laughter|risas|noise|ruido|inaudible|speaking[^\]]*)\s*[\]\)]/gi;

const RE_HAS_ALNUM = /[\p{L}\p{N}]/u;
const RE_TRIM_NON_ALNUM = /^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu;

const KNOWN_HALLUCINATIONS = [
  "thank you for watching",
  "thanks for watching",
  "gracias por ver",
  "gracias por ver el video",
  "gracias por ver este video",
  "subtitles by",
  "subtítulos por",
  "subtítulos realizados por",
  "subtítulos realizados por la comunidad de amara.org",
  "amara.org",
] as const;

const KNOWN_NOISE_SEGMENTS = new Set([
  "[BLANK_AUDIO]",
  "(BLANK_AUDIO)",
  "[SILENCE]",
  "(SILENCE)",
  "[SILENCIO]",
  "(SILENCIO)",
  "[MUSIC]",
  "(MUSIC)",
  "[MÚSICA]",
  "(MÚSICA)",
  "[APPLAUSE]",
  "(APPLAUSE)",
  "[APLAUSOS]",
  "(APLAUSOS)",
  "THANK YOU.",
  "SUBTITLES BY",
]);

/**
 * Strips non-speech Whisper markers (e.g. `[BLANK_AUDIO]`, `(silencio)`, `[Música]`,
 * music notes, and empty/punctuation-only outputs) and well-known subtitle hallucinations.
 */
export function sanitizeTranscript(raw: string): string {
  const stripped = raw.replace(RE_BRACKET_NOISE, " ");
  const collapsed = stripped
    .replace(/[♪♫]/g, " ")
    .trim()
    .replace(/\s+/g, " ");

  if (!collapsed) {
    return "";
  }

  // Reject outputs with zero alphanumeric characters (e.g. "...", ".", "-", "?")
  if (!RE_HAS_ALNUM.test(collapsed)) {
    return "";
  }

  // Filter classic multi-word Whisper silence hallucinations (subtitle corpora artifacts)
  const normalized = collapsed.replace(RE_TRIM_NON_ALNUM, "").toLowerCase();
  if (
    KNOWN_HALLUCINATIONS.some(
      (h) => normalized === h || normalized.startsWith("subtítulos realizados por"),
    )
  ) {
    return "";
  }

  return collapsed;
}

export function stripWhisperArtifacts(segment: string): string {
  const trimmed = segment.trim();
  if (!trimmed) {
    return "";
  }
  const upper = trimmed.toUpperCase();
  if (KNOWN_NOISE_SEGMENTS.has(upper)) {
    return "";
  }
  return sanitizeTranscript(trimmed);
}
