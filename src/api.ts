import { invoke } from "@tauri-apps/api/core";
import {
  getBrowserPreferredLanguages,
  readForcedLangFromUrl,
  resolveLanguageFromTags,
} from "./i18n";
import type {
  AppConfig,
  AppMeta,
  CleanupIntensity,
  CleanupResult,
  DeleteModelResult,
  DictationRecord,
  ExternalLlmProbe,
  LearningResult,
  ModelStatus,
  PermissionsStatus,
  PipelineStateEvent,
  ReleaseCheckResult,
  SystemLocaleInfo,
} from "./types";
import { activeModelId, withModel } from "./types";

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

// Matches AppConfig::default() in src-tauri/src/config.rs so the browser
// preview shows the same seed glossary as the real app.
const DEFAULT_CUSTOM_WORDS = [
  "Dicta",
  "Orca",
  "Qwen",
  "Qwen2.5",
  "Whisper",
  "llama.cpp",
  "Metal",
  "GGUF",
  "Hugging Face",
  "Tauri",
  "Apple Silicon",
  "macOS",
  "SwiftUI",
  "Wispr",
  "Spanglish",
  "prompt",
  "fine-tuning",
  "glosario",
  "portapapeles",
  "Ollama",
  "Homebrew",
  "Developer ID",
  "Keychain",
  "large-v3-turbo",
];

// Browser-only preview state so the UI can be rendered & audited in Chromium outside Tauri
const previewNewInstall = previewParams()?.get("view") === "onboarding";
let previewConfig: AppConfig = {
  hotkey: "right_option",
  trigger_mode: "hold",
  language: "auto",
  speech_engine: previewNewInstall ? "tinyasr" : "whisper",
  model_id: "small",
  custom_model_path: null,
  cleanup_enabled: true,
  cleanup_intensity: "medium",
  cleanup_provider: previewNewInstall ? "rules_only" : "in_app",
  cleanup_model_id: "qwen2.5-1.5b-q4_k_m",
  custom_cleanup_model_path: null,
  external_llm_url: "http://127.0.0.1:11434/v1",
  external_llm_model: "",
  external_llm_api_key: "",
  custom_words: [...DEFAULT_CUSTOM_WORDS],
  learned_replacements: [{ from: "qam", to: "Qwen" }],
  fix_technical_terms: true,
  auto_paste: true,
  anchor_target_on_start: true,
  hud_idle_mode: "hidden",
  ui_language: readForcedLangFromUrl() ?? "system",
  onboarding_completed: !previewNewInstall,
  tinyasr_offer_dismissed: previewNewInstall,
};

let previewModels: ModelStatus[] = [
  {
    spec: {
      id: "tinyasr-es-en",
      name: "TinyASR",
      filename: "tinyasr-en-es-it-pt.tzf",
      url: "",
      size_mb: 38,
      summary: "Tiny and very fast, no GPU.",
      license: "Apache-2.0",
      recommended: true,
    },
    installed: false,
    local_path: "~/Library/Application Support/ai.dotfn.dicta/models/tinyasr-en-es-it-pt.tzf",
    actual_size_bytes: null,
  },
  {
    spec: {
      id: "base",
      name: "Whisper Base",
      filename: "ggml-base.bin",
      url: "",
      size_mb: 148,
      summary: "Fastest and lightweight.",
      license: "MIT",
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
      license: "MIT",
      recommended: false,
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
      license: "MIT",
      recommended: false,
    },
    installed: false,
    local_path:
      "~/Library/Application Support/ai.dotfn.dicta/models/ggml-large-v3-turbo-q5_0.bin",
    actual_size_bytes: null,
  },
];

