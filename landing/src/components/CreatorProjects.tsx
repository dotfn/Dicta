"use client";

import { useState } from "react";
import { ArrowUpRight } from "lucide-react";
import { DotfnMark } from "@/components/DotfnMark";
import { COPY, type Locale } from "@/lib/i18n";

interface CreatorProjectsProps {
  locale: Locale;
}

export function CreatorProjects({ locale }: CreatorProjectsProps) {
  const t = COPY[locale].creator;
  const [activeId, setActiveId] = useState<string>(t.projects[0]!.id);

  return (
    <div className="l-creator">
      {/* Creator identity card with real dotfn logo & Nicolás Jiménez profile */}
      <div className="l-creator-head">
        <div className="l-creator-profile">
          <img
            src="/media/dotfn/nicolas-avatar.jpg"
            alt="Nicolás Jiménez (dotfn)"
            width={56}
            height={56}
            className="l-creator-avatar"
          />
          <div className="l-creator-meta">
            <div className="l-creator-name-row">
              <span className="l-creator-badge">
                <DotfnMark size={18} />
                <span>dotfn</span>
              </span>
              <span className="l-creator-fullname">Nicolás Jiménez</span>
              <span className="l-creator-loc">{t.location}</span>
            </div>
            <p className="l-creator-bio">{t.bio}</p>
          </div>
        </div>

        <div className="l-creator-links">
          <a
            href={locale === "es" ? "https://dotfn.dev" : "https://dotfn.dev/en"}
            target="_blank"
            rel="noopener noreferrer"
            className="l-btn l-btn--soft"
          >
            <span>dotfn.dev</span>
            <ArrowUpRight size={15} strokeWidth={2} aria-hidden="true" />
          </a>
          <a
            href="https://github.com/dotfn"
            target="_blank"
            rel="noopener noreferrer"
            className="l-btn l-btn--soft"
          >
            <span>GitHub</span>
            <ArrowUpRight size={15} strokeWidth={2} aria-hidden="true" />
          </a>
          <a
            href="https://x.com/dotfn_"
            target="_blank"
            rel="noopener noreferrer"
            className="l-btn l-btn--soft"
          >
            <span>X</span>
            <ArrowUpRight size={15} strokeWidth={2} aria-hidden="true" />
          </a>
        </div>
      </div>

      {/* AffectUI-inspired horizontal expanding project accordion (--rc-ease) */}
      <div
        className="l-rc-deck"
        role="region"
        aria-label={t.projectsAria}
      >
        {t.projects.map((project) => {
          const isOpen = project.id === activeId;
          return (
            <div
              key={project.id}
              className={`l-rc-card ${isOpen ? "is-open" : ""}`}
            >
              {isOpen ? (
                <div className="l-rc-card__expanded">
                  <div className="l-rc-card__top">
                    <div className="l-rc-card__id">
                      <img
                        src={project.icon}
                        alt=""
                        width={44}
                        height={44}
                        className="l-rc-card__icon"
                      />
                      <div>
                        <div className="l-rc-card__title-row">
                          <h3 className="l-rc-card__name">{project.name}</h3>
                          <span className="l-rc-card__year">{project.year}</span>
                        </div>
                        <p className="l-rc-card__cat">{project.category}</p>
                      </div>
                    </div>

                    <span className="l-rc-card__highlight">
                      {project.highlight}
                    </span>
                  </div>

                  <p className="l-rc-card__desc">{project.description}</p>

                  <div className="l-rc-card__foot">
                    <div className="l-rc-card__proofs">
                      {project.proof.map((item) => (
                        <span key={item} className="l-rc-proof">
                          {item}
                        </span>
                      ))}
                    </div>

                    <div className="l-rc-card__links">
                      <a
                        href={project.url}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="l-btn l-btn--dark l-btn--compact"
                      >
                        <span>{t.visitLabel}</span>
                        <ArrowUpRight size={14} strokeWidth={2.2} aria-hidden="true" />
                      </a>
                      <a
                        href={project.caseUrl}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="l-btn l-btn--soft l-btn--compact"
                      >
                        <span>{t.caseLabel}</span>
                        <ArrowUpRight size={14} strokeWidth={2} aria-hidden="true" />
                      </a>
                    </div>
                  </div>
                </div>
              ) : (
                <button
                  type="button"
                  className="l-rc-card__trigger"
                  onClick={() => setActiveId(project.id)}
                  aria-expanded={false}
                  aria-label={`${project.name} — ${project.category}`}
                >
                  <ArrowUpRight
                    size={16}
                    strokeWidth={1.8}
                    className="l-rc-card__arrow"
                    aria-hidden="true"
                  />
                  <span className="l-rc-card__spine">{project.name}</span>
                  <img
                    src={project.icon}
                    alt=""
                    width={32}
                    height={32}
                    className="l-rc-card__thumb"
                  />
                </button>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
