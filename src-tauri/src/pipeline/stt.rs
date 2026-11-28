use crate::config::{LanguageChoice, ResolvedUiLanguage};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub struct SttResult {
    pub text: String,
    pub elapsed_ms: u64,
}

struct LoadedModel {
    path: PathBuf,
    ctx: WhisperContext,
}

/// Keeps the loaded Metal WhisperContext warm in memory across dictations so
/// each push-to-talk release only pays inference time, not model load time.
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

    pub fn transcribe(
        &self,
        model_path: &Path,
        samples_16k: &[f32],
        language: LanguageChoice,
        ui_lang: ResolvedUiLanguage,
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
            let mut ctx_params = WhisperContextParameters::default();
            ctx_params.use_gpu(true);

            let path_str = model_path.to_str().ok_or_else(|| match ui_lang {
                ResolvedUiLanguage::En => "Model path contains invalid characters".to_string(),
                ResolvedUiLanguage::Es => {
                    "La ruta del modelo contiene caracteres no válidos".to_string()
                }
            })?;

            let ctx = WhisperContext::new_with_params(path_str, ctx_params).map_err(|e| {
                match ui_lang {
                    ResolvedUiLanguage::En => format!("Failed to load Whisper model (Metal): {e}"),
                    ResolvedUiLanguage::Es => {
                        format!("Error cargando modelo Whisper (Metal): {e}")
                    }
                }
            })?;

            *guard = Some(LoadedModel {
                path: model_path.to_path_buf(),
                ctx,
            });
        }

        let loaded = guard.as_ref().expect("model just loaded");
        let mut state = loaded.ctx.create_state().map_err(|e| match ui_lang {
            ResolvedUiLanguage::En => format!("Could not initialize Whisper state: {e}"),
            ResolvedUiLanguage::Es => format!("No se pudo inicializar el estado de Whisper: {e}"),
        })?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 8) as i32)
            .unwrap_or(4);
        params.set_n_threads(threads);
        params.set_translate(false);
        params.set_language(language.whisper_code());
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        params.set_single_segment(false);
        params.set_no_context(true);

        state.full(params, audio).map_err(|e| match ui_lang {
            ResolvedUiLanguage::En => format!("Whisper transcription error: {e}"),
            ResolvedUiLanguage::Es => format!("Error transcribiendo audio con Whisper: {e}"),
        })?;

        let mut raw_parts = Vec::new();
        for segment in state.as_iter() {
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

    if collapsed.is_empty() {
        return String::new();
    }

    // Reject outputs with zero alphanumeric characters (e.g. "...", ".", "-", "?")
    if !collapsed.chars().any(|c| c.is_alphanumeric()) {
        return String::new();
    }

    // Filter classic multi-word Whisper silence hallucinations (subtitle corpora artifacts)
    let normalized = collapsed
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

    collapsed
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
    fn removes_inline_noise_tags_without_dropping_real_speech() {
        assert_eq!(
            sanitize_transcript("[Música] Hola, probando dicta (silencio)"),
            "Hola, probando dicta"
        );
    }
}
