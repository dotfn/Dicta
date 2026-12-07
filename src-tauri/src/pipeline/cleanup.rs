use crate::config::{
    AppConfig, CleanupIntensity, CleanupProvider, LearnedReplacement, ResolvedUiLanguage,
    MAX_LEARNED_REPLACEMENTS,
};
use crate::models;
use crate::pipeline::{external_llm, local_llm};
use crate::pipeline::stt::strip_unsupported_scripts;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupSource {
    Raw,
    Deterministic,
    /// Legacy sources kept so old history entries still deserialize.
    Ollama,
    DriftFallback,
    /// Legacy sources kept so old history entries still deserialize.
    OllamaUnavailableFallback,
    LocalModel,
    LocalModelMissing,
    ExternalServer,
    ExternalServerUnavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupResult {
    pub text: String,
    pub source: CleanupSource,
    pub elapsed_ms: u64,
    pub note: Option<String>,
}

/// Short Spanish instruction with concrete examples. Small models follow a
/// same-language prompt with few-shot examples more reliably than a long list
/// of abstract rules, and the prompt stays cheap to prefill.
pub fn system_prompt(intensity: CleanupIntensity) -> &'static str {
    match intensity {
        CleanupIntensity::Light => {
            "Eres un corrector fiel de transcripción de voz en español e inglés. Devuelve SOLO el texto corregido; nunca traduzcas, contestes, resumas ni expliques.\n\
             Reglas:\n\
             1. Conserva TODAS las palabras reales del hablante en su mismo orden. NUNCA recortes frases ni cambies palabras por sinónimos.\n\
             2. Quita solo muletillas puras de duda (eh, em, mm, um, uh) y sus pausas.\n\
             3. Mejora puntuación, tildes y mayúsculas: cierra siempre los signos en español (¿...? y ¡...!), usa comas y puntos naturales.\n\
             4. Usa SOLO español o inglés; nunca otros idiomas ni caracteres chinos, japoneses o cirílicos.\n\
             Ejemplo: 'eh, hola,¿cómo estás.' -> 'Hola, ¿cómo estás?'"
        }
        CleanupIntensity::Medium | CleanupIntensity::None => {
            "Eres un corrector fiel de transcripción de voz (español, inglés o mezcla). Devuelve SOLO el texto corregido; nunca traduzcas, contestes, resumas, parafrasees ni añadas datos.\n\
             Reglas:\n\
             1. FIDELIDAD ESTRICTA: conserva TODAS las palabras, ideas y el tono exacto del hablante. NUNCA recortes palabras reales ni resumas lo que dijo.\n\
             2. Quita solo muletillas puras de duda (eh, em, mm, um, uh, este/o sea SOLO cuando sean pausa). No borres 'bueno', 'entonces' ni palabras con sentido.\n\
             3. Solo repara una autocorrección si el hablante se corrige explícitamente ('a las dos, mejor a las tres' -> 'a las tres'). Si hay duda, conserva todo.\n\
             4. Puntuación impecable: nunca dejes '...' por pausas; cierra SIEMPRE preguntas con ¿...? (nunca abras ¿ y cierres con .) y exclamaciones con ¡...!; separa oraciones con comas y puntos naturales.\n\
             5. Corrige tildes y mayúsculas sin cambiar el idioma ni el vocabulario del hablante.\n\
             6. Usa SOLO español o inglés (o mezcla de ambos); nunca caracteres chinos, japoneses o cirílicos.\n\
             7. Las preguntas y dudas son contenido: se conservan exactamente, nunca se responden.\n\
             8. Usa el vocabulario del usuario solo si se dice claramente; nunca lo insertes.\n\
             Ejemplos:\n\
             'eh, vamos a las dos... mejor a las tres, no sé si te viene bien' -> 'Vamos a las tres, no sé si te viene bien.'\n\
             '¿qué onda, va a entender si hay alguien más hablando o no.' -> '¿Qué onda, va a entender si hay alguien más hablando o no?'\n\
             'que es un mcp' -> '¿Qué es un MCP?'"
        }
    }
}

/// Appends the user's short glossary to the instruction without turning it
/// into a rewrite license: the model may only use a term when it was spoken.
pub fn with_glossary(prompt: &str, custom_words: &[String]) -> String {
    let words: Vec<&str> = custom_words
        .iter()
        .map(|w| w.trim())
        .filter(|w| !w.is_empty())
        .take(MAX_GLOS_WORDS)
        .collect();
    if words.is_empty() {
        return prompt.to_string();
    }
    format!(
        "{prompt}\nVocabulario del usuario (usar solo si se dice): {}.",
        words.join(", ")
    )
}

const MAX_GLOS_WORDS: usize = 25;

/// Deterministic user-learned substitutions. Applied BEFORE the LLM so the
/// model sees the right word and the drift guard compares against the same
/// text: no exception to the anti-hallucination rule is needed.
pub fn apply_learned_replacements(raw: &str, replacements: &[LearnedReplacement]) -> String {
    let mut out = raw.to_string();
    for pair in replacements.iter().take(MAX_LEARNED_REPLACEMENTS) {
        let Some(pair) = pair.normalize() else {
            continue;
        };
        let pattern = format!(r"(?i)\b{}\b", regex::escape(&pair.from));
        if let Ok(re) = Regex::new(&pattern) {
            out = re.replace_all(&out, pair.to.as_str()).into_owned();
        }
    }
    out
}

fn missing_model_result(
    text: String,
    started: Instant,
    lang: ResolvedUiLanguage,
    detail: Option<String>,
) -> CleanupResult {
    CleanupResult {
        text,
        source: CleanupSource::LocalModelMissing,
        elapsed_ms: started.elapsed().as_millis() as u64,
        note: Some(match lang {
            ResolvedUiLanguage::En => match detail {
                Some(d) => format!("Correction model unavailable ({d}); local cleanup applied"),
                None => "Download a correction model in Settings".to_string(),
            },
            ResolvedUiLanguage::Es => match detail {
                Some(d) => format!("Modelo de corrección no disponible ({d}); se aplicó limpieza local"),
                None => "Descargá un modelo de corrección en Ajustes".to_string(),
            },
        }),
    }
}

