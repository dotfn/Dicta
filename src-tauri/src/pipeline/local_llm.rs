//! In-process GGUF inference for transcript correction.
//!
//! No external service is involved: the model is a file downloaded by the user and
//! loaded with Metal through `llama-cpp-2`. A dedicated worker thread owns the
//! `LlamaModel` and its persistent `LlamaContext` on its stack (100% safe Rust, zero
//! self-referential `unsafe`) so dictations never pay context-reallocation latency and
//! reuse the pre-evaluated system-prompt KV-cache prefix across calls.

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_sys_2::LLAMA_FLASH_ATTN_TYPE_DISABLED;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::OnceLock;

// 1536-token context adds only ~16 MB KV memory and 0 ms latency on short dictations
// (attention only touches evaluated tokens), while comfortably supporting long 1-2 minute
// paragraphs (~300+ words) without truncating or overflowing.
const CONTEXT_TOKENS: u32 = 1536;
const BATCH_TOKENS: u32 = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTemplateKind {
    /// Qwen2.5 / Qwen3 / Hermes / SmolLM (`<|im_start|>...<|im_end|>`)
    ChatMl,
    /// Llama 3 / 3.1 / 3.2 / 3.3 (`<|start_header_id|>...<|eot_id|>`)
    Llama3,
    /// Gemma 2 / 3 (`<start_of_turn>...<end_of_turn>`)
    Gemma,
    /// Mistral / Mixtral (`[INST] ... [/INST]`)
    Mistral,
    /// Phi-3 / Phi-4 (`<|system|>...<|end|>`)
    Phi3,
}

impl ChatTemplateKind {
    pub fn detect(arch: Option<&str>, chat_template: Option<&str>) -> Self {
        if let Some(tpl) = chat_template {
            if tpl.contains("<|im_start|>") {
                return Self::ChatMl;
            }
            if tpl.contains("<|start_header_id|>") || tpl.contains("<|eot_id|>") {
                return Self::Llama3;
            }
            if tpl.contains("<start_of_turn>") || tpl.contains("<end_of_turn>") {
                return Self::Gemma;
            }
            if tpl.contains("<|system|>") && tpl.contains("<|end|>") {
                return Self::Phi3;
            }
            if tpl.contains("[INST]") {
                return Self::Mistral;
            }
        }
        if let Some(a) = arch {
            let lower = a.to_ascii_lowercase();
            if lower.contains("gemma") {
                return Self::Gemma;
            }
            if lower.contains("phi") {
                return Self::Phi3;
            }
            if lower.contains("mistral") || lower.contains("mixtral") {
                return Self::Mistral;
            }
            if lower.contains("llama") {
                return Self::Llama3;
            }
        }
        Self::ChatMl
    }

    pub fn from_model(model: &LlamaModel) -> Self {
        let arch = model.meta_val_str("general.architecture").ok();
        let tpl = model.meta_val_str("tokenizer.chat_template").ok();
        Self::detect(arch.as_deref(), tpl.as_deref())
    }

    pub fn build_prefix(self, system_prompt: &str) -> String {
        match self {
            Self::ChatMl => format!(
                "<|im_start|>system\n{system_prompt}<|im_end|>\n<|im_start|>user\nTranscript:\n"
            ),
            Self::Llama3 => format!(
                "<|start_header_id|>system<|end_header_id|>\n\n{system_prompt}<|eot_id|><|start_header_id|>user<|end_header_id|>\n\nTranscript:\n"
            ),
            // Gemma does not have a dedicated system role; fold instruction cleanly into user turn.
            Self::Gemma => format!("<start_of_turn>user\n{system_prompt}\n\nTranscript:\n"),
            Self::Mistral => format!("[INST] {system_prompt}\n\nTranscript:\n"),
            Self::Phi3 => format!("<|system|>\n{system_prompt}<|end|>\n<|user|>\nTranscript:\n"),
        }
    }

    pub fn build_suffix(self, raw: &str) -> String {
        match self {
            Self::ChatMl => format!("{raw}<|im_end|>\n<|im_start|>assistant\n"),
            Self::Llama3 => format!("{raw}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"),
            Self::Gemma => format!("{raw}<end_of_turn>\n<start_of_turn>model\n"),
            Self::Mistral => format!("{raw} [/INST]"),
            Self::Phi3 => format!("{raw}<|end|>\n<|assistant|>\n"),
        }
    }

