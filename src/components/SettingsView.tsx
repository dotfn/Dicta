import { useEffect, useState } from "react";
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
  Languages,
  Mic,
  PanelLeft,
  RefreshCw,
  ShieldCheck,
  Sliders,
  Sparkles,
  SunMoon,
  Trash2,
  X,
} from "lucide-react";
import { api, isTauriRuntime } from "../api";
import { getTranslations, translations } from "../i18n";
import {
  DictaTile,
  IconTile,
  Row,
  Section,
  Segmented,
  Switch,
} from "./primitives";
import {
  HOTKEY_CHOICES,
  type AppConfig,
  type CleanupIntensity,
  type CleanupResult,
  type DictationRecord,
  type DownloadProgressEvent,
  type HudIdleMode,
  type LanguageChoice,
  type ModelStatus,
  type OllamaStatus,
  type PermissionsStatus,
  type PipelinePhase,
  type ResolvedUiLanguage,
  type ThemePreference,
  type TriggerMode,
  type UiLanguage,
} from "../types";

type TabId = "general" | "stt" | "cleanup" | "history";

interface SettingsViewProps {
  config: AppConfig;
  lang: ResolvedUiLanguage;
  systemResolvedLang: ResolvedUiLanguage;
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
  onDeleteModel: (modelId: string) => Promise<void>;
  onClearHistory: () => Promise<void>;
  onReopenOnboarding: () => Promise<void>;
}

const IS_MAC =
  typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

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

function shortModelMeta(modelId: string, customPath: string | null): string {
  if (customPath) return "GGML";
  if (modelId.startsWith("large-v3-turbo")) return "turbo";
  return modelId;
}