/// Cleans a transcript using the single mutually exclusive cleanup provider configured
/// by the user (`InApp` GGUF, `ExternalServer` OpenAI-compatible local/LAN, or `RulesOnly`).
pub async fn clean_transcript_for_config(
    raw: &str,
    cfg: &AppConfig,
    models_dir: &Path,
    intensity_override: Option<CleanupIntensity>,
    lang: ResolvedUiLanguage,
) -> CleanupResult {
    let intensity = intensity_override.unwrap_or(cfg.cleanup_intensity);
    let enabled = intensity_override.is_some() || cfg.cleanup_enabled;
    let started = Instant::now();

    let sanitized_raw = strip_unsupported_scripts(raw);
    let trimmed = sanitized_raw.trim();
    let without_false_start = strip_abandoned_false_start(trimmed);
    let preprocessed = apply_learned_replacements(&without_false_start, &cfg.learned_replacements);

    if trimmed.is_empty() || !enabled || intensity == CleanupIntensity::None {
        return CleanupResult {
            text: normalize_sentence_spacing(&preprocessed),
            source: CleanupSource::Raw,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: None,
        };
    }

    let deterministic = clean_deterministic(&preprocessed);

    // RulesOnly mode: 0 MB RAM, < 1 ms deterministic ES/EN cleanup.
    if cfg.cleanup_provider == CleanupProvider::RulesOnly {
        return CleanupResult {
            text: deterministic,
            source: CleanupSource::Deterministic,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => "Rules-only mode (0 MB RAM)".to_string(),
                ResolvedUiLanguage::Es => "Modo solo reglas (0 MB RAM)".to_string(),
            }),
        };
    }

    // Very short 1-2 word utterances don't benefit from any LLM round-trip.
    if trimmed.split_whitespace().count() <= 2 {
        return CleanupResult {
            text: deterministic,
            source: CleanupSource::Deterministic,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => "Short phrase: instant local cleanup".to_string(),
                ResolvedUiLanguage::Es => "Frase corta: limpieza local instantánea".to_string(),
            }),
        };
    }

    // Smart Bypass: clean short utterances skip both in-app and external LLM calls.
    if should_bypass_local_llm(&preprocessed, &deterministic) {
        return CleanupResult {
            text: deterministic,
            source: CleanupSource::Deterministic,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => "Clean phrase: instant local pass".to_string(),
                ResolvedUiLanguage::Es => "Frase limpia: pase local instantáneo".to_string(),
            }),
        };
    }

    let prompt = with_glossary(system_prompt(intensity), &cfg.custom_words);
    let word_count = preprocessed.split_whitespace().count();
    let max_new_tokens = ((word_count * 2) + 24).clamp(32, 420);

    match cfg.cleanup_provider {
        CleanupProvider::ExternalServer => {
            match external_llm::generate(
                &cfg.external_llm_url,
                &cfg.external_llm_model,
                &cfg.external_llm_api_key,
                &prompt,
                &preprocessed,
                max_new_tokens,
            )
            .await
            {
                Ok((candidate, used_model)) => {
                    let candidate = strip_think_tags(&candidate);
                    finalize_llm_candidate(
                        &preprocessed,
                        &deterministic,
                        &candidate,
                        CleanupSource::ExternalServer,
                        match lang {
                            ResolvedUiLanguage::En => {
                                format!("Cleaned via local server ({used_model})")
                            }
                            ResolvedUiLanguage::Es => {
                                format!("Pulido con servidor local ({used_model})")
                            }
                        },
                        started,
                        lang,
                    )
                }
                Err(err) => CleanupResult {
                    text: deterministic,
                    source: CleanupSource::ExternalServerUnavailable,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                    note: Some(match lang {
                        ResolvedUiLanguage::En => {
                            format!("External server offline; local rules applied ({err})")
                        }
                        ResolvedUiLanguage::Es => {
                            format!("Servidor local no respondió; se aplicaron reglas locales ({err})")
                        }
                    }),
                },
            }
        }
        CleanupProvider::InApp => {
            // Support either a user-picked `.gguf` file on disk or a catalog model
            let (display_name, model_path) = if let Some(custom) = &cfg.custom_cleanup_model_path {
                let custom_trimmed = custom.trim();
                if !custom_trimmed.is_empty() {
                    let p = Path::new(custom_trimmed).to_path_buf();
                    let name = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("GGUF")
                        .to_string();
                    (name, p)
                } else {
                    match resolve_catalog_or_missing(models_dir, &cfg.cleanup_model_id, lang) {
                        Ok(pair) => pair,
                        Err(detail) => {
                            return missing_model_result(deterministic, started, lang, detail);
                        }
                    }
                }
            } else {
                match resolve_catalog_or_missing(models_dir, &cfg.cleanup_model_id, lang) {
                    Ok(pair) => pair,
                    Err(detail) => {
                        return missing_model_result(deterministic, started, lang, detail);
                    }
                }
            };

            if !model_path.is_file() {
                return missing_model_result(deterministic, started, lang, None);
            }

            let raw_text = preprocessed.clone();
            let path = model_path.clone();
            let generated = tokio::task::spawn_blocking(move || {
                local_llm::generate(&path, &prompt, &raw_text, max_new_tokens)
            })
            .await;

            let candidate = match generated {
                Ok(Ok(text)) => text,
                Ok(Err(err)) => {
                    return CleanupResult {
                        text: deterministic,
                        source: CleanupSource::LocalModelMissing,
                        elapsed_ms: started.elapsed().as_millis() as u64,
                        note: Some(match lang {
                            ResolvedUiLanguage::En => format!("Local model failed: {err}"),
                            ResolvedUiLanguage::Es => format!("Falló el modelo local: {err}"),
                        }),
                    };
                }
                Err(err) => {
                    return CleanupResult {
                        text: deterministic,
                        source: CleanupSource::LocalModelMissing,
                        elapsed_ms: started.elapsed().as_millis() as u64,
                        note: Some(match lang {
                            ResolvedUiLanguage::En => format!("Local model task failed: {err}"),
                            ResolvedUiLanguage::Es => {
                                format!("Falló la tarea del modelo local: {err}")
                            }
                        }),
                    };
                }
            };

            let candidate = strip_think_tags(&candidate);
            finalize_llm_candidate(
                &preprocessed,
                &deterministic,
                &candidate,
                CleanupSource::LocalModel,
                match lang {
                    ResolvedUiLanguage::En => format!("Cleaned in-app with {display_name}"),
                    ResolvedUiLanguage::Es => format!("Pulido en la app con {display_name}"),
                },
                started,
                lang,
            )
        }
        CleanupProvider::RulesOnly => unreachable!(),
    }
}

fn resolve_catalog_or_missing(
    models_dir: &Path,
    cleanup_model_id: &str,
    lang: ResolvedUiLanguage,
) -> Result<(String, std::path::PathBuf), Option<String>> {
    let model_id = cleanup_model_id.trim();
    if model_id.is_empty() {
        return Err(None);
    }
    models::resolve_catalog_model_path(models_dir, model_id, lang)
        .map(|(spec, path)| (spec.name, path))
        .map_err(Some)
}

fn finalize_llm_candidate(
    preprocessed: &str,
    deterministic: &str,
    candidate: &str,
    success_source: CleanupSource,
    success_note: String,
    started: Instant,
    lang: ResolvedUiLanguage,
) -> CleanupResult {
    let candidate = strip_wrapper_quotes(candidate.trim());
    let candidate = strip_unsupported_scripts(&candidate);
    let candidate = normalize_pause_ellipses(&candidate);
    let candidate = strip_leading_hesitation(&candidate);
    let candidate = normalize_sentence_spacing(candidate.trim());
    let cleaned = polish_punctuation(&candidate);

    match validate_against_drift(preprocessed, &cleaned) {
        Ok(()) => CleanupResult {
            text: cleaned,
            source: success_source,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(success_note),
        },
        Err(reason) => CleanupResult {
            text: deterministic.to_string(),
            source: CleanupSource::DriftFallback,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => {
                    format!("Applied local cleanup due to model drift ({reason})")
                }
                ResolvedUiLanguage::Es => format!(
                    "Se aplicó limpieza local porque el modelo se desvió ({reason})"
                ),
            }),
        },
    }
}

/// Cleans a transcript with the GGUF model downloaded by the user and running
/// inside this process. No daemon, account or network call is needed here.
pub async fn clean_transcript(
    raw: &str,
    enabled: bool,
    intensity: CleanupIntensity,
    models_dir: &Path,
    cleanup_model_id: &str,
    custom_words: &[String],
    learned_replacements: &[LearnedReplacement],
    lang: ResolvedUiLanguage,
) -> CleanupResult {
    let started = Instant::now();
    // Cap every path (including the raw/deterministic fallback) to ES/EN Latin
    // text. The STT layer does this too; this also covers `test_cleanup` samples.
    let sanitized_raw = strip_unsupported_scripts(raw);
    let trimmed = sanitized_raw.trim();
    let without_false_start = strip_abandoned_false_start(trimmed);
    let preprocessed = apply_learned_replacements(&without_false_start, learned_replacements);

    if trimmed.is_empty() || !enabled || intensity == CleanupIntensity::None {
        return CleanupResult {
            text: normalize_sentence_spacing(&preprocessed),
            source: CleanupSource::Raw,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: None,
        };
    }

    let deterministic = clean_deterministic(&preprocessed);

    // Very short 1-2 word utterances don't benefit from an LLM round-trip.
    if trimmed.split_whitespace().count() <= 2 {
        return CleanupResult {
            text: deterministic,
            source: CleanupSource::Deterministic,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => "Short phrase: instant local cleanup".to_string(),
                ResolvedUiLanguage::Es => "Frase corta: limpieza local instantánea".to_string(),
            }),
        };
    }

    // Smart Bypass: short utterances (<= 6 words) that have no fillers, no self-correction
    // cues, no abandoned false starts, and no repeated words/bigrams don't need an LLM pass.
    if should_bypass_local_llm(&preprocessed, &deterministic) {
        return CleanupResult {
            text: deterministic,
            source: CleanupSource::Deterministic,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => "Clean phrase: instant local pass".to_string(),
                ResolvedUiLanguage::Es => "Frase limpia: pase local instantáneo".to_string(),
            }),
        };
    }

    let model_id = cleanup_model_id.trim();
    if model_id.is_empty() {
        return missing_model_result(deterministic, started, lang, None);
    }

    let (spec, model_path) = match models::resolve_catalog_model_path(models_dir, model_id, lang) {
        Ok(resolved) => resolved,
        Err(err) => return missing_model_result(deterministic, started, lang, Some(err)),
    };
    if !model_path.is_file() {
        return missing_model_result(deterministic, started, lang, None);
    }

    let prompt = with_glossary(system_prompt(intensity), custom_words);
    let raw_text = preprocessed.clone();
    let path = model_path.clone();
    let word_count = raw_text.split_whitespace().count();
    let max_new_tokens = ((word_count * 2) + 24).clamp(32, 420);
    let generated = tokio::task::spawn_blocking(move || {
        local_llm::generate(&path, &prompt, &raw_text, max_new_tokens)
    })
    .await;

    let candidate = match generated {
        Ok(Ok(text)) => text,
        Ok(Err(err)) => {
            return CleanupResult {
                text: deterministic,
                source: CleanupSource::LocalModelMissing,
                elapsed_ms: started.elapsed().as_millis() as u64,
                note: Some(match lang {
                    ResolvedUiLanguage::En => format!("Local model failed: {err}"),
                    ResolvedUiLanguage::Es => format!("Falló el modelo local: {err}"),
                }),
            }
        }
        Err(err) => {
            return CleanupResult {
                text: deterministic,
                source: CleanupSource::LocalModelMissing,
                elapsed_ms: started.elapsed().as_millis() as u64,
                note: Some(match lang {
                    ResolvedUiLanguage::En => format!("Local model task failed: {err}"),
                    ResolvedUiLanguage::Es => format!("Falló la tarea del modelo local: {err}"),
                }),
            }
        }
    };

    let candidate = strip_wrapper_quotes(candidate.trim());
    let candidate = strip_unsupported_scripts(&candidate);
    let candidate = normalize_pause_ellipses(&candidate);
    let candidate = strip_leading_hesitation(&candidate);
    let candidate = normalize_sentence_spacing(candidate.trim());
    let cleaned = polish_punctuation(&candidate);
    match validate_against_drift(&preprocessed, &cleaned) {
        Ok(()) => CleanupResult {
            text: cleaned,
            source: CleanupSource::LocalModel,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => format!("Cleaned in-app with {}", spec.name),
                ResolvedUiLanguage::Es => format!("Pulido en la app con {}", spec.name),
            }),
        },
        Err(reason) => CleanupResult {
            text: deterministic,
            source: CleanupSource::DriftFallback,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => {
                    format!("Applied local cleanup due to model drift ({reason})")
                }
                ResolvedUiLanguage::Es => format!(
                    "Se aplicó limpieza local porque el modelo se desvió ({reason})"
                ),
            }),
        },
    }
}

