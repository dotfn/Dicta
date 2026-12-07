use crate::config::{LanguageChoice, ResolvedUiLanguage};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
};

/// Smaller models (`base`, `small`) benefit from BeamSearch(2) on short clips (<= 8 s);
/// `large` models already have top accuracy with Greedy and run ~2x faster.
const BEAM_SEARCH_MAX_SAMPLES: usize = 16_000 * 8;

pub struct SttResult {
    pub text: String,
    pub elapsed_ms: u64,
}

struct LoadedModel {
    path: PathBuf,
    _ctx: WhisperContext,
    state: WhisperState,
}

/// Keeps both the Metal `WhisperContext` and its reusable `WhisperState` warm in memory
/// across dictations so each push-to-talk release only pays inference time, never model
/// load or KV/mel buffer reallocation time.
pub struct WhisperEngine {
    loaded: Mutex<Option<LoadedModel>>,
}

impl Default for WhisperEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl WhisperEngine {
    pub fn new() -> Self {
        Self {
            loaded: Mutex::new(None),
        }
    }

    pub fn invalidate_cache(&self) {
        if let Ok(mut guard) = self.loaded.lock() {
            *guard = None;
        }
    }

    pub fn invalidate_if_path(&self, path: &Path) {
        if let Ok(mut guard) = self.loaded.lock() {
            if guard.as_ref().is_some_and(|m| m.path == path) {
                *guard = None;
            }
        }
    }

    /// Loads the selected Whisper model and initializes its reusable Metal `WhisperState`
    /// ahead of the first dictation so the user never pays cold-start load latency.
    pub fn preload(&self, model_path: &Path) {
        if !model_path.is_file() {
            return;
        }
        let Ok(mut guard) = self.loaded.lock() else {
            return;
        };
        if guard.as_ref().is_some_and(|m| m.path == model_path) {
            return;
        }
        if let Ok(loaded) = load_model_with_state(model_path, ResolvedUiLanguage::Es) {
            *guard = Some(loaded);
        }
    }

    pub fn transcribe(
        &self,
        model_path: &Path,
        samples_16k: &[f32],
        language: LanguageChoice,
        ui_lang: ResolvedUiLanguage,
        initial_prompt: &str,
    ) -> Result<SttResult, String> {
        if !model_path.exists() {
            return Err(match ui_lang {
                ResolvedUiLanguage::En => format!(
                    "Whisper model not found at {}. Download it in Settings → Models.",
                    model_path.display()
                ),
                ResolvedUiLanguage::Es => format!(
                    "No se encontró el modelo Whisper en {}. Descárgalo desde Ajustes → Modelos.",
                    model_path.display()
                ),
            });
        }

        // Minimum ~180ms of audio at 16kHz to avoid whisper artifacts on accidental micro-taps
        if samples_16k.len() < 2_880 {
            return Ok(SttResult {
                text: String::new(),
                elapsed_ms: 0,
            });
        }

        // Pad short clips (< 1.1s) with silence because whisper expects >= 1s chunks
        let mut padded;
        let audio = if samples_16k.len() < 17_600 {
            padded = Vec::with_capacity(17_600);
            padded.extend_from_slice(samples_16k);
            padded.resize(17_600, 0.0);
            &padded[..]
        } else {
            samples_16k
        };

        let started = Instant::now();

        let mut guard = self.loaded.lock().map_err(|_| match ui_lang {
            ResolvedUiLanguage::En => "Whisper engine lock poisoned".to_string(),
            ResolvedUiLanguage::Es => "Motor Whisper bloqueado internamente".to_string(),
        })?;

        let needs_load = match guard.as_ref() {
            Some(existing) => existing.path != model_path,
            None => true,
        };

        if needs_load {
            let loaded = load_model_with_state(model_path, ui_lang)?;
            *guard = Some(loaded);
        }

        let loaded = guard.as_mut().expect("model just loaded");

        let is_large_model = model_path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.to_ascii_lowercase().contains("large"));

