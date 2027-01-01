pub mod config;
pub mod hotkey;
pub mod macos;
pub mod models;
pub mod pipeline;
pub mod updater;

use crate::config::{
    AppConfig, CleanupIntensity, CleanupProvider, HudIdleMode, LearnedReplacement,
    ResolvedUiLanguage, TriggerMode,
};
use crate::hotkey::{GlobalHotkeyManager, HotkeyEvent};
use crate::macos::{PermissionsStatus, SystemLocaleInfo};
use crate::models::{DeleteModelResult, ModelStatus};
use crate::pipeline::capture::{
    evaluate_speech_gate, prepare_speech_for_stt, process_raw_capture, AudioCapturer,
    SpeechGateDecision,
};
use crate::pipeline::cleanup::{
    apply_cursor_context_formatting, clean_transcript_for_config,
    system_prompt as cleanup_system_prompt, with_glossary as cleanup_with_glossary, CleanupResult,
    CleanupSource,
};
use crate::pipeline::external_llm::{self, ExternalLlmProbe};
use crate::pipeline::inject::{
    copy_text_only, inject_text, paste_if_clipboard_matches, should_prepend_space, InjectOutcome,
};
use crate::pipeline::learning::learn_replacements;
use crate::pipeline::local_llm;
use crate::pipeline::stt::sanitize_transcript;
use crate::pipeline::stt_engine::{SttEngine, SttRequest};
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

type DownloadSlot = Mutex<Option<ActiveDownload>>;

/// Registers a new download, cancels the one it replaces and returns the flag that stops it.
fn begin_download(slot: &DownloadSlot, model_id: &str) -> Arc<AtomicBool> {
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut active) = slot.lock() {
        let replaced = active.replace(ActiveDownload {
            model_id: model_id.to_string(),
            cancel: Arc::clone(&cancel),
        });
        if let Some(old) = replaced {
            old.cancel.store(true, Ordering::Relaxed);
        }
    }
    cancel
}

/// Frees the slot, unless a newer download has taken it.
fn end_download(slot: &DownloadSlot, cancel: &Arc<AtomicBool>) {
    if let Ok(mut active) = slot.lock() {
        if active.as_ref().is_some_and(|d| Arc::ptr_eq(&d.cancel, cancel)) {
            *active = None;
        }
    }
}

pub struct AppState {
    pub config: Arc<RwLock<AppConfig>>,
    pub config_path: PathBuf,
    pub models_dir: PathBuf,
    pub capturer: Arc<AudioCapturer>,
    pub stt: Arc<SttEngine>,
    pub tracker: Arc<PipelineStateTracker>,
    pub hud_vis_gen: Arc<AtomicU64>,
    pub history: Arc<Mutex<VecDeque<DictationRecord>>>,
    pub last_injection: Arc<Mutex<Option<LastInjection>>>,
    pub active_target: Mutex<Option<macos::target_anchor::DictationTarget>>,
    pub return_watch_gen: Arc<AtomicU64>,
    /// Queues a back-to-back recording request when the user presses the hotkey again
    /// while the previous dictation is still transcribing/cleaning (so rapid 2nd sentences
    /// are never silently dropped). Stores `(queued, from_hold_hotkey)`.
    pub queued_recording: Mutex<Option<bool>>,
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

    // Cancel any previous wait-for-return auto-paste watcher and snapshot the user's
    // intended app/window/tab/input right at dictation start (< 2 ms).
    state.return_watch_gen.fetch_add(1, Ordering::SeqCst);
    let captured_target = macos::target_anchor::capture_dictation_target();
    if let Ok(mut target_guard) = state.active_target.lock() {
        *target_guard = Some(captured_target);
    }

