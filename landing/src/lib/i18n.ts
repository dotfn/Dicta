export type Locale = "es" | "en";

export type HudDemoPhase =
  | "minimal_bar"
  | "recording"
  | "transcribing"
  | "cleaning"
  | "done";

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
    windowAlt: string;
    hudCaption: string;
  };
  flow: {
    heading: string;
    intro: string;
    phaseGroupAria: string;
    phases: Record<
      HudDemoPhase,
      {
        tab: string;
        hudLabel: string;
        summary: string;
      }
    >;
    sampleBeforeLabel: string;
    sampleAfterLabel: string;
    sampleBefore: string;
    sampleAfter: string;
    sampleNote: string;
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
    colModel: string;
    colSize: string;
    rows: ModelRow[];
    screenshotAlt: string;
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
      secondaryCta: "Probar el HUD",
      statusNote: "Próximamente · sin DMG público todavía",
      windowAlt:
        "Ventana de General de dicta en macOS mostrando el atajo Fn / Globe, activación por mantener, idioma automático y control del indicador flotante",
      hudCaption: "Oculta en reposo; solo aparece mientras dictás.",
    },
    flow: {
      heading: "Un atajo, sin salir de donde escribís",
      intro:
        "El indicador queda oculto por defecto (o reducido a una barra mínima en el borde inferior). Al apretar fn se activa, transcribe en tu GPU y pega el texto en el cursor.",
      phaseGroupAria: "Estados del indicador flotante HUD",
      phases: {
        minimal_bar: {
          tab: "Barra mínima",
          hudLabel: "dicta listo (fn)",
          summary:
            "En reposo podés dejar el HUD oculto o como una línea discreta de 44×6 px en el borde inferior.",
        },
        recording: {
          tab: "Escuchando",
          hudLabel: "Escuchando",
          summary:
            "Mientras mantenés fn / Globe, CoreAudio captura tu voz a 16 kHz con medidor acústico real en vivo.",
        },
        transcribing: {
          tab: "Transcribiendo",
          hudLabel: "Transcribiendo",
          summary:
            "Al soltar la tecla, whisper.cpp en Metal transcribe en español, inglés o mezcla de ambos en ~200 ms.",
        },
        cleaning: {
          tab: "Limpiando",
          hudLabel: "Limpiando",
          summary:
            "Un modelo GGUF local opcional saca muletillas y aplica autocorrecciones con guardia anti-deriva.",
        },
        done: {
          tab: "Pegado",
          hudLabel: "Pegado · 280 ms",
          summary:
            "Envía ⌘V en la app activa y vuelve a dejar tu portapapeles exactamente como estaba antes.",
        },
      },
      sampleBeforeLabel: "Dictado crudo",
      sampleAfterLabel: "Pegado en el cursor",
      sampleBefore:
        "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina. Además revisá dotfn.dev",
      sampleAfter:
        "Nos vemos mañana a las tres en la oficina. Además revisá dotfn.dev.",
      sampleNote:
        "Si la limpieza detecta desvío o está apagada, dicta pega la transcripción directa sin inventar contenido.",
    },
    local: {
      heading: "Todo corre en tu Mac",
      intro:
        "Construida en Tauri 2 para Apple Silicon. Tu voz y tus modelos viven en disco; ningún servidor recibe audio ni transcripciones.",
      rows: [
        {
          title: "Whisper nativo en Metal",
          body: "whisper.cpp compilado con aceleración GPU Metal y el contexto cargado en memoria para responder rápido en español e inglés.",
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
      colModel: "Modelo",
      colSize: "Peso",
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
      screenshotAlt:
        "Vista de Modelos de dicta en macOS con Whisper Base, Whisper Small recomendado y activo, Whisper Large v3 Turbo y selector de archivo GGML",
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
      secondaryCta: "Try the HUD",
      statusNote: "Coming soon · no public DMG yet",
      windowAlt:
        "dicta General settings window on macOS showing Fn / Globe shortcut, hold activation, automatic language detection, and floating indicator controls",
      hudCaption: "Hidden when idle; appears only while you dictate.",
    },
    flow: {
      heading: "One key, right where you type",
      intro:
        "The floating indicator stays hidden by default (or shrinks to a minimal bar at the bottom edge). Hold fn to record, transcribe on your GPU, and paste at the cursor.",
      phaseGroupAria: "Floating HUD indicator states",
      phases: {
        minimal_bar: {
          tab: "Minimal bar",
          hudLabel: "dicta ready (fn)",
          summary:
            "Keep the HUD hidden while idle, or show a quiet 44×6 px bar along the bottom edge.",
        },
        recording: {
          tab: "Listening",
          hudLabel: "Listening",
          summary:
            "While holding fn / Globe, CoreAudio captures 16 kHz audio locally with a live acoustic waveform.",
        },
        transcribing: {
          tab: "Transcribing",
          hudLabel: "Transcribing",
          summary:
            "Release the key and native Metal whisper.cpp transcribes Spanish, English, or mixed speech in ~200 ms.",
        },
        cleaning: {
          tab: "Cleaning",
          hudLabel: "Cleaning",
          summary:
            "An optional in-app GGUF model trims fillers and applies self-corrections behind a drift guard.",
        },
        done: {
          tab: "Pasted",
          hudLabel: "Pasted · 280 ms",
          summary:
            "Pastes into the active app with ⌘V and restores your previous clipboard right after.",
        },
      },
      sampleBeforeLabel: "Raw dictation",
      sampleAfterLabel: "Pasted at cursor",
      sampleBefore:
        "um, uh... let's meet tomorrow at two, actually at three at the office. Also check dotfn.dev",
      sampleAfter:
        "Let's meet tomorrow at three at the office. Also check dotfn.dev.",
      sampleNote:
        "If cleanup detects drift or is turned off, dicta pastes the raw transcript without inventing words.",
    },
    local: {
      heading: "Runs entirely on your Mac",
      intro:
        "Built with Tauri 2 for Apple Silicon. Audio and models stay on your drive; nothing is uploaded for transcription or cleanup.",
      rows: [
        {
          title: "Native Metal Whisper",
          body: "whisper.cpp compiled with Metal GPU acceleration and cached context in memory for fast Spanish and English recognition.",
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
      colModel: "Model",
      colSize: "Size",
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
      screenshotAlt:
        "dicta Models screen on macOS showing Whisper Base, recommended active Whisper Small, Whisper Large v3 Turbo, and custom GGML file selector",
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
