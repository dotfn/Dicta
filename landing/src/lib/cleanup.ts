/**
 * Faithful TypeScript port of src-tauri/src/pipeline/cleanup.rs.
 *
 * Includes:
 * - Token-aware `normalizeSentenceSpacing` (fixes `control.Además`, `Terminé.¿Seguimos?`
 *   while preserving URLs, `dotfn.dev`, `tauri.conf.json`, `v1.2`, `3.14`, `U.S.A.`)
 * - Conservative ES/EN `cleanDeterministic` (strips hesitation fillers & duplicate words
 *   while preserving meaningful `"este"` such as `"Necesito revisar este documento hoy"`)
 * - Medium-mode ES/EN self-correction pass guarded by `validateAgainstDrift`
 * - Exact anti-hallucination `validateAgainstDrift` (chatty prefixes, length ratio bounds,
 *   diacritic-stripped 4-char fuzzy prefix token containment >= 55%)
 */

export type CleanupLevel = "off" | "light" | "medium";

export type CleanupSource =
  | "raw"
  | "deterministic"
  | "self_correction"
  | "drift_fallback";

export interface CleanupResult {
  text: string;
  source: CleanupSource;
  elapsedMs: number;
  driftReason?: string;
}

const RE_LETTER = /\p{L}/u;
const RE_ALNUM = /[\p{L}\p{N}]/u;
const RE_UPPER = /\p{Lu}/u;
const RE_LOWER = /\p{Ll}/u;
const RE_ASCII = /^[\x00-\x7F]*$/;

const COMMON_TLDS_AND_EXTENSIONS = new Set([
  "com",
  "dev",
  "app",
  "org",
  "net",
  "io",
  "ai",
  "co",
  "es",
  "ar",
  "js",
  "ts",
  "tsx",
  "jsx",
  "rs",
  "json",
  "md",
  "bin",
  "ggml",
  "css",
  "html",
  "py",
  "sh",
  "dmg",
  "txt",
  "pdf",
  "png",
  "svg",
  "yml",
  "yaml",
  "toml",
  "conf",
]);

function isCommonTldOrExtension(s: string): boolean {
  return COMMON_TLDS_AND_EXTENSIONS.has(s.toLowerCase());
}

function normalizeTokenPunctuation(token: string): string {
  const lower = token.toLowerCase();
  // Skip URLs, emails, paths, identifiers with underscores or query/assignment operators
  if (
    token.includes("://") ||
    token.includes("@") ||
    token.includes("/") ||
    token.includes("\\") ||
    token.includes("_") ||
    token.includes("=") ||
    lower.startsWith("www.")
  ) {
    return token;
  }

  const chars = Array.from(token);
  const len = chars.length;
  let out = "";

  for (let i = 0; i < len; i++) {
    const c = chars[i]!;
    out += c;

    if (i + 1 >= len) {
      continue;
    }

    const next = chars[i + 1]!;
    const nextStartsSentence = RE_LETTER.test(next) || next === "¡" || next === "¿";
    if (!nextStartsSentence) {
      continue;
    }

    if (c === "!" || c === "?") {
      out += " ";
      continue;
    }

    if (c === ".") {
      const afterEllipsis = i >= 2 && chars[i - 1] === "." && chars[i - 2] === ".";
      if (afterEllipsis) {
        out += " ";
        continue;
      }

      // Require a letter before the period (skips decimals/versions like v1.2a or 3.14)
      if (i === 0 || !RE_LETTER.test(chars[i - 1]!)) {
        continue;
      }

      // Preserve initialisms like U.S.A., e.g., i.e.
      const prevSingleLetter = i === 1 || !RE_LETTER.test(chars[i - 2]!);
      const nextSingleWithDot = i + 2 < len && chars[i + 2] === ".";
      const precededByDot = i >= 2 && chars[i - 2] === ".";
      if (prevSingleLetter && (nextSingleWithDot || precededByDot)) {
        continue;
      }

      // Period followed by uppercase or Spanish opening punctuation (e.g. `control.Además`, `listo.¿Vamos?`)
      if (RE_UPPER.test(next) || next === "¡" || next === "¿") {
        out += " ";
        continue;
      }

      // Period followed by lowercase: only split when the right segment clearly looks
      // like a natural Spanish/accented word (e.g. `control.además`) and not a domain/extension.
      if (RE_LOWER.test(next)) {
        let j = i + 1;
        while (j < len && RE_LETTER.test(chars[j]!)) {
          j++;
        }
        const hasMoreDots = j < len && chars[j] === ".";
        if (!hasMoreDots) {
          const suffix = chars.slice(i + 1, j).join("");
          const suffixHasNonAscii = !RE_ASCII.test(suffix);
          if (suffixHasNonAscii && !isCommonTldOrExtension(suffix)) {
            out += " ";
          }
        }
      }
    }
  }

  return out;
}