    pub fn stop_markers(self) -> &'static [&'static str] {
        match self {
            Self::ChatMl => &["<|im_end|>", "<|endoftext|>"],
            Self::Llama3 => &["<|eot_id|>", "<|end_of_text|>"],
            Self::Gemma => &["<end_of_turn>", "<eos>"],
            Self::Mistral => &["</s>", "[/INST]"],
            Self::Phi3 => &["<|end|>", "<|endoftext|>"],
        }
    }
}

static MODEL_LOADED: AtomicBool = AtomicBool::new(false);

enum WorkerCmd {
    Preload {
        path: PathBuf,
        system_prompt: Option<String>,
    },
    Unload {
        path: PathBuf,
        reply: Sender<()>,
    },
    UnloadAny {
        reply: Sender<()>,
    },
    Generate {
        path: PathBuf,
        system_prompt: String,
        raw: String,
        max_new_tokens: usize,
        reply: Sender<Result<String, String>>,
    },
}

static WORKER_TX: OnceLock<Sender<WorkerCmd>> = OnceLock::new();

fn worker_tx() -> &'static Sender<WorkerCmd> {
    WORKER_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<WorkerCmd>();
        std::thread::Builder::new()
            .name("dicta-local-llm".to_string())
            .spawn(move || worker_main(rx))
            .expect("failed to spawn dicta-local-llm worker thread");
        tx
    })
}

/// Builds the static ChatML prefix cached in KV memory across dictations.
pub fn build_prefix(system_prompt: &str) -> String {
    format!("<|im_start|>system\n{system_prompt}<|im_end|>\n<|im_start|>user\nTranscript:\n")
}

/// Builds the dynamic suffix containing only the current transcript + assistant turn header.
pub fn build_suffix(raw: &str) -> String {
    format!("{raw}<|im_end|>\n<|im_start|>assistant\n")
}

/// Builds the full Qwen ChatML prompt. Keeping this explicit avoids depending on a
/// particular `apply_chat_template` binding and works for Qwen2.5 / Qwen3 GGUFs.
pub fn build_prompt(system_prompt: &str, raw: &str) -> String {
    format!("{}{}", build_prefix(system_prompt), build_suffix(raw))
}

/// Loads the selected model ahead of the first dictation so the user never pays
/// model-load or context-init latency when releasing the hotkey.
pub fn preload(path: &Path) {
    let _ = worker_tx().send(WorkerCmd::Preload {
        path: path.to_path_buf(),
        system_prompt: None,
    });
}

/// Loads the selected model AND pre-evaluates the system-prompt KV-cache prefix
/// ahead of the first dictation so even the first cleanup skips prefill.
pub fn preload_with_prompt(path: &Path, system_prompt: String) {
    let _ = worker_tx().send(WorkerCmd::Preload {
        path: path.to_path_buf(),
        system_prompt: Some(system_prompt),
    });
}

/// Returns true when an in-app GGUF model is currently resident in Metal/unified RAM.
pub fn is_loaded() -> bool {
    MODEL_LOADED.load(Ordering::Relaxed)
}

/// Drops any resident in-app GGUF model synchronously so unified RAM is freed immediately
/// when the user switches to an external local server, rules-only mode, or disables cleanup.
pub fn unload_any() {
    let Some(tx) = WORKER_TX.get() else {
        return;
    };
    let (reply_tx, reply_rx) = mpsc::channel();
    if tx.send(WorkerCmd::UnloadAny { reply: reply_tx }).is_ok() {
        let _ = reply_rx.recv();
    }
}

/// Drops a cached engine synchronously when its model file is deleted, so the file
/// can be replaced on macOS (where an mmap keeps the inode busy).
pub fn unload(path: &Path) {
    let Some(tx) = WORKER_TX.get() else {
        return;
    };
    let (reply_tx, reply_rx) = mpsc::channel();
    if tx
        .send(WorkerCmd::Unload {
            path: path.to_path_buf(),
            reply: reply_tx,
        })
        .is_ok()
    {
        let _ = reply_rx.recv();
    }
}

/// Runs the correction model greedily using the persistent Metal context and
/// cached system-prompt KV prefix.
pub fn generate(
    model_path: &Path,
    system_prompt: &str,
    raw: &str,
    max_new_tokens: usize,
) -> Result<String, String> {
    let (reply_tx, reply_rx) = mpsc::channel();
    worker_tx()
        .send(WorkerCmd::Generate {
            path: model_path.to_path_buf(),
            system_prompt: system_prompt.to_string(),
            raw: raw.to_string(),
            max_new_tokens,
            reply: reply_tx,
        })
        .map_err(|_| "Motor de corrección no respondió".to_string())?;

    reply_rx
        .recv()
        .map_err(|_| "Se interrumpió la inferencia del modelo local".to_string())?
}