#[allow(dead_code)]
fn strip_think_tags(s: &str) -> String {
    static RE_THINK: OnceLock<Regex> = OnceLock::new();
    let re = RE_THINK.get_or_init(|| Regex::new(r"(?s)<think>.*?</think>").unwrap());
    re.replace_all(s, "").to_string()
}

fn strip_wrapper_quotes(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('«') && trimmed.ends_with('»')))
    {
        return trimmed[1..trimmed.len() - 1].trim().to_string();
    }
    trimmed.to_string()
}

/// Inserts a space after sentence-ending punctuation (`.`, `!`, `?`) when glued directly
/// to the next word (e.g. `control.Además` -> `control. Además`), without corrupting
/// URLs, domains (`dotfn.dev`), filenames (`tauri.conf.json`), decimals/versions (`v1.2`),
/// or initialisms (`U.S.A.`, `e.g.`).
pub fn normalize_sentence_spacing(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(text.len() + 8);
    let mut chars = text.char_indices().peekable();

    while let Some((start, ch)) = chars.peek().copied() {
        if ch.is_whitespace() {
            out.push(ch);
            chars.next();
            continue;
        }
        let mut end = start;
        while let Some((idx, c)) = chars.peek().copied() {
            if c.is_whitespace() {
                break;
            }
            end = idx + c.len_utf8();
            chars.next();
        }
        let token = &text[start..end];
        out.push_str(&normalize_token_punctuation(token));
    }

    out
}

fn normalize_token_punctuation(token: &str) -> String {
    let lower = token.to_lowercase();
    // Skip URLs, emails, paths, identifiers with underscores or query/assignment operators
    if token.contains("://")
        || token.contains('@')
        || token.contains('/')
        || token.contains('\\')
        || token.contains('_')
        || token.contains('=')
        || lower.starts_with("www.")
    {
        return token.to_string();
    }

    let chars: Vec<char> = token.chars().collect();
    let len = chars.len();
    let mut out = String::with_capacity(token.len() + 4);

    for i in 0..len {
        let c = chars[i];
        out.push(c);

        if i + 1 >= len {
            continue;
        }
        let next = chars[i + 1];
        let next_starts_sentence = next.is_alphabetic() || matches!(next, '¡' | '¿');

        if !next_starts_sentence {
            continue;
        }

        match c {
            '!' | '?' => {
                out.push(' ');
            }
            ',' => {
                // `hola,mundo` needs a space; `1,000` / `3,14` are number separators
                if i == 0 || !chars[i - 1].is_ascii_digit() {
                    out.push(' ');
                }
            }
            ':' => {
                // `Atención:mirá` needs a space; `10:30` is a time
                if i == 0 || !chars[i - 1].is_ascii_digit() {
                    out.push(' ');
                }
            }
            '.' => {
                let after_ellipsis = i >= 2 && chars[i - 1] == '.' && chars[i - 2] == '.';
                if after_ellipsis {
                    out.push(' ');
                    continue;
                }

                // Require a letter before the period (skips decimals/versions like v1.2a or 3.14)
                if i == 0 || !chars[i - 1].is_alphabetic() {
                    continue;
                }

                // Preserve initialisms like U.S.A., e.g., i.e.
                let prev_single_letter = i == 1 || !chars[i - 2].is_alphabetic();
                let next_single_with_dot = i + 2 < len && chars[i + 2] == '.';
                let preceded_by_dot = i >= 2 && chars[i - 2] == '.';
                if prev_single_letter && (next_single_with_dot || preceded_by_dot) {
                    continue;
                }

                // Period followed by uppercase or Spanish opening punctuation (e.g. `control.Además`, `listo.¿Vamos?`)
                if next.is_uppercase() || matches!(next, '¡' | '¿') {
                    out.push(' ');
                    continue;
                }

                // Period followed by lowercase: split when the right segment looks like a
                // natural word (`control.además`, `listo.vamos`) and not a domain/extension
                // (`dotfn.dev`, `tauri.conf.json`, `v1.2a`).
                if next.is_lowercase() {
                    let mut j = i + 1;
                    while j < len && chars[j].is_alphabetic() {
                        j += 1;
                    }
                    let has_more_dots = j < len && chars[j] == '.';
                    if !has_more_dots {
                        let suffix: String = chars[i + 1..j].iter().collect();
                        let suffix_has_non_ascii = !suffix.is_ascii();
                        let looks_like_word = suffix_has_non_ascii
                            || (suffix.chars().count() >= 2
                                && !is_common_tld_or_extension(&suffix));
                        if looks_like_word {
                            out.push(' ');
                        }
                    }
                }
            }
            _ => {}
        }
    }

    out
}

fn is_common_tld_or_extension(s: &str) -> bool {
    matches!(
        s.to_lowercase().as_str(),
        "com"
            | "dev"
            | "app"
            | "org"
            | "net"
            | "io"
            | "ai"
            | "co"
            | "es"
            | "ar"
            | "js"
            | "ts"
            | "tsx"
            | "jsx"
            | "rs"
            | "json"
            | "md"
            | "bin"
            | "ggml"
            | "css"
            | "html"
            | "py"
            | "sh"
            | "dmg"
            | "txt"
            | "pdf"
            | "png"
            | "svg"
            | "yml"
            | "yaml"
            | "toml"
            | "conf"
    )
}

