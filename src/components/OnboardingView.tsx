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
import { api } from "../api";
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
  onRefreshPermissions: () => Promise<void>;
  onDownloadModel: (modelId: string) => Promise<void>;
  onCancelDownload: () => Promise<void>;
  onUpdateConfig: (next: AppConfig) => Promise<void>;
  onComplete: () => Promise<void>;
}

export function OnboardingView({
  config,
  permissions,
  models,
  downloadProgress,
  onRefreshPermissions,
  onDownloadModel,
  onCancelDownload,
  onUpdateConfig,
  onComplete,
}: OnboardingViewProps) {
  const [testDraft, setTestDraft] = useState("");
  const [checkingPerms, setCheckingPerms] = useState(false);

  const micReady = permissions.microphone === "authorized";
  const axReady = permissions.accessibility;
  const anyModelReady =
    Boolean(config.custom_model_path) || models.some((m) => m.installed);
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
    await api.requestMicrophoneProbe();
    await onRefreshPermissions();
    if (permissions.microphone === "denied") {
      await api.openSystemSettings("microphone");
    }
  };

  const handleRequestAx = async () => {
    await api.requestAccessibility();
    await api.openSystemSettings("accessibility");
  };

  const handlePickCustomModel = async () => {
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
    <div className="onboarding-shell">
      <header className="onboarding-hero">
        <div className="brand-lockup">
          <span className="brand-wordmark">dicta</span>
          <span className="brand-edition">Apple Silicon · Metal</span>
        </div>
        <h1 className="onboarding-title">
          Dictado local, privado y en el acto.
        </h1>
        <p className="onboarding-lead">
          Prepara dos permisos de macOS y descarga un modelo Whisper en tu Mac.
          Sin nube ni cuentas.
        </p>
      </header>

      <div className="onboarding-steps">
        {/* Step 1: Permissions */}
        <section className="setup-section">
          <div className="setup-section-head">
            <div className="step-index">1</div>
            <div>
              <h2>Permisos de macOS</h2>
              <p className="muted-line">
                Necesarios para capturar tu voz, detectar el atajo global y pegar
                en la app activa.
              </p>
            </div>
            <button
              type="button"
              className="btn-ghost btn-sm"
              onClick={handleRefreshPerms}
              disabled={checkingPerms}
            >
              <RefreshCw size={13} className={checkingPerms ? "spin" : ""} />
              Verificar
            </button>
          </div>

          <div className="perm-list">
            <div className="perm-row">
              <div className="perm-info">
                <Mic size={16} />
                <div>
                  <div className="perm-name">Micrófono</div>
                  <div className="perm-desc">
                    Captura audio local al mantener pulsado el atajo.
                  </div>
                </div>
              </div>
              {micReady ? (
                <span className="status-ok">
                  <Check size={14} /> Activo
                </span>
              ) : (
                <div className="perm-actions">
                  <button
                    type="button"
                    className="btn-secondary btn-sm"
                    onClick={handleRequestMic}
                  >
                    Solicitar
                  </button>
                  <button
                    type="button"
                    className="btn-ghost btn-sm"
                    onClick={() => api.openSystemSettings("microphone")}
                  >
                    Abrir Ajustes
                  </button>
                </div>
              )}
            </div>

            <div className="perm-row">
              <div className="perm-info">
                <ShieldCheck size={16} />
                <div>
                  <div className="perm-name">Accesibilidad</div>
                  <div className="perm-desc">
                    Permite escuchar Option derecha y pegar el texto (⌘V) donde
                    esté el cursor.
                  </div>
                </div>
              </div>
              {axReady ? (
                <span className="status-ok">
                  <Check size={14} /> Activo
                </span>
              ) : (
                <button
                  type="button"
                  className="btn-secondary btn-sm"
                  onClick={handleRequestAx}
                >
                  Activar en Ajustes
                </button>
              )}
            </div>
          </div>
        </section>

        {/* Step 2: Whisper Model */}
        <section className="setup-section">
          <div className="setup-section-head">
            <div className="step-index">2</div>
            <div>
              <h2>Modelo local Whisper (ES / EN)</h2>
              <p className="muted-line">
                Se ejecuta en la GPU Metal de tu Mac. Small es el mejor punto de
                partida.
              </p>
            </div>
            <button
              type="button"
              className="btn-ghost btn-sm"
              onClick={handlePickCustomModel}
            >
              <FolderOpen size={13} /> Usar archivo .bin
            </button>
          </div>

          <div className="model-grid">
            {models.map((item) => {
              const activeDownload =
                isDownloading && downloadProgress?.model_id === item.spec.id;
              return (
                <div
                  key={item.spec.id}
                  className={`model-row ${item.installed ? "is-installed" : ""}`}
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
                      <span className="status-ok">
                        <Check size={14} /> Listo
                      </span>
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
        </section>

        {/* Step 3: Live test pad */}
        <section className="setup-section">
          <div className="setup-section-head">
            <div className="step-index">3</div>
            <div>
              <h2>Prueba rápida</h2>
              <p className="muted-line">
                Haz clic en el campo, mantén pulsado{" "}
                <kbd className="inline-kbd">Option ⌥ derecha</kbd>, habla en
                español o inglés y suelta.
              </p>
            </div>
          </div>
          <textarea
            className="test-pad"
            rows={2}
            value={testDraft}
            onChange={(e) => setTestDraft(e.target.value)}
            placeholder="Tu texto dictado aparecerá aquí…"
          />
        </section>
      </div>

      <footer className="onboarding-footer">
        <span className="footer-note">
          {micReady && axReady && anyModelReady
            ? "Todo listo para dictar en cualquier app."
            : "Puedes completar los pasos restantes desde Ajustes cuando quieras."}
        </span>
        <div className="footer-actions">
          <button
            type="button"
            className="btn-primary"
            onClick={onComplete}
          >
            {micReady && axReady && anyModelReady
              ? "Empezar a usar dicta"
              : "Continuar a Ajustes"}
          </button>
        </div>
      </footer>
    </div>
  );
}
