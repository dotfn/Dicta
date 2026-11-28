import { invoke } from "@tauri-apps/api/core";
import {
  getBrowserPreferredLanguages,
  readForcedLangFromUrl,
  resolveLanguageFromTags,
} from "./i18n";
import type {
  AppConfig,
  CleanupIntensity,
  CleanupResult,
  DeleteModelResult,
  DictationRecord,
  ModelStatus,
  OllamaStatus,
  PermissionsStatus,
  PipelineStateEvent,
  SystemLocaleInfo,
} from "./types";

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    "__TAURI_INTERNALS__" in window &&
    Boolean((window as unknown as Record<string, unknown>).__TAURI_INTERNALS__)
  );
}

function previewParams(): URLSearchParams | null {
  if (typeof window === "undefined") return null;
  return new URLSearchParams(window.location.search);
}

// Browser-only preview state so the UI can be rendered & audited in Chromium outside Tauri
let previewConfig: AppConfig = {
  hotkey: "right_option",
  trigger_mode: "hold",
  language: "auto",
  model_id: "small",
  custom_model_path: null,
  cleanup_enabled: true,
  cleanup_intensity: "medium",
  ollama_url: "http://127.0.0.1:11434",
  ollama_model: "qwen2.5:3b",
  auto_paste: true,
  hud_idle_mode: "hidden",
  ui_language: readForcedLangFromUrl() ?? "system",
  onboarding_completed:
    previewParams()?.get("view") !== "onboarding",
};

let previewModels: ModelStatus[] = [
  {
    spec: {
      id: "base",
      name: "Whisper Base",
      filename: "ggml-base.bin",
      url: "",
      size_mb: 148,
      summary: "Fastest and lightweight.",
      recommended: false,
    },
    installed: true,
    local_path: "~/Library/Application Support/ai.dotfn.dicta/models/ggml-base.bin",
    actual_size_bytes: 147_951_465,
  },
  {
    spec: {
      id: "small",
      name: "Whisper Small",
      filename: "ggml-small.bin",
      url: "",
      size_mb: 488,
      summary: "Best balance of speed and accuracy.",
      recommended: true,
    },
    installed: true,
    local_path: "~/Library/Application Support/ai.dotfn.dicta/models/ggml-small.bin",
    actual_size_bytes: 487_600_000,
  },
  {
    spec: {
      id: "large-v3-turbo-q5_0",
      name: "Whisper Large v3 Turbo",
      filename: "ggml-large-v3-turbo-q5_0.bin",
      url: "",
      size_mb: 574,
      summary: "Highest accuracy for accents and names.",
      recommended: false,
    },
    installed: false,
    local_path:
      "~/Library/Application Support/ai.dotfn.dicta/models/ggml-large-v3-turbo-q5_0.bin",
    actual_size_bytes: null,
  },
];

let previewHistory: DictationRecord[] = [
  {
    id: "preview-1",
    timestamp: new Date().toISOString(),
    raw_text:
      "um, let's keep the interface clean like lumus control and hide the floating pill when idle",
    final_text:
      "Let's keep the interface clean like Lumus Control and hide the floating pill when idle.",
    cleanup_source: "ollama",
    inject_outcome: "pasted",
    metrics: {
      record_ms: 4120,
      stt_ms: 285,
      cleanup_ms: 190,
      inject_ms: 175,
      total_ms: 650,
    },
  },
  {
    id: "preview-2",
    timestamp: new Date(Date.now() - 120_000).toISOString(),
    raw_text: "revisa dotfn.dev y confirma la versión v1.2 antes de publicar",
    final_text: "Revisa dotfn.dev y confirma la versión v1.2 antes de publicar.",
    cleanup_source: "deterministic",
    inject_outcome: "pasted",
    metrics: {
      record_ms: 2950,
      stt_ms: 210,
      cleanup_ms: 2,
      inject_ms: 175,
      total_ms: 387,
    },
  },
];

