use dicta_lib::config::{CleanupIntensity, LanguageChoice};
use dicta_lib::pipeline::cleanup::{clean_transcript, CleanupSource};
use dicta_lib::pipeline::stt::WhisperEngine;
use std::path::PathBuf;

/// End-to-end Metal Whisper + Cleanup smoke test.
/// Run manually with:
///   DICTA_TEST_MODEL=/path/to/ggml-base.bin DICTA_TEST_PCM=/path/to/audio_16k_f32.pcm \
///   cargo test --test pipeline_smoke -- --ignored --nocapture
#[tokio::test]
#[ignore]
async fn smoke_metal_whisper_and_cleanup() {
    let model_path = PathBuf::from(
        std::env::var("DICTA_TEST_MODEL").expect("set DICTA_TEST_MODEL to a ggml .bin file"),
    );
    let pcm_path = PathBuf::from(
        std::env::var("DICTA_TEST_PCM").expect("set DICTA_TEST_PCM to raw 16kHz mono f32le PCM"),
    );

    let bytes = std::fs::read(&pcm_path).expect("read PCM file");
    let samples: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();

    let engine = WhisperEngine::new();

    // Cold run (includes Metal model load)
    let cold = engine
        .transcribe(&model_path, &samples, LanguageChoice::Auto)
        .expect("cold metal transcribe");
    println!(
        "[SMOKE] Cold Metal STT ({} ms): {}",
        cold.elapsed_ms, cold.text
    );
    assert!(!cold.text.trim().is_empty(), "expected non-empty STT text");

    // Warm run (cached WhisperContext in Metal memory)
    let warm = engine
        .transcribe(&model_path, &samples, LanguageChoice::Auto)
        .expect("warm metal transcribe");
    println!(
        "[SMOKE] Warm Metal STT ({} ms): {}",
        warm.elapsed_ms, warm.text
    );
    assert!(!warm.text.trim().is_empty());

    // Cleanup test (works both with Ollama running or offline deterministic fallback)
    let ollama_url = std::env::var("DICTA_TEST_OLLAMA_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:11434".to_string());
    let ollama_model = std::env::var("DICTA_TEST_OLLAMA_MODEL")
        .unwrap_or_else(|_| "qwen2.5:7b".to_string());

    let cleaned = clean_transcript(
        &warm.text,
        true,
        CleanupIntensity::Medium,
        &ollama_url,
        &ollama_model,
    )
    .await;
    println!(
        "[SMOKE] Cleanup ({:?}, {} ms): {} | note={:?}",
        cleaned.source, cleaned.elapsed_ms, cleaned.text, cleaned.note
    );
    assert!(!cleaned.text.trim().is_empty());

    // Self-correction + filler test directly through cleanup
    let tricky = "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina";
    let tricky_res = clean_transcript(
        tricky,
        true,
        CleanupIntensity::Medium,
        &ollama_url,
        &ollama_model,
    )
    .await;
    println!(
        "[SMOKE] Self-correction ({:?}, {} ms): {}",
        tricky_res.source, tricky_res.elapsed_ms, tricky_res.text
    );

    // Offline fallback verification (pointing at closed port)
    let offline = clean_transcript(
        tricky,
        true,
        CleanupIntensity::Medium,
        "http://127.0.0.1:19999",
        &ollama_model,
    )
    .await;
    println!(
        "[SMOKE] Offline fallback ({:?}, {} ms): {}",
        offline.source, offline.elapsed_ms, offline.text
    );
    assert_eq!(offline.source, CleanupSource::OllamaUnavailableFallback);
}