/// Removes an abandoned clause cut off by an ellipsis when the following clause restarts
/// it (e.g. `con los modelos que... con un modelo bueno`). Conservative: a single
/// hesitation word before the ellipsis is left to the filler stripper.
fn strip_abandoned_false_start(raw: &str) -> String {
    let dotted = raw.find("...").map(|i| (i, 3));
    let single = raw.find('…').map(|i| (i, '…'.len_utf8()));
    let Some((idx, len)) = (match (dotted, single) {
        (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }) else {
        return raw.to_string();
    };

    let before = &raw[..idx];
    let after = raw[idx + len..].trim_start();
    let clause_start = before
        .rfind(|c: char| matches!(c, '.' | '!' | '?' | ';' | '\n'))
        .map_or(0, |i| i + 1);
    let fragment = before[clause_start..].trim();
    let first_after = after
        .split(|c: char| !c.is_alphabetic())
        .find(|w| !w.is_empty())
        .unwrap_or_default();

    if fragment.is_empty() || first_after.is_empty() {
        return raw.to_string();
    }

    let fragment_lower = fragment.to_lowercase();
    let first_lower = first_after.to_lowercase();
    // Require the restart to begin with the same word the abandoned clause began with.
    // A loose "any shared word" test would delete real text in cases like
    // "Fui al parque y... y luego volví" (the shared word is only the conjunction).
    let first_fragment = fragment
        .split(|c: char| !c.is_alphabetic())
        .find(|w| !w.is_empty())
        .unwrap_or_default()
        .to_lowercase();
    let restarts_same_clause = !first_fragment.is_empty() && first_fragment == first_lower;
    let is_single_filler = fragment.split_whitespace().count() == 1
        && matches!(
            fragment_lower.as_str(),
            "eh" | "emm" | "mmm" | "este" | "bueno" | "um" | "uh"
        );

    if !restarts_same_clause || is_single_filler {
        return raw.to_string();
    }

    format!("{}{}", &raw[..clause_start], after).trim().to_string()
}

/// Deterministic, zero-latency ES/EN filler stripper used when the local model is unavailable
/// or for very short utterances. Conservative by design so real words are preserved.
pub fn clean_deterministic(raw: &str) -> String {
    static RE_START_FILLER: OnceLock<Regex> = OnceLock::new();
    static RE_MID_FILLER: OnceLock<Regex> = OnceLock::new();
    static RE_COMMA_O_SEA: OnceLock<Regex> = OnceLock::new();
    static RE_O_SEA: OnceLock<Regex> = OnceLock::new();
    static RE_SPACE_PUNCT: OnceLock<Regex> = OnceLock::new();
    static RE_MULTI_COMMA: OnceLock<Regex> = OnceLock::new();
    static RE_MULTI_SPACE: OnceLock<Regex> = OnceLock::new();

    // Leading hesitation fillers ("Eh, hola", "Um, I think", "Este... mañana")
    let re_start = RE_START_FILLER.get_or_init(|| {
        Regex::new(r"(?i)^(?:(?:eh+|emm+|mmm+|um+|uh+|uhm+|er+|este|o\s+sea)[,\.\s…]+)+").unwrap()
    });

    // Mid-sentence explicit hesitation fillers bounded by punctuation or pauses
    let re_mid = RE_MID_FILLER.get_or_init(|| {
        Regex::new(
            r"(?i)(?:,\s*|\.\.\.\s*|…\s*|\s+)(?:eh+|emm+|mmm+|um+|uh+|uhm+)(?:[,\.\s…]+|$)",
        )
        .unwrap()
    });

    // Comma-enclosed "o sea," or "este," preserves a single natural comma
    let re_comma_o_sea = RE_COMMA_O_SEA.get_or_init(|| {
        Regex::new(r"(?i),\s*(?:o\s+sea|este)(?:,\s*|\.\.\.\s*|…\s*)").unwrap()
    });

    // Space-preceded "o sea," or "este," followed by a pause
    let re_o_sea = RE_O_SEA.get_or_init(|| {
        Regex::new(r"(?i)\s+(?:o\s+sea|este)(?:,\s*|\.\.\.\s*|…\s*)").unwrap()
    });

    let re_space_punct =
        RE_SPACE_PUNCT.get_or_init(|| Regex::new(r"\s+([,\.;:!\?])").unwrap());
    let re_multi_comma = RE_MULTI_COMMA.get_or_init(|| Regex::new(r",\s*,+").unwrap());
    let re_multi_space = RE_MULTI_SPACE.get_or_init(|| Regex::new(r"\s{2,}").unwrap());

    let mut out = raw.trim().to_string();
    out = re_start.replace(&out, "").to_string();
    out = re_mid.replace_all(&out, " ").to_string();
    out = re_comma_o_sea.replace_all(&out, ", ").to_string();
    out = re_o_sea.replace_all(&out, " ").to_string();
    out = normalize_pause_ellipses(&out);
    out = collapse_adjacent_duplicates(&out);

    out = re_multi_comma.replace_all(&out, ",").to_string();
    out = re_space_punct.replace_all(&out, "$1").to_string();
    out = normalize_sentence_spacing(&out);
    out = re_multi_space.replace_all(&out, " ").to_string();
    out = out
        .trim_matches(|c: char| c.is_whitespace() || c == ',')
        .to_string();

    if out.is_empty() {
        return polish_punctuation(&normalize_sentence_spacing(raw.trim()));
    }

    polish_punctuation(&capitalize_first(&out))
}

/// Deterministic ES/EN punctuation polisher (< 1 ms, runs on every cleanup path):
/// 1. Cleans punctuation collisions (`?.`, `!.`, `,.`, `.,`, double dots `..`).
/// 2. Balances Spanish `¿...?` and `¡...!`: never leaves an open `¿` closed with `.`,
///    and adds opening `¿`/`¡` on Spanish sentences ending in `?`/`!`.
/// 3. Converts unmistakable interrogative sentences missing `?` into proper `¿...?` / `...?`.
/// 4. Ensures uppercase after sentence-ending `.`, `?`, `!`.
pub fn polish_punctuation(text: &str) -> String {
    static RE_COLLISIONS: OnceLock<Regex> = OnceLock::new();
    static RE_SPACE_BEFORE_PUNCT: OnceLock<Regex> = OnceLock::new();
    static RE_SPACE_AFTER_OPEN: OnceLock<Regex> = OnceLock::new();

    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let re_collisions = RE_COLLISIONS.get_or_init(|| Regex::new(r"([?!])\s*\.+").unwrap());
    let re_space_before =
        RE_SPACE_BEFORE_PUNCT.get_or_init(|| Regex::new(r"\s+([,\.;:!\?])").unwrap());
    let re_space_after_open =
        RE_SPACE_AFTER_OPEN.get_or_init(|| Regex::new(r"([¿¡])\s+").unwrap());

    let mut s = trimmed.replace(",.", ".").replace(".,", ",");
    s = re_collisions.replace_all(&s, "$1").to_string();
    // Replace accidental 2-dot sequences (`..`) with a single period while preserving `...`
    if s.contains("..") && !s.contains("...") {
        while s.contains("..") {
            s = s.replace("..", ".");
        }
    }
    s = re_space_before.replace_all(&s, "$1").to_string();
    s = re_space_after_open.replace_all(&s, "$1").to_string();

    // Process sentence-by-sentence so multi-sentence dictations balance each sentence independently
    let sentences = split_sentences_preserving_terminators(&s);
    let mut rebuilt = Vec::with_capacity(sentences.len());
    for sent in sentences {
        let fixed = polish_single_sentence(sent.trim());
        if !fixed.is_empty() {
            rebuilt.push(fixed);
        }
    }
    rebuilt.join(" ")
}

fn split_sentences_preserving_terminators(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let c = chars[i];
        cur.push(c);
        let is_term = matches!(c, '?' | '!')
            || (c == '.'
                && i + 1 < len
                && chars[i + 1].is_whitespace()
                && !(i > 0 && chars[i - 1].is_ascii_digit()));
        if is_term && (i + 1 >= len || chars[i + 1].is_whitespace()) {
            let trimmed = cur.trim().to_string();
            if !trimmed.is_empty() {
                out.push(trimmed);
            }
            cur.clear();
            while i + 1 < len && chars[i + 1].is_whitespace() {
                i += 1;
            }
        }
        i += 1;
    }
    let tail = cur.trim().to_string();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

fn looks_spanish(sent: &str) -> bool {
    let lower = sent.to_lowercase();
    if lower.contains(['¿', '¡', 'ñ', 'á', 'é', 'í', 'ó', 'ú']) {
        return true;
    }
    const ES_WORDS: &[&str] = &[
        "que", "como", "cuando", "donde", "cual", "quien", "cuanto", "por", "para", "esta",
        "estoy", "estas", "esto", "ese", "esa", "pero", "porque", "hay", "onda", "puedo",
        "podes", "podemos", "tenes", "tienes", "vamos", "hablando", "diciendo", "entender",
        "explico", "entiende", "funciona", "hace", "hacer", "algo", "alguien", "nada", "todo",
        "un", "una", "el", "la", "los", "las", "del", "al", "si", "no", "mas", "muy",
    ];
    let mut hits = 0usize;
    for w in lower.split(|c: char| !c.is_alphabetic()) {
        if ES_WORDS.contains(&w) {
            hits += 1;
            if hits >= 2 {
                return true;
            }
        }
    }
    false
}

fn polish_single_sentence(sent: &str) -> String {
    if sent.is_empty() {
        return String::new();
    }
    let mut s = sent.to_string();

    // 1. Opened with `¿` but missing `?` (e.g. "¿Qué onda, va a entender... diciendo.")
    if s.contains('¿') && !s.contains('?') {
        if s.ends_with('.') {
            s.pop();
        }
        s.push('?');
    }

    // 2. Opened with `¡` but missing `!`
    if s.contains('¡') && !s.contains('!') {
        if s.ends_with('.') {
            s.pop();
        }
        s.push('!');
    }

    // 3. Ends with `?` in Spanish without opening `¿`
    if s.ends_with('?') && !s.contains('¿') && looks_spanish(&s) {
        s = insert_opening_mark(&s, '¿');
    }

    // 4. Ends with `!` in Spanish without opening `¡`
    if s.ends_with('!') && !s.contains('¡') && looks_spanish(&s) {
        s = insert_opening_mark(&s, '¡');
    }

    // 5. Unmistakable interrogative opener missing `?` altogether (e.g. "Qué es un MCP.")
    if !s.contains('?') && !s.contains('!') {
        let lower = s.trim_start_matches(['¿', '¡', '"', '«', ' ']).to_lowercase();
        const ES_Q_STARTS: &[&str] = &[
            "qué onda",
            "que onda",
            "qué es ",
            "que es ",
            "qué pasa",
            "que pasa",
            "qué tal",
            "que tal",
            "cuál es ",
            "cual es ",
            "cuáles son ",
            "cuales son ",
            "cómo ",
            "dónde ",
            "cuándo ",
            "por qué ",
            "quién ",
            "cuánto ",
            "cuántos ",
            "cuántas ",
            "me explico",
            "se entiende",
        ];
        const EN_Q_STARTS: &[&str] = &[
            "what is ",
            "what's ",
            "what are ",
            "how do ",
            "how does ",
            "how can ",
            "why is ",
            "why do ",
            "why does ",
            "where is ",
            "where are ",
            "when is ",
            "who is ",
            "can you ",
            "could you ",
        ];
        if ES_Q_STARTS.iter().any(|p| lower.starts_with(p)) {
            if s.ends_with('.') {
                s.pop();
            }
            s.push('?');
            if !s.contains('¿') {
                s = insert_opening_mark(&s, '¿');
            }
        } else if EN_Q_STARTS.iter().any(|p| lower.starts_with(p)) {
            if s.ends_with('.') {
                s.pop();
            }
            s.push('?');
        }
    }

    capitalize_sentence_start(&s)
}

/// Inserts `¿` or `¡` either at the very start of the sentence or right after a short
/// vocative/introductory comma (`"Che, cómo anda?"` -> `"Che, ¿cómo anda?"`).
fn insert_opening_mark(sent: &str, mark: char) -> String {
    if let Some(comma_idx) = sent.find(',') {
        let before = sent[..comma_idx].trim();
        let after = sent[comma_idx + 1..].trim_start();
        let before_words = before.split_whitespace().count();
        let after_lower = after.to_lowercase();
        let after_starts_q = [
            "qué", "que ", "cómo", "como ", "cuál", "cual ", "dónde", "donde ", "cuándo",
            "cuando ", "por qué", "quién", "quien ", "cuánto", "va a ", "puede", "podés",
            "podes", "tenés", "tienes", "sabés", "sabes",
        ]
        .iter()
        .any(|p| after_lower.starts_with(p));
        if before_words <= 2 && after_starts_q && !after.is_empty() {
            return format!("{before}, {mark}{after}");
        }
    }
    format!("{mark}{sent}")
}

fn capitalize_sentence_start(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) if matches!(first, '¿' | '¡') => {
            let rest = chars.as_str();
            format!("{first}{}", capitalize_first(rest))
        }
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

fn collapse_adjacent_duplicates(text: &str) -> String {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.len() < 2 {
        return text.to_string();
    }

    let is_plain_word = |tok: &str| !tok.is_empty() && tok.chars().all(|c| c.is_alphabetic());
    let norm = |tok: &str| {
        tok.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };

    // Pass 1: single-word adjacent stutter collapse ("el el" -> "el")
    let mut single: Vec<&str> = Vec::with_capacity(tokens.len());
    let mut prev_norm = String::new();
    for &token in &tokens {
        let n = norm(token);
        if !n.is_empty() && n == prev_norm && is_plain_word(token) {
            continue;
        }
        prev_norm = n;
        single.push(token);
    }

    // Pass 2: immediate 2-word and 3-word phrase stutter collapse
    // (e.g. "que yo que yo" -> "que yo", "para ver para ver" -> "para ver")
    let mut out: Vec<&str> = Vec::with_capacity(single.len());
    let mut i = 0;
    while i < single.len() {
        let mut skipped = false;
        for span in [3usize, 2usize] {
            if out.len() >= span && i + span <= single.len() {
                let prev_slice = &out[out.len() - span..];
                let next_slice = &single[i..i + span];
                let all_alpha = prev_slice.iter().all(|t| is_plain_word(t))
                    && next_slice.iter().all(|t| is_plain_word(t));
                if all_alpha
                    && prev_slice
                        .iter()
                        .zip(next_slice.iter())
                        .all(|(a, b)| norm(a) == norm(b))
                {
                    i += span;
                    skipped = true;
                    break;
                }
            }
        }
        if !skipped {
            out.push(single[i]);
            i += 1;
        }
    }

    out.join(" ")
}

/// Returns true when a short utterance is already clean enough that running the local
/// GGUF model adds ~200–600 ms latency with no meaningful quality gain.
pub fn should_bypass_local_llm(preprocessed: &str, deterministic: &str) -> bool {
    let words: Vec<&str> = preprocessed.split_whitespace().collect();
    if words.len() > 6 {
        return false;
    }
    // If deterministic cleanup removed words (fillers/stutters), let the LLM polish punctuation
    if deterministic.split_whitespace().count() != words.len() {
        return false;
    }
    if preprocessed.contains("...") || preprocessed.contains('…') {
        return false;
    }
    let lower = preprocessed.to_lowercase();
    // Short interrogatives in ES/EN should go through the LLM so they get proper
    // `¿...?`, accents (`qué`, `cuál`), and acronym casing (`MCP`, `API`).
    let interrogative_starts = [
        "que ",
        "qué ",
        "cual ",
        "cuál ",
        "cuales ",
        "cuáles ",
        "cuanto ",
        "cuánto ",
        "cuanta ",
        "cuánta ",
        "cuantos ",
        "cuántos ",
        "what ",
        "why ",
        "how ",
        "where ",
        "when ",
        "who ",
        "which ",
    ];
    if interrogative_starts.iter().any(|p| lower.starts_with(p)) {
        return false;
    }

    let needs_llm_cue = [
        "eh",
        "emm",
        "mmm",
        "este",
        "o sea",
        "bueno",
        "um",
        "uh",
        "uhm",
        "mejor",
        "digo",
        "perdón",
        "perdon",
        "esperá",
        "espera",
        "actually",
        "wait",
        "sorry",
        "no,",
        "cómo",
        "como ",
        "cuándo",
        "cuando ",
        "dónde",
        "donde ",
        "por qué",
        "por que",
        "quién",
        "quien ",
    ];
    if needs_llm_cue.iter().any(|cue| {
        if cue.contains(' ') || cue.ends_with(',') {
            lower.contains(cue)
        } else {
            words.iter().any(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
                    == *cue
            })
        }
    }) {
        return false;
    }
    true
}