    let model_path = cfg.resolved_model_path(&state.models_dir);
    if !models::is_ready(&state.models_dir, &model_path) {
        let msg = match ui_lang {
            ResolvedUiLanguage::En => "Download a speech model in Settings first".to_string(),
            ResolvedUiLanguage::Es => {
                "Descarga un modelo de voz en Ajustes antes de dictar".to_string()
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
    // Stop CoreAudio and move raw PCM out in < 1 ms (heavy DSP runs asynchronously below
    // so long/noisy recordings never hit the 4 s audio IPC timeout).
    let raw_captured = match state.capturer.stop_raw(ui_lang) {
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

    if raw_captured.stream_errored && raw_captured.raw_samples.is_empty() {
        if let Ok(mut target_guard) = state.active_target.lock() {
            *target_guard = None;
        }
        let msg = match ui_lang {
            ResolvedUiLanguage::En => "Microphone disconnected during recording".to_string(),
            ResolvedUiLanguage::Es => "El micrófono se desconectó durante la grabación".to_string(),
        };
        let gen = state.set_phase(&app, PipelinePhase::Error, Some(msg), None, None, None, None);
        schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(2800));
        return;
    }

    if raw_captured.duration_ms < crate::pipeline::capture::MIN_RECORDING_DURATION_MS
        || raw_captured.raw_samples.is_empty()
    {
        if let Ok(mut target_guard) = state.active_target.lock() {
            *target_guard = None;
        }
        state.abort_to_idle(&app);
        return;
    }

    let anchored_target = state
        .active_target
        .lock()
        .ok()
        .and_then(|mut g| g.take());

    let cfg = state.snapshot_config();
    let model_path = cfg.resolved_model_path(&state.models_dir);
    let glossary_prompt = cfg.whisper_initial_prompt();
    let stt_engine = Arc::clone(&state.stt);
    let duration_ms = raw_captured.duration_ms;

    state.set_phase(
        &app,
        PipelinePhase::Transcribing,
        Some(match ui_lang {
            ResolvedUiLanguage::En => "Transcribing…".to_string(),
            ResolvedUiLanguage::Es => "Transcribiendo…".to_string(),
        }),
        None,
        None,
        Some(duration_ms),
        None,
    );

    tauri::async_runtime::spawn(async move {
        // RAII guard: guarantees pipeline NEVER stays stuck outside Idle on any exit or panic.
        let mut guard = ProcessingGuard::new(app.clone());
        let pipeline_start = Instant::now();

        // Run DSP (in-place high-pass, adaptive RNNoise, anti-aliased resample, speech gate,
        // pause compression) off the audio thread.
        let dsp_res = tauri::async_runtime::spawn_blocking(move || {
            let captured = process_raw_capture(raw_captured);
            let decision = evaluate_speech_gate(&captured.samples_16k, captured.duration_ms);
            if decision != SpeechGateDecision::Proceed {
                return None;
            }
            let prepared = prepare_speech_for_stt(&captured.samples_16k);
            Some((prepared, captured.duration_ms))
        })
        .await
        .ok()
        .flatten();

        let Some((prepared_samples, captured_duration_ms)) = dsp_res else {
            let st = app.state::<AppState>();
            st.abort_to_idle(&app);
            guard.disarm();
            maybe_start_queued_recording(&app);
            return;
        };

        let prev_injection = app
            .state::<AppState>()
            .last_injection
            .lock()
            .ok()
            .and_then(|g| g.clone());

        // Prefer the anchored target's cursor context captured when dictation started
        // (so switching tabs to read mid-dictation never corrupts Whisper's prompt or casing).
        let (frontmost_pid, cursor_ctx) = if let Some(target) = anchored_target.as_ref() {
            if cfg.anchor_target_on_start && target.was_editable {
                (target.pid, target.cursor_context.clone())
            } else {
                tauri::async_runtime::spawn_blocking(|| {
                    (
                        macos::frontmost_application_pid(),
                        macos::focused_cursor_context(),
                    )
                })
                .await
                .unwrap_or_else(|_| (target.pid, target.cursor_context.clone()))
            }
        } else {
            tauri::async_runtime::spawn_blocking(|| {
                (
                    macos::frontmost_application_pid(),
                    macos::focused_cursor_context(),
                )
            })
            .await
            .unwrap_or_else(|_| (None, macos::CursorContext::default()))
        };

        let same_app = match (
            frontmost_pid,
            prev_injection.as_ref().and_then(|p| p.app_pid),
        ) {
            (Some(curr), Some(prev)) => curr == prev,
            _ => false,
        };
        // Keep Whisper's `initial_prompt` strictly scoped to the user's explicit custom
        // glossary words (never previous sentences or cursor text, which bias Whisper's
        // decoder into morphing newly spoken words toward prior context).
        let initial_prompt = glossary_prompt;

        // 1. STT (CPU/Metal blocking work with hard timeout)
        let stt_language = cfg.language;
        let glossary = cfg.custom_words.clone();
        let own_words = cfg.own_words();
        let technical_terms = cfg.fix_technical_terms;
        let samples = prepared_samples;
        let stt_join = tokio::time::timeout(
            STT_TIMEOUT,
            tauri::async_runtime::spawn_blocking(move || {
                stt_engine.transcribe(
                    &model_path,
                    &samples,
                    SttRequest {
                        language: stt_language,
                        ui_lang,
                        initial_prompt: &initial_prompt,
                        glossary: &glossary,
                        own_words: &own_words,
                        technical_terms,
                    },
                )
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

        let cleaned = clean_transcript_for_config(
            &sanitized_stt,
            &cfg,
            &app.state::<AppState>().models_dir,
            None,
            ui_lang,
        )
        .await;

        if cleaned.text.trim().is_empty() {
            let st = app.state::<AppState>();
            st.abort_to_idle(&app);
            guard.disarm();
            return;
        }

        // 3. Inject at cursor / clipboard (preserving target intent, natural spacing & cursor-aware casing)
        let is_code_app = macos::is_code_or_terminal_app(cursor_ctx.bundle_id.as_deref());
        let final_text = apply_cursor_context_formatting(
            &cleaned.text,
            &sanitized_stt,
            &cursor_ctx.preceding_text,
            is_code_app,
            &cfg.custom_words,
        );
        let text_to_inject = final_text.clone();
        let auto_paste = cfg.auto_paste;
        let anchor_target_on_start = cfg.anchor_target_on_start;
        let preceding_initial = cursor_ctx.preceding_char;
        let target_for_inject = anchored_target.clone();

        let inject_res = tauri::async_runtime::spawn_blocking(move || {
            use macos::target_anchor::{resolve_and_restore_target, TargetResolution};

            if !auto_paste {
                let res = inject_text(&text_to_inject, false, false, ui_lang);
                return (res, frontmost_pid, None::<String>);
            }

            let resolution =
                resolve_and_restore_target(target_for_inject.as_ref(), anchor_target_on_start);

            match resolution {
                TargetResolution::PasteAtCurrent | TargetResolution::RestoredAndPaste => {
                    let live_pid = macos::frontmost_application_pid().or(frontmost_pid);
                    let live_preceding = match resolution {
                        TargetResolution::RestoredAndPaste => {
                            let fresh = macos::char_before_focused_cursor();
                            if fresh == macos::CursorPrecedingChar::Unknown {
                                preceding_initial
                            } else {
                                fresh
                            }
                        }
                        _ => preceding_initial,
                    };
                    let live_same_app = match (
                        live_pid,
                        prev_injection.as_ref().and_then(|p| p.app_pid),
                    ) {
                        (Some(curr), Some(prev)) => curr == prev,
                        _ => same_app,
                    };
                    let prepend_space = should_prepend_space(
                        live_preceding,
                        prev_injection.as_ref().map(|p| p.text.as_str()),
                        prev_injection.as_ref().map(|p| p.at.elapsed()),
                        live_same_app,
                        &text_to_inject,
                    );
                    let res = inject_text(&text_to_inject, true, prepend_space, ui_lang);
                    (res, live_pid, None::<String>)
                }
                TargetResolution::WaitForReturn => {
                    let prepend_space = should_prepend_space(
                        preceding_initial,
                        prev_injection.as_ref().map(|p| p.text.as_str()),
                        prev_injection.as_ref().map(|p| p.at.elapsed()),
                        same_app,
                        &text_to_inject,
                    );
                    let note = match ui_lang {
                        ResolvedUiLanguage::En => "Ready · Return to field (⌘V)".to_string(),
                        ResolvedUiLanguage::Es => "Listo · Volvé al campo (⌘V)".to_string(),
                    };
                    match copy_text_only(
                        &text_to_inject,
                        prepend_space,
                        ui_lang,
                        note,
                        "ready_return_to_field",
                    ) {
                        Ok((res, payload)) => (Ok(res), frontmost_pid, Some(payload)),
                        Err(e) => (Err(e), frontmost_pid, None),
                    }
                }
                TargetResolution::CopyOnlyNoField => {
                    let note = match ui_lang {
                        ResolvedUiLanguage::En => "Copied · no active text field".to_string(),
                        ResolvedUiLanguage::Es => "Copiado · sin campo activo".to_string(),
                    };
                    match copy_text_only(
                        &text_to_inject,
                        false,
                        ui_lang,
                        note,
                        "copied_no_field",
                    ) {
                        Ok((res, _)) => (Ok(res), frontmost_pid, None),
                        Err(e) => (Err(e), frontmost_pid, None),
                    }
                }
            }
        })
        .await;

        let (
            inject_outcome,
            inject_ms,
            inject_note,
            inject_note_code,
            frontmost_pid,
            pending_return_payload,
        ) = match inject_res {
            Ok((Ok(res), pid, pending_payload)) => (
                res.outcome,
                res.elapsed_ms,
                res.note,
                res.note_code,
                pid,
                pending_payload,
            ),
            Ok((Err(err), _, _)) => {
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
                    text: final_text.clone(),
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
            final_text: final_text.clone(),
            cleanup_source: cleaned.source,
            inject_outcome,
            metrics: PipelineMetrics {
                record_ms: captured_duration_ms,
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
            Some(final_text.clone()),
            Some(process_ms),
            Some(cleaned.source),
        );
        guard.disarm();

        let reset_delay = if pending_return_payload.is_some() {
            Duration::from_millis(3400)
        } else if inject_note_code == Some("copied_no_field") {
            Duration::from_millis(2400)
        } else {
            Duration::from_millis(1250)
        };
        schedule_reset_to_idle(app.clone(), gen, reset_delay);

        if let (Some(payload), Some(target)) = (pending_return_payload, anchored_target) {
            spawn_return_to_target_watcher(app.clone(), target, payload, final_text, ui_lang);
        }

        // If the user pressed the hotkey again while we were transcribing/cleaning,
        // start their queued follow-up recording immediately without dropping a word.
        maybe_start_queued_recording(&app);
    });
}

fn maybe_start_queued_recording(app: &AppHandle) {
    let st = app.state::<AppState>();
    let queued = st.queued_recording.lock().ok().and_then(|mut g| g.take());
    if let Some(from_hold) = queued {
        if !from_hold || st.is_hotkey_still_held() {
            let _ = begin_recording(app, from_hold);
        }
    }
}

/// Watches briefly (max 10 s, 250 ms cadence, immediately cancelled on new dictation or
/// clipboard change) for the user to return to their anchored window/tab so dicta can
/// auto-paste the held dictation the moment the original input is focused again.
fn spawn_return_to_target_watcher(
    app: AppHandle,
    target: macos::target_anchor::DictationTarget,
    expected_payload: String,
    final_text: String,
    ui_lang: ResolvedUiLanguage,
) {
    let watch_gen = app
        .state::<AppState>()
        .return_watch_gen
        .fetch_add(1, Ordering::SeqCst)
        + 1;

    tauri::async_runtime::spawn(async move {
        for _ in 0..40 {
            tokio::time::sleep(Duration::from_millis(250)).await;

            let st = app.state::<AppState>();
            if st.return_watch_gen.load(Ordering::SeqCst) != watch_gen {
                break;
            }
            if st.current_phase() == PipelinePhase::Recording {
                break;
            }

            let target_clone = target.clone();
            let returned = tauri::async_runtime::spawn_blocking(move || {
                macos::target_anchor::has_returned_to_target(&target_clone)
            })
            .await
            .unwrap_or(false);

            if !returned {
                continue;
            }

            // Re-check generation right before pasting
            if st.return_watch_gen.load(Ordering::SeqCst) != watch_gen {
                break;
            }

            let payload_clone = expected_payload.clone();
            let pasted = tauri::async_runtime::spawn_blocking(move || {
                paste_if_clipboard_matches(&payload_clone, ui_lang)
            })
            .await
            .ok()
            .and_then(Result::ok)
            .unwrap_or(false);

            if pasted {
                let st = app.state::<AppState>();
                if let Ok(mut last_guard) = st.last_injection.lock() {
                    *last_guard = Some(LastInjection {
                        text: final_text.clone(),
                        at: Instant::now(),
                        app_pid: target.pid,
                    });
                }
                let msg = match ui_lang {
                    ResolvedUiLanguage::En => "Pasted".to_string(),
                    ResolvedUiLanguage::Es => "Pegado".to_string(),
                };
                let gen = st.set_phase(
                    &app,
                    PipelinePhase::Done,
                    Some(msg),
                    Some("pasted".to_string()),
                    Some(final_text),
                    None,
                    None,
                );
                schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(1100));
            }
            break;
        }
    });
}

fn spawn_level_emitter(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let (phase, level, stream_errored) = {
                let st = app.state::<AppState>();
                (
                    st.current_phase(),
                    st.capturer.current_level(),
                    st.capturer.has_stream_error(),
                )
            };
            if phase != PipelinePhase::Recording {
                let _ = app.emit("audio-level", 0.0f32);
                break;
            }
            if stream_errored {
                let st = app.state::<AppState>();
                let ui_lang = st.resolved_ui_language();
                st.capturer.cancel();
                let msg = match ui_lang {
                    ResolvedUiLanguage::En => "Microphone disconnected".to_string(),
                    ResolvedUiLanguage::Es => "Micrófono desconectado".to_string(),
                };
                let gen =
                    st.set_phase(&app, PipelinePhase::Error, Some(msg), None, None, None, None);
                schedule_reset_to_idle(app.clone(), gen, Duration::from_millis(2600));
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
    let st = app.state::<AppState>();
    let phase = st.current_phase();
    match evt {
        HotkeyEvent::HoldDown => {
            if matches!(phase, PipelinePhase::Transcribing | PipelinePhase::Cleaning) {
                if let Ok(mut q) = st.queued_recording.lock() {
                    *q = Some(true);
                }
            } else {
                let _ = begin_recording(&app, true);
            }
        }
        HotkeyEvent::HoldUp => {
            if let Ok(mut q) = st.queued_recording.lock() {
                if *q == Some(true) {
                    *q = None;
                }
            }
            finish_recording_and_process(app);
        }
        HotkeyEvent::Toggle => {
            if phase == PipelinePhase::Recording {
                finish_recording_and_process(app);
            } else if matches!(phase, PipelinePhase::Transcribing | PipelinePhase::Cleaning) {
                if let Ok(mut q) = st.queued_recording.lock() {
                    *q = Some(false);
                }
            } else if matches!(
                phase,
                PipelinePhase::Idle | PipelinePhase::Done | PipelinePhase::Error
            ) {
                let _ = begin_recording(&app, false);
            }
        }
        HotkeyEvent::Cancel => {
            if let Ok(mut q) = st.queued_recording.lock() {
                *q = None;
            }
            if phase == PipelinePhase::Recording {
                st.capturer.cancel();
                if let Ok(mut target_guard) = st.active_target.lock() {
                    *target_guard = None;
                }
                st.abort_to_idle(&app);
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
    let old_cleanup_path = old_cfg.resolved_cleanup_model_path(&state.models_dir);
    let new_cleanup_path = new_config.resolved_cleanup_model_path(&state.models_dir);

    new_config.save(&state.config_path)?;
    if let Ok(mut guard) = state.config.write() {
        *guard = new_config.clone();
    }

    if old_model_path != new_model_path {
        state.stt.invalidate_cache();
        if new_model_path.is_file() {
            let stt_warm = Arc::clone(&state.stt);
            let stt_path = new_model_path.clone();
            tauri::async_runtime::spawn_blocking(move || stt_warm.preload(&stt_path));
        }
    }

    // Mutually exclusive resource discipline: when the user switches to an external
    // server, rules-only mode, or disables cleanup, immediately unload any resident
    // in-app GGUF so unified RAM is never held by two LLM runtimes at once.
    let was_in_app = old_cfg.should_use_in_app_llm();
    let use_in_app = new_config.should_use_in_app_llm();
    if !use_in_app {
        if was_in_app || local_llm::is_loaded() {
            tauri::async_runtime::spawn_blocking(local_llm::unload_any);
        }
    } else {
        let model_changed = old_cleanup_path != new_cleanup_path;
        let prompt_changed = old_cfg.cleanup_intensity != new_config.cleanup_intensity
            || old_cfg.custom_words != new_config.custom_words;
        if !was_in_app || model_changed || prompt_changed {
            let old_p = if model_changed {
                Some(old_cleanup_path.clone())
            } else {
                None
            };
            let warm_path = new_cleanup_path.clone();
            let warm_prompt = cleanup_with_glossary(
                cleanup_system_prompt(new_config.cleanup_intensity),
                &new_config.custom_words,
            );
            tauri::async_runtime::spawn_blocking(move || {
                if let Some(p) = old_p {
                    local_llm::unload(&p);
                }
                if warm_path.is_file() {
                    local_llm::preload_with_prompt(&warm_path, warm_prompt);
                }
            });
        }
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

#[derive(serde::Serialize)]
pub struct LearningResult {
    pub config: AppConfig,
    pub record: DictationRecord,
    pub learned: Vec<LearnedReplacement>,
}

/// Stores a correction made by the user in the History tab. Only single-word
/// substitutions are learned; the edited text itself also replaces that
/// history entry so the next dictation can be compared against it.
#[tauri::command]
fn learn_from_correction(
    state: State<'_, AppState>,
    record_id: String,
    edited_text: String,
) -> Result<LearningResult, String> {
    let edited = edited_text.trim();
    if edited.is_empty() {
        return Err(match state.resolved_ui_language() {
            ResolvedUiLanguage::En => "Edited text is empty".to_string(),
            ResolvedUiLanguage::Es => "El texto editado está vacío".to_string(),
        });
    }

    let raw_text = {
        let guard = state.history.lock().map_err(|_| {
            match state.resolved_ui_language() {
                ResolvedUiLanguage::En => "History lock poisoned",
                ResolvedUiLanguage::Es => "Historial bloqueado internamente",
            }
            .to_string()
        })?;
        guard
            .iter()
            .find(|r| r.id == record_id)
            .map(|r| r.raw_text.clone())
            .ok_or_else(|| match state.resolved_ui_language() {
                ResolvedUiLanguage::En => "History entry not found".to_string(),
                ResolvedUiLanguage::Es => "Entrada del historial no encontrada".to_string(),
            })?
    };

    let pairs = learn_replacements(&raw_text, edited);
    let mut cfg = state.snapshot_config();
    for pair in &pairs {
        cfg.add_learned_replacement(&pair.from, &pair.to);
    }
    cfg.save(&state.config_path)?;
    if let Ok(mut guard) = state.config.write() {
        *guard = cfg.clone();
    }

    let mut record = {
        let guard = state.history.lock().map_err(|_| {
            match state.resolved_ui_language() {
                ResolvedUiLanguage::En => "History lock poisoned",
                ResolvedUiLanguage::Es => "Historial bloqueado internamente",
            }
            .to_string()
        })?;
        guard
            .iter()
            .find(|r| r.id == record_id)
            .cloned()
            .ok_or_else(|| match state.resolved_ui_language() {
                ResolvedUiLanguage::En => "History entry not found".to_string(),
                ResolvedUiLanguage::Es => "Entrada del historial no encontrada".to_string(),
            })?
    };
    record.final_text = edited.to_string();
    if let Ok(mut guard) = state.history.lock() {
        if let Some(existing) = guard.iter_mut().find(|r| r.id == record_id) {
            *existing = record.clone();
        }
    }

    Ok(LearningResult {
        config: cfg,
        record,
        learned: pairs,
    })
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
    let chosen_before = state.snapshot_config();
    let cancel_flag = begin_download(&state.active_download, &model_id);

    let models_dir = state.models_dir.clone();
    let ui_lang = state.resolved_ui_language();
    let res = models::download_model(
        app.clone(),
        models_dir,
        model_id.clone(),
        Arc::clone(&cancel_flag),
        ui_lang,
    )
    .await;
    end_download(&state.active_download, &cancel_flag);

    let path = res?;

    // Use the new model, unless the user picked another one while it was downloading.
    if let Ok(mut cfg) = state.config.write() {
        if cfg.select_downloaded(&model_id, &chosen_before) {
            let _ = cfg.save(&state.config_path);
            state.stt.invalidate_cache();
        }
    }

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
                state.stt.invalidate_cache();
            } else {
                state.stt.invalidate_if_path(target_path);
            }
        },
    )?;

    if let Ok(mut guard) = state.config.write() {
        *guard = result.config.clone();
    }

    Ok(result)
}

#[tauri::command]
fn list_cleanup_models(state: State<'_, AppState>) -> Vec<ModelStatus> {
    models::list_cleanup_models_status(&state.models_dir)
}

#[tauri::command]
async fn download_cleanup_model(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: String,
) -> Result<String, String> {
    let cancel_flag = begin_download(&state.active_download, &model_id);

    let models_dir = state.models_dir.clone();
    let ui_lang = state.resolved_ui_language();
    let res = models::download_model(
        app.clone(),
        models_dir,
        model_id.clone(),
        Arc::clone(&cancel_flag),
        ui_lang,
    )
    .await;
    end_download(&state.active_download, &cancel_flag);

    let path = res?;

    let mut cfg = state.snapshot_config();
    cfg.cleanup_provider = CleanupProvider::InApp;
    cfg.cleanup_model_id = model_id;
    cfg.custom_cleanup_model_path = None;
    let _ = cfg.save(&state.config_path);
    let warm_prompt = cleanup_with_glossary(
        cleanup_system_prompt(cfg.cleanup_intensity),
        &cfg.custom_words,
    );
    if let Ok(mut guard) = state.config.write() {
        *guard = cfg;
    }

    // Load the freshly downloaded GGUF now, so the first dictation after the
    // download doesn't pay the model-load cost.
    let warm_path = path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        local_llm::preload_with_prompt(&warm_path, warm_prompt);
    });

    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn delete_cleanup_model(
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
    let result = models::delete_cleanup_model_and_reconcile(
        &state.models_dir,
        &state.config_path,
        &mut cfg,
        &model_id,
        active_download_id.as_deref(),
        pipeline_busy,
        ui_lang,
        |target_path, was_active| {
            if was_active {
                crate::pipeline::local_llm::unload(target_path);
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
async fn detect_external_llm_servers() -> Vec<ExternalLlmProbe> {
    external_llm::detect_local_servers().await
}

#[tauri::command]
async fn probe_external_llm_server(
    url: String,
    api_key: Option<String>,
) -> ExternalLlmProbe {
    external_llm::probe_server(&url, api_key.as_deref().unwrap_or("")).await
}

#[tauri::command]
async fn test_cleanup(
    state: State<'_, AppState>,
    sample_text: String,
    intensity: Option<CleanupIntensity>,
) -> Result<CleanupResult, String> {
    let cfg = state.snapshot_config();
    let ui_lang = state.resolved_ui_language();
    Ok(clean_transcript_for_config(
        &sample_text,
        &cfg,
        &state.models_dir,
        Some(intensity.unwrap_or(cfg.cleanup_intensity)),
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
fn get_app_meta() -> updater::AppMeta {
    updater::current_app_meta()
}

#[tauri::command]
async fn check_github_latest_release() -> Result<updater::ReleaseCheckResult, String> {
    updater::check_github_latest_release().await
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
            open: "Open Dicta…",
            center_hud: "Center Floating HUD",
            quit: "Quit Dicta",
            tooltip: "Dicta — Local dictation",
        },
        ResolvedUiLanguage::Es => TrayLabels {
            toggle: "Iniciar / Detener dictado",
            open: "Abrir Dicta…",
            center_hud: "Centrar HUD flotante",
            quit: "Salir de Dicta",
            tooltip: "Dicta — Dictado local",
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
    // whisper.cpp and llama.cpp link separate ggml Metal backends whose
    // residency-set bookkeeping collides at process exit. Both honor this
    // variable; short correction prompts don't need residency sets.
    if std::env::var_os("GGML_METAL_NO_RESIDENCY").is_none() {
        std::env::set_var("GGML_METAL_NO_RESIDENCY", "1");
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from(".dicta"));
            let config_path = app_data_dir.join("config.json");
            let models_dir = app_data_dir.join("models");
            let _ = std::fs::create_dir_all(&models_dir);
            models::remove_stale_parts(&models_dir);

            let mut loaded_config = AppConfig::load(&config_path);
            if loaded_config.migrate_tinyasr_choice(&models_dir) {
                let _ = loaded_config.save(&config_path);
            }
            let stt_engine = Arc::new(SttEngine::default());

            // Sequential Metal warmup in ONE background task: warms Whisper first (so
            // dictation is ready fastest without SSD/shader-compilation contention), then
            // warms the in-app GGUF ONLY when `cleanup_provider == InApp`.
            let warm_cfg = loaded_config.clone();
            let warm_models_dir = models_dir.clone();
            let stt_warm = Arc::clone(&stt_engine);
            tauri::async_runtime::spawn_blocking(move || {
                let warm_stt_path = warm_cfg.resolved_model_path(&warm_models_dir);
                if warm_stt_path.is_file() {
                    stt_warm.preload(&warm_stt_path);
                }
                if warm_cfg.should_use_in_app_llm() {
                    let warm_path = warm_cfg.resolved_cleanup_model_path(&warm_models_dir);
                    if warm_path.is_file() {
                        let warm_prompt = cleanup_with_glossary(
                            cleanup_system_prompt(warm_cfg.cleanup_intensity),
                            &warm_cfg.custom_words,
                        );
                        local_llm::preload_with_prompt(&warm_path, warm_prompt);
                    }
                }
            });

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

            // Re-enable CGEventTap automatically whenever the MacBook wakes from sleep.
            let wake_hotkey = Arc::clone(&hotkey_mgr);
            macos::register_wake_observer(move || {
                wake_hotkey.reenable_tap();
            });

            let state = AppState {
                config: config_arc,
                config_path,
                models_dir,
                capturer: Arc::new(AudioCapturer::new()),
                stt: stt_engine,
                tracker: Arc::new(PipelineStateTracker::new()),
                hud_vis_gen: Arc::new(AtomicU64::new(0)),
                history: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_HISTORY))),
                last_injection: Arc::new(Mutex::new(None)),
                active_target: Mutex::new(None),
                return_watch_gen: Arc::new(AtomicU64::new(0)),
                queued_recording: Mutex::new(None),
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
            learn_from_correction,
            list_models,
            download_whisper_model,
            cancel_model_download,
            delete_model,
            list_cleanup_models,
            download_cleanup_model,
            delete_cleanup_model,
            get_permissions,
            request_accessibility_permission,
            request_microphone_permission,
            request_microphone_probe,
            open_system_settings,
            detect_external_llm_servers,
            probe_external_llm_server,
            test_cleanup,
            start_dictation,
            stop_dictation,
            cancel_dictation,
            get_app_meta,
            check_github_latest_release,
            copy_text_to_clipboard,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Dicta");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_download_cannot_free_the_slot_of_a_new_one() {
        let slot = Mutex::new(None);
        let old = begin_download(&slot, "small");
        let new = begin_download(&slot, "small");
        assert!(old.load(Ordering::Relaxed) && !new.load(Ordering::Relaxed));
        end_download(&slot, &old);
        assert!(slot.lock().unwrap().is_some());
        end_download(&slot, &new);
        assert!(slot.lock().unwrap().is_none());
    }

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
        assert_eq!(en.quit, "Quit Dicta");

        let es = tray_labels(ResolvedUiLanguage::Es);
        assert_eq!(es.toggle, "Iniciar / Detener dictado");
        assert_eq!(es.quit, "Salir de Dicta");
    }
}