/**
 * Inserts a space after sentence-ending punctuation (`.`, `!`, `?`) when glued directly
 * to the next word (e.g. `control.Además` -> `control. Además`), without corrupting
 * URLs, domains (`dotfn.dev`), filenames (`tauri.conf.json`), decimals/versions (`v1.2`),
 * or initialisms (`U.S.A.`, `e.g.`).
 */
export function normalizeSentenceSpacing(text: string): string {
  if (!text) return "";
  // Preserve exact whitespace runs while normalizing each non-whitespace token
  return text.replace(/\S+/g, (token) => normalizeTokenPunctuation(token));
}

// Leading hesitation fillers ("Eh, hola", "Um, I think", "Este... mañana")
const RE_START_FILLER =
  /^(?:(?:eh+|emm+|mmm+|um+|uh+|uhm+|er+|este|o\s+sea)[,.\s…]+)+/i;

// Mid-sentence explicit hesitation fillers bounded by punctuation or pauses
const RE_MID_FILLER =
  /(?:,\s*|\.\.\.\s*|…\s*|\s+)(?:eh+|emm+|mmm+|um+|uh+|uhm+)(?:[,.\s…]+|$)/gi;

// Comma-enclosed "o sea," or "este," preserves a single natural comma
const RE_COMMA_O_SEA = /,\s*(?:o\s+sea|este)(?:,\s*|\.\.\.\s*|…\s*)/gi;

// Space-preceded "o sea," or "este," followed by a pause
const RE_O_SEA = /\s+(?:o\s+sea|este)(?:,\s*|\.\.\.\s*|…\s*)/gi;

const RE_SPACE_PUNCT = /\s+([,.;:!?])/g;
const RE_MULTI_COMMA = /,\s*,+/g;
const RE_MULTI_SPACE = /\s{2,}/g;
const RE_ALL_LETTERS = /^\p{L}+$/u;
const RE_TRIM_NON_ALNUM = /^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu;

function collapseAdjacentDuplicates(text: string): string {
  const result: string[] = [];
  let prevNorm = "";
  for (const token of text.trim().split(/\s+/)) {
    if (!token) continue;
    const norm = token.replace(RE_TRIM_NON_ALNUM, "").toLowerCase();
    if (norm && norm === prevNorm && RE_ALL_LETTERS.test(token)) {
      continue;
    }
    prevNorm = norm;
    result.push(token);
  }
  return result.join(" ");
}

function capitalizeFirst(s: string): string {
  const chars = Array.from(s);
  if (chars.length === 0) return "";
  return chars[0]!.toUpperCase() + chars.slice(1).join("");
}

const RE_SPANISH_CUE =
  /[áéíóúñü¿¡]|\b(?:qu[eé]|cu[aá]l(?:es)?|c[oó]mo|d[oó]nde|cu[aá]ndo|qui[eé]n(?:es)?|cu[aá]nt[oa]s?|por\s+qu[eé]|para\s+qu[eé]|est[aá]s?|pod[eé]s|puedes|vamos|ten[eé]s|tienes|quer[eé]s|quieres|genial|gracias)\b/i;

/**
 * Deterministic <1 ms punctuation polish matching `polish_punctuation` in cleanup.rs:
 * removes collisions (`?.`, `!.`, `..`) and balances opening `¿`/`¡` on Spanish questions/exclamations.
 */
export function polishPunctuation(text: string): string {
  let out = text.trim();
  if (!out) return "";

  out = out
    .replace(/\?\./g, "?")
    .replace(/!\./g, "!")
    .replace(/,\./g, ".")
    .replace(/\.,/g, ".")
    .replace(/\s+([,.;:!?])/g, "$1");

  if (!out.includes("...")) {
    while (out.includes("..")) {
      out = out.replace(/\.\./g, ".");
    }
  }

  // Balance single-clause Spanish questions/exclamations missing opening ¿ or ¡
  if (out.endsWith("?") && !out.includes("¿") && RE_SPANISH_CUE.test(out)) {
    const lastSep = Math.max(out.lastIndexOf(". "), out.lastIndexOf("! "));
    if (lastSep >= 0) {
      const splitAt = lastSep + 2;
      out = `${out.slice(0, splitAt)}¿${out.slice(splitAt)}`;
    } else {
      out = `¿${out}`;
    }
  } else if (out.endsWith("!") && !out.includes("¡") && RE_SPANISH_CUE.test(out)) {
    const lastSep = Math.max(out.lastIndexOf(". "), out.lastIndexOf("? "));
    if (lastSep >= 0) {
      const splitAt = lastSep + 2;
      out = `${out.slice(0, splitAt)}¡${out.slice(splitAt)}`;
    } else {
      out = `¡${out}`;
    }
  }

  return normalizeSentenceSpacing(out);
}

