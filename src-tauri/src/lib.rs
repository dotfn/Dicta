pub mod config;
pub mod hotkey;
pub mod macos;
pub mod models;
pub mod pipeline;

use crate::config::{AppConfig, CleanupIntensity, HudIdleMode, ResolvedUiLanguage, TriggerMode};
use crate::hotkey::{GlobalHotkeyManager, HotkeyEvent};
use crate::macos::{PermissionsStatus, SystemLocaleInfo};
use crate::models::{DeleteModelResult, ModelStatus};
use crate::pipeline::capture::{evaluate_speech_gate, AudioCapturer, SpeechGateDecision};
use crate::pipeline::cleanup::{
    check_ollama_status, clean_transcript, CleanupResult, CleanupSource, OllamaStatus,
};
use crate::pipeline::inject::{inject_text, should_prepend_space, InjectOutcome};
use crate::pipeline::stt::{sanitize_transcript, WhisperEngine};
use crate::pipeline::{DictationRecord, PipelineMetrics, PipelinePhase, PipelineStateEvent};

use chrono::Utc;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use uuid::Uuid;

const MAX_HISTORY: usize = 20;
const STT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct LastInjection {
    pub text: String,
    pub at: Instant,
    pub app_pid: Option<i32>,
}

/// Pure, thread-safe pipeline state tracker with generation tokens so every
/// in-flight run has a guaranteed RAII return to `Idle` and cannot leak locks
/// or be clobbered by stale reset timers.
pub struct PipelineStateTracker {
    phase: Mutex<PipelinePhase>,
    generation: AtomicU64,
}

impl Default for PipelineStateTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl PipelineStateTracker {
    pub fn new() -> Self {
        Self {
            phase: Mutex::new(PipelinePhase::Idle),
            generation: AtomicU64::new(0),
        }
    }

