//! Zero-overhead OpenAI-compatible client for user-managed local/LAN LLM servers
//! (Ollama, LM Studio, llama-server, MLX-LM, or another machine on the local network).
//!
//! Designed for minimal resource footprint:
//! - Reuses a single HTTP keep-alive `reqwest::Client` (no per-request client builds).
//! - Never runs background polling or health-checks on the dictation critical path.
//! - Uses a tight connect timeout (600 ms) so if the external server is stopped, dicta
//!   falls back to instant local deterministic cleanup without stalling the user.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::OnceLock;
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(600);
const GENERATE_TIMEOUT: Duration = Duration::from_secs(8);
const PROBE_TIMEOUT: Duration = Duration::from_millis(450);

static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

fn http_client() -> &'static reqwest::Client {
    HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(GENERATE_TIMEOUT)
            .pool_idle_timeout(Duration::from_secs(60))
            .build()
            .expect("failed to build external LLM HTTP client")
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalLlmModel {
    pub id: String,
    /// True when the server reports this model is already hot in unified RAM (e.g. Ollama `/api/ps`).
    pub loaded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalLlmProbe {
    pub reachable: bool,
    pub base_url: String,
    /// Friendly label detected from port/response (`"Ollama"`, `"LM Studio"`, `"llama-server / MLX"`, `"Servidor local"`).
    pub server_label: String,
    pub models: Vec<ExternalLlmModel>,
    pub error: Option<String>,
}

/// Normalizes user-entered URLs so `"http://127.0.0.1:11434"`, `"http://localhost:1234/v1/"`,
/// or `"http://192.168.1.50:11434/v1/chat/completions"` all resolve cleanly to `".../v1"`.
pub fn normalize_openai_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return "http://127.0.0.1:11434/v1".to_string();
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    let without_chat = with_scheme
        .strip_suffix("/chat/completions")
        .or_else(|| with_scheme.strip_suffix("/models"))
        .unwrap_or(&with_scheme)
        .trim_end_matches('/');

    if without_chat.ends_with("/v1") {
        without_chat.to_string()
    } else {
        format!("{without_chat}/v1")
    }
}

fn root_origin_from_v1(v1_url: &str) -> &str {
    v1_url.strip_suffix("/v1").unwrap_or(v1_url)
}

fn guess_server_label(base_url: &str, is_ollama: bool) -> String {
    if is_ollama || base_url.contains(":11434") {
        "Ollama".to_string()
    } else if base_url.contains(":1234") {
        "LM Studio".to_string()
    } else if base_url.contains(":8080") {
        "llama-server / MLX".to_string()
    } else {
        "OpenAI-compatible".to_string()
    }
}

#[derive(Deserialize)]
struct OpenAiModelsResponse {
    data: Option<Vec<OpenAiModelEntry>>,
}

#[derive(Deserialize)]
struct OpenAiModelEntry {
    id: String,
}

#[derive(Deserialize)]
struct OllamaPsResponse {
    models: Option<Vec<OllamaPsModel>>,
}

#[derive(Deserialize)]
struct OllamaPsModel {
    name: String,
}

fn is_likely_ollama_url(base_url: &str) -> bool {
    base_url.contains(":11434")
}

/// Probes a specific local or LAN OpenAI-compatible server URL on demand (from Settings).
pub async fn probe_server(raw_url: &str, api_key: &str) -> ExternalLlmProbe {
    let base_url = normalize_openai_base_url(raw_url);
    let root = root_origin_from_v1(&base_url);
    let trimmed_key = api_key.trim();

    let client = match reqwest::Client::builder()
        .connect_timeout(PROBE_TIMEOUT)
        .timeout(Duration::from_millis(1_200))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return ExternalLlmProbe {
                reachable: false,
                base_url,
                server_label: "OpenAI-compatible".to_string(),
                models: vec![],
                error: Some(e.to_string()),
            };
        }
    };

    // Query `/v1/models` and (in parallel) Ollama's `/api/ps` to discover models already hot in RAM.
    let models_url = format!("{base_url}/models");
    let ollama_ps_url = format!("{root}/api/ps");

    let mut models_req = client.get(&models_url);
    if !trimmed_key.is_empty() {
        models_req = models_req.bearer_auth(trimmed_key);
    }

    let (models_res, ps_res) = tokio::join!(models_req.send(), client.get(&ollama_ps_url).send());

    let mut loaded_set: HashSet<String> = HashSet::new();
    let mut is_ollama = false;
    if let Ok(resp) = ps_res {
        if resp.status().is_success() {
            is_ollama = true;
            if let Ok(parsed) = resp.json::<OllamaPsResponse>().await {
                for m in parsed.models.unwrap_or_default() {
                    loaded_set.insert(m.name);
                }
            }
        }
    }

    match models_res {
        Ok(resp) if resp.status().is_success() => {
            let parsed = resp.json::<OpenAiModelsResponse>().await.ok();
            let mut models: Vec<ExternalLlmModel> = parsed
                .and_then(|p| p.data)
                .unwrap_or_default()
                .into_iter()
                .map(|m| {
                    let loaded = loaded_set.contains(&m.id);
                    ExternalLlmModel { id: m.id, loaded }
                })
                .collect();

            // Put models already loaded in RAM at the top so the user reuses zero extra RAM
            models.sort_by(|a, b| b.loaded.cmp(&a.loaded).then_with(|| a.id.cmp(&b.id)));

            ExternalLlmProbe {
                reachable: true,
                server_label: guess_server_label(&base_url, is_ollama),
                base_url,
                models,
                error: None,
            }
        }
        Ok(resp) => ExternalLlmProbe {
            reachable: false,
            server_label: guess_server_label(&base_url, is_ollama),
            base_url,
            models: vec![],
            error: Some(format!("HTTP {}", resp.status())),
        },
        Err(err) => ExternalLlmProbe {
            reachable: false,
            server_label: guess_server_label(&base_url, is_ollama),
            base_url,
            models: vec![],
            error: Some(err.to_string()),
        },
    }
}

