import type { CleanupLevel, CleanupSource } from "@/lib/cleanup";
import type { DictationLanguage } from "@/lib/pipeline/sttSanitize";
import { DICTA_TAG } from "@/lib/release";

export type Locale = "es" | "en";

export interface ModelRow {
  name: string;
  size: string;
  note: string;
  recommended?: boolean;
}

export interface QuickUtterance {
  id: string;
  label: string;
  raw: string;
}

export interface PipelineStepCopy {
  short: string;
  title: string;
  metric: string;
  detail: string;
}

export interface CreatorProject {
  id: string;
  name: string;
  year: string;
  category: string;
  highlight: string;
  description: string;
  proof: string[];
  icon: string;
  iconSrcSet: string;
  heroImage: string;
  heroSrcSet: string;
  heroAlt: string;
  url: string;
  caseUrl: string;
}

export interface LandingCopy {
  meta: {
    title: string;
    description: string;
  };
  nav: {
    skipToContent: string;
    languageAria: string;
    homeAria: string;
    links: {
      craft: string;
      app: string;
      models: string;
      creator: string;
    };
    installCta: string;
  };
  hero: {
    pillLead: string;
    headline: string;
    lead: string;
    primaryCta: string;
    secondaryCta: string;
    brewCopyAria: string;
    brewCopy: string;
    brewCopied: string;
  };
  workspace: {
    regionAria: string;
    docTitle: string;
    docPlaceholder: string;
    docAria: string;
    initialNote: string;
    ready: string;
    listening: string;
    transcribing: string;
    cleaning: string;
    loadingModel: (pct: number) => string;
    pastedMs: (ms: number) => string;
    micDenied: string;
    micUnavailable: string;
    noSpeech: string;
    tooShortGate: string;
    silenceGate: string;
    modelError: string;
    transcribeError: string;
    modelDownloadHint: string;
    retryLoadBtn: string;
    modeAria: string;
    holdMode: string;
    toggleMode: string;
    dictationLangAria: string;
    dictationLangLabels: Record<DictationLanguage, string>;
    cleanupAria: string;
    cleanupLabels: Record<CleanupLevel, string>;
    cleanupSourceLabels: Record<CleanupSource, string>;
    idleHudAria: string;
    idleHidden: string;
    idleMinimal: string;
    keyActionHold: string;
    keyActionHolding: string;
    keyActionToggleStart: string;
    keyActionToggleStop: string;
    keyboardHint: string;
    quickLabel: string;
    utterances: QuickUtterance[];
    copy: string;
    copied: string;
    clear: string;
    historyBtn: (count: number) => string;
    historyTitle: string;
    historyClose: string;
    rawPrefix: string;
    unchangedNote: string;
    stageTiming: (sttMs: number, cleanupMs: number) => string;
    engineNoteIdle: (modelLabel: string, sizeHint: string) => string;
    engineNoteReady: (modelLabel: string, device: "webgpu" | "wasm") => string;
    modelSelectAria: string;
    preloadBtn: string;
    preloadingBtn: (pct: number) => string;
  };
  bento: {
    heading: string;
    intro: string;
    pipelineCard: {
      title: string;
      body: string;
      stepsAria: string;
      steps: PipelineStepCopy[];
    };
    orbitCard: {
      title: string;
      body: string;
    };
    diskCard: {
      title: string;
      body: string;
      networkLabel: string;
    };
    cleanupCard: {
      title: string;
      body: string;
      autoPasteLabel: string;
      levelAria: string;
      levels: Record<CleanupLevel, string>;
      rawSample: string;
    };
    themeCard: {
      title: string;
      body: string;
      switchAria: string;
      readyLabel: string;
    };
  };
  showcase: {
    heading: string;
    intro: string;
    viewAria: string;
    themeAria: string;
    generalTab: string;
    modelsTab: string;
    cleanupTab: string;
    lightTheme: string;
    darkTheme: string;
    captionGeneral: string;
    captionModels: string;
    captionCleanup: string;
    altGeneral: string;
    altModels: string;
    altCleanup: string;
  };
  models: {
    heading: string;
    intro: string;
    recommended: string;
    tableAria: string;
    rows: ModelRow[];
    webEngineNote: string;
    footnote: string;
  };
  creator: {
    heading: string;
    intro: string;
    location: string;
    role: string;
    bio: string;
    projectsAria: string;
    visitLabel: string;
    caseLabel: string;
    projects: CreatorProject[];
  };
  install: {
    heading: string;
    body: string;
    brewLabel: string;
    brewNote: string;
    copyLabel: string;
    copiedLabel: string;
    dmgCta: string;
    githubCta: string;
    releasesCta: string;
    updatesNote: string;
    mailtoLead: string;
    mailtoLabel: string;
    mailtoHref: string;
    requirements: string;
  };
  footer: {
    tagline: string;
    createdBy: string;
    colProduct: string;
    colProjects: string;
    colCreator: string;
    releasesLink: string;
    tapLink: string;
    licenseLink: string;
    stack: string;
  };
}