    pub fn current_phase(&self) -> PipelinePhase {
        self.phase
            .lock()
            .map(|g| *g)
            .unwrap_or(PipelinePhase::Idle)
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    pub fn transition(&self, next: PipelinePhase) -> u64 {
        if let Ok(mut guard) = self.phase.lock() {
            *guard = next;
        }
        self.generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Resets to `Idle` only if the pipeline is still at the expected generation.
    pub fn reset_to_idle_if_generation(&self, expected_gen: u64) -> bool {
        if self.generation.load(Ordering::SeqCst) != expected_gen {
            return false;
        }
        if let Ok(mut guard) = self.phase.lock() {
            if self.generation.load(Ordering::SeqCst) == expected_gen
                && *guard != PipelinePhase::Idle
            {
                *guard = PipelinePhase::Idle;
                self.generation.fetch_add(1, Ordering::SeqCst);
                return true;
            }
        }
        false
    }

    /// Attempts to begin a new recording session. Allowed from `Idle`, `Done`, or `Error`.
    pub fn try_begin_recording(&self) -> bool {
        if let Ok(mut guard) = self.phase.lock() {
            if matches!(
                *guard,
                PipelinePhase::Recording | PipelinePhase::Transcribing | PipelinePhase::Cleaning
            ) {
                return false;
            }
            *guard = PipelinePhase::Recording;
            self.generation.fetch_add(1, Ordering::SeqCst);
            return true;
        }
        false
    }

    /// Transitions to `Error` for preflight notices (e.g. missing Microphone permission)
    /// without interrupting an active `Recording`, `Transcribing`, or `Cleaning` session.
    pub fn try_enter_preflight_error(&self) -> Option<u64> {
        if let Ok(mut guard) = self.phase.lock() {
            if matches!(
                *guard,
                PipelinePhase::Recording | PipelinePhase::Transcribing | PipelinePhase::Cleaning
            ) {
                return None;
            }
            *guard = PipelinePhase::Error;
            return Some(self.generation.fetch_add(1, Ordering::SeqCst) + 1);
        }
        None
    }
}

/// Evaluates Microphone permission before entering `Recording`.
/// Returns `Ok(())` when authorized, or `Err((hud_message, generation))` when missing,
/// transitioning an idle tracker to `Error` so the HUD displays immediate feedback and
/// cleanly returns to `Idle` on timer expiry without ever stalling the pipeline.
pub(crate) fn preflight_microphone_for_recording(
    tracker: &PipelineStateTracker,
    mic_status: &str,
    lang: ResolvedUiLanguage,
) -> Result<(), (&'static str, Option<u64>)> {
    if let Some(msg) = macos::microphone_missing_message_for(mic_status, lang) {
        let gen = tracker.try_enter_preflight_error();
        return Err((msg, gen));
    }
    Ok(())
}

/// RAII guard that guarantees any async pipeline task returns the state to `Idle`
/// on early return, timeout, error, or panic unless explicitly disarmed.
struct ProcessingGuard {
    app: AppHandle,
    active: bool,
}

impl ProcessingGuard {
    fn new(app: AppHandle) -> Self {
        Self { app, active: true }
    }

    fn disarm(&mut self) {
        self.active = false;
    }
}

impl Drop for ProcessingGuard {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let st = self.app.state::<AppState>();
        if matches!(
            st.current_phase(),
            PipelinePhase::Recording | PipelinePhase::Transcribing | PipelinePhase::Cleaning
        ) {
            st.set_phase(&self.app, PipelinePhase::Idle, None, None, None, None, None);
        }
    }
}

pub struct ActiveDownload {
    pub model_id: String,
    pub cancel: Arc<AtomicBool>,
}

pub struct AppState {
    pub config: Arc<RwLock<AppConfig>>,
    pub config_path: PathBuf,
    pub models_dir: PathBuf,
    pub capturer: Arc<AudioCapturer>,
    pub whisper: Arc<WhisperEngine>,
    pub tracker: Arc<PipelineStateTracker>,
    pub hud_vis_gen: Arc<AtomicU64>,
    pub history: Arc<Mutex<VecDeque<DictationRecord>>>,
    pub last_injection: Arc<Mutex<Option<LastInjection>>>,
    pub active_download: Arc<Mutex<Option<ActiveDownload>>>,
    pub hotkey_manager: Mutex<Option<Arc<GlobalHotkeyManager>>>,
}

impl AppState {
    pub fn snapshot_config(&self) -> AppConfig {
        self.config.read().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn resolved_ui_language(&self) -> ResolvedUiLanguage {
        let cfg = self.snapshot_config();
        cfg.ui_language.resolve(&macos::preferred_languages())
    }

    pub fn current_phase(&self) -> PipelinePhase {
        self.tracker.current_phase()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_phase(
        &self,
        app: &AppHandle,
        phase: PipelinePhase,
        message: Option<String>,
        message_code: Option<String>,
        preview: Option<String>,
        duration_ms: Option<u64>,
        cleanup_source: Option<CleanupSource>,
    ) -> u64 {
        let gen = self.tracker.transition(phase);
        self.broadcast_phase(
            app,
            phase,
            message,
            message_code,
            preview,
            duration_ms,
            cleanup_source,
            false,
        );
        gen
    }

    /// Resets immediately to `Idle` and hides the HUD without waiting for a fade timer
    /// (used for silence/short-tap aborts so the HUD never lingers or flashes).
    pub fn abort_to_idle(&self, app: &AppHandle) {
        let _ = self.tracker.transition(PipelinePhase::Idle);
        self.broadcast_phase(app, PipelinePhase::Idle, None, None, None, None, None, true);
    }

    #[allow(clippy::too_many_arguments)]
    fn broadcast_phase(
        &self,
        app: &AppHandle,
        phase: PipelinePhase,
        message: Option<String>,
        message_code: Option<String>,
        preview: Option<String>,
        duration_ms: Option<u64>,
        cleanup_source: Option<CleanupSource>,
        immediate_hide: bool,
    ) {
        let cfg = self.snapshot_config();
        let ui_language = cfg.ui_language.resolve(&macos::preferred_languages());
        let payload = PipelineStateEvent {
            phase,
            message,
            message_code,
            preview,
            duration_ms,
            cleanup_source,
            hotkey_cap: cfg.hotkey.short_cap_for(ui_language).to_string(),
            hud_idle_mode: cfg.hud_idle_mode,
            ui_language,
        };
        let _ = app.emit("pipeline-state", payload);
        sync_hud_visibility(app, phase, cfg.hud_idle_mode, immediate_hide);
    }

    pub fn push_history(&self, app: &AppHandle, record: DictationRecord) {
        if let Ok(mut guard) = self.history.lock() {
            guard.push_front(record.clone());
            while guard.len() > MAX_HISTORY {
                guard.pop_back();
            }
        }
        let _ = app.emit("dictation-recorded", record);
    }

    fn is_hotkey_still_held(&self) -> bool {
        self.hotkey_manager
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|m| m.is_key_held()))
            .unwrap_or(true)
    }
}

fn sync_hud_visibility(
    app: &AppHandle,
    phase: PipelinePhase,
    idle_mode: HudIdleMode,
    immediate_hide: bool,
) {
    let Some(hud) = app.get_webview_window("hud") else {
        return;
    };

    let vis_gen = app
        .state::<AppState>()
        .hud_vis_gen
        .fetch_add(1, Ordering::SeqCst)
        + 1;

    if phase != PipelinePhase::Idle || idle_mode == HudIdleMode::MinimalBar {
        macos::show_hud_no_focus(&hud);
        return;
    }

    if immediate_hide {
        macos::hide_hud_window(&hud);
        return;
    }

    // Idle + Hidden after Done/Error: allow brief CSS fade-out, guarded by generation
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(180)).await;
        let st = app_clone.state::<AppState>();
        if st.hud_vis_gen.load(Ordering::SeqCst) == vis_gen
            && st.current_phase() == PipelinePhase::Idle
            && st.snapshot_config().hud_idle_mode == HudIdleMode::Hidden
        {
            if let Some(hud_win) = app_clone.get_webview_window("hud") {
                macos::hide_hud_window(&hud_win);
            }
        }
    });
}

