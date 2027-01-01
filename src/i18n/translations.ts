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
    about: string;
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
    anchorTargetLabel: string;
    anchorTargetHint: string;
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
    defaultTag: string;
    whisperSectionTitle: string;
    whisperSectionFooter: string;
    offer: string;
    offerTry: string;
    offerDismiss: string;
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
    providerLabel: string;
    providerHint: string;
    providerAria: string;
    providerInApp: string;
    providerExternal: string;
    providerRulesOnly: string;
    rulesOnlyFooter: string;
    customGgufLabel: string;
    customGgufDialogTitle: string;
    externalSectionTitle: string;
    externalSectionFooter: string;
    externalDetectBtn: string;
    externalDetecting: string;
    externalDetectedHint: string;
    externalNoneDetected: string;
    externalUrlLabel: string;
    externalUrlPlaceholder: string;
    externalTestBtn: string;
    externalModelLabel: string;
    externalModelAuto: string;
    externalModelLoadedTag: string;
    externalApiKeyLabel: string;
    externalApiKeyPlaceholder: string;
    externalConnected: (label: string, count: number) => string;
    externalUnreachable: string;
    modelsSectionTitle: string;
    modelsSectionFooter: string;
    deleteTooltip: (name: string, sizeMb: number) => string;
    confirmDeleteAria: (name: string, sizeMb: number) => string;
    catalog: Record<string, ModelCopy>;
    trySectionTitle: string;
    runTest: string;
    processing: string;
    samplePlaceholder: string;
    sampleDefault: string;
    sampleAria: string;
    glossaryTitle: string;
    glossaryHint: string;
    glossaryPlaceholder: string;
    glossaryAdd: string;
    glossaryEmpty: string;
    glossaryRemoveAria: (word: string) => string;
    technicalTermsLabel: string;
    technicalTermsHint: string;
    learnedTitle: string;
    learnedHint: string;
    learnedEmpty: string;
    learnedRemoveAria: (from: string) => string;
    sources: Record<CleanupSource, string>;
  };
  history: {
    emptyTitle: string;
    emptyHintHold: (cap: string) => string;
    emptyHintToggle: (cap: string) => string;
    sessionCount: (count: number) => string;
    originalPrefix: string;
    editAria: string;
    edit: string;
    saveLearning: string;
    cancelEdit: string;
    learnedNote: (count: number) => string;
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
    copiedNoField: string;
    readyReturnToField: string;
    errorFallback: string;
    micPermissionRequired: string;
    modelMissing: string;
    sttTimeout: string;
    minimalBarAria: (cap: string) => string;
  };
  about: {
    tagline: string;
    creatorSection: string;
    creatorFooter: string;
    location: string;
    role: string;
    bio: string;
    websiteLabel: string;
    emailLabel: string;
    detailsSection: string;
    updatesLabel: string;
    checkUpdates: string;
    checkingUpdates: string;
    upToDate: string;
    updateAvailable: (version: string) => string;
    installUpdate: (version: string) => string;
    installingUpdate: string;
    copyBrewUpgrade: string;
    channelLabels: Record<"homebrew" | "direct" | "dev", string>;
    installSourceLabel: string;
    privacyLabel: string;
    privacyValue: string;
    engineLabel: string;
    engineValue: string;
    stackLabel: string;
    stackValue: string;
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
      about: "About",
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
      modelMissing: "Speech model required",
      permissionsNeeded: "Permissions required",
      holdPrompt: (keyLabel) => `Hold ${keyLabel} in any app to dictate.`,
      togglePrompt: (keyLabel) => `Press ${keyLabel} in any app to start or stop.`,
      modelMissingHint: "Download a local speech model in Models to start dictating.",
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
      dictationLanguageHint: "The language you speak when dictating.",
      dictationLanguageAria: "Dictation language",
      auto: "Auto",
      indicatorSection: "Floating Indicator & Paste",
      idleIndicatorLabel: "Indicator when idle",
      idleIndicatorHint: "Hidden until you dictate, or a minimal bar at the bottom edge.",
      idleIndicatorAria: "Floating indicator when idle",
      hidden: "Hidden",
      minimalBar: "Minimal bar",
      autoPasteLabel: "Auto-paste at cursor",
      autoPasteHint: "Pastes with ⌘V and keeps your dictated text safe in clipboard.",
      anchorTargetLabel: "Keep original input on switch",
      anchorTargetHint: "If you switch windows or tabs just to read while dictating, Dicta returns to the original field or auto-pastes when you go back.",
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
      sectionTitle: "Speech Models",
      sectionFooter: "Downloaded once to Application Support and run locally on Apple Silicon.",
      recommended: "Recommended",
      defaultTag: "Default",
      whisperSectionTitle: "Alternative: Whisper",
      whisperSectionFooter: "Whisper is slower and heavier. It only helps if you dictate a lot of technical terms.",
      offer: "Dicta has a faster, lighter speech model: TinyASR (38 MB).",
      offerTry: "Try it",
      offerDismiss: "No, thanks",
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
          summary: "The lightest Whisper, and the least accurate.",
        },
        small: {
          name: "Whisper Small",
          summary: "Middle ground between speed and accuracy.",
        },
        "large-v3-turbo-q5_0": {
          name: "Whisper Large v3 Turbo",
          summary: "The most accurate Whisper for technical terms and names.",
        },
        "tinyasr-es-en": {
          name: "TinyASR",
          summary: "Fast and light, without the GPU. For English and Spanish.",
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
      providerLabel: "Cleanup engine",
      providerHint: "Rules are instant. A model also rewrites, but takes longer and can change the meaning.",
      providerAria: "Cleanup engine",
      providerInApp: "In-app",
      providerExternal: "Local server",
      providerRulesOnly: "Rules only",
      rulesOnlyFooter:
        "Instant and model-free. Removes fillers and words repeated by accident.",
      customGgufLabel: "Custom GGUF file (.gguf)",
      customGgufDialogTitle: "Select local GGUF model (.gguf)",
      externalSectionTitle: "Local or LAN Server (Ollama, LM Studio, MLX)",
      externalSectionFooter:
        "While connected to an external server, Dicta unloads its in-app GGUF from RAM so your machine never holds two models at once.",
      externalDetectBtn: "Detect",
      externalDetecting: "Scanning…",
      externalDetectedHint: "Running servers found on this Mac:",
      externalNoneDetected: "No local server detected on ports 11434, 1234, or 8080.",
      externalUrlLabel: "Server URL",
      externalUrlPlaceholder: "http://127.0.0.1:11434/v1 or LAN IP",
      externalTestBtn: "Connect",
      externalModelLabel: "Model",
      externalModelAuto: "Auto (loaded / first model)",
      externalModelLoadedTag: "In RAM",
      externalApiKeyLabel: "API key",
      externalApiKeyPlaceholder: "Optional (Bearer token for LAN/proxy)",
      externalConnected: (label, count) =>
        `${label} connected · ${count} model${count === 1 ? "" : "s"}`,
      externalUnreachable: "Could not reach server; falling back to local rules.",
      modelsSectionTitle: "Correction Models",
      modelsSectionFooter:
        "You download one yourself and Dicta runs it in-app with Metal. No Ollama, account or setup.",
      deleteTooltip: (name, sizeMb) => `Delete ${name} (${sizeMb} MB)`,
      confirmDeleteAria: (name, sizeMb) => `Confirm deleting ${name} (${sizeMb} MB)`,
      catalog: {
        "qwen2.5-0.5b-q4_k_m": {
          name: "Qwen2.5 0.5B",
          summary: "Almost instant. Removes fillers and fixes punctuation; long rewrites may stay unrepaired.",
        },
        "qwen2.5-1.5b-q4_k_m": {
          name: "Qwen2.5 1.5B",
          summary: "Recommended. Balanced Spanish/English correction with low latency.",
        },
        "qwen2.5-3b-q4_k_m": {
          name: "Qwen2.5 3B",
          summary: "Highest quality repairing false starts. Qwen Research license: non-commercial, include LICENSE and notice.",
        },
      },
      trySectionTitle: "Try Cleanup",
      runTest: "Test",
      processing: "Running…",
      samplePlaceholder: "Type or paste a rough transcript…",
      sampleDefault:
        "um, uh... let's meet tomorrow at two, actually at three in the office.Also check dotfn.dev",
      sampleAria: "Sample transcript for cleanup",
      glossaryTitle: "Custom words",
      glossaryHint: "Names, acronyms, or terms dictation and cleanup should recognize (up to 50).",
      glossaryPlaceholder: "Add a word or name…",
      glossaryAdd: "Add",
      glossaryEmpty: "No custom words yet.",
      glossaryRemoveAria: (word) => `Remove ${word}`,
      technicalTermsLabel: "Fix technical terms",
      technicalTermsHint: "Writes Qwen, merge, or GitHub when TinyASR hears something similar.",
      learnedTitle: "Learned corrections",
      learnedHint: "Applied deterministically before cleanup with zero latency.",
      learnedEmpty: "Edit any dictation in History to teach single-word fixes.",
      learnedRemoveAria: (from) => `Forget correction for ${from}`,
      sources: {
        local_model: "In-app model",
        local_model_missing: "Local cleanup",
        external_server: "Local server",
        external_server_unavailable: "Local fallback (server offline)",
        ollama: "Ollama (legacy)",
        deterministic: "Local ES/EN",
        raw: "Unchanged",
        drift_fallback: "Local cleanup (drift guard)",
        ollama_unavailable_fallback: "Local ES/EN fallback (legacy)",
      },
    },
    history: {
      emptyTitle: "No dictations yet",
      emptyHintHold: (cap) => `Hold ${cap} in any app to start dictating.`,
      emptyHintToggle: (cap) => `Press ${cap} in any app to start dictating.`,
      sessionCount: (count) => `This session (${count})`,
      originalPrefix: "Original:",
      editAria: "Edit this dictation and learn from it",
      edit: "Fix",
      saveLearning: "Learn",
      cancelEdit: "Cancel",
      learnedNote: (count) =>
        count > 0 ? `Learned ${count} replacement${count === 1 ? "" : "s"}.` : "No new replacements; the edit was saved.",
    },
    onboarding: {
      title: "Setup",
      headline: "Set up Dicta",
      subtitle: "Allow two macOS permissions while the speech model downloads.",
      permissionsSection: "Permissions",
      microphoneHint: "Captures audio locally while you dictate.",
      accessibilityHint: (keyLabel) =>
        `Listens for ${keyLabel} and pastes text at your cursor.`,
      enableInSettings: "Open Settings",
      request: "Allow",
      modelSection: "Speech Model",
      customBinButton: "Local .bin",
      testSection: "Quick Test",
      testFooter: (cap) =>
        `Click inside the field, hold ${cap}, dictate in English or Spanish, and release.`,
      testPlaceholder: "Your dictated text will appear here…",
      testAria: "Dictation test field",
      readyFooter: "Everything is ready to dictate in any app.",
      incompleteFooter: "You can finish remaining steps anytime in Settings.",
      startButton: "Start using Dicta",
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
      copiedNoField: "Copied · no active field",
      readyReturnToField: "Ready · Return to field (⌘V)",
      errorFallback: "Dictation error",
      micPermissionRequired: "Microphone permission required",
      modelMissing: "Speech model required",
      sttTimeout: "Transcription timed out",
      minimalBarAria: (cap) => `Dicta ready (${cap})`,
    },
    about: {
      tagline: "Local push-to-talk dictation for macOS Apple Silicon.",
      creatorSection: "Created by",
      creatorFooter: "Crafted independently under the dotfn personal brand.",
      location: "Mar del Plata, Argentina",
      role: "Full Stack Engineer · Design, code & AI",
      bio: "I design and engineer digital products end to end, with no middlemen. Focused on native software, thoughtful interfaces, and local-first AI.",
      websiteLabel: "dotfn.dev",
      emailLabel: "Email",
      detailsSection: "App Details",
      updatesLabel: "Updates",
      checkUpdates: "Check for updates",
      checkingUpdates: "Checking…",
      upToDate: "Up to date",
      updateAvailable: (v) => `v${v} available`,
      installUpdate: (v) => `Install v${v}`,
      installingUpdate: "Installing…",
      copyBrewUpgrade: "Copy brew upgrade",
      channelLabels: {
        homebrew: "Homebrew",
        direct: "Direct DMG",
        dev: "Local dev",
      },
      installSourceLabel: "Install channel",
      privacyLabel: "Privacy",
      privacyValue: "100% local · Zero audio saved or uploaded",
      engineLabel: "Inference",
      engineValue: "whisper.cpp + llama.cpp (Metal) · tinyasr (CPU)",
      stackLabel: "Built with",
      stackValue: "Tauri 2 · Rust · React",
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
      about: "Acerca de",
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
      modelMissing: "Falta un modelo de voz",
      permissionsNeeded: "Permisos pendientes",
      holdPrompt: (keyLabel) => `Mantén ${keyLabel} en cualquier app para dictar.`,
      togglePrompt: (keyLabel) => `Pulsa ${keyLabel} en cualquier app para iniciar o detener.`,
      modelMissingHint: "Descarga un modelo de voz local en Modelos para empezar.",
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
      dictationLanguageHint: "El idioma en que hablas al dictar.",
      dictationLanguageAria: "Idioma de dictado",
      auto: "Auto",
      indicatorSection: "Indicador flotante y pegado",
      idleIndicatorLabel: "Indicador en reposo",
      idleIndicatorHint: "Oculto hasta que dictes, o una barra mínima en el borde inferior.",
      idleIndicatorAria: "Indicador flotante en reposo",
      hidden: "Oculta",
      minimalBar: "Barra mínima",
      autoPasteLabel: "Pegar automáticamente",
      autoPasteHint: "Inserta con ⌘V y mantiene tu dictado seguro en el portapapeles.",
      anchorTargetLabel: "Mantener el campo al cambiar de vista",
      anchorTargetHint: "Si pasás a otra ventana o pestaña solo a leer mientras dictás, Dicta vuelve al campo original o pega al regresar.",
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
      sectionTitle: "Modelos de voz",
      sectionFooter:
        "Se descargan una sola vez en Application Support y corren en local en Apple Silicon.",
      recommended: "Recomendado",
      defaultTag: "Predeterminado",
      whisperSectionTitle: "Alternativa: Whisper",
      whisperSectionFooter: "Whisper es más lento y pesado. Solo ayuda si dictás muchos términos técnicos.",
      offer: "Dicta tiene un modelo de voz más rápido y liviano: TinyASR (38 MB).",
      offerTry: "Probarlo",
      offerDismiss: "No, gracias",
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
          summary: "El Whisper más liviano y el menos preciso.",
        },
        small: {
          name: "Whisper Small",
          summary: "Punto medio entre velocidad y precisión.",
        },
        "large-v3-turbo-q5_0": {
          name: "Whisper Large v3 Turbo",
          summary: "El Whisper más preciso con términos técnicos y nombres.",
        },
        "tinyasr-es-en": {
          name: "TinyASR",
          summary: "Rápido y liviano, sin usar la GPU. Para español e inglés.",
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
      providerLabel: "Motor de limpieza",
      providerHint: "Las reglas son instantáneas. Un modelo además reescribe, pero tarda más y puede cambiar el sentido.",
      providerAria: "Motor de limpieza",
      providerInApp: "En la app",
      providerExternal: "Servidor local",
      providerRulesOnly: "Solo reglas",
      rulesOnlyFooter:
        "Instantánea y sin modelo. Quita muletillas y palabras repetidas sin querer.",
      customGgufLabel: "Archivo GGUF propio (.gguf)",
      customGgufDialogTitle: "Seleccionar modelo local (.gguf)",
      externalSectionTitle: "Servidor local o en red (Ollama, LM Studio, MLX)",
      externalSectionFooter:
        "Mientras usás un servidor externo, Dicta libera su GGUF interno de la RAM para no cargar dos modelos a la vez.",
      externalDetectBtn: "Detectar",
      externalDetecting: "Buscando…",
      externalDetectedHint: "Servidores activos en tu Mac:",
      externalNoneDetected: "No se detectó servidor local en los puertos 11434, 1234 ni 8080.",
      externalUrlLabel: "URL del servidor",
      externalUrlPlaceholder: "http://127.0.0.1:11434/v1 o IP en tu red",
      externalTestBtn: "Conectar",
      externalModelLabel: "Modelo",
      externalModelAuto: "Automático (en RAM / primero)",
      externalModelLoadedTag: "En RAM",
      externalApiKeyLabel: "API key",
      externalApiKeyPlaceholder: "Opcional (Bearer token para red/proxy)",
      externalConnected: (label, count) =>
        `${label} conectado · ${count} modelo${count === 1 ? "" : "s"}`,
      externalUnreachable: "No se pudo conectar; se usarán reglas locales.",
      modelsSectionTitle: "Modelos de corrección",
      modelsSectionFooter:
        "Tú descargas uno y Dicta lo ejecuta dentro de la app con Metal. Sin Ollama, cuenta ni configuración.",
      deleteTooltip: (name, sizeMb) => `Eliminar ${name} (${sizeMb} MB)`,
      confirmDeleteAria: (name, sizeMb) => `Confirmar eliminación de ${name} (${sizeMb} MB)`,
      catalog: {
        "qwen2.5-0.5b-q4_k_m": {
          name: "Qwen2.5 0.5B",
          summary: "Casi instantáneo. Quita muletillas y corrige puntuación; reformulaciones largas pueden quedar sin reparar.",
        },
        "qwen2.5-1.5b-q4_k_m": {
          name: "Qwen2.5 1.5B",
          summary: "Recomendado. Buena corrección en español e inglés con latencia baja.",
        },
        "qwen2.5-3b-q4_k_m": {
          name: "Qwen2.5 3B",
          summary: "Máxima calidad reparando false starts. Licencia Qwen Research: uso no comercial, incluir LICENSE y notice.",
        },
      },
      trySectionTitle: "Probar limpieza",
      runTest: "Probar",
      processing: "Procesando…",
      samplePlaceholder: "Escribe o pega una transcripción de prueba…",
      sampleDefault:
        "eh, este... nos vemos mañana a las dos, mejor a las tres en la oficina.Además revisa dotfn.dev",
      sampleAria: "Texto de prueba para limpieza",
      glossaryTitle: "Palabras personalizadas",
      glossaryHint: "Nombres, siglas o términos que el dictado y la limpieza deben reconocer (hasta 50).",
      glossaryPlaceholder: "Agregar una palabra o nombre…",
      glossaryAdd: "Agregar",
      glossaryEmpty: "Todavía no hay palabras personalizadas.",
      glossaryRemoveAria: (word) => `Quitar ${word}`,
      technicalTermsLabel: "Corregir términos técnicos",
      technicalTermsHint: "Escribe Qwen, merge o GitHub cuando TinyASR oye algo parecido.",
      learnedTitle: "Correcciones aprendidas",
      learnedHint: "Se aplican antes de la limpieza, sin costo de latencia.",
      learnedEmpty: "Editá cualquier dictado en Historial para enseñar correcciones de una palabra.",
      learnedRemoveAria: (from) => `Olvidar corrección de ${from}`,
      sources: {
        local_model: "Modelo en la app",
        local_model_missing: "Limpieza local",
        external_server: "Servidor local",
        external_server_unavailable: "Reglas locales (servidor offline)",
        ollama: "Ollama (legado)",
        deterministic: "Local ES/EN",
        raw: "Sin cambios",
        drift_fallback: "Limpieza local (anti-deriva)",
        ollama_unavailable_fallback: "Fallback local ES/EN (legado)",
      },
    },
    history: {
      emptyTitle: "Todavía no hay dictados",
      emptyHintHold: (cap) => `Mantén ${cap} en cualquier app para empezar a dictar.`,
      emptyHintToggle: (cap) => `Pulsa ${cap} en cualquier app para empezar a dictar.`,
      sessionCount: (count) => `Esta sesión (${count})`,
      originalPrefix: "Original:",
      editAria: "Editar este dictado y aprender de él",
      edit: "Corregir",
      saveLearning: "Aprender",
      cancelEdit: "Cancelar",
      learnedNote: (count) =>
        count > 0
          ? `Se aprendió ${count} reemplazo${count === 1 ? "" : "s"}.`
          : "No hubo reemplazos nuevos; la edición se guardó.",
    },
    onboarding: {
      title: "Configuración",
      headline: "Configura Dicta",
      subtitle: "Autoriza dos permisos de macOS mientras se descarga el modelo de voz.",
      permissionsSection: "Permisos",
      microphoneHint: "Captura audio local mientras dictas.",
      accessibilityHint: (keyLabel) =>
        `Escucha ${keyLabel} y pega el texto donde esté el cursor.`,
      enableInSettings: "Abrir Ajustes",
      request: "Solicitar",
      modelSection: "Modelo de voz",
      customBinButton: "Archivo .bin",
      testSection: "Prueba rápida",
      testFooter: (cap) =>
        `Haz clic en el campo, mantén ${cap}, dicta en español o inglés y suelta.`,
      testPlaceholder: "Tu texto dictado aparecerá aquí…",
      testAria: "Campo de prueba de dictado",
      readyFooter: "Todo listo para dictar en cualquier aplicación.",
      incompleteFooter: "Puedes completar los pasos restantes desde Ajustes.",
      startButton: "Empezar a usar Dicta",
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
      copiedNoField: "Copiado · sin campo activo",
      readyReturnToField: "Listo · Volvé al campo (⌘V)",
      errorFallback: "Error en dictado",
      micPermissionRequired: "Falta permiso de Micrófono",
      modelMissing: "Falta un modelo de voz",
      sttTimeout: "Tiempo de espera agotado",
      minimalBarAria: (cap) => `Dicta listo (${cap})`,
    },
    about: {
      tagline: "Dictado local push-to-talk para macOS Apple Silicon.",
      creatorSection: "Creado por",
      creatorFooter: "Diseñado y desarrollado de forma independiente bajo la marca personal dotfn.",
      location: "Mar del Plata, Argentina",
      role: "Full Stack Engineer · Diseño, código e IA",
      bio: "Diseño y programo productos digitales de punta a punta, sin intermediarios. Foco en software nativo, interfaces cuidadas e IA local-first.",
      websiteLabel: "dotfn.dev",
      emailLabel: "Email",
      detailsSection: "Detalles",
      updatesLabel: "Actualizaciones",
      checkUpdates: "Buscar actualizaciones",
      checkingUpdates: "Buscando…",
      upToDate: "Al día",
      updateAvailable: (v) => `v${v} disponible`,
      installUpdate: (v) => `Instalar v${v}`,
      installingUpdate: "Instalando…",
      copyBrewUpgrade: "Copiar brew upgrade",
      channelLabels: {
        homebrew: "Homebrew",
        direct: "DMG directo",
        dev: "Build local",
      },
      installSourceLabel: "Origen de instalación",
      privacyLabel: "Privacidad",
      privacyValue: "100 % local · Sin audio en disco ni nube",
      engineLabel: "Motor",
      engineValue: "whisper.cpp + llama.cpp (Metal) · tinyasr (CPU)",
      stackLabel: "Construido con",
      stackValue: "Tauri 2 · Rust · React",
    },
  },
};
