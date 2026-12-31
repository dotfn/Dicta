//! Compares speech models on the same clips, through dicta's own audio path and engines.
//! Run it once per model, so peak memory belongs to that model alone:
//!
//!   cargo run --release --example stt_bench -- <model file> <manifest.tsv> [auto] [text]
//!
//! Manifest: `group<TAB>es|en<TAB>clip.pcm<TAB>reference text`, clips as raw 16 kHz mono f32le
//! (`ffmpeg -i in.wav -ac 1 -ar 16000 -f f32le clip.pcm`). Keep clips outside the repo.
//! `auto` ignores the language column and uses Auto; `text` prints every transcript.

use dicta_lib::config::{AppConfig, LanguageChoice, ResolvedUiLanguage};
use dicta_lib::pipeline::capture::{prepare_speech_for_stt, process_raw_capture, RawCapturedAudio};
use dicta_lib::pipeline::stt_engine::SttEngine;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

const TIMING_RUNS: usize = 7;

struct Clip {
    group: String,
    language: LanguageChoice,
    samples: Vec<f32>,
    reference: String,
}

fn main() {
    // Same setting as the app: whisper.cpp and llama.cpp share a process.
    std::env::set_var("GGML_METAL_NO_RESIDENCY", "1");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [model, manifest, flags @ ..] = args.as_slice() else {
        eprintln!("usage: stt_bench <model file> <manifest.tsv> [auto] [text]");
        std::process::exit(2);
    };
    let auto = flags.iter().any(|f| f == "auto");
    let show_text = flags.iter().any(|f| f == "text");
    let clips = read_manifest(Path::new(manifest), auto);

    // dicta's default glossary, handed over exactly as the app does.
    let config = AppConfig::default();
    let prompt = config.whisper_initial_prompt();
    let engine = SttEngine::default();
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
        let out = engine
            .transcribe(
                Path::new(model),
                &prepare_speech_for_stt(&audio.samples_16k),
                clip.language,
                ResolvedUiLanguage::Es,
                &prompt,
                &config.custom_words,
            )
            .expect("transcribe");
        (out.text, started.elapsed().as_secs_f64() * 1000.0)
    };

    // Timing, on the clips closest to 3, 8, 15 and 30 seconds.
    println!("first run in this process: {:.0} ms", run(&clips[0]).1);
    for target in [3.0, 8.0, 15.0, 30.0] {
        let distance = |c: &Clip| (c.samples.len() as f64 / 16_000.0 - target).abs();
        let clip = clips
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .expect("empty manifest");
        let warm = median((0..TIMING_RUNS).map(|_| run(clip).1).collect());
        let cold = median(
            (0..3)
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

    let mut groups: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for clip in &clips {
        let (text, _) = run(clip);
        if show_text {
            println!("[{}] {}\n    = {}", clip.group, clip.reference, text);
        }
        let reference = words(&clip.reference);
        let entry = groups.entry(&clip.group).or_default();
        entry.0 += edit_distance(&reference, &words(&text));
        entry.1 += reference.len();
        entry.2 += 1;
    }
    for (group, (errors, total, count)) in groups {
        println!(
            "{group}: WER {:.1}% ({errors}/{total} words, {count} clips)",
            100.0 * errors as f64 / total as f64
        );
    }
    println!("peak memory: {} MB", peak_footprint_bytes() / 1_000_000);
}

fn read_manifest(path: &Path, auto: bool) -> Vec<Clip> {
    let text = std::fs::read_to_string(path).expect("read manifest");
    text.lines()
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            let bytes = std::fs::read(cols[2]).expect("read clip");
            Clip {
                group: cols[0].to_string(),
                language: match (auto, cols[1]) {
                    (true, _) => LanguageChoice::Auto,
                    (_, "en") => LanguageChoice::En,
                    _ => LanguageChoice::Es,
                },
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

/// What Activity Monitor calls "Memory", at its highest. Unlike RSS it includes Metal buffers.
fn peak_footprint_bytes() -> u64 {
    // SAFETY: plain-old-data struct, filled by the kernel for our own process.
    unsafe {
        let mut info: libc::rusage_info_v4 = std::mem::zeroed();
        libc::proc_pid_rusage(
            libc::getpid(),
            libc::RUSAGE_INFO_V4,
            (&mut info as *mut libc::rusage_info_v4).cast(),
        );
        info.ri_lifetime_max_phys_footprint
    }
}
