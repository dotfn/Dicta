import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check as checkTauriUpdate, type Update } from "@tauri-apps/plugin-updater";
import {
  ArrowUpRight,
  Check,
  Clock,
  Compass,
  Copy,
  Cpu,
  Download,
  FolderOpen,
  Globe,
  Info,
  Keyboard,
  Languages,
  Mail,
  Mic,
  PanelLeft,
  Pencil,
  RefreshCw,
  Search,
  Server,
  ShieldCheck,
  Sliders,
  Sparkles,
  SunMoon,
  Trash2,
  X,
} from "lucide-react";
import { api, isTauriRuntime } from "../api";
import { getTranslations, translations } from "../i18n";
import { DotfnMark, GithubIcon, LinkedInIcon, XIcon } from "./BrandMarks";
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
  type AppMeta,
  type CleanupIntensity,
  type CleanupProvider,
  type CleanupResult,
  type DictationRecord,
  type DownloadProgressEvent,
  type ExternalLlmProbe,
  type HudIdleMode,
  type LanguageChoice,
  type LearningResult,
  type ModelStatus,
  type PermissionsStatus,
  type PipelinePhase,
  type ReleaseCheckResult,
  type ResolvedUiLanguage,
  type ThemePreference,
  type TriggerMode,
  type UiLanguage,
  TINYASR_MODEL_ID,
  activeModelId,
  withModel,
} from "../types";

type TabId = "general" | "stt" | "cleanup" | "history" | "about";

interface SettingsViewProps {
  config: AppConfig;
  lang: ResolvedUiLanguage;
  systemResolvedLang: ResolvedUiLanguage;
  phase: PipelinePhase;
  theme: ThemePreference;
  permissions: PermissionsStatus;
  models: ModelStatus[];
  cleanupModels: ModelStatus[];
  history: DictationRecord[];
  downloadProgress: DownloadProgressEvent | null;
  bannerError: string | null;
  onDismissError: () => void;
  onChangeTheme: (next: ThemePreference) => void;
  onUpdateConfig: (next: AppConfig) => Promise<void>;
  onRefreshPermissions: () => Promise<void>;
  onDownloadCleanupModel: (modelId: string) => Promise<void>;
  onDownloadModel: (modelId: string) => Promise<void>;
  onCancelDownload: () => Promise<void>;
  onDeleteModel: (modelId: string) => Promise<void>;
  onDeleteCleanupModel: (modelId: string) => Promise<void>;
  onClearHistory: () => Promise<void>;
  onLearnCorrection: (id: string, text: string) => Promise<LearningResult>;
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
    view === "history" ||
    view === "about"
  ) {
    return view;
  }
  return "general";
}

