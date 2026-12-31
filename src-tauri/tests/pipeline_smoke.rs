use dicta_lib::config::{CleanupIntensity, LanguageChoice, ResolvedUiLanguage};
use dicta_lib::pipeline::capture::prepare_speech_for_stt;
use dicta_lib::pipeline::cleanup::{clean_transcript, CleanupSource};
use dicta_lib::pipeline::stt_engine::{SttEngine, SttRequest};
use std::path::PathBuf;

/// End-to-end speech engine + local GGUF cleanup smoke test. The model file picks the
/// engine: a `ggml-*.bin` runs Whisper, a `*.tzf` (with its two companion files) TinyASR.
/// Run manually with:
///   DICTA_TEST_MODEL=/path/to/ggml-small.bin DICTA_TEST_PCM=/path/to/audio_16k_f32.pcm \
///   cargo test --test pipeline_smoke -- --ignored --nocapture
#[tokio::test]
#[ignore]
async fn smoke_speech_engine_and_cleanup() {
    let model_path = PathBuf::from(
        std::env::var("DICTA_TEST_MODEL").expect("set DICTA_TEST_MODEL to a model file"),
    );
    let pcm_path = PathBuf::from(
        std::env::var("DICTA_TEST_PCM").expect("set DICTA_TEST_PCM to raw 16kHz mono f32le PCM"),
    );

    let bytes = std::fs::read(&pcm_path).expect("read PCM file");
    let raw_samples: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    let samples = prepare_speech_for_stt(&raw_samples);

    let engine = SttEngine::default();
    let prompt = "dicta, dotfn, Tauri, Metal, Whisper";
    let glossary: Vec<String> = prompt.split(", ").map(str::to_string).collect();
    let request = SttRequest {
        language: LanguageChoice::Auto,
        ui_lang: ResolvedUiLanguage::Es,
        initial_prompt: prompt,
        glossary: &glossary,
        own_words: &glossary,
        technical_terms: true,
    };

    // Cold run (includes Metal model load + Flash Attention + reusable WhisperState init)
    let cold = engine
        .transcribe(
            &model_path,
            &samples,
            request,
        )
        .expect("cold transcribe");
    println!(
        "[SMOKE] Cold STT ({} ms): {}",
        cold.elapsed_ms, cold.text
    );
    assert!(!cold.text.trim().is_empty(), "expected non-empty STT text");

    // Warm run (reused WhisperContext + WhisperState in Metal memory)
    let warm = engine
        .transcribe(
            &model_path,
            &samples,
            request,
        )
        .expect("warm transcribe");
    println!(
        "[SMOKE] Warm STT ({} ms): {}",
        warm.elapsed_ms, warm.text
    );
    assert!(!warm.text.trim().is_empty());

    let models_dir = model_path
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let cleanup_model_id =
        std::env::var("DICTA_TEST_CLEANUP_MODEL").unwrap_or_else(|_| "qwen2.5-1.5b".to_string());

    let cleaned = clean_transcript(
        &warm.text,
        true,
        CleanupIntensity::Medium,
        &models_dir,
        &cleanup_model_id,
        &["dicta".to_string(), "dotfn".to_string()],
        &[],
        ResolvedUiLanguage::Es,
    )
    .await;
    println!(
        "[SMOKE] Cleanup ({:?}, {} ms): {} | note={:?}",
        cleaned.source, cleaned.elapsed_ms, cleaned.text, cleaned.note
    );
    assert!(!cleaned.text.trim().is_empty());

    // Self-correction + filler test directly through cleanup (same glossary -> KV-cache prefix hit!)
    let tricky = "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina";
    let tricky_res = clean_transcript(
        tricky,
        true,
        CleanupIntensity::Medium,
        &models_dir,
        &cleanup_model_id,
        &["dicta".to_string(), "dotfn".to_string()],
        &[],
        ResolvedUiLanguage::Es,
    )
    .await;
    println!(
        "[SMOKE] Self-correction (KV-cached, {:?}, {} ms): {}",
        tricky_res.source, tricky_res.elapsed_ms, tricky_res.text
    );

    // Missing GGUF fallback verification
    let missing = clean_transcript(
        tricky,
        true,
        CleanupIntensity::Medium,
        &models_dir,
        "nonexistent-model-id",
        &[],
        &[],
        ResolvedUiLanguage::Es,
    )
    .await;
    println!(
        "[SMOKE] Missing GGUF fallback ({:?}, {} ms): {}",
        missing.source, missing.elapsed_ms, missing.text
    );
    assert_eq!(missing.source, CleanupSource::LocalModelMissing);
}