/// Adjusts leading capitalization and trailing punctuation to match the live macOS cursor
/// context (`AXUIElement`) and focused app type (terminal/IDE vs prose).
pub fn apply_cursor_context_formatting(
    cleaned: &str,
    raw: &str,
    cursor_preceding_text: &str,
    is_code_app: bool,
    custom_words: &[String],
) -> String {
    let mut out = cleaned.trim().to_string();
    if out.is_empty() {
        return out;
    }

    // 1. Mid-sentence continuation: if the text immediately before the cursor does NOT end
    //    a sentence (e.g. "...y ", "revisar, ", "en "), avoid forcing an uppercase initial
    //    on ordinary words while preserving acronyms ("PR", "API"), English "I", and glossary terms.
    let preceding_trimmed = cursor_preceding_text.trim_end();
    if let Some(last_ch) = preceding_trimmed.chars().last() {
        let ends_sentence = matches!(last_ch, '.' | '!' | '?' | '\n' | '\r');
        if !ends_sentence {
            let first_word = out
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
            let is_acronym = first_word.chars().filter(|c| c.is_alphabetic()).count() >= 2
                && first_word
                    .chars()
                    .filter(|c| c.is_alphabetic())
                    .all(|c| c.is_uppercase());
            let is_english_i = first_word == "I" || first_word.starts_with("I'");
            let in_custom_glossary = custom_words
                .iter()
                .any(|w| w.trim() == first_word && w.trim().chars().next().is_some_and(|c| c.is_uppercase()));

            if !is_acronym && !is_english_i && !in_custom_glossary {
                out = lowercase_first(&out);
            }
        }
    }

    // 2. Code / terminal apps: for short single-clause utterances where the raw transcript
    //    had no period, avoid appending an artificial trailing period that breaks commands/searches.
    if is_code_app {
        let raw_trimmed = raw.trim();
        let word_count = out.split_whitespace().count();
        let raw_has_period = raw_trimmed.ends_with('.');
        let has_internal_sentence = out
            .trim_end_matches('.')
            .chars()
            .any(|c| matches!(c, '.' | '!' | '?'));
        if word_count <= 6 && !raw_has_period && !has_internal_sentence && out.ends_with('.') {
            out.pop();
        }
    }

    out
}