function shortModelMeta(modelId: string | null): string {
  if (modelId === null) return "GGML";
  if (modelId === TINYASR_MODEL_ID) return "TinyASR";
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
  cleanupModels,
  history,
  downloadProgress,
  bannerError,
  onDismissError,
  onChangeTheme,
  onUpdateConfig,
  onRefreshPermissions,
  onDownloadCleanupModel,
  onDownloadModel,
  onCancelDownload,
  onDeleteModel,
  onDeleteCleanupModel,
  onClearHistory,
  onLearnCorrection,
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
  const [requestingMic, setRequestingMic] = useState(false);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [confirmDeleteCleanupId, setConfirmDeleteCleanupId] = useState<string | null>(null);
  const [deletingModelId, setDeletingModelId] = useState<string | null>(null);
  const [deletingCleanupId, setDeletingCleanupId] = useState<string | null>(null);
  const [newWord, setNewWord] = useState("");
  const [editingHistoryId, setEditingHistoryId] = useState<string | null>(null);
  const [editedHistoryText, setEditedHistoryText] = useState("");
  const [learningNote, setLearningNote] = useState<string | null>(null);
  const [detectingServers, setDetectingServers] = useState(false);
  const [detectAttempted, setDetectAttempted] = useState(false);
  const [detectedServers, setDetectedServers] = useState<ExternalLlmProbe[]>([]);
  const [probingExternal, setProbingExternal] = useState(false);
  const [externalProbe, setExternalProbe] = useState<ExternalLlmProbe | null>(null);
  const [externalUrlDraft, setExternalUrlDraft] = useState(config.external_llm_url);
  const [externalModelDraft, setExternalModelDraft] = useState(config.external_llm_model);
  const [externalApiKeyDraft, setExternalApiKeyDraft] = useState(config.external_llm_api_key);
  const [appMeta, setAppMeta] = useState<AppMeta>({
    version: "0.1.0",
    install_channel: "dev",
    upgrade_command: null,
    releases_url: "https://github.com/dotfn/Dicta/releases",
  });
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [releaseCheck, setReleaseCheck] = useState<ReleaseCheckResult | null>(null);
  const [pendingTauriUpdate, setPendingTauriUpdate] = useState<Update | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [copiedBrewCmd, setCopiedBrewCmd] = useState(false);

  useEffect(() => {
    api.getAppMeta().then(setAppMeta).catch(() => {});
  }, []);

  useEffect(() => {
    setExternalUrlDraft(config.external_llm_url);
  }, [config.external_llm_url]);

  useEffect(() => {
    setExternalModelDraft(config.external_llm_model);
  }, [config.external_llm_model]);

  useEffect(() => {
    setExternalApiKeyDraft(config.external_llm_api_key);
  }, [config.external_llm_api_key]);

  // Keep default cleanup sample aligned with the active UI language until user edits it
  useEffect(() => {
    if (!sampleEdited) {
      setSampleText(translations[lang].cleanup.sampleDefault);
      setSampleResult(null);
    }
  }, [lang, sampleEdited]);

  // Dismiss inline model deletion confirmation on Escape or when leaving the Models tab
  useEffect(() => {
    if (tab !== "stt") setConfirmDeleteId(null);
    if (tab !== "cleanup") setConfirmDeleteCleanupId(null);
    if (tab !== "stt" && tab !== "cleanup") return;
    if (!confirmDeleteId && !confirmDeleteCleanupId) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setConfirmDeleteId(null);
        setConfirmDeleteCleanupId(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [tab, confirmDeleteId, confirmDeleteCleanupId]);

  const isDownloading = downloadProgress?.status === "downloading";
  const dictationBusy =
    phase === "recording" || phase === "transcribing" || phase === "cleaning";
  const trafficLights = isTauriRuntime() && IS_MAC;

  const currentModelId = activeModelId(config);
  const activeModel = models.find((m) => m.spec.id === currentModelId);
  const activeModelInstalled =
    currentModelId === null || Boolean(activeModel?.installed);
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

  const handleAddWord = async () => {
    const word = newWord.trim().replace(/^,+|,+$/g, "").trim();
    if (
      !word ||
      config.custom_words.some((w) => w.toLowerCase() === word.toLowerCase())
    ) {
      return;
    }
    await onUpdateConfig({
      ...config,
      custom_words: [...config.custom_words, word].slice(-50),
    });
    setNewWord("");
  };

  const handleRemoveWord = async (word: string) => {
    await onUpdateConfig({
      ...config,
      custom_words: config.custom_words.filter(
        (w) => w.toLowerCase() !== word.toLowerCase(),
      ),
    });
  };

  const handleRemoveLearned = async (from: string) => {
    await onUpdateConfig({
      ...config,
      learned_replacements: config.learned_replacements.filter(
        (p) => p.from.toLowerCase() !== from.toLowerCase(),
      ),
    });
  };

  const handleStartEditing = (id: string, text: string) => {
    setLearningNote(null);
    setEditingHistoryId(id);
    setEditedHistoryText(text);
  };

  const handleSaveCorrection = async (id: string) => {
    if (!editedHistoryText.trim()) return;
    const res = await onLearnCorrection(id, editedHistoryText);
    setLearningNote(t.history.learnedNote(res.learned.length));
    setEditingHistoryId(null);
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

  const handleConfirmDeleteCleanupModel = async (modelId: string) => {
    setDeletingCleanupId(modelId);
    try {
      await onDeleteCleanupModel(modelId);
      setConfirmDeleteCleanupId(null);
    } finally {
      setDeletingCleanupId(null);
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
      await onUpdateConfig({
        ...config,
        speech_engine: "whisper",
        custom_model_path: selected,
      });
    }
  };

  const handlePickCustomCleanupModel = async () => {
    if (!isTauriRuntime()) return;
    const selected = await open({
      multiple: false,
      title: t.cleanup.customGgufDialogTitle,
      filters: [{ name: "GGUF Model", extensions: ["gguf"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      await onUpdateConfig({
        ...config,
        cleanup_provider: "in_app",
        custom_cleanup_model_path: selected,
      });
    }
  };

  const pickPreferredModel = (probe: ExternalLlmProbe, current: string): string => {
    if (current && probe.models.some((m) => m.id === current)) {
      return current;
    }
    const loaded = probe.models.find((m) => m.loaded);
    if (loaded) return loaded.id;
    return probe.models[0]?.id ?? "";
  };

  const handleApplyDetectedServer = async (probe: ExternalLlmProbe) => {
    setExternalProbe(probe);
    setExternalUrlDraft(probe.base_url);
    const chosenModel = pickPreferredModel(probe, config.external_llm_model);
    setExternalModelDraft(chosenModel);
    await onUpdateConfig({
      ...config,
      cleanup_provider: "external_server",
      external_llm_url: probe.base_url,
      external_llm_model: chosenModel,
    });
  };

  const handleDetectServers = async () => {
    setDetectingServers(true);
    setDetectAttempted(true);
    try {
      const found = await api.detectExternalLlmServers();
      setDetectedServers(found);
      if (found.length > 0) {
        await handleApplyDetectedServer(found[0]);
      }
    } finally {
      setDetectingServers(false);
    }
  };

  const handleProbeExternal = async (rawUrl?: string) => {
    const targetUrl = (rawUrl ?? externalUrlDraft).trim();
    if (!targetUrl) return;
    setProbingExternal(true);
    try {
      const apiKey = externalApiKeyDraft.trim();
      const probe = await api.probeExternalLlmServer(targetUrl, apiKey);
      setExternalProbe(probe);
      const nextUrl = probe.base_url || targetUrl;
      setExternalUrlDraft(nextUrl);
      const nextModel = probe.reachable
        ? pickPreferredModel(probe, externalModelDraft.trim())
        : externalModelDraft.trim();
      setExternalModelDraft(nextModel);
      await onUpdateConfig({
        ...config,
        cleanup_provider: "external_server",
        external_llm_url: nextUrl,
        external_llm_model: nextModel,
        external_llm_api_key: apiKey,
      });
    } finally {
      setProbingExternal(false);
    }
  };

  const handleCommitExternalApiKey = async () => {
    const trimmed = externalApiKeyDraft.trim();
    if (trimmed === config.external_llm_api_key) return;
    await onUpdateConfig({
      ...config,
      external_llm_api_key: trimmed,
    });
  };

  const handleSwitchCleanupProvider = async (nextProvider: CleanupProvider) => {
    await onUpdateConfig({
      ...config,
      cleanup_provider: nextProvider,
    });
    if (nextProvider === "external_server" && !externalProbe && !probingExternal) {
      void handleProbeExternal(config.external_llm_url);
    }
  };

  const handleCommitExternalModel = async () => {
    const trimmed = externalModelDraft.trim();
    if (trimmed === config.external_llm_model) return;
    await onUpdateConfig({
      ...config,
      external_llm_model: trimmed,
    });
  };

  const handleOpenExternalLink = async (url: string) => {
    if (isTauriRuntime()) {
      await openUrl(url).catch(() => {});
    } else {
      window.open(url, "_blank", "noopener,noreferrer");
    }
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    setUpdateError(null);
    setPendingTauriUpdate(null);
    try {
      // Only use Tauri's in-app self-updater on Direct DMG installs.
      // Homebrew installations check GitHub Releases passively and never fight Brew.
      if (isTauriRuntime() && appMeta.install_channel === "direct") {
        const update = await checkTauriUpdate();
        if (update?.available) {
          setPendingTauriUpdate(update);
          setReleaseCheck({
            current_version: appMeta.version,
            latest_version: update.version,
            update_available: true,
            install_channel: "direct",
            release_url: appMeta.releases_url,
            upgrade_command: null,
            notes: update.body ?? null,
          });
        } else {
          setReleaseCheck({
            current_version: appMeta.version,
            latest_version: appMeta.version,
            update_available: false,
            install_channel: "direct",
            release_url: appMeta.releases_url,
            upgrade_command: null,
            notes: null,
          });
        }
      } else {
        const res = await api.checkGithubLatestRelease();
        setReleaseCheck(res);
      }
    } catch (err) {
      setUpdateError(String(err));
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleInstallDirectUpdate = async () => {
    if (!pendingTauriUpdate) return;
    setInstallingUpdate(true);
    setUpdateError(null);
    try {
      await pendingTauriUpdate.downloadAndInstall();
      await relaunch();
    } catch (err) {
      setUpdateError(String(err));
      setInstallingUpdate(false);
    }
  };

  const handleCopyBrewUpgrade = async (cmd: string) => {
    await api.copyText(cmd);
    setCopiedBrewCmd(true);
    window.setTimeout(() => setCopiedBrewCmd(false), 1600);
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
              Dicta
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
                {shortModelMeta(currentModelId)}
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

          <button
            type="button"
            className={`mac-nav__item ${tab === "about" ? "is-selected" : ""}`}
            aria-current={tab === "about" ? "page" : undefined}
            onClick={() => navigate("about")}
          >
            <span className="mac-nav__glyph">
              <Info size={15} />
            </span>
            <span className="mac-nav__label">{t.tabs.about}</span>
          </button>
        </div>

        <div className="mac-nav__footer">
          {!systemReady && (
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
          )}
          <button
            type="button"
            className="mac-nav__credit"
            onClick={() => navigate("about")}
            aria-label={t.tabs.about}
          >
            <span className="mac-nav__credit-badge" aria-label="dotfn">
              <DotfnMark size={12} />
            </span>
            <span className="mac-mono">v{appMeta.version}</span>
          </button>
        </div>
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

                  {config.auto_paste && (
                    <Row
                      label={t.general.anchorTargetLabel}
                      hint={t.general.anchorTargetHint}
                      htmlFor="anchor-target-toggle"
                    >
                      <Switch
                        id="anchor-target-toggle"
                        label={t.general.anchorTargetLabel}
                        checked={config.anchor_target_on_start}
                        onChange={(anchor_target_on_start) =>
                          onUpdateConfig({ ...config, anchor_target_on_start })
                        }
                      />
                    </Row>
                  )}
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
                    const selected = currentModelId === item.spec.id;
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
                                      onUpdateConfig(
                                        withModel(config, item.spec.id),
                                      );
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
                <Section
                  title={t.cleanup.sectionTitle}
                  footer={
                    cleanupActive && config.cleanup_provider === "rules_only"
                      ? t.cleanup.rulesOnlyFooter
                      : undefined
                  }
                >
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

                  {cleanupActive && (
                    <Row
                      label={t.cleanup.providerLabel}
                      hint={t.cleanup.providerHint}
                    >
                      <Segmented<CleanupProvider>
                        value={config.cleanup_provider}
                        label={t.cleanup.providerAria}
                        options={[
                          { value: "in_app", label: t.cleanup.providerInApp },
                          {
                            value: "external_server",
                            label: t.cleanup.providerExternal,
                          },
                          {
                            value: "rules_only",
                            label: t.cleanup.providerRulesOnly,
                          },
                        ]}
                        onChange={(provider) =>
                          void handleSwitchCleanupProvider(provider)
                        }
                      />
                    </Row>
                  )}
                </Section>

                {config.cleanup_provider === "in_app" && (
                  <Section
                    title={t.cleanup.modelsSectionTitle}
                    footer={t.cleanup.modelsSectionFooter}
                    disabled={!cleanupActive}
                  >
                    {cleanupModels.map((item) => {
                      const selected =
                        !config.custom_cleanup_model_path &&
                        config.cleanup_model_id === item.spec.id;
                      const activeDownload =
                        isDownloading &&
                        downloadProgress?.model_id === item.spec.id;
                      const copy = t.cleanup.catalog[item.spec.id];
                      const modelName = copy?.name ?? item.spec.name;
                      const confirmingDelete =
                        confirmDeleteCleanupId === item.spec.id;
                      const deletingThis = deletingCleanupId === item.spec.id;
                      const deleteLabel = t.cleanup.deleteTooltip(
                        modelName,
                        item.spec.size_mb,
                      );

                      return (
                        <div
                          key={item.spec.id}
                          className="mac-row mac-row--model"
                        >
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
                            <div className="mac-row__hint">
                              {item.spec.license}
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
                                  aria-label={t.models.confirmGroupAria(
                                    modelName,
                                  )}
                                >
                                  <button
                                    type="button"
                                    className="mac-btn"
                                    disabled={deletingThis}
                                    onClick={() =>
                                      setConfirmDeleteCleanupId(null)
                                    }
                                  >
                                    {t.common.cancel}
                                  </button>
                                  <button
                                    type="button"
                                    className="mac-btn mac-btn--danger-solid"
                                    aria-label={t.cleanup.confirmDeleteAria(
                                      modelName,
                                      item.spec.size_mb,
                                    )}
                                    disabled={
                                      deletingCleanupId !== null ||
                                      dictationBusy
                                    }
                                    onClick={() =>
                                      handleConfirmDeleteCleanupModel(
                                        item.spec.id,
                                      )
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
                                      disabled={deletingCleanupId !== null}
                                      onClick={() => {
                                        setConfirmDeleteCleanupId(null);
                                        onUpdateConfig({
                                          ...config,
                                          cleanup_provider: "in_app",
                                          cleanup_model_id: item.spec.id,
                                          custom_cleanup_model_path: null,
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
                                      deletingCleanupId !== null ||
                                      dictationBusy ||
                                      activeDownload
                                    }
                                    onClick={() =>
                                      setConfirmDeleteCleanupId(item.spec.id)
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
                                disabled={
                                  isDownloading || deletingCleanupId !== null
                                }
                                onClick={() => {
                                  setConfirmDeleteCleanupId(null);
                                  onDownloadCleanupModel(item.spec.id);
                                }}
                              >
                                <Download size={13} /> {t.common.download}
                              </button>
                            )}
                          </div>
                        </div>
                      );
                    })}

                    <Row
                      label={t.cleanup.customGgufLabel}
                      hint={
                        <span
                          className="mac-mono"
                          title={config.custom_cleanup_model_path ?? undefined}
                        >
                          {config.custom_cleanup_model_path
                            ? fileBasename(config.custom_cleanup_model_path)
                            : t.common.none}
                        </span>
                      }
                    >
                      <div className="mac-inline-actions">
                        {config.custom_cleanup_model_path && (
                          <button
                            type="button"
                            className="mac-btn mac-btn--destructive"
                            onClick={() =>
                              onUpdateConfig({
                                ...config,
                                custom_cleanup_model_path: null,
                              })
                            }
                          >
                            {t.common.remove}
                          </button>
                        )}
                        <button
                          type="button"
                          className="mac-btn"
                          onClick={() => void handlePickCustomCleanupModel()}
                        >
                          <FolderOpen size={13} /> {t.common.choose}
                        </button>
                      </div>
                    </Row>
                  </Section>
                )}

                {config.cleanup_provider === "external_server" && (
                  <Section
                    title={t.cleanup.externalSectionTitle}
                    footer={t.cleanup.externalSectionFooter}
                    disabled={!cleanupActive}
                    action={
                      <button
                        type="button"
                        className="mac-btn mac-btn--compact"
                        disabled={!cleanupActive || detectingServers}
                        onClick={() => void handleDetectServers()}
                      >
                        <Search
                          size={12}
                          className={detectingServers ? "mac-spin" : ""}
                        />{" "}
                        {detectingServers
                          ? t.cleanup.externalDetecting
                          : t.cleanup.externalDetectBtn}
                      </button>
                    }
                  >
                    {detectAttempted && (
                      <div className="mac-row mac-row--stack">
                        {detectedServers.length > 0 ? (
                          <>
                            <span className="mac-row__hint">
                              {t.cleanup.externalDetectedHint}
                            </span>
                            <div
                              className="mac-history__info"
                              style={{ flexWrap: "wrap", gap: 6 }}
                            >
                              {detectedServers.map((srv) => {
                                const isCurrent =
                                  srv.base_url === config.external_llm_url;
                                return (
                                  <button
                                    key={srv.base_url}
                                    type="button"
                                    className={`mac-btn mac-btn--compact ${isCurrent ? "mac-btn--primary" : ""}`}
                                    onClick={() =>
                                      void handleApplyDetectedServer(srv)
                                    }
                                  >
                                    <Server size={12} /> {srv.server_label} ·{" "}
                                    {srv.models.length}
                                  </button>
                                );
                              })}
                            </div>
                          </>
                        ) : (
                          <span className="mac-row__hint">
                            {t.cleanup.externalNoneDetected}
                          </span>
                        )}
                      </div>
                    )}

                    <Row
                      label={t.cleanup.externalUrlLabel}
                      htmlFor="external-llm-url"
                    >
                      <div className="mac-row__control-grow">
                        <input
                          id="external-llm-url"
                          className="mac-input mac-input--url"
                          type="url"
                          value={externalUrlDraft}
                          placeholder={t.cleanup.externalUrlPlaceholder}
                          onChange={(e) => setExternalUrlDraft(e.target.value)}
                          onKeyDown={(e) => {
                            if (e.key === "Enter") {
                              e.preventDefault();
                              void handleProbeExternal();
                            }
                          }}
                        />
                        <button
                          type="button"
                          className="mac-btn mac-btn--compact"
                          disabled={
                            probingExternal || !externalUrlDraft.trim()
                          }
                          onClick={() => void handleProbeExternal()}
                        >
                          {probingExternal ? (
                            <RefreshCw size={12} className="mac-spin" />
                          ) : null}
                          {t.cleanup.externalTestBtn}
                        </button>
                      </div>
                    </Row>

                    <Row
                      label={t.cleanup.externalModelLabel}
                      htmlFor="external-llm-model"
                    >
                      {externalProbe?.reachable &&
                      externalProbe.models.length > 0 ? (
                        <select
                          id="external-llm-model"
                          className="mac-select"
                          value={config.external_llm_model}
                          onChange={(e) => {
                            const val = e.target.value;
                            setExternalModelDraft(val);
                            void onUpdateConfig({
                              ...config,
                              external_llm_model: val,
                            });
                          }}
                        >
                          <option value="">
                            {t.cleanup.externalModelAuto}
                          </option>
                          {config.external_llm_model &&
                            !externalProbe.models.some(
                              (m) => m.id === config.external_llm_model,
                            ) && (
                              <option value={config.external_llm_model}>
                                {config.external_llm_model}
                              </option>
                            )}
                          {externalProbe.models.map((m) => (
                            <option key={m.id} value={m.id}>
                              {m.id}
                              {m.loaded
                                ? ` · ${t.cleanup.externalModelLoadedTag}`
                                : ""}
                            </option>
                          ))}
                        </select>
                      ) : (
                        <input
                          id="external-llm-model"
                          className="mac-input"
                          type="text"
                          value={externalModelDraft}
                          placeholder={t.cleanup.externalModelAuto}
                          onChange={(e) =>
                            setExternalModelDraft(e.target.value)
                          }
                          onBlur={() => void handleCommitExternalModel()}
                          onKeyDown={(e) => {
                            if (e.key === "Enter") {
                              e.preventDefault();
                              void handleCommitExternalModel();
                            }
                          }}
                        />
                      )}
                    </Row>

                    <Row
                      label={t.cleanup.externalApiKeyLabel}
                      htmlFor="external-llm-apikey"
                    >
                      <input
                        id="external-llm-apikey"
                        className="mac-input mac-input--url"
                        type="password"
                        value={externalApiKeyDraft}
                        placeholder={t.cleanup.externalApiKeyPlaceholder}
                        onChange={(e) =>
                          setExternalApiKeyDraft(e.target.value)
                        }
                        onBlur={() => void handleCommitExternalApiKey()}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") {
                            e.preventDefault();
                            void handleCommitExternalApiKey();
                          }
                        }}
                      />
                    </Row>

                    {externalProbe && (
                      <div className="mac-row">
                        <div className="mac-row__text">
                          {externalProbe.reachable ? (
                            <span className="mac-status mac-status--ok">
                              <Check size={14} />{" "}
                              {t.cleanup.externalConnected(
                                externalProbe.server_label,
                                externalProbe.models.length,
                              )}
                            </span>
                          ) : (
                            <>
                              <span className="mac-status mac-status--warn">
                                {t.cleanup.externalUnreachable}
                              </span>
                              {externalProbe.error && (
                                <div className="mac-row__hint mac-mono">
                                  {externalProbe.error}
                                </div>
                              )}
                            </>
                          )}
                        </div>
                      </div>
                    )}
                  </Section>
                )}

                <Section
                  title={t.cleanup.glossaryTitle}
                  footer={t.cleanup.glossaryHint}
                  action={
                    <span className="mac-section__count tabular">
                      {config.custom_words.length} / 50
                    </span>
                  }
                >
                  <div className="mac-row">
                    <input
                      className="mac-input"
                      aria-label={t.cleanup.glossaryPlaceholder}
                      placeholder={t.cleanup.glossaryPlaceholder}
                      value={newWord}
                      onChange={(e) => setNewWord(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") {
                          e.preventDefault();
                          void handleAddWord();
                        }
                      }}
                    />
                    <button
                      type="button"
                      className={`mac-btn ${newWord.trim() ? "mac-btn--primary" : ""}`}
                      disabled={!newWord.trim()}
                      onClick={() => void handleAddWord()}
                    >
                      {t.cleanup.glossaryAdd}
                    </button>
                  </div>
                  <div className="mac-row mac-row--stack">
                    {config.custom_words.length === 0 ? (
                      <span className="mac-row__empty">
                        {t.cleanup.glossaryEmpty}
                      </span>
                    ) : (
                      <div className="mac-chips">
                        {config.custom_words.map((word) => (
                          <button
                            key={word}
                            type="button"
                            className="mac-chip"
                            aria-label={t.cleanup.glossaryRemoveAria(word)}
                            onClick={() => void handleRemoveWord(word)}
                          >
                            <span>{word}</span>
                            <span className="mac-chip__x" aria-hidden="true">
                              <X size={11} />
                            </span>
                          </button>
                        ))}
                      </div>
                    )}
                  </div>
                </Section>

                {config.speech_engine === "tinyasr" && (
                  <Section>
                    <Row
                      label={t.cleanup.technicalTermsLabel}
                      hint={t.cleanup.technicalTermsHint}
                      htmlFor="technical-terms-toggle"
                    >
                      <Switch
                        id="technical-terms-toggle"
                        label={t.cleanup.technicalTermsLabel}
                        checked={config.fix_technical_terms}
                        onChange={(fix_technical_terms) =>
                          onUpdateConfig({ ...config, fix_technical_terms })
                        }
                      />
                    </Row>
                  </Section>
                )}

                <Section
                  title={t.cleanup.learnedTitle}
                  footer={t.cleanup.learnedHint}
                  action={
                    config.learned_replacements.length > 0 ? (
                      <span className="mac-section__count tabular">
                        {config.learned_replacements.length}
                      </span>
                    ) : undefined
                  }
                >
                  <div className="mac-row mac-row--stack">
                    {config.learned_replacements.length === 0 ? (
                      <span className="mac-row__empty">
                        {t.cleanup.learnedEmpty}
                      </span>
                    ) : (
                      <div className="mac-chips">
                        {config.learned_replacements.map((pair) => (
                          <button
                            key={pair.from}
                            type="button"
                            className="mac-chip"
                            aria-label={t.cleanup.learnedRemoveAria(pair.from)}
                            onClick={() => void handleRemoveLearned(pair.from)}
                          >
                            <span>{pair.from}</span>
                            <span className="mac-chip__arrow" aria-hidden="true">
                              →
                            </span>
                            <span>{pair.to}</span>
                            <span className="mac-chip__x" aria-hidden="true">
                              <X size={11} />
                            </span>
                          </button>
                        ))}
                      </div>
                    )}
                  </div>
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
                            {editingHistoryId !== item.id && (
                              <button
                                type="button"
                                className="mac-btn mac-btn--compact"
                                aria-label={t.history.editAria}
                                onClick={() =>
                                  handleStartEditing(item.id, item.final_text)
                                }
                              >
                                <Pencil size={12} /> {t.history.edit}
                              </button>
                            )}
                          </div>
                          {editingHistoryId === item.id ? (
                            <div className="mac-row mac-row--stack">
                              <textarea
                                className="mac-textarea"
                                aria-label={t.history.editAria}
                                value={editedHistoryText}
                                onChange={(e) =>
                                  setEditedHistoryText(e.target.value)
                                }
                                rows={3}
                              />
                              <div className="mac-history__info">
                                <button
                                  type="button"
                                  className="mac-btn mac-btn--primary mac-btn--compact"
                                  disabled={!editedHistoryText.trim()}
                                  onClick={() => void handleSaveCorrection(item.id)}
                                >
                                  {t.history.saveLearning}
                                </button>
                                <button
                                  type="button"
                                  className="mac-btn mac-btn--compact"
                                  onClick={() => setEditingHistoryId(null)}
                                >
                                  {t.history.cancelEdit}
                                </button>
                              </div>
                            </div>
                          ) : (
                            <p className="mac-history__final">
                              {item.final_text}
                            </p>
                          )}
                          {learningNote && editingHistoryId === null && (
                            <p className="mac-row__hint">{learningNote}</p>
                          )}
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

            {tab === "about" && (
              <>
                <div className="mac-about-hero">
                  <DictaTile phase="idle" ready={true} size="md" />
                  <div className="mac-about-hero__text">
                    <div className="mac-about-hero__title-row">
                      <h2 className="mac-about-hero__name">Dicta</h2>
                      <span className="mac-about-version tabular">
                        v{appMeta.version}
                      </span>
                    </div>
                    <div className="mac-row__hint">{t.about.tagline}</div>
                  </div>
                </div>

                <Section
                  title={t.about.creatorSection}
                  footer={t.about.creatorFooter}
                >
                  <div className="mac-row mac-creator-row">
                    <span className="mac-creator-tile" aria-label="dotfn">
                      <DotfnMark size={17} />
                    </span>
                    <div className="mac-creator-body">
                      <div className="mac-creator-head">
                        <span className="mac-creator-name">
                          Nicolás Jiménez
                        </span>
                        <span className="mac-creator-sep" aria-hidden="true">
                          ·
                        </span>
                        <span className="mac-creator-loc">
                          {t.about.location}
                        </span>
                      </div>
                      <p className="mac-creator-role">{t.about.role}</p>
                      <p className="mac-creator-bio">{t.about.bio}</p>
                    </div>
                  </div>

                  <div className="mac-row mac-about-links-row">
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary mac-btn--compact"
                      onClick={() =>
                        void handleOpenExternalLink(
                          lang === "es"
                            ? "https://dotfn.dev"
                            : "https://dotfn.dev/en",
                        )
                      }
                    >
                      <Globe size={13} />
                      <span>{t.about.websiteLabel}</span>
                      <ArrowUpRight size={12} />
                    </button>

                    <div className="mac-about-socials">
                      <button
                        type="button"
                        className="mac-btn mac-btn--compact"
                        onClick={() =>
                          void handleOpenExternalLink(
                            "https://www.linkedin.com/in/dotfn",
                          )
                        }
                      >
                        <LinkedInIcon size={12} />
                        <span>LinkedIn</span>
                      </button>
                      <button
                        type="button"
                        className="mac-btn mac-btn--compact"
                        onClick={() =>
                          void handleOpenExternalLink(
                            "https://github.com/dotfn",
                          )
                        }
                      >
                        <GithubIcon size={13} />
                        <span>GitHub</span>
                      </button>
                      <button
                        type="button"
                        className="mac-btn mac-btn--compact"
                        onClick={() =>
                          void handleOpenExternalLink("https://x.com/dotfn_")
                        }
                      >
                        <XIcon size={11} />
                        <span>X</span>
                      </button>
                      <button
                        type="button"
                        className="mac-btn mac-btn--compact"
                        onClick={() =>
                          void handleOpenExternalLink(
                            "mailto:dotfn.contact@gmail.com?subject=Dicta%20for%20macOS",
                          )
                        }
                      >
                        <Mail size={12} />
                        <span>{t.about.emailLabel}</span>
                      </button>
                    </div>
                  </div>
                </Section>

                <Section title={t.about.detailsSection}>
                  <Row
                    label={t.about.updatesLabel}
                    hint={
                      updateError ? (
                        <span className="mac-status mac-status--warn">
                          {updateError}
                        </span>
                      ) : releaseCheck ? (
                        releaseCheck.update_available &&
                        releaseCheck.latest_version ? (
                          <span className="mac-status mac-status--ok">
                            {t.about.updateAvailable(
                              releaseCheck.latest_version,
                            )}
                          </span>
                        ) : (
                          t.about.upToDate
                        )
                      ) : undefined
                    }
                  >
                    <div className="mac-inline-actions">
                      {releaseCheck?.update_available &&
                      appMeta.install_channel === "direct" &&
                      pendingTauriUpdate ? (
                        <button
                          type="button"
                          className="mac-btn mac-btn--primary mac-btn--compact"
                          disabled={installingUpdate}
                          onClick={() => void handleInstallDirectUpdate()}
                        >
                          <Download size={12} />
                          <span>
                            {installingUpdate
                              ? t.about.installingUpdate
                              : t.about.installUpdate(
                                  pendingTauriUpdate.version,
                                )}
                          </span>
                        </button>
                      ) : releaseCheck?.update_available &&
                        appMeta.install_channel === "homebrew" &&
                        appMeta.upgrade_command ? (
                        <button
                          type="button"
                          className="mac-btn mac-btn--primary mac-btn--compact"
                          onClick={() =>
                            void handleCopyBrewUpgrade(appMeta.upgrade_command!)
                          }
                        >
                          {copiedBrewCmd ? (
                            <Check size={12} />
                          ) : (
                            <Copy size={12} />
                          )}
                          <span>
                            {copiedBrewCmd
                              ? t.common.copied
                              : t.about.copyBrewUpgrade}
                          </span>
                        </button>
                      ) : (
                        <button
                          type="button"
                          className="mac-btn mac-btn--compact"
                          disabled={checkingUpdate}
                          onClick={() => void handleCheckUpdates()}
                        >
                          <RefreshCw
                            size={12}
                            className={checkingUpdate ? "mac-spin" : ""}
                          />
                          <span>
                            {checkingUpdate
                              ? t.about.checkingUpdates
                              : t.about.checkUpdates}
                          </span>
                        </button>
                      )}
                    </div>
                  </Row>
                  <Row label={t.about.installSourceLabel}>
                    <span className="mac-mono">
                      {t.about.channelLabels[appMeta.install_channel]}
                    </span>
                  </Row>
                  <Row label={t.about.privacyLabel}>
                    <span className="mac-row__hint">{t.about.privacyValue}</span>
                  </Row>
                  <Row label={t.about.engineLabel}>
                    <span className="mac-mono">{t.about.engineValue}</span>
                  </Row>
                  <Row label={t.about.stackLabel}>
                    <span className="mac-mono">{t.about.stackValue}</span>
                  </Row>
                </Section>
              </>
            )}
          </div>
        </div>
      </main>
    </div>
  );
}
