import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Check,
  Clock,
  Compass,
  Copy,
  Cpu,
  Download,
  FolderOpen,
  Globe,
  Keyboard,
  Mic,
  PanelLeft,
  RefreshCw,
  ShieldCheck,
  Sliders,
  Sparkles,
  SunMoon,
  Trash2,
  TriangleAlert,
  X,
} from "lucide-react";
import { api, isTauriRuntime } from "../api";
import {
  DictaTile,
  IconTile,
  Row,
  Section,
  Segmented,
  Switch,
} from "./primitives";
import {
  HOTKEY_OPTIONS,
  type AppConfig,
  type CleanupIntensity,
  type CleanupResult,
  type CleanupSource,
  type DictationRecord,
  type DownloadProgressEvent,
  type HudIdleMode,
  type LanguageChoice,
  type ModelStatus,
  type OllamaStatus,
  type PermissionsStatus,
  type PipelinePhase,
  type ThemePreference,
  type TriggerMode,
} from "../types";

type TabId = "general" | "stt" | "cleanup" | "history";

interface SettingsViewProps {
  config: AppConfig;
  phase: PipelinePhase;
  theme: ThemePreference;
  permissions: PermissionsStatus;
  models: ModelStatus[];
  ollama: OllamaStatus;
  history: DictationRecord[];
  downloadProgress: DownloadProgressEvent | null;
  bannerError: string | null;
  onDismissError: () => void;
  onChangeTheme: (next: ThemePreference) => void;
  onUpdateConfig: (next: AppConfig) => Promise<void>;
  onRefreshPermissions: () => Promise<void>;
  onRefreshOllama: () => Promise<void>;
  onDownloadModel: (modelId: string) => Promise<void>;
  onCancelDownload: () => Promise<void>;
  onClearHistory: () => Promise<void>;
  onReopenOnboarding: () => Promise<void>;
}

const IS_MAC =
  typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

const SOURCE_LABELS: Record<CleanupSource, string> = {
  ollama: "Ollama",
  deterministic: "Local ES/EN",
  raw: "Sin cambios",
  drift_fallback: "Original (anti-deriva)",
  ollama_unavailable_fallback: "Fallback local ES/EN",
};

const TAB_META: Record<TabId, { title: string; subtitle: string }> = {
  general: { title: "General", subtitle: "" },
  stt: {
    title: "Motor STT",
    subtitle: "Metal Whisper en Apple Silicon",
  },
  cleanup: {
    title: "Limpieza",
    subtitle: "Muletillas, puntuación y autocorrecciones",
  },
  history: {
    title: "Historial",
    subtitle: "Solo en memoria durante esta sesión",
  },
};

function initialTab(): TabId {
  if (typeof window === "undefined") return "general";
  const view = new URLSearchParams(window.location.search).get("view");
  if (
    view === "general" ||
    view === "stt" ||
    view === "cleanup" ||
    view === "history"
  ) {
    return view;
  }
  return "general";
}

