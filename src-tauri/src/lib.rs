pub mod config;
pub mod hotkey;
pub mod macos;
pub mod models;
pub mod pipeline;

use crate::config::{AppConfig, CleanupIntensity, HudIdleMode};
use crate::hotkey::{GlobalHotkeyManager, HotkeyEvent};
use crate::macos::PermissionsStatus;
use crate::models::ModelStatus;
use crate::pipeline::capture::AudioCapturer;
use crate::pipeline::cleanup::{
    check_ollama_status, clean_transcript, CleanupResult, CleanupSource, OllamaStatus,
};
use crate::pipeline::inject::{inject_text, should_prepend_space, InjectOutcome};
use crate::pipeline::stt::WhisperEngine;
use crate::pipeline::{DictationRecord, PipelineMetrics, PipelinePhase, PipelineStateEvent};

use chrono::Utc;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use uuid::Uuid;

const MAX_HISTORY: usize = 20;

#[derive(Debug, Clone)]
pub struct LastInjection {
    pub text: String,
    pub at: Instant,
    pub app_pid: Option<i32>,
}

pub struct AppState {
    pub config: Arc<RwLock<AppConfig>>,
    pub config_path: PathBuf,
    pub models_dir: PathBuf,
    pub capturer: Arc<AudioCapturer>,
    pub whisper: Arc<WhisperEngine>,
    pub phase: Arc<Mutex<PipelinePhase>>,
    pub history: Arc<Mutex<VecDeque<DictationRecord>>>,
    pub last_injection: Arc<Mutex<Option<LastInjection>>>,
    pub download_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    pub hotkey_manager: Mutex<Option<Arc<GlobalHotkeyManager>>>,
}

impl AppState {
    pub fn snapshot_config(&self) -> AppConfig {
        self.config.read().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn current_phase(&self) -> PipelinePhase {
        self.phase
            .lock()
            .map(|g| *g)
            .unwrap_or(PipelinePhase::Idle)
    }

    pub fn set_phase(
        &self,
        app: &AppHandle,
        phase: PipelinePhase,
        message: Option<String>,
        preview: Option<String>,
        duration_ms: Option<u64>,
        cleanup_source: Option<CleanupSource>,
    ) {
        if let Ok(mut guard) = self.phase.lock() {
            *guard = phase;
        }
        let cfg = self.snapshot_config();
        let payload = PipelineStateEvent {
            phase,
            message,
            preview,
            duration_ms,
            cleanup_source,
            hotkey_cap: cfg.hotkey.short_cap().to_string(),
            hud_idle_mode: cfg.hud_idle_mode,
        };
        let _ = app.emit("pipeline-state", payload);
        sync_hud_visibility(app, phase, cfg.hud_idle_mode);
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
}

fn sync_hud_visibility(app: &AppHandle, phase: PipelinePhase, idle_mode: HudIdleMode) {
    let Some(hud) = app.get_webview_window("hud") else {
        return;
    };

    if phase != PipelinePhase::Idle || idle_mode == HudIdleMode::MinimalBar {
        macos::show_hud_no_focus(&hud);
        return;
    }

    // Idle + Hidden: allow CSS fade-out transition to finish before ordering out natively
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let st = app_clone.state::<AppState>();
        if st.current_phase() == PipelinePhase::Idle
            && st.snapshot_config().hud_idle_mode == HudIdleMode::Hidden
        {
            if let Some(hud_win) = app_clone.get_webview_window("hud") {
                macos::hide_hud_window(&hud_win);
            }
        }
    });
}

fn begin_recording(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let current = state.current_phase();
    if matches!(
        current,
        PipelinePhase::Recording | PipelinePhase::Transcribing | PipelinePhase::Cleaning
    ) {
        return Ok(());
    }

    let cfg = state.snapshot_config();
    let model_path = cfg.resolved_model_path(&state.models_dir);
    if !model_path.exists() {
        let msg = "Descarga un modelo Whisper en Ajustes antes de dictar".to_string();
        state.set_phase(
            app,
            PipelinePhase::Error,
            Some(msg.clone()),
            None,
            None,
            None,
        );
        schedule_reset_to_idle(app.clone(), Duration::from_millis(3200));
        return Err(msg);
    }

    match state.capturer.start() {
        Ok(device_name) => {
            state.set_phase(
                app,
                PipelinePhase::Recording,
                Some(format!("Escuchando ({device_name})")),
                None,
                None,
                None,
            );
            spawn_level_emitter(app.clone());
            Ok(())
        }
        Err(err) => {
            state.set_phase(
                app,
                PipelinePhase::Error,
                Some(err.clone()),
                None,
                None,
                None,
            );
            schedule_reset_to_idle(app.clone(), Duration::from_millis(3200));
            Err(err)
        }
    }
}