function fileBasename(path: string): string {
  const parts = path.split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

export function SettingsView({
  config,
  lang,
  systemResolvedLang,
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
  onDeleteModel,
  onClearHistory,
  onReopenOnboarding,
}: SettingsViewProps) {
  const t = getTranslations(lang);
  const [tab, setTab] = useState<TabId>(initialTab);
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [sampleText, setSampleText] = useState(t.cleanup.sampleDefault);
  const [sampleEdited, setSampleEdited] = useState(false);
  const [sampleResult, setSampleResult] = useState<CleanupResult | null>(null);
  const [testingCleanup, setTestingCleanup] = useState(false);
  const [checkingPerms, setCheckingPerms] = useState(false);
  const [checkingOllama, setCheckingOllama] = useState(false);
  const [requestingMic, setRequestingMic] = useState(false);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [deletingModelId, setDeletingModelId] = useState<string | null>(null);

  // Keep default cleanup sample aligned with the active UI language until user edits it
  useEffect(() => {
    if (!sampleEdited) {
      setSampleText(translations[lang].cleanup.sampleDefault);
      setSampleResult(null);
    }
  }, [lang, sampleEdited]);

  // Dismiss inline model deletion confirmation on Escape or when leaving the Models tab
  useEffect(() => {
    if (tab !== "stt") {
      setConfirmDeleteId(null);
      return;
    }
    if (!confirmDeleteId) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setConfirmDeleteId(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [tab, confirmDeleteId]);

  const isDownloading = downloadProgress?.status === "downloading";
  const dictationBusy =
    phase === "recording" || phase === "transcribing" || phase === "cleaning";
  const trafficLights = isTauriRuntime() && IS_MAC;

  const activeModel = models.find((m) => m.spec.id === config.model_id);
  const activeModelInstalled =
    Boolean(config.custom_model_path) || Boolean(activeModel?.installed);
  const permsReady =
    permissions.microphone === "authorized" && permissions.accessibility;
  const systemReady = activeModelInstalled && permsReady;
  const hotkeyMeta = t.hotkeys[config.hotkey] ?? t.hotkeys.right_option;

  const effectiveCleanupLevel: CleanupIntensity = config.cleanup_enabled
    ? config.cleanup_intensity
    : "none";
  const cleanupActive = effectiveCleanupLevel !== "none";

  const statusHeadline =
    phase === "recording"
      ? t.status.listening
      : phase === "transcribing"
        ? t.status.transcribing
        : phase === "cleaning"
          ? t.status.cleaning
          : phase === "done"
            ? t.status.pasted
            : phase === "error"
              ? t.status.error
              : !activeModelInstalled
                ? t.status.modelMissing
                : !permsReady
                  ? t.status.permissionsNeeded
                  : t.status.ready;

  const statusDetail = !activeModelInstalled
    ? t.status.modelMissingHint
    : !permsReady
      ? t.status.permissionsNeededHint
      : config.trigger_mode === "hold"
        ? t.status.holdPrompt(hotkeyMeta.label)
        : t.status.togglePrompt(hotkeyMeta.label);

  const navigate = (next: TabId) => {
    setTab(next);
    setSidebarOpen(false);
  };

  const handleCheckPermissions = async () => {
    setCheckingPerms(true);
    try {
      await onRefreshPermissions();
    } finally {
      setCheckingPerms(false);
    }
  };

  const handleCheckOllama = async () => {
    setCheckingOllama(true);
    try {
      await onRefreshOllama();
    } finally {
      setCheckingOllama(false);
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
      const res = await api.testCleanup(sampleText, effectiveCleanupLevel);
      setSampleResult(res);
    } finally {
      setTestingCleanup(false);
    }
  };

  const handleConfirmDeleteModel = async (modelId: string) => {
    setDeletingModelId(modelId);
    try {
      await onDeleteModel(modelId);
    } finally {
      setDeletingModelId(null);
      setConfirmDeleteId((curr) => (curr === modelId ? null : curr));
    }
  };

  const handlePickCustomModel = async () => {
    if (!isTauriRuntime()) return;
    const selected = await open({
      multiple: false,
      title: t.models.dialogTitle,
      filters: [{ name: "Whisper GGML", extensions: ["bin", "ggml"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      await onUpdateConfig({ ...config, custom_model_path: selected });
    }
  };

  const systemLangDisplay = translations[systemResolvedLang].langName;

  return (
    <div className={`mac-app ${trafficLights ? "mac-app--traffic" : ""}`}>
      <button
        type="button"
        className={`mac-scrim ${sidebarOpen ? "is-open" : ""}`}
        aria-label={t.nav.closeSidebar}
        onClick={() => setSidebarOpen(false)}
      />

      <aside
        className={`mac-sidebar ${sidebarOpen ? "is-open" : ""}`}
        aria-label={t.nav.ariaLabel}
      >
        <div
          data-tauri-drag-region
          className={`mac-sidebar__top ${trafficLights ? "mac-sidebar__top--traffic" : ""}`}
        />

        <div className="mac-nav">
          <div className="mac-nav__brand" data-tauri-drag-region>
            <span className="mac-nav__brand-name" data-tauri-drag-region>
              dicta
            </span>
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
            <span className="mac-nav__label">{t.tabs.general}</span>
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
            <span className="mac-nav__label">{t.tabs.stt}</span>
            {activeModelInstalled && (
              <span className="mac-nav__meta">
                {shortModelMeta(config.model_id, config.custom_model_path)}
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
            <span className="mac-nav__label">{t.tabs.cleanup}</span>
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
            <span className="mac-nav__label">{t.tabs.history}</span>
            {history.length > 0 && (
              <span className="mac-nav__meta">{history.length}</span>
            )}
          </button>
        </div>

        {!systemReady && (
          <div className="mac-nav__footer">
            <button
              type="button"
              className="mac-nav__item mac-nav__item--subtle"
              onClick={onReopenOnboarding}
            >
              <span className="mac-nav__glyph">
                <Compass size={15} />
              </span>
              <span className="mac-nav__label">{t.nav.setupGuide}</span>
            </button>
          </div>
        )}
      </aside>

      <main className="mac-main">
        <header className="mac-toolbar" data-tauri-drag-region>
          <button
            type="button"
            className="mac-toolbtn mac-toolbtn--menu"
            onClick={() => setSidebarOpen(true)}
            aria-label={t.nav.openSidebar}
          >
            <PanelLeft size={17} />
          </button>

          <div className="mac-toolbar__titles" data-tauri-drag-region>
            <h1 className="mac-toolbar__title" data-tauri-drag-region>
              {t.tabs[tab]}
            </h1>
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
              {t.common.dismiss}
            </button>
          </div>
        )}

        <div className="mac-content">
          <div className="mac-content__inner">
            {tab === "general" && (
              <>
                <div
                  className={`mac-status-card ${!systemReady ? "mac-status-card--warn" : ""}`}
                  role="status"
                >
                  <DictaTile phase={phase} ready={systemReady} size="md" />
                  <div className="mac-row__text">
                    <div className="mac-status-card__title">
                      {statusHeadline}
                    </div>
                    <div className="mac-row__hint">{statusDetail}</div>
                  </div>
                  {!activeModelInstalled ? (
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary"
                      onClick={() => navigate("stt")}
                    >
                      {t.status.openModels}
                    </button>
                  ) : !permsReady ? (
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary"
                      onClick={onReopenOnboarding}
                    >
                      {t.status.openSetup}
                    </button>
                  ) : (
                    <kbd className="mac-kbd">{hotkeyMeta.cap}</kbd>
                  )}
                </div>

                <Section title={t.general.dictationSection}>
                  <Row
                    icon={
                      <IconTile color="#007aff">
                        <Keyboard size={14} />
                      </IconTile>
                    }
                    label={t.general.shortcutLabel}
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
                      {HOTKEY_CHOICES.map((value) => {
                        const opt = t.hotkeys[value];
                        return (
                          <option key={value} value={value}>
                            {opt.label} ({opt.cap})
                          </option>
                        );
                      })}
                    </select>
                  </Row>

                  <Row label={t.general.activationLabel}>
                    <Segmented<TriggerMode>
                      value={config.trigger_mode}
                      label={t.general.activationAria}
                      options={[
                        { value: "hold", label: t.general.hold },
                        { value: "toggle", label: t.general.toggle },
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
                    label={t.general.dictationLanguageLabel}
                    hint={t.general.dictationLanguageHint}
                  >
                    <Segmented<LanguageChoice>
                      value={config.language}
                      label={t.general.dictationLanguageAria}
                      options={[
                        { value: "auto", label: t.general.auto },
                        { value: "es", label: "Español" },
                        { value: "en", label: "English" },
                      ]}
                      onChange={(language) =>
                        onUpdateConfig({ ...config, language })
                      }
                    />
                  </Row>
                </Section>

                <Section title={t.general.indicatorSection}>
                  <Row
                    label={t.general.idleIndicatorLabel}
                    hint={t.general.idleIndicatorHint}
                  >
                    <Segmented<HudIdleMode>
                      value={config.hud_idle_mode}
                      label={t.general.idleIndicatorAria}
                      options={[
                        { value: "hidden", label: t.general.hidden },
                        { value: "minimal_bar", label: t.general.minimalBar },
                      ]}
                      onChange={(hud_idle_mode) =>
                        onUpdateConfig({ ...config, hud_idle_mode })
                      }
                    />
                  </Row>

                  <Row
                    label={t.general.autoPasteLabel}
                    hint={t.general.autoPasteHint}
                    htmlFor="auto-paste-toggle"
                  >
                    <Switch
                      id="auto-paste-toggle"
                      label={t.general.autoPasteLabel}
                      checked={config.auto_paste}
                      onChange={(auto_paste) =>
                        onUpdateConfig({ ...config, auto_paste })
                      }
                    />
                  </Row>
                </Section>

                <Section title={t.general.appearanceSection}>
                  <Row
                    icon={
                      <IconTile color="#636366">
                        <SunMoon size={14} />
                      </IconTile>
                    }
                    label={t.general.themeLabel}
                  >
                    <Segmented<ThemePreference>
                      value={theme}
                      label={t.general.themeAria}
                      options={[
                        { value: "system", label: t.general.system },
                        { value: "light", label: t.general.light },
                        { value: "dark", label: t.general.dark },
                      ]}
                      onChange={onChangeTheme}
                    />
                  </Row>

                  <Row
                    icon={
                      <IconTile color="#007aff">
                        <Languages size={14} />
                      </IconTile>
                    }
                    label={t.general.uiLanguageLabel}
                    hint={
                      config.ui_language === "system"
                        ? t.general.uiLanguageHintSystem(systemLangDisplay)
                        : t.general.uiLanguageHintManual
                    }
                  >
                    <Segmented<UiLanguage>
                      value={config.ui_language}
                      label={t.general.uiLanguageAria}
                      options={[
                        { value: "system", label: t.general.system },
                        { value: "en", label: "English" },
                        { value: "es", label: "Español" },
                      ]}
                      onChange={(ui_language) =>
                        onUpdateConfig({ ...config, ui_language })
                      }
                    />
                  </Row>
                </Section>

                <Section
                  title={t.general.permissionsSection}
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
                      {t.common.recheck}
                    </button>
                  }
                >
                  <Row
                    icon={
                      <IconTile color="#ff3b30">
                        <Mic size={14} />
                      </IconTile>
                    }
                    label={t.general.microphoneLabel}
                    hint={t.general.microphoneHint}
                  >
                    {permissions.microphone === "authorized" ? (
                      <span className="mac-status mac-status--ok">
                        <Check size={14} /> {t.common.authorized}
                      </span>
                    ) : (
                      <div className="mac-inline-actions">
                        <span className="mac-status mac-status--warn">
                          {permissions.microphone === "denied"
                            ? t.common.denied
                            : permissions.microphone === "restricted"
                              ? t.common.restricted
                              : t.common.pending}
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
                            ? t.common.requesting
                            : permissions.microphone === "denied" ||
                                permissions.microphone === "restricted"
                              ? t.common.openSettings
                              : t.common.requestPermission}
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
                    label={t.general.accessibilityLabel}
                    hint={t.general.accessibilityHint}
                  >
                    {permissions.accessibility ? (
                      <span className="mac-status mac-status--ok">
                        <Check size={14} /> {t.common.authorized}
                      </span>
                    ) : (
                      <div className="mac-inline-actions">
                        <span className="mac-status mac-status--warn">
                          {t.common.pending}
                        </span>
                        <button
                          type="button"
                          className="mac-btn"
                          onClick={() =>
                            api.openSystemSettings("accessibility")
                          }
                        >
                          {t.common.openSettings}
                        </button>
                      </div>
                    )}
                  </Row>

                  <Row label={t.general.globalShortcutLabel}>
                    <span
                      className={`mac-status ${permissions.hotkey_active ? "mac-status--ok" : "mac-status--warn"}`}
                    >
                      <span
                        className={`mac-dot ${permissions.hotkey_active ? "mac-dot--ok" : "mac-dot--warn"}`}
                        aria-hidden="true"
                      />
                      {permissions.hotkey_active
                        ? t.general.shortcutListening
                        : t.general.shortcutInactive}
                    </span>
                  </Row>
                </Section>
              </>
            )}

            {tab === "stt" && (
              <>
                <Section
                  title={t.models.sectionTitle}
                  footer={t.models.sectionFooter}
                >
                  {models.map((item) => {
                    const selected =
                      !config.custom_model_path &&
                      config.model_id === item.spec.id;
                    const activeDownload =
                      isDownloading &&
                      downloadProgress?.model_id === item.spec.id;
                    const copy = t.models.catalog[item.spec.id];
                    const modelName = copy?.name ?? item.spec.name;
                    const confirmingDelete = confirmDeleteId === item.spec.id;
                    const deletingThis = deletingModelId === item.spec.id;
                    const deleteLabel = t.models.deleteTooltip(
                      modelName,
                      item.spec.size_mb,
                    );

                    return (
                      <div key={item.spec.id} className="mac-row mac-row--model">
                        <div className="mac-row__text">
                          <div className="mac-model__head">
                            <span className="mac-row__label">{modelName}</span>
                            {item.spec.recommended && (
                              <span className="mac-pill-tag">
                                {t.models.recommended}
                              </span>
                            )}
                            <span className="mac-mono tabular">
                              {item.spec.size_mb} MB
                            </span>
                          </div>
                          <div className="mac-row__hint">
                            {copy?.summary ?? item.spec.summary}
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
                            confirmingDelete ? (
                              <div
                                className="mac-inline-actions"
                                role="group"
                                aria-label={t.models.confirmGroupAria(modelName)}
                              >
                                <button
                                  type="button"
                                  className="mac-btn"
                                  disabled={deletingThis}
                                  onClick={() => setConfirmDeleteId(null)}
                                >
                                  {t.common.cancel}
                                </button>
                                <button
                                  type="button"
                                  className="mac-btn mac-btn--danger-solid"
                                  aria-label={t.models.confirmDeleteAria(
                                    modelName,
                                    item.spec.size_mb,
                                  )}
                                  disabled={
                                    deletingModelId !== null || dictationBusy
                                  }
                                  onClick={() =>
                                    handleConfirmDeleteModel(item.spec.id)
                                  }
                                >
                                  {deletingThis
                                    ? t.models.deleting
                                    : t.models.confirmDelete}
                                </button>
                              </div>
                            ) : (
                              <div className="mac-inline-actions">
                                {selected ? (
                                  <span className="mac-status mac-status--ok">
                                    <Check size={14} /> {t.common.active}
                                  </span>
                                ) : (
                                  <button
                                    type="button"
                                    className="mac-btn"
                                    disabled={deletingModelId !== null}
                                    onClick={() => {
                                      setConfirmDeleteId(null);
                                      onUpdateConfig({
                                        ...config,
                                        model_id: item.spec.id,
                                        custom_model_path: null,
                                      });
                                    }}
                                  >
                                    {t.common.use}
                                  </button>
                                )}
                                <button
                                  type="button"
                                  className="mac-icon-btn mac-icon-btn--danger"
                                  aria-label={deleteLabel}
                                  title={deleteLabel}
                                  disabled={
                                    deletingModelId !== null ||
                                    dictationBusy ||
                                    activeDownload
                                  }
                                  onClick={() =>
                                    setConfirmDeleteId(item.spec.id)
                                  }
                                >
                                  <Trash2 size={14} aria-hidden="true" />
                                </button>
                              </div>
                            )
                          ) : activeDownload ? (
                            <button
                              type="button"
                              className="mac-btn"
                              onClick={onCancelDownload}
                            >
                              <X size={13} /> {t.common.cancel}
                            </button>
                          ) : (
                            <button
                              type="button"
                              className="mac-btn"
                              disabled={isDownloading || deletingModelId !== null}
                              onClick={() => {
                                setConfirmDeleteId(null);
                                onDownloadModel(item.spec.id);
                              }}
                            >
                              <Download size={13} /> {t.common.download}
                            </button>
                          )}
                        </div>
                      </div>
                    );
                  })}
                </Section>

                <Section title={t.models.customSectionTitle}>
                  <Row
                    label={t.models.customFileLabel}
                    hint={
                      <span
                        className="mac-mono"
                        title={config.custom_model_path ?? undefined}
                      >
                        {config.custom_model_path
                          ? fileBasename(config.custom_model_path)
                          : t.common.none}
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
                          {t.common.remove}
                        </button>
                      )}
                      <button
                        type="button"
                        className="mac-btn"
                        onClick={handlePickCustomModel}
                      >
                        <FolderOpen size={13} /> {t.common.choose}
                      </button>
                    </div>
                  </Row>
                </Section>
              </>
            )}

            {tab === "cleanup" && (
              <>
                <Section title={t.cleanup.sectionTitle}>
                  <Row
                    label={t.cleanup.levelLabel}
                    hint={t.cleanup.levelHint}
                  >
                    <Segmented<CleanupIntensity>
                      value={effectiveCleanupLevel}
                      label={t.cleanup.levelAria}
                      options={[
                        { value: "none", label: t.cleanup.off },
                        { value: "light", label: t.cleanup.light },
                        { value: "medium", label: t.cleanup.medium },
                      ]}
                      onChange={(level) =>
                        onUpdateConfig({
                          ...config,
                          cleanup_enabled: level !== "none",
                          cleanup_intensity: level,
                        })
                      }
                    />
                  </Row>
                </Section>

                <Section
                  title={t.cleanup.ollamaSectionTitle}
                  disabled={!cleanupActive}
                  action={
                    <button
                      type="button"
                      className="mac-btn mac-btn--compact"
                      onClick={handleCheckOllama}
                      disabled={!cleanupActive || checkingOllama}
                    >
                      <RefreshCw
                        size={12}
                        className={checkingOllama ? "mac-spin" : ""}
                      />{" "}
                      {t.cleanup.detect}
                    </button>
                  }
                >
                  {ollama.available ? (
                    <>
                      <Row
                        label={t.cleanup.statusLabel}
                        hint={`${ollama.url} · ${t.cleanup.modelCount(ollama.models.length)}`}
                      >
                        <span className="mac-status mac-status--ok">
                          <Check size={14} /> {t.cleanup.connected}
                        </span>
                      </Row>
                      {ollama.models.length > 0 && (
                        <Row
                          label={t.cleanup.ollamaModelLabel}
                          htmlFor="ollama-model"
                        >
                          <select
                            id="ollama-model"
                            className="mac-select"
                            disabled={!cleanupActive}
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
                        {t.cleanup.ollamaOfflineTitle(config.ollama_url)}
                      </div>
                      <div className="mac-row__hint">
                        {t.cleanup.ollamaOfflineHintPrefix}{" "}
                        <code className="mac-code">
                          ollama pull qwen2.5:3b
                        </code>
                        .
                      </div>
                    </div>
                  )}
                </Section>

                <Section
                  title={t.cleanup.trySectionTitle}
                  disabled={!cleanupActive}
                  action={
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary mac-btn--compact"
                      disabled={
                        !cleanupActive || testingCleanup || !sampleText.trim()
                      }
                      onClick={handleRunCleanupTest}
                    >
                      {testingCleanup ? t.cleanup.processing : t.cleanup.runTest}
                    </button>
                  }
                >
                  <div className="mac-row mac-row--stack">
                    <textarea
                      className="mac-textarea"
                      rows={3}
                      disabled={!cleanupActive}
                      value={sampleText}
                      placeholder={t.cleanup.samplePlaceholder}
                      onChange={(e) => {
                        setSampleEdited(true);
                        setSampleText(e.target.value);
                      }}
                      aria-label={t.cleanup.sampleAria}
                    />
                    {sampleResult && (
                      <div className="mac-preview-box">
                        <div className="mac-preview-box__meta">
                          <span>{t.cleanup.sources[sampleResult.source]}</span>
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
                    <h2 className="mac-empty__title">{t.history.emptyTitle}</h2>
                    <p className="mac-empty__text">
                      {config.trigger_mode === "hold"
                        ? t.history.emptyHintHold(hotkeyMeta.cap)
                        : t.history.emptyHintToggle(hotkeyMeta.cap)}
                    </p>
                  </div>
                ) : (
                  <Section
                    title={t.history.sessionCount(history.length)}
                    action={
                      <button
                        type="button"
                        className="mac-btn mac-btn--destructive mac-btn--compact"
                        onClick={onClearHistory}
                      >
                        <Trash2 size={12} /> {t.common.clear}
                      </button>
                    }
                  >
                    {history.map((item) => {
                      const processMs =
                        item.metrics.stt_ms + item.metrics.cleanup_ms;
                      return (
                        <article
                          key={item.id}
                          className="mac-row mac-row--stack"
                        >
                          <div className="mac-history__meta">
                            <div className="mac-history__info">
                              <span className="mac-history__source">
                                {t.cleanup.sources[item.cleanup_source]}
                              </span>
                              <span className="mac-mono tabular">
                                {processMs} ms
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
                                  <Check size={12} /> {t.common.copied}
                                </>
                              ) : (
                                <>
                                  <Copy size={12} /> {t.common.copy}
                                </>
                              )}
                            </button>
                          </div>
                          <p className="mac-history__final">{item.final_text}</p>
                          {item.raw_text !== item.final_text && (
                            <p className="mac-history__raw">
                              {t.history.originalPrefix} {item.raw_text}
                            </p>
                          )}
                        </article>
                      );
                    })}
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
