import { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { AlertTriangle, Check, Sparkles } from "lucide-react";
import { api, isTauriRuntime } from "../api";
import type { PipelinePhase, PipelineStateEvent } from "../types";

// 9 balanced waveform bars (Wispr Flow style)
const BAR_WEIGHTS = [0.34, 0.58, 0.84, 1.0, 0.92, 1.0, 0.8, 0.54, 0.34];

function previewFromQuery(): { state: PipelineStateEvent; level: number } | null {
  if (typeof window === "undefined") return null;
  const preview = new URLSearchParams(window.location.search).get("preview");
  if (!preview) return null;

  if (preview === "minimal_bar") {
    return {
      level: 0,
      state: {
        phase: "idle",
        message: null,
        preview: null,
        duration_ms: null,
        cleanup_source: null,
        hotkey_cap: "⌥ Der",
        hud_idle_mode: "minimal_bar",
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
    return {
      level: phase === "recording" ? 0.78 : 0,
      state: {
        phase,
        message:
          phase === "done"
            ? "Pegado · 280 ms"
            : phase === "error"
              ? "Falta modelo Whisper"
              : null,
        preview: null,
        duration_ms: null,
        cleanup_source: null,
        hotkey_cap: "⌥ Der",
        hud_idle_mode: "hidden",
      },
    };
  }
  return null;
}

export function HudPill() {
  const initialPreview = useMemo(() => previewFromQuery(), []);

  const [state, setState] = useState<PipelineStateEvent>(
    initialPreview?.state ?? {
      phase: "idle",
      message: null,
      preview: null,
      duration_ms: null,
      cleanup_source: null,
      hotkey_cap: "⌥ Der",
      hud_idle_mode: "hidden",
    },
  );
  const [level, setLevel] = useState<number>(initialPreview?.level ?? 0);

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
          aria-label={`dicta listo (${state.hotkey_cap})`}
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
              <span className="hud-label">Escuchando</span>
            </>
          )}

          {state.phase === "transcribing" && (
            <>
              <div className="hud-pulse-bars" aria-hidden="true">
                <span />
                <span />
                <span />
              </div>
              <span className="hud-label">Transcribiendo</span>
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
              <span className="hud-label">Puliendo</span>
            </>
          )}

          {state.phase === "done" && (
            <>
              <span className="hud-check" aria-hidden="true">
                <Check size={11} strokeWidth={3} />
              </span>
              <span className="hud-label hud-label--done">
                {state.message ?? "Pegado"}
              </span>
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
              <span className="hud-label hud-label--err">
                {state.message ?? "Error en dictado"}
              </span>
            </>
          )}
        </div>
      )}
    </div>
  );
}
