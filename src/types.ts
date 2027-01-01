export type HotkeyChoice =
  | "right_option"
  | "left_option"
  | "right_command"
  | "right_control"
  | "fn_key";

export type TriggerMode = "hold" | "toggle";
export type LanguageChoice = "auto" | "es" | "en";
export type UiLanguage = "system" | "en" | "es";
export type ResolvedUiLanguage = "en" | "es";
export type CleanupIntensity = "none" | "light" | "medium";
export type CleanupProvider = "in_app" | "external_server" | "rules_only";
export type HudIdleMode = "hidden" | "minimal_bar";
export type ThemePreference = "system" | "light" | "dark";

export type PipelinePhase =
  | "idle"
  | "recording"
  | "transcribing"
  | "cleaning"
  | "done"
  | "error";

export type CleanupSource =
  | "raw"
  | "deterministic"
  | "local_model"
  | "local_model_missing"
  | "external_server"
  | "external_server_unavailable"
  | "drift_fallback"
  // Legacy sources kept so old history entries still render.
  | "ollama"
  | "ollama_unavailable_fallback";

export interface ExternalLlmModel {
  id: string;
  loaded: boolean;
}

export interface ExternalLlmProbe {
  reachable: boolean;
  base_url: string;
  server_label: string;
  models: ExternalLlmModel[];
  error: string | null;
}

export type InjectOutcome = "pasted" | "copied_only" | "empty";

export interface SystemLocaleInfo {
  preferred_languages: string[];
  resolved: ResolvedUiLanguage;
}

export interface LearnedReplacement {
  from: string;
  to: string;
}

export interface LearningResult {
  config: AppConfig;
  record: DictationRecord;
  learned: LearnedReplacement[];
}

export type SpeechEngine = "whisper" | "tinyasr";

export const TINYASR_MODEL_ID = "tinyasr-es-en";

/** Catalog id of the model that dictates, or null when it is a custom Whisper file. */
export function activeModelId(config: AppConfig): string | null {
  if (config.speech_engine === "tinyasr") return TINYASR_MODEL_ID;
  return config.custom_model_path ? null : config.model_id;
}

/** Config after picking a catalog model. */
export function withModel(config: AppConfig, modelId: string): AppConfig {
  return modelId === TINYASR_MODEL_ID
    ? { ...config, speech_engine: "tinyasr", tinyasr_offer_dismissed: true }
    : { ...config, speech_engine: "whisper", model_id: modelId, custom_model_path: null };
}

export interface AppConfig {
  hotkey: HotkeyChoice;
  trigger_mode: TriggerMode;
  language: LanguageChoice;
  /** TinyASR is chosen here; `model_id` always names a Whisper model. */
  speech_engine: SpeechEngine;
  model_id: string;
  custom_model_path: string | null;
  cleanup_enabled: boolean;
  cleanup_intensity: CleanupIntensity;
  cleanup_provider: CleanupProvider;
  cleanup_model_id: string;
  custom_cleanup_model_path: string | null;
  external_llm_url: string;
  external_llm_model: string;
  external_llm_api_key: string;
  custom_words: string[];
  learned_replacements: LearnedReplacement[];
  fix_technical_terms: boolean;
  auto_paste: boolean;
  anchor_target_on_start: boolean;
  hud_idle_mode: HudIdleMode;
  ui_language: UiLanguage;
  onboarding_completed: boolean;
  /** Whisper users see one notice about TinyASR, until they try it or say no. */
  tinyasr_offer_dismissed: boolean;
}

export interface PipelineStateEvent {
  phase: PipelinePhase;
  message: string | null;
  message_code?: string | null;
  preview: string | null;
  duration_ms: number | null;
  cleanup_source: CleanupSource | null;
  hotkey_cap: string;
  hud_idle_mode: HudIdleMode;
  ui_language?: ResolvedUiLanguage;
}

export interface PipelineMetrics {
  record_ms: number;
  stt_ms: number;
  cleanup_ms: number;
  inject_ms: number;
  total_ms: number;
}

export interface DictationRecord {
  id: string;
  timestamp: string;
  raw_text: string;
  final_text: string;
  cleanup_source: CleanupSource;
  inject_outcome: InjectOutcome;
  metrics: PipelineMetrics;
}

export interface ModelSpec {
  id: string;
  name: string;
  filename: string;
  url: string;
  size_mb: number;
  summary: string;
  license: string;
  recommended: boolean;
}

export interface ModelStatus {
  spec: ModelSpec;
  installed: boolean;
  local_path: string;
  actual_size_bytes: number | null;
}

export interface DeleteModelResult {
  deleted_model_id: string;
  freed_bytes: number;
  switched_to_model_id: string | null;
  config: AppConfig;
  models: ModelStatus[];
}

export interface DownloadProgressEvent {
  model_id: string;
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
  status: "downloading" | "completed" | "cancelled" | "error";
  message: string | null;
}

export interface PermissionsStatus {
  microphone:
    | "authorized"
    | "not_determined"
    | "denied"
    | "restricted"
    | "unknown"
    | string;
  accessibility: boolean;
  hotkey_active: boolean;
}

export interface CleanupResult {
  text: string;
  source: CleanupSource;
  elapsed_ms: number;
  note: string | null;
}

export type InstallChannel = "homebrew" | "direct" | "dev";

export interface AppMeta {
  version: string;
  install_channel: InstallChannel;
  upgrade_command: string | null;
  releases_url: string;
}

export interface ReleaseCheckResult {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  install_channel: InstallChannel;
  release_url: string;
  upgrade_command: string | null;
  notes: string | null;
}

export const HOTKEY_CHOICES: HotkeyChoice[] = [
  "right_option",
  "left_option",
  "right_command",
  "right_control",
  "fn_key",
];
