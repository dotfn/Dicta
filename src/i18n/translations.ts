import type { CleanupSource, HotkeyChoice, ResolvedUiLanguage } from "../types";

export interface ModelCopy {
  name: string;
  summary: string;
}

export interface TranslationDict {
  langName: string;
  common: {
    dismiss: string;
    recheck: string;
    cancel: string;
    download: string;
    use: string;
    active: string;
    ready: string;
    choose: string;
    remove: string;
    openSettings: string;
    copy: string;
    copied: string;
    clear: string;
    none: string;
    authorized: string;
    pending: string;
    denied: string;
    restricted: string;
    requesting: string;
    requestPermission: string;
  };
  hotkeys: Record<HotkeyChoice, { label: string; cap: string }>;
  tabs: {
    general: string;
    stt: string;
    cleanup: string;
    history: string;
  };
  nav: {
    ariaLabel: string;
    openSidebar: string;
    closeSidebar: string;
    setupGuide: string;
  };
  status: {
    ready: string;
    listening: string;
    transcribing: string;
    cleaning: string;
    pasted: string;
    error: string;
    modelMissing: string;
    permissionsNeeded: string;
    holdPrompt: (keyLabel: string) => string;
    togglePrompt: (keyLabel: string) => string;
    modelMissingHint: string;
    permissionsNeededHint: string;
    openModels: string;
    openSetup: string;
  };
  general: {
    dictationSection: string;
    shortcutLabel: string;
    activationLabel: string;
    activationAria: string;
    hold: string;
    toggle: string;
    dictationLanguageLabel: string;
    dictationLanguageHint: string;
    dictationLanguageAria: string;
    auto: string;
    indicatorSection: string;
    idleIndicatorLabel: string;
    idleIndicatorHint: string;
    idleIndicatorAria: string;
    hidden: string;
    minimalBar: string;
    autoPasteLabel: string;
    autoPasteHint: string;
    appearanceSection: string;
    themeLabel: string;
    themeAria: string;
    system: string;
    light: string;
    dark: string;
    uiLanguageLabel: string;
    uiLanguageHintSystem: (resolvedName: string) => string;
    uiLanguageHintManual: string;
    uiLanguageAria: string;
    permissionsSection: string;
    microphoneLabel: string;
    microphoneHint: string;
    accessibilityLabel: string;
    accessibilityHint: string;
    globalShortcutLabel: string;
    shortcutListening: string;
    shortcutInactive: string;
  };
  models: {
    sectionTitle: string;
    sectionFooter: string;
    recommended: string;
    customSectionTitle: string;
    customFileLabel: string;
    dialogTitle: string;
    deleteTooltip: (name: string, sizeMb: number) => string;
    confirmDelete: string;
    confirmDeleteAria: (name: string, sizeMb: number) => string;
    confirmGroupAria: (name: string) => string;
    deleting: string;
    catalog: Record<string, ModelCopy>;
  };
  cleanup: {
    sectionTitle: string;
    levelLabel: string;
    levelHint: string;
    levelAria: string;
    off: string;
    light: string;
    medium: string;
    ollamaSectionTitle: string;
    detect: string;
    statusLabel: string;
    connected: string;
    modelCount: (count: number) => string;
    ollamaModelLabel: string;
    ollamaOfflineTitle: (url: string) => string;
    ollamaOfflineHintPrefix: string;
    trySectionTitle: string;
    runTest: string;
    processing: string;
    samplePlaceholder: string;
    sampleDefault: string;
    sampleAria: string;
    sources: Record<CleanupSource, string>;
  };
  history: {
    emptyTitle: string;
    emptyHintHold: (cap: string) => string;
    emptyHintToggle: (cap: string) => string;
    sessionCount: (count: number) => string;
    originalPrefix: string;
  };
  onboarding: {
    title: string;
    headline: string;
    subtitle: string;
    permissionsSection: string;
    microphoneHint: string;
    accessibilityHint: (keyLabel: string) => string;
    enableInSettings: string;
    request: string;
    modelSection: string;
    customBinButton: string;
    testSection: string;
    testFooter: (cap: string) => string;
    testPlaceholder: string;
    testAria: string;
    readyFooter: string;
    incompleteFooter: string;
    startButton: string;
    continueButton: string;
  };
  hud: {
    listening: string;
    transcribing: string;
    cleaning: string;
    pasted: string;
    pastedMs: (ms: number) => string;
    copied: string;
    copiedNoAccessibility: string;
    errorFallback: string;
    micPermissionRequired: string;
    modelMissing: string;
    sttTimeout: string;
    minimalBarAria: (cap: string) => string;
  };
}

