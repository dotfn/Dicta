use crate::config::ResolvedUiLanguage;
use crate::models::{TINYASR_LID_FILE, TINYASR_VAD_FILE};
use crate::pipeline::stt::{sanitize_transcript, SttResult};
use crate::pipeline::stt_engine::SttRequest;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;
use tinyasr::{lid, Models, Transcription, DEFAULT_BEAM, DEFAULT_CONTEXT_SCORE};

struct LoadedModel {
    path: PathBuf,
    asr: Models,
    lid: lid::Model,
}

/// CPU-only engine for finished recordings. Like `WhisperEngine`, it keeps the model in
/// memory between dictations and serializes work behind one lock.
/// Recognition settings. The app always uses the defaults; the benchmark varies them.
#[derive(Clone, Copy)]
pub struct TinyOptions {
    pub beam: usize,
    pub context_score: f32,
    pub bilingual: bool,
}

impl Default for TinyOptions {
    fn default() -> Self {
        Self {
            beam: DEFAULT_BEAM,
            context_score: DEFAULT_CONTEXT_SCORE,
            bilingual: true,
        }
    }
}

#[derive(Default)]
pub struct TinyAsrEngine {
    pub options: TinyOptions,
    loaded: Mutex<Option<LoadedModel>>,
}

impl TinyAsrEngine {
    fn lock(&self) -> MutexGuard<'_, Option<LoadedModel>> {
        self.loaded.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn invalidate_cache(&self) {
        *self.lock() = None;
    }

    pub fn invalidate_if_path(&self, path: &Path) {
        let mut guard = self.lock();
        if guard.as_ref().is_some_and(|m| m.path == path) {
            *guard = None;
        }
    }

    pub fn preload(&self, model_path: &Path) {
        let mut guard = self.lock();
        if guard.as_ref().is_some_and(|m| m.path == model_path) {
            return;
        }
        match load(model_path) {
            Ok(loaded) => *guard = Some(loaded),
            Err(e) => log::warn!("tinyasr preload failed: {e}"),
        }
    }

    pub fn transcribe(
        &self,
        model_path: &Path,
        samples_16k: &[f32],
        request: SttRequest<'_>,
    ) -> Result<SttResult, String> {
        let ui_lang = request.ui_lang;
        // Same floor as Whisper: ignore accidental micro-taps (< 180 ms).
        if samples_16k.len() < 2_880 {
            return Ok(SttResult {
                text: String::new(),
                elapsed_ms: 0,
            });
        }

        let started = Instant::now();
        let mut guard = self.lock();
        if guard.as_ref().is_none_or(|m| m.path != model_path) {
            *guard = None;
            *guard = Some(load(model_path).map_err(|e| match ui_lang {
                ResolvedUiLanguage::En => {
                    format!("Could not load TinyASR ({e}). Download it again in Settings → Models.")
                }
                ResolvedUiLanguage::Es => format!(
                    "No se pudo cargar TinyASR ({e}). Descárgalo de nuevo desde Ajustes → Modelos."
                ),
            })?);
        }
        let model = guard.as_ref().expect("model just loaded");

        // A dedicated thread, so raising its priority never leaks into tokio's shared pool.
        let result = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    raise_thread_priority();
                    recognize(model, self.options, samples_16k, request)
                })
                .join()
        });

        match result {
            Ok(Ok(text)) => Ok(SttResult {
                text: sanitize_transcript(&text),
                elapsed_ms: started.elapsed().as_millis() as u64,
            }),
            failure => {
                let detail = match failure {
                    Ok(Err(e)) => e,
                    _ => {
                        // Start clean next time instead of reusing a model that crashed.
                        *guard = None;
                        "internal failure".to_string()
                    }
                };
                Err(match ui_lang {
                    ResolvedUiLanguage::En => format!("TinyASR transcription error: {detail}"),
                    ResolvedUiLanguage::Es => format!("Error transcribiendo con TinyASR: {detail}"),
                })
            }
        }
    }
}

fn load(model_path: &Path) -> Result<LoadedModel, String> {
    let dir = model_path.parent().unwrap_or(Path::new("."));
    let vad_path = dir.join(TINYASR_VAD_FILE);
    let threads = performance_cores();

    let mut asr = Models::load_file(model_path, &vad_path)?;
    asr.set_threads(threads);

    let vad = std::fs::read(&vad_path).map_err(|e| e.to_string())?;
    let mut lid = lid::Model::from_file(dir.join(TINYASR_LID_FILE))?;
    lid.set_vad(&vad)?;
    lid.set_threads(threads);

    Ok(LoadedModel {
        path: model_path.to_path_buf(),
        asr,
        lid,
    })
}

fn recognize(
    model: &LoadedModel,
    options: TinyOptions,
    samples: &[f32],
    request: SttRequest<'_>,
) -> Result<String, String> {
    // The recognizer works in exactly one language and returns garbage or nothing in the
    // wrong one, so Auto listens first (~20 ms). No speech found: fall back to the UI language.
    let lang = match request.language.whisper_code() {
        Some(code) => code.to_string(),
        None => match model.lid.detect(samples, &["es", "en"]) {
            Some((code, _)) => code,
            None => match request.ui_lang {
                ResolvedUiLanguage::En => "en".to_string(),
                ResolvedUiLanguage::Es => "es".to_string(),
            },
        },
    };

    let mut run = Transcription::new(&model.asr, &lang, options.beam)?;
    // The library's default strength on purpose: stronger values insert unspoken terms.
    let terms = request.glossary.join(", ");
    run.set_context(&[(&terms, 1.0)], options.context_score);
    run.push(samples);
    run.finish();

    let mut text = String::new();
    for word in run.flatten() {
        if !word.join && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    Ok(text)
}

fn performance_cores() -> usize {
    #[cfg(target_os = "macos")]
    {
        let mut cores: libc::c_int = 0;
        let mut size = std::mem::size_of_val(&cores);
        // SAFETY: `cores` and `size` are valid for the write and match the sysctl's int type.
        let rc = unsafe {
            libc::sysctlbyname(
                c"hw.perflevel0.physicalcpu".as_ptr(),
                (&mut cores as *mut libc::c_int).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc == 0 && cores > 0 {
            return cores as usize;
        }
    }
    4
}

fn raise_thread_priority() {
    #[cfg(target_os = "macos")]
    // SAFETY: only affects the calling thread, which we own.
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0);
    }
}
