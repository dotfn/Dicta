import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Check,
  Clock,
  Copy,
  Cpu,
  Download,
  FolderOpen,
  Mic,
  RefreshCw,
  ShieldCheck,
  Sliders,
  Sparkles,
  Trash2,
  X,
} from "lucide-react";
import { api } from "../api";
import {
  HOTKEY_OPTIONS,
  type AppConfig,
  type CleanupIntensity,
  type CleanupResult,
  type CleanupSource,
  type DictationRecord,
  type DownloadProgressEvent,
  type LanguageChoice,
  type ModelStatus,
  type OllamaStatus,
  type PermissionsStatus,
  type PipelinePhase,
} from "../types";

type TabId = "general" | "stt" | "cleanup" | "history";

interface SettingsViewProps {
  config: AppConfig;
  phase: PipelinePhase;
  permissions: PermissionsStatus;
  models: ModelStatus[];
  ollama: OllamaStatus;
  history: DictationRecord[];
  downloadProgress: DownloadProgressEvent | null;
  onUpdateConfig: (next: AppConfig) => Promise<void>;
  onRefreshPermissions: () => Promise<void>;
  onRefreshOllama: () => Promise<void>;
  onDownloadModel: (modelId: string) => Promise<void>;
  onCancelDownload: () => Promise<void>;
  onClearHistory: () => Promise<void>;
  onReopenOnboarding: () => Promise<void>;
}

const SOURCE_LABELS: Record<CleanupSource, string> = {
  ollama: "Ollama",
  deterministic: "Local ES/EN",
  raw: "Sin cambios",
  drift_fallback: "Original (anti-deriva)",
  ollama_unavailable_fallback: "Fallback local ES/EN",
};