export const COPY: Record<Locale, LandingCopy> = {
  es: {
    meta: {
      title: "Dicta — Dictado local push-to-talk para macOS · dotfn",
      description:
        "Dictado local y privado en macOS Apple Silicon con Whisper en Metal, limpieza GGUF o BYOM y pegado anclado al foco. Open source bajo Apache-2.0.",
    },
    nav: {
      skipToContent: "Ir al contenido",
      languageAria: "Idioma de la página",
      homeAria: "Dicta, inicio",
      links: {
        craft: "Arquitectura",
        app: "App nativa",
        models: "Modelos",
        creator: "Proyectos",
      },
      installCta: "Instalar",
    },
    hero: {
      pillLead: `${DICTA_TAG} · Apple Silicon · Apache-2.0`,
      headline: "Dictado local para tu Mac",
      lead: "Mantené fn, hablá en español o inglés y soltá. Whisper nativo en Metal, limpieza GGUF o BYOM y pegado anclado al foco, sin cuentas ni nube.",
      primaryCta: `Descargar ${DICTA_TAG} (.dmg)`,
      secondaryCta: "Ver en GitHub",
      brewCopyAria: "Copiar comando de instalación de Homebrew",
      brewCopy: "Copiar",
      brewCopied: "Copiado",
    },
    workspace: {
      regionAria: "Espacio interactivo de dictado con Dicta",
      docTitle: "Notas — Dicta",
      docPlaceholder: "Hacé clic acá, mantené fn y dictá con tu micrófono…",
      docAria: "Nota editable donde se inserta el dictado",
      initialNote: "Instalar Dicta v0.1.0 por Homebrew antes de la reunión.",
      ready: "Listo · fn",
      listening: "Escuchando",
      transcribing: "Transcribiendo",
      cleaning: "Limpiando",
      loadingModel: (pct) => `Cargando Whisper · ${pct}%`,
      pastedMs: (ms) => `Pegado · ${ms} ms`,
      micDenied: "Falta permiso de Micrófono",
      micUnavailable: "Micrófono no disponible",
      noSpeech: "No se detectó voz",
      tooShortGate: "Muy corto (< 250 ms) · omitido",
      silenceGate: "Solo silencio · sin inferencia",
      modelError: "No se pudo cargar Whisper",
      transcribeError: "No se pudo transcribir el audio",
      modelDownloadHint: "Primera vez: descarga el modelo elegido y queda en caché.",
      retryLoadBtn: "Reintentar carga",
      modeAria: "Modo de activación",
      holdMode: "Mantener",
      toggleMode: "Alternar",
      dictationLangAria: "Idioma del dictado",
      dictationLangLabels: {
        auto: "Auto",
        es: "ES",
        en: "EN",
      },
      cleanupAria: "Nivel de limpieza",
      cleanupLabels: {
        off: "Sin limpieza",
        light: "Suave",
        medium: "Media",
      },
      cleanupSourceLabels: {
        raw: "Crudo",
        deterministic: "Determinista",
        self_correction: "Autocorrección",
        drift_fallback: "Anti-deriva",
      },
      idleHudAria: "Indicador en reposo",
      idleHidden: "Oculta",
      idleMinimal: "Barra mínima",
      keyActionHold: "Mantené para dictar",
      keyActionHolding: "Soltá para pegar",
      keyActionToggleStart: "Pulsá para dictar",
      keyActionToggleStop: "Pulsá para pegar",
      keyboardHint: "También podés mantener ⌥ Option en tu teclado",
      quickLabel: "O probá una frase:",
      utterances: [
        {
          id: "reunion",
          label: "Reunión 15 hs",
          raw: "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina.Además revisá dotfn.dev",
        },
        {
          id: "pregunta",
          label: "Puntuación ES",
          raw: "mmm, qué es un MCP?. revisemos el el build v0.1.0 en tauri.conf.json",
        },
      ],
      copy: "Copiar",
      copied: "Copiado",
      clear: "Vaciar",
      historyBtn: (count) => `Historial (${count})`,
      historyTitle: "Historial de esta sesión",
      historyClose: "Ocultar",
      rawPrefix: "Crudo:",
      unchangedNote: "Gate OK · sin cambios en el texto",
      stageTiming: (sttMs, cleanupMs) =>
        `STT ${sttMs} ms · Limp. ${cleanupMs < 1 ? "<1" : cleanupMs} ms`,
      engineNoteIdle: (modelLabel, sizeHint) =>
        `${modelLabel} (${sizeHint}) en tu navegador vía runonweb (WebGPU/WASM).`,
      engineNoteReady: (modelLabel, device) =>
        `${modelLabel} cargado en local (${device === "webgpu" ? "WebGPU" : "WASM"}) vía runonweb.`,
      modelSelectAria: "Modelo Whisper en navegador",
      preloadBtn: "Cargar modelo",
      preloadingBtn: (pct) => `Cargando ${pct}%`,
    },
    bento: {
      heading: "Hecha para desaparecer mientras trabajás",
      intro:
        "Cada etapa corre en tu Mac: captura no destructiva, transcripción en Metal, limpieza elegible y pegado anclado al foco original.",
      pipelineCard: {
        title: "Un atajo global, de tu voz al cursor",
        body: "Tocá cada paso para ver qué corre en tu Mac desde que apretás fn hasta que el texto aparece en su lugar.",
        stepsAria: "Etapas del pipeline de dictado",
        steps: [
          {
            short: "Captura",
            title: "CoreAudio 16 kHz + DSP no destructivo",
            metric: "fn · Esc cancela",
            detail:
              "Escucha solo mientras dictás con cancelación al vuelo (Esc o acordes) y cola instantánea para frases seguidas.",
          },
          {
            short: "Metal",
            title: "whisper.cpp en GPU Apple Silicon",
            metric: "~340 ms",
            detail:
              "Decodificación determinista en Metal para español e inglés, con glosario propio sin contaminar palabras nuevas.",
          },
          {
            short: "Limpieza",
            title: "3 motores excluyentes + guardia anti-recorte",
            metric: "GGUF · BYOM · 0 MB",
            detail:
              "Elegí Qwen2.5 en Metal, tu servidor local/LAN (Ollama, LM Studio, MLX) o solo reglas con puntuación ¿...? y ¡...!.",
          },
          {
            short: "Anclaje",
            title: "Target Anchor + ⌘V con restauración",
            metric: "Foco y pestaña",
            detail:
              "Recuerda app, ventana y pestaña del navegador donde empezaste a hablar: restaura el foco o espera que vuelvas.",
          },
        ],
      },
      orbitCard: {
        title: "Bilingüe, abierta y lista por Homebrew",
        body: "Español e inglés sin fricción, aceleración Metal, limpieza GGUF o servidor propio y actualizaciones híbridas.",
      },
      diskCard: {
        title: "Todo vive en tu disco",
        body: "Sin cuentas ni suscripciones. Los modelos se descargan una vez en Application Support y se descargan de RAM al cambiar de motor.",
        networkLabel: "Audio enviado a nube",
      },
      cleanupCard: {
        title: "Limpieza con guardia de fidelidad",
        body: "Suave saca muletillas y pule puntuación; Media resuelve autocorrecciones preservando ≥ 78 % de tus palabras.",
        autoPasteLabel: "Anclar foco al empezar (⌘V)",
        levelAria: "Intensidad de limpieza en tarjeta",
        levels: {
          off: "Off",
          light: "Suave",
          medium: "Media",
        },
        rawSample: "eh, este... mandemos el mail a las dos, mejor a las tres",
      },
      themeCard: {
        title: "Claro y oscuro integrados",
        body: "Sigue el tema de macOS Tahoe y respeta prefers-reduced-motion en cada transición.",
        switchAria: "Alternar modo claro y oscuro de la vista previa",
        readyLabel: "Listo para dictar",
      },
    },
    showcase: {
      heading: "Ventana nativa, nada de ruido",
      intro:
        "Barra lateral full-bleed con vibrancia de macOS Tahoe, controles cápsula, temas claro y oscuro y cero clutter.",
      viewAria: "Vista de la aplicación Dicta",
      themeAria: "Apariencia de la ventana",
      generalTab: "General",
      modelsTab: "Modelos",
      cleanupTab: "Limpieza",
      lightTheme: "Claro",
      darkTheme: "Oscuro",
      captionGeneral:
        "Atajo global fn / Globe, anclaje de foco y pestaña al dictar, modo mantener o alternar y control del HUD en reposo.",
      captionModels:
        "Descarga de Whisper Base, Small y Large v3 Turbo con progreso en vivo, selección activa y archivos GGML propios.",
      captionCleanup:
        "Tres motores excluyentes (GGUF in-app, servidor local/LAN OpenAI-compatible o solo reglas), palabras propias y correcciones aprendidas.",
      altGeneral:
        "Ventana real de General en Dicta para macOS mostrando atajo Fn / Globe, anclaje de foco e indicador flotante",
      altModels:
        "Ventana real de Modelos en Dicta para macOS mostrando Whisper Base, Whisper Small recomendado y Whisper Large v3 Turbo",
      altCleanup:
        "Ventana real de Limpieza en Dicta para macOS mostrando motor local GGUF, servidor externo OpenAI-compatible y vocabulario propio",
    },
    models: {
      heading: "Modelos en tu disco, a elección",
      intro:
        "Bajás solo lo que necesitás desde la app según tu RAM y precisión, o conectás tu servidor local/LAN sin duplicar memoria.",
      recommended: "Recomendado",
      tableAria: "Catálogo de modelos locales en Dicta",
      rows: [
        {
          name: "Whisper Base",
          size: "148 MB",
          note: "El más liviano y veloz para probar o usar con poca memoria.",
        },
        {
          name: "Whisper Small",
          size: "488 MB",
          note: "Mejor equilibrio entre velocidad y precisión en español e inglés.",
          recommended: true,
        },
        {
          name: "Whisper Large v3 Turbo",
          size: "574 MB",
          note: "Máxima precisión (Q5_0) en acentos, nombres propios y cambio ES/EN.",
        },
        {
          name: "Qwen2.5 0.5B / 1.5B (GGUF)",
          size: "In-app / .gguf",
          note: "Limpieza opcional en Metal dentro de la app, o cargá cualquier archivo .gguf compatible desde disco.",
        },
        {
          name: "Servidor externo o solo reglas",
          size: "0 MB",
          note: "Conectá Ollama, LM Studio, llama-server o MLX por API OpenAI-compatible, o usá reglas deterministas sin LLM.",
        },
      ],
      webEngineNote:
        "En esta página podés correr Whisper Base, Small o Large v3 Turbo directo en tu navegador vía runonweb (WebGPU/WASM). En macOS, Dicta corre whisper.cpp nativo en GPU Metal.",
      footnote:
        "Al salir del modo GGUF in-app, Dicta libera los pesos de la memoria unificada al instante.",
    },
    creator: {
      heading: "Parte del ecosistema dotfn",
      intro:
        "Dicta comparte lenguaje visual, criterio local-first y herramientas nativas con las otras apps de escritorio que diseñé y publiqué.",
      location: "Mar del Plata, Argentina",
      role: "Full Stack Engineer · Diseño, código e IA",
      bio: "Diseño y programo productos digitales de punta a punta, sin intermediarios.",
      projectsAria: "Otras apps de escritorio construidas por Nicolás Jiménez (dotfn)",
      visitLabel: "Abrir sitio",
      caseLabel: "Ver caso",
      projects: [
        {
          id: "lumus-control",
          name: "lumus-control",
          year: "2025",
          category: "Escritorio · Hermana visual de Dicta",
          highlight: "Sin nube · UDP local",
          description:
            "Controlá tus lámparas WiZ desde la compu por UDP en red local, con habitación interactiva en 3D en Three.js y Tauri.",
          proof: ["Tauri + Three.js", "Mac, Win y Linux", "Open source"],
          icon: "/media/dotfn/lumus-control-80.webp",
          iconSrcSet: "/media/dotfn/lumus-control-40.webp 1x, /media/dotfn/lumus-control-80.webp 2x",
          heroImage: "/media/dotfn/lumus-control-hero-720.webp",
          heroSrcSet:
            "/media/dotfn/lumus-control-hero-360.webp 360w, /media/dotfn/lumus-control-hero-720.webp 720w, /media/dotfn/lumus-control-hero-1080.webp 1080w",
          heroAlt: "Vista principal de lumus-control mostrando la habitación 3D y controles de lámparas WiZ",
          url: "https://lumus-control.vercel.app",
          caseUrl: "https://dotfn.dev/proyectos/lumus-control",
        },
        {
          id: "dotphin",
          name: "dotphin",
          year: "2026",
          category: "Productividad · macOS nativo",
          highlight: "Alternativa a Finder",
          description:
            "Gestor de archivos nativo en SwiftUI con paneles divididos lado a lado, terminal integrada vía SwiftTerm y estado de Git.",
          proof: ["SwiftUI", "Atajos de teclado", "Open source"],
          icon: "/media/dotfn/dotphin-80.webp",
          iconSrcSet: "/media/dotfn/dotphin-40.webp 1x, /media/dotfn/dotphin-80.webp 2x",
          heroImage: "/media/dotfn/dotphin-hero-720.webp",
          heroSrcSet:
            "/media/dotfn/dotphin-hero-360.webp 360w, /media/dotfn/dotphin-hero-720.webp 720w, /media/dotfn/dotphin-hero-1080.webp 1080w",
          heroAlt: "Vista principal de dotphin, gestor de archivos nativo en SwiftUI para macOS",
          url: "https://dotphin.vercel.app",
          caseUrl: "https://dotfn.dev/proyectos/dotphin",
        },
        {
          id: "brewmenu",
          name: "brewmenu",
          year: "2025",
          category: "Utilidad · Barra de menú macOS",
          highlight: "Actualización en 1 clic",
          description:
            "Mirá qué fórmulas y casks de Homebrew quedaron atrás y actualizalos en un clic desde la barra de menú sin abrir la terminal.",
          proof: ["Swift / SwiftUI", "Barra de menú", "Open source"],
          icon: "/media/dotfn/brewmenu-80.webp",
          iconSrcSet: "/media/dotfn/brewmenu-40.webp 1x, /media/dotfn/brewmenu-80.webp 2x",
          heroImage: "/media/dotfn/brewmenu-hero-720.webp",
          heroSrcSet:
            "/media/dotfn/brewmenu-hero-360.webp 360w, /media/dotfn/brewmenu-hero-720.webp 720w, /media/dotfn/brewmenu-hero-1080.webp 1080w",
          heroAlt: "Vista principal de brewmenu mostrando actualizaciones de Homebrew en la barra de menú de macOS",
          url: "https://brewmenu.vercel.app",
          caseUrl: "https://dotfn.dev/proyectos/brewmenu",
        },
      ],
    },
    install: {
      heading: "Instalá Dicta en tu Mac",
      body: "Ya está publicado bajo licencia Apache-2.0 para Apple Silicon. Instalalo por Homebrew en un comando sin pasos manuales de Gatekeeper, o bajá el instalador .dmg directo.",
      brewLabel: "Recomendado · Homebrew",
      brewNote:
        "Quita com.apple.quarantine automáticamente al instalar. Para actualizar: brew upgrade --cask dicta",
      copyLabel: "Copiar comando",
      copiedLabel: "Copiado",
      dmgCta: `Descargar Dicta ${DICTA_TAG} (.dmg)`,
      githubCta: "Ver en GitHub",
      releasesCta: `Notas de ${DICTA_TAG}`,
      updatesNote:
        "Actualizaciones híbridas: por Homebrew te avisa con brew upgrade; por .dmg directo incluye updater firmado con Ed25519.",
      mailtoLead: "¿Feedback o consultas?",
      mailtoLabel: "dotfn.contact@gmail.com",
      mailtoHref: "mailto:dotfn.contact@gmail.com?subject=Dicta%20for%20macOS",
      requirements: "macOS 14+ · Apple Silicon (M1–M4) · Apache-2.0",
    },
    footer: {
      tagline:
        "Dictado local push-to-talk para macOS Apple Silicon. Whisper en Metal, limpieza GGUF/BYOM y open source Apache-2.0.",
      createdBy: "Creado por Nicolás Jiménez (dotfn)",
      colProduct: "Dicta",
      colProjects: "Proyectos de dotfn",
      colCreator: "Creador",
      releasesLink: `Releases (${DICTA_TAG})`,
      tapLink: "Homebrew Tap",
      licenseLink: "Licencia Apache-2.0",
      stack: "macOS Apple Silicon · Tauri 2 + Metal Whisper · Apache-2.0",
    },
  },
  en: {
    meta: {
      title: "Dicta — Local push-to-talk dictation for macOS · dotfn",
      description:
        "Local, private push-to-talk dictation for macOS Apple Silicon with native Metal Whisper, optional GGUF or BYOM cleanup, and target-anchored pasting. Apache-2.0 open source.",
    },
    nav: {
      skipToContent: "Skip to content",
      languageAria: "Page language",
      homeAria: "Dicta home",
      links: {
        craft: "Architecture",
        app: "Native app",
        models: "Models",
        creator: "Projects",
      },
      installCta: "Install",
    },
    hero: {
      pillLead: `${DICTA_TAG} · Apple Silicon · Apache-2.0`,
      headline: "Local dictation for your Mac",
      lead: "Hold fn, speak in Spanish or English, and release. Native Metal Whisper, in-app GGUF or BYOM cleanup, and target-anchored pasting—no account, no cloud.",
      primaryCta: `Download ${DICTA_TAG} (.dmg)`,
      secondaryCta: "View on GitHub",
      brewCopyAria: "Copy Homebrew install command",
      brewCopy: "Copy",
      brewCopied: "Copied",
    },
    workspace: {
      regionAria: "Interactive Dicta dictation workspace",
      docTitle: "Notes — Dicta",
      docPlaceholder: "Click here, hold fn, and dictate with your microphone…",
      docAria: "Editable note where dictated text is inserted",
      initialNote: "Install Dicta v0.1.0 via Homebrew before the standup.",
      ready: "Ready · fn",
      listening: "Listening",
      transcribing: "Transcribing",
      cleaning: "Cleaning",
      loadingModel: (pct) => `Loading Whisper · ${pct}%`,
      pastedMs: (ms) => `Pasted · ${ms} ms`,
      micDenied: "Microphone permission required",
      micUnavailable: "Microphone unavailable",
      noSpeech: "No speech detected",
      tooShortGate: "Too short (< 250 ms) · skipped",
      silenceGate: "Silence only · skipped STT",
      modelError: "Could not load Whisper",
      transcribeError: "Could not transcribe audio",
      modelDownloadHint: "First run downloads the selected model and caches it locally.",
      retryLoadBtn: "Retry loading",
      modeAria: "Activation mode",
      holdMode: "Hold",
      toggleMode: "Toggle",
      dictationLangAria: "Dictation language",
      dictationLangLabels: {
        auto: "Auto",
        es: "ES",
        en: "EN",
      },
      cleanupAria: "Cleanup level",
      cleanupLabels: {
        off: "Off",
        light: "Light",
        medium: "Medium",
      },
      cleanupSourceLabels: {
        raw: "Raw",
        deterministic: "Deterministic",
        self_correction: "Self-correction",
        drift_fallback: "Drift guard",
      },
      idleHudAria: "Indicator when idle",
      idleHidden: "Hidden",
      idleMinimal: "Minimal bar",
      keyActionHold: "Hold to dictate",
      keyActionHolding: "Release to paste",
      keyActionToggleStart: "Click to dictate",
      keyActionToggleStop: "Click to paste",
      keyboardHint: "Or hold ⌥ Option on your keyboard",
      quickLabel: "Or try a spoken phrase:",
      utterances: [
        {
          id: "sync",
          label: "3 PM sync",
          raw: "um, uh... let's meet tomorrow at two, actually at three at the office.Also check dotfn.dev",
        },
        {
          id: "build-check",
          label: "Build v0.1.0",
          raw: "uh what is an MCP?. let's check the the v0.1.0 build in tauri.conf.json",
        },
      ],
      copy: "Copy",
      copied: "Copied",
      clear: "Clear",
      historyBtn: (count) => `History (${count})`,
      historyTitle: "Session history",
      historyClose: "Hide",
      rawPrefix: "Raw:",
      unchangedNote: "Speech gate OK · text kept intact",
      stageTiming: (sttMs, cleanupMs) =>
        `STT ${sttMs} ms · Clean ${cleanupMs < 1 ? "<1" : cleanupMs} ms`,
      engineNoteIdle: (modelLabel, sizeHint) =>
        `${modelLabel} (${sizeHint}) in your browser via runonweb (WebGPU/WASM).`,
      engineNoteReady: (modelLabel, device) =>
        `${modelLabel} loaded locally (${device === "webgpu" ? "WebGPU" : "WASM"}) via runonweb.`,
      modelSelectAria: "Browser Whisper model",
      preloadBtn: "Load model",
      preloadingBtn: (pct) => `Loading ${pct}%`,
    },
    bento: {
      heading: "Built to stay out of your way",
      intro:
        "Every stage runs natively on your Mac: non-destructive capture, Metal transcription, selectable cleanup, and target-anchored pasting.",
      pipelineCard: {
        title: "One global key, voice straight to cursor",
        body: "Select each stage to see what runs on your Mac from the moment you hold fn until text lands cleanly at your cursor.",
        stepsAria: "Dictation pipeline stages",
        steps: [
          {
            short: "Capture",
            title: "CoreAudio 16 kHz + non-destructive DSP",
            metric: "fn · Esc cancels",
            detail:
              "Listens only while held, cancels cleanly on Escape or modifier chords, and queues rapid back-to-back dictations.",
          },
          {
            short: "Metal",
            title: "whisper.cpp on Apple Silicon GPU",
            metric: "~340 ms",
            detail:
              "Deterministic Metal decoding for Spanish and English, with a glossary-scoped prompt that never morphs new words.",
          },
          {
            short: "Cleanup",
            title: "3 exclusive engines + word-recall guard",
            metric: "GGUF · BYOM · 0 MB",
            detail:
              "Pick in-app Metal Qwen2.5, your own OpenAI server (Ollama, LM Studio, MLX), or 0 MB rules with ¿...?/¡...! polish.",
          },
          {
            short: "Anchor",
            title: "Target Anchor + ⌘V clipboard restore",
            metric: "App & tab aware",
            detail:
              "Snapshots app, window, and browser tab on key press—restores focus automatically or holds safely until you return.",
          },
        ],
      },
      orbitCard: {
        title: "Bilingual, open source, and on Homebrew",
        body: "Seamless Spanish and English, Metal GPU speed, in-app GGUF or BYOM cleanup, and hybrid updates out of the box.",
      },
      diskCard: {
        title: "Everything stays on disk",
        body: "No account, no subscriptions. Models download once into Application Support and unload from RAM whenever you switch engines.",
        networkLabel: "Audio uploaded to cloud",
      },
      cleanupCard: {
        title: "Cleanup with a fidelity guard",
        body: "Light trims fillers and polishes punctuation; Medium resolves self-corrections while preserving ≥ 78% of your words.",
        autoPasteLabel: "Anchor target on start (⌘V)",
        levelAria: "Cleanup intensity preview",
        levels: {
          off: "Off",
          light: "Light",
          medium: "Medium",
        },
        rawSample: "um, uh... let's send the email at two, actually at three",
      },
      themeCard: {
        title: "Light and dark, built in",
        body: "Follows your macOS Tahoe appearance and respects prefers-reduced-motion everywhere.",
        switchAria: "Toggle preview between light and dark mode",
        readyLabel: "Ready to dictate",
      },
    },
    showcase: {
      heading: "Native macOS chrome, zero bloat",
      intro:
        "Full-bleed macOS Tahoe sidebar vibrancy, capsule controls, and light and dark themes synced to your system.",
      viewAria: "Dicta desktop view",
      themeAria: "Window appearance",
      generalTab: "General",
      modelsTab: "Models",
      cleanupTab: "Cleanup",
      lightTheme: "Light",
      darkTheme: "Dark",
      captionGeneral:
        "Global fn / Globe shortcut, target-anchored focus & tab restoration, hold or toggle mode, and idle HUD control.",
      captionModels:
        "In-app Whisper Base, Small, and Large v3 Turbo downloads with live progress, active selection, and custom GGML files.",
      captionCleanup:
        "Three mutually exclusive engines (in-app Metal GGUF, external OpenAI-compatible server, or rules-only), custom words, and learned fixes.",
      altGeneral:
        "Real Dicta General window on macOS showing Fn / Globe shortcut, target anchor, and floating indicator controls",
      altModels:
        "Real Dicta Models window on macOS showing Whisper Base, recommended Whisper Small, and Whisper Large v3 Turbo",
      altCleanup:
        "Real Dicta Cleanup window on macOS showing in-app GGUF, external OpenAI-compatible server, and custom words cards",
    },
    models: {
      heading: "Local models, under your control",
      intro:
        "Download only what fits your RAM and accuracy needs inside Dicta, or connect an external local/LAN server without doubling memory.",
      recommended: "Recommended",
      tableAria: "Local model catalog in Dicta",
      rows: [
        {
          name: "Whisper Base",
          size: "148 MB",
          note: "Fastest and lightest option for quick tests or low memory use.",
        },
        {
          name: "Whisper Small",
          size: "488 MB",
          note: "Best balance of speed and accuracy for Spanish and English.",
          recommended: true,
        },
        {
          name: "Whisper Large v3 Turbo",
          size: "574 MB",
          note: "Highest accuracy (Q5_0) for accents, proper nouns, and ES/EN switching.",
        },
        {
          name: "Qwen2.5 0.5B / 1.5B (GGUF)",
          size: "In-app / .gguf",
          note: "Optional in-app Metal cleanup, or point Dicta at any compatible .gguf file already on disk.",
        },
        {
          name: "External server or rules-only",
          size: "0 MB",
          note: "Connect Ollama, LM Studio, llama-server, or MLX over OpenAI-compatible API, or use zero-RAM deterministic rules.",
        },
      ],
      webEngineNote:
        "This page runs Whisper Base, Small, or Large v3 Turbo right in your browser via runonweb (WebGPU/WASM). On macOS, Dicta runs native Metal whisper.cpp.",
      footnote:
        "Switching away from in-app GGUF drops model weights from unified memory immediately.",
    },
    creator: {
      heading: "Part of the dotfn ecosystem",
      intro:
        "Dicta shares its design language, local-first mindset, and native macOS craft with the other desktop apps I've designed and shipped.",
      location: "Mar del Plata, Argentina",
      role: "Full Stack Engineer · Design, code & AI",
      bio: "I design and ship digital products end to end, with zero middlemen.",
      projectsAria: "Other desktop apps shipped by Nicolás Jiménez (dotfn)",
      visitLabel: "Open site",
      caseLabel: "Case study",
      projects: [
        {
          id: "lumus-control",
          name: "lumus-control",
          year: "2025",
          category: "Desktop · Visual sibling of Dicta",
          highlight: "No cloud · Local UDP",
          description:
            "Control WiZ smart lamps straight from your computer over local UDP with an interactive 3D room in Three.js and Tauri.",
          proof: ["Tauri + Three.js", "Mac, Win & Linux", "Open source"],
          icon: "/media/dotfn/lumus-control-80.webp",
          iconSrcSet: "/media/dotfn/lumus-control-40.webp 1x, /media/dotfn/lumus-control-80.webp 2x",
          heroImage: "/media/dotfn/lumus-control-hero-720.webp",
          heroSrcSet:
            "/media/dotfn/lumus-control-hero-360.webp 360w, /media/dotfn/lumus-control-hero-720.webp 720w, /media/dotfn/lumus-control-hero-1080.webp 1080w",
          heroAlt: "lumus-control hero showing interactive 3D room and local WiZ lamp controls",
          url: "https://lumus-control.vercel.app",
          caseUrl: "https://dotfn.dev/en/projects/lumus-control",
        },
        {
          id: "dotphin",
          name: "dotphin",
          year: "2026",
          category: "Productivity · Native macOS",
          highlight: "Finder alternative",
          description:
            "Native SwiftUI file manager with side-by-side split panes, an embedded SwiftTerm terminal, and inline Git status.",
          proof: ["SwiftUI", "Keyboard-first", "Open source"],
          icon: "/media/dotfn/dotphin-80.webp",
          iconSrcSet: "/media/dotfn/dotphin-40.webp 1x, /media/dotfn/dotphin-80.webp 2x",
          heroImage: "/media/dotfn/dotphin-hero-720.webp",
          heroSrcSet:
            "/media/dotfn/dotphin-hero-360.webp 360w, /media/dotfn/dotphin-hero-720.webp 720w, /media/dotfn/dotphin-hero-1080.webp 1080w",
          heroAlt: "dotphin hero showing native SwiftUI split-pane file manager for macOS",
          url: "https://dotphin.vercel.app",
          caseUrl: "https://dotfn.dev/en/projects/dotphin",
        },
        {
          id: "brewmenu",
          name: "brewmenu",
          year: "2025",
          category: "Utility · macOS menu bar",
          highlight: "1-click updates",
          description:
            "See outdated Homebrew formulas and casks right in your macOS menu bar and update them in one click without opening a terminal.",
          proof: ["Swift / SwiftUI", "Menu bar", "Open source"],
          icon: "/media/dotfn/brewmenu-80.webp",
          iconSrcSet: "/media/dotfn/brewmenu-40.webp 1x, /media/dotfn/brewmenu-80.webp 2x",
          heroImage: "/media/dotfn/brewmenu-hero-720.webp",
          heroSrcSet:
            "/media/dotfn/brewmenu-hero-360.webp 360w, /media/dotfn/brewmenu-hero-720.webp 720w, /media/dotfn/brewmenu-hero-1080.webp 1080w",
          heroAlt: "brewmenu hero showing live macOS menu bar popover for Homebrew updates",
          url: "https://brewmenu.vercel.app",
          caseUrl: "https://dotfn.dev/en/projects/brewmenu",
        },
      ],
    },
    install: {
      heading: "Install Dicta on your Mac",
      body: "Available now under Apache-2.0 for Apple Silicon. Install via Homebrew in one command—with automatic quarantine cleanup—or download the .dmg installer directly.",
      brewLabel: "Recommended · Homebrew",
      brewNote:
        "Clears com.apple.quarantine automatically on install. To update later: brew upgrade --cask dicta",
      copyLabel: "Copy command",
      copiedLabel: "Copied",
      dmgCta: `Download Dicta ${DICTA_TAG} (.dmg)`,
      githubCta: "View on GitHub",
      releasesCta: `${DICTA_TAG} release notes`,
      updatesNote:
        "Hybrid updates: Homebrew installs prompt brew upgrade; direct .dmg installs include an Ed25519-signed in-app updater.",
      mailtoLead: "Feedback or questions?",
      mailtoLabel: "dotfn.contact@gmail.com",
      mailtoHref: "mailto:dotfn.contact@gmail.com?subject=Dicta%20for%20macOS",
      requirements: "macOS 14+ · Apple Silicon (M1–M4) · Apache-2.0",
    },
    footer: {
      tagline:
        "Local push-to-talk dictation for macOS Apple Silicon. Native Metal Whisper, GGUF/BYOM cleanup, and Apache-2.0 open source.",
      createdBy: "Created by Nicolás Jiménez (dotfn)",
      colProduct: "Dicta",
      colProjects: "dotfn projects",
      colCreator: "Creator",
      releasesLink: `Releases (${DICTA_TAG})`,
      tapLink: "Homebrew Tap",
      licenseLink: "Apache-2.0 License",
      stack: "macOS Apple Silicon · Tauri 2 + Metal Whisper · Apache-2.0",
    },
  },
};

export function detectLocale(languages: readonly string[]): Locale {
  for (const tag of languages) {
    const normalized = tag.trim().toLowerCase();
    if (normalized === "es" || normalized.startsWith("es-")) {
      return "es";
    }
    if (normalized === "en" || normalized.startsWith("en-")) {
      return "en";
    }
  }
  return "es";
}