let previewCleanupModels: ModelStatus[] = [
  {
    spec: {
      id: "qwen2.5-0.5b-q4_k_m",
      name: "Qwen2.5 0.5B",
      filename: "Qwen2.5-0.5B-Instruct-Q4_K_M.gguf",
      url: "",
      size_mb: 380,
      summary: "Fastest correction.",
      license: "Apache-2.0",
      recommended: false,
    },
    installed: true,
    local_path: "~/Library/Application Support/ai.dotfn.dicta/models/Qwen2.5-0.5B-Instruct-Q4_K_M.gguf",
    actual_size_bytes: 397_808_192,
  },
  {
    spec: {
      id: "qwen2.5-1.5b-q4_k_m",
      name: "Qwen2.5 1.5B",
      filename: "Qwen2.5-1.5B-Instruct-Q4_K_M.gguf",
      url: "",
      size_mb: 941,
      summary: "Balanced correction.",
      license: "Apache-2.0",
      recommended: true,
    },
    installed: false,
    local_path: "~/Library/Application Support/ai.dotfn.dicta/models/Qwen2.5-1.5B-Instruct-Q4_K_M.gguf",
    actual_size_bytes: null,
  },
  {
    spec: {
      id: "qwen2.5-3b-q4_k_m",
      name: "Qwen2.5 3B",
      filename: "Qwen2.5-3B-Instruct-Q4_K_M.gguf",
      url: "",
      size_mb: 1841,
      summary: "Highest quality correction.",
      license: "Qwen Research (non-commercial)",
      recommended: false,
    },
    installed: false,
    local_path: "~/Library/Application Support/ai.dotfn.dicta/models/Qwen2.5-3B-Instruct-Q4_K_M.gguf",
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
    cleanup_source: "local_model",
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
  learnFromCorrection: async (
    recordId: string,
    editedText: string,
  ): Promise<LearningResult> => {
    if (!isTauriRuntime()) {
      const record = previewHistory.find((r) => r.id === recordId) ?? previewHistory[0];
      const edited = editedText.trim();
      const prior = previewConfig.learned_replacements.filter((p) => p.from !== record.raw_text);
      previewConfig = {
        ...previewConfig,
        learned_replacements: [
          ...prior,
          ...(record.raw_text && edited && record.raw_text !== edited
            ? [{ from: record.raw_text, to: edited }]
            : []),
        ],
      };
      const updated = { ...record, final_text: edited };
      previewHistory = previewHistory.map((r) => (r.id === updated.id ? updated : r));
      return { config: previewConfig, record: updated, learned: previewConfig.learned_replacements };
    }
    return invoke<LearningResult>("learn_from_correction", {
      recordId,
      editedText,
    });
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
      previewConfig = withModel(previewConfig, modelId);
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
      if (activeModelId(previewConfig) === modelId) {
        const fallback =
          previewModels.find((m) => m.installed && m.spec.recommended) ??
          previewModels.find((m) => m.installed);
        if (fallback) {
          previewConfig = withModel(previewConfig, fallback.spec.id);
          switched_to_model_id = fallback.spec.id;
        } else {
          previewConfig = withModel(previewConfig, "");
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
  listCleanupModels: async (): Promise<ModelStatus[]> => {
    if (!isTauriRuntime()) return previewCleanupModels.map((m) => ({ ...m }));
    return invoke<ModelStatus[]>("list_cleanup_models");
  },
  downloadCleanupModel: async (modelId: string): Promise<string> => {
    if (!isTauriRuntime()) {
      previewCleanupModels = previewCleanupModels.map((m) =>
        m.spec.id === modelId
          ? { ...m, installed: true, actual_size_bytes: m.spec.size_mb * 1024 * 1024 }
          : m,
      );
      previewConfig = { ...previewConfig, cleanup_model_id: modelId };
      return `/preview/${modelId}.gguf`;
    }
    return invoke<string>("download_cleanup_model", { modelId });
  },
  deleteCleanupModel: async (modelId: string): Promise<DeleteModelResult> => {
    if (!isTauriRuntime()) {
      const target = previewCleanupModels.find((m) => m.spec.id === modelId);
      if (!target || !target.installed) {
        throw new Error("Model is not downloaded");
      }
      const freed_bytes = target.actual_size_bytes ?? target.spec.size_mb * 1024 * 1024;
      previewCleanupModels = previewCleanupModels.map((m) =>
        m.spec.id === modelId ? { ...m, installed: false, actual_size_bytes: null } : m,
      );
      let switched_to_model_id: string | null = null;
      if (previewConfig.cleanup_model_id === modelId) {
        const fallback =
          previewCleanupModels.find((m) => m.installed && m.spec.recommended) ??
          previewCleanupModels.find((m) => m.installed);
        previewConfig = {
          ...previewConfig,
          cleanup_model_id: fallback?.spec.id ?? "",
        };
        switched_to_model_id = fallback?.spec.id ?? null;
      }
      return {
        deleted_model_id: modelId,
        freed_bytes,
        switched_to_model_id,
        config: { ...previewConfig },
        models: previewCleanupModels.map((m) => ({ ...m })),
      };
    }
    return invoke<DeleteModelResult>("delete_cleanup_model", { modelId });
  },
  detectExternalLlmServers: async (): Promise<ExternalLlmProbe[]> => {
    if (!isTauriRuntime()) {
      return [
        {
          reachable: true,
          base_url: "http://127.0.0.1:11434/v1",
          server_label: "Ollama",
          models: [{ id: "qwen2.5:3b", loaded: true }],
          error: null,
        },
      ];
    }
    return invoke<ExternalLlmProbe[]>("detect_external_llm_servers");
  },
  probeExternalLlmServer: async (
    url: string,
    apiKey?: string,
  ): Promise<ExternalLlmProbe> => {
    if (!isTauriRuntime()) {
      return {
        reachable: true,
        base_url: url || "http://127.0.0.1:11434/v1",
        server_label: "Ollama",
        models: [{ id: "qwen2.5:3b", loaded: true }],
        error: null,
      };
    }
    return invoke<ExternalLlmProbe>("probe_external_llm_server", {
      url,
      apiKey: apiKey ?? "",
    });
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
  getAppMeta: async (): Promise<AppMeta> => {
    if (!isTauriRuntime()) {
      return {
        version: "0.1.0",
        install_channel: "dev",
        upgrade_command: null,
        releases_url: "https://github.com/dotfn/Dicta/releases",
      };
    }
    return invoke<AppMeta>("get_app_meta");
  },
  checkGithubLatestRelease: async (): Promise<ReleaseCheckResult> => {
    if (!isTauriRuntime()) {
      return {
        current_version: "0.1.0",
        latest_version: "0.1.0",
        update_available: false,
        install_channel: "dev",
        release_url: "https://github.com/dotfn/Dicta/releases",
        upgrade_command: null,
        notes: null,
      };
    }
    return invoke<ReleaseCheckResult>("check_github_latest_release");
  },
};
