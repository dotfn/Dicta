/**
 * Faithful TypeScript port of smart cursor spacing from src-tauri/src/pipeline/inject.rs.
 *
 * Ensures consecutive dictations never glue together (`control.Además` -> `control. Además`)
 * while never prepending a space at field start, after whitespace/opening punctuation,
 * or before closing punctuation.
 */

export const CONSECUTIVE_FALLBACK_WINDOW_MS = 12_000;

export type CursorPrecedingChar =
  | { kind: "at_start" }
  | { kind: "char"; value: string }
  | { kind: "unknown" };

const CLOSING_PUNCT = new Set([".", ",", ";", ":", "!", "?", ")", "]", "}", "»"]);
const OPENING_OR_BREAK_CHARS = new Set([
  "(",
  "[",
  "{",
  '"',
  "'",
  "«",
  "¿",
  "¡",
  "\n",
  "\r",
]);
const PREV_SENTENCE_END_CHARS = new Set([".", "!", "?", ",", ";", ":", ")", "]"]);
const RE_ALNUM = /[\p{L}\p{N}]/u;

/**
 * Decides whether a single leading space should be prepended before pasting `nextText`
 * so consecutive dictations in the same input don't glue together.
 */
export function shouldPrependSpace(
  preceding: CursorPrecedingChar,
  prevText: string | null | undefined,
  elapsedSincePrevMs: number | null | undefined,
  sameApp: boolean,
  nextText: string,
): boolean {
  const trimmed = nextText.trim();
  const firstNext = Array.from(trimmed)[0];
  if (!firstNext) {
    return false;
  }

  // Never prepend space before closing punctuation
  if (CLOSING_PUNCT.has(firstNext)) {
    return false;
  }

  if (preceding.kind === "at_start") {
    return false;
  }

  if (preceding.kind === "char") {
    const prevCh = preceding.value;
    if (/\s/.test(prevCh) || OPENING_OR_BREAK_CHARS.has(prevCh)) {
      return false;
    }
    return true;
  }

  // Unknown cursor context: fallback to recent consecutive paste in the same app
  if (!sameApp) {
    return false;
  }
  if (
    elapsedSincePrevMs === null ||
    elapsedSincePrevMs === undefined ||
    elapsedSincePrevMs > CONSECUTIVE_FALLBACK_WINDOW_MS
  ) {
    return false;
  }
  const prev = prevText?.trim();
  if (!prev) {
    return false;
  }
  const prevChars = Array.from(prev);
  const lastPrev = prevChars[prevChars.length - 1];
  if (!lastPrev) {
    return false;
  }
  return RE_ALNUM.test(lastPrev) || PREV_SENTENCE_END_CHARS.has(lastPrev);
}

export interface CursorInsertionResult {
  nextText: string;
  nextCaret: number;
  prependedSpace: boolean;
}

/**
 * Applies dicta's cursor-aware spacing rules directly to a textarea buffer.
 */
export function computeCursorInsertion(
  currentText: string,
  selectionStart: number,
  selectionEnd: number,
  textToInsert: string,
  lastInjection?: { text: string; atMs: number } | null,
  nowMs: number = Date.now(),
): CursorInsertionResult {
  const clean = textToInsert.trim();
  if (!clean) {
    return {
      nextText: currentText,
      nextCaret: selectionStart,
      prependedSpace: false,
    };
  }

  const before = currentText.slice(0, selectionStart);
  const after = currentText.slice(selectionEnd);
  const beforeChars = Array.from(before);
  const preceding: CursorPrecedingChar =
    beforeChars.length === 0
      ? { kind: "at_start" }
      : { kind: "char", value: beforeChars[beforeChars.length - 1]! };

  const elapsedMs = lastInjection ? Math.max(0, nowMs - lastInjection.atMs) : null;
  const prependedSpace = shouldPrependSpace(
    preceding,
    lastInjection?.text ?? null,
    elapsedMs,
    true,
    clean,
  );

  const afterFirst = Array.from(after)[0];
  const needsTrailSpace =
    Boolean(afterFirst) &&
    !/\s/.test(afterFirst!) &&
    !CLOSING_PUNCT.has(afterFirst!);

  const insertion = `${prependedSpace ? " " : ""}${clean}${needsTrailSpace ? " " : ""}`;
  const nextText = `${before}${insertion}${after}`;
  const nextCaret = before.length + insertion.length;

  return { nextText, nextCaret, prependedSpace };
}
