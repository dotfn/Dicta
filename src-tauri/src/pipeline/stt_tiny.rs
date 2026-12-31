use crate::config::ResolvedUiLanguage;
use crate::models::{TINYASR_LID_FILE, TINYASR_VAD_FILE};
use crate::pipeline::stt::{sanitize_transcript, SttResult};
use crate::pipeline::stt_engine::SttRequest;
use crate::pipeline::tech_terms;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;
use tinyasr::{lid, Models, Transcription, Word, DEFAULT_BEAM, DEFAULT_CONTEXT_SCORE, SAMPLE_RATE};

struct LoadedModel {
    path: PathBuf,
    asr: Models,
    lid: lid::Model,
}

/// Recognition settings. The app always uses the defaults; the benchmark varies them.
#[derive(Clone, Copy)]
pub struct TinyOptions {
    pub beam: usize,
    pub context_score: f32,
    /// Recover sentences said in the other language.
    pub bilingual: bool,
    /// Silence put before the speech, in samples.
    pub lead: usize,
}

impl Default for TinyOptions {
    fn default() -> Self {
        Self {
            beam: DEFAULT_BEAM,
            context_score: DEFAULT_CONTEXT_SCORE,
            bilingual: true,
            lead: LEAD_SILENCE,
        }
    }
}

#[derive(Default)]
/// CPU-only engine for finished recordings. Like `WhisperEngine`, it keeps the model in
/// memory between dictations and serializes work behind one lock.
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

/// The recognizer often returns nothing at all when someone starts talking the instant the
/// recording begins. Half a second of silence in front avoids it.
const LEAD_SILENCE: usize = SAMPLE_RATE as usize / 2;

fn recognize(
    model: &LoadedModel,
    options: TinyOptions,
    samples: &[f32],
    request: SttRequest<'_>,
) -> Result<String, String> {
    let mut audio = vec![0.0; options.lead];
    audio.extend_from_slice(samples);

    // The recognizer works in exactly one language and returns garbage or nothing in the
    // wrong one, so Auto listens first (~20 ms). No speech found: fall back to the UI language.
    let base = match request.language.whisper_code() {
        Some(code) => code,
        None => match model.lid.detect(&audio, &["es", "en"]) {
            Some((code, _)) if code == "en" => "en",
            Some(_) => "es",
            None => match request.ui_lang {
                ResolvedUiLanguage::En => "en",
                ResolvedUiLanguage::Es => "es",
            },
        },
    };

    let decode = |lang: &str, from: usize, to: usize| -> Result<Vec<Word>, String> {
        let mut run = Transcription::new(&model.asr, lang, options.beam)?;
        // The library's default strength on purpose: stronger values insert unspoken terms.
        let terms = request.glossary.join(", ");
        run.set_context(&[(&terms, 1.0)], options.context_score);
        if from > 0 {
            run.push(&vec![0.0; options.lead]);
        }
        run.push(&audio[from..to]);
        run.finish();
        let shift = if from > 0 {
            (from as f32 - options.lead as f32) / SAMPLE_RATE as f32
        } else {
            0.0
        };
        Ok(run
            .flatten()
            .map(|w| Word {
                start: w.start + shift,
                end: w.end + shift,
                ..w
            })
            .collect())
    };

    let mut words = decode(base, 0, audio.len())?;
    if options.bilingual {
        let other = if base == "es" { "en" } else { "es" };
        let is_other =
            |from: usize, to: usize| match model.lid.detect(&audio[from..to], &["es", "en"]) {
                Some((lang, p)) if lang == other => p,
                Some((_, p)) => -p,
                None => 0.0,
            };
        for (from, to) in model.lid.speech_ranges(&audio).unwrap_or_default() {
            if !needs_second_look(&words, from, to, || is_other(from, to)) {
                continue;
            }
            for sentence in sentences(decode(other, from, to)?) {
                merge_sentence(&mut words, sentence, audio.len(), &is_other);
            }
        }
    }
    let text = join_words(&words);
    Ok(if request.technical_terms {
        tech_terms::fix(&text, request.own_words)
    } else {
        text
    })
}

/// Speech without words for this long means a sentence was probably lost.
const LOST_SPEECH_SECS: f32 = 1.0;
/// How sure the language detector must be to accept a sentence in the other language: more
/// when it would replace words already recognized than when it fills a hole.
const SURE_TO_REPLACE: f32 = 0.8;
const SURE_TO_FILL: f32 = 0.5;

/// Whether a stretch of speech may hold a sentence in the other language: part of it came
/// out without words, or the detector doesn't clearly hear the main language.
fn needs_second_look(words: &[Word], from: usize, to: usize, other: impl Fn() -> f32) -> bool {
    let (from, to) = (secs(from), secs(to));
    if to - from < LOST_SPEECH_SECS {
        return false;
    }
    let mut covered = from;
    let mut longest_hole = 0.0f32;
    for w in words.iter().filter(|w| w.end > from && w.start < to) {
        longest_hole = longest_hole.max(w.start - covered);
        covered = covered.max(w.end);
    }
    longest_hole.max(to - covered) >= LOST_SPEECH_SECS || other() > -0.85
}

