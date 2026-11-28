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
  | "ollama"
  | "drift_fallback"
  | "ollama_unavailable_fallback";

export type InjectOutcome = "pasted" | "copied_only" | "empty";

export interface SystemLocaleInfo {
  preferred_languages: string[];
  resolved: ResolvedUiLanguage;
}

export interface AppConfig {
  hotkey: HotkeyChoice;
  trigger_mode: TriggerMode;
  language: LanguageChoice;
  model_id: string;
  custom_model_path: string | null;
  cleanup_enabled: boolean;
  cleanup_intensity: CleanupIntensity;
  ollama_url: string;
  ollama_model: string;
  auto_paste: boolean;
  hud_idle_mode: HudIdleMode;
  ui_language: UiLanguage;
  onboarding_completed: boolean;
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

export interface OllamaStatus {
  available: boolean;
  url: string;
  models: string[];
  recommended_model: string | null;
}

export interface CleanupResult {
  text: string;
  source: CleanupSource;
  elapsed_ms: number;
  note: string | null;
}

export const HOTKEY_CHOICES: HotkeyChoice[] = [
  "right_option",
  "left_option",
  "right_command",
  "right_control",
  "fn_key",
];