fn begin_recording(app: &AppHandle, from_hold_hotkey: bool) -> Result<(), String> {
    let state = app.state::<AppState>();
    let cfg = state.snapshot_config();
    let ui_lang = state.resolved_ui_language();

    // Check Microphone authorization first so pressing the global hotkey without Mic access
    // ALWAYS shows clear HUD feedback instead of failing silently or recording all-zero silence.
    let mic_status = macos::microphone_authorization_status();
    if let Err((msg, maybe_gen)) =
        preflight_microphone_for_recording(&state.tracker, &mic_status, ui_lang)
    {
        if let Some(gen) = maybe_gen {
            state.broadcast_phase(
                app,
                PipelinePhase::Error,
                Some(msg.to_string()),
                Some("mic_permission_required".to_string()),
                None,
                None,
                None,
                false,
            );
            schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(2800));
        }
        return Err(msg.to_string());
    }

    // If the user already released the hold key before we even started opening CoreAudio, skip cleanly.
    if from_hold_hotkey && cfg.trigger_mode == TriggerMode::Hold && !state.is_hotkey_still_held() {
        return Ok(());
    }

    if !state.tracker.try_begin_recording() {
        return Ok(());
    }

    let model_path = cfg.resolved_model_path(&state.models_dir);
    if !model_path.exists() {
        let msg = match ui_lang {
            ResolvedUiLanguage::En => "Download a Whisper model in Settings first".to_string(),
            ResolvedUiLanguage::Es => {
                "Descarga un modelo Whisper en Ajustes antes de dictar".to_string()
            }
        };
        let gen = state.set_phase(
            app,
            PipelinePhase::Error,
            Some(msg.clone()),
            Some("model_missing".to_string()),
            None,
            None,
            None,
        );
        schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(3200));
        return Err(msg);
    }

    match state.capturer.start(ui_lang) {
        Ok(device_name) => {
            // Re-check after CoreAudio stream warmup: if the user already released the push-to-talk
            // key during warmup, cancel immediately so recording can NEVER get stuck on a quick tap.
            if from_hold_hotkey
                && cfg.trigger_mode == TriggerMode::Hold
                && !state.is_hotkey_still_held()
            {
                state.capturer.cancel();
                state.abort_to_idle(app);
                return Ok(());
            }

            let listening_msg = match ui_lang {
                ResolvedUiLanguage::En => format!("Listening ({device_name})"),
                ResolvedUiLanguage::Es => format!("Escuchando ({device_name})"),
            };
            state.set_phase(
                app,
                PipelinePhase::Recording,
                Some(listening_msg),
                None,
                None,
                None,
                None,
            );
            spawn_level_emitter(app.clone());
            Ok(())
        }
        Err(err) => {
            let gen = state.set_phase(
                app,
                PipelinePhase::Error,
                Some(err.clone()),
                None,
                None,
                None,
                None,
            );
            schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(3200));
            Err(err)
        }
    }
}

