import { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, isTauriRuntime } from "./api";
import {
  applyDocumentLang,
  getBrowserPreferredLanguages,
  resolveLanguageFromTags,
  resolveUiLanguage,
} from "./i18n";
import { OnboardingView } from "./components/OnboardingView";
import { SettingsView } from "./components/SettingsView";
import type {
  AppConfig,
  DictationRecord,
  DownloadProgressEvent,
  ModelStatus,
  PermissionsStatus,
  PipelinePhase,
  PipelineStateEvent,
  SystemLocaleInfo,
  ThemePreference,
} from "./types";

const THEME_KEY = "dicta-theme";

function readInitialTheme(): ThemePreference {
  if (typeof window === "undefined") return "system";
  const forced = new URLSearchParams(window.location.search).get("theme");
  if (forced === "light" || forced === "dark" || forced === "system") {
    return forced;
  }
  const saved = localStorage.getItem(THEME_KEY);
  if (saved === "light" || saved === "dark" || saved === "system") {
    return saved;
  }
  return "system";
}

function applyThemePreference(pref: ThemePreference) {
  const prefersDark =
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches;
  const effective: "light" | "dark" =
    pref === "system" ? (prefersDark ? "dark" : "light") : pref;

  if (effective === "dark") {
    document.documentElement.classList.add("dark");
  } else {
    document.documentElement.classList.remove("dark");
  }

  if (isTauriRuntime()) {
    try {
      const win = getCurrentWebviewWindow();
      win.setTheme(pref === "system" ? null : effective).catch(() => {});
    } catch {
      // Ignore outside Tauri
    }
  }
}

