import type { CleanupLevel } from "@/lib/cleanup";

export type Locale = "es" | "en";

export interface ModelRow {
  name: string;
  size: string;
  note: string;
  recommended?: boolean;
}

export interface LocalSpecRow {
  title: string;
  body: string;
  meta: string;
}

export interface QuickUtterance {
  id: string;
  label: string;
  raw: string;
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
    dotfnLabel: string;
  };
  hero: {
    eyebrow: string;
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
    modelError: string;
    modelDownloadHint: string;
    transcribeError: string;
    modeAria: string;
    holdMode: string;
    toggleMode: string;
    cleanupAria: string;
    cleanupLabels: Record<CleanupLevel, string>;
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
    rawPrefix: string;
    engineNoteIdle: string;
    engineNoteReady: (device: "webgpu" | "wasm") => string;
    preloadBtn: string;
    retryLoadBtn: string;
    preloadingBtn: (pct: number) => string;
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
  local: {
    heading: string;
    intro: string;
    rows: LocalSpecRow[];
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
    madeBy: string;
    stack: string;
  };
}

export const COPY: Record<Locale, LandingCopy> = {
  es: {
    meta: {
      title: "dicta — Dictado local push-to-talk para macOS",
      description:
        "Dictado local en tu Mac con Whisper nativo en Metal y limpieza con modelos GGUF en la app. Español e inglés desde el día 1, sin cuentas ni nube.",
    },
    nav: {
      skipToContent: "Ir al contenido",
      languageAria: "Idioma de la página",
      homeAria: "dicta, inicio",
      dotfnLabel: "dotfn.dev",
    },
    hero: {
      eyebrow: "macOS 14+ · Apple Silicon",
      headline: "Dictá en cualquier app. Todo en tu Mac.",
      lead: "Mantené fn, hablá en español o inglés y soltá. Whisper nativo en Metal y limpieza local con modelos GGUF dentro de la app, sin cuentas ni nube.",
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
      micUnavailable: "No se encontró micrófono",
      noSpeech: "No se detectó voz",
      modelError: "No se pudo descargar Whisper",
      modelDownloadHint:
        "No se pudo descargar Whisper Tiny (red o CDN bloqueado). Reintentá para dictar con micrófono.",
      transcribeError: "Error al transcribir el audio",
      modeAria: "Modo de activación",
      holdMode: "Mantener",
      toggleMode: "Alternar",
      cleanupAria: "Nivel de limpieza",
      cleanupLabels: {
        off: "Sin limpieza",
        light: "Suave",
        medium: "Media",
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
          id: "spanglish",
          label: "Build en Metal",
          raw: "mmm, dejemos el shader de Metal cacheado y subamos el release el lunes, digo el martes a la mañana",
        },
      ],
      copy: "Copiar",
      copied: "Copiado",
      clear: "Vaciar",
      rawPrefix: "Crudo:",
      engineNoteIdle:
        "Voz a texto real en tu navegador con runonweb (Whisper Tiny · WebGPU/WASM).",
      engineNoteReady: (device) =>
        `Whisper Tiny cargado en local (${device === "webgpu" ? "WebGPU" : "WASM"}) vía runonweb.`,
      preloadBtn: "Cargar Whisper ahora",
      retryLoadBtn: "Reintentar descarga",
      preloadingBtn: (pct) => `Cargando ${pct}%`,
    },
    showcase: {
      heading: "Nativa de macOS, sin ruido alrededor",
      intro:
        "Barra lateral full-bleed con vibrancia de macOS Tahoe, controles cápsula y temas claro y oscuro sincronizados con el sistema.",
      viewAria: "Vista de la aplicación dicta",
      themeAria: "Apariencia de la ventana",
      generalTab: "General",
      modelsTab: "Modelos",
      lightTheme: "Claro",
      darkTheme: "Oscuro",
      captionGeneral:
        "Atajo global fn / Globe, activación por mantener o alternar, idioma automático y control del HUD en reposo.",
      captionModels:
        "Descarga de modelos Whisper con progreso en vivo, selección activa, borrado con confirmación y soporte para archivos .bin propios.",
      altGeneral:
        "Ventana real de General en dicta para macOS mostrando atajo Fn / Globe, idioma de dictado e indicador flotante",
      altModels:
        "Ventana real de Modelos en dicta para macOS mostrando Whisper Base, Whisper Small recomendado y Whisper Large v3 Turbo",
    },
    local: {
      heading: "Todo corre en tu Mac",
      intro:
        "Construida en Tauri 2 para Apple Silicon. Tu voz y tus modelos viven en disco; ningún servidor recibe audio ni transcripciones.",
      rows: [
        {
          title: "Whisper nativo en Metal",
          body: "whisper.cpp compilado con aceleración GPU Metal y contexto cargado en memoria para responder en ~200 ms en español e inglés.",
          meta: "whisper.cpp · Metal",
        },
        {
          title: "Limpieza GGUF dentro de la app",
          body: "Descargás un modelo GGUF liviano desde la propia app cuando querés pulir muletillas. Sin cuenta, sin API keys y sin instalar Ollama.",
          meta: "GGUF in-app",
        },
        {
          title: "Push-to-talk global",
          body: "Funciona con fn / Globe (o Option, Command o Control derecha) encima de cualquier app, incluso en pantalla completa y sin robar el foco.",
          meta: "fn · ⌘V",
        },
        {
          title: "Dos permisos de macOS",
          body: "Micrófono para escuchar solo mientras mantenés la tecla y Accesibilidad para detectar el atajo global y pegar en el cursor.",
          meta: "Micrófono · Accesibilidad",
        },
      ],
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
        "En esta página corre Whisper Tiny en tu navegador con runonweb (WebGPU/WASM). En macOS, dicta corre whisper.cpp nativo en GPU Metal con modelos más precisos y menor latencia.",
      footnote:
        "Los modelos se guardan en Application Support y corren 100 % offline en Apple Silicon.",
    },
    access: {
      heading: "Próximamente para macOS",
      body: "Todavía estamos cerrando la firma y notarización del instalador .dmg para Apple Silicon. Dejanos tu mail si querés que te avisemos cuando salga el primer build público.",
      emailLabel: "Tu correo electrónico",
      emailPlaceholder: "vos@ejemplo.com",
      submitLabel: "Avisame",
      errorInvalid: "Ingresá un correo válido para registrar tu aviso.",
      successTitle: "Aviso guardado en este navegador.",
      successBody:
        "Todavía no conectamos un servidor de lista de espera para esta vista previa. Si querés asegurarte de recibir el .dmg, escribinos directo por mail.",
      mailtoLead: "¿Preferís escribir directo?",
      mailtoLabel: "hola@dotfn.dev",
      mailtoHref: "mailto:hola@dotfn.dev?subject=dicta%20para%20macOS",
      requirements: "Requiere macOS 14 o superior en Apple Silicon (M1–M4).",
    },
    footer: {
      madeBy: "Un producto de",
      stack: "macOS Apple Silicon · Tauri 2 + Metal Whisper",
    },
  },
  en: {
    meta: {
      title: "dicta — Local push-to-talk dictation for macOS",
      description:
        "Local dictation on your Mac with native Metal Whisper and in-app GGUF cleanup models. Spanish and English from day 1, with no account or cloud.",
    },
    nav: {
      skipToContent: "Skip to content",
      languageAria: "Page language",
      homeAria: "dicta home",
      dotfnLabel: "dotfn.dev",
    },
    hero: {
      eyebrow: "macOS 14+ · Apple Silicon",
      headline: "Dictate in any app. Everything stays on your Mac.",
      lead: "Hold fn, speak in Spanish or English, and release. Native Metal Whisper and in-app GGUF cleanup models, completely offline with no account.",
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
      micUnavailable: "No microphone found",
      noSpeech: "No speech detected",
      modelError: "Could not download Whisper",
      modelDownloadHint:
        "Whisper Tiny download failed (network or blocked CDN). Retry to dictate with your microphone.",
      transcribeError: "Could not transcribe audio",
      modeAria: "Activation mode",
      holdMode: "Hold",
      toggleMode: "Toggle",
      cleanupAria: "Cleanup level",
      cleanupLabels: {
        off: "Off",
        light: "Light",
        medium: "Medium",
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
          id: "metal",
          label: "Metal build",
          raw: "uh let's keep the Metal shader cached and ship the build on Friday, no wait make it Monday morning",
        },
      ],
      copy: "Copy",
      copied: "Copied",
      clear: "Clear",
      rawPrefix: "Raw:",
      engineNoteIdle:
        "Live browser speech-to-text powered by runonweb (Whisper Tiny · WebGPU/WASM).",
      engineNoteReady: (device) =>
        `Whisper Tiny loaded locally (${device === "webgpu" ? "WebGPU" : "WASM"}) via runonweb.`,
      preloadBtn: "Load Whisper now",
      retryLoadBtn: "Retry download",
      preloadingBtn: (pct) => `Loading ${pct}%`,
    },
    showcase: {
      heading: "Native to macOS, nothing extra",
      intro:
        "Full-bleed macOS Tahoe sidebar vibrancy, capsule controls, and light and dark themes synced to your Mac.",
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
    local: {
      heading: "Runs entirely on your Mac",
      intro:
        "Built with Tauri 2 for Apple Silicon. Audio and models stay on your drive; nothing is uploaded for transcription or cleanup.",
      rows: [
        {
          title: "Native Metal Whisper",
          body: "whisper.cpp compiled with Metal GPU acceleration and cached context in memory for ~200 ms response in Spanish and English.",
          meta: "whisper.cpp · Metal",
        },
        {
          title: "In-app GGUF cleanup",
          body: "Download a lightweight GGUF model inside the app when you want cleaner punctuation and filler removal. No account, no Ollama required.",
          meta: "In-app GGUF",
        },
        {
          title: "Global push-to-talk",
          body: "Works with fn / Globe (or Right Option, Command, or Control) over any app, including full-screen spaces, without stealing focus.",
          meta: "fn · ⌘V",
        },
        {
          title: "Two macOS permissions",
          body: "Microphone to capture voice only while dictating, and Accessibility to listen for the global shortcut and paste at your cursor.",
          meta: "Microphone · Accessibility",
        },
      ],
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
        "This page runs Whisper Tiny right in your browser with runonweb (WebGPU/WASM). On macOS, dicta runs native Metal whisper.cpp with larger models and lower latency.",
      footnote:
        "Models live in Application Support and run 100% offline on Apple Silicon.",
    },
    access: {
      heading: "Coming soon for macOS",
      body: "We are finishing code signing and notarization for the Apple Silicon .dmg installer. Leave your email to hear when the first public build ships.",
      emailLabel: "Email address",
      emailPlaceholder: "you@example.com",
      submitLabel: "Notify me",
      errorInvalid: "Enter a valid email address to save your request.",
      successTitle: "Saved locally in this browser.",
      successBody:
        "This preview does not connect to a waitlist backend yet. Email us directly to make sure you get the first public .dmg.",
      mailtoLead: "Prefer direct email?",
      mailtoLabel: "hola@dotfn.dev",
      mailtoHref: "mailto:hola@dotfn.dev?subject=dicta%20for%20macOS",
      requirements: "Requires macOS 14 or newer on Apple Silicon (M1–M4).",
    },
    footer: {
      madeBy: "Built by",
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