fn finish_recording_and_process(app: AppHandle) {
    let state = app.state::<AppState>();
    if state.current_phase() != PipelinePhase::Recording {
        return;
    }

    let ui_lang = state.resolved_ui_language();
    let captured = match state.capturer.stop(ui_lang) {
        Ok(audio) => audio,
        Err(err) => {
            let gen = state.set_phase(
                &app,
                PipelinePhase::Error,
                Some(err),
                None,
                None,
                None,
                None,
            );
            schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(2400));
            return;
        }
    };

    // Gate BEFORE Whisper/Ollama: reject accidental short taps and pure silence immediately
    // without entering Transcribing or flashing the HUD.
    match evaluate_speech_gate(&captured.samples_16k, captured.duration_ms) {
        SpeechGateDecision::TooShort | SpeechGateDecision::Silence => {
            state.abort_to_idle(&app);
            return;
        }
        SpeechGateDecision::Proceed => {}
    }

    let cfg = state.snapshot_config();
    let model_path = cfg.resolved_model_path(&state.models_dir);
    let whisper = Arc::clone(&state.whisper);

    state.set_phase(
        &app,
        PipelinePhase::Transcribing,
        Some(match ui_lang {
            ResolvedUiLanguage::En => "Transcribing…".to_string(),
            ResolvedUiLanguage::Es => "Transcribiendo…".to_string(),
        }),
        None,
        None,
        Some(captured.duration_ms),
        None,
    );

    tauri::async_runtime::spawn(async move {
        // RAII guard: guarantees pipeline NEVER stays stuck outside Idle on any exit or panic.
        let mut guard = ProcessingGuard::new(app.clone());
        let pipeline_start = Instant::now();

        // 1. STT (CPU/Metal blocking work with hard timeout)
        let stt_language = cfg.language;
        let samples = captured.samples_16k;
        let stt_join = tokio::time::timeout(
            STT_TIMEOUT,
            tauri::async_runtime::spawn_blocking(move || {
                whisper.transcribe(&model_path, &samples, stt_language, ui_lang)
            }),
        )
        .await;

        let stt = match stt_join {
            Ok(Ok(Ok(res))) => res,
            Ok(Ok(Err(err))) => {
                let st = app.state::<AppState>();
                let gen =
                    st.set_phase(&app, PipelinePhase::Error, Some(err), None, None, None, None);
                guard.disarm();
                schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(3200));
                return;
            }
            Ok(Err(join_err)) => {
                let st = app.state::<AppState>();
                let msg = match ui_lang {
                    ResolvedUiLanguage::En => format!("Internal STT error: {join_err}"),
                    ResolvedUiLanguage::Es => format!("Error interno STT: {join_err}"),
                };
                let gen =
                    st.set_phase(&app, PipelinePhase::Error, Some(msg), None, None, None, None);
                guard.disarm();
                schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(3000));
                return;
            }
            Err(_elapsed) => {
                let st = app.state::<AppState>();
                let msg = match ui_lang {
                    ResolvedUiLanguage::En => "Transcription timed out".to_string(),
                    ResolvedUiLanguage::Es => "Tiempo de espera agotado al transcribir".to_string(),
                };
                let gen = st.set_phase(
                    &app,
                    PipelinePhase::Error,
                    Some(msg),
                    Some("stt_timeout".to_string()),
                    None,
                    None,
                    None,
                );
                guard.disarm();
                schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(3000));
                return;
            }
        };

        // Post-STT filter: empty, punctuation-only, or Whisper silence hallucinations -> clean Idle
        let sanitized_stt = sanitize_transcript(&stt.text);
        if sanitized_stt.is_empty() {
            let st = app.state::<AppState>();
            st.abort_to_idle(&app);
            guard.disarm();
            return;
        }

        // 2. Cleanup
        if cfg.cleanup_enabled && cfg.cleanup_intensity != CleanupIntensity::None {
            let st = app.state::<AppState>();
            st.set_phase(
                &app,
                PipelinePhase::Cleaning,
                Some(match ui_lang {
                    ResolvedUiLanguage::En => "Cleaning…".to_string(),
                    ResolvedUiLanguage::Es => "Limpiando…".to_string(),
                }),
                None,
                Some(sanitized_stt.clone()),
                None,
                None,
            );
        }

        let cleaned = clean_transcript(
            &sanitized_stt,
            cfg.cleanup_enabled,
            cfg.cleanup_intensity,
            &cfg.ollama_url,
            &cfg.ollama_model,
            ui_lang,
        )
        .await;

        if cleaned.text.trim().is_empty() {
            let st = app.state::<AppState>();
            st.abort_to_idle(&app);
            guard.disarm();
            return;
        }

        // 3. Inject at cursor / clipboard (preserving natural spacing on consecutive dictations)
        let text_to_inject = cleaned.text.clone();
        let auto_paste = cfg.auto_paste;
        let prev_injection = app
            .state::<AppState>()
            .last_injection
            .lock()
            .ok()
            .and_then(|g| g.clone());

        let inject_res = tauri::async_runtime::spawn_blocking(move || {
            let frontmost_pid = macos::frontmost_application_pid();
            let preceding = macos::char_before_focused_cursor();
            let same_app = match (
                frontmost_pid,
                prev_injection.as_ref().and_then(|p| p.app_pid),
            ) {
                (Some(curr), Some(prev)) => curr == prev,
                _ => false,
            };
            let prepend_space = auto_paste
                && should_prepend_space(
                    preceding,
                    prev_injection.as_ref().map(|p| p.text.as_str()),
                    prev_injection.as_ref().map(|p| p.at.elapsed()),
                    same_app,
                    &text_to_inject,
                );
            let res = inject_text(&text_to_inject, auto_paste, prepend_space, ui_lang);
            (res, frontmost_pid)
        })
        .await;

        let (inject_outcome, inject_ms, inject_note, inject_note_code, frontmost_pid) =
            match inject_res {
                Ok((Ok(res), pid)) => (res.outcome, res.elapsed_ms, res.note, res.note_code, pid),
                Ok((Err(err), _)) => {
                    let st = app.state::<AppState>();
                    let gen = st.set_phase(
                        &app,
                        PipelinePhase::Error,
                        Some(err),
                        None,
                        None,
                        None,
                        None,
                    );
                    guard.disarm();
                    schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(3200));
                    return;
                }
                Err(join_err) => {
                    let st = app.state::<AppState>();
                    let msg = match ui_lang {
                        ResolvedUiLanguage::En => format!("Failed to paste text: {join_err}"),
                        ResolvedUiLanguage::Es => format!("Error al inyectar texto: {join_err}"),
                    };
                    let gen = st.set_phase(
                        &app,
                        PipelinePhase::Error,
                        Some(msg),
                        None,
                        None,
                        None,
                        None,
                    );
                    guard.disarm();
                    schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(3000));
                    return;
                }
            };

        let st = app.state::<AppState>();
        if inject_outcome == InjectOutcome::Pasted {
            if let Ok(mut last_guard) = st.last_injection.lock() {
                *last_guard = Some(LastInjection {
                    text: cleaned.text.clone(),
                    at: Instant::now(),
                    app_pid: frontmost_pid,
                });
            }
        }

        let total_ms = pipeline_start.elapsed().as_millis() as u64;
        let process_ms = stt.elapsed_ms + cleaned.elapsed_ms;
        let record = DictationRecord {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            raw_text: sanitized_stt,
            final_text: cleaned.text.clone(),
            cleanup_source: cleaned.source,
            inject_outcome,
            metrics: PipelineMetrics {
                record_ms: captured.duration_ms,
                stt_ms: stt.elapsed_ms,
                cleanup_ms: cleaned.elapsed_ms,
                inject_ms,
                total_ms,
            },
        };

        st.push_history(&app, record);

        let (done_msg, done_code) = match inject_outcome {
            InjectOutcome::Pasted => (
                Some(match ui_lang {
                    ResolvedUiLanguage::En => format!("Pasted · {process_ms} ms"),
                    ResolvedUiLanguage::Es => format!("Pegado · {process_ms} ms"),
                }),
                Some("pasted".to_string()),
            ),
            InjectOutcome::CopiedOnly => (
                inject_note.or_else(|| {
                    Some(match ui_lang {
                        ResolvedUiLanguage::En => "Copied to clipboard".to_string(),
                        ResolvedUiLanguage::Es => "Copiado al portapapeles".to_string(),
                    })
                }),
                inject_note_code.map(str::to_string).or_else(|| Some("copied".to_string())),
            ),
            InjectOutcome::Empty => (None, None),
        };

        let gen = st.set_phase(
            &app,
            PipelinePhase::Done,
            done_msg,
            done_code,
            Some(cleaned.text),
            Some(process_ms),
            Some(cleaned.source),
        );
        guard.disarm();

        schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(1250));
    });
}