export const api = {
  getConfig: async (): Promise<AppConfig> => {
    if (!isTauriRuntime()) return { ...previewConfig };
    return invoke<AppConfig>("get_config");
  },
  getSystemLocale: async (): Promise<SystemLocaleInfo> => {
    if (!isTauriRuntime()) {
      const forced = readForcedLangFromUrl();
      const preferred = forced ? [forced] : getBrowserPreferredLanguages();
      return {
        preferred_languages: preferred,
        resolved: forced ?? resolveLanguageFromTags(preferred),
      };
    }
    return invoke<SystemLocaleInfo>("get_system_locale");
  },
  saveConfig: async (newConfig: AppConfig): Promise<AppConfig> => {
    if (!isTauriRuntime()) {
      previewConfig = { ...newConfig };
      return { ...previewConfig };
    }
    return invoke<AppConfig>("save_config", { newConfig });
  },
  getPipelineState: async (): Promise<PipelineStateEvent> => {
    if (!isTauriRuntime()) {
      const forced = readForcedLangFromUrl();
      const resolved =
        previewConfig.ui_language === "system"
          ? (forced ?? resolveLanguageFromTags(getBrowserPreferredLanguages()))
          : previewConfig.ui_language;
      return {
        phase: "idle",
        message: null,
        message_code: null,
        preview: null,
        duration_ms: null,
        cleanup_source: null,
        hotkey_cap: resolved === "es" ? "⌥ Der" : "⌥ R",
        hud_idle_mode: previewConfig.hud_idle_mode,
        ui_language: resolved,
      };
    }
    return invoke<PipelineStateEvent>("get_pipeline_state");
  },
  getHistory: async (): Promise<DictationRecord[]> => {
    if (!isTauriRuntime()) {
      if (previewParams()?.get("empty") === "1") return [];
      return [...previewHistory];
    }
    return invoke<DictationRecord[]>("get_history");
  },
  clearHistory: async (): Promise<void> => {
    if (!isTauriRuntime()) {
      previewHistory = [];
      return;
    }
    return invoke<void>("clear_history");
  },
  listModels: async (): Promise<ModelStatus[]> => {
    if (!isTauriRuntime()) return previewModels.map((m) => ({ ...m }));
    return invoke<ModelStatus[]>("list_models");
  },
  downloadModel: async (modelId: string): Promise<string> => {
    if (!isTauriRuntime()) {
      previewModels = previewModels.map((m) =>
        m.spec.id === modelId
          ? { ...m, installed: true, actual_size_bytes: m.spec.size_mb * 1024 * 1024 }
          : m,
      );
      previewConfig = { ...previewConfig, model_id: modelId, custom_model_path: null };
      return `/preview/${modelId}.bin`;
    }
    return invoke<string>("download_whisper_model", { modelId });
  },
  cancelModelDownload: async (): Promise<void> => {
    if (!isTauriRuntime()) return;
    return invoke<void>("cancel_model_download");
  },
  deleteModel: async (modelId: string): Promise<DeleteModelResult> => {
    if (!isTauriRuntime()) {
      const target = previewModels.find((m) => m.spec.id === modelId);
      if (!target || !target.installed) {
        throw new Error("Model is not downloaded");
      }
      const freed_bytes = target.actual_size_bytes ?? target.spec.size_mb * 1024 * 1024;
      previewModels = previewModels.map((m) =>
        m.spec.id === modelId ? { ...m, installed: false, actual_size_bytes: null } : m,
      );
      let switched_to_model_id: string | null = null;
      if (!previewConfig.custom_model_path && previewConfig.model_id === modelId) {
        const fallback =
          previewModels.find((m) => m.installed && m.spec.recommended) ??
          previewModels.find((m) => m.installed);
        if (fallback) {
          previewConfig = { ...previewConfig, model_id: fallback.spec.id };
          switched_to_model_id = fallback.spec.id;
        } else {
          previewConfig = { ...previewConfig, model_id: "" };
        }
      }
      return {
        deleted_model_id: modelId,
        freed_bytes,
        switched_to_model_id,
        config: { ...previewConfig },
        models: previewModels.map((m) => ({ ...m })),
      };
    }
    return invoke<DeleteModelResult>("delete_model", { modelId });
  },
  getPermissions: async (): Promise<PermissionsStatus> => {
    if (!isTauriRuntime()) {
      const missingPerms = previewParams()?.get("perms") === "missing";
      return {
        microphone: missingPerms ? "not_determined" : "authorized",
        accessibility: !missingPerms,
        hotkey_active: !missingPerms,
      };
    }
    return invoke<PermissionsStatus>("get_permissions");
  },
  requestAccessibility: async (): Promise<boolean> => {
    if (!isTauriRuntime()) return true;
    return invoke<boolean>("request_accessibility_permission");
  },
  requestMicrophonePermission: async (): Promise<string> => {
    if (!isTauriRuntime()) return "authorized";
    return invoke<string>("request_microphone_permission");
  },
  requestMicrophoneProbe: async (): Promise<string> => {
    if (!isTauriRuntime()) return "authorized";
    return invoke<string>("request_microphone_probe");
  },
  openSystemSettings: async (
    pane: "microphone" | "accessibility" | "input_monitoring",
  ): Promise<void> => {
    if (!isTauriRuntime()) return;
    return invoke<void>("open_system_settings", { pane });
  },
  getOllamaStatus: async (): Promise<OllamaStatus> => {
    if (!isTauriRuntime()) {
      const offline = previewParams()?.get("ollama") === "offline";
      if (offline) {
        return {
          available: false,
          url: "http://127.0.0.1:11434",
          models: [],
          recommended_model: null,
        };
      }
      return {
        available: true,
        url: "http://127.0.0.1:11434",
        models: ["qwen2.5:3b", "llama3.2:3b"],
        recommended_model: "qwen2.5:3b",
      };
    }
    return invoke<OllamaStatus>("get_ollama_status");
  },
  testCleanup: async (
    sampleText: string,
    intensity?: CleanupIntensity,
  ): Promise<CleanupResult> => {
    if (!isTauriRuntime()) {
      return {
        text: sampleText
          .replace(/^(um|uh|eh|este)[,\s.…]+/i, "")
          .trim(),
        source: "deterministic",
        elapsed_ms: 4,
        note: null,
      };
    }
    return invoke<CleanupResult>("test_cleanup", { sampleText, intensity });
  },
  startDictation: async (): Promise<void> => {
    if (!isTauriRuntime()) return;
    return invoke<void>("start_dictation");
  },
  stopDictation: async (): Promise<void> => {
    if (!isTauriRuntime()) return;
    return invoke<void>("stop_dictation");
  },
  cancelDictation: async (): Promise<void> => {
    if (!isTauriRuntime()) return;
    return invoke<void>("cancel_dictation");
  },
  copyText: async (text: string): Promise<void> => {
    if (!isTauriRuntime()) {
      await navigator.clipboard?.writeText(text).catch(() => {});
      return;
    }
    return invoke<void>("copy_text_to_clipboard", { text });
  },
};
