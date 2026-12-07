import { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { AlertTriangle, Check, Sparkles } from "lucide-react";
import { api, isTauriRuntime } from "../api";
import {
  applyDocumentLang,
  getBrowserPreferredLanguages,
  getTranslations,
  readForcedLangFromUrl,
  resolveLanguageFromTags,
} from "../i18n";
import type {
  PipelinePhase,
  PipelineStateEvent,
  ResolvedUiLanguage,
} from "../types";

// 9 balanced waveform bars (Wispr Flow style)
const BAR_WEIGHTS = [0.34, 0.58, 0.84, 1.0, 0.92, 1.0, 0.8, 0.54, 0.34];

function defaultHudLang(): ResolvedUiLanguage {
  return (
    readForcedLangFromUrl() ??
    resolveLanguageFromTags(getBrowserPreferredLanguages())
  );
}

function previewFromQuery(): { state: PipelineStateEvent; level: number } | null {
  if (typeof window === "undefined") return null;
  const params = new URLSearchParams(window.location.search);
  const preview = params.get("preview");
  if (!preview) return null;

  const lang = defaultHudLang();
  const cap = lang === "es" ? "⌥ Der" : "⌥ R";

  if (preview === "minimal_bar") {
    return {
      level: 0,
      state: {
        phase: "idle",
        message: null,
        message_code: null,
        preview: null,
        duration_ms: null,
        cleanup_source: null,
        hotkey_cap: cap,
        hud_idle_mode: "minimal_bar",
        ui_language: lang,
      },
    };
  }

  const validPhases: PipelinePhase[] = [
    "recording",
    "transcribing",
    "cleaning",
    "done",
    "error",
  ];
  if (validPhases.includes(preview as PipelinePhase)) {
    const phase = preview as PipelinePhase;
    const errorCode = params.get("code");
    return {
      level: phase === "recording" ? 0.78 : 0,
      state: {
        phase,
        message: null,
        message_code:
          phase === "done"
            ? "pasted"
            : phase === "error"
              ? (errorCode ?? "mic_permission_required")
              : null,
        preview: null,
        duration_ms: phase === "done" ? 280 : null,
        cleanup_source: null,
        hotkey_cap: cap,
        hud_idle_mode: "hidden",
        ui_language: lang,
      },
    };
  }
  return null;
}

export function HudPill() {
  const initialPreview = useMemo(() => previewFromQuery(), []);
  const fallbackLang = useMemo(() => defaultHudLang(), []);

  const [state, setState] = useState<PipelineStateEvent>(
    initialPreview?.state ?? {
      phase: "idle",
      message: null,
      message_code: null,
      preview: null,
      duration_ms: null,
      cleanup_source: null,
      hotkey_cap: fallbackLang === "es" ? "⌥ Der" : "⌥ R",
      hud_idle_mode: "hidden",
      ui_language: fallbackLang,
    },
  );
  const [level, setLevel] = useState<number>(initialPreview?.level ?? 0);

  const lang: ResolvedUiLanguage =
    readForcedLangFromUrl() ?? state.ui_language ?? fallbackLang;
  const t = getTranslations(lang);

  useEffect(() => {
    applyDocumentLang(lang);
  }, [lang]);

  useEffect(() => {
    if (initialPreview || !isTauriRuntime()) return;

    api.getPipelineState().then(setState).catch(() => {});

    const unlistenState = listen<PipelineStateEvent>(
      "pipeline-state",
      (event) => {
        setState(event.payload);
        if (event.payload.phase !== "recording") {
          setLevel(0);
        }
      },
    );

    const unlistenLevel = listen<number>("audio-level", (event) => {
      setLevel(event.payload);
    });

    return () => {
      unlistenState.then((fn) => fn());
      unlistenLevel.then((fn) => fn());
    };
  }, [initialPreview]);

  const bars = useMemo(() => {
    const active = Math.max(0.16, Math.min(1, level));
    return BAR_WEIGHTS.map((w, idx) => {
      const harmonic = 0.86 + ((idx * 13) % 5) * 0.05;
      return Math.min(1, Math.max(0.16, active * w * harmonic));
    });
  }, [level]);

  const doneLabel = useMemo(() => {
    if (state.message_code === "pasted") {
      return typeof state.duration_ms === "number"
        ? t.hud.pastedMs(state.duration_ms)
        : t.hud.pasted;
    }
    if (state.message_code === "copied") {
      return t.hud.copied;
    }
    if (state.message_code === "copied_no_accessibility") {
      return t.hud.copiedNoAccessibility;
    }
    if (state.message_code === "copied_no_field") {
      return t.hud.copiedNoField;
    }
    if (state.message_code === "ready_return_to_field") {
      return t.hud.readyReturnToField;
    }
    return state.message ?? t.hud.pasted;
  }, [state.duration_ms, state.message, state.message_code, t.hud]);

  const errorLabel = useMemo(() => {
    if (state.message_code === "mic_permission_required") {
      return t.hud.micPermissionRequired;
    }
    if (state.message_code === "model_missing") {
      return t.hud.modelMissing;
    }
    if (state.message_code === "stt_timeout") {
      return t.hud.sttTimeout;
    }
    return state.message ?? t.hud.errorFallback;
  }, [state.message, state.message_code, t.hud]);

  const isHiddenIdle =
    state.phase === "idle" && state.hud_idle_mode === "hidden";
  const isMinimalIdle =
    state.phase === "idle" && state.hud_idle_mode === "minimal_bar";

  return (
    <div
      className={`hud-stage ${isHiddenIdle ? "is-hidden" : ""}`}
      role="status"
      aria-live="polite"
      aria-hidden={isHiddenIdle || undefined}
    >
      {isHiddenIdle ? null : isMinimalIdle ? (
        <div
          className="hud-minimal-bar"
          aria-label={t.hud.minimalBarAria(state.hotkey_cap)}
        />
      ) : (
        <div className={`hud-pill phase-${state.phase}`}>
          {state.phase === "recording" && (
            <>
              <span className="hud-rec-dot" aria-hidden="true" />
              <div className="hud-wave" aria-hidden="true">
                {bars.map((h, i) => (
                  <span
                    key={i}
                    className="hud-wave__bar"
                    style={{ transform: `scaleY(${h.toFixed(3)})` }}
                  />
                ))}
              </div>
              <span className="hud-label">{t.hud.listening}</span>
            </>
          )}

          {state.phase === "transcribing" && (
            <>
              <div className="hud-pulse-bars" aria-hidden="true">
                <span />
                <span />
                <span />
              </div>
              <span className="hud-label">{t.hud.transcribing}</span>
            </>
          )}

          {state.phase === "cleaning" && (
            <>
              <Sparkles
                className="hud-icon hud-icon--accent"
                size={14}
                strokeWidth={2.2}
                aria-hidden="true"
              />
              <span className="hud-label">{t.hud.cleaning}</span>
            </>
          )}

          {state.phase === "done" && (
            <>
              <span className="hud-check" aria-hidden="true">
                <Check size={11} strokeWidth={3} />
              </span>
              <span className="hud-label hud-label--done">{doneLabel}</span>
            </>
          )}

          {state.phase === "error" && (
            <>
              <AlertTriangle
                className="hud-icon hud-icon--err"
                size={14}
                strokeWidth={2.2}
                aria-hidden="true"
              />
              <span className="hud-label hud-label--err">{errorLabel}</span>
            </>
          )}
        </div>
      )}
    </div>
  );
}