fn spawn_level_emitter(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let (phase, level) = {
                let st = app.state::<AppState>();
                (st.current_phase(), st.capturer.current_level())
            };
            if phase != PipelinePhase::Recording {
                let _ = app.emit("audio-level", 0.0f32);
                break;
            }
            let _ = app.emit("audio-level", level);
            tokio::time::sleep(Duration::from_millis(36)).await;
        }
    });
}

fn schedule_reset_to_idle(app: AppHandle, expected_gen: u64, delay: Duration) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(delay).await;
        let st = app.state::<AppState>();
        if st.tracker.reset_to_idle_if_generation(expected_gen) {
            st.broadcast_phase(&app, PipelinePhase::Idle, None, None, None, None, None, false);
        }
    });
}

fn handle_hotkey_event(app: AppHandle, evt: HotkeyEvent) {
    match evt {
        HotkeyEvent::HoldDown => {
            let _ = begin_recording(&app, true);
        }
        HotkeyEvent::HoldUp => {
            finish_recording_and_process(app);
        }
        HotkeyEvent::Toggle => {
            let phase = app.state::<AppState>().current_phase();
            if phase == PipelinePhase::Recording {
                finish_recording_and_process(app);
            } else if matches!(
                phase,
                PipelinePhase::Idle | PipelinePhase::Done | PipelinePhase::Error
            ) {
                let _ = begin_recording(&app, false);
            }
        }
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

// ============================================================================
// Tauri Commands
// ============================================================================

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.snapshot_config()
}

#[tauri::command]
fn get_system_locale() -> SystemLocaleInfo {
    macos::system_locale_info()
}

#[tauri::command]
fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    new_config: AppConfig,
) -> Result<AppConfig, String> {
    let old_cfg = state.snapshot_config();
    let old_model_path = old_cfg.resolved_model_path(&state.models_dir);
    let new_model_path = new_config.resolved_model_path(&state.models_dir);

    new_config.save(&state.config_path)?;
    if let Ok(mut guard) = state.config.write() {
        *guard = new_config.clone();
    }

    if old_model_path != new_model_path {
        state.whisper.invalidate_cache();
    }

    let resolved_lang = new_config.ui_language.resolve(&macos::preferred_languages());
    refresh_tray_menu(&app, resolved_lang);

    // Re-broadcast idle HUD mode, hotkey cap & UI language immediately and sync window visibility
    let phase = state.current_phase();
    state.broadcast_phase(&app, phase, None, None, None, None, None, false);

    Ok(new_config)
}

#[tauri::command]
fn get_pipeline_state(state: State<'_, AppState>) -> PipelineStateEvent {
    let cfg = state.snapshot_config();
    let ui_language = cfg.ui_language.resolve(&macos::preferred_languages());
    PipelineStateEvent {
        phase: state.current_phase(),
        message: None,
        message_code: None,
        preview: None,
        duration_ms: None,
        cleanup_source: None,
        hotkey_cap: cfg.hotkey.short_cap_for(ui_language).to_string(),
        hud_idle_mode: cfg.hud_idle_mode,
        ui_language,
    }
}

#[tauri::command]
fn get_history(state: State<'_, AppState>) -> Vec<DictationRecord> {
    state
        .history
        .lock()
        .map(|g| g.iter().cloned().collect())
        .unwrap_or_default()
}

#[tauri::command]
fn clear_history(state: State<'_, AppState>) {
    if let Ok(mut guard) = state.history.lock() {
        guard.clear();
    }
}

#[tauri::command]
fn list_models(state: State<'_, AppState>) -> Vec<ModelStatus> {
    models::list_models_status(&state.models_dir)
}

