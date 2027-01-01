use crate::config::{AppConfig, ResolvedUiLanguage, SpeechEngine};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelSpec {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub url: String,
    pub size_mb: u64,
    pub summary: String,
    pub license: String,
    pub recommended: bool,
    /// Every file of a model that needs more than one. Empty for the usual single-file
    /// models, which are just `filename` + `url`. The first entry is `filename` itself.
    #[serde(skip)]
    pub files: Vec<ModelFile>,
}

/// One gzipped file of a multi-file model, pinned by the SHA-256 of the download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFile {
    pub filename: &'static str,
    pub url: &'static str,
    pub gz_bytes: u64,
    pub gz_sha256: &'static str,
    /// Exact size once decompressed, used to tell a complete install.
    pub installed_bytes: u64,
}

pub const TINYASR_MODEL_ID: &str = "tinyasr-es-en";
pub const TINYASR_ASR_FILE: &str = "tinyasr-en-es-it-pt.tzf";
pub const TINYASR_VAD_FILE: &str = "tinyasr-silero-vad.onnx";
pub const TINYASR_LID_FILE: &str = "tinyasr-tinylid.bin";

macro_rules! tinyasr_url {
    ($file:literal) => {
        concat!(
            "https://huggingface.co/TelegramMessenger/TinyASR/resolve/",
            "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239/models/",
            $file
        )
    };
}