fn lowercase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
    }
}

/// Resolves Whisper pause-induced ellipses (`...` / `…`) so thinking silences do not
/// scatter ellipses or chop sentences in half:
/// - Mid-sentence after a connector/preposition (`así que... Ahora`, `cómo... Si`):
///   joins smoothly with space/comma and un-capitalizes artificial sentence-start casing.
/// - Mid-sentence between two complete thoughts (`Terminé... Mañana vemos`):
///   converts to a clean period (`. `) or comma (`, `) based on continuation casing.
/// - Trailing ellipsis (`habría que ver...`, `estaba pensando y...`):
///   trims a dangling trailing connector if present and closes cleanly with `.`.
pub fn normalize_pause_ellipses(text: &str) -> String {
    if !text.contains("...") && !text.contains('…') {
        return text.to_string();
    }

    let mut current = text.replace('…', "...");
    // Collapse 4+ dots into 3 dots so we handle them uniformly
    while current.contains("....") {
        current = current.replace("....", "...");
    }

    // Iterate left-to-right replacing each "..." occurrence cleanly
    let mut safety = 0;
    while let Some(idx) = current.find("...") {
        safety += 1;
        if safety > 24 {
            break;
        }
        let before = current[..idx].trim_end();
        let after = current[idx + 3..].trim_start();

        if before.is_empty() {
            current = after.to_string();
            continue;
        }

        if after.is_empty() {
            // Trailing pause ellipsis: drop a dangling trailing connector if there is real content before it
            let cleaned_before = trim_dangling_trailing_connector(before);
            let ends_punct = cleaned_before
                .chars()
                .last()
                .is_some_and(|c| matches!(c, '.' | '!' | '?'));
            current = if ends_punct {
                cleaned_before
            } else {
                format!("{cleaned_before}.")
            };
            continue;
        }

        // Mid-sentence pause ellipsis
        let last_word = last_alpha_word(before).to_lowercase();
        let last_two = last_two_alpha_words(before);

        let is_comma_connector = matches!(
            last_two.as_str(),
            "así que" | "asi que" | "o sea" | "es decir" | "por eso"
        ) || matches!(
            last_word.as_str(),
            "entonces" | "bueno" | "pero" | "pues" | "so" | "well" | "however"
        );

        let is_glue_connector = matches!(
            last_word.as_str(),
            "que"
                | "porque"
                | "como"
                | "cómo"
                | "cuando"
                | "cuándo"
                | "donde"
                | "dónde"
                | "si"
                | "y"
                | "o"
                | "a"
                | "de"
                | "en"
                | "con"
                | "por"
                | "para"
                | "del"
                | "al"
                | "el"
                | "la"
                | "los"
                | "las"
                | "un"
                | "una"
                | "that"
                | "because"
                | "and"
                | "or"
                | "but"
                | "if"
                | "when"
                | "for"
                | "with"
                | "to"
                | "of"
                | "in"
                | "the"
        );

        if is_comma_connector || is_glue_connector {
            let after_fixed = maybe_lowercase_after_pause(after);
            let sep = if is_comma_connector && !before.ends_with(',') {
                ", "
            } else {
                " "
            };
            current = format!("{before}{sep}{after_fixed}");
        } else {
            let after_starts_upper = after
                .chars()
                .next()
                .is_some_and(|c| c.is_uppercase() || matches!(c, '¡' | '¿'));
            let sep = if after_starts_upper {
                if before.ends_with(['.', '!', '?']) {
                    " "
                } else {
                    ". "
                }
            } else if before.ends_with(',') {
                " "
            } else {
                ", "
            };
            current = format!("{before}{sep}{after}");
        }
    }

    current
}

fn last_alpha_word(s: &str) -> &str {
    s.split_whitespace()
        .last()
        .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()))
        .unwrap_or("")
}

fn last_two_alpha_words(s: &str) -> String {
    let words: Vec<String> = s
        .split_whitespace()
        .rev()
        .take(2)
        .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase())
        .collect();
    if words.len() == 2 {
        format!("{} {}", words[1], words[0])
    } else {
        String::new()
    }
}

fn maybe_lowercase_after_pause(after: &str) -> String {
    let first_word = after
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
    let is_acronym = first_word.chars().filter(|c| c.is_alphabetic()).count() >= 2
        && first_word
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(|c| c.is_uppercase());
    let is_english_i = first_word == "I" || first_word.starts_with("I'");
    if is_acronym || is_english_i {
        after.to_string()
    } else {
        lowercase_first(after)
    }
}

fn trim_dangling_trailing_connector(before: &str) -> String {
    let words: Vec<&str> = before.split_whitespace().collect();
    if words.len() < 4 {
        return before.trim_end_matches([',', ';', ':']).to_string();
    }
    let last_two = last_two_alpha_words(before);
    if matches!(last_two.as_str(), "así que" | "asi que" | "o sea") && words.len() >= 5 {
        return words[..words.len() - 2]
            .join(" ")
            .trim_end_matches([',', ';', ':'])
            .to_string();
    }
    let last = last_alpha_word(before).to_lowercase();
    if matches!(
        last.as_str(),
        "y" | "o" | "pero" | "con" | "de" | "para" | "que" | "porque" | "entonces" | "and" | "but" | "or" | "so" | "with"
    ) {
        return words[..words.len() - 1]
            .join(" ")
            .trim_end_matches([',', ';', ':'])
            .to_string();
    }
    before.trim_end_matches([',', ';', ':']).to_string()
}