export function SettingsView({
  config,
  phase,
  theme,
  permissions,
  models,
  ollama,
  history,
  downloadProgress,
  bannerError,
  onDismissError,
  onChangeTheme,
  onUpdateConfig,
  onRefreshPermissions,
  onRefreshOllama,
  onDownloadModel,
  onCancelDownload,
  onClearHistory,
  onReopenOnboarding,
}: SettingsViewProps) {
  const [tab, setTab] = useState<TabId>(initialTab);
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [sampleText, setSampleText] = useState(
    "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina.Además revisa dotfn.dev",
  );
  const [sampleResult, setSampleResult] = useState<CleanupResult | null>(null);
  const [testingCleanup, setTestingCleanup] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [checkingPerms, setCheckingPerms] = useState(false);
  const [requestingMic, setRequestingMic] = useState(false);

  const isDownloading = downloadProgress?.status === "downloading";
  const trafficLights = isTauriRuntime() && IS_MAC;

  const activeModel = models.find((m) => m.spec.id === config.model_id);
  const activeModelInstalled =
    Boolean(config.custom_model_path) || Boolean(activeModel?.installed);
  const permsReady =
    permissions.microphone === "authorized" && permissions.accessibility;
  const systemReady = activeModelInstalled && permsReady;
  const hotkeyOption =
    HOTKEY_OPTIONS.find((h) => h.value === config.hotkey) ?? HOTKEY_OPTIONS[0];

  const statusText =
    phase === "recording"
      ? "Escuchando"
      : phase === "transcribing"
        ? "Transcribiendo"
        : phase === "cleaning"
          ? "Puliendo texto"
          : phase === "done"
            ? "Texto pegado"
            : phase === "error"
              ? "Revisar aviso"
              : !activeModelInstalled
                ? "Falta modelo Whisper"
                : !permsReady
                  ? "Permisos pendientes"
                  : `Listo · ${hotkeyOption.cap}`;

  const statusDot =
    phase === "recording" || phase === "error"
      ? "mac-dot--bad"
      : phase === "transcribing" ||
          phase === "cleaning" ||
          !activeModelInstalled ||
          !permsReady
        ? "mac-dot--warn"
        : "mac-dot--ok";

  const navigate = (next: TabId) => {
    setTab(next);
    setSidebarOpen(false);
  };

  const handleToolbarRefresh = async () => {
    setRefreshing(true);
    try {
      await Promise.all([onRefreshPermissions(), onRefreshOllama()]);
    } finally {
      setRefreshing(false);
    }
  };

  const handleCheckPermissions = async () => {
    setCheckingPerms(true);
    try {
      await onRefreshPermissions();
    } finally {
      setCheckingPerms(false);
    }
  };

  const handleMicrophoneAction = async () => {
    if (
      permissions.microphone === "denied" ||
      permissions.microphone === "restricted"
    ) {
      await api.openSystemSettings("microphone");
      return;
    }
    setRequestingMic(true);
    try {
      const status = await api.requestMicrophonePermission();
      await onRefreshPermissions();
      if (status === "denied" || status === "restricted") {
        await api.openSystemSettings("microphone");
      }
    } finally {
      setRequestingMic(false);
    }
  };

  const handleCopy = async (id: string, text: string) => {
    await api.copyText(text);
    setCopiedId(id);
    window.setTimeout(
      () => setCopiedId((curr) => (curr === id ? null : curr)),
      1400,
    );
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
    if (!isTauriRuntime()) return;
    const selected = await open({
      multiple: false,
      title: "Seleccionar archivo GGML (.bin)",
      filters: [{ name: "Whisper GGML", extensions: ["bin", "ggml"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      await onUpdateConfig({ ...config, custom_model_path: selected });
    }
  };

  return (
    <div className={`mac-app ${trafficLights ? "mac-app--traffic" : ""}`}>
      <button
        type="button"
        className={`mac-scrim ${sidebarOpen ? "is-open" : ""}`}
        aria-label="Cerrar barra lateral"
        onClick={() => setSidebarOpen(false)}
      />

      <aside
        className={`mac-sidebar ${sidebarOpen ? "is-open" : ""}`}
        aria-label="Navegación principal"
      >
        {/* Zona superior arrastrable reservada para los botones de ventana de macOS */}
        <div
          data-tauri-drag-region
          className={`mac-sidebar__top ${trafficLights ? "mac-sidebar__top--traffic" : ""}`}
        />

        <div className="mac-nav">
          <div className="mac-nav__brand" data-tauri-drag-region>
            <span className="mac-nav__brand-name" data-tauri-drag-region>
              dicta
            </span>
            <span className="mac-nav__brand-status" data-tauri-drag-region>
              <span
                className={`mac-dot ${statusDot}`}
                aria-hidden="true"
                data-tauri-drag-region
              />
              {phase === "recording"
                ? "Grabando"
                : phase === "transcribing" || phase === "cleaning"
                  ? "Procesando"
                  : systemReady
                    ? "Listo"
                    : "Atención"}
            </span>
          </div>

          <div className="mac-nav__header" data-tauri-drag-region>
            <span data-tauri-drag-region>Dictado</span>
          </div>

          <button
            type="button"
            className={`mac-nav__item ${tab === "general" ? "is-selected" : ""}`}
            aria-current={tab === "general" ? "page" : undefined}
            onClick={() => navigate("general")}
          >
            <span className="mac-nav__glyph">
              <Sliders size={15} />
            </span>
            <span className="mac-nav__label">General</span>
          </button>

          <button
            type="button"
            className={`mac-nav__item ${tab === "stt" ? "is-selected" : ""}`}
            aria-current={tab === "stt" ? "page" : undefined}
            onClick={() => navigate("stt")}
          >
            <span className="mac-nav__glyph">
              <Cpu size={15} />
            </span>
            <span className="mac-nav__label">Motor STT</span>
            {activeModelInstalled && (
              <span className="mac-nav__meta">
                {config.custom_model_path ? "GGML" : config.model_id}
              </span>
            )}
          </button>

          <button
            type="button"
            className={`mac-nav__item ${tab === "cleanup" ? "is-selected" : ""}`}
            aria-current={tab === "cleanup" ? "page" : undefined}
            onClick={() => navigate("cleanup")}
          >
            <span className="mac-nav__glyph">
              <Sparkles size={15} />
            </span>
            <span className="mac-nav__label">Limpieza</span>
          </button>

          <button
            type="button"
            className={`mac-nav__item ${tab === "history" ? "is-selected" : ""}`}
            aria-current={tab === "history" ? "page" : undefined}
            onClick={() => navigate("history")}
          >
            <span className="mac-nav__glyph">
              <Clock size={15} />
            </span>
            <span className="mac-nav__label">Historial</span>
            {history.length > 0 && (
              <span className="mac-nav__meta">{history.length}</span>
            )}
          </button>
        </div>

        <div className="mac-nav__footer">
          <button
            type="button"
            className={`mac-btn mac-btn--full ${phase === "recording" ? "mac-btn--recording" : "mac-btn--primary"}`}
            onMouseDown={() => api.startDictation().catch(() => {})}
            onMouseUp={() => api.stopDictation().catch(() => {})}
            onMouseLeave={() => {
              if (phase === "recording") {
                api.stopDictation().catch(() => {});
              }
            }}
          >
            <Mic size={14} />
            {phase === "recording"
              ? "Suelta para transcribir"
              : "Mantén para dictar"}
          </button>
          <button
            type="button"
            className="mac-nav__item mac-nav__item--subtle"
            onClick={onReopenOnboarding}
          >
            <span className="mac-nav__glyph">
              <Compass size={15} />
            </span>
            <span className="mac-nav__label">Guía de inicio</span>
          </button>
        </div>
      </aside>

      <main className="mac-main">
        {/* Barra superior arrastrable al estilo Lumus Control */}
        <header className="mac-toolbar" data-tauri-drag-region>
          <button
            type="button"
            className="mac-toolbtn mac-toolbtn--menu"
            onClick={() => setSidebarOpen(true)}
            aria-label="Abrir barra lateral"
          >
            <PanelLeft size={17} />
          </button>

          <div className="mac-toolbar__titles" data-tauri-drag-region>
            {tab !== "general" && (
              <div className="mac-toolbar__title" data-tauri-drag-region>
                {TAB_META[tab].title}
              </div>
            )}
            {tab !== "general" && TAB_META[tab].subtitle && (
              <div className="mac-toolbar__subtitle" data-tauri-drag-region>
                {TAB_META[tab].subtitle}
              </div>
            )}
          </div>

          <div className="mac-toolgroup">
            <button
              type="button"
              className="mac-toolbtn"
              onClick={handleToolbarRefresh}
              disabled={refreshing}
              aria-label="Comprobar permisos y estado de Ollama"
              title="Comprobar permisos y estado de Ollama"
            >
              <RefreshCw size={15} className={refreshing ? "mac-spin" : ""} />
            </button>
          </div>
        </header>

        {bannerError && (
          <div className="mac-banner mac-banner--error" role="alert">
            <span>{bannerError}</span>
            <button
              type="button"
              className="mac-btn mac-btn--compact"
              onClick={onDismissError}
            >
              Cerrar
            </button>
          </div>
        )}

        <div className="mac-content">
          <div className="mac-content__inner">
            {tab === "general" && (
              <>
                <header className="mac-hero">
                  <DictaTile phase={phase} ready={systemReady} size="lg" />
                  <div className="mac-hero__text">
                    <div className="mac-hero__title-row">
                      <h1 className="mac-hero__title">dicta</h1>
                    </div>
                    <p className="mac-hero__status" role="status">
                      <span
                        className={`mac-dot ${statusDot}`}
                        aria-hidden="true"
                      />
                      <span>{statusText}</span>
                    </p>
                  </div>
                  <kbd className="mac-kbd">{hotkeyOption.cap}</kbd>
                </header>

                {!activeModelInstalled && (
                  <div className="mac-notice" role="status">
                    <TriangleAlert
                      size={18}
                      className="mac-notice__icon"
                      aria-hidden="true"
                    />
                    <div className="mac-row__text">
                      <div className="mac-row__label">
                        Falta descargar un modelo Whisper
                      </div>
                      <div className="mac-row__hint">
                        Elige Small o Base en Motor STT para dictar en local.
                      </div>
                    </div>
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary"
                      onClick={() => navigate("stt")}
                    >
                      Abrir Motor STT
                    </button>
                  </div>
                )}

                <Section title="Dictado y atajo">
                  <Row
                    icon={
                      <IconTile color="#007aff">
                        <Keyboard size={14} />
                      </IconTile>
                    }
                    label="Tecla de dictado"
                    hint="Funciona desde cualquier aplicación de macOS."
                    htmlFor="hotkey-select"
                  >
                    <select
                      id="hotkey-select"
                      className="mac-select"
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
                  </Row>

                  <Row
                    label="Modo de activación"
                    hint="Mantener pulsado para dictar rápido o alternar inicio y fin."
                  >
                    <Segmented<TriggerMode>
                      value={config.trigger_mode}
                      label="Modo de activación"
                      options={[
                        { value: "hold", label: "Mantener" },
                        { value: "toggle", label: "Alternar" },
                      ]}
                      onChange={(trigger_mode) =>
                        onUpdateConfig({ ...config, trigger_mode })
                      }
                    />
                  </Row>

                  <Row
                    icon={
                      <IconTile color="#5856d6">
                        <Globe size={14} />
                      </IconTile>
                    }
                    label="Idioma de dictado"
                    hint="Automático detecta español, inglés o mezcla."
                  >
                    <Segmented<LanguageChoice>
                      value={config.language}
                      label="Idioma de dictado"
                      options={[
                        { value: "auto", label: "Auto" },
                        { value: "es", label: "Español" },
                        { value: "en", label: "English" },
                      ]}
                      onChange={(language) =>
                        onUpdateConfig({ ...config, language })
                      }
                    />
                  </Row>
                </Section>

                <Section
                  title="Píldora flotante e inserción"
                  footer="En modo Oculta la píldora no aparece en pantalla hasta que empiezas a dictar y desaparece apenas pega el texto."
                >
                  <Row
                    label="Píldora en reposo"
                    hint="Elige ocultarla por completo o dejar una barra mínima abajo."
                  >
                    <Segmented<HudIdleMode>
                      value={config.hud_idle_mode}
                      label="Píldora en reposo"
                      options={[
                        { value: "hidden", label: "Oculta" },
                        { value: "minimal_bar", label: "Barra mínima" },
                      ]}
                      onChange={(hud_idle_mode) =>
                        onUpdateConfig({ ...config, hud_idle_mode })
                      }
                    />
                  </Row>

                  <Row
                    label="Pegar automáticamente en el cursor"
                    hint="Inserta con ⌘V y restaura tu portapapeles anterior."
                    htmlFor="auto-paste-toggle"
                  >
                    <Switch
                      id="auto-paste-toggle"
                      label="Pegar automáticamente en el cursor"
                      checked={config.auto_paste}
                      onChange={(auto_paste) =>
                        onUpdateConfig({ ...config, auto_paste })
                      }
                    />
                  </Row>
                </Section>

                <Section title="Apariencia">
                  <Row
                    icon={
                      <IconTile color="#636366">
                        <SunMoon size={14} />
                      </IconTile>
                    }
                    label="Tema"
                  >
                    <Segmented<ThemePreference>
                      value={theme}
                      label="Tema de la interfaz"
                      options={[
                        { value: "system", label: "Sistema" },
                        { value: "light", label: "Claro" },
                        { value: "dark", label: "Oscuro" },
                      ]}
                      onChange={onChangeTheme}
                    />
                  </Row>
                </Section>

                <Section
                  title="Permisos de macOS"
                  action={
                    <button
                      type="button"
                      className="mac-btn mac-btn--compact"
                      onClick={handleCheckPermissions}
                      disabled={checkingPerms}
                    >
                      <RefreshCw
                        size={12}
                        className={checkingPerms ? "mac-spin" : ""}
                      />{" "}
                      Comprobar
                    </button>
                  }
                >
                  <Row
                    icon={
                      <IconTile color="#ff3b30">
                        <Mic size={14} />
                      </IconTile>
                    }
                    label="Micrófono"
                    hint="Captura audio local únicamente mientras dictas."
                  >
                    {permissions.microphone === "authorized" ? (
                      <span className="mac-status mac-status--ok">
                        <Check size={14} /> Autorizado
                      </span>
                    ) : (
                      <div className="mac-inline-actions">
                        <span className="mac-status mac-status--warn">
                          {permissions.microphone === "denied"
                            ? "Denegado"
                            : permissions.microphone === "restricted"
                              ? "Restringido"
                              : "Pendiente"}
                        </span>
                        <button
                          type="button"
                          className={`mac-btn ${
                            permissions.microphone === "not_determined"
                              ? "mac-btn--primary"
                              : ""
                          }`}
                          onClick={handleMicrophoneAction}
                          disabled={requestingMic}
                        >
                          {requestingMic
                            ? "Solicitando…"
                            : permissions.microphone === "denied" ||
                                permissions.microphone === "restricted"
                              ? "Abrir Ajustes"
                              : "Solicitar permiso"}
                        </button>
                      </div>
                    )}
                  </Row>

                  <Row
                    icon={
                      <IconTile color="#34c759">
                        <ShieldCheck size={14} />
                      </IconTile>
                    }
                    label="Accesibilidad"
                    hint="Escucha el atajo global y pega el texto en el cursor."
                  >
                    {permissions.accessibility ? (
                      <span className="mac-status mac-status--ok">
                        <Check size={14} /> Autorizado
                      </span>
                    ) : (
                      <div className="mac-inline-actions">
                        <span className="mac-status mac-status--warn">
                          Pendiente
                        </span>
                        <button
                          type="button"
                          className="mac-btn"
                          onClick={() =>
                            api.openSystemSettings("accessibility")
                          }
                        >
                          Abrir Ajustes
                        </button>
                      </div>
                    )}
                  </Row>

                  <Row
                    label="Atajo global"
                    hint="Estado del listener de teclado en segundo plano."
                  >
                    <span
                      className={`mac-status ${permissions.hotkey_active ? "mac-status--ok" : "mac-status--warn"}`}
                    >
                      <span
                        className={`mac-dot ${permissions.hotkey_active ? "mac-dot--ok" : "mac-dot--warn"}`}
                        aria-hidden="true"
                      />
                      {permissions.hotkey_active ? "Escuchando" : "Inactivo"}
                    </span>
                  </Row>
                </Section>
              </>
            )}

            {tab === "stt" && (
              <>
                <Section
                  title="Modelos Whisper (GPU Metal)"
                  footer="Los modelos se descargan una sola vez en Application Support y corren 100 % en local."
                >
                  {models.map((item) => {
                    const selected =
                      !config.custom_model_path &&
                      config.model_id === item.spec.id;
                    const activeDownload =
                      isDownloading &&
                      downloadProgress?.model_id === item.spec.id;

                    return (
                      <div key={item.spec.id} className="mac-row mac-row--model">
                        <div className="mac-row__text">
                          <div className="mac-model__head">
                            <span className="mac-row__label">
                              {item.spec.name}
                            </span>
                            {item.spec.recommended && (
                              <span className="mac-pill-tag">Recomendado</span>
                            )}
                            <span className="mac-mono tabular">
                              {item.spec.size_mb} MB
                            </span>
                          </div>
                          <div className="mac-row__hint">
                            {item.spec.summary}
                          </div>
                          {activeDownload && (
                            <div className="mac-progress-wrap">
                              <div className="mac-progress">
                                <div
                                  className="mac-progress__bar"
                                  style={{
                                    width: `${Math.round(downloadProgress.percent)}%`,
                                  }}
                                />
                              </div>
                              <span className="mac-mono tabular">
                                {Math.round(downloadProgress.percent)} %
                              </span>
                            </div>
                          )}
                        </div>

                        <div className="mac-row__trailing">
                          {item.installed ? (
                            selected ? (
                              <span className="mac-status mac-status--ok">
                                <Check size={14} /> Activo
                              </span>
                            ) : (
                              <button
                                type="button"
                                className="mac-btn"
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
                              className="mac-btn"
                              onClick={onCancelDownload}
                            >
                              <X size={13} /> Cancelar
                            </button>
                          ) : (
                            <button
                              type="button"
                              className="mac-btn"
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
                </Section>

                <Section title="Archivo GGML personalizado">
                  <Row
                    label="Modelo externo (.bin)"
                    hint={
                      <span className="mac-mono mac-mono--wrap">
                        {config.custom_model_path ?? "Ninguno seleccionado"}
                      </span>
                    }
                  >
                    <div className="mac-inline-actions">
                      {config.custom_model_path && (
                        <button
                          type="button"
                          className="mac-btn mac-btn--destructive"
                          onClick={() =>
                            onUpdateConfig({
                              ...config,
                              custom_model_path: null,
                            })
                          }
                        >
                          Quitar
                        </button>
                      )}
                      <button
                        type="button"
                        className="mac-btn"
                        onClick={handlePickCustomModel}
                      >
                        <FolderOpen size={13} /> Elegir…
                      </button>
                    </div>
                  </Row>
                </Section>
              </>
            )}

            {tab === "cleanup" && (
              <>
                <Section
                  title="Limpieza automática"
                  footer="Con Ollama activo usa el modelo local elegido; si no está corriendo aplica limpieza determinista ES/EN al instante."
                >
                  <Row
                    label="Activar limpieza"
                    hint="Quita muletillas y corrige puntuación y espacios tras puntos."
                    htmlFor="cleanup-enabled"
                  >
                    <Switch
                      id="cleanup-enabled"
                      label="Activar limpieza automática"
                      checked={config.cleanup_enabled}
                      onChange={(cleanup_enabled) =>
                        onUpdateConfig({ ...config, cleanup_enabled })
                      }
                    />
                  </Row>

                  <Row
                    label="Intensidad"
                    hint="Suave quita muletillas; Media aplica autocorrecciones."
                  >
                    <Segmented<CleanupIntensity>
                      value={config.cleanup_intensity}
                      label="Intensidad de limpieza"
                      disabled={!config.cleanup_enabled}
                      options={[
                        { value: "none", label: "Ninguna" },
                        { value: "light", label: "Suave" },
                        { value: "medium", label: "Media" },
                      ]}
                      onChange={(cleanup_intensity) =>
                        onUpdateConfig({ ...config, cleanup_intensity })
                      }
                    />
                  </Row>
                </Section>

                <Section
                  title="Ollama local (opcional)"
                  action={
                    <button
                      type="button"
                      className="mac-btn mac-btn--compact"
                      onClick={onRefreshOllama}
                    >
                      <RefreshCw size={12} /> Detectar
                    </button>
                  }
                >
                  {ollama.available ? (
                    <>
                      <Row
                        label="Estado"
                        hint={`${ollama.url} · ${ollama.models.length} ${ollama.models.length === 1 ? "modelo" : "modelos"}`}
                      >
                        <span className="mac-status mac-status--ok">
                          <Check size={14} /> Conectado
                        </span>
                      </Row>
                      {ollama.models.length > 0 && (
                        <Row label="Modelo de limpieza" htmlFor="ollama-model">
                          <select
                            id="ollama-model"
                            className="mac-select"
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
                        </Row>
                      )}
                    </>
                  ) : (
                    <div className="mac-row mac-row--stack">
                      <div className="mac-row__label">
                        Ollama no está corriendo en {config.ollama_url}
                      </div>
                      <div className="mac-row__hint">
                        dicta sigue funcionando sin latencia usando limpieza
                        determinista ES/EN. Si quieres limpieza con LLM local,
                        inicia Ollama y ejecuta{" "}
                        <code className="mac-code">
                          ollama pull qwen2.5:3b
                        </code>
                        .
                      </div>
                    </div>
                  )}
                </Section>

                <Section
                  title="Probar limpieza"
                  action={
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary mac-btn--compact"
                      disabled={testingCleanup || !sampleText.trim()}
                      onClick={handleRunCleanupTest}
                    >
                      {testingCleanup ? "Procesando…" : "Ejecutar prueba"}
                    </button>
                  }
                >
                  <div className="mac-row mac-row--stack">
                    <textarea
                      className="mac-textarea"
                      rows={3}
                      value={sampleText}
                      onChange={(e) => setSampleText(e.target.value)}
                      aria-label="Texto de prueba para limpieza"
                    />
                    {sampleResult && (
                      <div className="mac-preview-box">
                        <div className="mac-preview-box__meta">
                          <span>{SOURCE_LABELS[sampleResult.source]}</span>
                          <span className="mac-mono tabular">
                            {sampleResult.elapsed_ms} ms
                          </span>
                        </div>
                        <p className="mac-preview-box__text">
                          {sampleResult.text}
                        </p>
                        {sampleResult.note && (
                          <p className="mac-row__hint">{sampleResult.note}</p>
                        )}
                      </div>
                    )}
                  </div>
                </Section>
              </>
            )}

            {tab === "history" && (
              <>
                {history.length === 0 ? (
                  <div className="mac-empty">
                    <Mic
                      size={40}
                      strokeWidth={1.35}
                      className="mac-empty__icon"
                      aria-hidden="true"
                    />
                    <h1 className="mac-empty__title">
                      Todavía no hay dictados
                    </h1>
                    <p className="mac-empty__text">
                      Mantén pulsado{" "}
                      <kbd className="mac-kbd mac-kbd--sm">
                        {hotkeyOption.cap}
                      </kbd>{" "}
                      en cualquier aplicación o usa el botón de la barra
                      lateral.
                    </p>
                  </div>
                ) : (
                  <Section
                    title={`Sesión actual (${history.length})`}
                    action={
                      <button
                        type="button"
                        className="mac-btn mac-btn--destructive mac-btn--compact"
                        onClick={onClearHistory}
                      >
                        <Trash2 size={12} /> Limpiar
                      </button>
                    }
                  >
                    {history.map((item) => (
                      <article key={item.id} className="mac-row mac-row--stack">
                        <div className="mac-history__meta">
                          <div className="mac-history__info">
                            <span className="mac-pill-tag">
                              {SOURCE_LABELS[item.cleanup_source]}
                            </span>
                            <span className="mac-mono tabular">
                              STT {item.metrics.stt_ms} ms · Limpieza{" "}
                              {item.metrics.cleanup_ms} ms
                            </span>
                          </div>
                          <button
                            type="button"
                            className="mac-btn mac-btn--compact"
                            onClick={() =>
                              handleCopy(item.id, item.final_text)
                            }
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
                        <p className="mac-history__final">{item.final_text}</p>
                        {item.raw_text !== item.final_text && (
                          <p className="mac-history__raw">
                            Original: {item.raw_text}
                          </p>
                        )}
                      </article>
                    ))}
                  </Section>
                )}
              </>
            )}
          </div>
        </div>
      </main>
    </div>
  );
}