        let strategy = if !is_large_model && audio.len() <= BEAM_SEARCH_MAX_SAMPLES {
            SamplingStrategy::BeamSearch {
                beam_size: 2,
                patience: -1.0,
            }
        } else {
            SamplingStrategy::Greedy { best_of: 1 }
        };
        let mut params = FullParams::new(strategy);

        // Dynamic audio context: Whisper defaults to encoding a full 30 s (1500 frames)
        // even for a 2-second utterance. Bounding `audio_ctx` to verified safe tiers
        // (512 / 768 / 1024 / full 1500) cuts Metal encoder work by ~3x on short clips.
        // Note: values < 512 (e.g. 384) corrupt `large-v3-turbo` positional encoding on
        // short utterances and trigger multilingual hallucinations, so never go below 512.
        if let Some(audio_ctx) = choose_audio_ctx(audio.len()) {
            params.set_audio_ctx(audio_ctx);
        }
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 8) as i32)
            .unwrap_or(4);
        params.set_n_threads(threads);
        params.set_translate(false);
        // `Auto` used to let Whisper pick any of its ~100 languages, which
        // occasionally produced Chinese/Japanese output. Cap it to the two
        // languages dicta supports, using the UI language as the tie-breaker.
        let whisper_lang = language.whisper_code().unwrap_or(match ui_lang {
            ResolvedUiLanguage::En => "en",
            ResolvedUiLanguage::Es => "es",
        });
        params.set_language(Some(whisper_lang));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        params.set_single_segment(false);
        params.set_no_context(true);
        // Deterministic greedy decoding (no high-temperature 0.2..1.0 retry spiral,
        // which can emit multilingual token salad on short/noisy clips and 5x latency).
        params.set_temperature(0.0);
        params.set_temperature_inc(0.0);
        params.set_entropy_thold(3.8);
        params.set_logprob_thold(-1.0);
        params.set_no_speech_thold(0.6);
        if !initial_prompt.is_empty() {
            params.set_initial_prompt(initial_prompt);
        }

        loaded.state.full(params, audio).map_err(|e| match ui_lang {
            ResolvedUiLanguage::En => format!("Whisper transcription error: {e}"),
            ResolvedUiLanguage::Es => format!("Error transcribiendo audio con Whisper: {e}"),
        })?;

        let mut raw_parts = Vec::new();
        for segment in loaded.state.as_iter() {
            if let Ok(seg_str) = segment.to_str_lossy() {
                let cleaned = strip_whisper_artifacts(&seg_str);
                if !cleaned.is_empty() {
                    raw_parts.push(cleaned);
                }
            }
        }

        let joined = raw_parts
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");

        let text = sanitize_transcript(&joined);

        Ok(SttResult {
            text,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }
}

/// Selects a verified Metal-safe `audio_ctx` tier for `samples_len` (16 kHz audio).
/// Returns `None` to use Whisper's default full 1500-frame (30 s) encoder context.
/// Never returns `< 512` because `large-v3-turbo` hallucinates on shorter contexts.
pub(crate) fn choose_audio_ctx(samples_len: usize) -> Option<i32> {
    if samples_len <= 16_000 * 7 {
        Some(512)
    } else if samples_len <= 16_000 * 12 {
        Some(768)
    } else if samples_len <= 16_000 * 17 {
        Some(1024)
    } else {
        None
    }
}

