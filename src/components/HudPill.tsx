import { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Check, AlertTriangle, Sparkles } from "lucide-react";
import { api } from "../api";
import type { PipelineStateEvent } from "../types";

const BAR_WEIGHTS = [0.42, 0.72, 1.0, 0.84, 0.96, 0.68, 0.45];

export function HudPill() {
  const [state, setState] = useState<PipelineStateEvent>({
    phase: "idle",
    message: null,
    preview: null,
    duration_ms: null,
    cleanup_source: null,
    hotkey_cap: "⌥ Der",
    show_idle_hud: true,
  });
  const [level, setLevel] = useState(0);

  useEffect(() => {
    api.getPipelineState().then(setState).catch(() => {});

    const unlistenState = listen<PipelineStateEvent>("pipeline-state", (event) => {
      setState(event.payload);
      if (event.payload.phase !== "recording") {
        setLevel(0);
      }
    });

    const unlistenLevel = listen<number>("audio-level", (event) => {
      setLevel(event.payload);
    });

    return () => {
      unlistenState.then((fn) => fn());
      unlistenLevel.then((fn) => fn());
    };
  }, []);

  const bars = useMemo(() => {
    const active = Math.max(0.14, level);
    return BAR_WEIGHTS.map((w, idx) => {
      const jitter = 0.88 + ((idx * 17) % 5) * 0.05;
      return Math.min(1, Math.max(0.14, active * w * jitter));
    });
  }, [level]);

  if (state.phase === "idle" && !state.show_idle_hud) {
    return <div className="hud-stage hud-hidden" aria-hidden="true" />;
  }

  return (
    <div className="hud-stage" role="status" aria-live="polite">
      <div className={`hud-pill phase-${state.phase}`}>
        {state.phase === "idle" && (
          <>
            <span className="hud-dot-idle" />
            <span className="hud-brand">dicta</span>
            <span className="hud-sep" />
            <kbd className="hud-cap">{state.hotkey_cap}</kbd>
          </>
        )}

        {state.phase === "recording" && (
          <>
            <span className="hud-rec-led" />
            <div className="hud-meter" aria-hidden="true">
              {bars.map((h, i) => (
                <span
                  key={i}
                  className="hud-meter-bar"
                  style={{ transform: `scaleY(${h.toFixed(3)})` }}
                />
              ))}
            </div>
            <span className="hud-label">Escuchando</span>
          </>
        )}

        {state.phase === "transcribing" && (
          <>
            <div className="hud-cadence" aria-hidden="true">
              <span />
              <span />
              <span />
            </div>
            <span className="hud-label">Transcribiendo</span>
          </>
        )}

        {state.phase === "cleaning" && (
          <>
            <Sparkles className="hud-icon hud-icon-clean" size={14} strokeWidth={2.2} />
            <span className="hud-label">Puliendo</span>
          </>
        )}

        {state.phase === "done" && (
          <>
            <span className="hud-check-badge">
              <Check size={12} strokeWidth={2.75} />
            </span>
            <span className="hud-label hud-label-done">
              {state.message ?? "Texto pegado"}
            </span>
          </>
        )}

        {state.phase === "error" && (
          <>
            <AlertTriangle className="hud-icon hud-icon-err" size={14} strokeWidth={2.2} />
            <span className="hud-label hud-label-err">
              {state.message ?? "Error en dictado"}
            </span>
          </>
        )}
      </div>
    </div>
  );
}