/// Recognizer (one pack covers Spanish and English), voice detector and language detector.
fn tinyasr_files() -> Vec<ModelFile> {
    vec![
        ModelFile {
            filename: TINYASR_ASR_FILE,
            url: tinyasr_url!("en-es-it-pt.tzf.gz"),
            gz_bytes: 32_201_841,
            gz_sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
            installed_bytes: 36_923_569,
        },
        ModelFile {
            filename: TINYASR_VAD_FILE,
            url: tinyasr_url!("silero_vad.onnx.gz"),
            gz_bytes: 1_936_861,
            gz_sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
            installed_bytes: 2_204_103,
        },
        ModelFile {
            filename: TINYASR_LID_FILE,
            url: tinyasr_url!("tinylid.bin.gz"),
            gz_bytes: 3_877_996,
            gz_sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
            installed_bytes: 4_443_098,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatus {
    pub spec: ModelSpec,
    pub installed: bool,
    pub local_path: String,
    pub actual_size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteModelResult {
    pub deleted_model_id: String,
    pub freed_bytes: u64,
    pub switched_to_model_id: Option<String>,
    pub config: AppConfig,
    pub models: Vec<ModelStatus>,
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

/// Goes in `model_id` when nobody chose a Whisper model.
pub const DEFAULT_WHISPER_ID: &str = "small";

/// Speech models, the default first.
pub fn catalog() -> Vec<ModelSpec> {
    vec![
        ModelSpec {
            id: TINYASR_MODEL_ID.to_string(),
            name: "TinyASR (ES/EN)".to_string(),
            filename: TINYASR_ASR_FILE.to_string(),
            url: tinyasr_url!("en-es-it-pt.tzf.gz").to_string(),
            size_mb: 38,
            summary: "Rápido y liviano, sin usar la GPU. Español e inglés.".to_string(),
            license: "Apache-2.0".to_string(),
            recommended: true,
            files: tinyasr_files(),
        },
        ModelSpec {
            id: "base".to_string(),
            name: "Whisper Base (Multilingüe)".to_string(),
            filename: "ggml-base.bin".to_string(),
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin".to_string(),
            size_mb: 148,
            summary: "El Whisper más liviano.".to_string(),
            license: "MIT".to_string(),
            recommended: false,
            files: Vec::new(),
        },
        ModelSpec {
            id: "small".to_string(),
            name: "Whisper Small (Multilingüe)".to_string(),
            filename: "ggml-small.bin".to_string(),
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin".to_string(),
            size_mb: 488,
            summary: "Whisper de tamaño intermedio.".to_string(),
            license: "MIT".to_string(),
            recommended: false,
            files: Vec::new(),
        },
        ModelSpec {
            id: "large-v3-turbo-q5_0".to_string(),
            name: "Whisper Large v3 Turbo Q5 (Multilingüe)".to_string(),
            filename: "ggml-large-v3-turbo-q5_0.bin".to_string(),
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin".to_string(),
            size_mb: 574,
            summary: "El Whisper más grande de la lista. Se equivoca menos que TinyASR.".to_string(),
            license: "MIT".to_string(),
            recommended: false,
            files: Vec::new(),
        },
    ]
}

/// GGUF instruction models used by the in-app transcript corrector.
/// Nothing is bundled: the user downloads one of these from Settings.
pub fn cleanup_catalog() -> Vec<ModelSpec> {
    vec![
        ModelSpec {
            id: "qwen2.5-0.5b-q4_k_m".to_string(),
            name: "Qwen2.5 0.5B (rápido)".to_string(),
            filename: "Qwen2.5-0.5B-Instruct-Q4_K_M.gguf".to_string(),
            url: "https://huggingface.co/bartowski/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/Qwen2.5-0.5B-Instruct-Q4_K_M.gguf".to_string(),
            size_mb: 380,
            summary: "Respuesta casi instantánea. Quita muletillas y corrige puntuación; reformulaciones largas pueden quedar sin reparar.".to_string(),
            license: "Apache-2.0".to_string(),
            recommended: false,
            files: Vec::new(),
        },
        ModelSpec {
            id: "qwen2.5-1.5b-q4_k_m".to_string(),
            name: "Qwen2.5 1.5B (equilibrado)".to_string(),
            filename: "Qwen2.5-1.5B-Instruct-Q4_K_M.gguf".to_string(),
            url: "https://huggingface.co/bartowski/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/Qwen2.5-1.5B-Instruct-Q4_K_M.gguf".to_string(),
            size_mb: 941,
            summary: "Recomendado. Buena corrección en español e inglés con latencia baja en Apple Silicon.".to_string(),
            license: "Apache-2.0".to_string(),
            recommended: true,
            files: Vec::new(),
        },
        ModelSpec {
            id: "qwen2.5-3b-q4_k_m".to_string(),
            name: "Qwen2.5 3B (calidad)".to_string(),
            filename: "Qwen2.5-3B-Instruct-Q4_K_M.gguf".to_string(),
            url: "https://huggingface.co/bartowski/Qwen2.5-3B-Instruct-GGUF/resolve/main/Qwen2.5-3B-Instruct-Q4_K_M.gguf".to_string(),
            size_mb: 1841,
            summary: "Máxima calidad reparando false starts. Licencia Qwen Research: uso no comercial, incluir LICENSE y notice.".to_string(),
            license: "Qwen Research (no comercial)".to_string(),
            recommended: false,
            files: Vec::new(),
        },
    ]
}

pub fn find_spec(model_id: &str) -> Option<ModelSpec> {
    catalog().into_iter().find(|m| m.id == model_id)
}

pub fn find_cleanup_spec(model_id: &str) -> Option<ModelSpec> {
    cleanup_catalog().into_iter().find(|m| m.id == model_id)
}

/// Looks up a model id in both catalogs (transcription and correction).
pub fn find_any_spec(model_id: &str) -> Option<ModelSpec> {
    find_spec(model_id).or_else(|| find_cleanup_spec(model_id))
}

pub fn cleanup_model_file_path(models_dir: &Path, model_id: &str) -> PathBuf {
    let filename = find_cleanup_spec(model_id)
        .map(|s| s.filename)
        .unwrap_or_else(|| format!("{model_id}.gguf"));
    models_dir.join(filename)
}

pub fn list_cleanup_models_status(models_dir: &Path) -> Vec<ModelStatus> {
    list_status_for(cleanup_catalog(), models_dir)
}

pub fn model_file_path(models_dir: &Path, model_id: &str) -> PathBuf {
    let filename = find_spec(model_id)
        .map(|s| s.filename)
        .unwrap_or_else(|| format!("ggml-{model_id}.bin"));
    models_dir.join(filename)
}

fn list_status_for(catalog: Vec<ModelSpec>, models_dir: &Path) -> Vec<ModelStatus> {
    catalog
        .into_iter()
        .map(|spec| {
            let path = models_dir.join(&spec.filename);
            let size = |name: &str| fs::metadata(models_dir.join(name)).ok().map(|m| m.len());
            let (installed, actual_size_bytes) = if spec.files.is_empty() {
                let len = size(&spec.filename);
                (len.is_some_and(|l| l > 1_000_000), len)
            } else {
                let complete = spec
                    .files
                    .iter()
                    .all(|f| size(f.filename) == Some(f.installed_bytes));
                let total: u64 = spec.files.iter().filter_map(|f| size(f.filename)).sum();
                (complete, (total > 0).then_some(total))
            };
            ModelStatus {
                spec,
                installed,
                local_path: path.to_string_lossy().to_string(),
                actual_size_bytes,
            }
        })
        .collect()
}

pub fn list_models_status(models_dir: &Path) -> Vec<ModelStatus> {
    list_status_for(catalog(), models_dir)
}

/// Whether dictation can start with this model file. For a catalog model it is the same
/// check as "installed" in Settings, so a missing companion file is noticed before recording.
pub fn is_ready(models_dir: &Path, model_path: &Path) -> bool {
    list_models_status(models_dir)
        .into_iter()
        .find(|m| !m.spec.files.is_empty() && Path::new(&m.local_path) == model_path)
        .map_or_else(|| model_path.exists(), |m| m.installed)
}

/// The Whisper model to use when the selected one is gone: the usual one first.
pub fn fallback_whisper_id(models_dir: &Path) -> Option<String> {
    let installed: Vec<ModelSpec> = list_models_status(models_dir)
        .into_iter()
        .filter(|m| m.installed && m.spec.id != TINYASR_MODEL_ID)
        .map(|m| m.spec)
        .collect();
    installed
        .iter()
        .find(|s| s.id == DEFAULT_WHISPER_ID)
        .or(installed.first())
        .map(|s| s.id.clone())
}

pub const DOWNLOAD_CANCELLED_ERR: &str = "DOWNLOAD_CANCELLED";

pub async fn download_model(
    app: AppHandle,
    models_dir: PathBuf,
    model_id: String,
    cancel_flag: Arc<AtomicBool>,
    lang: ResolvedUiLanguage,
) -> Result<PathBuf, String> {
    let spec = find_any_spec(&model_id).ok_or_else(|| match lang {
        ResolvedUiLanguage::En => format!("Unknown model: {model_id}"),
        ResolvedUiLanguage::Es => format!("Modelo desconocido: {model_id}"),
    })?;

    fs::create_dir_all(&models_dir).map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not create models directory: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo crear la carpeta de modelos: {e}"),
    })?;

    if !spec.files.is_empty() {
        return download_model_files(app, models_dir, spec, cancel_flag, lang).await;
    }

    let final_path = models_dir.join(&spec.filename);
    let client = download_client(STALL_LIMIT).map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Failed to initialize HTTP client: {e}"),
        ResolvedUiLanguage::Es => format!("Error iniciando cliente HTTP: {e}"),
    })?;
    let attempt = DownloadAttempt::new(&models_dir, vec![spec.filename.clone()]);

    let mut last_emitted_pct: i32 = -1;
    let res = fetch_single(&client, &spec, &attempt, &cancel_flag, lang, |downloaded, total| {
        let percent = if total > 0 {
            ((downloaded as f64 / total as f64) * 100.0).min(100.0) as f32
        } else {
            0.0
        };
        if percent as i32 != last_emitted_pct {
            last_emitted_pct = percent as i32;
            let _ = app.emit(
                "model-download-progress",
                DownloadProgressEvent {
                    model_id: model_id.clone(),
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    percent,
                    status: "downloading".to_string(),
                    message: None,
                },
            );
        }
    })
    .await;

    let downloaded = match res {
        Ok(downloaded) => downloaded,
        Err(err) => {
            if err == DOWNLOAD_CANCELLED_ERR {
                let _ = app.emit(
                    "model-download-progress",
                    DownloadProgressEvent {
                        model_id,
                        downloaded_bytes: 0,
                        total_bytes: spec.size_mb * 1024 * 1024,
                        percent: 0.0,
                        status: "cancelled".to_string(),
                        message: Some(match lang {
                            ResolvedUiLanguage::En => "Download cancelled".to_string(),
                            ResolvedUiLanguage::Es => "Descarga cancelada".to_string(),
                        }),
                    },
                );
            }
            return Err(err);
        }
    };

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

/// A server that sends nothing for this long is given up on.
const STALL_LIMIT: Duration = Duration::from_secs(30);

fn download_client(stall_limit: Duration) -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent("dicta/0.1 (macOS Apple Silicon)")
        .connect_timeout(stall_limit)
        .read_timeout(stall_limit)
        .build()
}

/// Waits for `work`, but gives up as soon as the user cancels, also while nothing arrives.
async fn unless_cancelled<T>(
    cancel_flag: &AtomicBool,
    work: impl std::future::Future<Output = T>,
) -> Result<T, String> {
    let cancelled = async {
        while !cancel_flag.load(Ordering::Relaxed) {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    };
    tokio::select! {
        biased;
        () = cancelled => Err(DOWNLOAD_CANCELLED_ERR.to_string()),
        done = work => Ok(done),
    }
}

/// The temporary files of one download. Their names belong to this attempt alone, so an old
/// one still winding down cannot touch the files of a new one. Dropping it deletes whatever
/// was not installed.
struct DownloadAttempt {
    models_dir: PathBuf,
    filenames: Vec<String>,
    id: uuid::Uuid,
}

impl DownloadAttempt {
    fn new(models_dir: &Path, filenames: Vec<String>) -> Self {
        Self {
            models_dir: models_dir.to_path_buf(),
            filenames,
            id: uuid::Uuid::new_v4(),
        }
    }

    fn part(&self, filename: &str) -> PathBuf {
        self.models_dir.join(format!("{filename}.{}.part", self.id))
    }

    /// Moves the finished files into place, main file last: the model only shows up (and
    /// only becomes selectable) once everything it needs is there.
    fn install(&self) -> std::io::Result<()> {
        for filename in self.filenames.iter().rev() {
            fs::rename(self.part(filename), self.models_dir.join(filename))?;
        }
        Ok(())
    }
}

impl Drop for DownloadAttempt {
    fn drop(&mut self) {
        for filename in &self.filenames {
            let _ = fs::remove_file(self.part(filename));
        }
    }
}

/// Deletes the temporary files of catalog models that a closed app left behind. Only for
/// startup, when no download can be running.
pub fn remove_stale_parts(models_dir: &Path) {
    let filenames: Vec<String> = catalog()
        .into_iter()
        .chain(cleanup_catalog())
        .flat_map(|spec| {
            let extra: Vec<String> = spec.files.iter().map(|f| f.filename.to_string()).collect();
            std::iter::once(spec.filename).chain(extra)
        })
        .collect();
    for entry in fs::read_dir(models_dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".part") && filenames.iter().any(|f| name.starts_with(&format!("{f}."))) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Downloads and installs a model made of one plain file. `on_progress` gets the bytes
/// received and the expected total. Returns the size.
async fn fetch_single(
    client: &reqwest::Client,
    spec: &ModelSpec,
    attempt: &DownloadAttempt,
    cancel_flag: &AtomicBool,
    lang: ResolvedUiLanguage,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<u64, String> {
    let response = unless_cancelled(cancel_flag, client.get(&spec.url).send())
        .await?
        .map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Could not connect to download {}: {e}", spec.name),
            ResolvedUiLanguage::Es => {
                format!("No se pudo conectar para descargar {}: {e}", spec.name)
            }
        })?;
    if !response.status().is_success() {
        let status = response.status();
        return Err(match lang {
            ResolvedUiLanguage::En => format!("HTTP {status} while downloading {}", spec.name),
            ResolvedUiLanguage::Es => format!("Error HTTP {status} al descargar {}", spec.name),
        });
    }
    let total = response
        .content_length()
        .unwrap_or(spec.size_mb * 1024 * 1024);

    let write_error = |e: std::io::Error| match lang {
        ResolvedUiLanguage::En => format!("Error writing model to disk: {e}"),
        ResolvedUiLanguage::Es => format!("Error escribiendo modelo en disco: {e}"),
    };
    let mut file = fs::File::create(attempt.part(&spec.filename)).map_err(write_error)?;
    let mut stream = response.bytes_stream();
    let mut downloaded = 0u64;
    while let Some(chunk) = unless_cancelled(cancel_flag, stream.next()).await? {
        let chunk = chunk.map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Error reading download stream: {e}"),
            ResolvedUiLanguage::Es => format!("Error leyendo flujo de descarga: {e}"),
        })?;
        file.write_all(&chunk).map_err(write_error)?;
        downloaded += chunk.len() as u64;
        on_progress(downloaded, total);
    }
    file.flush().map_err(write_error)?;
    drop(file);
    attempt.install().map_err(|e| move_error(&e, lang))?;
    Ok(downloaded)
}

