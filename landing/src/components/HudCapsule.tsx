"use client";

import { AlertTriangle, Check, Sparkles } from "lucide-react";

const BAR_WEIGHTS = [0.34, 0.58, 0.84, 1.0, 0.92, 1.0, 0.8, 0.54, 0.34];

export type HudLivePhase =
  | "hidden"
  | "minimal_bar"
  | "loading"
  | "recording"
  | "transcribing"
  | "cleaning"
  | "done"
  | "error";

interface HudCapsuleProps {
  phase: HudLivePhase;
  label: string;
  /** Optional real-time normalized mic RMS (0..1) driving the 9 bars directly. */
  audioLevel?: number | null;
  /** Optional 0..100 progress percentage during model loading. */
  progress?: number;
}

export function HudCapsule({
  phase,
  label,
  audioLevel = null,
  progress = 0,
}: HudCapsuleProps) {
  if (phase === "hidden") {
    return (
      <div
        className="hud-shell hud-shell--hidden"
        role="status"
        aria-live="polite"
        aria-label={label}
      />
    );
  }

  if (phase === "minimal_bar") {
    return (
      <div className="hud-shell" role="status" aria-live="polite">
        <div className="hud-minimal-bar" aria-label={label} />
      </div>
    );
  }

  const hasLiveAudio = typeof audioLevel === "number";

  return (
    <div className="hud-shell" role="status" aria-live="polite">
      {/* Keep the pill container mounted so phase changes smoothly morph border & width without flickering */}
      <div className={`hud-pill phase-${phase}`}>
        <div key={phase} className="hud-pill__inner">
          {phase === "loading" && (
            <>
              <div className="hud-pulse-bars" aria-hidden="true">
                <span />
                <span />
                <span />
              </div>
              <span className="hud-label">{label}</span>
              <span className="hud-progress-track" aria-hidden="true">
                <span
                  className="hud-progress-fill"
                  style={{
                    transform: `scaleX(${Math.max(0.06, Math.min(1, progress / 100)).toFixed(3)})`,
                  }}
                />
              </span>
            </>
          )}

          {phase === "recording" && (
            <>
              <span className="hud-rec-dot" aria-hidden="true" />
              <div className="hud-wave" aria-hidden="true">
                {BAR_WEIGHTS.map((weight, idx) => {
                  if (hasLiveAudio) {
                    const active = Math.max(0.18, Math.min(1, audioLevel));
                    const harmonic = 0.84 + ((idx * 13) % 5) * 0.05;
                    const scale = Math.min(1, Math.max(0.18, active * weight * harmonic));
                    return (
                      <span
                        key={idx}
                        className="hud-wave__bar hud-wave__bar--live"
                        style={{ transform: `scaleY(${scale.toFixed(3)})` }}
                      />
                    );
                  }
                  return (
                    <span
                      key={idx}
                      className="hud-wave__bar"
                      style={
                        {
                          "--bar-base": weight,
                          "--bar-delay": `${idx * 70}ms`,
                        } as React.CSSProperties
                      }
                    />
                  );
                })}
              </div>
              <span className="hud-label">{label}</span>
            </>
          )}

          {phase === "transcribing" && (
            <>
              <div className="hud-pulse-bars" aria-hidden="true">
                <span />
                <span />
                <span />
              </div>
              <span className="hud-label">{label}</span>
            </>
          )}

          {phase === "cleaning" && (
            <>
              <Sparkles
                className="hud-icon hud-icon--accent"
                size={15}
                strokeWidth={2.2}
                aria-hidden="true"
              />
              <span className="hud-label">{label}</span>
            </>
          )}

          {phase === "done" && (
            <>
              <span className="hud-check" aria-hidden="true">
                <Check size={12} strokeWidth={3} />
              </span>
              <span className="hud-label hud-label--done">{label}</span>
            </>
          )}

          {phase === "error" && (
            <>
              <AlertTriangle
                className="hud-icon hud-icon--err"
                size={15}
                strokeWidth={2.2}
                aria-hidden="true"
              />
              <span className="hud-label hud-label--err">{label}</span>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
