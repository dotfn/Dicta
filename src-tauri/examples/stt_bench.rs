//! Runs a speech model over a set of clips through dicta's own audio path and engines.
//! One model per run, so peak memory belongs to that model alone:
//!
//!   cargo run --release --example stt_bench -- <model file> <manifest.tsv> [options]
//!
//! Manifest: `group<TAB>es|en|auto<TAB>clip.pcm<TAB>reference`, clips as raw 16 kHz mono f32le
//! (`ffmpeg -i in.wav -ac 1 -ar 16000 -f f32le clip.pcm`). ` | ` in a reference separates
//! sentences and is not scored. Keep clips outside the repo.
//!
//!   --config <config.json>  use the glossary and correction settings of a real config (read
//!                           only). Without it the glossary is empty.
//!   --correct <models dir>  also run the correction step, as the app would
//!   --out <file.tsv>        write group, clip, reference, raw text, final text, ms, ms
//!   --timing                time clips near 3, 8, 15 and 30 s, warm and reloading the model
//!   --switch <model file>   memory in use while going back and forth between two models
//!   --no-terms --no-bilingual --beam <n> --lead <ms>   vary TinyASR

use dicta_lib::config::{AppConfig, LanguageChoice, ResolvedUiLanguage};
use dicta_lib::pipeline::capture::{prepare_speech_for_stt, process_raw_capture, RawCapturedAudio};
use dicta_lib::pipeline::cleanup::clean_transcript_for_config;
use dicta_lib::pipeline::stt_engine::{SttEngine, SttRequest};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

const WARM_RUNS: usize = 7;
const COLD_RUNS: usize = 3;

struct Clip {
    group: String,
    language: LanguageChoice,
    path: String,
    samples: Vec<f32>,
    reference: String,
}

#[tokio::main]
async fn main() {
    // Same setting as the app: whisper.cpp and llama.cpp share a process.
    std::env::set_var("GGML_METAL_NO_RESIDENCY", "1");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [model, manifest, flags @ ..] = args.as_slice() else {
        eprintln!("usage: stt_bench <model file> <manifest.tsv> [options], see the file header");
        std::process::exit(2);
    };
    let has = |name: &str| flags.iter().any(|f| f == name);
    let value = |name: &str| {
        let at = flags.iter().position(|f| f == name)?;
        flags.get(at + 1).cloned()
    };

    let config = match value("--config") {
        Some(path) => {
            let raw = std::fs::read_to_string(path).expect("read config");
            serde_json::from_str(&raw).expect("parse config")
        }
        None => AppConfig {
            custom_words: Vec::new(),
            learned_replacements: Vec::new(),
            ..Default::default()
        },
    };
    let prompt = config.whisper_initial_prompt();
    let own_words = config.own_words();
    let mut engine = SttEngine::default();
    engine.tiny.options.bilingual = !has("--no-bilingual");
    if let Some(beam) = value("--beam") {
        engine.tiny.options.beam = beam.parse().expect("--beam <number>");
    }
    if let Some(ms) = value("--lead") {
        engine.tiny.options.lead = ms.parse::<usize>().expect("--lead <ms>") * 16;
    }
    let clips = read_manifest(Path::new(manifest));

    let run = |clip: &Clip| {
        let started = Instant::now();
        let audio = process_raw_capture(RawCapturedAudio {
            raw_samples: clip.samples.clone(),
            source_sample_rate: 16_000,
            channels: 1,
            duration_ms: clip.samples.len() as u64 / 16,
            input_device_name: String::new(),
            stream_errored: false,
        });
        let request = SttRequest {
            language: clip.language,
            ui_lang: ResolvedUiLanguage::Es,
            initial_prompt: &prompt,
            glossary: &config.custom_words,
            own_words: &own_words,
            technical_terms: !has("--no-terms"),
        };
        let samples = prepare_speech_for_stt(&audio.samples_16k);
        let out = engine
            .transcribe(Path::new(model), &samples, request)
            .expect("transcribe");
        (out.text, started.elapsed().as_secs_f64() * 1000.0)
    };

    println!("first run in this process: {:.0} ms", run(&clips[0]).1);
    if let Some(other) = value("--switch") {
        for path in [model.as_str(), other.as_str(), model.as_str(), other.as_str()] {
            let clip = clips.first().expect("a clip");
            let request = SttRequest {
                language: clip.language,
                ui_lang: ResolvedUiLanguage::Es,
                initial_prompt: &prompt,
                glossary: &[],
                own_words: &[],
                technical_terms: true,
            };
            engine
                .transcribe(Path::new(path), &prepare_speech_for_stt(&clip.samples), request)
                .expect("transcribe");
            let name = Path::new(path).file_name().unwrap_or_default();
            println!("after using {name:?}: {} MB", footprint_mb().0);
        }
        return;
    }
    if has("--timing") {
        for target in [3.0, 8.0, 15.0, 30.0] {
            let distance = |c: &Clip| (c.samples.len() as f64 / 16_000.0 - target).abs();
            let clip = clips
                .iter()
                .min_by(|a, b| distance(a).total_cmp(&distance(b)))
                .expect("empty manifest");
            let warm = median((0..WARM_RUNS).map(|_| run(clip).1).collect());
            let cold = median(
                (0..COLD_RUNS)
                    .map(|_| {
                        engine.invalidate_cache();
                        run(clip).1
                    })
                    .collect(),
            );
            println!(
                "{:5.1} s of audio: warm {warm:.0} ms, cold (model reload) {cold:.0} ms",
                clip.samples.len() as f64 / 16_000.0
            );
        }
        println!("peak memory: {} MB", footprint_mb().1);
        engine.invalidate_cache();
        println!("memory after freeing the model: {} MB", footprint_mb().0);
        return;
    }

    let correct_dir = value("--correct");
    let mut groups: BTreeMap<&str, (usize, usize, usize, usize)> = BTreeMap::new();
    let mut report = String::new();
    for clip in &clips {
        let (raw, stt_ms) = run(clip);
        let (text, fix_ms) = match &correct_dir {
            Some(dir) if !raw.is_empty() => {
                let res = clean_transcript_for_config(
                    &raw,
                    &config,
                    Path::new(dir),
                    None,
                    ResolvedUiLanguage::Es,
                )
                .await;
                (res.text, res.elapsed_ms)
            }
            _ => (raw.clone(), 0),
        };
        let _ = writeln!(
            report,
            "{}\t{}\t{}\t{raw}\t{text}\t{stt_ms:.0}\t{fix_ms}",
            clip.group, clip.path, clip.reference
        );
        let reference = words(&clip.reference);
        let entry = groups.entry(&clip.group).or_default();
        entry.0 += edit_distance(&reference, &words(&raw));
        entry.1 += edit_distance(&reference, &words(&text));
        entry.2 += reference.len();
        entry.3 += 1;
    }
    for (group, (raw, fixed, total, count)) in groups {
        let pct = |errors: usize| 100.0 * errors as f64 / total as f64;
        print!("{group}: WER {:.1}%", pct(raw));
        if correct_dir.is_some() {
            print!(", corrected {:.1}%", pct(fixed));
        }
        println!(" ({total} words, {count} clips)");
    }
    if let Some(path) = value("--out") {
        std::fs::write(path, report).expect("write report");
    }
    println!("peak memory: {} MB", footprint_mb().1);
}

