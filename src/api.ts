import { invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  CleanupIntensity,
  CleanupResult,
  DictationRecord,
  ModelStatus,
  OllamaStatus,
  PermissionsStatus,
  PipelineStateEvent,
} from "./types";

export const api = {
  getConfig: () => invoke<AppConfig>("get_config"),
  saveConfig: (newConfig: AppConfig) => invoke<AppConfig>("save_config", { newConfig }),
  getPipelineState: () => invoke<PipelineStateEvent>("get_pipeline_state"),
  getHistory: () => invoke<DictationRecord[]>("get_history"),
  clearHistory: () => invoke<void>("clear_history"),
  listModels: () => invoke<ModelStatus[]>("list_models"),
  downloadModel: (modelId: string) => invoke<string>("download_whisper_model", { modelId }),
  cancelModelDownload: () => invoke<void>("cancel_model_download"),
  getPermissions: () => invoke<PermissionsStatus>("get_permissions"),
  requestAccessibility: () => invoke<boolean>("request_accessibility_permission"),
  requestMicrophoneProbe: () => invoke<string>("request_microphone_probe"),
  openSystemSettings: (pane: "microphone" | "accessibility" | "input_monitoring") =>
    invoke<void>("open_system_settings", { pane }),
  getOllamaStatus: () => invoke<OllamaStatus>("get_ollama_status"),
  testCleanup: (sampleText: string, intensity?: CleanupIntensity) =>
    invoke<CleanupResult>("test_cleanup", { sampleText, intensity }),
  startDictation: () => invoke<void>("start_dictation"),
  stopDictation: () => invoke<void>("stop_dictation"),
  cancelDictation: () => invoke<void>("cancel_dictation"),
  copyText: (text: string) => invoke<void>("copy_text_to_clipboard", { text }),
};