/// Auto-detects running local LLM servers (Ollama, LM Studio, llama-server/MLX) in parallel.
/// Only invoked explicitly from Settings — never polls in the background.
pub async fn detect_local_servers() -> Vec<ExternalLlmProbe> {
    let candidates = [
        "http://127.0.0.1:11434/v1",
        "http://127.0.0.1:1234/v1",
        "http://127.0.0.1:8080/v1",
    ];
    let (a, b, c) = tokio::join!(
        probe_server(candidates[0], ""),
        probe_server(candidates[1], ""),
        probe_server(candidates[2], ""),
    );
    [a, b, c].into_iter().filter(|p| p.reachable).collect()
}

#[derive(Serialize)]
struct ChatCompletionRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage<'a>>,
    temperature: f32,
    max_tokens: usize,
    stream: bool,
    /// Disables chain-of-thought reasoning tokens on Ollama Qwen3 / DeepSeek models.
    /// Omitted on strict OpenAI-compatible servers (vLLM, MLX-LM, LiteLLM) that reject unknown fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    think: Option<bool>,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatCompletionResponse {
    choices: Option<Vec<ChatChoice>>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: Option<ChatChoiceMessage>,
}

#[derive(Deserialize)]
struct ChatChoiceMessage {
    content: Option<String>,
}

/// Calls an external OpenAI-compatible `/v1/chat/completions` endpoint directly on the
/// dictation path (no extra preflight `/models` round-trip when a model is configured).
pub async fn generate(
    raw_url: &str,
    model_id: &str,
    api_key: &str,
    system_prompt: &str,
    raw: &str,
    max_new_tokens: usize,
) -> Result<(String, String), String> {
    let base_url = normalize_openai_base_url(raw_url);
    let trimmed_key = api_key.trim();
    let chosen_model = if !model_id.trim().is_empty() {
        model_id.trim().to_string()
    } else {
        // Only query `/v1/models` if the user left model blank
        let probe = probe_server(&base_url, trimmed_key).await;
        probe
            .models
            .first()
            .map(|m| m.id.clone())
            .ok_or_else(|| "No hay ningún modelo disponible en el servidor externo".to_string())?
    };

    let user_prompt = format!("Transcript:\n{raw}");
    let endpoint = format!("{base_url}/chat/completions");
    let send_think = is_likely_ollama_url(&base_url);

    let build_payload = |think: Option<bool>| ChatCompletionRequest {
        model: &chosen_model,
        messages: vec![
            ChatMessage {
                role: "system",
                content: system_prompt,
            },
            ChatMessage {
                role: "user",
                content: &user_prompt,
            },
        ],
        temperature: 0.0,
        max_tokens: max_new_tokens,
        stream: false,
        think,
    };

    let send_req = |think: Option<bool>| {
        let mut req = http_client().post(&endpoint).json(&build_payload(think));
        if !trimmed_key.is_empty() {
            req = req.bearer_auth(trimmed_key);
        }
        req
    };

    let mut resp = send_req(if send_think { Some(false) } else { None })
        .send()
        .await
        .map_err(|e| format!("Servidor externo no disponible: {e}"))?;

    // Compatibility fallback: if an Ollama-port proxy rejects `think: false` with 400/422,
    // retry once with a strict OpenAI-only payload.
    if send_think && matches!(resp.status().as_u16(), 400 | 422) {
        resp = send_req(None)
            .send()
            .await
            .map_err(|e| format!("Servidor externo no disponible: {e}"))?;
    }

    if !resp.status().is_success() {
        return Err(format!("El servidor respondió HTTP {}", resp.status()));
    }

    let parsed: ChatCompletionResponse = resp
        .json()
        .await
        .map_err(|e| format!("Respuesta inválida del servidor externo: {e}"))?;

    let content = parsed
        .choices
        .and_then(|mut c| c.pop())
        .and_then(|c| c.message)
        .and_then(|m| m.content)
        .unwrap_or_default();

    Ok((content.trim().to_string(), chosen_model))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_openai_compatible_urls() {
        assert_eq!(
            normalize_openai_base_url("http://127.0.0.1:11434"),
            "http://127.0.0.1:11434/v1"
        );
        assert_eq!(
            normalize_openai_base_url("192.168.1.50:1234/"),
            "http://192.168.1.50:1234/v1"
        );
        assert_eq!(
            normalize_openai_base_url("http://localhost:8080/v1/chat/completions"),
            "http://localhost:8080/v1"
        );
        assert_eq!(
            normalize_openai_base_url("http://localhost:11434/v1/"),
            "http://localhost:11434/v1"
        );
    }

    #[test]
    fn omits_think_field_for_strict_openai_servers() {
        let strict = ChatCompletionRequest {
            model: "qwen2.5",
            messages: vec![ChatMessage {
                role: "user",
                content: "hi",
            }],
            temperature: 0.0,
            max_tokens: 64,
            stream: false,
            think: None,
        };
        let strict_json = serde_json::to_string(&strict).unwrap();
        assert!(!strict_json.contains("\"think\""));

        let ollama = ChatCompletionRequest {
            think: Some(false),
            ..strict
        };
        let ollama_json = serde_json::to_string(&ollama).unwrap();
        assert!(ollama_json.contains("\"think\":false"));
    }
}