#[tauri::command]
async fn download_whisper_model(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: String,
) -> Result<String, String> {
    let cancel_flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut guard) = state.active_download.lock() {
        *guard = Some(ActiveDownload {
            model_id: model_id.clone(),
            cancel: Arc::clone(&cancel_flag),
        });
    }

    let models_dir = state.models_dir.clone();
    let ui_lang = state.resolved_ui_language();
    let res =
        models::download_model(app.clone(), models_dir, model_id.clone(), cancel_flag, ui_lang)
            .await;

    if let Ok(mut guard) = state.active_download.lock() {
        *guard = None;
    }

    let path = res?;

    // Automatically select the downloaded model if none is active yet or user downloaded it
    let mut cfg = state.snapshot_config();
    cfg.model_id = model_id;
    cfg.custom_model_path = None;
    let _ = cfg.save(&state.config_path);
    if let Ok(mut guard) = state.config.write() {
        *guard = cfg;
    }
    state.whisper.invalidate_cache();

    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn cancel_model_download(state: State<'_, AppState>) {
    if let Ok(guard) = state.active_download.lock() {
        if let Some(active) = guard.as_ref() {
            active.cancel.store(true, Ordering::Relaxed);
        }
    }
}

#[tauri::command]
fn delete_model(
    state: State<'_, AppState>,
    model_id: String,
) -> Result<DeleteModelResult, String> {
    let ui_lang = state.resolved_ui_language();
    let pipeline_busy = matches!(
        state.current_phase(),
        PipelinePhase::Recording | PipelinePhase::Transcribing | PipelinePhase::Cleaning
    );
    let active_download_id = state
        .active_download
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|d| d.model_id.clone()));

    let mut cfg = state.snapshot_config();
    let result = models::delete_model_and_reconcile(
        &state.models_dir,
        &state.config_path,
        &mut cfg,
        &model_id,
        active_download_id.as_deref(),
        pipeline_busy,
        ui_lang,
        |target_path, was_active| {
            if was_active {
                state.whisper.invalidate_cache();
            } else {
                state.whisper.invalidate_if_path(target_path);
            }
        },
    )?;

    if let Ok(mut guard) = state.config.write() {
        *guard = result.config.clone();
    }

    Ok(result)
}

#[tauri::command]
fn get_permissions(state: State<'_, AppState>) -> PermissionsStatus {
    let accessibility = macos::is_accessibility_trusted();
    let hotkey_active = state
        .hotkey_manager
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|m| m.try_arm()))
        .unwrap_or(false);

    PermissionsStatus {
        microphone: macos::microphone_authorization_status(),
        accessibility,
        hotkey_active,
    }
}

#[tauri::command]
fn request_accessibility_permission() -> bool {
    macos::prompt_accessibility_permission()
}

#[tauri::command]
async fn request_microphone_permission() -> Result<String, String> {
    Ok(macos::request_microphone_access().await)
}

#[tauri::command]
async fn request_microphone_probe() -> Result<String, String> {
    Ok(macos::request_microphone_access().await)
}

#[tauri::command]
fn open_system_settings(state: State<'_, AppState>, pane: String) -> Result<(), String> {
    macos::open_privacy_pane(&pane, state.resolved_ui_language())
}

#[tauri::command]
async fn get_ollama_status(state: State<'_, AppState>) -> Result<OllamaStatus, String> {
    let cfg = state.snapshot_config();
    Ok(check_ollama_status(&cfg.ollama_url).await)
}

#[tauri::command]
async fn test_cleanup(
    state: State<'_, AppState>,
    sample_text: String,
    intensity: Option<CleanupIntensity>,
) -> Result<CleanupResult, String> {
    let cfg = state.snapshot_config();
    let ui_lang = state.resolved_ui_language();
    Ok(clean_transcript(
        &sample_text,
        true,
        intensity.unwrap_or(cfg.cleanup_intensity),
        &cfg.ollama_url,
        &cfg.ollama_model,
        ui_lang,
    )
    .await)
}

#[tauri::command]
fn start_dictation(app: AppHandle) -> Result<(), String> {
    begin_recording(&app, false)
}

#[tauri::command]
fn stop_dictation(app: AppHandle) {
    finish_recording_and_process(app);
}

#[tauri::command]
fn cancel_dictation(app: AppHandle, state: State<'_, AppState>) {
    state.capturer.cancel();
    state.abort_to_idle(&app);
}

#[tauri::command]
fn copy_text_to_clipboard(state: State<'_, AppState>, text: String) -> Result<(), String> {
    let ui_lang = state.resolved_ui_language();
    let mut cb = arboard::Clipboard::new().map_err(|e| match ui_lang {
        ResolvedUiLanguage::En => format!("Could not access clipboard: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo acceder al portapapeles: {e}"),
    })?;
    cb.set_text(text).map_err(|e| match ui_lang {
        ResolvedUiLanguage::En => format!("Could not copy to clipboard: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo copiar al portapapeles: {e}"),
    })
}

// ============================================================================
// Tray & App Entry
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TrayLabels {
    toggle: &'static str,
    open: &'static str,
    center_hud: &'static str,
    quit: &'static str,
    tooltip: &'static str,
}

fn tray_labels(lang: ResolvedUiLanguage) -> TrayLabels {
    match lang {
        ResolvedUiLanguage::En => TrayLabels {
            toggle: "Start / Stop Dictation",
            open: "Open dicta…",
            center_hud: "Center Floating HUD",
            quit: "Quit dicta",
            tooltip: "dicta — Local dictation",
        },
        ResolvedUiLanguage::Es => TrayLabels {
            toggle: "Iniciar / Detener dictado",
            open: "Abrir dicta…",
            center_hud: "Centrar HUD flotante",
            quit: "Salir de dicta",
            tooltip: "dicta — Dictado local",
        },
    }
}

