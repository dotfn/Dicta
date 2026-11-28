import { useState } from "react";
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
import { DictaTile, IconTile, Row, Section } from "./primitives";
import type {
  AppConfig,
  DownloadProgressEvent,
  ModelStatus,
  PermissionsStatus,
} from "../types";

interface OnboardingViewProps {
  config: AppConfig;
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
  const [testDraft, setTestDraft] = useState("");
  const [checkingPerms, setCheckingPerms] = useState(false);
  const [requestingMic, setRequestingMic] = useState(false);

  const trafficLights = isTauriRuntime() && IS_MAC;
  const micReady = permissions.microphone === "authorized";
  const axReady = permissions.accessibility;
  const anyModelReady =
    Boolean(config.custom_model_path) || models.some((m) => m.installed);
  const allReady = micReady && axReady && anyModelReady;
  const isDownloading = downloadProgress?.status === "downloading";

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
      title: "Seleccionar modelo GGML de Whisper",
      filters: [{ name: "Whisper GGML", extensions: ["bin", "ggml"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      await onUpdateConfig({
        ...config,
        custom_model_path: selected,
      });
    }
  };

  return (
    <div
      className={`mac-app mac-app--onboarding ${trafficLights ? "mac-app--traffic" : ""}`}
    >
      <main className="mac-main">
        {/* Toda la cabecera superior sirve para arrastrar la ventana en macOS */}
        <header
          className="mac-toolbar mac-toolbar--onboarding"
          data-tauri-drag-region
        >
          <div className="mac-toolbar__titles" data-tauri-drag-region>
            <div className="mac-toolbar__title" data-tauri-drag-region>
              Configuración inicial
            </div>
          </div>
          <div className="mac-toolgroup">
            <button
              type="button"
              className="mac-toolbtn"
              onClick={handleRefreshPerms}
              disabled={checkingPerms}
              aria-label="Verificar permisos"
              title="Verificar permisos"
            >
              <RefreshCw
                size={15}
                className={checkingPerms ? "mac-spin" : ""}
              />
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
          <div className="mac-content__inner mac-content__inner--narrow">
            <header className="mac-hero">
              <DictaTile phase="idle" ready={allReady} size="lg" />
              <div className="mac-hero__text">
                <h1 className="mac-hero__title">
                  Dictado local en Apple Silicon
                </h1>
                <p className="mac-hero__status">
                  Prepara dos permisos de macOS y descarga un modelo Whisper.
                  Sin nube ni cuentas.
                </p>
              </div>
            </header>

            <Section
              title="1. Permisos de macOS"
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
                  Verificar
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
                hint="Captura audio local al mantener pulsado el atajo."
              >
                {micReady ? (
                  <span className="mac-status mac-status--ok">
                    <Check size={14} /> Activo
                  </span>
                ) : (
                  <div className="mac-inline-actions">
                    <button
                      type="button"
                      className="mac-btn mac-btn--primary"
                      onClick={handleRequestMic}
                      disabled={requestingMic}
                    >
                      {requestingMic ? "Solicitando…" : "Solicitar"}
                    </button>
                    <button
                      type="button"
                      className="mac-btn"
                      onClick={() => api.openSystemSettings("microphone")}
                    >
                      Abrir Ajustes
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
                hint="Escucha Option derecha y pega el texto donde esté el cursor."
              >
                {axReady ? (
                  <span className="mac-status mac-status--ok">
                    <Check size={14} /> Activo
                  </span>
                ) : (
                  <button
                    type="button"
                    className="mac-btn mac-btn--primary"
                    onClick={handleRequestAx}
                  >
                    Activar en Ajustes
                  </button>
                )}
              </Row>
            </Section>

            <Section
              title="2. Modelo local Whisper (ES / EN)"
              action={
                <button
                  type="button"
                  className="mac-btn mac-btn--compact"
                  onClick={handlePickCustomModel}
                >
                  <FolderOpen size={12} /> Archivo .bin
                </button>
              }
            >
              {models.map((item) => {
                const activeDownload =
                  isDownloading && downloadProgress?.model_id === item.spec.id;
                return (
                  <div key={item.spec.id} className="mac-row mac-row--model">
                    <div className="mac-row__text">
                      <div className="mac-model__head">
                        <span className="mac-row__label">{item.spec.name}</span>
                        {item.spec.recommended && (
                          <span className="mac-pill-tag">Recomendado</span>
                        )}
                        <span className="mac-mono tabular">
                          {item.spec.size_mb} MB
                        </span>
                      </div>
                      <div className="mac-row__hint">{item.spec.summary}</div>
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
                          <Check size={14} /> Listo
                        </span>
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

            <Section
              title="3. Prueba rápida"
              footer="Haz clic en el campo, mantén pulsado Option ⌥ derecha, dicta en español o inglés y suelta."
            >
              <div className="mac-row mac-row--stack">
                <textarea
                  className="mac-textarea"
                  rows={2}
                  value={testDraft}
                  onChange={(e) => setTestDraft(e.target.value)}
                  placeholder="Tu texto dictado aparecerá aquí…"
                  aria-label="Campo de prueba de dictado"
                />
              </div>
            </Section>
          </div>
        </div>

        <footer className="mac-onboarding-footer">
          <span className="mac-row__hint">
            {allReady
              ? "Todo listo para dictar en cualquier aplicación."
              : "Puedes completar los pasos restantes desde Ajustes."}
          </span>
          <button
            type="button"
            className="mac-btn mac-btn--primary"
            onClick={onComplete}
          >
            {allReady ? "Empezar a usar dicta" : "Continuar a Ajustes"}
          </button>
        </footer>
      </main>
    </div>
  );
}