fn read_manifest(path: &Path) -> Vec<Clip> {
    let text = std::fs::read_to_string(path).expect("read manifest");
    text.lines()
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            let bytes = std::fs::read(cols[2]).expect("read clip");
            Clip {
                group: cols[0].to_string(),
                language: match cols[1] {
                    "en" => LanguageChoice::En,
                    "auto" => LanguageChoice::Auto,
                    _ => LanguageChoice::Es,
                },
                path: cols[2].to_string(),
                samples: bytes
                    .chunks_exact(4)
                    .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                    .collect(),
                reference: cols[3].to_string(),
            }
        })
        .collect()
}

/// Lowercase words without accents or punctuation, so only real word errors count.
fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'á' => Some('a'),
            'é' => Some('e'),
            'í' => Some('i'),
            'ó' => Some('o'),
            'ú' | 'ü' => Some('u'),
            '-' | '–' | '—' | '/' => Some(' '),
            c if c.is_alphanumeric() || c.is_whitespace() => Some(c),
            _ => None,
        })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

fn edit_distance(a: &[String], b: &[String]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, wa) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, wb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1).min(row[j] + 1).min(diagonal + usize::from(wa != wb));
            diagonal = above;
        }
    }
    row[b.len()]
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// Current and peak memory as Activity Monitor counts it (unlike RSS, includes Metal buffers).
fn footprint_mb() -> (u64, u64) {
    // SAFETY: plain-old-data struct, filled by the kernel for our own process.
    let info = unsafe {
        let mut info: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(
            libc::getpid(),
            libc::RUSAGE_INFO_V4,
            (&mut info as *mut libc::rusage_info_v4).cast(),
        );
        info
    };
    (
        info.ri_phys_footprint / 1_000_000,
        info.ri_lifetime_max_phys_footprint / 1_000_000,
    )
}