fn finish_recording_and_process(app: AppHandle) {
    let state = app.state::<AppState>();
    if state.current_phase() != PipelinePhase::Recording {
        return;
    }

    let captured = match state.capturer.stop() {
        Ok(audio) => audio,
        Err(err) => {
            state.set_phase(
                &app,
                PipelinePhase::Error,
                Some(err),
                None,
                None,
                None,
            );
            schedule_reset_to_idle(app.clone(), Duration::from_millis(2600));
            return;
        }
    };

    // Ignore accidental micro-taps under 220ms
    if captured.duration_ms < 220 {
        state.set_phase(&app, PipelinePhase::Idle, None, None, None, None);
        return;
    }

    let cfg = state.snapshot_config();
    let model_path = cfg.resolved_model_path(&state.models_dir);
    let whisper = Arc::clone(&state.whisper);

    state.set_phase(
        &app,
        PipelinePhase::Transcribing,
        Some("Transcribiendo con Metal Whisper…".to_string()),
        None,
        Some(captured.duration_ms),
        None,
    );

    tauri::async_runtime::spawn(async move {
        let pipeline_start = Instant::now();

        // 1. STT (CPU/Metal blocking work offloaded to blocking pool)
        let stt_language = cfg.language;
        let samples = captured.samples_16k;
        let stt_res = tauri::async_runtime::spawn_blocking(move || {
            whisper.transcribe(&model_path, &samples, stt_language)
        })
        .await;

        let stt = match stt_res {
            Ok(Ok(res)) => res,
            Ok(Err(err)) => {
                let st = app.state::<AppState>();
                st.set_phase(&app, PipelinePhase::Error, Some(err), None, None, None);
                schedule_reset_to_idle(app.clone(), Duration::from_millis(3400));
                return;
            }
            Err(join_err) => {
                let st = app.state::<AppState>();
                st.set_phase(
                    &app,
                    PipelinePhase::Error,
                    Some(format!("Error interno STT: {join_err}")),
                    None,
                    None,
                    None,
                );
                schedule_reset_to_idle(app.clone(), Duration::from_millis(3000));
                return;
            }
        };

        if stt.text.trim().is_empty() {
            let st = app.state::<AppState>();
            st.set_phase(
                &app,
                PipelinePhase::Idle,
                Some("Sin voz detectada".to_string()),
                None,
                None,
                None,
            );
            return;
        }

        // 2. Cleanup
        if cfg.cleanup_enabled && cfg.cleanup_intensity != CleanupIntensity::None {
            let st = app.state::<AppState>();
            st.set_phase(
                &app,
                PipelinePhase::Cleaning,
                Some("Puliendo texto…".to_string()),
                Some(stt.text.clone()),
                None,
                None,
            );
        }

        let cleaned = clean_transcript(
            &stt.text,
            cfg.cleanup_enabled,
            cfg.cleanup_intensity,
            &cfg.ollama_url,
            &cfg.ollama_model,
        )
        .await;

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
            let res = inject_text(&text_to_inject, auto_paste, prepend_space);
            (res, frontmost_pid)
        })
        .await;

        let (inject_outcome, inject_ms, inject_note, frontmost_pid) = match inject_res {
            Ok((Ok(res), pid)) => (res.outcome, res.elapsed_ms, res.note, pid),
            Ok((Err(err), _)) => {
                let st = app.state::<AppState>();
                st.set_phase(&app, PipelinePhase::Error, Some(err), None, None, None);
                schedule_reset_to_idle(app.clone(), Duration::from_millis(3200));
                return;
            }
            Err(join_err) => {
                let st = app.state::<AppState>();
                st.set_phase(
                    &app,
                    PipelinePhase::Error,
                    Some(format!("Error al inyectar texto: {join_err}")),
                    None,
                    None,
                    None,
                );
                schedule_reset_to_idle(app.clone(), Duration::from_millis(3000));
                return;
            }
        };

        let st = app.state::<AppState>();
        if inject_outcome == InjectOutcome::Pasted {
            if let Ok(mut guard) = st.last_injection.lock() {
                *guard = Some(LastInjection {
                    text: cleaned.text.clone(),
                    at: Instant::now(),
                    app_pid: frontmost_pid,
                });
            }
        }

        let total_ms = pipeline_start.elapsed().as_millis() as u64;
        let record = DictationRecord {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            raw_text: stt.text,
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

        let done_msg = match inject_outcome {
            InjectOutcome::Pasted => Some(format!(
                "Pegado · {} ms",
                stt.elapsed_ms + cleaned.elapsed_ms
            )),
            InjectOutcome::CopiedOnly => {
                inject_note.or_else(|| Some("Copiado al portapapeles".to_string()))
            }
            InjectOutcome::Empty => None,
        };

        st.set_phase(
            &app,
            PipelinePhase::Done,
            done_msg,
            Some(cleaned.text),
            Some(total_ms),
            Some(cleaned.source),
        );

        schedule_reset_to_idle(app.clone(), Duration::from_millis(1250));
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

fn schedule_reset_to_idle(app: AppHandle, delay: Duration) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(delay).await;
        let st = app.state::<AppState>();
        if matches!(st.current_phase(), PipelinePhase::Done | PipelinePhase::Error) {
            st.set_phase(&app, PipelinePhase::Idle, None, None, None, None);
        }
    });
}