/**
 * Deterministic, zero-latency ES/EN filler stripper from cleanup.rs.
 * Conservative by design so real words (like meaningful "este") are preserved.
 */
export function cleanDeterministic(raw: string): string {
  let out = raw.trim();
  if (!out) return "";

  out = out.replace(RE_START_FILLER, "");
  out = out.replace(RE_MID_FILLER, " ");
  out = out.replace(RE_COMMA_O_SEA, ", ");
  out = out.replace(RE_O_SEA, " ");
  out = collapseAdjacentDuplicates(out);

  out = out.replace(RE_MULTI_COMMA, ",");
  out = out.replace(RE_SPACE_PUNCT, "$1");
  out = normalizeSentenceSpacing(out);
  out = out.replace(RE_MULTI_SPACE, " ");
  out = out.replace(/^[\s,]+|[\s,]+$/g, "");

  if (!out) {
    return normalizeSentenceSpacing(raw.trim());
  }

  return polishPunctuation(capitalizeFirst(out));
}

/**
 * Conservative ES/EN speaker self-correction patterns for Medium mode,
 * always validated afterwards by `validateAgainstDrift`.
 */
const SELF_CORRECTION_PATTERNS: Array<[RegExp, string]> = [
  // ES: "a las dos, mejor a las tres" / "el lunes, digo el martes" / "a las dos... no, mejor a las tres"
  [
    /\b(?:a\s+las\s+[\p{L}\p{N}]+|el\s+[\p{L}\p{N}]+|mañana|hoy)\s*(?:,|\.{2,3}|…|—|-)?\s*(?:no,?\s*)?(?:mejor|digo|perdón|o\s+mejor)\s+/giu,
    "",
  ],
  // EN: "at two, actually at three" / "on Friday, no wait make it Monday"
  [
    /\b(?:at\s+[\p{L}\p{N}]+|on\s+[\p{L}\p{N}]+|tomorrow|today)\s*(?:,|\.{2,3}|…|—|-)?\s*(?:no,?\s*)?(?:actually|wait|make\s+it|make\s+that|i\s+mean)\s+/giu,
    "",
  ],
  // EN: "send it to Ana, actually no, to Pedro" -> "send it to Pedro"
  [
    /\bto\s+[\p{L}\p{N}]+\s*(?:,|\.{2,3}|…|—|-)?\s*(?:actually\s+no|no,?\s*actually|no\s+wait),?\s*(?=to\s+)/giu,
    "",
  ],
  // ES: "mandaselo a Ana, perdón, a Pedro" -> "mandaselo a Pedro"
  [
    /\ba\s+[\p{L}\p{N}]+\s*(?:,|\.{2,3}|…|—|-)?\s*(?:perdón|no,?\s*mejor|digo),?\s*(?=a\s+)/giu,
    "",
  ],
];

const FORBIDDEN_PREFIXES = [
  "claro,",
  "claro:",
  "aquí tienes",
  "aqui tienes",
  "por supuesto",
  "como modelo",
  "sure,",
  "here is",
  "here's the cleaned",
  "cleaned transcript:",
  "transcript:",
  "i cannot",
  "no puedo",
] as const;

const DIACRITIC_MAP: Record<string, string> = {
  á: "a",
  à: "a",
  ä: "a",
  â: "a",
  é: "e",
  è: "e",
  ë: "e",
  ê: "e",
  í: "i",
  ì: "i",
  ï: "i",
  î: "i",
  ó: "o",
  ò: "o",
  ö: "o",
  ô: "o",
  ú: "u",
  ù: "u",
  ü: "u",
  û: "u",
  ñ: "n",
};

function stripDiacriticsLower(word: string): string {
  let out = "";
  for (const ch of word.toLowerCase()) {
    out += DIACRITIC_MAP[ch] ?? ch;
  }
  return out;
}

function normalizedContentTokens(s: string): Set<string> {
  const tokens = new Set<string>();
  const parts = s.split(/[^\p{L}\p{N}]+/u);
  for (const part of parts) {
    if (!part) continue;
    const norm = stripDiacriticsLower(part);
    if (norm.length >= 2) {
      tokens.add(norm);
    }
  }
  return tokens;
}

function fuzzyPrefixMatch(token: string, rawSet: Set<string>): boolean {
  if (token.length < 4) {
    return false;
  }
  const prefix = token.slice(0, 4);
  for (const r of rawSet) {
    if (r.startsWith(prefix)) {
      return true;
    }
  }
  return false;
}

export type DriftValidationResult = { ok: true } | { ok: false; reason: string };

