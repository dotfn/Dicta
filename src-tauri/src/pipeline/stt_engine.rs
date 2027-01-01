use crate::config::{LanguageChoice, ResolvedUiLanguage};
use crate::pipeline::stt::{SttResult, WhisperEngine};
use crate::pipeline::stt_tiny::TinyAsrEngine;
use std::path::Path;

/// Everything a dictation needs besides the audio.
#[derive(Clone, Copy)]
pub struct SttRequest<'a> {
    pub language: LanguageChoice,
    pub ui_lang: ResolvedUiLanguage,
    /// Whisper's phrasing of the glossary; TinyASR takes the bare terms.
    pub initial_prompt: &'a str,
    pub glossary: &'a [String],
    /// Words the user added or taught; the technical dictionary never changes them.
    pub own_words: &'a [String],
    /// Built-in technical dictionary (TinyASR only).
    pub technical_terms: bool,
}

/// The two speech engines behind one door. The model file decides which one runs, and only
/// that one stays in memory.
#[derive(Default)]
pub struct SttEngine {
    whisper: WhisperEngine,
    pub tiny: TinyAsrEngine,
}

fn is_tinyasr(model_path: &Path) -> bool {
    model_path.extension().is_some_and(|ext| ext == "tzf")
}

impl SttEngine {
    pub fn invalidate_cache(&self) {
        self.whisper.invalidate_cache();
        self.tiny.invalidate_cache();
    }

    pub fn invalidate_if_path(&self, path: &Path) {
        self.whisper.invalidate_if_path(path);
        self.tiny.invalidate_if_path(path);
    }

    pub fn preload(&self, model_path: &Path) {
        if !model_path.is_file() {
            return;
        }
        if is_tinyasr(model_path) {
            self.whisper.invalidate_cache();
            self.tiny.preload(model_path);
        } else {
            self.tiny.invalidate_cache();
            self.whisper.preload(model_path);
        }
    }

    pub fn transcribe(
        &self,
        model_path: &Path,
        samples_16k: &[f32],
        request: SttRequest<'_>,
    ) -> Result<SttResult, String> {
        if is_tinyasr(model_path) {
            self.whisper.invalidate_cache();
            self.tiny
                .transcribe(model_path, samples_16k, request)
        } else {
            self.tiny.invalidate_cache();
            self.whisper.transcribe(
                model_path,
                samples_16k,
                request.language,
                request.ui_lang,
                request.initial_prompt,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{model_file_path, TINYASR_MODEL_ID};

    #[test]
    fn model_file_picks_the_engine() {
        let dir = Path::new("/models");
        assert!(is_tinyasr(&model_file_path(dir, TINYASR_MODEL_ID)));
        for whisper in ["base", "small", "large-v3-turbo-q5_0"] {
            assert!(!is_tinyasr(&model_file_path(dir, whisper)));
        }
        assert!(!is_tinyasr(Path::new("/elsewhere/custom.bin")));
    }

    #[test]
    fn missing_tinyasr_files_give_a_clear_error() {
        let err = SttEngine::default()
            .transcribe(
                Path::new("/nonexistent/tinyasr-en-es-it-pt.tzf"),
                &[0.0; 16_000],
                SttRequest {
                    language: LanguageChoice::Es,
                    ui_lang: ResolvedUiLanguage::Es,
                    initial_prompt: "",
                    glossary: &[],
                    own_words: &[],
                    technical_terms: true,
                },
            )
            .err()
            .expect("must fail");
        assert!(err.contains("Ajustes → Modelos"), "{err}");
    }
}