fn move_error(e: &std::io::Error, lang: ResolvedUiLanguage) -> String {
    match lang {
        ResolvedUiLanguage::En => format!("Could not move downloaded model: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo mover el modelo descargado: {e}"),
    }
}

/// A file that refuses to grow past the size the finished model must have.
struct CappedFile {
    file: fs::File,
    left: u64,
}

impl Write for CappedFile {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if buf.len() as u64 > self.left {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "larger than expected",
            ));
        }
        let written = self.file.write(buf)?;
        self.left -= written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

/// Decompresses a gzip stream to disk while hashing the compressed bytes.
struct VerifiedGunzip {
    decoder: flate2::write::GzDecoder<CappedFile>,
    hasher: sha2::Sha256,
}

impl VerifiedGunzip {
    fn create(path: &Path, max_bytes: u64) -> std::io::Result<Self> {
        use sha2::Digest;
        Ok(Self {
            decoder: flate2::write::GzDecoder::new(CappedFile {
                file: fs::File::create(path)?,
                left: max_bytes,
            }),
            hasher: sha2::Sha256::new(),
        })
    }

    fn write(&mut self, chunk: &[u8]) -> std::io::Result<()> {
        use sha2::Digest;
        self.hasher.update(chunk);
        self.decoder.write_all(chunk)
    }

    /// Fails unless the download is byte for byte the pinned file.
    fn finish(self, file: &ModelFile) -> std::io::Result<()> {
        use sha2::Digest;
        let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "checksum mismatch");
        let digest: String = self
            .hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if digest != file.gz_sha256 {
            return Err(bad());
        }
        let out = self.decoder.finish()?.file;
        if out.metadata()?.len() != file.installed_bytes {
            return Err(bad());
        }
        out.sync_all()
    }
}