/// Strips residual leading hesitation fillers (e.g. `"Este... nos vemos"` -> `"Nos vemos"`)
/// that small local LLMs occasionally leave untouched at the very start of a cleaned reply.
fn strip_leading_hesitation(s: &str) -> String {
    static RE_LEAD_HESITATION: OnceLock<Regex> = OnceLock::new();
    let re = RE_LEAD_HESITATION.get_or_init(|| {
        Regex::new(r"(?i)^(?:(?:eh+|emm+|mmm+|um+|uh+|uhm+|er+|este|o\s+sea)[,\.\s…]+)+").unwrap()
    });
    let stripped = re.replace(s.trim(), "");
    let trimmed = stripped.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
    if trimmed.is_empty() {
        s.trim().to_string()
    } else {
        capitalize_first(trimmed)
    }
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// Guards against LLM hallucination, chatty prefixes, or answering questions.
/// Returns `Ok(())` when the cleaned text stays faithful to the raw dictation.
pub fn validate_against_drift(raw: &str, cleaned: &str) -> Result<(), String> {
    let cleaned_trimmed = cleaned.trim();
    if cleaned_trimmed.is_empty() {
        return Err("salida vacía".to_string());
    }

    let lower = cleaned_trimmed.to_lowercase();
    let forbidden_prefixes = [
        "claro,",
        "claro:",
        "aquí tienes",
        "aqui tienes",
        "por supuesto",
        "como modelo",
        "sure,",
        "here is",
        "here's the cleaned",
        "cleaned transcript:",
        "transcript:",
        "i cannot",
        "no puedo",
    ];
    if forbidden_prefixes.iter().any(|p| lower.starts_with(p)) {
        return Err("prefijo conversacional del LLM".to_string());
    }

    let raw_len = raw.chars().count().max(1) as f32;
    let clean_len = cleaned_trimmed.chars().count() as f32;
    let ratio = clean_len / raw_len;

    // Cleanup should rarely expand text significantly (punctuation adds a few chars)
    if ratio > 1.32 && (clean_len - raw_len) > 18.0 {
        return Err(format!("texto expandido ({ratio:.2}x)"));
    }

    let raw_lower = raw.to_lowercase();
    let has_self_correction_cue = [
        "mejor",
        "perdón",
        "perdon",
        "digo",
        "esperá",
        "espera",
        "actually",
        "sorry",
        "wait",
        "...",
        "…",
    ]
    .iter()
    .any(|c| raw_lower.contains(c));

    // Strict anti-chopping guard: small LLMs must NEVER drop real words or summarize.
    let min_ratio = if has_self_correction_cue { 0.42 } else { 0.65 };
    if ratio < min_ratio && raw.split_whitespace().count() > 5 {
        return Err(format!("demasiado contenido eliminado ({ratio:.2}x)"));
    }

    // Token fidelity: check BOTH precision (no invented words) AND recall (no chopped words)
    let raw_tokens = normalized_content_tokens(raw);
    let clean_tokens = normalized_content_tokens(cleaned_trimmed);

    if !clean_tokens.is_empty() && !raw_tokens.is_empty() {
        let matched_out = clean_tokens
            .iter()
            .filter(|t| raw_tokens.contains(*t) || fuzzy_prefix_match(t, &raw_tokens))
            .count();
        let precision = matched_out as f32 / clean_tokens.len() as f32;
        if precision < 0.60 {
            return Err(format!(
                "baja fidelidad léxica ({:.0}% coincidencia)",
                precision * 100.0
            ));
        }

        // Recall over non-filler content words: blocks models from silently cutting clauses
        let raw_non_filler: Vec<&String> = raw_tokens
            .iter()
            .filter(|t| !is_pure_filler_token(t))
            .collect();
        if raw_non_filler.len() >= 4 {
            let preserved = raw_non_filler
                .iter()
                .filter(|t| clean_tokens.contains((*t).as_str()) || fuzzy_prefix_match(t, &clean_tokens))
                .count();
            let recall = preserved as f32 / raw_non_filler.len() as f32;
            let min_recall = if has_self_correction_cue { 0.50 } else { 0.78 };
            if recall < min_recall {
                return Err(format!(
                    "el modelo recortó palabras ({:.0}% preservadas)",
                    recall * 100.0
                ));
            }
        }
    }

    // Numeric invariance: cleanup may drop an abandoned number during self-correction
    // ("a las 2, mejor a las 3" -> "a las 3") and may format spoken time/version pairs
    // ("15 y 30" -> "15:30"), but must NEVER invent or mutate digits ("15:30" -> "15:45",
    // "v1.2" -> "v2.0").
    let raw_nums = extract_numeric_tokens(raw);
    let clean_nums = extract_numeric_tokens(cleaned_trimmed);
    if !clean_nums.is_empty() {
        let raw_parts: HashSet<&str> = raw_nums
            .iter()
            .flat_map(|r| std::iter::once(r.as_str()).chain(r.split([':', '.', ','])))
            .collect();
        for num in &clean_nums {
            let exact = raw_parts.contains(num.as_str());
            let all_parts_present = num.split([':', '.', ',']).all(|part| raw_parts.contains(part));
            if !exact && !all_parts_present {
                return Err(format!("número alterado o inventado ({num})"));
            }
        }
    }

    Ok(())
}

/// Extracts complete numeric/version/time literals such as `"1.2"`, `"15:30"`, `"488"`.
fn extract_numeric_tokens(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let mut tok = String::new();
            while i < chars.len() {
                let c = chars[i];
                if c.is_ascii_digit() {
                    tok.push(c);
                    i += 1;
                } else if matches!(c, '.' | ':' | ',')
                    && i + 1 < chars.len()
                    && chars[i + 1].is_ascii_digit()
                {
                    tok.push(c);
                    i += 1;
                } else {
                    break;
                }
            }
            tokens.push(tok);
        } else {
            i += 1;
        }
    }
    tokens
}

fn is_pure_filler_token(tok: &str) -> bool {
    matches!(
        tok,
        "eh" | "ehh" | "em" | "emm" | "mm" | "mmm" | "um" | "uh" | "uhm" | "er" | "este" | "sea" | "bueno"
    )
}

fn normalized_content_tokens(s: &str) -> HashSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .map(strip_diacritics_lower)
        .filter(|w| w.len() >= 2)
        .collect()
}

fn fuzzy_prefix_match(token: &str, raw_set: &HashSet<String>) -> bool {
    if token.len() < 4 {
        return false;
    }
    let prefix = &token[..4];
    raw_set.iter().any(|r| r.starts_with(prefix))
}