fn build_tray_menu(
    app: &AppHandle,
    lang: ResolvedUiLanguage,
) -> tauri::Result<Menu<tauri::Wry>> {
    let labels = tray_labels(lang);
    let toggle_item = MenuItem::with_id(app, "toggle", labels.toggle, true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", labels.open, true, None::<&str>)?;
    let hud_item =
        MenuItem::with_id(app, "reposition_hud", labels.center_hud, true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", labels.quit, true, None::<&str>)?;

    Menu::with_items(
        app,
        &[&toggle_item, &settings_item, &hud_item, &sep, &quit_item],
    )
}

fn refresh_tray_menu(app: &AppHandle, lang: ResolvedUiLanguage) {
    let Some(tray) = app.tray_by_id("dicta-tray") else {
        return;
    };
    if let Ok(menu) = build_tray_menu(app, lang) {
        let _ = tray.set_menu(Some(menu));
    }
    let _ = tray.set_tooltip(Some(tray_labels(lang).tooltip));
}

fn setup_tray(app: &tauri::App, lang: ResolvedUiLanguage) -> Result<(), Box<dyn std::error::Error>> {
    let menu = build_tray_menu(app.handle(), lang)?;
    let labels = tray_labels(lang);

    let icon_bytes = include_bytes!("../icons/tray-icon.png");
    let tray_image = Image::from_bytes(icon_bytes)?;

    let _tray = TrayIconBuilder::with_id("dicta-tray")
        .icon(tray_image)
        .icon_as_template(true)
        .tooltip(labels.tooltip)
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => {
                handle_hotkey_event(app.clone(), HotkeyEvent::Toggle);
            }
            "settings" => {
                show_main_window(app);
            }
            "reposition_hud" => {
                if let Some(hud) = app.get_webview_window("hud") {
                    macos::configure_hud_window(&hud);
                    let st = app.state::<AppState>();
                    if st.current_phase() != PipelinePhase::Idle
                        || st.snapshot_config().hud_idle_mode == HudIdleMode::MinimalBar
                    {
                        macos::show_hud_no_focus(&hud);
                    }
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Right,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from(".dicta"));
            let config_path = app_data_dir.join("config.json");
            let models_dir = app_data_dir.join("models");
            let _ = std::fs::create_dir_all(&models_dir);

            let loaded_config = AppConfig::load(&config_path);
            let initial_hud_mode = loaded_config.hud_idle_mode;
            let initial_ui_lang = loaded_config
                .ui_language
                .resolve(&macos::preferred_languages());
            let config_arc = Arc::new(RwLock::new(loaded_config));

            let handle_for_hotkey = app.handle().clone();
            let hotkey_mgr = Arc::new(GlobalHotkeyManager::new(
                Arc::clone(&config_arc),
                move |evt| {
                    handle_hotkey_event(handle_for_hotkey.clone(), evt);
                },
            ));

            let state = AppState {
                config: config_arc,
                config_path,
                models_dir,
                capturer: Arc::new(AudioCapturer::new()),
                whisper: Arc::new(WhisperEngine::new()),
                tracker: Arc::new(PipelineStateTracker::new()),
                hud_vis_gen: Arc::new(AtomicU64::new(0)),
                history: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_HISTORY))),
                last_injection: Arc::new(Mutex::new(None)),
                active_download: Arc::new(Mutex::new(None)),
                hotkey_manager: Mutex::new(Some(hotkey_mgr)),
            };

            app.manage(state);

            if let Some(hud) = app.get_webview_window("hud") {
                macos::configure_hud_window(&hud);
                if initial_hud_mode == HudIdleMode::MinimalBar {
                    macos::show_hud_no_focus(&hud);
                } else {
                    macos::hide_hud_window(&hud);
                }
            }

            // Closing the main settings window hides it so dicta keeps running in the menu bar
            if let Some(main_win) = app.get_webview_window("main") {
                let win_clone = main_win.clone();
                main_win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = win_clone.hide();
                    }
                });
            }

            setup_tray(app, initial_ui_lang)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            get_system_locale,
            save_config,
            get_pipeline_state,
            get_history,
            clear_history,
            list_models,
            download_whisper_model,
            cancel_model_download,
            delete_model,
            get_permissions,
            request_accessibility_permission,
            request_microphone_permission,
            request_microphone_probe,
            open_system_settings,
            get_ollama_status,
            test_cleanup,
            start_dictation,
            stop_dictation,
            cancel_dictation,
            copy_text_to_clipboard,
        ])
        .run(tauri::generate_context!())
        .expect("error while running dicta");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_abort_leaves_tracker_idle_and_allows_immediate_next_dictation() {
        let tracker = PipelineStateTracker::new();

        // First dictation: user holds key, stays silent, releases
        assert!(tracker.try_begin_recording());
        assert_eq!(tracker.current_phase(), PipelinePhase::Recording);

        let silent_audio = vec![0.0005f32; 24_000];
        assert_eq!(
            evaluate_speech_gate(&silent_audio, 1_500),
            SpeechGateDecision::Silence
        );
        // Gate aborts directly to Idle (never enters Transcribing)
        tracker.transition(PipelinePhase::Idle);
        assert_eq!(tracker.current_phase(), PipelinePhase::Idle);

        // Immediate second dictation must succeed without blocking
        assert!(tracker.try_begin_recording());
        assert_eq!(tracker.current_phase(), PipelinePhase::Recording);
    }

    #[test]
    fn empty_or_blank_audio_stt_resets_to_idle_and_allows_recovery() {
        let tracker = PipelineStateTracker::new();
        assert!(tracker.try_begin_recording());
        tracker.transition(PipelinePhase::Transcribing);

        // While actively transcribing, duplicate begin is rejected
        assert!(!tracker.try_begin_recording());

        // Whisper returns [BLANK_AUDIO] -> sanitized empty -> transitions back to Idle
        assert!(sanitize_transcript("  [BLANK_AUDIO]  ").is_empty());
        tracker.transition(PipelinePhase::Idle);
        assert_eq!(tracker.current_phase(), PipelinePhase::Idle);

        // User can dictate again right away
        assert!(tracker.try_begin_recording());
        assert_eq!(tracker.current_phase(), PipelinePhase::Recording);
    }

    #[test]
    fn stale_reset_timer_does_not_clobber_new_recording_after_error_or_done() {
        let tracker = PipelineStateTracker::new();
        assert!(tracker.try_begin_recording());

        // First run ends in Error with a scheduled reset for `err_gen`
        let err_gen = tracker.transition(PipelinePhase::Error);
        assert_eq!(tracker.current_phase(), PipelinePhase::Error);

        // User immediately starts a new dictation before the error timer fires
        assert!(tracker.try_begin_recording());
        assert_eq!(tracker.current_phase(), PipelinePhase::Recording);

        // Old error reset timer fires late: must NOT reset the active Recording!
        assert!(!tracker.reset_to_idle_if_generation(err_gen));
        assert_eq!(tracker.current_phase(), PipelinePhase::Recording);

        // Current run finishes cleanly and its own timer DOES reset to Idle
        let done_gen = tracker.transition(PipelinePhase::Done);
        assert!(tracker.reset_to_idle_if_generation(done_gen));
        assert_eq!(tracker.current_phase(), PipelinePhase::Idle);
    }

    #[test]
    fn hotkey_without_microphone_permission_reports_error_and_returns_cleanly_to_idle() {
        let tracker = PipelineStateTracker::new();

        for status in ["not_determined", "denied", "restricted", "unknown"] {
            let err_es = preflight_microphone_for_recording(&tracker, status, ResolvedUiLanguage::Es)
                .expect_err("non-authorized microphone status must fail preflight");
            assert_eq!(err_es.0, "Falta permiso de Micrófono");
            let gen = err_es.1.expect("idle tracker must receive an error generation");
            // Pipeline must show Error feedback, NEVER enter Recording
            assert_eq!(tracker.current_phase(), PipelinePhase::Error);

            // Reset timer returns cleanly to Idle so the pipeline never stalls
            assert!(tracker.reset_to_idle_if_generation(gen));
            assert_eq!(tracker.current_phase(), PipelinePhase::Idle);

            // English UI gets localized English HUD notice
            let err_en = preflight_microphone_for_recording(&tracker, status, ResolvedUiLanguage::En)
                .expect_err("non-authorized microphone status must fail preflight in EN");
            assert_eq!(err_en.0, "Microphone permission required");
            let gen_en = err_en.1.expect("idle tracker must receive an error generation");
            assert!(tracker.reset_to_idle_if_generation(gen_en));
            assert_eq!(tracker.current_phase(), PipelinePhase::Idle);
        }

        // Once authorized, preflight passes and recording starts immediately
        assert!(
            preflight_microphone_for_recording(&tracker, "authorized", ResolvedUiLanguage::En)
                .is_ok()
        );
        assert!(tracker.try_begin_recording());
        assert_eq!(tracker.current_phase(), PipelinePhase::Recording);
    }

    #[test]
    fn missing_microphone_preflight_does_not_clobber_active_transcription() {
        let tracker = PipelineStateTracker::new();
        assert!(tracker.try_begin_recording());
        tracker.transition(PipelinePhase::Transcribing);

        let err = preflight_microphone_for_recording(&tracker, "denied", ResolvedUiLanguage::En)
            .expect_err("denied mic returns error");
        assert_eq!(err.0, "Microphone permission required");
        // Must not overwrite active Transcribing phase
        assert_eq!(err.1, None);
        assert_eq!(tracker.current_phase(), PipelinePhase::Transcribing);
    }

    #[test]
    fn tray_labels_match_resolved_language() {
        let en = tray_labels(ResolvedUiLanguage::En);
        assert_eq!(en.toggle, "Start / Stop Dictation");
        assert_eq!(en.quit, "Quit dicta");

        let es = tray_labels(ResolvedUiLanguage::Es);
        assert_eq!(es.toggle, "Iniciar / Detener dictado");
        assert_eq!(es.quit, "Salir de dicta");
    }
}
