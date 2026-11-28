use crate::config::ResolvedUiLanguage;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelSpec {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub url: String,
    pub size_mb: u64,
    pub summary: String,
    pub recommended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatus {
    pub spec: ModelSpec,
    pub installed: bool,
    pub local_path: String,
    pub actual_size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgressEvent {
    pub model_id: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: f32,
    pub status: String, // "downloading" | "completed" | "cancelled" | "error"
    pub message: Option<String>,
}

pub fn catalog() -> Vec<ModelSpec> {
    vec![
        ModelSpec {
            id: "base".to_string(),
            name: "Whisper Base (Multilingüe)".to_string(),
            filename: "ggml-base.bin".to_string(),
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin".to_string(),
            size_mb: 148,
            summary: "Ultraligero y muy rápido en Metal. Ideal para probar o equipos con poca RAM.".to_string(),
            recommended: false,
        },
        ModelSpec {
            id: "small".to_string(),
            name: "Whisper Small (Multilingüe)".to_string(),
            filename: "ggml-small.bin".to_string(),
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin".to_string(),
            size_mb: 488,
            summary: "Mejor equilibrio velocidad/precisión en español e inglés para dictado diario.".to_string(),
            recommended: true,
        },
        ModelSpec {
            id: "large-v3-turbo-q5_0".to_string(),
            name: "Whisper Large v3 Turbo Q5 (Multilingüe)".to_string(),
            filename: "ggml-large-v3-turbo-q5_0.bin".to_string(),
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin".to_string(),
            size_mb: 574,
            summary: "Máxima fidelidad en acentos, nombres propios y cambio ES/EN en Apple Silicon.".to_string(),
            recommended: false,
        },
    ]
}

pub fn find_spec(model_id: &str) -> Option<ModelSpec> {
    catalog().into_iter().find(|m| m.id == model_id)
}

pub fn model_file_path(models_dir: &Path, model_id: &str) -> PathBuf {
    let filename = find_spec(model_id)
        .map(|s| s.filename)
        .unwrap_or_else(|| format!("ggml-{model_id}.bin"));
    models_dir.join(filename)
}

pub fn list_models_status(models_dir: &Path) -> Vec<ModelStatus> {
    catalog()
        .into_iter()
        .map(|spec| {
            let path = models_dir.join(&spec.filename);
            let meta = fs::metadata(&path).ok();
            let installed = meta.as_ref().map(|m| m.len() > 1_000_000).unwrap_or(false);
            ModelStatus {
                spec,
                installed,
                local_path: path.to_string_lossy().to_string(),
                actual_size_bytes: meta.map(|m| m.len()),
            }
        })
        .collect()
}

pub const DOWNLOAD_CANCELLED_ERR: &str = "DOWNLOAD_CANCELLED";

pub async fn download_model(
    app: AppHandle,
    models_dir: PathBuf,
    model_id: String,
    cancel_flag: Arc<AtomicBool>,
    lang: ResolvedUiLanguage,
) -> Result<PathBuf, String> {
    let spec = find_spec(&model_id).ok_or_else(|| match lang {
        ResolvedUiLanguage::En => format!("Unknown model: {model_id}"),
        ResolvedUiLanguage::Es => format!("Modelo desconocido: {model_id}"),
    })?;

    fs::create_dir_all(&models_dir).map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not create models directory: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo crear la carpeta de modelos: {e}"),
    })?;

    let final_path = models_dir.join(&spec.filename);
    let part_path = models_dir.join(format!("{}.part", spec.filename));

    let client = reqwest::Client::builder()
        .user_agent("dicta/0.1 (macOS Apple Silicon)")
        .build()
        .map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Failed to initialize HTTP client: {e}"),
            ResolvedUiLanguage::Es => format!("Error iniciando cliente HTTP: {e}"),
        })?;

    let response = client
        .get(&spec.url)
        .send()
        .await
        .map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Could not connect to download {}: {e}", spec.name),
            ResolvedUiLanguage::Es => {
                format!("No se pudo conectar para descargar {}: {e}", spec.name)
            }
        })?;

    if !response.status().is_success() {
        return Err(match lang {
            ResolvedUiLanguage::En => {
                format!("HTTP {} while downloading {}", response.status(), spec.name)
            }
            ResolvedUiLanguage::Es => format!(
                "Error HTTP {} al descargar {}",
                response.status(),
                spec.name
            ),
        });
    }

    let total_bytes = response
        .content_length()
        .unwrap_or(spec.size_mb * 1024 * 1024);

    let mut file = fs::File::create(&part_path).map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not create temporary file: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo crear archivo temporal: {e}"),
    })?;

    let mut stream = response.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_emitted_pct: i32 = -1;

    while let Some(chunk_res) = stream.next().await {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = fs::remove_file(&part_path);
            let _ = app.emit(
                "model-download-progress",
                DownloadProgressEvent {
                    model_id: model_id.clone(),
                    downloaded_bytes: downloaded,
                    total_bytes,
                    percent: 0.0,
                    status: "cancelled".to_string(),
                    message: Some(match lang {
                        ResolvedUiLanguage::En => "Download cancelled".to_string(),
                        ResolvedUiLanguage::Es => "Descarga cancelada".to_string(),
                    }),
                },
            );
            return Err(DOWNLOAD_CANCELLED_ERR.to_string());
        }

        let chunk = chunk_res.map_err(|e| {
            let _ = fs::remove_file(&part_path);
            match lang {
                ResolvedUiLanguage::En => format!("Error reading download stream: {e}"),
                ResolvedUiLanguage::Es => format!("Error leyendo flujo de descarga: {e}"),
            }
        })?;

        file.write_all(&chunk).map_err(|e| {
            let _ = fs::remove_file(&part_path);
            match lang {
                ResolvedUiLanguage::En => format!("Error writing model to disk: {e}"),
                ResolvedUiLanguage::Es => format!("Error escribiendo modelo en disco: {e}"),
            }
        })?;

        downloaded += chunk.len() as u64;
        let pct = if total_bytes > 0 {
            ((downloaded as f64 / total_bytes as f64) * 100.0).min(100.0) as f32
        } else {
            0.0
        };

        let rounded = pct as i32;
        if rounded != last_emitted_pct {
            last_emitted_pct = rounded;
            let _ = app.emit(
                "model-download-progress",
                DownloadProgressEvent {
                    model_id: model_id.clone(),
                    downloaded_bytes: downloaded,
                    total_bytes,
                    percent: pct,
                    status: "downloading".to_string(),
                    message: None,
                },
            );
        }
    }

    file.flush().map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Error finishing write: {e}"),
        ResolvedUiLanguage::Es => format!("Error finalizando escritura: {e}"),
    })?;
    drop(file);

    fs::rename(&part_path, &final_path).map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not move downloaded model: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo mover el modelo descargado: {e}"),
    })?;

    let _ = app.emit(
        "model-download-progress",
        DownloadProgressEvent {
            model_id,
            downloaded_bytes: downloaded,
            total_bytes: downloaded,
            percent: 100.0,
            status: "completed".to_string(),
            message: Some(match lang {
                ResolvedUiLanguage::En => "Model ready".to_string(),
                ResolvedUiLanguage::Es => "Modelo listo".to_string(),
            }),
        },
    );

    Ok(final_path)
}
