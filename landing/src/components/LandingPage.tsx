"use client";

import { useEffect, useRef, useState } from "react";
import { ArrowUpRight, CheckCircle2, Mail, Moon, Sun } from "lucide-react";
import { LiveDictaWorkspace } from "@/components/LiveDictaWorkspace";
import { SpatialStage } from "@/components/SpatialStage";
import { COPY, detectLocale, type Locale } from "@/lib/i18n";

const LOCALE_STORAGE_KEY = "dicta-landing-locale";
const WAITLIST_STORAGE_KEY = "dicta-landing-waitlist";

function isValidEmail(value: string): boolean {
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value.trim());
}

export function LandingPage() {
  const [locale, setLocale] = useState<Locale>("es");
  const [appView, setAppView] = useState<"general" | "models">("general");
  const [appTheme, setAppTheme] = useState<"light" | "dark">("light");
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

  const showcaseImage =
    appView === "general"
      ? appTheme === "dark"
        ? `/media/app-general-${locale}-dark.png`
        : `/media/app-general-${locale}.png`
      : appTheme === "dark"
        ? `/media/app-models-${locale}-dark.png`
        : `/media/app-models-${locale}.png`;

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
        {/* 1. First viewport: brand, headline, CTA + live 3D interactive dicta workspace */}
        <section className="l-hero" aria-labelledby="hero-heading">
          <div className="l-container l-hero__grid">
            <div className="l-hero__copy">
              <div className="l-hero__brand-lockup">
                <img
                  src="/media/app-icon.png"
                  alt=""
                  width={48}
                  height={48}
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
                  <a href="#app" className="l-btn l-btn--secondary">
                    {t.hero.secondaryCta}
                  </a>
                </div>
                <p className="l-hero__status">{t.hero.statusNote}</p>
              </div>
            </div>

            <div className="l-hero__interactive">
              <LiveDictaWorkspace locale={locale} />
            </div>
          </div>
        </section>

        {/* 2. Real macOS native app showcase with 3D perspective & Light/Dark + General/Models switch */}
        <section id="app" className="l-section l-section--tinted" aria-labelledby="app-heading">
          <div className="l-container">
            <div className="l-showcase-head">
              <div className="l-section__head l-section__head--flush">
                <h2 id="app-heading" className="l-section__title">
                  {t.showcase.heading}
                </h2>
                <p className="l-section__intro">{t.showcase.intro}</p>
              </div>

              <div className="l-showcase-controls">
                <div
                  className="l-segmented"
                  role="group"
                  aria-label={t.showcase.viewAria}
                >
                  <button
                    type="button"
                    className="l-segmented__btn"
                    aria-pressed={appView === "general"}
                    onClick={() => setAppView("general")}
                  >
                    {t.showcase.generalTab}
                  </button>
                  <button
                    type="button"
                    className="l-segmented__btn"
                    aria-pressed={appView === "models"}
                    onClick={() => setAppView("models")}
                  >
                    {t.showcase.modelsTab}
                  </button>
                </div>

                <div
                  className="l-segmented"
                  role="group"
                  aria-label={t.showcase.themeAria}
                >
                  <button
                    type="button"
                    className="l-segmented__btn"
                    aria-pressed={appTheme === "light"}
                    onClick={() => setAppTheme("light")}
                  >
                    <Sun size={15} strokeWidth={2} aria-hidden="true" />
                    <span>{t.showcase.lightTheme}</span>
                  </button>
                  <button
                    type="button"
                    className="l-segmented__btn"
                    aria-pressed={appTheme === "dark"}
                    onClick={() => setAppTheme("dark")}
                  >
                    <Moon size={15} strokeWidth={2} aria-hidden="true" />
                    <span>{t.showcase.darkTheme}</span>
                  </button>
                </div>
              </div>
            </div>

            <SpatialStage
              className="l-showcase-stage"
              maxTilt={3.5}
              scrollTilt
            >
              <div className={`l-showcase-frame ${appTheme === "dark" ? "is-dark" : ""}`}>
                <div className="l-spatial__glare" aria-hidden="true" />
                <img
                  src={showcaseImage}
                  alt={
                    appView === "general"
                      ? t.showcase.altGeneral
                      : t.showcase.altModels
                  }
                  width={1680}
                  height={1048}
                  className="l-window-frame__img"
                />
              </div>
            </SpatialStage>

            <p className="l-showcase-caption">
              {appView === "general"
                ? t.showcase.captionGeneral
                : t.showcase.captionModels}
            </p>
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

        {/* 4. Local models catalog + honest web vs native engine note */}
        <section id="models" className="l-section" aria-labelledby="models-heading">
          <div className="l-container">
            <div className="l-section__head">
              <h2 id="models-heading" className="l-section__title">
                {t.models.heading}
              </h2>
              <p className="l-section__intro">{t.models.intro}</p>
            </div>

            <div className="l-models-layout">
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

              <div className="l-models-notes">
                <p className="l-models-engine-note">{t.models.webEngineNote}</p>
                <p className="l-models-footnote">{t.models.footnote}</p>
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
                  <span>{t.access.mailtoLead}</span>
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
