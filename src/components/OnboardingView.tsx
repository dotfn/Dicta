import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Check,
  Download,
  FolderOpen,
  Mic,
  RefreshCw,
  ShieldCheck,
  X,
} from "lucide-react";
import { api, isTauriRuntime } from "../api";
import { getTranslations } from "../i18n";
import { DictaTile, IconTile, Row, Section, Segmented } from "./primitives";
import type {
  AppConfig,
  DownloadProgressEvent,
  ModelStatus,
  PermissionsStatus,
  ResolvedUiLanguage,
  UiLanguage,
} from "../types";
import { TINYASR_MODEL_ID, activeModelId } from "../types";

interface OnboardingViewProps {
  config: AppConfig;
  lang: ResolvedUiLanguage;
  permissions: PermissionsStatus;
  models: ModelStatus[];
  downloadProgress: DownloadProgressEvent | null;
  bannerError: string | null;
  onDismissError: () => void;
  onRefreshPermissions: () => Promise<void>;
  onDownloadModel: (modelId: string) => Promise<void>;
  onCancelDownload: () => Promise<void>;
  onUpdateConfig: (next: AppConfig) => Promise<void>;
  onComplete: () => Promise<void>;
}

const IS_MAC =
  typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

export function OnboardingView({
  config,
  lang,
  permissions,
  models,
  downloadProgress,
  bannerError,
  onDismissError,
  onRefreshPermissions,
  onDownloadModel,
  onCancelDownload,
  onUpdateConfig,
  onComplete,
}: OnboardingViewProps) {
  const t = getTranslations(lang);
  const [testDraft, setTestDraft] = useState("");
  const [checkingPerms, setCheckingPerms] = useState(false);
  const [requestingMic, setRequestingMic] = useState(false);

  const trafficLights = isTauriRuntime() && IS_MAC;
  const micReady = permissions.microphone === "authorized";
  const axReady = permissions.accessibility;
  const currentModelId = activeModelId(config);
  const modelReady =
    currentModelId === null ||
    models.some((m) => m.spec.id === currentModelId && m.installed);
  const allReady = micReady && axReady && modelReady;
  const isDownloading = downloadProgress?.status === "downloading";
  const hotkeyMeta = t.hotkeys[config.hotkey] ?? t.hotkeys.right_option;

  // A new install starts with TinyASR chosen, so fetch it without asking. Once: cancelling
  // must not start it again.
  const offeredDownload = useRef(false);
  const needsTinyAsr =
    currentModelId === TINYASR_MODEL_ID && models.length > 0 && !modelReady;
  useEffect(() => {
    if (!needsTinyAsr || offeredDownload.current) return;
    offeredDownload.current = true;
    if (!isDownloading) void onDownloadModel(TINYASR_MODEL_ID);
  }, [needsTinyAsr, isDownloading, onDownloadModel]);

  const handleRefreshPerms = async () => {
    setCheckingPerms(true);
    try {
      await onRefreshPermissions();
    } finally {
      setCheckingPerms(false);
    }
  };

  const handleRequestMic = async () => {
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

  const handleRequestAx = async () => {
    await api.requestAccessibility();
    await api.openSystemSettings("accessibility");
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

  return (
    <div
      className={`mac-app mac-app--onboarding ${trafficLights ? "mac-app--traffic" : ""}`}
    >
      <main className="mac-main">
        <header
          className="mac-toolbar mac-toolbar--onboarding"
          data-tauri-drag-region
        >
          <div className="mac-toolbar__titles" data-tauri-drag-region>
            <span className="mac-toolbar__title" data-tauri-drag-region>
              {t.onboarding.title}
            </span>
          </div>

          <Segmented<UiLanguage>
            value={config.ui_language}
            label={t.general.uiLanguageAria}
            options={[
              { value: "system", label: t.general.system },
              { value: "en", label: "EN" },
              { value: "es", label: "ES" },
            ]}
            onChange={(ui_language) =>
              onUpdateConfig({ ...config, ui_language })
            }
          />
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
          <div className="mac-content__inner mac-content__inner--narrow">
            <header className="mac-onboarding-head">
              <DictaTile phase="idle" ready={allReady} size="md" />
              <div className="mac-row__text">
                <h1 className="mac-onboarding-head__title">
                  {t.onboarding.headline}
                </h1>
                <p className="mac-row__hint">{t.onboarding.subtitle}</p>
              </div>
            </header>

            <Section
              title={t.onboarding.permissionsSection}
              action={
                <button
                  type="button"
                  className="mac-btn mac-btn--compact"
                  onClick={handleRefreshPerms}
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
                hint={t.onboarding.microphoneHint}
              >
                {micReady ? (
                  <span className="mac-status mac-status--ok">
                    <Check size={14} /> {t.common.authorized}
                  </span>
                ) : (
                  <div className="mac-inline-actions">
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary"
                      onClick={handleRequestMic}
                      disabled={requestingMic}
                    >
                      {requestingMic
                        ? t.common.requesting
                        : t.onboarding.request}
                    </button>
                    <button
                      type="button"
                      className="mac-btn"
                      onClick={() => api.openSystemSettings("microphone")}
                    >
                      {t.common.openSettings}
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
                hint={t.onboarding.accessibilityHint(hotkeyMeta.label)}
              >
                {axReady ? (
                  <span className="mac-status mac-status--ok">
                    <Check size={14} /> {t.common.authorized}
                  </span>
                ) : (
                  <button
                    type="button"
                    className="mac-btn mac-btn--primary"
                    onClick={handleRequestAx}
                  >
                    {t.onboarding.enableInSettings}
                  </button>
                )}
              </Row>
            </Section>

            <Section
              title={t.onboarding.modelSection}
              footer={t.models.whisperSectionFooter}
              action={
                <button
                  type="button"
                  className="mac-btn mac-btn--compact"
                  onClick={handlePickCustomModel}
                >
                  <FolderOpen size={12} /> {t.onboarding.customBinButton}
                </button>
              }
            >
              {models.map((item) => {
                const activeDownload =
                  isDownloading && downloadProgress?.model_id === item.spec.id;
                const copy = t.models.catalog[item.spec.id];
                return (
                  <div key={item.spec.id} className="mac-row mac-row--model">
                    <div className="mac-row__text">
                      <div className="mac-model__head">
                        <span className="mac-row__label">
                          {copy?.name ?? item.spec.name}
                        </span>
                        {item.spec.recommended && (
                          <span className="mac-pill-tag">
                            {t.models.defaultTag}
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
                        <span className="mac-status mac-status--ok">
                          <Check size={14} /> {t.common.ready}
                        </span>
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
                          disabled={isDownloading}
                          onClick={() => onDownloadModel(item.spec.id)}
                        >
                          <Download size={13} /> {t.common.download}
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </Section>

            {allReady && (
              <Section
                title={t.onboarding.testSection}
                footer={t.onboarding.testFooter(hotkeyMeta.cap)}
              >
                <div className="mac-row mac-row--stack">
                  <textarea
                    className="mac-textarea"
                    rows={2}
                    value={testDraft}
                    onChange={(e) => setTestDraft(e.target.value)}
                    placeholder={t.onboarding.testPlaceholder}
                    aria-label={t.onboarding.testAria}
                  />
                </div>
              </Section>
            )}
          </div>
        </div>

        <footer className="mac-onboarding-footer">
          <span className="mac-row__hint">
            {allReady
              ? t.onboarding.readyFooter
              : t.onboarding.incompleteFooter}
          </span>
          <button
            type="button"
            className="mac-btn mac-btn--primary"
            onClick={onComplete}
          >
            {allReady ? t.onboarding.startButton : t.onboarding.continueButton}
          </button>
        </footer>
      </main>
    </div>
  );
}
