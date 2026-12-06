"use client";

import { useEffect, useRef, useState } from "react";
import {
  AppWindow,
  Bell,
  CheckCircle2,
  Cpu,
  FileText,
  FolderOpen,
  Gauge,
  Globe,
  Mail,
  Moon,
  SlidersHorizontal,
  Sparkles,
  Sun,
  Zap,
} from "lucide-react";
import {
  AppleIcon,
  GithubIcon,
  LinkedInIcon,
  XIcon,
} from "@/components/BrandIcons";
import { CraftBento } from "@/components/CraftBento";
import { CreatorProjects } from "@/components/CreatorProjects";
import { DotfnMark } from "@/components/DotfnMark";
import { LiveDictaWorkspace } from "@/components/LiveDictaWorkspace";
import { Reveal } from "@/components/Reveal";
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

  const dotfnHome = locale === "es" ? "https://dotfn.dev" : "https://dotfn.dev/en";

  return (
    <div id="top" className="l-page">
      <a className="l-skip" href="#main">
        {t.nav.skipToContent}
      </a>

      {/* Sticky glass navigation bar */}
      <header className="l-header">
        <div className="l-container l-header__inner">
          <div className="l-header__brand-group">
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

            <a
              href={dotfnHome}
              target="_blank"
              rel="noopener noreferrer"
              className="l-by-dotfn"
              aria-label="dotfn.dev"
              title="dotfn.dev"
            >
              <DotfnMark size={24} />
            </a>
          </div>

          <nav className="l-header__nav" aria-label="Principal">
            <a href="#craft" className="l-nav-link">
              {t.nav.links.craft}
            </a>
            <a href="#app" className="l-nav-link">
              {t.nav.links.app}
            </a>
            <a href="#models" className="l-nav-link">
              {t.nav.links.models}
            </a>
            <a href="#creator" className="l-nav-link">
              {t.nav.links.creator}
            </a>
          </nav>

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
              href="#access"
              onClick={handleJumpToAccess}
              className="l-btn l-btn--dark l-btn--nav"
            >
              <AppleIcon size={14} />
              <span>{t.nav.accessCta}</span>
            </a>
          </div>
        </div>
      </header>

      <main id="main">
        {/* 1. Centered architectural Hero + ambient margin fragments + 3D live workspace */}
        <section className="l-hero" aria-labelledby="hero-heading">
          {/* Subtle AffectUI-inspired fading ambient UI fragments in wide desktop margins */}
          <div className="l-hero-ambient l-hero-ambient--left" aria-hidden="true">
            <div className="l-ambient-card">
              <span className="l-ambient-card__dot" />
              <span className="l-ambient-card__text">fn · 16 kHz CoreAudio</span>
            </div>
            <div className="l-ambient-card l-ambient-card--offset">
              <span className="l-ambient-card__text">whisper.cpp · Metal ~200 ms</span>
            </div>
          </div>

          <div className="l-hero-ambient l-hero-ambient--right" aria-hidden="true">
            <div className="l-ambient-card">
              <span className="l-ambient-card__text">GGUF local · 0 KB cloud</span>
            </div>
            <div className="l-ambient-card l-ambient-card--offset">
              <span className="l-ambient-card__text">⌘V · Clipboard restored</span>
            </div>
          </div>

          <div className="l-container l-hero__center">
            <div className="l-hero__intro">
              <a
                href="#creator"
                className="l-hero-pill l-rise"
                style={{ "--rise-delay": "0ms" } as React.CSSProperties}
              >
                <img
                  src="/media/app-icon.png"
                  alt=""
                  width={20}
                  height={20}
                  className="l-hero-pill__icon"
                />
                <span className="l-hero-pill__brand">dicta</span>
                <span className="l-hero-pill__sep" aria-hidden="true">·</span>
                <span>{t.hero.pillLead}</span>
                <span className="l-hero-pill__sep l-hero-pill__sep--hide-sm" aria-hidden="true">·</span>
                <span className="l-hero-pill__dotfn" aria-label="dotfn">
                  <DotfnMark size={20} />
                </span>
              </a>

              <h1
                id="hero-heading"
                className="l-hero__title l-rise"
                style={{ "--rise-delay": "70ms" } as React.CSSProperties}
              >
                {t.hero.headline}
              </h1>

              <p
                className="l-hero__lead l-rise"
                style={{ "--rise-delay": "140ms" } as React.CSSProperties}
              >
                {t.hero.lead}
              </p>

              <div
                className="l-hero__cta-row l-rise"
                style={{ "--rise-delay": "200ms" } as React.CSSProperties}
              >
                <a
                  href="#access"
                  onClick={handleJumpToAccess}
                  className="l-btn l-btn--dark"
                >
                  <Bell size={15} strokeWidth={2} aria-hidden="true" />
                  <span>{t.hero.primaryCta}</span>
                </a>
                <a href="#app" className="l-btn l-btn--soft">
                  <AppWindow size={15} strokeWidth={2} aria-hidden="true" />
                  <span>{t.hero.secondaryCta}</span>
                </a>
              </div>

              <p
                className="l-hero__status l-rise"
                style={{ "--rise-delay": "240ms" } as React.CSSProperties}
              >
                {t.hero.statusNote}
              </p>
            </div>

            <div
              className="l-hero__stage-wrap l-rise"
              style={{ "--rise-delay": "280ms" } as React.CSSProperties}
            >
              <LiveDictaWorkspace locale={locale} />
            </div>
          </div>
        </section>

        {/* 2. AffectUI-inspired interactive nested-inset Bento gallery */}
        <section id="craft" className="l-section" aria-labelledby="craft-heading">
          <div className="l-container">
            <Reveal>
              <div className="l-section__split-head">
                <h2 id="craft-heading" className="l-section__title">
                  {t.bento.heading}
                </h2>
                <p className="l-section__intro">{t.bento.intro}</p>
              </div>
            </Reveal>

            <Reveal delayMs={80}>
              <CraftBento locale={locale} />
            </Reveal>
          </div>
        </section>

        {/* 3. Real macOS native app showcase with 3D perspective & Light/Dark + General/Models switch */}
        <section id="app" className="l-section" aria-labelledby="app-heading">
          <div className="l-container">
            <Reveal>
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
                      <SlidersHorizontal size={14} strokeWidth={2} aria-hidden="true" />
                      <span>{t.showcase.generalTab}</span>
                    </button>
                    <button
                      type="button"
                      className="l-segmented__btn"
                      aria-pressed={appView === "models"}
                      onClick={() => setAppView("models")}
                    >
                      <Cpu size={14} strokeWidth={2} aria-hidden="true" />
                      <span>{t.showcase.modelsTab}</span>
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
            </Reveal>

            <Reveal delayMs={90}>
              <div className="l-showcase-tray">
                <SpatialStage
                  className="l-showcase-stage"
                  maxTilt={3.2}
                  scrollTilt
                >
                  <div
                    className={`l-showcase-frame ${appTheme === "dark" ? "is-dark" : ""}`}
                  >
                    <div className="l-spatial__glare" aria-hidden="true" />
                    <div className="l-showcase-layers">
                      {(
                        [
                          {
                            view: "general" as const,
                            theme: "light" as const,
                            src: `/media/app-general-${locale}.png`,
                            alt: t.showcase.altGeneral,
                          },
                          {
                            view: "general" as const,
                            theme: "dark" as const,
                            src: `/media/app-general-${locale}-dark.png`,
                            alt: t.showcase.altGeneral,
                          },
                          {
                            view: "models" as const,
                            theme: "light" as const,
                            src: `/media/app-models-${locale}.png`,
                            alt: t.showcase.altModels,
                          },
                          {
                            view: "models" as const,
                            theme: "dark" as const,
                            src: `/media/app-models-${locale}-dark.png`,
                            alt: t.showcase.altModels,
                          },
                        ]
                      ).map((slide) => {
                        const active =
                          slide.view === appView && slide.theme === appTheme;
                        return (
                          <img
                            key={`${slide.view}-${slide.theme}`}
                            src={slide.src}
                            alt={active ? slide.alt : ""}
                            aria-hidden={!active || undefined}
                            width={1680}
                            height={1048}
                            className={`l-showcase-layer ${active ? "is-active" : ""}`}
                          />
                        );
                      })}
                    </div>
                  </div>
                </SpatialStage>
              </div>
            </Reveal>

            <p className="l-showcase-caption">
              {appView === "general"
                ? t.showcase.captionGeneral
                : t.showcase.captionModels}
            </p>
          </div>
        </section>

        {/* 4. Local models catalog */}
        <section id="models" className="l-section" aria-labelledby="models-heading">
          <div className="l-container">
            <Reveal>
              <div className="l-section__split-head">
                <h2 id="models-heading" className="l-section__title">
                  {t.models.heading}
                </h2>
                <p className="l-section__intro">{t.models.intro}</p>
              </div>
            </Reveal>

            <Reveal delayMs={80}>
              <div className="l-models-layout">
                <div className="l-inset-shell">
                  <div
                    className="l-group"
                    role="region"
                    aria-label={t.models.tableAria}
                  >
                    {t.models.rows.map((model, idx) => {
                      const ModelIcon =
                        idx === 0
                          ? Zap
                          : idx === 1
                            ? Cpu
                            : idx === 2
                              ? Gauge
                              : idx === 3
                                ? Sparkles
                                : FolderOpen;
                      return (
                        <div key={model.name} className="l-model-row">
                          <div className="l-model-row__lead">
                            <span
                              className={`l-model-row__icon ${model.recommended ? "is-accent" : ""}`}
                              aria-hidden="true"
                            >
                              <ModelIcon size={16} strokeWidth={2} />
                            </span>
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
                          </div>
                          <span className="l-model-row__size">{model.size}</span>
                        </div>
                      );
                    })}
                  </div>
                </div>

                <div className="l-models-notes">
                  <p className="l-models-engine-note">{t.models.webEngineNote}</p>
                  <p className="l-models-footnote">{t.models.footnote}</p>
                </div>
              </div>
            </Reveal>
          </div>
        </section>

        {/* 5. Creator & dotfn Ecosystem (Nicolás Jiménez + expanding accordion projects) */}
        <section id="creator" className="l-section" aria-labelledby="creator-heading">
          <div className="l-container">
            <Reveal>
              <div className="l-section__split-head">
                <h2 id="creator-heading" className="l-section__title">
                  {t.creator.heading}
                </h2>
                <p className="l-section__intro">{t.creator.intro}</p>
              </div>
            </Reveal>

            <Reveal delayMs={80}>
              <CreatorProjects locale={locale} />
            </Reveal>
          </div>
        </section>

        {/* 6. Luminous Closing CTA Card (drifting sky-ice ribbons + honest early access) */}
        <section
          id="access"
          className="l-section l-section--last"
          aria-labelledby="access-heading"
        >
          <div className="l-container">
            <Reveal>
              <div className="l-access-panel">
                <div className="l-cta-ribbon l-cta-ribbon--left" aria-hidden="true" />
                <div className="l-cta-ribbon l-cta-ribbon--right" aria-hidden="true" />

                <div className="l-access-panel__inner">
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
                    <label
                      htmlFor="waitlist-email"
                      className="l-waitlist-form__label"
                    >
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
                      <button type="submit" className="l-btn l-btn--dark">
                        <Bell size={15} strokeWidth={2} aria-hidden="true" />
                        <span>{t.access.submitLabel}</span>
                      </button>
                    </div>

                    {formState === "error" && (
                      <p
                        id="waitlist-error"
                        role="alert"
                        className="l-form-msg l-form-msg--error"
                      >
                        {t.access.errorInvalid}
                      </p>
                    )}

                    {formState === "saved" && (
                      <div
                        id="waitlist-saved"
                        role="status"
                        className="l-form-msg l-form-msg--ok"
                      >
                        <CheckCircle2 size={18} strokeWidth={2} aria-hidden="true" />
                        <div>
                          <p className="l-form-msg__title">{t.access.successTitle}</p>
                          <p className="l-form-msg__detail">{t.access.successBody}</p>
                        </div>
                      </div>
                    )}
                  </form>

                  <div className="l-access-panel__meta">
                    <p className="l-access-panel__req">
                      <AppleIcon size={14} className="l-access-panel__apple" />
                      <span>{t.access.requirements}</span>
                    </p>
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
            </Reveal>
          </div>
        </section>
      </main>

      {/* Architectural multi-column footer with real dotfn mark & projects */}
      <footer className="l-footer">
        <div className="l-container l-footer__grid">
          <div className="l-footer__col-brand">
            <div className="l-footer__marks">
              <img
                src="/media/app-icon.png"
                alt=""
                width={26}
                height={26}
                className="l-brand__icon"
              />
              <span className="l-footer__name">dicta</span>
              <span className="l-footer__sep" aria-hidden="true">×</span>
              <a
                href={dotfnHome}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__dotfn"
                aria-label="dotfn.dev"
                title="dotfn.dev"
              >
                <DotfnMark size={26} />
              </a>
            </div>
            <p className="l-footer__tagline">{t.footer.tagline}</p>
            <p className="l-footer__credit-line">{t.footer.createdBy}</p>
          </div>

          <div className="l-footer__cols">
            <div className="l-footer__col">
              <span className="l-footer__col-title">{t.footer.colProduct}</span>
              <a href="#workspace" className="l-footer__link">
                dicta
              </a>
              <a href="#craft" className="l-footer__link">
                {t.nav.links.craft}
              </a>
              <a href="#app" className="l-footer__link">
                {t.nav.links.app}
              </a>
              <a href="#models" className="l-footer__link">
                {t.nav.links.models}
              </a>
            </div>

            <div className="l-footer__col">
              <span className="l-footer__col-title">{t.footer.colProjects}</span>
              {t.creator.projects.map((proj) => (
                <a
                  key={proj.id}
                  href={proj.caseUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="l-footer__link"
                >
                  {proj.name}
                </a>
              ))}
            </div>

            <div className="l-footer__col">
              <span className="l-footer__col-title">{t.footer.colCreator}</span>
              <a
                href={dotfnHome}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                <Globe size={14} strokeWidth={2} aria-hidden="true" />
                <span>dotfn.dev</span>
              </a>
              <a
                href={locale === "es" ? "https://dotfn.dev/cv" : "https://dotfn.dev/en/cv"}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                <FileText size={14} strokeWidth={2} aria-hidden="true" />
                <span>CV</span>
              </a>
              <a
                href="https://github.com/dotfn"
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                <GithubIcon size={14} />
                <span>GitHub</span>
              </a>
              <a
                href="https://x.com/dotfn_"
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                <XIcon size={13} />
                <span>X (@dotfn_)</span>
              </a>
              <a
                href="https://www.linkedin.com/in/dotfn"
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                <LinkedInIcon size={14} />
                <span>LinkedIn</span>
              </a>
            </div>
          </div>
        </div>

        <div className="l-container l-footer__bottom">
          <span>{t.footer.stack}</span>
          <span>Mar del Plata, Argentina</span>
        </div>
      </footer>
    </div>
  );
}