/// Splits recognized words at sentence ends.
fn sentences(words: Vec<Word>) -> Vec<Vec<Word>> {
    let mut out: Vec<Vec<Word>> = vec![Vec::new()];
    for word in words {
        let end = word.text.ends_with(['.', '?', '!', '…']);
        out.last_mut().expect("never empty").push(word);
        if end {
            out.push(Vec::new());
        }
    }
    out.retain(|s| !s.is_empty());
    out
}

/// Puts a sentence of the other language in its place, if the evidence is clear enough.
fn merge_sentence(
    words: &mut Vec<Word>,
    sentence: Vec<Word>,
    audio_len: usize,
    is_other: &impl Fn(usize, usize) -> f32,
) {
    let (start, end) = (sentence[0].start, sentence[sentence.len() - 1].end);
    if sentence.len() < 2 || end - start < 0.6 {
        return;
    }
    let inside = |w: &Word| {
        let middle = (w.start + w.end) / 2.0;
        middle > start && middle < end
    };
    let replaced = words.iter().filter(|w| inside(w)).count();
    // Far fewer words than were there: more likely a bad guess than a better reading.
    if sentence.len() * 2 < replaced {
        return;
    }
    let needed = if replaced * 3 > sentence.len() {
        SURE_TO_REPLACE
    } else {
        SURE_TO_FILL
    };
    let sample = |t: f32| ((t.max(0.0) * SAMPLE_RATE as f32) as usize).min(audio_len);
    if is_other(sample(start - 0.1), sample(end + 0.1)) < needed {
        return;
    }
    words.retain(|w| !inside(w));
    let at = words.partition_point(|w| w.start < start);
    if let Some(before) = at.checked_sub(1).map(|i| &mut words[i]) {
        // The main pass thought the previous sentence went on.
        let text = before.text.trim_end_matches([',', '.', '…']);
        if !text.ends_with(['?', '!']) {
            before.text = format!("{text}.");
        }
    }
    words.splice(at..at, sentence);
}

fn secs(samples: usize) -> f32 {
    samples as f32 / SAMPLE_RATE as f32
}

fn join_words(words: &[Word]) -> String {
    let mut text = String::new();
    for word in words {
        if !word.join && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text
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

#[cfg(test)]
mod tests {
    use super::*;

    /// One word every half second from `start`.
    fn said(text: &str, start: f32) -> Vec<Word> {
        text.split(' ')
            .enumerate()
            .map(|(i, w)| Word {
                text: w.to_string(),
                start: start + i as f32 * 0.5,
                end: start + i as f32 * 0.5 + 0.4,
                join: false,
            })
            .collect()
    }

    const TEN_SECONDS: usize = 10 * SAMPLE_RATE as usize;

    #[test]
    fn speech_without_words_gets_a_second_look() {
        let words = said("uno dos tres", 0.0);
        let sure_same = || -0.95;
        let second = SAMPLE_RATE as usize;
        assert!(!needs_second_look(&words, 0, 2 * second, sure_same));
        assert!(needs_second_look(&words, 0, 5 * second, sure_same));
        assert!(needs_second_look(&words, 0, 2 * second, || -0.5));
    }

    #[test]
    fn a_lost_sentence_goes_back_in_its_place() {
        let mut words = said("Mandame la dirección,", 0.0);
        words.extend(said("Gracias.", 6.0));
        merge_sentence(
            &mut words,
            said("I will be there.", 2.0),
            TEN_SECONDS,
            &|_, _| 0.7,
        );
        assert_eq!(
            join_words(&words),
            "Mandame la dirección. I will be there. Gracias."
        );
    }

    #[test]
    fn recognized_words_are_replaced_only_with_clear_evidence() {
        let base = said("ay guil bi der", 0.0);
        let mut words = base.clone();
        merge_sentence(
            &mut words,
            said("I will be there.", 0.0),
            TEN_SECONDS,
            &|_, _| 0.7,
        );
        assert_eq!(words, base);
        merge_sentence(
            &mut words,
            said("I will be there.", 0.0),
            TEN_SECONDS,
            &|_, _| 0.9,
        );
        assert_eq!(join_words(&words), "I will be there.");
    }

    #[test]
    fn a_much_shorter_guess_never_replaces_what_was_heard() {
        let base = said("uno dos tres cuatro cinco seis siete", 0.0);
        let mut words = base.clone();
        let mut guess = said("I see it.", 0.0);
        guess[2].end = 3.5;
        merge_sentence(&mut words, guess, TEN_SECONDS, &|_, _| 0.99);
        assert_eq!(words, base);
    }

    #[test]
    fn splits_recognized_words_at_sentence_ends() {
        let parts = sentences(said("Hola. How are you? Bien", 0.0));
        assert_eq!(parts.len(), 3);
    }
}