/// Downloads a multi-file model as one item: one progress bar, all files or none.
async fn download_model_files(
    app: AppHandle,
    models_dir: PathBuf,
    spec: ModelSpec,
    cancel_flag: Arc<AtomicBool>,
    lang: ResolvedUiLanguage,
) -> Result<PathBuf, String> {
    let total_bytes: u64 = spec.files.iter().map(|f| f.gz_bytes).sum();
    let emit = |downloaded_bytes: u64, status: &str, message: Option<&str>| {
        let percent = if status == "cancelled" {
            0.0
        } else {
            (downloaded_bytes as f64 / total_bytes as f64 * 100.0).min(100.0) as f32
        };
        let _ = app.emit(
            "model-download-progress",
            DownloadProgressEvent {
                model_id: spec.id.clone(),
                downloaded_bytes,
                total_bytes,
                percent,
                status: status.to_string(),
                message: message.map(str::to_string),
            },
        );
    };

    let mut last_pct = u64::MAX;
    let attempt = DownloadAttempt::new(
        &models_dir,
        spec.files.iter().map(|f| f.filename.to_string()).collect(),
    );
    let fetched = fetch_model_parts(STALL_LIMIT, &attempt, &spec.files, &cancel_flag, lang, |done| {
        let pct = done * 100 / total_bytes.max(1);
        if pct != last_pct {
            last_pct = pct;
            emit(done, "downloading", None);
        }
    })
    .await;

    if let Err(err) = fetched.and_then(|()| attempt.install().map_err(|e| move_error(&e, lang))) {
        if err == DOWNLOAD_CANCELLED_ERR {
            emit(
                0,
                "cancelled",
                Some(match lang {
                    ResolvedUiLanguage::En => "Download cancelled",
                    ResolvedUiLanguage::Es => "Descarga cancelada",
                }),
            );
        }
        return Err(err);
    }

    emit(
        total_bytes,
        "completed",
        Some(match lang {
            ResolvedUiLanguage::En => "Model ready",
            ResolvedUiLanguage::Es => "Modelo listo",
        }),
    );
    Ok(models_dir.join(&spec.filename))
}

/// Downloads, decompresses and verifies every file into its `.part`. `on_progress` gets the
/// compressed bytes received so far across all files.
async fn fetch_model_parts(
    stall_limit: Duration,
    attempt: &DownloadAttempt,
    files: &[ModelFile],
    cancel_flag: &AtomicBool,
    lang: ResolvedUiLanguage,
    mut on_progress: impl FnMut(u64),
) -> Result<(), String> {
    let network = |e: &dyn std::fmt::Display| match lang {
        ResolvedUiLanguage::En => format!("Could not download the model: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo descargar el modelo: {e}"),
    };
    let disk = |e: std::io::Error| match (e.kind(), lang) {
        (std::io::ErrorKind::InvalidData | std::io::ErrorKind::InvalidInput, ResolvedUiLanguage::En) => {
            "The downloaded file is damaged. Try again.".to_string()
        }
        (std::io::ErrorKind::InvalidData | std::io::ErrorKind::InvalidInput, ResolvedUiLanguage::Es) => {
            "El archivo descargado está dañado. Vuelve a intentarlo.".to_string()
        }
        (_, ResolvedUiLanguage::En) => format!("Error writing model to disk: {e}"),
        (_, ResolvedUiLanguage::Es) => format!("Error escribiendo modelo en disco: {e}"),
    };

    let client = download_client(stall_limit).map_err(|e| network(&e))?;

    let mut downloaded = 0u64;
    for file in files {
        let response = unless_cancelled(cancel_flag, client.get(file.url).send())
            .await?
            .and_then(|r| r.error_for_status())
            .map_err(|e| network(&e))?;
        let mut out = VerifiedGunzip::create(&attempt.part(file.filename), file.installed_bytes).map_err(disk)?;
        let mut stream = response.bytes_stream();
        while let Some(chunk) = unless_cancelled(cancel_flag, stream.next()).await? {
            let chunk = chunk.map_err(|e| network(&e))?;
            out.write(&chunk).map_err(disk)?;
            downloaded += chunk.len() as u64;
            on_progress(downloaded);
        }
        out.finish(file).map_err(disk)?;
    }
    Ok(())
}

/// Resolves a catalog model ID to its safe file path strictly inside `models_dir`.
/// Rejects unknown IDs and any path traversal attempts.
pub fn resolve_catalog_model_path(
    models_dir: &Path,
    model_id: &str,
    lang: ResolvedUiLanguage,
) -> Result<(ModelSpec, PathBuf), String> {
    let spec = find_any_spec(model_id).ok_or_else(|| match lang {
        ResolvedUiLanguage::En => format!("Unknown model: {model_id}"),
        ResolvedUiLanguage::Es => format!("Modelo desconocido: {model_id}"),
    })?;

    // Defense in depth: ensure catalog filename is a single normal path segment.
    let mut comps = Path::new(&spec.filename).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => {
            return Err(match lang {
                ResolvedUiLanguage::En => "Invalid model filename".to_string(),
                ResolvedUiLanguage::Es => "Nombre de archivo de modelo no válido".to_string(),
            });
        }
    }

    let target_path = models_dir.join(&spec.filename);
    if target_path.parent() != Some(models_dir) {
        return Err(match lang {
            ResolvedUiLanguage::En => "Invalid model path".to_string(),
            ResolvedUiLanguage::Es => "Ruta de modelo no válida".to_string(),
        });
    }

    Ok((spec, target_path))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    Transcription,
    Cleanup,
}

