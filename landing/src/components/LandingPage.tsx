"use client";

import { useEffect, useRef, useState } from "react";
import { ArrowUpRight, CheckCircle2, Mail } from "lucide-react";
import { HudCapsule } from "@/components/HudCapsule";
import {
  COPY,
  detectLocale,
  type HudDemoPhase,
  type Locale,
} from "@/lib/i18n";

const LOCALE_STORAGE_KEY = "dicta-landing-locale";
const WAITLIST_STORAGE_KEY = "dicta-landing-waitlist";

const HUD_PHASES: HudDemoPhase[] = [
  "minimal_bar",
  "recording",
  "transcribing",
  "cleaning",
  "done",
];

function isValidEmail(value: string): boolean {
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value.trim());
}

export function LandingPage() {
  const [locale, setLocale] = useState<Locale>("es");
  const [hudPhase, setHudPhase] = useState<HudDemoPhase>("recording");
  const [email, setEmail] = useState("");
  const [formState, setFormState] = useState<"idle" | "error" | "saved">("idle");
  const emailInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    const fromQuery = params.get("lang");
    if (fromQuery === "es" || fromQuery === "en") {
      setLocale(fromQuery);
      return;
    }

    const stored = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    if (stored === "es" || stored === "en") {
      setLocale(stored);
      return;
    }

    const detected = detectLocale(
      window.navigator.languages?.length
        ? window.navigator.languages
        : [window.navigator.language || "es"],
    );
    setLocale(detected);
  }, []);

  useEffect(() => {
    document.documentElement.lang = locale;
    document.title = COPY[locale].meta.title;
  }, [locale]);

  const t = COPY[locale];

  const handleLocaleChange = (next: Locale) => {
    setLocale(next);
    window.localStorage.setItem(LOCALE_STORAGE_KEY, next);
  };

  const handleJumpToAccess = (event: React.MouseEvent<HTMLAnchorElement>) => {
    event.preventDefault();
    const target = document.getElementById("access");
    target?.scrollIntoView({ behavior: "smooth", block: "start" });
    window.setTimeout(() => {
      emailInputRef.current?.focus({ preventScroll: true });
    }, 250);
  };

  const handleWaitlistSubmit = (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const trimmed = email.trim();
    if (!isValidEmail(trimmed)) {
      setFormState("error");
      emailInputRef.current?.focus();
      return;
    }

    try {
      const existing = JSON.parse(
        window.localStorage.getItem(WAITLIST_STORAGE_KEY) || "[]",
      ) as string[];
      if (!existing.includes(trimmed)) {
        window.localStorage.setItem(
          WAITLIST_STORAGE_KEY,
          JSON.stringify([...existing, trimmed]),
        );
      }
    } catch {
      // Local storage is optional; still show confirmation state.
    }

    setFormState("saved");
  };

  const activePhaseCopy = t.flow.phases[hudPhase];

  return (
    <div id="top" className="l-page">
      <a className="l-skip" href="#main">
        {t.nav.skipToContent}
      </a>

      <header className="l-header">
        <div className="l-container l-header__inner">
          <a href="#top" className="l-brand" aria-label={t.nav.homeAria}>
            <img
              src="/media/app-icon.png"
              alt=""
              width={28}
              height={28}
              className="l-brand__icon"
            />
            <span className="l-brand__name">dicta</span>
          </a>

          <div className="l-header__actions">
            <div
              className="l-segmented"
              role="group"
              aria-label={t.nav.languageAria}
            >
              <button
                type="button"
                className="l-segmented__btn"
                aria-pressed={locale === "es"}
                onClick={() => handleLocaleChange("es")}
              >
                ES
              </button>
              <button
                type="button"
                className="l-segmented__btn"
                aria-pressed={locale === "en"}
                onClick={() => handleLocaleChange("en")}
              >
                EN
              </button>
            </div>

            <a
              href="https://dotfn.dev"
              target="_blank"
              rel="noopener noreferrer"
              className="l-nav-link"
            >
              <span>{t.nav.dotfnLabel}</span>
              <ArrowUpRight size={15} strokeWidth={2} aria-hidden="true" />
            </a>
          </div>
        </div>
      </header>

      <main id="main">
        {/* 1. First viewport: brand, headline, supporting line, CTA group, real product visual */}
        <section className="l-hero" aria-labelledby="hero-heading">
          <div className="l-container l-hero__grid">
            <div className="l-hero__copy">
              <div className="l-hero__brand-lockup">
                <img
                  src="/media/app-icon.png"
                  alt=""
                  width={44}
                  height={44}
                  className="l-hero__app-icon"
                />
                <div className="l-hero__brand-text">
                  <span className="l-hero__wordmark">dicta</span>
                  <span className="l-hero__platform">{t.hero.eyebrow}</span>
                </div>
              </div>

              <h1 id="hero-heading" className="l-hero__title">
                {t.hero.headline}
              </h1>

              <p className="l-hero__lead">{t.hero.lead}</p>

              <div className="l-hero__cta-wrap">
                <div className="l-hero__cta-row">
                  <a
                    href="#access"
                    onClick={handleJumpToAccess}
                    className="l-btn l-btn--primary"
                  >
                    {t.hero.primaryCta}
                  </a>
                  <a href="#flow" className="l-btn l-btn--secondary">
                    {t.hero.secondaryCta}
                  </a>
                </div>
                <p className="l-hero__status">{t.hero.statusNote}</p>
              </div>
            </div>

            <div className="l-hero__visual">
              <div className="l-window-frame">
                <img
                  src={
                    locale === "es"
                      ? "/media/app-general-es.png"
                      : "/media/app-general-en.png"
                  }
                  alt={t.hero.windowAlt}
                  width={1680}
                  height={1048}
                  className="l-window-frame__img"
                />
              </div>

              <div className="l-hero__hud-tray">
                <HudCapsule
                  phase="recording"
                  label={t.flow.phases.recording.hudLabel}
                />
                <p className="l-hero__hud-caption">{t.hero.hudCaption}</p>
              </div>
            </div>
          </div>
        </section>

        {/* 2. How it works: real interactive HUD states + before/after transcript */}
        <section id="flow" className="l-section" aria-labelledby="flow-heading">
          <div className="l-container">
            <div className="l-section__head">
              <h2 id="flow-heading" className="l-section__title">
                {t.flow.heading}
              </h2>
              <p className="l-section__intro">{t.flow.intro}</p>
            </div>

            <div className="l-flow-panel">
              <div
                className="l-phase-tabs"
                role="tablist"
                aria-label={t.flow.phaseGroupAria}
              >
                {HUD_PHASES.map((phase) => (
                  <button
                    key={phase}
                    type="button"
                    role="tab"
                    aria-selected={hudPhase === phase}
                    className="l-phase-tabs__btn"
                    onClick={() => setHudPhase(phase)}
                  >
                    {t.flow.phases[phase].tab}
                  </button>
                ))}
              </div>

              <div className="l-flow-stage">
                <HudCapsule phase={hudPhase} label={activePhaseCopy.hudLabel} />
                <p className="l-flow-stage__summary">{activePhaseCopy.summary}</p>
              </div>

              <div className="l-diff">
                <div className="l-diff__col">
                  <div className="l-diff__label">{t.flow.sampleBeforeLabel}</div>
                  <p className="l-diff__text l-diff__text--raw">
                    {t.flow.sampleBefore}
                  </p>
                </div>
                <div className="l-diff__col l-diff__col--clean">
                  <div className="l-diff__label">{t.flow.sampleAfterLabel}</div>
                  <p className="l-diff__text">{t.flow.sampleAfter}</p>
                </div>
              </div>

              <p className="l-flow-panel__note">{t.flow.sampleNote}</p>
            </div>
          </div>
        </section>

        {/* 3. Local & private architecture: macOS grouped settings list */}
        <section id="local" className="l-section" aria-labelledby="local-heading">
          <div className="l-container">
            <div className="l-section__head">
              <h2 id="local-heading" className="l-section__title">
                {t.local.heading}
              </h2>
              <p className="l-section__intro">{t.local.intro}</p>
            </div>

            <div className="l-group">
              {t.local.rows.map((row) => (
                <div key={row.title} className="l-spec-row">
                  <div className="l-spec-row__main">
                    <h3 className="l-spec-row__title">{row.title}</h3>
                    <p className="l-spec-row__body">{row.body}</p>
                  </div>
                  <div className="l-spec-row__meta">
                    <span className="l-mono-tag">{row.meta}</span>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </section>

        {/* 4. Local models catalog + real Models view capture */}
        <section id="models" className="l-section" aria-labelledby="models-heading">
          <div className="l-container">
            <div className="l-section__head">
              <h2 id="models-heading" className="l-section__title">
                {t.models.heading}
              </h2>
              <p className="l-section__intro">{t.models.intro}</p>
            </div>

            <div className="l-models-grid">
              <div className="l-models-list">
                <div className="l-group" role="region" aria-label={t.models.tableAria}>
                  {t.models.rows.map((model) => (
                    <div key={model.name} className="l-model-row">
                      <div className="l-model-row__main">
                        <div className="l-model-row__head">
                          <span className="l-model-row__name">{model.name}</span>
                          {model.recommended && (
                            <span className="l-rec-label">
                              {t.models.recommended}
                            </span>
                          )}
                        </div>
                        <p className="l-model-row__note">{model.note}</p>
                      </div>
                      <span className="l-model-row__size">{model.size}</span>
                    </div>
                  ))}
                </div>
                <p className="l-models-footnote">{t.models.footnote}</p>
              </div>

              <div className="l-models-visual">
                <div className="l-window-frame">
                  <img
                    src={
                      locale === "es"
                        ? "/media/app-models-es.png"
                        : "/media/app-models-en.png"
                    }
                    alt={t.models.screenshotAlt}
                    width={1680}
                    height={900}
                    className="l-window-frame__img"
                  />
                </div>
              </div>
            </div>
          </div>
        </section>

        {/* 5. Honest early access / waitlist CTA */}
        <section id="access" className="l-section l-section--last" aria-labelledby="access-heading">
          <div className="l-container">
            <div className="l-access-panel">
              <div className="l-access-panel__copy">
                <h2 id="access-heading" className="l-section__title">
                  {t.access.heading}
                </h2>
                <p className="l-access-panel__body">{t.access.body}</p>
              </div>

              <form
                className="l-waitlist-form"
                onSubmit={handleWaitlistSubmit}
                noValidate
              >
                <label htmlFor="waitlist-email" className="l-waitlist-form__label">
                  {t.access.emailLabel}
                </label>
                <div className="l-waitlist-form__row">
                  <input
                    ref={emailInputRef}
                    id="waitlist-email"
                    name="email"
                    type="email"
                    autoComplete="email"
                    inputMode="email"
                    placeholder={t.access.emailPlaceholder}
                    value={email}
                    onChange={(event) => {
                      setEmail(event.target.value);
                      if (formState !== "idle") setFormState("idle");
                    }}
                    aria-invalid={formState === "error"}
                    aria-describedby={
                      formState === "error"
                        ? "waitlist-error"
                        : formState === "saved"
                          ? "waitlist-saved"
                          : undefined
                    }
                    className="l-input"
                  />
                  <button type="submit" className="l-btn l-btn--primary">
                    {t.access.submitLabel}
                  </button>
                </div>

                {formState === "error" && (
                  <p id="waitlist-error" role="alert" className="l-form-msg l-form-msg--error">
                    {t.access.errorInvalid}
                  </p>
                )}

                {formState === "saved" && (
                  <div id="waitlist-saved" role="status" className="l-form-msg l-form-msg--ok">
                    <CheckCircle2 size={18} strokeWidth={2} aria-hidden="true" />
                    <div>
                      <p className="l-form-msg__title">{t.access.successTitle}</p>
                      <p className="l-form-msg__detail">{t.access.successBody}</p>
                    </div>
                  </div>
                )}
              </form>

              <div className="l-access-panel__meta">
                <p className="l-access-panel__req">{t.access.requirements}</p>
                <p className="l-access-panel__mailto">
                  <span>{t.access.mailtoLead}</span>{" "}
                  <a href={t.access.mailtoHref} className="l-inline-link">
                    <Mail size={15} strokeWidth={2} aria-hidden="true" />
                    <span>{t.access.mailtoLabel}</span>
                  </a>
                </p>
              </div>
            </div>
          </div>
        </section>
      </main>

      <footer className="l-footer">
        <div className="l-container l-footer__inner">
          <div className="l-footer__brand">
            <span className="l-footer__name">dicta</span>
            <span aria-hidden="true">·</span>
            <span className="l-footer__credit">
              <span>{t.footer.madeBy}</span>
              <a
                href="https://dotfn.dev"
                target="_blank"
                rel="noopener noreferrer"
                className="l-inline-link"
              >
                dotfn.dev
              </a>
            </span>
          </div>
          <p className="l-footer__stack">{t.footer.stack}</p>
        </div>
      </footer>
    </div>
  );
}