export function App() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [systemLocale, setSystemLocale] = useState<SystemLocaleInfo>(() => {
    const fallbackTags = getBrowserPreferredLanguages();
    return {
      preferred_languages: fallbackTags,
      resolved: resolveLanguageFromTags(fallbackTags),
    };
  });
  const [phase, setPhase] = useState<PipelinePhase>("idle");
  const [theme, setTheme] = useState<ThemePreference>(readInitialTheme);
  const [permissions, setPermissions] = useState<PermissionsStatus>({
    microphone: "not_determined",
    accessibility: false,
    hotkey_active: false,
  });
  const [models, setModels] = useState<ModelStatus[]>([]);
  const [cleanupModels, setCleanupModels] = useState<ModelStatus[]>([]);
  const [history, setHistory] = useState<DictationRecord[]>([]);
  const [downloadProgress, setDownloadProgress] =
    useState<DownloadProgressEvent | null>(null);
  const [bannerError, setBannerError] = useState<string | null>(null);

  const resolvedLang = useMemo(
    () =>
      resolveUiLanguage(
        config?.ui_language ?? "system",
        systemLocale.preferred_languages,
      ),
    [config?.ui_language, systemLocale.preferred_languages],
  );

  useEffect(() => {
    applyDocumentLang(resolvedLang);
  }, [resolvedLang]);

  const handleThemeChange = useCallback((next: ThemePreference) => {
    setTheme(next);
    localStorage.setItem(THEME_KEY, next);
    applyThemePreference(next);
  }, []);

  useEffect(() => {
    applyThemePreference(theme);
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => {
      if (theme === "system") {
        applyThemePreference("system");
      }
    };
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [theme]);

  // Pause transitions during resize to prevent repaint lag (matches lumus-control)
  useEffect(() => {
    let resizeTimer: number;
    const onResize = () => {
      document.documentElement.classList.add("resizing");
      window.clearTimeout(resizeTimer);
      resizeTimer = window.setTimeout(() => {
        document.documentElement.classList.remove("resizing");
      }, 150);
    };
    window.addEventListener("resize", onResize);
    return () => {
      window.removeEventListener("resize", onResize);
      window.clearTimeout(resizeTimer);
    };
  }, []);

  const refreshPermissions = useCallback(async () => {
    const perms = await api.getPermissions();
    setPermissions(perms);
  }, []);

  const refreshModels = useCallback(async () => {
    const list = await api.listModels();
    setModels(list);
  }, []);

  const refreshCleanupModels = useCallback(async () => {
    const list = await api.listCleanupModels();
    setCleanupModels(list);
  }, []);

  useEffect(() => {
    Promise.all([
      api.getConfig(),
      api.getSystemLocale(),
      api.getPermissions(),
      api.listModels(),
      api.listCleanupModels(),
      api.getHistory(),
      api.getPipelineState(),
    ])
      .then(([cfg, locale, perms, mods, cleanupMods, hist, pipe]) => {
        setConfig(cfg);
        setSystemLocale(locale);
        setPermissions(perms);
        setModels(mods);
        setCleanupModels(cleanupMods);
        setHistory(hist);
        setPhase(pipe.phase);
      })
      .catch((err) => setBannerError(String(err)));

    const onWindowFocus = () => {
      refreshPermissions().catch(() => {});
    };
    const onVisibilityChange = () => {
      if (document.visibilityState === "visible") {
        refreshPermissions().catch(() => {});
      }
    };
    window.addEventListener("focus", onWindowFocus);
    document.addEventListener("visibilitychange", onVisibilityChange);

    if (!isTauriRuntime()) {
      return () => {
        window.removeEventListener("focus", onWindowFocus);
        document.removeEventListener("visibilitychange", onVisibilityChange);
      };
    }

    const unlistenNativeFocus = getCurrentWebviewWindow().onFocusChanged(
      ({ payload: focused }) => {
        if (focused) {
          refreshPermissions().catch(() => {});
        }
      },
    );

    const unlistenState = listen<PipelineStateEvent>("pipeline-state", (e) => {
      setPhase(e.payload.phase);
    });

    const unlistenRecord = listen<DictationRecord>(
      "dictation-recorded",
      (e) => {
        setHistory((prev) => [e.payload, ...prev].slice(0, 20));
      },
    );

    const unlistenDl = listen<DownloadProgressEvent>(
      "model-download-progress",
      (e) => {
        setDownloadProgress(e.payload);
        if (e.payload.status === "completed") {
          refreshModels();
          refreshCleanupModels();
          api.getConfig().then(setConfig).catch(() => {});
        }
      },
    );

    return () => {
      window.removeEventListener("focus", onWindowFocus);
      document.removeEventListener("visibilitychange", onVisibilityChange);
      unlistenNativeFocus.then((fn) => fn());
      unlistenState.then((fn) => fn());
      unlistenRecord.then((fn) => fn());
      unlistenDl.then((fn) => fn());
    };
  }, [refreshModels, refreshCleanupModels, refreshPermissions]);

  const handleUpdateConfig = async (next: AppConfig) => {
    setBannerError(null);
    try {
      const saved = await api.saveConfig(next);
      setConfig(saved);
    } catch (err) {
      setBannerError(String(err));
    }
  };

  const handleDownloadModel = async (modelId: string) => {
    setBannerError(null);
    setDownloadProgress({
      model_id: modelId,
      downloaded_bytes: 0,
      total_bytes: 1,
      percent: 0,
      status: "downloading",
      message: null,
    });
    try {
      await api.downloadModel(modelId);
      await refreshModels();
      const updated = await api.getConfig();
      setConfig(updated);
    } catch (err) {
      const msg = String(err);
      if (
        !msg.includes("DOWNLOAD_CANCELLED") &&
        !msg.includes("cancelada") &&
        !msg.includes("cancelled")
      ) {
        setBannerError(msg);
      }
      setDownloadProgress(null);
    }
  };

  const handleCancelDownload = async () => {
    await api.cancelModelDownload();
    setDownloadProgress(null);
  };

  const handleDeleteModel = async (modelId: string) => {
    setBannerError(null);
    try {
      const res = await api.deleteModel(modelId);
      setConfig(res.config);
      setModels(res.models);
    } catch (err) {
      setBannerError(String(err));
      await Promise.all([
        refreshModels().catch(() => {}),
        api.getConfig().then(setConfig).catch(() => {}),
      ]);
    }
  };

  const handleDownloadCleanupModel = async (modelId: string) => {
    setBannerError(null);
    setDownloadProgress({
      model_id: modelId,
      downloaded_bytes: 0,
      total_bytes: 1,
      percent: 0,
      status: "downloading",
      message: null,
    });
    try {
      await api.downloadCleanupModel(modelId);
      await refreshCleanupModels();
      const updated = await api.getConfig();
      setConfig(updated);
    } catch (err) {
      const msg = String(err);
      if (
        !msg.includes("DOWNLOAD_CANCELLED") &&
        !msg.includes("cancelada") &&
        !msg.includes("cancelled")
      ) {
        setBannerError(msg);
      }
      setDownloadProgress(null);
    }
  };

  const handleDeleteCleanupModel = async (modelId: string) => {
    setBannerError(null);
    try {
      const res = await api.deleteCleanupModel(modelId);
      setConfig(res.config);
      setCleanupModels(res.models);
    } catch (err) {
      setBannerError(String(err));
      await Promise.all([
        refreshCleanupModels().catch(() => {}),
        api.getConfig().then(setConfig).catch(() => {}),
      ]);
    }
  };

  const handleClearHistory = async () => {
    await api.clearHistory();
    setHistory([]);
  };

  const handleLearnCorrection = async (id: string, editedText: string) => {
    setBannerError(null);
    try {
      const res = await api.learnFromCorrection(id, editedText);
      setConfig(res.config);
      setHistory((prev) => prev.map((r) => (r.id === res.record.id ? res.record : r)));
      return res;
    } catch (err) {
      setBannerError(String(err));
      throw err;
    }
  };

  if (!config) {
    return (
      <div className="mac-app mac-app--loading">
        <div className="mac-loading" data-tauri-drag-region>
          <span className="mac-loading__title" data-tauri-drag-region>
            Dicta
          </span>
        </div>
      </div>
    );
  }

  if (!config.onboarding_completed) {
    return (
      <OnboardingView
        config={config}
        lang={resolvedLang}
        permissions={permissions}
        models={models}
        downloadProgress={downloadProgress}
        bannerError={bannerError}
        onDismissError={() => setBannerError(null)}
        onRefreshPermissions={refreshPermissions}
        onDownloadModel={handleDownloadModel}
        onCancelDownload={handleCancelDownload}
        onUpdateConfig={handleUpdateConfig}
        onComplete={() =>
          handleUpdateConfig({ ...config, onboarding_completed: true })
        }
      />
    );
  }

  return (
    <SettingsView
      config={config}
      lang={resolvedLang}
      systemResolvedLang={systemLocale.resolved}
      phase={phase}
      theme={theme}
      permissions={permissions}
      models={models}
      cleanupModels={cleanupModels}
      history={history}
      downloadProgress={downloadProgress}
      bannerError={bannerError}
      onDismissError={() => setBannerError(null)}
      onChangeTheme={handleThemeChange}
      onUpdateConfig={handleUpdateConfig}
      onRefreshPermissions={refreshPermissions}
      onDownloadCleanupModel={handleDownloadCleanupModel}
      onDownloadModel={handleDownloadModel}
      onCancelDownload={handleCancelDownload}
      onDeleteModel={handleDeleteModel}
      onDeleteCleanupModel={handleDeleteCleanupModel}
      onClearHistory={handleClearHistory}
      onLearnCorrection={handleLearnCorrection}
      onReopenOnboarding={() =>
        handleUpdateConfig({ ...config, onboarding_completed: false })
      }
    />
  );
}
