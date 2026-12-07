"use client";

import { useState } from "react";
import {
  Check,
  ClipboardCheck,
  Cpu,
  FileAudio,
  Folder,
  Globe,
  Mic,
  Moon,
  Sparkles,
  Sun,
  WifiOff,
} from "lucide-react";
import { cleanTranscript, type CleanupLevel } from "@/lib/cleanup";
import { COPY, type Locale } from "@/lib/i18n";

interface CraftBentoProps {
  locale: Locale;
}

const PIPELINE_STEPS = [
  { key: "capture", Icon: Mic },
  { key: "metal", Icon: Cpu },
  { key: "gguf", Icon: Sparkles },
  { key: "paste", Icon: ClipboardCheck },
] as const;
const BENTO_CLEANUP_LEVELS: CleanupLevel[] = ["off", "light", "medium"];

export function CraftBento({ locale }: CraftBentoProps) {
  const t = COPY[locale].bento;

  const [activeStep, setActiveStep] = useState<number>(1);
  const [bentoCleanup, setBentoCleanup] = useState<CleanupLevel>("medium");
  const [autoPaste, setAutoPaste] = useState<boolean>(true);
  const [cardDark, setCardDark] = useState<boolean>(false);

  const cleanupSamples: Record<CleanupLevel, string> = {
    off: cleanTranscript(t.cleanupCard.rawSample, "off"),
    light: cleanTranscript(t.cleanupCard.rawSample, "light"),
    medium: cleanTranscript(t.cleanupCard.rawSample, "medium"),
  };

  return (
    <div className="l-bento">
      {/* Top 2-up wide row */}
      <div className="l-bento__row l-bento__row--two">
        {/* Card 1: Interactive Push-to-Talk pipeline */}
        <article className="l-bento-card">
          <div className="l-bento-card__preview l-bento-card__preview--pipeline">
            <div
              className="l-pipe-track"
              role="tablist"
              aria-label={t.pipelineCard.stepsAria}
            >
              {PIPELINE_STEPS.map(({ key, Icon }, idx) => (
                <button
                  key={key}
                  type="button"
                  role="tab"
                  aria-selected={activeStep === idx}
                  className={`l-pipe-node ${activeStep === idx ? "is-active" : ""}`}
                  onClick={() => setActiveStep(idx)}
                >
                  <span className="l-pipe-node__top">
                    <span className="l-pipe-node__index">0{idx + 1}</span>
                    <Icon size={14} strokeWidth={2} className="l-pipe-node__icon" aria-hidden="true" />
                  </span>
                  <span className="l-pipe-node__label">
                    {t.pipelineCard.steps[idx]!.short}
                  </span>
                </button>
              ))}
            </div>

            <div className="l-pipe-readout">
              {t.pipelineCard.steps.map((step, idx) => {
                const isActive = activeStep === idx;
                return (
                  <div
                    key={PIPELINE_STEPS[idx]!.key}
                    aria-hidden={!isActive || undefined}
                    className={`l-pipe-readout__body ${isActive ? "is-active" : ""}`}
                  >
                    <div className="l-pipe-readout__head">
                      <span className="l-pipe-readout__title">{step.title}</span>
                      <span className="l-pipe-readout__metric">{step.metric}</span>
                    </div>
                    <p className="l-pipe-readout__detail">{step.detail}</p>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="l-bento-card__foot">
            <h3 className="l-bento-card__title">{t.pipelineCard.title}</h3>
            <p className="l-bento-card__body">{t.pipelineCard.body}</p>
          </div>
        </article>

        {/* Card 2: Concentric orbit ecosystem */}
        <article className="l-bento-card">
          <div className="l-bento-card__preview l-bento-card__preview--orbit">
            <div className="l-orbit" aria-hidden="true">
              <span className="l-orbit__ring l-orbit__ring--outer" />
              <span className="l-orbit__ring l-orbit__ring--arc" />
              <span className="l-orbit__ring l-orbit__ring--inner" />

              <div className="l-orbit__center">
                <img
                  src="/media/app-icon-88.webp"
                  srcSet="/media/app-icon-44.webp 1x, /media/app-icon-88.webp 2x"
                  alt=""
                  width={44}
                  height={44}
                  className="l-orbit__icon"
                />
              </div>

              <span className="l-orbit__chip l-orbit__chip--1">ES</span>
              <span className="l-orbit__chip l-orbit__chip--2">EN</span>
              <span className="l-orbit__chip l-orbit__chip--3">Metal</span>
              <span className="l-orbit__chip l-orbit__chip--4">GGUF</span>
              <span className="l-orbit__chip l-orbit__chip--5">Brew</span>
              <span className="l-orbit__chip l-orbit__chip--6">⌘V</span>
            </div>
          </div>

          <div className="l-bento-card__foot">
            <h3 className="l-bento-card__title">{t.orbitCard.title}</h3>
            <p className="l-bento-card__body">{t.orbitCard.body}</p>
          </div>
        </article>
      </div>

      {/* Bottom 3-up row */}
      <div className="l-bento__row l-bento__row--three">
        {/* Card 3: Local files on disk */}
        <article className="l-bento-card">
          <div className="l-bento-card__preview l-bento-card__preview--disk">
            <div className="l-disk-window">
              <div className="l-disk-path">
                <Folder size={15} strokeWidth={2} aria-hidden="true" />
                <span>ai.dotfn.dicta / models</span>
              </div>
              <ul className="l-disk-list">
                <li className="l-disk-item">
                  <span className="l-disk-item__name">
                    <FileAudio size={14} strokeWidth={2} aria-hidden="true" />
                    <span>ggml-large-v3-turbo.bin</span>
                  </span>
                  <span className="l-disk-item__size">574 MB</span>
                </li>
                <li className="l-disk-item">
                  <span className="l-disk-item__name">
                    <Sparkles size={14} strokeWidth={2} aria-hidden="true" />
                    <span>qwen2.5-1.5b-q4.gguf</span>
                  </span>
                  <span className="l-disk-item__size">In-app</span>
                </li>
                <li className="l-disk-item l-disk-item--muted">
                  <span className="l-disk-item__name">
                    <WifiOff size={14} strokeWidth={2} aria-hidden="true" />
                    <span>{t.diskCard.networkLabel}</span>
                  </span>
                  <span className="l-disk-item__size">0 KB</span>
                </li>
              </ul>
            </div>
          </div>

          <div className="l-bento-card__foot">
            <h3 className="l-bento-card__title">{t.diskCard.title}</h3>
            <p className="l-bento-card__body">{t.diskCard.body}</p>
          </div>
        </article>

        {/* Card 4: Live interactive cleanup & macOS toggle (fixed-height output prevents jitter) */}
        <article className="l-bento-card">
          <div className="l-bento-card__preview l-bento-card__preview--controls">
            <div className="l-mini-pref">
              <div className="l-mini-pref__row">
                <span className="l-mini-pref__label">{t.cleanupCard.autoPasteLabel}</span>
                <button
                  type="button"
                  role="switch"
                  aria-checked={autoPaste}
                  aria-label={t.cleanupCard.autoPasteLabel}
                  className="l-mac-switch"
                  onClick={() => setAutoPaste((prev) => !prev)}
                >
                  <span className="l-mac-switch__knob" />
                </button>
              </div>

              <div
                className="l-ws-seg l-ws-seg--full"
                role="group"
                aria-label={t.cleanupCard.levelAria}
              >
                {BENTO_CLEANUP_LEVELS.map((lvl) => (
                  <button
                    key={lvl}
                    type="button"
                    aria-pressed={bentoCleanup === lvl}
                    className="l-ws-seg__btn"
                    onClick={() => setBentoCleanup(lvl)}
                  >
                    {t.cleanupCard.levels[lvl]}
                  </button>
                ))}
              </div>

              <div className="l-mini-pref__out" aria-live="polite">
                <Sparkles size={14} strokeWidth={2} className="l-mini-pref__spark" aria-hidden="true" />
                <div className="l-mini-pref__stack">
                  {BENTO_CLEANUP_LEVELS.map((lvl) => {
                    const isActive = bentoCleanup === lvl;
                    return (
                      <span
                        key={lvl}
                        aria-hidden={!isActive || undefined}
                        className={`l-mini-pref__text ${isActive ? "is-active" : ""}`}
                      >
                        {cleanupSamples[lvl]}
                      </span>
                    );
                  })}
                </div>
              </div>
            </div>
          </div>

          <div className="l-bento-card__foot">
            <h3 className="l-bento-card__title">{t.cleanupCard.title}</h3>
            <p className="l-bento-card__body">{t.cleanupCard.body}</p>
          </div>
        </article>

        {/* Card 5: Native Light & Dark built-in toggle with sliding active thumb */}
        <article className="l-bento-card">
          <div
            className={`l-bento-card__preview l-bento-card__preview--theme ${cardDark ? "is-dark" : ""}`}
          >
            <div className="l-theme-card-top">
              <button
                type="button"
                role="switch"
                aria-checked={cardDark}
                aria-label={t.themeCard.switchAria}
                className="l-theme-toggle"
                onClick={() => setCardDark((prev) => !prev)}
              >
                <span className="l-theme-toggle__thumb" aria-hidden="true" />
                <span className="l-theme-toggle__icon" aria-hidden="true">
                  <Sun size={14} strokeWidth={2} />
                </span>
                <span className="l-theme-toggle__icon" aria-hidden="true">
                  <Moon size={14} strokeWidth={2} />
                </span>
              </button>
            </div>

            <div className="l-theme-mini-app">
              <div className="l-theme-mini-app__status">
                <span className="l-theme-mini-app__tile" aria-hidden="true">
                  <Mic size={16} strokeWidth={2.2} />
                </span>
                <div className="l-theme-mini-app__copy">
                  <span className="l-theme-mini-app__name">{t.themeCard.readyLabel}</span>
                  <span className="l-theme-mini-app__sub">
                    <Globe size={13} strokeWidth={2} aria-hidden="true" />
                    <span>fn · Auto ES/EN</span>
                  </span>
                </div>
                <span className="l-theme-mini-app__check" aria-hidden="true">
                  <Check size={13} strokeWidth={2.5} />
                </span>
              </div>
            </div>
          </div>

          <div className="l-bento-card__foot">
            <h3 className="l-bento-card__title">{t.themeCard.title}</h3>
            <p className="l-bento-card__body">{t.themeCard.body}</p>
          </div>
        </article>
      </div>
    </div>
  );
}
