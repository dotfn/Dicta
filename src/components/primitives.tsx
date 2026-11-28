import React from "react";
import { AlertTriangle, Check, Mic, Sparkles } from "lucide-react";
import type { PipelinePhase } from "../types";

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  id?: string;
  disabled?: boolean;
}

export const Switch: React.FC<SwitchProps> = ({
  checked,
  onChange,
  label,
  id,
  disabled,
}) => (
  <button
    id={id}
    type="button"
    role="switch"
    aria-checked={checked}
    aria-label={label}
    disabled={disabled}
    onClick={() => onChange(!checked)}
    className="mac-switch"
  >
    <span className="mac-switch__knob" />
  </button>
);

interface SegmentedProps<T extends string> {
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
  label: string;
  disabled?: boolean;
  fill?: boolean;
}

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  label,
  disabled,
  fill,
}: SegmentedProps<T>) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      aria-disabled={disabled || undefined}
      className={`mac-segmented ${fill ? "mac-segmented--fill" : ""} ${disabled ? "is-disabled" : ""}`}
    >
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          role="radio"
          disabled={disabled}
          aria-checked={option.value === value}
          onClick={() => onChange(option.value)}
          className="mac-segmented__item"
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}

interface SectionProps {
  title?: string;
  action?: React.ReactNode;
  footer?: string;
  disabled?: boolean;
  children: React.ReactNode;
}

/** Grouped settings list matching macOS System Settings and Lumus Control. */
export const Section: React.FC<SectionProps> = ({
  title,
  action,
  footer,
  disabled,
  children,
}) => (
  <section
    className={`mac-section ${disabled ? "is-disabled" : ""}`}
    aria-disabled={disabled || undefined}
  >
    {(title || action) && (
      <div className="mac-section__head">
        {title && <h2 className="mac-section__title">{title}</h2>}
        {action && <div className="mac-section__action">{action}</div>}
      </div>
    )}
    <div className="mac-group">{children}</div>
    {footer && <p className="mac-section__footer">{footer}</p>}
  </section>
);

interface RowProps {
  icon?: React.ReactNode;
  label: string;
  hint?: React.ReactNode;
  htmlFor?: string;
  stack?: boolean;
  children?: React.ReactNode;
}

export const Row: React.FC<RowProps> = ({
  icon,
  label,
  hint,
  htmlFor,
  stack,
  children,
}) => (
  <div className={`mac-row ${stack ? "mac-row--stack" : ""}`}>
    {!stack ? (
      <>
        {icon && <span className="mac-row__icon">{icon}</span>}
        <div className="mac-row__text">
          {htmlFor ? (
            <label htmlFor={htmlFor} className="mac-row__label">
              {label}
            </label>
          ) : (
            <div className="mac-row__label">{label}</div>
          )}
          {hint && <div className="mac-row__hint">{hint}</div>}
        </div>
        {children && <div className="mac-row__trailing">{children}</div>}
      </>
    ) : (
      children
    )}
  </div>
);

/** Fixed-hue icon tile matching macOS System Settings / Lumus Control. */
export const IconTile: React.FC<{
  color: string;
  children: React.ReactNode;
}> = ({ color, children }) => (
  <span
    className="mac-icon-tile"
    style={{ background: color }}
    aria-hidden="true"
  >
    {children}
  </span>
);

interface DictaTileProps {
  phase: PipelinePhase;
  ready: boolean;
  size?: "sm" | "md" | "lg";
}

/** Brand gesture: dictation engine status tile. */
export const DictaTile: React.FC<DictaTileProps> = ({
  phase,
  ready,
  size = "md",
}) => {
  const iconSize = size === "lg" ? 26 : size === "md" ? 20 : 13;
  const strokeWidth = size === "lg" ? 1.85 : size === "md" ? 2 : 2.25;
  const tone =
    phase === "recording"
      ? "is-recording"
      : phase === "transcribing" || phase === "cleaning"
        ? "is-processing"
        : phase === "error" || !ready
          ? "is-warn"
          : phase === "done"
            ? "is-done"
            : "is-ready";

  const Icon =
    phase === "cleaning"
      ? Sparkles
      : phase === "done"
        ? Check
        : phase === "error" || !ready
          ? AlertTriangle
          : Mic;

  const sizeClass =
    size === "lg"
      ? "mac-dicta-tile--lg"
      : size === "md"
        ? "mac-dicta-tile--md"
        : "";

  return (
    <span
      className={`mac-dicta-tile ${sizeClass} ${tone}`}
      aria-hidden="true"
    >
      <Icon size={iconSize} strokeWidth={strokeWidth} />
    </span>
  );
};