export function SettingsView({
  config,
  phase,
  permissions,
  models,
  ollama,
  history,
  downloadProgress,
  onUpdateConfig,
  onRefreshPermissions,
  onRefreshOllama,
  onDownloadModel,
  onCancelDownload,
  onClearHistory,
  onReopenOnboarding,
}: SettingsViewProps) {
  const [tab, setTab] = useState<TabId>("general");
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [sampleText, setSampleText] = useState(
    "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina",
  );
  const [sampleResult, setSampleResult] = useState<CleanupResult | null>(null);
  const [testingCleanup, setTestingCleanup] = useState(false);

  const isDownloading = downloadProgress?.status === "downloading";

  const handleCopy = async (id: string, text: string) => {
    await api.copyText(text);
    setCopiedId(id);
    setTimeout(() => setCopiedId((curr) => (curr === id ? null : curr)), 1400);
  };

  const handleRunCleanupTest = async () => {
    setTestingCleanup(true);
    try {
      const res = await api.testCleanup(sampleText, config.cleanup_intensity);
      setSampleResult(res);
    } finally {
      setTestingCleanup(false);
    }
  };

  const handlePickCustomModel = async () => {
    const selected = await open({
      multiple: false,
      title: "Seleccionar archivo GGML (.bin)",
      filters: [{ name: "Whisper GGML", extensions: ["bin", "ggml"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      await onUpdateConfig({ ...config, custom_model_path: selected });
    }
  };

  const activeModelInstalled =
    Boolean(config.custom_model_path) ||
    models.some((m) => m.spec.id === config.model_id && m.installed);

  return (
    <div className="settings-layout">
      <aside className="settings-rail" aria-label="Secciones">
        <div className="rail-brand">
          <span className="brand-wordmark">dicta</span>
          <span className="rail-status">
            <span className={`status-dot dot-${phase}`} />
            {phase === "recording"
              ? "Grabando"
              : phase === "transcribing"
                ? "Transcribiendo"
                : phase === "cleaning"
                  ? "Puliendo"
                  : activeModelInstalled
                    ? "Listo"
                    : "Sin modelo"}
          </span>
        </div>

        <nav className="rail-nav">
          <button
            type="button"
            className={`rail-item ${tab === "general" ? "is-active" : ""}`}
            onClick={() => setTab("general")}
          >
            <Sliders size={15} />
            General
          </button>
          <button
            type="button"
            className={`rail-item ${tab === "stt" ? "is-active" : ""}`}
            onClick={() => setTab("stt")}
          >
            <Cpu size={15} />
            Motor STT
          </button>
          <button
            type="button"
            className={`rail-item ${tab === "cleanup" ? "is-active" : ""}`}
            onClick={() => setTab("cleanup")}
          >
            <Sparkles size={15} />
            Limpieza
          </button>
          <button
            type="button"
            className={`rail-item ${tab === "history" ? "is-active" : ""}`}
            onClick={() => setTab("history")}
          >
            <Clock size={15} />
            Historial
            {history.length > 0 && (
              <span className="rail-count">{history.length}</span>
            )}
          </button>
        </nav>

        <div className="rail-footer">
          <button
            type="button"
            className={`hold-test-btn ${phase === "recording" ? "is-recording" : ""}`}
            onMouseDown={() => api.startDictation().catch(() => {})}
            onMouseUp={() => api.stopDictation().catch(() => {})}
            onMouseLeave={() => {
              if (phase === "recording") {
                api.stopDictation().catch(() => {});
              }
            }}
          >
            <Mic size={14} />
            {phase === "recording" ? "Suelta para transcribir" : "Mantén para dictar"}
          </button>
          <button
            type="button"
            className="rail-link"
            onClick={onReopenOnboarding}
          >
            Guía de inicio
          </button>
        </div>
      </aside>

      <main className="settings-main">
        {tab === "general" && (
          <div className="panel-stack">
            <header className="panel-header">
              <h1>General</h1>
              <p className="muted-line">
                Atajo global, idioma de dictado y comportamiento de inserción.
              </p>
            </header>

            <section className="field-group">
              <div className="field-row">
                <label htmlFor="hotkey-select" className="field-label">
                  <span>Tecla de dictado</span>
                  <small>Funciona desde cualquier aplicación de macOS.</small>
                </label>
                <select
                  id="hotkey-select"
                  className="control-select"
                  value={config.hotkey}
                  onChange={(e) =>
                    onUpdateConfig({
                      ...config,
                      hotkey: e.target.value as AppConfig["hotkey"],
                    })
                  }
                >
                  {HOTKEY_OPTIONS.map((opt) => (
                    <option key={opt.value} value={opt.value}>
                      {opt.label} ({opt.cap})
                    </option>
                  ))}
                </select>
              </div>

              <div className="field-row">
                <div className="field-label">
                  <span>Modo de activación</span>
                  <small>
                    Mantener pulsado para dictar rápido o pulsar para iniciar/detener.
                  </small>
                </div>
                <div className="segmented" role="group" aria-label="Modo de activación">
                  <button
                    type="button"
                    className={config.trigger_mode === "hold" ? "is-selected" : ""}
                    onClick={() =>
                      onUpdateConfig({ ...config, trigger_mode: "hold" })
                    }
                  >
                    Mantener
                  </button>
                  <button
                    type="button"
                    className={config.trigger_mode === "toggle" ? "is-selected" : ""}
                    onClick={() =>
                      onUpdateConfig({ ...config, trigger_mode: "toggle" })
                    }
                  >
                    Alternar
                  </button>
                </div>
              </div>

              <div className="field-row">
                <div className="field-label">
                  <span>Idioma de dictado</span>
                  <small>Automático detecta español, inglés o mezcla.</small>
                </div>
                <div className="segmented" role="group" aria-label="Idioma">
                  {(
                    [
                      ["auto", "Auto"],
                      ["es", "Español"],
                      ["en", "English"],
                    ] as [LanguageChoice, string][]
                  ).map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      className={config.language === val ? "is-selected" : ""}
                      onClick={() =>
                        onUpdateConfig({ ...config, language: val })
                      }
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </section>

            <section className="field-group">
              <div className="field-row">
                <label htmlFor="auto-paste-toggle" className="field-label">
                  <span>Pegar automáticamente en el cursor</span>
                  <small>
                    Inserta con ⌘V y restaura tu portapapeles anterior.
                  </small>
                </label>
                <input
                  id="auto-paste-toggle"
                  type="checkbox"
                  className="toggle-switch"
                  checked={config.auto_paste}
                  onChange={(e) =>
                    onUpdateConfig({ ...config, auto_paste: e.target.checked })
                  }
                />
              </div>

              <div className="field-row">
                <label htmlFor="idle-hud-toggle" className="field-label">
                  <span>Mostrar cápsula HUD en reposo</span>
                  <small>
                    Si lo desactivas, la cápsula solo aparece mientras dictas.
                  </small>
                </label>
                <input
                  id="idle-hud-toggle"
                  type="checkbox"
                  className="toggle-switch"
                  checked={config.show_idle_hud}
                  onChange={(e) =>
                    onUpdateConfig({
                      ...config,
                      show_idle_hud: e.target.checked,
                    })
                  }
                />
              </div>
            </section>

            <section className="field-group">
              <div className="group-header-inline">
                <h2>Permisos de macOS</h2>
                <button
                  type="button"
                  className="btn-ghost btn-sm"
                  onClick={onRefreshPermissions}
                >
                  <RefreshCw size={13} /> Comprobar
                </button>
              </div>
              <div className="perm-summary-grid">
                <div className="perm-chip">
                  <Mic size={14} />
                  <span>Micrófono:</span>
                  <strong>
                    {permissions.microphone === "authorized"
                      ? "Autorizado"
                      : permissions.microphone === "denied"
                        ? "Denegado"
                        : "Pendiente"}
                  </strong>
                  {permissions.microphone !== "authorized" && (
                    <button
                      type="button"
                      className="link-inline"
                      onClick={() => api.openSystemSettings("microphone")}
                    >
                      Abrir
                    </button>
                  )}
                </div>

                <div className="perm-chip">
                  <ShieldCheck size={14} />
                  <span>Accesibilidad:</span>
                  <strong>
                    {permissions.accessibility ? "Autorizado" : "Pendiente"}
                  </strong>
                  {!permissions.accessibility && (
                    <button
                      type="button"
                      className="link-inline"
                      onClick={() => api.openSystemSettings("accessibility")}
                    >
                      Abrir
                    </button>
                  )}
                </div>

                <div className="perm-chip">
                  <span>Atajo global:</span>
                  <strong>
                    {permissions.hotkey_active ? "Escuchando" : "Inactivo"}
                  </strong>
                </div>
              </div>
            </section>
          </div>
        )}

        {tab === "stt" && (
          <div className="panel-stack">
            <header className="panel-header">
              <h1>Motor STT (Metal Whisper)</h1>
              <p className="muted-line">
                whisper.cpp compilado con aceleración GPU Metal nativa en Apple
                Silicon.
              </p>
            </header>

            <div className="model-grid">
              {models.map((item) => {
                const selected =
                  !config.custom_model_path && config.model_id === item.spec.id;
                const activeDownload =
                  isDownloading && downloadProgress?.model_id === item.spec.id;

                return (
                  <div
                    key={item.spec.id}
                    className={`model-row ${selected ? "is-selected" : ""}`}
                  >
                    <div className="model-meta">
                      <div className="model-name-row">
                        <span className="model-name">{item.spec.name}</span>
                        {item.spec.recommended && (
                          <span className="tag-recommended">Recomendado</span>
                        )}
                        <span className="mono-size">{item.spec.size_mb} MB</span>
                      </div>
                      <p className="model-summary">{item.spec.summary}</p>
                      {activeDownload && (
                        <div className="progress-wrap">
                          <div className="progress-track">
                            <div
                              className="progress-fill"
                              style={{
                                width: `${Math.round(downloadProgress.percent)}%`,
                              }}
                            />
                          </div>
                          <span className="mono-size">
                            {Math.round(downloadProgress.percent)}%
                          </span>
                        </div>
                      )}
                    </div>

                    <div className="model-action">
                      {item.installed ? (
                        selected ? (
                          <span className="status-ok">
                            <Check size={14} /> Activo
                          </span>
                        ) : (
                          <button
                            type="button"
                            className="btn-secondary btn-sm"
                            onClick={() =>
                              onUpdateConfig({
                                ...config,
                                model_id: item.spec.id,
                                custom_model_path: null,
                              })
                            }
                          >
                            Usar
                          </button>
                        )
                      ) : activeDownload ? (
                        <button
                          type="button"
                          className="btn-ghost btn-sm"
                          onClick={onCancelDownload}
                        >
                          <X size={14} /> Cancelar
                        </button>
                      ) : (
                        <button
                          type="button"
                          className="btn-secondary btn-sm"
                          disabled={isDownloading}
                          onClick={() => onDownloadModel(item.spec.id)}
                        >
                          <Download size={13} /> Descargar
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>

            <section className="field-group">
              <div className="field-row">
                <div className="field-label">
                  <span>Modelo GGML personalizado</span>
                  <small className="mono-path">
                    {config.custom_model_path ?? "Ninguno seleccionado"}
                  </small>
                </div>
                <div className="row-actions">
                  {config.custom_model_path && (
                    <button
                      type="button"
                      className="btn-ghost btn-sm"
                      onClick={() =>
                        onUpdateConfig({ ...config, custom_model_path: null })
                      }
                    >
                      Quitar
                    </button>
                  )}
                  <button
                    type="button"
                    className="btn-secondary btn-sm"
                    onClick={handlePickCustomModel}
                  >
                    <FolderOpen size={13} /> Elegir archivo…
                  </button>
                </div>
              </div>
            </section>
          </div>
        )}

        {tab === "cleanup" && (
          <div className="panel-stack">
            <header className="panel-header">
              <h1>Limpieza de dictado</h1>
              <p className="muted-line">
                Elimina muletillas, aplica autocorrecciones y puntúa sin inventar
                información.
              </p>
            </header>

            <section className="field-group">
              <div className="field-row">
                <label htmlFor="cleanup-enabled" className="field-label">
                  <span>Activar limpieza automática</span>
                  <small>
                    Con Ollama activo usa LLM local; sin Ollama usa limpiador
                    determinista ES/EN.
                  </small>
                </label>
                <input
                  id="cleanup-enabled"
                  type="checkbox"
                  className="toggle-switch"
                  checked={config.cleanup_enabled}
                  onChange={(e) =>
                    onUpdateConfig({
                      ...config,
                      cleanup_enabled: e.target.checked,
                    })
                  }
                />
              </div>

              <div className="field-row">
                <div className="field-label">
                  <span>Intensidad</span>
                  <small>
                    Suave quita muletillas; Media resuelve autocorrecciones tipo
                    Wispr.
                  </small>
                </div>
                <div className="segmented" role="group" aria-label="Intensidad">
                  {(
                    [
                      ["none", "Ninguna"],
                      ["light", "Suave"],
                      ["medium", "Media"],
                    ] as [CleanupIntensity, string][]
                  ).map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      disabled={!config.cleanup_enabled}
                      className={
                        config.cleanup_intensity === val ? "is-selected" : ""
                      }
                      onClick={() =>
                        onUpdateConfig({ ...config, cleanup_intensity: val })
                      }
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </section>

            <section className="field-group">
              <div className="group-header-inline">
                <h2>Ollama (opcional)</h2>
                <button
                  type="button"
                  className="btn-ghost btn-sm"
                  onClick={onRefreshOllama}
                >
                  <RefreshCw size={13} /> Detectar
                </button>
              </div>

              {ollama.available ? (
                <div className="ollama-banner is-online">
                  <span className="status-ok">
                    <Check size={14} /> Ollama conectado ({ollama.models.length}{" "}
                    {ollama.models.length === 1 ? "modelo" : "modelos"})
                  </span>
                  {ollama.models.length > 0 && (
                    <div className="field-row compact-row">
                      <label htmlFor="ollama-model" className="field-label">
                        <span>Modelo de limpieza</span>
                      </label>
                      <select
                        id="ollama-model"
                        className="control-select"
                        value={
                          ollama.models.includes(config.ollama_model)
                            ? config.ollama_model
                            : (ollama.recommended_model ?? ollama.models[0])
                        }
                        onChange={(e) =>
                          onUpdateConfig({
                            ...config,
                            ollama_model: e.target.value,
                          })
                        }
                      >
                        {ollama.models.map((m) => (
                          <option key={m} value={m}>
                            {m}
                          </option>
                        ))}
                      </select>
                    </div>
                  )}
                </div>
              ) : (
                <div className="ollama-banner is-offline">
                  <p>
                    <strong>Ollama no está corriendo en {config.ollama_url}.</strong>{" "}
                    dicta seguirá funcionando sin retraso usando limpieza
                    determinista para español e inglés.
                  </p>
                  <p className="muted-line">
                    Para limpieza inteligente con autocorrecciones, inicia Ollama
                    y descarga un modelo ligero:{" "}
                    <code className="inline-code">ollama pull qwen2.5:3b</code>
                  </p>
                </div>
              )}
            </section>

            <section className="field-group">
              <div className="group-header-inline">
                <h2>Probar limpieza</h2>
                <button
                  type="button"
                  className="btn-secondary btn-sm"
                  disabled={testingCleanup || !sampleText.trim()}
                  onClick={handleRunCleanupTest}
                >
                  {testingCleanup ? "Procesando…" : "Ejecutar prueba"}
                </button>
              </div>
              <textarea
                className="test-pad"
                rows={2}
                value={sampleText}
                onChange={(e) => setSampleText(e.target.value)}
                aria-label="Texto de prueba para limpieza"
              />
              {sampleResult && (
                <div className="cleanup-preview">
                  <div className="cleanup-preview-meta">
                    <span>{SOURCE_LABELS[sampleResult.source]}</span>
                    <span className="mono-size">{sampleResult.elapsed_ms} ms</span>
                  </div>
                  <p className="cleanup-preview-text">{sampleResult.text}</p>
                  {sampleResult.note && (
                    <small className="muted-line">{sampleResult.note}</small>
                  )}
                </div>
              )}
            </section>
          </div>
        )}

        {tab === "history" && (
          <div className="panel-stack">
            <header className="panel-header row-between">
              <div>
                <h1>Historial reciente</h1>
                <p className="muted-line">
                  Solo en memoria durante esta sesión; nada sale de tu Mac.
                </p>
              </div>
              {history.length > 0 && (
                <button
                  type="button"
                  className="btn-ghost btn-sm"
                  onClick={onClearHistory}
                >
                  <Trash2 size={13} /> Limpiar
                </button>
              )}
            </header>

            {history.length === 0 ? (
              <div className="empty-state">
                <Mic size={22} />
                <p>Todavía no hay dictados en esta sesión.</p>
                <small>
                  Mantén pulsado{" "}
                  <kbd className="inline-kbd">
                    {HOTKEY_OPTIONS.find((h) => h.value === config.hotkey)?.cap ??
                      "⌥ Der"}
                  </kbd>{" "}
                  en cualquier app o usa el botón lateral.
                </small>
              </div>
            ) : (
              <div className="history-list">
                {history.map((item) => (
                  <article key={item.id} className="history-item">
                    <div className="history-top">
                      <span className="history-source">
                        {SOURCE_LABELS[item.cleanup_source]}
                      </span>
                      <span className="mono-size">
                        STT {item.metrics.stt_ms} ms · Limpieza{" "}
                        {item.metrics.cleanup_ms} ms
                      </span>
                      <button
                        type="button"
                        className="btn-ghost btn-xs"
                        onClick={() => handleCopy(item.id, item.final_text)}
                      >
                        {copiedId === item.id ? (
                          <>
                            <Check size={12} /> Copiado
                          </>
                        ) : (
                          <>
                            <Copy size={12} /> Copiar
                          </>
                        )}
                      </button>
                    </div>
                    <p className="history-final">{item.final_text}</p>
                    {item.raw_text !== item.final_text && (
                      <p className="history-raw">Original: {item.raw_text}</p>
                    )}
                  </article>
                ))}
              </div>
            )}
          </div>
        )}
      </main>
    </div>
  );
}
