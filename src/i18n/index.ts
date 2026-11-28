import type { ResolvedUiLanguage, UiLanguage } from "../types";
import { translations, type TranslationDict } from "./translations";

export { translations };
export type { TranslationDict };

const UI_LANG_CACHE_KEY = "dicta-ui-lang";

/**
 * Mirrors Rust's `config::resolve_language_from_tags`:
 * Spanish (`es`, `es-*`, `es_*`) -> `es`; everything else -> `en`.
 */
export function resolveLanguageFromTags(tags: readonly string[]): ResolvedUiLanguage {
  const first = tags[0]?.trim().toLowerCase() ?? "";
  if (first === "es" || first.startsWith("es-") || first.startsWith("es_")) {
    return "es";
  }
  return "en";
}

export function resolveUiLanguage(
  preference: UiLanguage,
  systemTags: readonly string[],
): ResolvedUiLanguage {
  if (preference === "en" || preference === "es") {
    return preference;
  }
  return resolveLanguageFromTags(systemTags);
}

export function getBrowserPreferredLanguages(): string[] {
  if (typeof navigator === "undefined") return ["en"];
  if (Array.isArray(navigator.languages) && navigator.languages.length > 0) {
    return [...navigator.languages];
  }
  return navigator.language ? [navigator.language] : ["en"];
}

export function readForcedLangFromUrl(): ResolvedUiLanguage | null {
  if (typeof window === "undefined") return null;
  const forced = new URLSearchParams(window.location.search).get("lang");
  if (forced === "en" || forced === "es") {
    return forced;
  }
  return null;
}

export function applyDocumentLang(lang: ResolvedUiLanguage) {
  if (typeof document !== "undefined") {
    document.documentElement.lang = lang;
  }
  try {
    localStorage.setItem(UI_LANG_CACHE_KEY, lang);
  } catch {
    // Ignore storage errors
  }
}

export function getTranslations(lang: ResolvedUiLanguage): TranslationDict {
  return translations[lang];
}
