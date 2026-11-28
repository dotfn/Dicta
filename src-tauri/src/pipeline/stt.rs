use crate::config::LanguageChoice;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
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

    pub fn transcribe(
        &self,
        model_path: &Path,
        samples_16k: &[f32],
        language: LanguageChoice,
    ) -> Result<SttResult, String> {
        if !model_path.exists() {
            return Err(format!(
                "No se encontró el modelo Whisper en {}. Descárgalo desde Ajustes → Motor STT.",
                model_path.display()
            ));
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

        let mut guard = self
            .loaded
            .lock()
            .map_err(|_| "Motor Whisper bloqueado internamente".to_string())?;

        let needs_load = match guard.as_ref() {
            Some(existing) => existing.path != model_path,
            None => true,
        };

        if needs_load {
            let mut ctx_params = WhisperContextParameters::default();
            ctx_params.use_gpu(true);

            let path_str = model_path
                .to_str()
                .ok_or_else(|| "La ruta del modelo contiene caracteres no válidos".to_string())?;

            let ctx = WhisperContext::new_with_params(path_str, ctx_params)
                .map_err(|e| format!("Error cargando modelo Whisper (Metal): {e}"))?;

            *guard = Some(LoadedModel {
                path: model_path.to_path_buf(),
                ctx,
            });
        }

        let loaded = guard.as_ref().expect("model just loaded");
        let mut state = loaded
            .ctx
            .create_state()
            .map_err(|e| format!("No se pudo inicializar el estado de Whisper: {e}"))?;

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

        state
            .full(params, audio)
            .map_err(|e| format!("Error transcribiendo audio con Whisper: {e}"))?;

        let mut raw_parts = Vec::new();
        for segment in state.as_iter() {
            if let Ok(seg_str) = segment.to_str_lossy() {
                let cleaned = strip_whisper_artifacts(&seg_str);
                if !cleaned.is_empty() {
                    raw_parts.push(cleaned);
                }
            }
        }

        let text = raw_parts
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");

        Ok(SttResult {
            text,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }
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
        "[MUSIC]",
        "(MUSIC)",
        "[MÚSICA]",
        "(MÚSICA)",
        "[APPLAUSE]",
        "(APPLAUSE)",
        "THANK YOU.",
        "SUBTITLES BY",
    ];
    if known_noise.iter().any(|n| upper == *n) {
        return String::new();
    }
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_blank_audio_artifact() {
        assert_eq!(strip_whisper_artifacts("  [BLANK_AUDIO]  "), "");
        assert_eq!(strip_whisper_artifacts("Hola mundo"), "Hola mundo");
    }
}