export const translations: Record<ResolvedUiLanguage, TranslationDict> = {
  en: {
    langName: "English",
    common: {
      dismiss: "Dismiss",
      recheck: "Recheck",
      cancel: "Cancel",
      download: "Download",
      use: "Use",
      active: "Active",
      ready: "Ready",
      choose: "Choose…",
      remove: "Remove",
      openSettings: "Open Settings",
      copy: "Copy",
      copied: "Copied",
      clear: "Clear",
      none: "None",
      authorized: "Authorized",
      pending: "Pending",
      denied: "Denied",
      restricted: "Restricted",
      requesting: "Requesting…",
      requestPermission: "Allow Access",
    },
    hotkeys: {
      right_option: { label: "Right Option", cap: "⌥ R" },
      left_option: { label: "Left Option", cap: "⌥ L" },
      right_command: { label: "Right Command", cap: "⌘ R" },
      right_control: { label: "Right Control", cap: "⌃ R" },
      fn_key: { label: "Fn / Globe", cap: "fn" },
    },
    tabs: {
      general: "General",
      stt: "Models",
      cleanup: "Cleanup",
      history: "History",
    },
    nav: {
      ariaLabel: "Main navigation",
      openSidebar: "Open sidebar",
      closeSidebar: "Close sidebar",
      setupGuide: "Setup Guide",
    },
    status: {
      ready: "Ready to dictate",
      listening: "Listening",
      transcribing: "Transcribing",
      cleaning: "Cleaning text",
      pasted: "Pasted",
      error: "Check notice",
      modelMissing: "Whisper model required",
      permissionsNeeded: "Permissions required",
      holdPrompt: (keyLabel) => `Hold ${keyLabel} in any app to dictate.`,
      togglePrompt: (keyLabel) => `Press ${keyLabel} in any app to start or stop.`,
      modelMissingHint: "Download a local Whisper model in Models to start dictating.",
      permissionsNeededHint: "Allow Microphone and Accessibility below to enable global dictation.",
      openModels: "Open Models",
      openSetup: "Open Setup",
    },
    general: {
      dictationSection: "Dictation",
      shortcutLabel: "Shortcut",
      activationLabel: "Activation",
      activationAria: "Activation mode",
      hold: "Hold",
      toggle: "Toggle",
      dictationLanguageLabel: "Dictation language",
      dictationLanguageHint: "Spoken language recognized by Whisper.",
      dictationLanguageAria: "Dictation language",
      auto: "Auto",
      indicatorSection: "Floating Indicator & Paste",
      idleIndicatorLabel: "Indicator when idle",
      idleIndicatorHint: "Hidden until you dictate, or a minimal bar at the bottom edge.",
      idleIndicatorAria: "Floating indicator when idle",
      hidden: "Hidden",
      minimalBar: "Minimal bar",
      autoPasteLabel: "Auto-paste at cursor",
      autoPasteHint: "Pastes with ⌘V and restores your previous clipboard.",
      appearanceSection: "Appearance",
      themeLabel: "Theme",
      themeAria: "Interface theme",
      system: "System",
      light: "Light",
      dark: "Dark",
      uiLanguageLabel: "Interface language",
      uiLanguageHintSystem: (resolvedName) => `Follows macOS (${resolvedName}).`,
      uiLanguageHintManual: "Menus, settings, and floating indicator.",
      uiLanguageAria: "Interface language",
      permissionsSection: "macOS Permissions",
      microphoneLabel: "Microphone",
      microphoneHint: "Captures audio locally only while dictating.",
      accessibilityLabel: "Accessibility",
      accessibilityHint: "Listens for the global shortcut and pastes at cursor.",
      globalShortcutLabel: "Global shortcut",
      shortcutListening: "Active",
      shortcutInactive: "Inactive",
    },
    models: {
      sectionTitle: "Whisper Models",
      sectionFooter: "Downloaded once to Application Support and run locally on Apple Silicon.",
      recommended: "Recommended",
      customSectionTitle: "Custom Model",
      customFileLabel: "Local GGML file (.bin)",
      dialogTitle: "Select Whisper GGML file (.bin)",
      deleteTooltip: (name, sizeMb) => `Delete ${name} (${sizeMb} MB)`,
      confirmDelete: "Delete?",
      confirmDeleteAria: (name, sizeMb) => `Confirm deleting ${name} (${sizeMb} MB)`,
      confirmGroupAria: (name) => `Confirm deletion of ${name}`,
      deleting: "Deleting…",
      catalog: {
        base: {
          name: "Whisper Base",
          summary: "Fastest and lightweight. Good for quick tests.",
        },
        small: {
          name: "Whisper Small",
          summary: "Best balance of speed and accuracy for English and Spanish.",
        },
        "large-v3-turbo-q5_0": {
          name: "Whisper Large v3 Turbo",
          summary: "Highest accuracy for accents, names, and ES/EN switching.",
        },
      },
    },
    cleanup: {
      sectionTitle: "Automatic Cleanup",
      levelLabel: "Cleanup level",
      levelHint: "Light strips fillers; Medium also applies self-corrections.",
      levelAria: "Cleanup level",
      off: "Off",
      light: "Light",
      medium: "Medium",
      ollamaSectionTitle: "Local LLM (Ollama)",
      detect: "Check",
      statusLabel: "Status",
      connected: "Connected",
      modelCount: (count) => `${count} ${count === 1 ? "model" : "models"}`,
      ollamaModelLabel: "Model",
      ollamaOfflineTitle: (url) => `Ollama is not running at ${url}`,
      ollamaOfflineHintPrefix:
        "Built-in ES/EN cleanup runs instantly with zero latency. For local LLM cleanup, start Ollama and run",
      trySectionTitle: "Try Cleanup",
      runTest: "Test",
      processing: "Running…",
      samplePlaceholder: "Type or paste a rough transcript…",
      sampleDefault:
        "um, uh... let's meet tomorrow at two, actually at three in the office.Also check dotfn.dev",
      sampleAria: "Sample transcript for cleanup",
      sources: {
        ollama: "Ollama",
        deterministic: "Local ES/EN",
        raw: "Unchanged",
        drift_fallback: "Original (drift guard)",
        ollama_unavailable_fallback: "Local ES/EN fallback",
      },
    },
    history: {
      emptyTitle: "No dictations yet",
      emptyHintHold: (cap) => `Hold ${cap} in any app to start dictating.`,
      emptyHintToggle: (cap) => `Press ${cap} in any app to start dictating.`,
      sessionCount: (count) => `This session (${count})`,
      originalPrefix: "Original:",
    },
    onboarding: {
      title: "Setup",
      headline: "Set up dicta",
      subtitle: "Allow two macOS permissions and pick a local Whisper model.",
      permissionsSection: "Permissions",
      microphoneHint: "Captures audio locally while you dictate.",
      accessibilityHint: (keyLabel) =>
        `Listens for ${keyLabel} and pastes text at your cursor.`,
      enableInSettings: "Open Settings",
      request: "Allow",
      modelSection: "Whisper Model",
      customBinButton: "Local .bin",
      testSection: "Quick Test",
      testFooter: (cap) =>
        `Click inside the field, hold ${cap}, dictate in English or Spanish, and release.`,
      testPlaceholder: "Your dictated text will appear here…",
      testAria: "Dictation test field",
      readyFooter: "Everything is ready to dictate in any app.",
      incompleteFooter: "You can finish remaining steps anytime in Settings.",
      startButton: "Start using dicta",
      continueButton: "Continue to Settings",
    },
    hud: {
      listening: "Listening",
      transcribing: "Transcribing",
      cleaning: "Cleaning",
      pasted: "Pasted",
      pastedMs: (ms) => `Pasted · ${ms} ms`,
      copied: "Copied to clipboard",
      copiedNoAccessibility: "Copied · enable Accessibility",
      errorFallback: "Dictation error",
      micPermissionRequired: "Microphone permission required",
      modelMissing: "Whisper model required",
      sttTimeout: "Transcription timed out",
      minimalBarAria: (cap) => `dicta ready (${cap})`,
    },
  },
  es: {
    langName: "Español",
    common: {
      dismiss: "Cerrar",
      recheck: "Comprobar",
      cancel: "Cancelar",
      download: "Descargar",
      use: "Usar",
      active: "Activo",
      ready: "Listo",
      choose: "Elegir…",
      remove: "Quitar",
      openSettings: "Abrir Ajustes",
      copy: "Copiar",
      copied: "Copiado",
      clear: "Vaciar",
      none: "Ninguno",
      authorized: "Autorizado",
      pending: "Pendiente",
      denied: "Denegado",
      restricted: "Restringido",
      requesting: "Solicitando…",
      requestPermission: "Solicitar permiso",
    },
    hotkeys: {
      right_option: { label: "Option derecha", cap: "⌥ Der" },
      left_option: { label: "Option izquierda", cap: "⌥ Izq" },
      right_command: { label: "Command derecha", cap: "⌘ Der" },
      right_control: { label: "Control derecha", cap: "⌃ Der" },
      fn_key: { label: "Fn / Globe", cap: "fn" },
    },
    tabs: {
      general: "General",
      stt: "Modelos",
      cleanup: "Limpieza",
      history: "Historial",
    },
    nav: {
      ariaLabel: "Navegación principal",
      openSidebar: "Abrir barra lateral",
      closeSidebar: "Cerrar barra lateral",
      setupGuide: "Guía de inicio",
    },
    status: {
      ready: "Listo para dictar",
      listening: "Escuchando",
      transcribing: "Transcribiendo",
      cleaning: "Limpiando texto",
      pasted: "Pegado",
      error: "Revisar aviso",
      modelMissing: "Falta modelo Whisper",
      permissionsNeeded: "Permisos pendientes",
      holdPrompt: (keyLabel) => `Mantén ${keyLabel} en cualquier app para dictar.`,
      togglePrompt: (keyLabel) => `Pulsa ${keyLabel} en cualquier app para iniciar o detener.`,
      modelMissingHint: "Descarga un modelo Whisper local en Modelos para empezar.",
      permissionsNeededHint: "Autoriza Micrófono y Accesibilidad abajo para dictar en cualquier app.",
      openModels: "Abrir Modelos",
      openSetup: "Abrir Guía",
    },
    general: {
      dictationSection: "Dictado",
      shortcutLabel: "Atajo",
      activationLabel: "Activación",
      activationAria: "Modo de activación",
      hold: "Mantener",
      toggle: "Alternar",
      dictationLanguageLabel: "Idioma de dictado",
      dictationLanguageHint: "Idioma hablado que reconoce Whisper.",
      dictationLanguageAria: "Idioma de dictado",
      auto: "Auto",
      indicatorSection: "Indicador flotante y pegado",
      idleIndicatorLabel: "Indicador en reposo",
      idleIndicatorHint: "Oculto hasta que dictes, o una barra mínima en el borde inferior.",
      idleIndicatorAria: "Indicador flotante en reposo",
      hidden: "Oculta",
      minimalBar: "Barra mínima",
      autoPasteLabel: "Pegar automáticamente",
      autoPasteHint: "Inserta con ⌘V y restaura tu portapapeles anterior.",
      appearanceSection: "Apariencia",
      themeLabel: "Tema",
      themeAria: "Tema de la interfaz",
      system: "Sistema",
      light: "Claro",
      dark: "Oscuro",
      uiLanguageLabel: "Idioma de la interfaz",
      uiLanguageHintSystem: (resolvedName) => `Sigue a macOS (${resolvedName}).`,
      uiLanguageHintManual: "Menús, ajustes e indicador flotante.",
      uiLanguageAria: "Idioma de la interfaz",
      permissionsSection: "Permisos de macOS",
      microphoneLabel: "Micrófono",
      microphoneHint: "Captura audio local solo mientras dictas.",
      accessibilityLabel: "Accesibilidad",
      accessibilityHint: "Escucha el atajo global y pega el texto en el cursor.",
      globalShortcutLabel: "Atajo global",
      shortcutListening: "Activo",
      shortcutInactive: "Inactivo",
    },
    models: {
      sectionTitle: "Modelos Whisper",
      sectionFooter:
        "Se descargan una sola vez en Application Support y corren en local en Apple Silicon.",
      recommended: "Recomendado",
      customSectionTitle: "Modelo personalizado",
      customFileLabel: "Archivo GGML (.bin)",
      dialogTitle: "Seleccionar archivo GGML (.bin)",
      deleteTooltip: (name, sizeMb) => `Eliminar ${name} (${sizeMb} MB)`,
      confirmDelete: "¿Eliminar?",
      confirmDeleteAria: (name, sizeMb) => `Confirmar eliminación de ${name} (${sizeMb} MB)`,
      confirmGroupAria: (name) => `Confirmar eliminación de ${name}`,
      deleting: "Eliminando…",
      catalog: {
        base: {
          name: "Whisper Base",
          summary: "El más rápido y liviano. Ideal para probar.",
        },
        small: {
          name: "Whisper Small",
          summary: "Mejor equilibrio entre velocidad y precisión en español e inglés.",
        },
        "large-v3-turbo-q5_0": {
          name: "Whisper Large v3 Turbo",
          summary: "Máxima precisión en acentos, nombres propios y cambio ES/EN.",
        },
      },
    },
    cleanup: {
      sectionTitle: "Limpieza automática",
      levelLabel: "Nivel de limpieza",
      levelHint: "Suave quita muletillas; Media aplica también autocorrecciones.",
      levelAria: "Nivel de limpieza",
      off: "Desactivada",
      light: "Suave",
      medium: "Media",
      ollamaSectionTitle: "Ollama local (opcional)",
      detect: "Comprobar",
      statusLabel: "Estado",
      connected: "Conectado",
      modelCount: (count) => `${count} ${count === 1 ? "modelo" : "modelos"}`,
      ollamaModelLabel: "Modelo",
      ollamaOfflineTitle: (url) => `Ollama no está corriendo en ${url}`,
      ollamaOfflineHintPrefix:
        "La limpieza determinista ES/EN funciona al instante sin latencia. Para usar LLM local, inicia Ollama y ejecuta",
      trySectionTitle: "Probar limpieza",
      runTest: "Probar",
      processing: "Procesando…",
      samplePlaceholder: "Escribe o pega una transcripción de prueba…",
      sampleDefault:
        "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina.Además revisa dotfn.dev",
      sampleAria: "Texto de prueba para limpieza",
      sources: {
        ollama: "Ollama",
        deterministic: "Local ES/EN",
        raw: "Sin cambios",
        drift_fallback: "Original (anti-deriva)",
        ollama_unavailable_fallback: "Fallback local ES/EN",
      },
    },
    history: {
      emptyTitle: "Todavía no hay dictados",
      emptyHintHold: (cap) => `Mantén ${cap} en cualquier app para empezar a dictar.`,
      emptyHintToggle: (cap) => `Pulsa ${cap} en cualquier app para empezar a dictar.`,
      sessionCount: (count) => `Esta sesión (${count})`,
      originalPrefix: "Original:",
    },
    onboarding: {
      title: "Configuración",
      headline: "Configura dicta",
      subtitle: "Autoriza dos permisos de macOS y elige un modelo Whisper local.",
      permissionsSection: "Permisos",
      microphoneHint: "Captura audio local mientras dictas.",
      accessibilityHint: (keyLabel) =>
        `Escucha ${keyLabel} y pega el texto donde esté el cursor.`,
      enableInSettings: "Abrir Ajustes",
      request: "Solicitar",
      modelSection: "Modelo Whisper",
      customBinButton: "Archivo .bin",
      testSection: "Prueba rápida",
      testFooter: (cap) =>
        `Haz clic en el campo, mantén ${cap}, dicta en español o inglés y suelta.`,
      testPlaceholder: "Tu texto dictado aparecerá aquí…",
      testAria: "Campo de prueba de dictado",
      readyFooter: "Todo listo para dictar en cualquier aplicación.",
      incompleteFooter: "Puedes completar los pasos restantes desde Ajustes.",
      startButton: "Empezar a usar dicta",
      continueButton: "Continuar a Ajustes",
    },
    hud: {
      listening: "Escuchando",
      transcribing: "Transcribiendo",
      cleaning: "Limpiando",
      pasted: "Pegado",
      pastedMs: (ms) => `Pegado · ${ms} ms`,
      copied: "Copiado al portapapeles",
      copiedNoAccessibility: "Copiado · activa Accesibilidad",
      errorFallback: "Error en dictado",
      micPermissionRequired: "Falta permiso de Micrófono",
      modelMissing: "Falta modelo Whisper",
      sttTimeout: "Tiempo de espera agotado",
      minimalBarAria: (cap) => `dicta listo (${cap})`,
    },
  },
};