fn load_model_with_state(
    model_path: &Path,
    ui_lang: ResolvedUiLanguage,
) -> Result<LoadedModel, String> {
    let mut ctx_params = WhisperContextParameters::default();
    ctx_params.use_gpu(true);
    ctx_params.flash_attn(true);

    let path_str = model_path.to_str().ok_or_else(|| match ui_lang {
        ResolvedUiLanguage::En => "Model path contains invalid characters".to_string(),
        ResolvedUiLanguage::Es => "La ruta del modelo contiene caracteres no válidos".to_string(),
    })?;

    let ctx = WhisperContext::new_with_params(path_str, ctx_params).map_err(|e| match ui_lang {
        ResolvedUiLanguage::En => format!("Failed to load Whisper model (Metal): {e}"),
        ResolvedUiLanguage::Es => format!("Error cargando modelo Whisper (Metal): {e}"),
    })?;

    let state = ctx.create_state().map_err(|e| match ui_lang {
        ResolvedUiLanguage::En => format!("Could not initialize Whisper state: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo inicializar el estado de Whisper: {e}"),
    })?;

    Ok(LoadedModel {
        path: model_path.to_path_buf(),
        _ctx: ctx,
        state,
    })
}

/// Composes a concise `initial_prompt` (~220 chars max) combining the user's glossary
/// with recent text right before the cursor (or recent same-app dictation) so Whisper
/// recognizes proper nouns, language context, and sentence continuity with ~0 ms cost.
pub fn compose_initial_prompt(
    glossary_prompt: &str,
    cursor_preceding_text: &str,
    recent_dictation: Option<&str>,
) -> String {
    const MAX_PROMPT_CHARS: usize = 240;
    const MAX_CONTEXT_WORDS: usize = 16;

    let context_source = if !cursor_preceding_text.trim().is_empty() {
        cursor_preceding_text
    } else {
        recent_dictation.unwrap_or("")
    };

    let clean_ctx = strip_unsupported_scripts(context_source);
    let words: Vec<&str> = clean_ctx.split_whitespace().collect();
    let tail_ctx = if words.len() > MAX_CONTEXT_WORDS {
        words[words.len() - MAX_CONTEXT_WORDS..].join(" ")
    } else {
        words.join(" ")
    };

    let glossary = glossary_prompt.trim();
    let combined = match (glossary.is_empty(), tail_ctx.is_empty()) {
        (true, true) => String::new(),
        (false, true) => glossary.to_string(),
        (true, false) => tail_ctx,
        (false, false) => format!("{glossary}. {tail_ctx}"),
    };

    let chars: Vec<char> = combined.chars().collect();
    if chars.len() <= MAX_PROMPT_CHARS {
        combined
    } else {
        chars[chars.len() - MAX_PROMPT_CHARS..]
            .iter()
            .collect::<String>()
            .trim_start()
            .to_string()
    }
}

