"use client";

import { Check, Sparkles } from "lucide-react";
import type { HudDemoPhase } from "@/lib/i18n";

const BAR_WEIGHTS = [0.34, 0.58, 0.84, 1.0, 0.92, 1.0, 0.8, 0.54, 0.34];

interface HudCapsuleProps {
  phase: HudDemoPhase;
  label: string;
}

export function HudCapsule({ phase, label }: HudCapsuleProps) {
  if (phase === "minimal_bar") {
    return (
      <div className="hud-shell" role="status" aria-live="polite">
        <div className="hud-minimal-bar" aria-label={label} />
      </div>
    );
  }

  return (
    <div className="hud-shell" role="status" aria-live="polite">
      <div key={phase} className={`hud-pill phase-${phase}`}>
        {phase === "recording" && (
          <>
            <span className="hud-rec-dot" aria-hidden="true" />
            <div className="hud-wave" aria-hidden="true">
              {BAR_WEIGHTS.map((weight, idx) => (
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
              ))}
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
      </div>
    </div>
  );
}
