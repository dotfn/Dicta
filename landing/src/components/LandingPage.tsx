"use client";

import { useEffect, useState } from "react";
import {
  ArrowUpRight,
  Check,
  Copy,
  Cpu,
  Download,
  FileText,
  Gauge,
  Globe,
  Mail,
  Moon,
  Server,
  SlidersHorizontal,
  Sparkles,
  Sun,
  Terminal,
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
import {
  BREW_INSTALL_CMD,
  DMG_DOWNLOAD_URL,
  LICENSE_URL,
  RELEASES_URL,
  REPO_URL,
  TAP_URL,
} from "@/lib/release";

const LOCALE_STORAGE_KEY = "dicta-landing-locale";

type AppView = "general" | "models" | "cleanup";

export function LandingPage() {
  const [locale, setLocale] = useState<Locale>("es");
  const [appView, setAppView] = useState<AppView>("general");
  const [appTheme, setAppTheme] = useState<"light" | "dark">("light");
  const [brewCopied, setBrewCopied] = useState(false);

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

  const handleCopyBrew = async () => {
    try {
      await navigator.clipboard.writeText(BREW_INSTALL_CMD);
      setBrewCopied(true);
      window.setTimeout(() => setBrewCopied(false), 1800);
    } catch {
      // Clipboard may be unavailable in restricted contexts.
    }
  };

  const dotfnHome = locale === "es" ? "https://dotfn.dev" : "https://dotfn.dev/en";

  const showcaseSlides = [
    {
      view: "general" as const,
      theme: "light" as const,
      src1x: `/media/app-general-${locale}-1x.webp`,
      src2x: `/media/app-general-${locale}-2x.webp`,
      alt: t.showcase.altGeneral,
    },
    {
      view: "general" as const,
      theme: "dark" as const,
      src1x: `/media/app-general-${locale}-dark-1x.webp`,
      src2x: `/media/app-general-${locale}-dark-2x.webp`,
      alt: t.showcase.altGeneral,
    },
    {
      view: "models" as const,
      theme: "light" as const,
      src1x: `/media/app-models-${locale}-1x.webp`,
      src2x: `/media/app-models-${locale}-2x.webp`,
      alt: t.showcase.altModels,
    },
    {
      view: "models" as const,
      theme: "dark" as const,
      src1x: `/media/app-models-${locale}-dark-1x.webp`,
      src2x: `/media/app-models-${locale}-dark-2x.webp`,
      alt: t.showcase.altModels,
    },
    {
      view: "cleanup" as const,
      theme: "light" as const,
      src1x: `/media/app-cleanup-${locale}-1x.webp`,
      src2x: `/media/app-cleanup-${locale}-2x.webp`,
      alt: t.showcase.altCleanup,
    },
    {
      view: "cleanup" as const,
      theme: "dark" as const,
      src1x: `/media/app-cleanup-${locale}-dark-1x.webp`,
      src2x: `/media/app-cleanup-${locale}-dark-2x.webp`,
      alt: t.showcase.altCleanup,
    },
  ];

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
                src="/media/app-icon-88.webp"
                srcSet="/media/app-icon-44.webp 1x, /media/app-icon-88.webp 2x"
                alt=""
                width={28}
                height={28}
                className="l-brand__icon"
              />
              <span className="l-brand__name">Dicta</span>
            </a>

            <a
              href={dotfnHome}
              target="_blank"
              rel="noopener noreferrer"
              className="l-by-dotfn"
              aria-label="dotfn.dev"
              title="dotfn.dev"
            >
              <DotfnMark size={13} />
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

            <a href="#install" className="l-btn l-btn--dark l-btn--nav">
              <AppleIcon size={14} />
              <span>{t.nav.installCta}</span>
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
              <span className="l-ambient-card__text">whisper.cpp · Metal ~340 ms</span>
            </div>
          </div>

          <div className="l-hero-ambient l-hero-ambient--right" aria-hidden="true">
            <div className="l-ambient-card">
              <span className="l-ambient-card__text">GGUF / BYOM · 0 KB cloud</span>
            </div>
            <div className="l-ambient-card l-ambient-card--offset">
              <span className="l-ambient-card__text">⌘V · Target Anchor</span>
            </div>
          </div>

          <div className="l-container l-hero__center">
            <div className="l-hero__intro">
              <a
                href={RELEASES_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="l-hero-pill l-rise"
                style={{ "--rise-delay": "0ms" } as React.CSSProperties}
              >
                <img
                  src="/media/app-icon-88.webp"
                  srcSet="/media/app-icon-44.webp 1x, /media/app-icon-88.webp 2x"
                  alt=""
                  width={20}
                  height={20}
                  className="l-hero-pill__icon"
                />
                <span className="l-hero-pill__brand">Dicta</span>
                <span className="l-hero-pill__sep" aria-hidden="true">·</span>
                <span>{t.hero.pillLead}</span>
                <span className="l-hero-pill__sep l-hero-pill__sep--hide-sm" aria-hidden="true">·</span>
                <span className="l-hero-pill__dotfn" aria-label="dotfn">
                  <DotfnMark size={12} />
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
                <a href={DMG_DOWNLOAD_URL} className="l-btn l-btn--dark">
                  <Download size={15} strokeWidth={2} aria-hidden="true" />
                  <span>{t.hero.primaryCta}</span>
                </a>
                <a
                  href={REPO_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="l-btn l-btn--soft"
                >
                  <GithubIcon size={15} />
                  <span>{t.hero.secondaryCta}</span>
                  <ArrowUpRight size={14} strokeWidth={2} className="l-ext-arrow" aria-hidden="true" />
                </a>
              </div>

              <div
                className="l-brew-pill l-rise"
                style={{ "--rise-delay": "240ms" } as React.CSSProperties}
              >
                <Terminal size={14} strokeWidth={2} className="l-brew-pill__icon" aria-hidden="true" />
                <code className="l-brew-pill__code">{BREW_INSTALL_CMD}</code>
                <button
                  type="button"
                  className={`l-brew-pill__copy ${brewCopied ? "is-copied" : ""}`}
                  onClick={handleCopyBrew}
                  aria-label={t.hero.brewCopyAria}
                >
                  {brewCopied ? (
                    <Check size={14} strokeWidth={2.4} aria-hidden="true" />
                  ) : (
                    <Copy size={14} strokeWidth={2} aria-hidden="true" />
                  )}
                  <span className="l-label-stack">
                    <span className={brewCopied ? "is-hidden" : ""} aria-hidden={brewCopied || undefined}>
                      {t.hero.brewCopy}
                    </span>
                    <span className={brewCopied ? "" : "is-hidden"} aria-hidden={!brewCopied || undefined}>
                      {t.hero.brewCopied}
                    </span>
                  </span>
                </button>
              </div>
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

        {/* 3. Real macOS native app showcase with 3D perspective & Light/Dark + General/Models/Cleanup switch */}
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
                    <button
                      type="button"
                      className="l-segmented__btn"
                      aria-pressed={appView === "cleanup"}
                      onClick={() => setAppView("cleanup")}
                    >
                      <Sparkles size={14} strokeWidth={2} aria-hidden="true" />
                      <span>{t.showcase.cleanupTab}</span>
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
                      {showcaseSlides.map((slide) => {
                        const active =
                          slide.view === appView && slide.theme === appTheme;
                        return (
                          <img
                            key={`${slide.view}-${slide.theme}`}
                            src={slide.src2x}
                            srcSet={`${slide.src1x} 998w, ${slide.src2x} 1996w`}
                            sizes="(max-width: 1023px) calc(100vw - 48px), 998px"
                            alt={active ? slide.alt : ""}
                            aria-hidden={!active || undefined}
                            width={1996}
                            height={1248}
                            decoding="async"
                            className={`l-showcase-layer ${active ? "is-active" : ""}`}
                          />
                        );
                      })}
                    </div>
                  </div>
                </SpatialStage>
              </div>
            </Reveal>

            <div className="l-showcase-caption-stack">
              {(
                [
                  { view: "general" as const, text: t.showcase.captionGeneral },
                  { view: "models" as const, text: t.showcase.captionModels },
                  { view: "cleanup" as const, text: t.showcase.captionCleanup },
                ]
              ).map((item) => {
                const active = item.view === appView;
                return (
                  <p
                    key={item.view}
                    aria-hidden={!active || undefined}
                    className={`l-showcase-caption ${active ? "is-active" : ""}`}
                  >
                    {item.text}
                  </p>
                );
              })}
            </div>
          </div>
        </section>

        {/* 4. Local models & BYOM engines catalog */}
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
                                : Server;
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

        {/* 6. Luminous Closing Install Card (real Homebrew + DMG + Apache-2.0 Open Source) */}
        <section
          id="install"
          className="l-section l-section--last"
          aria-labelledby="install-heading"
        >
          <div className="l-container">
            <Reveal>
              <div className="l-access-panel">
                <div className="l-cta-ribbon l-cta-ribbon--left" aria-hidden="true" />
                <div className="l-cta-ribbon l-cta-ribbon--right" aria-hidden="true" />

                <div className="l-access-panel__inner">
                  <div className="l-access-panel__copy">
                    <h2 id="install-heading" className="l-section__title">
                      {t.install.heading}
                    </h2>
                    <p className="l-access-panel__body">{t.install.body}</p>
                  </div>

                  <div className="l-install-card">
                    <span className="l-install-card__label">{t.install.brewLabel}</span>
                    <div className="l-install-cmd">
                      <Terminal
                        size={15}
                        strokeWidth={2}
                        className="l-install-cmd__icon"
                        aria-hidden="true"
                      />
                      <code className="l-install-cmd__code">{BREW_INSTALL_CMD}</code>
                      <button
                        type="button"
                        className={`l-install-cmd__copy ${brewCopied ? "is-copied" : ""}`}
                        onClick={handleCopyBrew}
                      >
                        {brewCopied ? (
                          <Check size={14} strokeWidth={2.4} aria-hidden="true" />
                        ) : (
                          <Copy size={14} strokeWidth={2} aria-hidden="true" />
                        )}
                        <span className="l-label-stack">
                          <span className={brewCopied ? "is-hidden" : ""} aria-hidden={brewCopied || undefined}>
                            {t.install.copyLabel}
                          </span>
                          <span className={brewCopied ? "" : "is-hidden"} aria-hidden={!brewCopied || undefined}>
                            {t.install.copiedLabel}
                          </span>
                        </span>
                      </button>
                    </div>
                    <p className="l-install-card__note">{t.install.brewNote}</p>
                  </div>

                  <div className="l-install-actions">
                    <a href={DMG_DOWNLOAD_URL} className="l-btn l-btn--dark">
                      <Download size={15} strokeWidth={2} aria-hidden="true" />
                      <span>{t.install.dmgCta}</span>
                    </a>
                    <a
                      href={REPO_URL}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="l-btn l-btn--soft"
                    >
                      <GithubIcon size={15} />
                      <span>{t.install.githubCta}</span>
                      <ArrowUpRight size={14} strokeWidth={2} className="l-ext-arrow" aria-hidden="true" />
                    </a>
                    <a
                      href={RELEASES_URL}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="l-btn l-btn--soft"
                    >
                      <FileText size={15} strokeWidth={2} aria-hidden="true" />
                      <span>{t.install.releasesCta}</span>
                      <ArrowUpRight size={14} strokeWidth={2} className="l-ext-arrow" aria-hidden="true" />
                    </a>
                  </div>

                  <p className="l-install-updates">{t.install.updatesNote}</p>

                  <div className="l-access-panel__meta">
                    <p className="l-access-panel__req">
                      <AppleIcon size={14} className="l-access-panel__apple" />
                      <span>{t.install.requirements}</span>
                    </p>
                    <p className="l-access-panel__mailto">
                      <span>{t.install.mailtoLead}</span>
                      <a href={t.install.mailtoHref} className="l-inline-link">
                        <Mail size={15} strokeWidth={2} aria-hidden="true" />
                        <span>{t.install.mailtoLabel}</span>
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
                src="/media/app-icon-88.webp"
                srcSet="/media/app-icon-44.webp 1x, /media/app-icon-88.webp 2x"
                alt=""
                width={26}
                height={26}
                className="l-brand__icon"
              />
              <span className="l-footer__name">Dicta</span>
              <span className="l-footer__sep" aria-hidden="true">×</span>
              <a
                href={dotfnHome}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__dotfn"
                aria-label="dotfn.dev"
                title="dotfn.dev"
              >
                <DotfnMark size={14} />
              </a>
            </div>
            <p className="l-footer__tagline">{t.footer.tagline}</p>
            <p className="l-footer__credit-line">{t.footer.createdBy}</p>
          </div>

          <div className="l-footer__cols">
            <div className="l-footer__col">
              <span className="l-footer__col-title">{t.footer.colProduct}</span>
              <a href="#install" className="l-footer__link">
                {t.nav.installCta}
              </a>
              <a
                href={REPO_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                GitHub (dotfn/Dicta)
              </a>
              <a
                href={RELEASES_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                {t.footer.releasesLink}
              </a>
              <a
                href={TAP_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                {t.footer.tapLink}
              </a>
              <a
                href={LICENSE_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="l-footer__link"
              >
                {t.footer.licenseLink}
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