/**
 * Guards against hallucination, chatty prefixes, or answering questions.
 * Faithful port of `validate_against_drift` from cleanup.rs.
 */
export function validateAgainstDrift(
  raw: string,
  cleaned: string,
): DriftValidationResult {
  const cleanedTrimmed = cleaned.trim();
  if (!cleanedTrimmed) {
    return { ok: false, reason: "salida vacía" };
  }

  const lower = cleanedTrimmed.toLowerCase();
  if (FORBIDDEN_PREFIXES.some((p) => lower.startsWith(p))) {
    return { ok: false, reason: "prefijo conversacional del LLM" };
  }

  const rawLen = Math.max(1, Array.from(raw).length);
  const cleanLen = Array.from(cleanedTrimmed).length;
  const ratio = cleanLen / rawLen;

  // Cleanup should rarely expand text significantly
  if (ratio > 1.32 && cleanLen - rawLen > 18) {
    return { ok: false, reason: `texto expandido (${ratio.toFixed(2)}x)` };
  }

  // If cleanup deleted almost everything on a non-tiny sentence, suspect drift
  const rawWords = raw.trim().split(/\s+/).filter(Boolean).length;
  if (ratio < 0.22 && rawWords > 6) {
    return {
      ok: false,
      reason: `demasiado contenido eliminado (${ratio.toFixed(2)}x)`,
    };
  }

  // Token containment: at least 55% of non-trivial output tokens must appear in raw input
  const rawTokens = normalizedContentTokens(raw);
  const cleanTokens = normalizedContentTokens(cleanedTrimmed);

  if (cleanTokens.size > 0 && rawTokens.size > 0) {
    let matched = 0;
    for (const token of cleanTokens) {
      if (rawTokens.has(token) || fuzzyPrefixMatch(token, rawTokens)) {
        matched++;
      }
    }
    const precision = matched / cleanTokens.size;
    if (precision < 0.55) {
      return {
        ok: false,
        reason: `baja fidelidad léxica (${Math.round(precision * 100)}% coincidencia)`,
      };
    }
  }

  return { ok: true };
}

/**
 * Full dicta cleanup stage returning text, CleanupSource, and elapsed time.
 */
export function runCleanupPipeline(
  raw: string,
  level: CleanupLevel,
): CleanupResult {
  const started = typeof performance !== "undefined" ? performance.now() : Date.now();
  const elapsed = () =>
    Math.max(
      0,
      Math.round(
        (typeof performance !== "undefined" ? performance.now() : Date.now()) -
          started,
      ),
    );

  const trimmed = raw.trim();
  if (!trimmed || level === "off") {
    return {
      text: normalizeSentenceSpacing(trimmed),
      source: "raw",
      elapsedMs: elapsed(),
    };
  }

  const deterministic = cleanDeterministic(trimmed);

  // Very short 1–2 word utterances stay purely deterministic (mirrors cleanup.rs)
  const wordCount = trimmed.split(/\s+/).filter(Boolean).length;
  if (level === "light" || wordCount <= 2) {
    return {
      text: deterministic,
      source: "deterministic",
      elapsedMs: elapsed(),
    };
  }

  // Medium: apply self-corrections on top of deterministic cleanup and pass through drift guard
  let candidate = deterministic;
  let appliedSelfCorrection = false;
  for (const [pattern, replacement] of SELF_CORRECTION_PATTERNS) {
    const next = candidate.replace(pattern, replacement);
    if (next !== candidate) {
      appliedSelfCorrection = true;
      candidate = next;
    }
  }

  if (!appliedSelfCorrection) {
    return {
      text: deterministic,
      source: "deterministic",
      elapsedMs: elapsed(),
    };
  }

  candidate = candidate
    .replace(RE_MULTI_COMMA, ",")
    .replace(RE_SPACE_PUNCT, "$1")
    .replace(RE_MULTI_SPACE, " ")
    .replace(/^[\s,]+|[\s,]+$/g, "");
  candidate = polishPunctuation(capitalizeFirst(normalizeSentenceSpacing(candidate)));

  if (!RE_ALNUM.test(candidate)) {
    return {
      text: deterministic,
      source: "deterministic",
      elapsedMs: elapsed(),
    };
  }

  const drift = validateAgainstDrift(trimmed, candidate);
  if (!drift.ok) {
    return {
      text: normalizeSentenceSpacing(trimmed),
      source: "drift_fallback",
      elapsedMs: elapsed(),
      driftReason: drift.reason,
    };
  }

  return {
    text: candidate,
    source: "self_correction",
    elapsedMs: elapsed(),
  };
}

/**
 * Convenience wrapper returning just the cleaned string (used in CraftBento preview).
 */
export function cleanTranscript(raw: string, level: CleanupLevel): string {
  return runCleanupPipeline(raw, level).text;
}