/// Validates preconditions and deletes a downloaded catalog model from `models_dir`.
/// Calls `before_remove` with the resolved path before unlinking (used to drop a loaded
/// WhisperContext / GGUF engine handle cleanly). Updates the matching active id in
/// `config` (and saves it to `config_path`) when the deleted model was active.
#[allow(clippy::too_many_arguments)]
fn delete_model_and_reconcile_kind<F>(
    kind: ModelKind,
    models_dir: &Path,
    config_path: &Path,
    config: &mut AppConfig,
    model_id: &str,
    active_download_id: Option<&str>,
    pipeline_busy: bool,
    lang: ResolvedUiLanguage,
    before_remove: F,
) -> Result<DeleteModelResult, String>
where
    F: FnOnce(&Path, bool),
{
    if pipeline_busy {
        return Err(match lang {
            ResolvedUiLanguage::En => {
                "Cannot delete a model while dictation is in progress".to_string()
            }
            ResolvedUiLanguage::Es => {
                "No se puede eliminar un modelo durante un dictado activo".to_string()
            }
        });
    }

    if active_download_id == Some(model_id) {
        return Err(match lang {
            ResolvedUiLanguage::En => {
                "Cannot delete a model while it is downloading".to_string()
            }
            ResolvedUiLanguage::Es => {
                "No se puede eliminar un modelo mientras se está descargando".to_string()
            }
        });
    }

    let (spec, target_path) = resolve_catalog_model_path(models_dir, model_id, lang)?;

    let meta = fs::symlink_metadata(&target_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            match lang {
                ResolvedUiLanguage::En => "This model is not downloaded".to_string(),
                ResolvedUiLanguage::Es => "Este modelo no está descargado".to_string(),
            }
        } else {
            match lang {
                ResolvedUiLanguage::En => format!("Could not inspect model file: {e}"),
                ResolvedUiLanguage::Es => format!("No se pudo leer el archivo del modelo: {e}"),
            }
        }
    })?;

    // Companion files of a multi-file model (the main one is `target_path`).
    let companions: Vec<PathBuf> = spec
        .files
        .iter()
        .map(|f| models_dir.join(f.filename))
        .filter(|p| *p != target_path)
        .collect();
    let freed_bytes = meta.len()
        + companions
            .iter()
            .filter_map(|p| fs::symlink_metadata(p).ok())
            .map(|m| m.len())
            .sum::<u64>();
    let was_active = match kind {
        ModelKind::Transcription => {
            let using_custom = config
                .custom_model_path
                .as_deref()
                .map(str::trim)
                .is_some_and(|p| !p.is_empty());
            if spec.id == TINYASR_MODEL_ID {
                config.speech_engine == SpeechEngine::Tinyasr
            } else {
                config.speech_engine == SpeechEngine::Whisper
                    && !using_custom
                    && config.model_id == spec.id
            }
        }
        ModelKind::Cleanup => config.cleanup_model_id == spec.id,
    };

    // Release any in-memory handle referencing this file before removing it from disk.
    before_remove(&target_path, was_active);

    fs::remove_file(&target_path).map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not delete model file: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo eliminar el archivo del modelo: {e}"),
    })?;

    for path in &companions {
        let _ = fs::remove_file(path);
    }

    let models = match kind {
        ModelKind::Transcription => list_models_status(models_dir),
        ModelKind::Cleanup => list_cleanup_models_status(models_dir),
    };
    let mut switched_to_model_id = None;

    match kind {
        ModelKind::Transcription => {
            let tinyasr_ready = models
                .iter()
                .any(|m| m.installed && m.spec.id == TINYASR_MODEL_ID);
            let whisper_gone = config.model_id == spec.id;
            if was_active && spec.id == TINYASR_MODEL_ID {
                config.speech_engine = SpeechEngine::Whisper;
                let selected_ready = models
                    .iter()
                    .any(|m| m.installed && m.spec.id == config.model_id);
                if !selected_ready {
                    config.model_id = fallback_whisper_id(models_dir).unwrap_or_default();
                }
                switched_to_model_id =
                    Some(config.model_id.clone()).filter(|id| !id.is_empty());
            } else if whisper_gone {
                config.model_id = fallback_whisper_id(models_dir).unwrap_or_default();
                if was_active {
                    if config.model_id.is_empty() && tinyasr_ready {
                        config.speech_engine = SpeechEngine::Tinyasr;
                        switched_to_model_id = Some(TINYASR_MODEL_ID.to_string());
                    } else {
                        switched_to_model_id =
                            Some(config.model_id.clone()).filter(|id| !id.is_empty());
                    }
                }
            }
            if was_active || whisper_gone {
                config.save(config_path)?;
            }
        }
        ModelKind::Cleanup if was_active => {
            let fallback = models
                .iter()
                .find(|m| m.installed && m.spec.recommended)
                .or_else(|| models.iter().find(|m| m.installed));
            config.cleanup_model_id = fallback.map(|m| m.spec.id.clone()).unwrap_or_default();
            switched_to_model_id = fallback.map(|m| m.spec.id.clone());
            config.save(config_path)?;
        }
        ModelKind::Cleanup => {}
    }

    Ok(DeleteModelResult {
        deleted_model_id: spec.id,
        freed_bytes,
        switched_to_model_id,
        config: config.clone(),
        models,
    })
}

pub fn delete_model_and_reconcile<F>(
    models_dir: &Path,
    config_path: &Path,
    config: &mut AppConfig,
    model_id: &str,
    active_download_id: Option<&str>,
    pipeline_busy: bool,
    lang: ResolvedUiLanguage,
    before_remove: F,
) -> Result<DeleteModelResult, String>
where
    F: FnOnce(&Path, bool),
{
    delete_model_and_reconcile_kind(
        ModelKind::Transcription,
        models_dir,
        config_path,
        config,
        model_id,
        active_download_id,
        pipeline_busy,
        lang,
        before_remove,
    )
}

