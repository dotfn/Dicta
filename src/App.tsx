import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { OnboardingView } from "./components/OnboardingView";
import { SettingsView } from "./components/SettingsView";
import type {
  AppConfig,
  DictationRecord,
  DownloadProgressEvent,
  ModelStatus,
  OllamaStatus,
  PermissionsStatus,
  PipelinePhase,
  PipelineStateEvent,
} from "./types";

export function App() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [phase, setPhase] = useState<PipelinePhase>("idle");
  const [permissions, setPermissions] = useState<PermissionsStatus>({
    microphone: "not_determined",
    accessibility: false,
    hotkey_active: false,
  });
  const [models, setModels] = useState<ModelStatus[]>([]);
  const [ollama, setOllama] = useState<OllamaStatus>({
    available: false,
    url: "http://127.0.0.1:11434",
    models: [],
    recommended_model: null,
  });
  const [history, setHistory] = useState<DictationRecord[]>([]);
  const [downloadProgress, setDownloadProgress] =
    useState<DownloadProgressEvent | null>(null);
  const [bannerError, setBannerError] = useState<string | null>(null);

  const refreshPermissions = useCallback(async () => {
    const perms = await api.getPermissions();
    setPermissions(perms);
  }, []);

  const refreshModels = useCallback(async () => {
    const list = await api.listModels();
    setModels(list);
  }, []);

  const refreshOllama = useCallback(async () => {
    const status = await api.getOllamaStatus();
    setOllama(status);
  }, []);

  useEffect(() => {
    Promise.all([
      api.getConfig(),
      api.getPermissions(),
      api.listModels(),
      api.getOllamaStatus(),
      api.getHistory(),
      api.getPipelineState(),
    ])
      .then(([cfg, perms, mods, ol, hist, pipe]) => {
        setConfig(cfg);
        setPermissions(perms);
        setModels(mods);
        setOllama(ol);
        setHistory(hist);
        setPhase(pipe.phase);
      })
      .catch((err) => setBannerError(String(err)));

    const unlistenState = listen<PipelineStateEvent>("pipeline-state", (e) => {
      setPhase(e.payload.phase);
    });

    const unlistenRecord = listen<DictationRecord>("dictation-recorded", (e) => {
      setHistory((prev) => [e.payload, ...prev].slice(0, 20));
    });

    const unlistenDl = listen<DownloadProgressEvent>(
      "model-download-progress",
      (e) => {
        setDownloadProgress(e.payload);
        if (e.payload.status === "completed") {
          refreshModels();
          api.getConfig().then(setConfig).catch(() => {});
        }
      },
    );

    const onWindowFocus = () => {
      refreshPermissions().catch(() => {});
    };
    window.addEventListener("focus", onWindowFocus);

    return () => {
      window.removeEventListener("focus", onWindowFocus);
      unlistenState.then((fn) => fn());
      unlistenRecord.then((fn) => fn());
      unlistenDl.then((fn) => fn());
    };
  }, [refreshModels, refreshPermissions]);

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
      if (!msg.includes("cancelada")) {
        setBannerError(msg);
      }
      setDownloadProgress(null);
    }
  };

  const handleCancelDownload = async () => {
    await api.cancelModelDownload();
    setDownloadProgress(null);
  };

  const handleClearHistory = async () => {
    await api.clearHistory();
    setHistory([]);
  };

  if (!config) {
    return (
      <div className="app-loading">
        <span className="brand-wordmark">dicta</span>
      </div>
    );
  }

  return (
    <div className="app-frame">
      <div className="titlebar-drag" data-tauri-drag-region />

      {bannerError && (
        <div className="error-banner" role="alert">
          <span>{bannerError}</span>
          <button
            type="button"
            className="btn-ghost btn-xs"
            onClick={() => setBannerError(null)}
          >
            Cerrar
          </button>
        </div>
      )}

      {!config.onboarding_completed ? (
        <OnboardingView
          config={config}
          permissions={permissions}
          models={models}
          downloadProgress={downloadProgress}
          onRefreshPermissions={refreshPermissions}
          onDownloadModel={handleDownloadModel}
          onCancelDownload={handleCancelDownload}
          onUpdateConfig={handleUpdateConfig}
          onComplete={() =>
            handleUpdateConfig({ ...config, onboarding_completed: true })
          }
        />
      ) : (
        <SettingsView
          config={config}
          phase={phase}
          permissions={permissions}
          models={models}
          ollama={ollama}
          history={history}
          downloadProgress={downloadProgress}
          onUpdateConfig={handleUpdateConfig}
          onRefreshPermissions={refreshPermissions}
          onRefreshOllama={refreshOllama}
          onDownloadModel={handleDownloadModel}
          onCancelDownload={handleCancelDownload}
          onClearHistory={handleClearHistory}
          onReopenOnboarding={() =>
            handleUpdateConfig({ ...config, onboarding_completed: false })
          }
        />
      )}
    </div>
  );
}