/// Strips non-speech Whisper markers (e.g. `[BLANK_AUDIO]`, `(silencio)`, `[Música]`,
/// music notes, and empty/punctuation-only outputs) and well-known subtitle hallucinations.
pub fn sanitize_transcript(raw: &str) -> String {
    static RE_BRACKET_NOISE: OnceLock<Regex> = OnceLock::new();
    let re_noise = RE_BRACKET_NOISE.get_or_init(|| {
        Regex::new(
            r"(?i)[\[\(]\s*(?:blank[_\s-]*audio|silence|silencio|sin\s+audio|music|m[uú]sica|applause|aplausos|laughter|risas|noise|ruido|inaudible|speaking[^\]]*)\s*[\]\)]",
        )
        .unwrap()
    });

    let stripped = re_noise.replace_all(raw, " ");
    let collapsed = stripped
        .replace(['♪', '♫'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    // Last-resort guard: even a forced ES/EN language can leak other scripts
    // from the model's vocabulary. Drop whole words, not just the characters,
    // so we never paste a mangled half-word.
    let supported = strip_unsupported_scripts(&collapsed);

    if supported.is_empty() {
        return String::new();
    }

    // Reject outputs with zero alphanumeric characters (e.g. "...", ".", "-", "?")
    if !supported.chars().any(|c| c.is_alphanumeric()) {
        return String::new();
    }

    // Filter classic multi-word Whisper silence hallucinations (subtitle corpora artifacts)
    let normalized = supported
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    let known_hallucinations = [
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
    ];
    if known_hallucinations
        .iter()
        .any(|h| normalized == *h || normalized.starts_with("subtítulos realizados por"))
    {
        return String::new();
    }

    supported
}

/// Removes words written in scripts dicta does not support (CJK, kana, Hangul,
/// Cyrillic, Greek, Arabic, etc.). Latin letters with accents/ñ, punctuation,
/// numbers and emoji are preserved. Applied to both STT and LLM output.
pub fn strip_unsupported_scripts(text: &str) -> String {
    text.split_whitespace()
        .filter(|word| !word.chars().any(is_unsupported_script_char))
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_unsupported_script_char(c: char) -> bool {
    matches!(c,
        '\u{0370}'..='\u{1fff}' // Greek, Cyrillic, Hebrew, Arabic, Thai, Devanagari…
        | '\u{2c00}'..='\u{d7ff}' // CJK, kana, Hangul…
        | '\u{f900}'..='\u{faff}' // CJK compatibility ideographs
        | '\u{fe30}'..='\u{fe4f}' // CJK compatibility forms
        | '\u{ff00}'..='\u{ffef}' // Fullwidth forms (，。！)
    )
}

fn strip_whisper_artifacts(segment: &str) -> String {
    let trimmed = segment.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let upper = trimmed.to_uppercase();
    let known_noise = [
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
    ];
    if known_noise.iter().any(|n| upper == *n) {
        return String::new();
    }
    sanitize_transcript(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_blank_audio_and_silence_hallucinations() {
        assert_eq!(strip_whisper_artifacts("  [BLANK_AUDIO]  "), "");
        assert_eq!(sanitize_transcript("(silencio)"), "");
        assert_eq!(sanitize_transcript("[Música] [BLANK_AUDIO]"), "");
        assert_eq!(sanitize_transcript("..."), "");
        assert_eq!(sanitize_transcript("   , . ! ?  "), "");
        assert_eq!(sanitize_transcript("Thanks for watching."), "");
        assert_eq!(
            sanitize_transcript("Subtítulos realizados por la comunidad de Amara.org"),
            ""
        );
        assert_eq!(strip_whisper_artifacts("Hola mundo"), "Hola mundo");
        assert_eq!(sanitize_transcript("Gracias."), "Gracias.");
    }

    #[test]
    fn drops_non_es_en_scripts() {
        assert_eq!(strip_unsupported_scripts("Hola 中文 世界, probe"), "Hola probe");
        assert_eq!(sanitize_transcript("こんにちは hola"), "hola");
        assert_eq!(sanitize_transcript("Привет hola"), "hola");
        assert_eq!(
            sanitize_transcript("¿Qué tal? Hello こんにちは"),
            "¿Qué tal? Hello"
        );
    }

    #[test]
    fn removes_inline_noise_tags_without_dropping_real_speech() {
        assert_eq!(
            sanitize_transcript("[Música] Hola, probando dicta (silencio)"),
            "Hola, probando dicta"
        );
    }

    #[test]
    fn composes_initial_prompt_from_glossary_and_cursor_tail() {
        let prompt = compose_initial_prompt(
            "dotfn, dicta, Tauri",
            "Estuve revisando el build de lumus-control y",
            Some("fallback anterior"),
        );
        assert!(prompt.contains("dotfn, dicta, Tauri"));
        assert!(prompt.contains("lumus-control y"));
        assert!(!prompt.contains("fallback anterior"));

        let fallback = compose_initial_prompt("", "   ", Some("Dictado previo en la misma app."));
        assert_eq!(fallback, "Dictado previo en la misma app.");
    }

    #[test]
    fn choose_audio_ctx_stays_on_safe_tiers_never_below_512() {
        assert_eq!(choose_audio_ctx(16_000), Some(512));
        assert_eq!(choose_audio_ctx(16_000 * 7), Some(512));
        assert_eq!(choose_audio_ctx(16_000 * 8), Some(768));
        assert_eq!(choose_audio_ctx(16_000 * 14), Some(1024));
        assert_eq!(choose_audio_ctx(16_000 * 20), None);
    }
}