fn worker_main(rx: Receiver<WorkerCmd>) {
    let mut pending: Option<WorkerCmd> = None;

    loop {
        let cmd = match pending.take() {
            Some(c) => c,
            None => match rx.recv() {
                Ok(c) => c,
                Err(_) => break,
            },
        };

        match cmd {
            WorkerCmd::Unload { reply, .. } | WorkerCmd::UnloadAny { reply } => {
                MODEL_LOADED.store(false, Ordering::Relaxed);
                let _ = reply.send(());
            }
            WorkerCmd::Preload {
                path,
                system_prompt,
            } => {
                if path.is_file() {
                    pending = run_loaded_session(&rx, path, system_prompt, None);
                }
            }
            WorkerCmd::Generate {
                path,
                system_prompt,
                raw,
                max_new_tokens,
                reply,
            } => {
                pending = run_loaded_session(
                    &rx,
                    path,
                    None,
                    Some((system_prompt, raw, max_new_tokens, reply)),
                );
            }
        }
    }
}

/// Owns `(LlamaBackend, LlamaModel, LlamaContext)` on the worker thread's stack
/// for as long as requests target `active_path`. Returning `Some(cmd)` hands off
/// a command targeting a different model cleanly after dropping `context -> model -> backend`.
fn run_loaded_session(
    rx: &Receiver<WorkerCmd>,
    active_path: PathBuf,
    warmup_prompt: Option<String>,
    initial_job: Option<(String, String, usize, Sender<Result<String, String>>)>,
) -> Option<WorkerCmd> {
    let backend = match LlamaBackend::init() {
        Ok(b) => b,
        Err(e) => {
            if let Some((_, _, _, reply)) = initial_job {
                let _ = reply.send(Err(format!(
                    "No se pudo iniciar el backend de inferencia: {e}"
                )));
            }
            return None;
        }
    };

    let model_params = LlamaModelParams::default();
    let model = match LlamaModel::load_from_file(&backend, &active_path, &model_params) {
        Ok(m) => m,
        Err(e) => {
            if let Some((_, _, _, reply)) = initial_job {
                let _ = reply.send(Err(format!(
                    "No se pudo cargar el modelo de corrección: {e}"
                )));
            }
            return None;
        }
    };

    let threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 6) as i32)
        .unwrap_or(4);

    // llama.cpp 0.1.161 asserts inside flash-attn graph building with some Qwen2.5
    // Metal contexts. Keeping classic attention + persistent KV cache is both safe and fast.
    let context_params = LlamaContextParams::default()
        .with_n_ctx(Some(NonZeroU32::new(CONTEXT_TOKENS).expect("nonzero context")))
        .with_n_batch(BATCH_TOKENS)
        .with_n_threads(threads)
        .with_n_threads_batch(threads)
        .with_flash_attention_policy(LLAMA_FLASH_ATTN_TYPE_DISABLED);

    let mut context = match model.new_context(&backend, context_params) {
        Ok(c) => c,
        Err(e) => {
            if let Some((_, _, _, reply)) = initial_job {
                let _ = reply.send(Err(format!(
                    "No se pudo crear el contexto de inferencia: {e}"
                )));
            }
            return None;
        }
    };

    MODEL_LOADED.store(true, Ordering::Relaxed);
    let template_kind = ChatTemplateKind::from_model(&model);

    let mut cached_prefix_str = String::new();
    let mut cached_prefix_len: usize = 0;

    // Optional eager prefix evaluation during app startup so even the first dictation skips prefill
    if let Some(sys_prompt) = warmup_prompt {
        let prefix_str = template_kind.build_prefix(&sys_prompt);
        if let Ok(len) = warm_prefix_kv(&model, &mut context, &prefix_str) {
            cached_prefix_str = prefix_str;
            cached_prefix_len = len;
        }
    }

    if let Some((system_prompt, raw, max_new_tokens, reply)) = initial_job {
        let res = generate_with_cached_context(
            &model,
            &mut context,
            template_kind,
            &mut cached_prefix_str,
            &mut cached_prefix_len,
            &system_prompt,
            &raw,
            max_new_tokens,
        );
        let _ = reply.send(res);
    }

    while let Ok(cmd) = rx.recv() {
        match cmd {
            WorkerCmd::Preload {
                path,
                system_prompt,
            } => {
                if path != active_path {
                    drop(context);
                    drop(model);
                    drop(backend);
                    MODEL_LOADED.store(false, Ordering::Relaxed);
                    return Some(WorkerCmd::Preload {
                        path,
                        system_prompt,
                    });
                }
                if let Some(sys_prompt) = system_prompt {
                    let prefix_str = template_kind.build_prefix(&sys_prompt);
                    if prefix_str != cached_prefix_str {
                        if let Ok(len) = warm_prefix_kv(&model, &mut context, &prefix_str) {
                            cached_prefix_str = prefix_str;
                            cached_prefix_len = len;
                        }
                    }
                }
            }
            WorkerCmd::UnloadAny { reply } => {
                drop(context);
                drop(model);
                drop(backend);
                MODEL_LOADED.store(false, Ordering::Relaxed);
                let _ = reply.send(());
                return None;
            }
            WorkerCmd::Unload { path, reply } => {
                if path == active_path {
                    // Drop context -> model -> backend before replying so the inode is released
                    drop(context);
                    drop(model);
                    drop(backend);
                    MODEL_LOADED.store(false, Ordering::Relaxed);
                    let _ = reply.send(());
                    return None;
                }
                let _ = reply.send(());
            }
            WorkerCmd::Generate {
                path,
                system_prompt,
                raw,
                max_new_tokens,
                reply,
            } => {
                if path != active_path {
                    drop(context);
                    drop(model);
                    drop(backend);
                    MODEL_LOADED.store(false, Ordering::Relaxed);
                    return Some(WorkerCmd::Generate {
                        path,
                        system_prompt,
                        raw,
                        max_new_tokens,
                        reply,
                    });
                }
                let res = generate_with_cached_context(
                    &model,
                    &mut context,
                    template_kind,
                    &mut cached_prefix_str,
                    &mut cached_prefix_len,
                    &system_prompt,
                    &raw,
                    max_new_tokens,
                );
                let _ = reply.send(res);
            }
        }
    }

    None
}