fn handle_hotkey_event(app: AppHandle, evt: HotkeyEvent) {
    match evt {
        HotkeyEvent::HoldDown => {
            let _ = begin_recording(&app);
        }
        HotkeyEvent::HoldUp => {
            finish_recording_and_process(app);
        }
        HotkeyEvent::Toggle => {
            let phase = app.state::<AppState>().current_phase();
            if phase == PipelinePhase::Recording {
                finish_recording_and_process(app);
            } else if phase == PipelinePhase::Idle
                || phase == PipelinePhase::Done
                || phase == PipelinePhase::Error
            {
                let _ = begin_recording(&app);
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
fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    new_config: AppConfig,
) -> Result<AppConfig, String> {
    let old_model_path = state
        .snapshot_config()
        .resolved_model_path(&state.models_dir);
    let new_model_path = new_config.resolved_model_path(&state.models_dir);

    new_config.save(&state.config_path)?;
    if let Ok(mut guard) = state.config.write() {
        *guard = new_config.clone();
    }

    if old_model_path != new_model_path {
        state.whisper.invalidate_cache();
    }

    // Re-broadcast idle HUD mode & hotkey cap immediately and sync window visibility
    let phase = state.current_phase();
    state.set_phase(&app, phase, None, None, None, None);

    Ok(new_config)
}

#[tauri::command]
fn get_pipeline_state(state: State<'_, AppState>) -> PipelineStateEvent {
    let cfg = state.snapshot_config();
    PipelineStateEvent {
        phase: state.current_phase(),
        message: None,
        preview: None,
        duration_ms: None,
        cleanup_source: None,
        hotkey_cap: cfg.hotkey.short_cap().to_string(),
        hud_idle_mode: cfg.hud_idle_mode,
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
    if let Ok(mut guard) = state.download_cancel.lock() {
        *guard = Some(Arc::clone(&cancel_flag));
    }

    let models_dir = state.models_dir.clone();
    let res = models::download_model(app.clone(), models_dir, model_id.clone(), cancel_flag).await;

    if let Ok(mut guard) = state.download_cancel.lock() {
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
    if let Ok(guard) = state.download_cancel.lock() {
        if let Some(flag) = guard.as_ref() {
            flag.store(true, Ordering::Relaxed);
        }
    }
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
fn request_microphone_probe(state: State<'_, AppState>) -> Result<String, String> {
    // Opening a brief CoreAudio input stream prompts macOS Microphone permission if undetermined
    let res = state.capturer.start();
    state.capturer.cancel();
    match res {
        Ok(_) => Ok(macos::microphone_authorization_status()),
        Err(_) => Ok(macos::microphone_authorization_status()),
    }
}

#[tauri::command]
fn open_system_settings(pane: String) -> Result<(), String> {
    macos::open_privacy_pane(&pane)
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
    Ok(clean_transcript(
        &sample_text,
        true,
        intensity.unwrap_or(cfg.cleanup_intensity),
        &cfg.ollama_url,
        &cfg.ollama_model,
    )
    .await)
}

#[tauri::command]
fn start_dictation(app: AppHandle) -> Result<(), String> {
    begin_recording(&app)
}

#[tauri::command]
fn stop_dictation(app: AppHandle) {
    finish_recording_and_process(app);
}

#[tauri::command]
fn cancel_dictation(app: AppHandle, state: State<'_, AppState>) {
    state.capturer.cancel();
    state.set_phase(&app, PipelinePhase::Idle, None, None, None, None);
}

#[tauri::command]
fn copy_text_to_clipboard(text: String) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new()
        .map_err(|e| format!("No se pudo acceder al portapapeles: {e}"))?;
    cb.set_text(text)
        .map_err(|e| format!("No se pudo copiar al portapapeles: {e}"))
}

// ============================================================================
// Tray & App Entry
// ============================================================================

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let toggle_item =
        MenuItem::with_id(app, "toggle", "Iniciar / Detener dictado", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Abrir dicta…", true, None::<&str>)?;
    let hud_item = MenuItem::with_id(
        app,
        "reposition_hud",
        "Centrar HUD flotante",
        true,
        None::<&str>,
    )?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Salir de dicta", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&toggle_item, &settings_item, &hud_item, &sep, &quit_item],
    )?;

    let icon_bytes = include_bytes!("../icons/tray-icon.png");
    let tray_image = Image::from_bytes(icon_bytes)?;

    let _tray = TrayIconBuilder::with_id("dicta-tray")
        .icon(tray_image)
        .icon_as_template(true)
        .tooltip("dicta — Dictado local")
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
                phase: Arc::new(Mutex::new(PipelinePhase::Idle)),
                history: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_HISTORY))),
                last_injection: Arc::new(Mutex::new(None)),
                download_cancel: Arc::new(Mutex::new(None)),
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

            setup_tray(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            get_pipeline_state,
            get_history,
            clear_history,
            list_models,
            download_whisper_model,
            cancel_model_download,
            get_permissions,
            request_accessibility_permission,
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