pub fn delete_cleanup_model_and_reconcile<F>(
    models_dir: &Path,
    config_path: &Path,
    config: &mut AppConfig,
    model_id: &str,
    active_download_id: Option<&str>,
    pipeline_busy: bool,
    lang: ResolvedUiLanguage,
    before_remove: F,
) -> Result<DeleteModelResult, String>
where
    F: FnOnce(&Path, bool),
{
    delete_model_and_reconcile_kind(
        ModelKind::Cleanup,
        models_dir,
        config_path,
        config,
        model_id,
        active_download_id,
        pipeline_busy,
        lang,
        before_remove,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use uuid::Uuid;

    fn make_temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dicta-models-test-{label}-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn write_dummy_model(models_dir: &Path, model_id: &str, bytes: usize) -> PathBuf {
        let spec = find_spec(model_id).expect("known spec");
        let path = models_dir.join(&spec.filename);
        fs::write(&path, vec![0xAB; bytes]).expect("write dummy model");
        path
    }

    #[test]
    fn deletes_downloaded_model_and_preserves_active_config_when_inactive() {
        let root = make_temp_dir("delete-inactive");
        let models_dir = root.join("models");
        let config_path = root.join("config.json");
        fs::create_dir_all(&models_dir).unwrap();

        let base_path = write_dummy_model(&models_dir, "base", 1_200_000);
        let small_path = write_dummy_model(&models_dir, "small", 1_500_000);

        let mut cfg = AppConfig {
            model_id: "small".to_string(),
            ..Default::default()
        };

        let unloaded = Cell::new(false);
        let res = delete_model_and_reconcile(
            &models_dir,
            &config_path,
            &mut cfg,
            "base",
            None,
            false,
            ResolvedUiLanguage::En,
            |path, was_active| {
                assert_eq!(path, base_path);
                assert!(!was_active);
                unloaded.set(true);
            },
        )
        .expect("delete inactive model");

        assert!(unloaded.get());
        assert!(!base_path.exists());
        assert!(small_path.exists());
        assert_eq!(res.deleted_model_id, "base");
        assert_eq!(res.freed_bytes, 1_200_000);
        assert_eq!(res.switched_to_model_id, None);
        assert_eq!(cfg.model_id, "small");
        assert!(res
            .models
            .iter()
            .any(|m| m.spec.id == "small" && m.installed));
        assert!(res
            .models
            .iter()
            .any(|m| m.spec.id == "base" && !m.installed));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_unknown_id_and_path_traversal() {
        let root = make_temp_dir("traversal");
        let models_dir = root.join("models");
        let config_path = root.join("config.json");
        fs::create_dir_all(&models_dir).unwrap();

        // Sensitive file outside models_dir that traversal attempts target
        let outside_file = root.join("secret.bin");
        fs::write(&outside_file, b"keep-me").unwrap();

        let mut cfg = AppConfig::default();

        for bad_id in [
            "../secret.bin",
            "../../etc/passwd",
            "small/../../secret.bin",
            "/tmp/ggml-small.bin",
            "nonexistent",
            "",
        ] {
            let err_en = delete_model_and_reconcile(
                &models_dir,
                &config_path,
                &mut cfg,
                bad_id,
                None,
                false,
                ResolvedUiLanguage::En,
                |_, _| panic!("must not reach before_remove for invalid id"),
            )
            .expect_err("must reject invalid model id");
            assert!(err_en.contains("Unknown model"), "unexpected error: {err_en}");

            let err_es = delete_model_and_reconcile(
                &models_dir,
                &config_path,
                &mut cfg,
                bad_id,
                None,
                false,
                ResolvedUiLanguage::Es,
                |_, _| panic!("must not reach before_remove for invalid id"),
            )
            .expect_err("must reject invalid model id in ES");
            assert!(
                err_es.contains("Modelo desconocido"),
                "unexpected error: {err_es}"
            );
        }

        assert!(outside_file.exists(), "outside file must never be touched");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_delete_while_downloading_or_dictating() {
        let root = make_temp_dir("busy-guards");
        let models_dir = root.join("models");
        let config_path = root.join("config.json");
        fs::create_dir_all(&models_dir).unwrap();

        let small_path = write_dummy_model(&models_dir, "small", 1_100_000);
        let mut cfg = AppConfig {
            model_id: "small".to_string(),
            ..Default::default()
        };

        let err_dl = delete_model_and_reconcile(
            &models_dir,
            &config_path,
            &mut cfg,
            "small",
            Some("small"),
            false,
            ResolvedUiLanguage::Es,
            |_, _| panic!("must not unload while downloading"),
        )
        .expect_err("must reject deleting downloading model");
        assert!(err_dl.contains("descargando"));
        assert!(small_path.exists());

        let err_busy = delete_model_and_reconcile(
            &models_dir,
            &config_path,
            &mut cfg,
            "small",
            None,
            true,
            ResolvedUiLanguage::En,
            |_, _| panic!("must not unload while dictating"),
        )
        .expect_err("must reject deleting while dictation is active");
        assert!(err_busy.contains("dictation is in progress"));
        assert!(small_path.exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn deleting_active_model_switches_to_another_installed_model_and_persists_config() {
        let root = make_temp_dir("active-fallback");
        let models_dir = root.join("models");
        let config_path = root.join("config.json");
        fs::create_dir_all(&models_dir).unwrap();

        let _base_path = write_dummy_model(&models_dir, "base", 1_200_000);
        let small_path = write_dummy_model(&models_dir, "small", 1_500_000);

        let mut cfg = AppConfig {
            model_id: "small".to_string(),
            ..Default::default()
        };

        let saw_active = Cell::new(false);
        let res = delete_model_and_reconcile(
            &models_dir,
            &config_path,
            &mut cfg,
            "small",
            None,
            false,
            ResolvedUiLanguage::En,
            |_path, was_active| {
                saw_active.set(was_active);
            },
        )
        .expect("delete active model with fallback");

        assert!(saw_active.get());
        assert!(!small_path.exists());
        assert_eq!(res.switched_to_model_id.as_deref(), Some("base"));
        assert_eq!(cfg.model_id, "base");
        assert_eq!(res.config.model_id, "base");

        // Verify persisted config on disk
        let reloaded = AppConfig::load(&config_path);
        assert_eq!(reloaded.model_id, "base");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn deleting_only_installed_model_leaves_clean_empty_model_state() {
        let root = make_temp_dir("active-only");
        let models_dir = root.join("models");
        let config_path = root.join("config.json");
        fs::create_dir_all(&models_dir).unwrap();

        let small_path = write_dummy_model(&models_dir, "small", 1_500_000);
        let mut cfg = AppConfig {
            model_id: "small".to_string(),
            ..Default::default()
        };

        let saw_active = Cell::new(false);
        let res = delete_model_and_reconcile(
            &models_dir,
            &config_path,
            &mut cfg,
            "small",
            None,
            false,
            ResolvedUiLanguage::Es,
            |_path, was_active| {
                saw_active.set(was_active);
            },
        )
        .expect("delete sole installed model");

        assert!(saw_active.get());
        assert!(!small_path.exists());
        assert_eq!(res.switched_to_model_id, None);
        assert!(cfg.model_id.is_empty());
        assert!(res.config.model_id.is_empty());
        assert!(!cfg.resolved_model_path(&models_dir).exists());
        assert!(res.models.iter().all(|m| !m.installed));

        let reloaded = AppConfig::load(&config_path);
        assert!(reloaded.model_id.is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cleanup_catalog_resolves_gguf_and_reconciles_active_config() {
        let root = make_temp_dir("cleanup-delete");
        let models_dir = root.join("models");
        let config_path = root.join("config.json");
        fs::create_dir_all(&models_dir).unwrap();

        let spec = find_cleanup_spec("qwen2.5-1.5b-q4_k_m").expect("cleanup spec");
        assert!(spec.filename.ends_with(".gguf"));
        let path = cleanup_model_file_path(&models_dir, &spec.id);
        fs::write(&path, vec![0xAB; 1_200_000]).unwrap();

        let mut cfg = AppConfig {
            cleanup_model_id: spec.id.clone(),
            ..Default::default()
        };
        let saw_active = Cell::new(false);
        let res = delete_cleanup_model_and_reconcile(
            &models_dir,
            &config_path,
            &mut cfg,
            &spec.id,
            None,
            false,
            ResolvedUiLanguage::En,
            |target, was_active| {
                assert_eq!(target, path);
                saw_active.set(was_active);
            },
        )
        .expect("delete active cleanup model");

        assert!(saw_active.get());
        assert!(!path.exists());
        assert!(cfg.cleanup_model_id.is_empty());
        assert_eq!(res.deleted_model_id, spec.id);
        assert!(res
            .models
            .iter()
            .any(|m| m.spec.id == spec.id && !m.installed));
        assert_eq!(AppConfig::load(&config_path).cleanup_model_id, "");

        let _ = fs::remove_dir_all(&root);
    }

    fn write_tinyasr_files(models_dir: &Path) -> Vec<PathBuf> {
        tinyasr_files()
            .iter()
            .map(|f| {
                let path = models_dir.join(f.filename);
                let file = fs::File::create(&path).unwrap();
                file.set_len(f.installed_bytes).unwrap(); // sparse, instant
                path
            })
            .collect()
    }

    fn tinyasr_status(models_dir: &Path) -> ModelStatus {
        list_models_status(models_dir)
            .into_iter()
            .find(|m| m.spec.id == TINYASR_MODEL_ID)
            .expect("tinyasr in catalog")
    }

    #[test]
    fn tinyasr_is_the_only_recommended_speech_model() {
        let recommended: Vec<_> = catalog().into_iter().filter(|m| m.recommended).collect();
        assert_eq!(recommended.len(), 1);
        assert_eq!(recommended[0].id, TINYASR_MODEL_ID);
        assert_eq!(catalog()[0].id, TINYASR_MODEL_ID);
        assert_eq!(AppConfig::default().model_id, DEFAULT_WHISPER_ID);
    }

    #[test]
    fn multi_file_model_needs_every_file_at_its_exact_size() {
        let root = make_temp_dir("tiny-partial");
        assert!(!tinyasr_status(&root).installed);

        let paths = write_tinyasr_files(&root);
        assert!(tinyasr_status(&root).installed);

        for path in &paths {
            let full = fs::metadata(path).unwrap().len();
            fs::File::options().write(true).open(path).unwrap().set_len(full - 1).unwrap();
            assert!(!tinyasr_status(&root).installed, "truncated {path:?}");
            fs::remove_file(path).unwrap();
            assert!(!tinyasr_status(&root).installed, "missing {path:?}");
            fs::File::create(path).unwrap().set_len(full).unwrap();
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn deleting_multi_file_model_removes_all_files_and_falls_back() {
        let root = make_temp_dir("tiny-delete");
        let config_path = root.join("config.json");
        let paths = write_tinyasr_files(&root);
        let small = write_dummy_model(&root, "small", 1_500_000);
        let mut cfg = AppConfig {
            speech_engine: SpeechEngine::Tinyasr,
            model_id: "large-v3-turbo-q5_0".to_string(), // selected before, no longer there
            ..Default::default()
        };
        assert_eq!(cfg.resolved_model_path(&root), paths[0]);

        let res = delete_model_and_reconcile(
            &root,
            &config_path,
            &mut cfg,
            TINYASR_MODEL_ID,
            None,
            false,
            ResolvedUiLanguage::Es,
            |path, active| {
                assert_eq!(path, paths[0]);
                assert!(active);
            },
        )
        .expect("delete tinyasr");

        assert!(paths.iter().all(|p| !p.exists()));
        assert!(small.exists());
        let expected: u64 = tinyasr_files().iter().map(|f| f.installed_bytes).sum();
        assert_eq!(res.freed_bytes, expected);
        assert_eq!(cfg.speech_engine, SpeechEngine::Whisper);
        assert_eq!(cfg.model_id, "small");
        assert_eq!(res.switched_to_model_id.as_deref(), Some("small"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn deleting_whisper_while_tinyasr_dictates_keeps_tinyasr() {
        let root = make_temp_dir("tiny-keep");
        let paths = write_tinyasr_files(&root);
        write_dummy_model(&root, "small", 1_500_000);
        let mut cfg = AppConfig {
            speech_engine: SpeechEngine::Tinyasr,
            ..Default::default()
        };
        let delete = |cfg: &mut AppConfig| {
            delete_model_and_reconcile(
                &root,
                &root.join("config.json"),
                cfg,
                "small",
                None,
                false,
                ResolvedUiLanguage::Es,
                |_, _| {},
            )
            .expect("delete small")
        };
        let res = delete(&mut cfg);
        assert_eq!(cfg.speech_engine, SpeechEngine::Tinyasr);
        assert_eq!(cfg.model_id, "");
        assert_eq!(res.switched_to_model_id, None);

        // Deleting the last Whisper model while it is active hands over to TinyASR.
        write_dummy_model(&root, "small", 1_500_000);
        cfg.select_model("small");
        let res = delete(&mut cfg);
        assert_eq!(cfg.speech_engine, SpeechEngine::Tinyasr);
        assert_eq!(res.switched_to_model_id.as_deref(), Some(TINYASR_MODEL_ID));

        assert!(is_ready(&root, &paths[0]));
        fs::remove_file(&paths[2]).unwrap();
        assert!(!is_ready(&root, &paths[0]), "a missing companion must block recording");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn download_is_decompressed_and_rejected_if_altered() {
        use flate2::{write::GzEncoder, Compression};
        use sha2::Digest;
        let root = make_temp_dir("gunzip");
        let body = b"model bytes".repeat(1000);
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(&body).unwrap();
        let gz = enc.finish().unwrap();
        let sha: String = sha2::Sha256::digest(&gz).iter().map(|b| format!("{b:02x}")).collect();
        let file = ModelFile {
            filename: "a.bin",
            url: "",
            gz_bytes: gz.len() as u64,
            gz_sha256: Box::leak(sha.into_boxed_str()),
            installed_bytes: body.len() as u64,
        };
        let attempt = DownloadAttempt::new(&root, vec![file.filename.to_string()]);
        let part = attempt.part(file.filename);

        let mut ok = VerifiedGunzip::create(&part, file.installed_bytes).unwrap();
        for chunk in gz.chunks(7) {
            ok.write(chunk).unwrap();
        }
        ok.finish(&file).expect("intact download");
        attempt.install().unwrap();
        assert_eq!(fs::read(root.join("a.bin")).unwrap(), body);
        assert!(!part.exists());

        // Cut short: must not verify.
        let mut cut = VerifiedGunzip::create(&part, file.installed_bytes).unwrap();
        cut.write(&gz[..gz.len() - 9]).unwrap();
        assert!(cut.finish(&file).is_err());

        // Expands past the expected size: stops there instead of filling the disk.
        let mut bomb = VerifiedGunzip::create(&part, 100).unwrap();
        assert!(bomb.write(&gz).and_then(|()| bomb.finish(&file)).is_err());
        assert!(fs::metadata(&part).unwrap().len() <= 100);
        let _ = fs::remove_dir_all(&root);
    }

    /// A local server that announces 1000 bytes, sends three and then goes quiet.
    fn stalled_server() -> String {
        use std::io::Read;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/model", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let mut open = Vec::new();
            for mut socket in listener.incoming().flatten() {
                let _ = socket.read(&mut [0; 2048]);
                let _ = socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\nabc");
                open.push(socket);
            }
        });
        url
    }

    /// Runs both kinds of download against the stalled server and returns their errors.
    async fn errors_when_stalled(root: &Path, limit: Duration, cancel: &AtomicBool) -> [String; 2] {
        let url = stalled_server();
        let spec = ModelSpec {
            url: url.clone(),
            ..find_spec("small").unwrap()
        };
        let single = DownloadAttempt::new(root, vec![spec.filename.clone()]);
        let client = download_client(limit).unwrap();
        let files = [ModelFile {
            url: Box::leak(url.into_boxed_str()),
            ..tinyasr_files()[0]
        }];
        let several = DownloadAttempt::new(root, vec![files[0].filename.to_string()]);
        let lang = ResolvedUiLanguage::En;
        let (a, b) = tokio::join!(
            fetch_single(&client, &spec, &single, cancel, lang, |_, _| {}),
            fetch_model_parts(limit, &several, &files, cancel, lang, |_| {}),
        );
        [a.unwrap_err(), b.unwrap_err()]
    }

    #[tokio::test]
    async fn a_stalled_download_can_be_cancelled() {
        let root = make_temp_dir("stalled-cancel");
        let cancel = AtomicBool::new(false);
        let started = std::time::Instant::now();
        let (errors, ()) = tokio::join!(
            errors_when_stalled(&root, Duration::from_secs(60), &cancel),
            async {
                tokio::time::sleep(Duration::from_millis(400)).await;
                // Both have started writing, so there is something to clean up.
                assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
                cancel.store(true, Ordering::Relaxed);
            }
        );
        assert_eq!(errors, [DOWNLOAD_CANCELLED_ERR, DOWNLOAD_CANCELLED_ERR]);
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn a_stalled_download_gives_up_by_itself() {
        let root = make_temp_dir("stalled-timeout");
        let started = std::time::Instant::now();
        let errors =
            errors_when_stalled(&root, Duration::from_millis(300), &AtomicBool::new(false)).await;
        assert!(errors.iter().all(|e| e != DOWNLOAD_CANCELLED_ERR));
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_old_attempt_never_touches_a_new_one() {
        let root = make_temp_dir("attempts");
        let names = vec!["a.bin".to_string(), "b.bin".to_string()];
        let old = DownloadAttempt::new(&root, names.clone());
        let new = DownloadAttempt::new(&root, names.clone());
        for name in &names {
            fs::write(old.part(name), "old").unwrap();
            fs::write(new.part(name), "new").unwrap();
        }
        drop(old);
        new.install().unwrap();
        drop(new);
        for name in &names {
            assert_eq!(fs::read_to_string(root.join(name)).unwrap(), "new");
        }
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn startup_removes_only_leftover_parts_of_catalog_models() {
        let root = make_temp_dir("leftovers");
        for name in ["ggml-small.bin", "ggml-small.bin.part", "ggml-small.bin.1.part", "mine.part"] {
            fs::write(root.join(name), "x").unwrap();
        }
        remove_stale_parts(&root);
        assert!(root.join("ggml-small.bin").exists() && root.join("mine.part").exists());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    /// Real download into a temp folder (network): `cargo test --lib -- --ignored real_tinyasr`
    #[tokio::test]
    #[ignore]
    async fn real_tinyasr_download_installs_completely() {
        let root = make_temp_dir("tiny-real");
        let files = tinyasr_files();
        let attempt = DownloadAttempt::new(
            &root,
            files.iter().map(|f| f.filename.to_string()).collect(),
        );
        let limit = Duration::from_secs(30);
        let cancelled = AtomicBool::new(true);
        let err = fetch_model_parts(limit, &attempt, &files, &cancelled, ResolvedUiLanguage::En, |_| {})
            .await
            .unwrap_err();
        assert_eq!(err, DOWNLOAD_CANCELLED_ERR);
        assert!(!tinyasr_status(&root).installed);

        let mut seen = 0;
        fetch_model_parts(limit, &attempt, &files, &AtomicBool::new(false), ResolvedUiLanguage::En, |d| {
            seen = d
        })
        .await
        .expect("download");
        assert!(!tinyasr_status(&root).installed, "not installed before the final move");
        attempt.install().unwrap();
        assert!(tinyasr_status(&root).installed);
        assert_eq!(seen, files.iter().map(|f| f.gz_bytes).sum::<u64>());
        let _ = fs::remove_dir_all(&root);
    }
}