fn warm_prefix_kv(
    model: &LlamaModel,
    context: &mut LlamaContext<'_>,
    prefix_str: &str,
) -> Result<usize, String> {
    let prefix_tokens = model.vocab().tokenize(prefix_str.as_bytes(), true, true);
    if prefix_tokens.is_empty() || prefix_tokens.len() + 32 >= CONTEXT_TOKENS as usize {
        return Err("El system prompt excede el contexto disponible".to_string());
    }

    context.clear_kv_cache();
    let mut batch = LlamaBatch::new(prefix_tokens.len().max(BATCH_TOKENS as usize), 1);
    for (i, token) in prefix_tokens.iter().copied().enumerate() {
        batch
            .add(token, i as i32, &[0], false)
            .map_err(|e| format!("Error preparando el prefijo del prompt: {e}"))?;
    }
    context
        .decode(&mut batch)
        .map_err(|e| format!("Error evaluando el prefijo del prompt: {e}"))?;
    Ok(prefix_tokens.len())
}

fn generate_with_cached_context(
    model: &LlamaModel,
    context: &mut LlamaContext<'_>,
    template_kind: ChatTemplateKind,
    cached_prefix_str: &mut String,
    cached_prefix_len: &mut usize,
    system_prompt: &str,
    raw: &str,
    max_new_tokens: usize,
) -> Result<String, String> {
    let prefix_str = template_kind.build_prefix(system_prompt);
    let suffix_str = template_kind.build_suffix(raw);

    // Ensure the static system-prompt prefix sits hot in KV cache [0..prefix_len)
    if *cached_prefix_str != prefix_str || *cached_prefix_len == 0 {
        let len = warm_prefix_kv(model, context, &prefix_str)?;
        *cached_prefix_str = prefix_str;
        *cached_prefix_len = len;
    } else {
        // Evict only previous dictation's suffix & output tokens; keep [0..prefix_len) intact
        let trimmed_ok = context
            .clear_kv_cache_seq(Some(0), Some(*cached_prefix_len as u32), None)
            .unwrap_or(false);
        if !trimmed_ok {
            let len = warm_prefix_kv(model, context, &prefix_str)?;
            *cached_prefix_str = prefix_str;
            *cached_prefix_len = len;
        }
    }

    let prefix_len = *cached_prefix_len;
    let suffix_tokens = model.vocab().tokenize(suffix_str.as_bytes(), false, true);
    if suffix_tokens.is_empty() {
        return Err("El prompt quedó vacío".to_string());
    }

    let budget = CONTEXT_TOKENS as usize;
    let total_prompt_tokens = prefix_len + suffix_tokens.len();
    let max_new_tokens = max_new_tokens.min(budget.saturating_sub(total_prompt_tokens + 8));
    if max_new_tokens == 0 {
        return Err("El texto es demasiado largo para el modelo".to_string());
    }

    // Evaluate ONLY the new transcript suffix tokens starting right after the cached prefix
    let mut batch = LlamaBatch::new(suffix_tokens.len().max(256), 1);
    let last_suffix_idx = suffix_tokens.len() - 1;
    for (i, token) in suffix_tokens.iter().copied().enumerate() {
        batch
            .add(token, (prefix_len + i) as i32, &[0], i == last_suffix_idx)
            .map_err(|e| format!("Error preparando el texto a limpiar: {e}"))?;
    }
    if let Err(e) = context.decode(&mut batch) {
        // Invalidate prefix cache on unexpected Metal/KV decode error so the next call recovers cleanly
        cached_prefix_str.clear();
        *cached_prefix_len = 0;
        return Err(format!("Error evaluando el prompt: {e}"));
    }

    let mut sampler = LlamaSampler::chain_simple([LlamaSampler::greedy()]);
    let mut output: Vec<u8> = Vec::new();
    let mut position = total_prompt_tokens as i32;

    for _ in 0..max_new_tokens {
        let token = sampler.sample(context, batch.n_tokens() - 1);
        sampler.accept(token);
        if model.vocab().is_eog(token) {
            break;
        }

        let piece = model.vocab().token_to_piece(token, true, None);
        output.extend_from_slice(&piece);

        batch.clear();
        batch
            .add(token, position, &[0], true)
            .map_err(|e| format!("Error preparando el siguiente token: {e}"))?;
        position += 1;
        context
            .decode(&mut batch)
            .map_err(|e| format!("Error generando la corrección: {e}"))?;
    }

    let decoded = String::from_utf8_lossy(&output).into_owned();
    let mut slice = decoded.as_str();
    for marker in template_kind.stop_markers() {
        if let Some(before) = slice.split(marker).next() {
            slice = before;
        }
    }
    Ok(slice.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_uses_qwen_chat_template_and_keeps_instruction_separate() {
        let prompt = build_prompt("Solo limpia el texto", "eh, hola,mundo");
        assert!(prompt.starts_with("<|im_start|>system\nSolo limpia el texto<|im_end|>"));
        assert!(prompt.contains("<|im_start|>user\nTranscript:\neh, hola,mundo<|im_end|>"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
    }

    #[test]
    fn detects_chat_templates_for_custom_gguf_architectures() {
        assert_eq!(
            ChatTemplateKind::detect(Some("qwen2"), Some("<|im_start|>system")),
            ChatTemplateKind::ChatMl
        );
        assert_eq!(
            ChatTemplateKind::detect(Some("llama"), Some("<|start_header_id|>user<|end_header_id|>")),
            ChatTemplateKind::Llama3
        );
        assert_eq!(
            ChatTemplateKind::detect(Some("gemma3"), Some("<start_of_turn>user")),
            ChatTemplateKind::Gemma
        );
        assert_eq!(
            ChatTemplateKind::detect(Some("mistral"), Some("[INST] hi [/INST]")),
            ChatTemplateKind::Mistral
        );
        assert_eq!(
            ChatTemplateKind::detect(Some("phi3"), Some("<|system|>x<|end|>")),
            ChatTemplateKind::Phi3
        );

        let llama_full = format!(
            "{}{}",
            ChatTemplateKind::Llama3.build_prefix("sys"),
            ChatTemplateKind::Llama3.build_suffix("hola")
        );
        assert!(llama_full.contains("<|start_header_id|>system<|end_header_id|>"));
        assert!(llama_full.ends_with("<|start_header_id|>assistant<|end_header_id|>\n\n"));

        let gemma_full = format!(
            "{}{}",
            ChatTemplateKind::Gemma.build_prefix("sys"),
            ChatTemplateKind::Gemma.build_suffix("hola")
        );
        assert!(gemma_full.starts_with("<start_of_turn>user\nsys"));
        assert!(gemma_full.ends_with("<start_of_turn>model\n"));
    }
}
