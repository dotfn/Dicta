import type { CleanupLevel, CleanupSource } from "@/lib/cleanup";
import type { DictationLanguage } from "@/lib/pipeline/sttSanitize";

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
    byDotfn: string;
    links: {
      craft: string;
      app: string;
      models: string;
      creator: string;
    };
    accessCta: string;
  };
  hero: {
    pillLead: string;
    pillTail: string;
    headline: string;
    lead: string;
    primaryCta: string;
    secondaryCta: string;
    statusNote: string;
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
    lightTheme: string;
    darkTheme: string;
    captionGeneral: string;
    captionModels: string;
    altGeneral: string;
    altModels: string;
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
    bio: string;
    projectsAria: string;
    visitLabel: string;
    caseLabel: string;
    projects: CreatorProject[];
  };
  access: {
    heading: string;
    body: string;
    emailLabel: string;
    emailPlaceholder: string;
    submitLabel: string;
    errorInvalid: string;
    successTitle: string;
    successBody: string;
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
    stack: string;
  };
}

export const COPY: Record<Locale, LandingCopy> = {
  es: {
    meta: {
      title: "dicta — Dictado local push-to-talk para macOS · por dotfn",
      description:
        "Dictado local en tu Mac con Whisper nativo en Metal y limpieza con modelos GGUF dentro de la app. Creado por Nicolás Jiménez (dotfn).",
    },
    nav: {
      skipToContent: "Ir al contenido",
      languageAria: "Idioma de la página",
      homeAria: "dicta, inicio",
      byDotfn: "por dotfn",
      links: {
        craft: "Arquitectura",
        app: "App nativa",
        models: "Modelos",
        creator: "Proyectos",
      },
      accessCta: "Acceso Mac",
    },
    hero: {
      pillLead: "macOS 14+ · Apple Silicon",
      pillTail: "Creado por dotfn",
      headline: "Dictado local para tu Mac",
      lead: "Mantené fn, hablá en español o inglés y soltá. Whisper nativo en Metal y limpieza GGUF en disco, sin cuentas ni nube.",
      primaryCta: "Avisame cuando salga",
      secondaryCta: "Ver la app nativa",
      statusNote: "Próximamente · sin DMG público todavía",
    },
    workspace: {
      regionAria: "Espacio interactivo de dictado con dicta",
      docTitle: "Notas — dicta",
      docPlaceholder: "Hacé clic acá, mantené fn y dictá con tu micrófono…",
      docAria: "Nota editable donde se inserta el dictado",
      initialNote: "Revisar el build firmado de macOS antes del viernes.",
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
          id: "build-check",
          label: "Build v1.2",
          raw: "mmm, necesito revisar este documento y el el build v1.2 en tauri.conf.json",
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
        "Cada pieza resuelve una etapa concreta del pipeline en tu Mac: captura, transcripción en Metal, limpieza local e inserción limpia.",
      pipelineCard: {
        title: "Un atajo global, de tu voz al cursor",
        body: "Tocá cada paso para ver qué pasa cuando mantenés fn y soltás encima de cualquier aplicación.",
        stepsAria: "Etapas del pipeline de dictado",
        steps: [
          {
            short: "Captura",
            title: "CoreAudio a 16 kHz mono",
            metric: "fn / Globe",
            detail:
              "Escucha solo mientras mantenés la tecla. El HUD aparece sin robar el foco con medidor acústico real.",
          },
          {
            short: "Metal",
            title: "whisper.cpp en GPU Apple Silicon",
            metric: "~200 ms",
            detail:
              "Contexto Whisper cacheado en memoria para transcribir español, inglés o mezcla de ambos sin subir audio.",
          },
          {
            short: "GGUF",
            title: "Limpieza local dentro de la app",
            metric: "Sin Ollama",
            detail:
              "Modelos GGUF livianos descargables en la app quitan muletillas y autocorrecciones con guardia anti-deriva.",
          },
          {
            short: "Pegado",
            title: "Inserción con ⌘V y restauración",
            metric: "Portapapeles intacto",
            detail:
              "Pega en el cursor de la app activa y restaura automáticamente lo que tenías copiado antes.",
          },
        ],
      },
      orbitCard: {
        title: "Bilingüe y nativa desde el día 1",
        body: "Español e inglés sin fricción, aceleración Metal, limpieza GGUF integrada y solo Micrófono + Accesibilidad.",
      },
      diskCard: {
        title: "Todo vive en tu disco",
        body: "Sin cuentas, sin API keys ni suscripciones. Los modelos se bajan una sola vez en Application Support.",
        networkLabel: "Audio enviado a nube",
      },
      cleanupCard: {
        title: "Limpieza y controles a medida",
        body: "Cambiá intensidad en caliente: Suave quita muletillas; Media resuelve autocorrecciones sin inventar texto.",
        autoPasteLabel: "Pegar automáticamente (⌘V)",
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
        "Barra lateral full-bleed con vibrancia de macOS Tahoe, controles cápsula y temas claro y oscuro sincronizados con tu Mac.",
      viewAria: "Vista de la aplicación dicta",
      themeAria: "Apariencia de la ventana",
      generalTab: "General",
      modelsTab: "Modelos",
      lightTheme: "Claro",
      darkTheme: "Oscuro",
      captionGeneral:
        "Atajo global fn / Globe, activación por mantener o alternar, idioma automático y control del HUD en reposo.",
      captionModels:
        "Descarga de modelos Whisper con progreso en vivo, selección activa, borrado con confirmación y archivos .bin propios.",
      altGeneral:
        "Ventana real de General en dicta para macOS mostrando atajo Fn / Globe, idioma de dictado e indicador flotante",
      altModels:
        "Ventana real de Modelos en dicta para macOS mostrando Whisper Base, Whisper Small recomendado y Whisper Large v3 Turbo",
    },
    models: {
      heading: "Modelos en tu disco, a elección",
      intro:
        "Bajás el modelo una sola vez desde la app según cuánta RAM y precisión querés. También podés cargar tu propio archivo GGML.",
      recommended: "Recomendado",
      tableAria: "Catálogo de modelos locales en dicta",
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
          note: "Máxima precisión en acentos, nombres propios y cambio ES/EN.",
        },
        {
          name: "Modelo GGUF de limpieza",
          size: "In-app",
          note: "Descarga opcional dentro de la app para sacar muletillas y pulir puntuación.",
        },
        {
          name: "Archivo GGML (.bin) propio",
          size: "Local",
          note: "Elegí cualquier modelo local compatible desde el disco.",
        },
      ],
      webEngineNote:
        "En esta página podés correr Whisper Base, Small o Large v3 Turbo directo en tu navegador vía runonweb (WebGPU/WASM). En macOS, dicta corre whisper.cpp nativo en GPU Metal con menor latencia.",
      footnote:
        "Los modelos se guardan en Application Support y corren 100 % offline en Apple Silicon.",
    },
    creator: {
      heading: "Parte del ecosistema dotfn",
      intro:
        "dicta comparte diseño, criterio local-first y herramientas nativas con el resto de los productos que armé y publiqué.",
      location: "Mar del Plata, Argentina",
      bio: "Full Stack Engineer con formación en diseño multimedial y UX. Construyo productos web y apps nativas para macOS de punta a punta, sin handoff.",
      projectsAria: "Otros productos construidos por Nicolás Jiménez (dotfn)",
      visitLabel: "Abrir sitio",
      caseLabel: "Ver caso",
      projects: [
        {
          id: "lumus-control",
          name: "lumus-control",
          year: "2025",
          category: "Escritorio · Hermana visual de dicta",
          highlight: "Sin nube · UDP local",
          description:
            "Controlá tus lámparas WiZ desde la compu por UDP en red local, con habitación interactiva en 3D en Three.js y Tauri.",
          proof: ["Tauri + Three.js", "Mac, Win y Linux", "Open source"],
          icon: "/media/dotfn/lumus-control.png",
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
          icon: "/media/dotfn/dotphin.png",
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
          icon: "/media/dotfn/brewmenu.png",
          url: "https://brewmenu.vercel.app",
          caseUrl: "https://dotfn.dev/proyectos/brewmenu",
        },
        {
          id: "bondimdp",
          name: "BondiMDP",
          year: "2026",
          category: "Transporte público · Mar del Plata",
          highlight: "Ganador ATiCMA 2026",
          description:
            "Arribos de colectivos en tiempo real para 50 líneas y +500 paradas. 22.893 usuarios activos en 90 días, 100 % orgánico.",
          proof: ["22,9k usuarios", "Next.js PWA", "Google Play"],
          icon: "/media/dotfn/bondimdp.jpg",
          url: "https://bondimdp.com.ar",
          caseUrl: "https://dotfn.dev/proyectos/bondimdp",
        },
        {
          id: "dotfn-macroblank",
          name: "dotfn-macroblank",
          year: "2026",
          category: "Archivo editorial 3D",
          highlight: "79 discos catalogados",
          description:
            "Hojear 79 lanzamientos por su arte de tapa en una pila 3D interactiva con Next.js, View Transitions nativas y Web Audio.",
          proof: ["Pila 3D", "View Transitions", "Web Audio"],
          icon: "/media/dotfn/macroblank.png",
          url: "https://dotfn-macroblank.vercel.app",
          caseUrl: "https://dotfn.dev/proyectos/dotfn-macroblank",
        },
      ],
    },
    access: {
      heading: "Próximamente para macOS",
      body: "Estoy cerrando la firma y notarización del instalador .dmg para Apple Silicon. Dejame tu mail si querés que te avise cuando salga el primer build público.",
      emailLabel: "Tu correo electrónico",
      emailPlaceholder: "vos@ejemplo.com",
      submitLabel: "Avisame",
      errorInvalid: "Ingresá un correo válido para registrar tu aviso.",
      successTitle: "Aviso guardado en este navegador.",
      successBody:
        "Esta vista previa todavía no conecta a un backend de lista de espera. Si querés asegurarte de recibir el .dmg, escribime directo por mail.",
      mailtoLead: "¿Preferís escribir directo?",
      mailtoLabel: "dotfn.contact@gmail.com",
      mailtoHref: "mailto:dotfn.contact@gmail.com?subject=dicta%20para%20macOS",
      requirements: "Requiere macOS 14 o superior en Apple Silicon (M1–M4).",
    },
    footer: {
      tagline:
        "Dictado local push-to-talk para macOS Apple Silicon. Whisper en Metal y limpieza GGUF en tu disco.",
      createdBy: "Creado por Nicolás Jiménez (dotfn)",
      colProduct: "dicta",
      colProjects: "Proyectos de dotfn",
      colCreator: "Creador",
      stack: "macOS Apple Silicon · Tauri 2 + Metal Whisper",
    },
  },
  en: {
    meta: {
      title: "dicta — Local push-to-talk dictation for macOS · by dotfn",
      description:
        "Local dictation on your Mac with native Metal Whisper and in-app GGUF cleanup models. Built by Nicolás Jiménez (dotfn).",
    },
    nav: {
      skipToContent: "Skip to content",
      languageAria: "Page language",
      homeAria: "dicta home",
      byDotfn: "by dotfn",
      links: {
        craft: "Architecture",
        app: "Native app",
        models: "Models",
        creator: "Projects",
      },
      accessCta: "Mac access",
    },
    hero: {
      pillLead: "macOS 14+ · Apple Silicon",
      pillTail: "Built by dotfn",
      headline: "Local dictation for your Mac",
      lead: "Hold fn, speak in Spanish or English, and release. Native Metal Whisper and on-disk GGUF cleanup—no account, no cloud.",
      primaryCta: "Notify me for Mac",
      secondaryCta: "Inspect native app",
      statusNote: "Coming soon · no public DMG yet",
    },
    workspace: {
      regionAria: "Interactive dicta dictation workspace",
      docTitle: "Notes — dicta",
      docPlaceholder: "Click here, hold fn, and dictate with your microphone…",
      docAria: "Editable note where dictated text is inserted",
      initialNote: "Verify the signed macOS build before Friday.",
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
          label: "Build v1.2",
          raw: "uh I need to review the the v1.2 build in tauri.conf.json and U.S.A. notes",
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
        "Every stage runs natively on your Mac: audio capture, Metal transcription, local cleanup, and clean cursor paste.",
      pipelineCard: {
        title: "One global key, voice straight to cursor",
        body: "Select each stage to see what runs the moment you hold fn and release over any app.",
        stepsAria: "Dictation pipeline stages",
        steps: [
          {
            short: "Capture",
            title: "CoreAudio at 16 kHz mono",
            metric: "fn / Globe",
            detail:
              "Listens only while held. The floating HUD appears without stealing focus with a real acoustic waveform.",
          },
          {
            short: "Metal",
            title: "whisper.cpp on Apple Silicon GPU",
            metric: "~200 ms",
            detail:
              "Cached Whisper context in memory transcribes Spanish, English, or mixed speech without uploading audio.",
          },
          {
            short: "GGUF",
            title: "In-app local cleanup models",
            metric: "No Ollama",
            detail:
              "Optional lightweight GGUF models downloaded inside the app remove fillers and self-corrections behind a drift guard.",
          },
          {
            short: "Paste",
            title: "⌘V injection & clipboard restore",
            metric: "Clipboard preserved",
            detail:
              "Inserts right at the active cursor and restores whatever you had copied before.",
          },
        ],
      },
      orbitCard: {
        title: "Bilingual and native from day 1",
        body: "Seamless Spanish and English, Metal GPU speed, in-app GGUF cleanup, and just Microphone + Accessibility.",
      },
      diskCard: {
        title: "Everything stays on disk",
        body: "No account, no API keys, no subscriptions. Models download once into Application Support.",
        networkLabel: "Audio uploaded to cloud",
      },
      cleanupCard: {
        title: "Cleanup and controls tuned live",
        body: "Switch intensity anytime: Light trims fillers; Medium resolves self-corrections without inventing words.",
        autoPasteLabel: "Auto-paste at cursor (⌘V)",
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
      viewAria: "dicta desktop view",
      themeAria: "Window appearance",
      generalTab: "General",
      modelsTab: "Models",
      lightTheme: "Light",
      darkTheme: "Dark",
      captionGeneral:
        "Global fn / Globe shortcut, hold or toggle activation, auto language detection, and idle HUD mode.",
      captionModels:
        "In-app Whisper downloads with live progress, active selection, deletion confirmation, and custom .bin files.",
      altGeneral:
        "Real dicta General window on macOS showing Fn / Globe shortcut, dictation language, and floating indicator controls",
      altModels:
        "Real dicta Models window on macOS showing Whisper Base, recommended Whisper Small, and Whisper Large v3 Turbo",
    },
    models: {
      heading: "Local models, under your control",
      intro:
        "Download once from inside dicta depending on your RAM and accuracy needs, or point it at your own GGML file.",
      recommended: "Recommended",
      tableAria: "Local model catalog in dicta",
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
          note: "Highest accuracy for accents, proper nouns, and ES/EN switching.",
        },
        {
          name: "Local GGUF cleanup model",
          size: "In-app",
          note: "Optional in-app download for removing fillers and applying self-corrections.",
        },
        {
          name: "Custom GGML (.bin) file",
          size: "Local",
          note: "Bring any compatible local Whisper model from disk.",
        },
      ],
      webEngineNote:
        "This page runs Whisper Base, Small, or Large v3 Turbo right in your browser via runonweb (WebGPU/WASM). On macOS, dicta runs native Metal whisper.cpp with even lower latency.",
      footnote:
        "Models live in Application Support and run 100% offline on Apple Silicon.",
    },
    creator: {
      heading: "Part of the dotfn ecosystem",
      intro:
        "dicta shares its design language, local-first mindset, and native macOS craft with the other products I've shipped.",
      location: "Mar del Plata, Argentina",
      bio: "Full Stack Engineer with a multimedia design & UX background. Building web products and native macOS apps end-to-end with zero handoff.",
      projectsAria: "Other products shipped by Nicolás Jiménez (dotfn)",
      visitLabel: "Open site",
      caseLabel: "Case study",
      projects: [
        {
          id: "lumus-control",
          name: "lumus-control",
          year: "2025",
          category: "Desktop · Visual sibling of dicta",
          highlight: "No cloud · Local UDP",
          description:
            "Control WiZ smart lamps straight from your computer over local UDP with an interactive 3D room in Three.js and Tauri.",
          proof: ["Tauri + Three.js", "Mac, Win & Linux", "Open source"],
          icon: "/media/dotfn/lumus-control.png",
          url: "https://lumus-control.vercel.app",
          caseUrl: "https://dotfn.dev/en/proyectos/lumus-control",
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
          icon: "/media/dotfn/dotphin.png",
          url: "https://dotphin.vercel.app",
          caseUrl: "https://dotfn.dev/en/proyectos/dotphin",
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
          icon: "/media/dotfn/brewmenu.png",
          url: "https://brewmenu.vercel.app",
          caseUrl: "https://dotfn.dev/en/proyectos/brewmenu",
        },
        {
          id: "bondimdp",
          name: "BondiMDP",
          year: "2026",
          category: "Public transit · Mar del Plata",
          highlight: "ATiCMA 2026 Winner",
          description:
            "Real-time bus arrivals across 50 routes and 500+ stops. 22,893 active users in 90 days, 100% organic growth.",
          proof: ["22.9k users", "Next.js PWA", "Google Play"],
          icon: "/media/dotfn/bondimdp.jpg",
          url: "https://bondimdp.com.ar",
          caseUrl: "https://dotfn.dev/en/proyectos/bondimdp",
        },
        {
          id: "dotfn-macroblank",
          name: "dotfn-macroblank",
          year: "2026",
          category: "3D editorial archive",
          highlight: "79 releases archived",
          description:
            "Flip through 79 music releases by cover art in an interactive 3D stack with Next.js, native View Transitions, and Web Audio.",
          proof: ["3D stack", "View Transitions", "Web Audio"],
          icon: "/media/dotfn/macroblank.png",
          url: "https://dotfn-macroblank.vercel.app",
          caseUrl: "https://dotfn.dev/en/proyectos/dotfn-macroblank",
        },
      ],
    },
    access: {
      heading: "Coming soon for macOS",
      body: "I'm finishing code signing and notarization for the Apple Silicon .dmg installer. Leave your email to hear when the first public build ships.",
      emailLabel: "Email address",
      emailPlaceholder: "you@example.com",
      submitLabel: "Notify me",
      errorInvalid: "Enter a valid email address to save your request.",
      successTitle: "Saved locally in this browser.",
      successBody:
        "This preview does not connect to a waitlist backend yet. Email me directly to make sure you get the first public .dmg.",
      mailtoLead: "Prefer direct email?",
      mailtoLabel: "dotfn.contact@gmail.com",
      mailtoHref: "mailto:dotfn.contact@gmail.com?subject=dicta%20for%20macOS",
      requirements: "Requires macOS 14 or newer on Apple Silicon (M1–M4).",
    },
    footer: {
      tagline:
        "Local push-to-talk dictation for macOS Apple Silicon. Native Metal Whisper and on-disk GGUF cleanup.",
      createdBy: "Created by Nicolás Jiménez (dotfn)",
      colProduct: "dicta",
      colProjects: "dotfn projects",
      colCreator: "Creator",
      stack: "macOS Apple Silicon · Tauri 2 + Metal Whisper",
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