fn strip_diacritics_lower(word: &str) -> String {
    word.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learned_replacements_are_word_bounded_and_glossary_is_opt_in() {
        let pairs = vec![LearnedReplacement {
            from: "arnés".to_string(),
            to: "Orca".to_string(),
        }];
        assert_eq!(
            apply_learned_replacements("eh, ArNés y otro arnés", &pairs),
            "eh, Orca y otro Orca"
        );
        assert_eq!(apply_learned_replacements("arnésido", &pairs), "arnésido");
        let qam = vec![LearnedReplacement {
            from: "qam".to_string(),
            to: "Qwen".to_string(),
        }];
        assert_eq!(
            apply_learned_replacements("dije QAM, no qamido", &qam),
            "dije Qwen, no qamido"
        );
        assert_eq!(with_glossary("base", &[]), "base");
        assert!(with_glossary("base", &["dicta".to_string()]).contains("dicta"));
        assert!(system_prompt(CleanupIntensity::Medium).contains("SOLO español o inglés"));
        assert!(system_prompt(CleanupIntensity::Light).contains("SOLO español o inglés"));
    }

    #[test]
    fn strips_abandoned_clause_after_ellipsis() {
        assert_eq!(
            strip_abandoned_false_start("con los modelos que... con un modelo bueno"),
            "con un modelo bueno"
        );
        assert_eq!(
            strip_abandoned_false_start("de los modelos que… de un modelo bueno, no sé cuál"),
            "de un modelo bueno, no sé cuál"
        );
        assert_eq!(
            strip_abandoned_false_start("Bueno...vamos a probarlo"),
            "Bueno...vamos a probarlo"
        );
        assert_eq!(
            strip_abandoned_false_start("eh, este... mañana"),
            "eh, este... mañana"
        );
        // A shared "y" is not enough: this is real content, not a restart.
        assert_eq!(
            strip_abandoned_false_start("Fui al parque y... y luego volví"),
            "Fui al parque y... y luego volví"
        );
        assert_eq!(
            strip_abandoned_false_start("Compré manzanas y... y peras"),
            "Compré manzanas y... y peras"
        );
    }

    #[test]
    fn deterministic_strips_spanish_and_english_fillers() {
        let input = "eh, este... hola, o sea, necesito enviar el el reporte mañana";
        let out = clean_deterministic(input);
        assert_eq!(out, "Hola, necesito enviar el reporte mañana");

        let en = "um, uh, I think we should ship this today";
        assert_eq!(
            clean_deterministic(en),
            "I think we should ship this today"
        );
    }

    #[test]
    fn deterministic_preserves_meaningful_este() {
        let input = "Necesito revisar este documento hoy";
        assert_eq!(
            clean_deterministic(input),
            "Necesito revisar este documento hoy"
        );
    }

    #[test]
    fn normalizes_missing_space_after_sentence_punctuation() {
        assert_eq!(
            clean_deterministic("parecido a lumus control.Además hay una píldora"),
            "Parecido a lumus control. Además hay una píldora"
        );
        assert_eq!(
            normalize_sentence_spacing("control.además funciona bien!Vamos?Sí"),
            "control. además funciona bien! Vamos? Sí"
        );
        assert_eq!(
            normalize_sentence_spacing("Terminé.¿Seguimos?¡Genial!"),
            "Terminé. ¿Seguimos? ¡Genial!"
        );
        assert_eq!(
            normalize_sentence_spacing("Bueno...vamos a probarlo"),
            "Bueno... vamos a probarlo"
        );
    }

    #[test]
    fn sentence_spacing_preserves_urls_versions_decimals_and_domains() {
        let input = "Abre https://dotfn.dev/App, revisa dotfn.dev, tauri.conf.json, dicta.app, v1.2, 3.14 y U.S.A. hoy.";
        assert_eq!(normalize_sentence_spacing(input), input);

        let email = "Escríbeme a nico@dotfn.dev o entra a www.dotfn.dev ahora.";
        assert_eq!(normalize_sentence_spacing(email), email);
    }

    #[test]
    fn sentence_spacing_splits_ascii_words_after_period_comma_and_colon() {
        assert_eq!(normalize_sentence_spacing("hola,mundo"), "hola, mundo");
        assert_eq!(normalize_sentence_spacing("listo.vamos"), "listo. vamos");
        assert_eq!(normalize_sentence_spacing("Atención:mirá esto"), "Atención: mirá esto");
    }

    #[test]
    fn sentence_spacing_keeps_numbers_domains_and_file_names() {
        assert_eq!(
            normalize_sentence_spacing("Son las 10:30, y eso es 1,000, no 3,14"),
            "Son las 10:30, y eso es 1,000, no 3,14"
        );
        assert_eq!(normalize_sentence_spacing("dotfn.dev"), "dotfn.dev");
        assert_eq!(normalize_sentence_spacing("tauri.conf.json"), "tauri.conf.json");
    }

    #[test]
    fn drift_guard_allows_self_correction_and_filler_cleanup() {
        let raw = "eh, nos vemos mañana a las dos, mejor a las tres en la oficina";
        let cleaned = "Nos vemos mañana a las tres en la oficina.";
        assert!(validate_against_drift(raw, cleaned).is_ok());
    }

    #[test]
    fn drift_guard_rejects_question_answering() {
        let raw = "Cuál es la capital de Francia";
        let hallucinated =
            "La capital de Francia es París, una ciudad europea famosa por la Torre Eiffel.";
        assert!(validate_against_drift(raw, hallucinated).is_err());
    }

    #[test]
    fn drift_guard_rejects_chatty_prefix() {
        let raw = "hola mundo";
        let chatty = "Claro, aquí tienes el texto corregido: Hola mundo.";
        assert!(validate_against_drift(raw, chatty).is_err());
    }

    #[test]
    fn drift_guard_enforces_numeric_invariance_while_allowing_self_correction() {
        // Self-correction dropping an earlier number stays valid
        assert!(validate_against_drift(
            "nos vemos a las 2, mejor a las 3 en la oficina",
            "Nos vemos a las 3 en la oficina."
        )
        .is_ok());

        // Formatting spoken hours ("15 y 30" -> "15:30") preserves exact components
        assert!(validate_against_drift(
            "nos vemos a las 15 y 30 en la oficina",
            "Nos vemos a las 15:30 en la oficina."
        )
        .is_ok());

        // Mutating or inventing a digit is rejected immediately
        assert!(validate_against_drift(
            "revisa el release v1.2 a las 15:30",
            "Revisa el release v2.0 a las 15:30."
        )
        .is_err());
        assert!(validate_against_drift(
            "la reunión es a las 15:30",
            "La reunión es a las 15:45."
        )
        .is_err());
    }

    #[test]
    fn collapses_bigram_and_trigram_spoken_stutters() {
        assert_eq!(
            clean_deterministic("creo que yo que yo lo subí ayer"),
            "Creo que yo lo subí ayer"
        );
        assert_eq!(
            clean_deterministic("vamos a ver vamos a ver cómo queda"),
            "Vamos a ver cómo queda"
        );
    }

    #[test]
    fn smart_bypass_skips_clean_short_phrases_but_keeps_fillers_and_corrections() {
        let clean = "Abrir la terminal ahora";
        assert!(should_bypass_local_llm(clean, &clean_deterministic(clean)));

        let with_correction = "Nos vemos a las dos, mejor a las tres";
        assert!(!should_bypass_local_llm(
            with_correction,
            &clean_deterministic(with_correction)
        ));

        let with_filler = "eh, necesito abrir la terminal";
        assert!(!should_bypass_local_llm(
            with_filler,
            &clean_deterministic(with_filler)
        ));
    }

    #[test]
    fn cursor_context_formatting_handles_mid_sentence_and_code_apps() {
        // Mid-sentence continuation lowercases ordinary leading word
        assert_eq!(
            apply_cursor_context_formatting(
                "Creo que funciona bien.",
                "creo que funciona bien",
                "Estuve probando dicta y ",
                false,
                &[],
            ),
            "creo que funciona bien."
        );
        // Preserves acronyms and custom capitalized glossary words mid-sentence
        assert_eq!(
            apply_cursor_context_formatting(
                "PR listo para mergear.",
                "PR listo para mergear",
                "Dejé el ",
                false,
                &[],
            ),
            "PR listo para mergear."
        );
        assert_eq!(
            apply_cursor_context_formatting(
                "Tauri compila rápido.",
                "Tauri compila rápido",
                "Con ",
                false,
                &["Tauri".to_string()],
            ),
            "Tauri compila rápido."
        );
        // After sentence period, keeps uppercase
        assert_eq!(
            apply_cursor_context_formatting(
                "Además funciona local.",
                "además funciona local",
                "Todo corre en Metal. ",
                false,
                &[],
            ),
            "Además funciona local."
        );
        // In terminal/code apps, strips artificial trailing period on short command fragments
        assert_eq!(
            apply_cursor_context_formatting(
                "Cargo test pipeline.",
                "cargo test pipeline",
                "",
                true,
                &[],
            ),
            "Cargo test pipeline"
        );
    }

    #[test]
    fn normalizes_pause_ellipses_without_chopping_real_speech() {
        // Mid-sentence pause after connector joins cleanly & un-capitalizes Whisper's artificial cap
        assert_eq!(
            normalize_pause_ellipses("así que... Ahora podés ver cómo... Si funciona bien."),
            "así que, ahora podés ver cómo si funciona bien."
        );
        // Pause between two complete thoughts becomes a clean period
        assert_eq!(
            normalize_pause_ellipses("Terminé el reporte... Mañana revisamos el resto."),
            "Terminé el reporte. Mañana revisamos el resto."
        );
        // Trailing pause ellipsis closes cleanly with a normal period (dropping dangling connector)
        assert_eq!(
            normalize_pause_ellipses("Estaba probando el dictado y..."),
            "Estaba probando el dictado."
        );
        assert_eq!(
            normalize_pause_ellipses("Habría que verlo bien..."),
            "Habría que verlo bien."
        );
    }

    #[test]
    fn smart_bypass_routes_short_interrogatives_to_llm() {
        assert!(!should_bypass_local_llm("que es un mcp", "Que es un mcp"));
        assert!(!should_bypass_local_llm("cual es el link", "Cual es el link"));
        assert!(!should_bypass_local_llm("what is an mcp", "What is an mcp"));
        assert!(should_bypass_local_llm(
            "listo nos vemos mañana",
            "Listo nos vemos mañana"
        ));
    }

    #[test]
    fn polish_punctuation_balances_spanish_questions_and_fixes_collisions() {
        // Real user dictation: opened `¿` and closed with `.` -> must close with `?`
        assert_eq!(
            polish_punctuation(
                "¿Qué onda, va a entender si hay alguien más que está hablando o no va a entender lo que estoy diciendo."
            ),
            "¿Qué onda, va a entender si hay alguien más que está hablando o no va a entender lo que estoy diciendo?"
        );
        // Missing opening `¿` on Spanish question
        assert_eq!(polish_punctuation("Qué es un MCP?"), "¿Qué es un MCP?");
        assert_eq!(
            polish_punctuation("Che, cómo anda esto?"),
            "Che, ¿cómo anda esto?"
        );
        // Unmistakable Spanish question missing both marks
        assert_eq!(polish_punctuation("qué es un mcp."), "¿Qué es un mcp?");
        // Punctuation collision `?.` -> `?`
        assert_eq!(polish_punctuation("¿Funciona bien?."), "¿Funciona bien?");
        // English question without `?`
        assert_eq!(
            polish_punctuation("what is an mcp."),
            "What is an mcp?"
        );
    }

    #[test]
    fn drift_guard_blocks_llm_from_chopping_real_words() {
        let raw = "Necesito que revises el reporte de ventas de esta semana y me avises antes del viernes si falta algo.";
        // Model silently dropped half the sentence even though every remaining word came from raw
        let chopped = "Necesito que revises el reporte de ventas.";
        assert!(
            validate_against_drift(raw, chopped).is_err(),
            "must reject chopped sentence"
        );
        // Faithful cleanup passes cleanly
        let faithful = "Necesito que revises el reporte de ventas de esta semana y me avises antes del viernes si falta algo.";
        assert!(validate_against_drift(raw, faithful).is_ok());
    }
}
