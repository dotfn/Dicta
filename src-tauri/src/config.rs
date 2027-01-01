use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyChoice {
    RightOption,
    LeftOption,
    RightCommand,
    RightControl,
    FnKey,
}

pub const KEYCODE_FN: u16 = 63;
/// Apple Silicon / Magic Keyboard Globe (🌐) virtual keycode (`0xB3`).
pub const KEYCODE_GLOBE: u16 = 179;

impl HotkeyChoice {
    pub fn mac_keycode(self) -> u16 {
        match self {
            HotkeyChoice::RightOption => 61,
            HotkeyChoice::LeftOption => 58,
            HotkeyChoice::RightCommand => 54,
            HotkeyChoice::RightControl => 62,
            HotkeyChoice::FnKey => KEYCODE_FN,
        }
    }

    pub fn matches_mac_keycode(self, keycode: u16) -> bool {
        match self {
            HotkeyChoice::FnKey => keycode == KEYCODE_FN || keycode == KEYCODE_GLOBE,
            other => keycode == other.mac_keycode(),
        }
    }

    pub fn display_label(self) -> &'static str {
        self.display_label_for(ResolvedUiLanguage::Es)
    }

    pub fn display_label_for(self, lang: ResolvedUiLanguage) -> &'static str {
        match (lang, self) {
            (ResolvedUiLanguage::En, HotkeyChoice::RightOption) => "Right Option ⌥",
            (ResolvedUiLanguage::En, HotkeyChoice::LeftOption) => "Left Option ⌥",
            (ResolvedUiLanguage::En, HotkeyChoice::RightCommand) => "Right Command ⌘",
            (ResolvedUiLanguage::En, HotkeyChoice::RightControl) => "Right Control ⌃",
            (ResolvedUiLanguage::En, HotkeyChoice::FnKey) => "Fn / Globe 🌐",
            (ResolvedUiLanguage::Es, HotkeyChoice::RightOption) => "Option ⌥ derecha",
            (ResolvedUiLanguage::Es, HotkeyChoice::LeftOption) => "Option ⌥ izquierda",
            (ResolvedUiLanguage::Es, HotkeyChoice::RightCommand) => "Command ⌘ derecha",
            (ResolvedUiLanguage::Es, HotkeyChoice::RightControl) => "Control ⌃ derecha",
            (ResolvedUiLanguage::Es, HotkeyChoice::FnKey) => "Fn / Globe 🌐",
        }
    }

    pub fn short_cap(self) -> &'static str {
        self.short_cap_for(ResolvedUiLanguage::Es)
    }

    pub fn short_cap_for(self, lang: ResolvedUiLanguage) -> &'static str {
        match (lang, self) {
            (ResolvedUiLanguage::En, HotkeyChoice::RightOption) => "⌥ R",
            (ResolvedUiLanguage::En, HotkeyChoice::LeftOption) => "⌥ L",
            (ResolvedUiLanguage::En, HotkeyChoice::RightCommand) => "⌘ R",
            (ResolvedUiLanguage::En, HotkeyChoice::RightControl) => "⌃ R",
            (ResolvedUiLanguage::En, HotkeyChoice::FnKey) => "fn",
            (ResolvedUiLanguage::Es, HotkeyChoice::RightOption) => "⌥ Der",
            (ResolvedUiLanguage::Es, HotkeyChoice::LeftOption) => "⌥ Izq",
            (ResolvedUiLanguage::Es, HotkeyChoice::RightCommand) => "⌘ Der",
            (ResolvedUiLanguage::Es, HotkeyChoice::RightControl) => "⌃ Der",
            (ResolvedUiLanguage::Es, HotkeyChoice::FnKey) => "fn",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiLanguage {
    #[default]
    System,
    En,
    Es,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolvedUiLanguage {
    En,
    Es,
}

/// Resolves a list of preferred BCP-47 language tags (e.g. from macOS `NSLocale.preferredLanguages`)
/// into a supported UI language.
/// Rule: Spanish (`es`, `es-*`, `es_*`) resolves to `Es`; every other language (including `en-*`)
/// resolves to `En`.
pub fn resolve_language_from_tags<S: AsRef<str>>(tags: &[S]) -> ResolvedUiLanguage {
    if let Some(first) = tags.first() {
        let normalized = first.as_ref().trim().to_ascii_lowercase();
        if normalized == "es" || normalized.starts_with("es-") || normalized.starts_with("es_") {
            return ResolvedUiLanguage::Es;
        }
    }
    ResolvedUiLanguage::En
}

impl UiLanguage {
    pub fn resolve<S: AsRef<str>>(self, system_tags: &[S]) -> ResolvedUiLanguage {
        match self {
            UiLanguage::System => resolve_language_from_tags(system_tags),
            UiLanguage::En => ResolvedUiLanguage::En,
            UiLanguage::Es => ResolvedUiLanguage::Es,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerMode {
    Hold,
    Toggle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageChoice {
    Auto,
    Es,
    En,
}

impl LanguageChoice {
    pub fn whisper_code(self) -> Option<&'static str> {
        match self {
            LanguageChoice::Auto => None,
            LanguageChoice::Es => Some("es"),
            LanguageChoice::En => Some("en"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupIntensity {
    None,
    Light,
    Medium,
}

/// Mutually exclusive cleanup backend. Only ONE backend can be active at a time so
/// dicta never holds an in-app GGUF model in unified RAM while using an external
/// local server (Ollama / LM Studio / LAN) or rules-only mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CleanupProvider {
    /// Embedded GGUF model (downloaded in-app or user-picked `.gguf`) via Metal `llama-cpp-2`.
    #[default]
    InApp,
    /// OpenAI-compatible local or LAN server (Ollama, LM Studio, llama-server, MLX).
    ExternalServer,
    /// Zero-RAM deterministic ES/EN cleanup rules (< 1 ms).
    RulesOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HudIdleMode {
    #[default]
    Hidden,
    MinimalBar,
}

/// A user-approved word substitution learned from an edit in the History tab.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LearnedReplacement {
    pub from: String,
    pub to: String,
}

impl LearnedReplacement {
    pub fn normalize(&self) -> Option<Self> {
        let from = self.from.trim();
        let to = self.to.trim();
        if from.is_empty() || to.is_empty() || from.eq_ignore_ascii_case(to) {
            None
        } else {
            Some(Self {
                from: from.to_string(),
                to: to.to_string(),
            })
        }
    }
}

/// Hard ceilings: a long glossary slows Whisper prefill and makes the small
/// correction model over-apply terms that were never spoken.
pub const MAX_CUSTOM_WORDS: usize = 50;
pub const MAX_LEARNED_REPLACEMENTS: usize = 50;

/// Seed vocabulary for dicta's own workflow. Kept short so Whisper's
/// `initial_prompt` biases spelling without hallucinating the terms.
pub const DEFAULT_CUSTOM_WORDS: &[&str] = &[
    "Dicta",
    "Orca",
    "Qwen",
    "Qwen2.5",
    "Whisper",
    "llama.cpp",
    "Metal",
    "GGUF",
    "Hugging Face",
    "Tauri",
    "Apple Silicon",
    "macOS",
    "SwiftUI",
    "Wispr",
    "Spanglish",
    "prompt",
    "fine-tuning",
    "glosario",
    "portapapeles",
    "Ollama",
    "Homebrew",
    "Developer ID",
    "Keychain",
    "large-v3-turbo",
];

/// One deterministic fix from the owner's own dictation: "QAM" was heard when
/// he meant "Qwen". Editable/removable from Ajustes like any learned pair.
pub const DEFAULT_LEARNED_REPLACEMENTS: &[(&str, &str)] = &[("qam", "Qwen")];

/// Which engine dictates. Kept apart from `model_id`, which always names a Whisper model:
/// published versions that don't know TinyASR ignore this field and keep dictating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechEngine {
    #[default]
    Whisper,
    Tinyasr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub hotkey: HotkeyChoice,
    pub trigger_mode: TriggerMode,
    pub language: LanguageChoice,
    pub speech_engine: SpeechEngine,
    /// Selected Whisper model, also while TinyASR is the active engine.
    pub model_id: String,
    pub custom_model_path: Option<String>,
    pub cleanup_enabled: bool,
    pub cleanup_intensity: CleanupIntensity,
    /// Active cleanup provider — mutually exclusive so switching unloads the in-app GGUF from RAM.
    pub cleanup_provider: CleanupProvider,
    /// Catalog id of the GGUF correction model downloaded by the user.
    pub cleanup_model_id: String,
    /// Optional user-picked `.gguf` file on disk used when `cleanup_provider == InApp`.
    pub custom_cleanup_model_path: Option<String>,
    /// OpenAI-compatible base URL for an external local/LAN server (Ollama, LM Studio, MLX, etc.).
    pub external_llm_url: String,
    /// Model id on the external server (empty = auto-pick loaded/first model).
    pub external_llm_model: String,
    /// Optional Bearer API key for LAN / proxy OpenAI-compatible servers (empty = no auth header).
    pub external_llm_api_key: String,
    /// Short, high-value vocabulary fed to Whisper and to the correction prompt.
    pub custom_words: Vec<String>,
    /// Deterministic replacements learned from the user's own edits.
    pub learned_replacements: Vec<LearnedReplacement>,
    /// Fixes technical terms TinyASR mishears, using a built-in dictionary.
    pub fix_technical_terms: bool,
    pub auto_paste: bool,
    /// Anchor the original app/window/input when dictation starts so switching to read
    /// another window or tab doesn't lose the dictation.
    pub anchor_target_on_start: bool,
    pub hud_idle_mode: HudIdleMode,
    pub ui_language: UiLanguage,
    pub onboarding_completed: bool,
    /// Whisper users see one notice about TinyASR, until they try it or say no.
    pub tinyasr_offer_dismissed: bool,
}

/// Words the automatic fixes must not touch: the glossary and both sides of each taught
/// correction.
pub fn own_words(custom_words: &[String], learned: &[LearnedReplacement]) -> Vec<String> {
    custom_words
        .iter()
        .chain(learned.iter().flat_map(|p| [&p.from, &p.to]))
        .cloned()
        .collect()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            hotkey: HotkeyChoice::RightOption,
            trigger_mode: TriggerMode::Hold,
            language: LanguageChoice::Auto,
            speech_engine: SpeechEngine::Whisper,
            model_id: crate::models::DEFAULT_WHISPER_ID.to_string(),
            custom_model_path: None,
            cleanup_enabled: true,
            cleanup_intensity: CleanupIntensity::Medium,
            cleanup_provider: CleanupProvider::InApp,
            cleanup_model_id: "qwen2.5-1.5b-q4_k_m".to_string(),
            custom_cleanup_model_path: None,
            external_llm_url: "http://127.0.0.1:11434/v1".to_string(),
            external_llm_model: String::new(),
            external_llm_api_key: String::new(),
            custom_words: DEFAULT_CUSTOM_WORDS
                .iter()
                .map(|w| (*w).to_string())
                .collect(),
            learned_replacements: DEFAULT_LEARNED_REPLACEMENTS
                .iter()
                .map(|(from, to)| LearnedReplacement {
                    from: (*from).to_string(),
                    to: (*to).to_string(),
                })
                .collect(),
            fix_technical_terms: true,
            auto_paste: true,
            anchor_target_on_start: true,
            hud_idle_mode: HudIdleMode::Hidden,
            ui_language: UiLanguage::System,
            onboarding_completed: false,
            tinyasr_offer_dismissed: false,
        }
    }
}

impl AppConfig {
    pub fn load(config_path: &Path) -> Self {
        match fs::read_to_string(config_path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::new_install(),
            Err(_) => Self::default(),
        }
    }

    /// What a Mac without a config file starts with. `Default` is different on purpose: it
    /// fills in the fields missing from an existing file, and changing it would move people
    /// who never asked for it to another engine.
    pub fn new_install() -> Self {
        Self {
            speech_engine: SpeechEngine::Tinyasr,
            cleanup_provider: CleanupProvider::RulesOnly,
            tinyasr_offer_dismissed: true,
            ..Self::default()
        }
    }

    /// Early TinyASR builds stored it in `model_id`, which left older versions without a
    /// model. Moves that choice to `speech_engine`; returns whether anything changed.
    pub fn migrate_tinyasr_choice(&mut self, models_dir: &Path) -> bool {
        if self.model_id != crate::models::TINYASR_MODEL_ID {
            return false;
        }
        self.speech_engine = SpeechEngine::Tinyasr;
        self.model_id = crate::models::fallback_whisper_id(models_dir)
            .unwrap_or_else(|| Self::default().model_id);
        true
    }

    /// Makes a catalog model the active one.
    pub fn select_model(&mut self, model_id: &str) {
        if model_id == crate::models::TINYASR_MODEL_ID {
            self.speech_engine = SpeechEngine::Tinyasr;
            self.tinyasr_offer_dismissed = true;
        } else {
            self.speech_engine = SpeechEngine::Whisper;
            self.model_id = model_id.to_string();
            self.custom_model_path = None;
        }
    }

    /// Whether the speech model is still the one chosen in `earlier`.
    pub fn same_speech_model(&self, earlier: &Self) -> bool {
        self.speech_engine == earlier.speech_engine
            && self.model_id == earlier.model_id
            && self.custom_model_path == earlier.custom_model_path
    }

    /// Makes a model active once downloaded, unless the user chose another one since
    /// `at_start`. Returns whether it did.
    pub fn select_downloaded(&mut self, model_id: &str, at_start: &Self) -> bool {
        let untouched = self.same_speech_model(at_start);
        if untouched {
            self.select_model(model_id);
        }
        untouched
    }

    pub fn save(&self, config_path: &Path) -> Result<(), String> {
        let lang = self.ui_language.resolve(&crate::macos::preferred_languages());
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).map_err(|e| match lang {
                ResolvedUiLanguage::En => format!("Could not create config directory: {e}"),
                ResolvedUiLanguage::Es => {
                    format!("No se pudo crear el directorio de configuración: {e}")
                }
            })?;
        }
        let body = serde_json::to_string_pretty(self).map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Failed to serialize configuration: {e}"),
            ResolvedUiLanguage::Es => format!("Error serializando configuración: {e}"),
        })?;
        fs::write(config_path, body).map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Could not save config.json: {e}"),
            ResolvedUiLanguage::Es => format!("No se pudo guardar config.json: {e}"),
        })
    }

    pub fn resolved_model_path(&self, models_dir: &Path) -> PathBuf {
        if self.speech_engine == SpeechEngine::Tinyasr {
            return models_dir.join(crate::models::TINYASR_ASR_FILE);
        }
        if let Some(custom) = &self.custom_model_path {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        let id = self.model_id.trim();
        if id.is_empty() {
            return models_dir.join("__no_model_selected__");
        }
        crate::models::model_file_path(models_dir, id)
    }

    pub fn add_custom_word(&mut self, word: &str) -> bool {
        let word = word.trim().trim_matches(',');
        if word.is_empty()
            || self
                .custom_words
                .iter()
                .any(|w| w.eq_ignore_ascii_case(word))
        {
            return false;
        }
        if self.custom_words.len() >= MAX_CUSTOM_WORDS {
            self.custom_words.remove(0);
        }
        self.custom_words.push(word.to_string());
        true
    }

    pub fn remove_custom_word(&mut self, word: &str) {
        self.custom_words
            .retain(|w| !w.eq_ignore_ascii_case(word.trim()));
    }

    pub fn add_learned_replacement(&mut self, from: &str, to: &str) -> bool {
        let Some(pair) = LearnedReplacement { from: from.to_string(), to: to.to_string() }.normalize()
        else {
            return false;
        };
        self.learned_replacements
            .retain(|p| !p.from.eq_ignore_ascii_case(&pair.from));
        if self.learned_replacements.len() >= MAX_LEARNED_REPLACEMENTS {
            self.learned_replacements.remove(0);
        }
        self.learned_replacements.push(pair);
        true
    }

    pub fn remove_learned_replacement(&mut self, from: &str) {
        self.learned_replacements
            .retain(|p| !p.from.eq_ignore_ascii_case(from.trim()));
    }

    /// The glossary plus both sides of every learned correction. The built-in technical
    /// dictionary leaves these alone, so a taught "queen → Quinn" still gets its turn.
    pub fn own_words(&self) -> Vec<String> {
        own_words(&self.custom_words, &self.learned_replacements)
    }

    /// Whisper's `initial_prompt` is a bias, not a translation layer: kept
    /// deliberately short so long lists don't hallucinate glossary terms.
    pub fn whisper_initial_prompt(&self) -> String {
        let mut prompt = String::new();
        for word in &self.custom_words {
            let word = word.trim();
            if word.is_empty() {
                continue;
            }
            if prompt.is_empty() {
                prompt.push_str("Vocabulario habitual: ");
            } else if prompt.len() + word.len() + 2 > 600 {
                break;
            } else {
                prompt.push_str(", ");
            }
            prompt.push_str(word);
        }
        if prompt.is_empty() {
            String::new()
        } else {
            prompt.push('.');
            prompt
        }
    }

    /// Path of the selected correction GGUF (user-picked file or catalog model inside `models_dir`).
    pub fn resolved_cleanup_model_path(&self, models_dir: &Path) -> PathBuf {
        if let Some(custom) = &self.custom_cleanup_model_path {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        let id = self.cleanup_model_id.trim();
        if id.is_empty() {
            return models_dir.join("__no_cleanup_model_selected__");
        }
        crate::models::cleanup_model_file_path(models_dir, id)
    }

    /// True only when the in-app Metal GGUF engine should hold weights in RAM.
    pub fn should_use_in_app_llm(&self) -> bool {
        self.cleanup_enabled
            && self.cleanup_intensity != CleanupIntensity::None
            && self.cleanup_provider == CleanupProvider::InApp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learned_corrections_are_safe_from_the_technical_dictionary() {
        let mut config = AppConfig::default();
        config.add_learned_replacement("queen", "Quinn");
        let own = config.own_words();
        for text in [
            "Queen subió el modelo al servidor.",
            "Quinn subió el modelo al servidor.",
        ] {
            assert_ne!(crate::pipeline::tech_terms::fix(text, &[]), text);
            assert_eq!(crate::pipeline::tech_terms::fix(text, &own), text);
        }
    }

    #[test]
    fn legacy_config_defaults_to_hidden_hud() {
        let legacy = r#"{
            "hotkey": "right_option",
            "show_idle_hud": true,
            "onboarding_completed": true
        }"#;
        let parsed: AppConfig = serde_json::from_str(legacy).expect("parse legacy config");
        assert_eq!(parsed.hud_idle_mode, HudIdleMode::Hidden);
        assert!(parsed.onboarding_completed);
    }

    #[test]
    fn legacy_config_gets_seed_glossary_and_qam_fix() {
        let legacy = r#"{"hotkey":"fn_key","onboarding_completed":true}"#;
        let parsed: AppConfig = serde_json::from_str(legacy).expect("parse legacy config");
        assert!(parsed.custom_words.iter().any(|w| w == "Qwen"));
        assert!(parsed.custom_words.len() <= MAX_CUSTOM_WORDS);
        assert!(parsed.learned_replacements.iter().any(|p| {
            p.from.eq_ignore_ascii_case("qam") && p.to == "Qwen"
        }));
    }

    #[test]
    fn only_a_mac_without_a_config_starts_with_tinyasr() {
        let dir = std::env::temp_dir().join(format!("dicta-config-{}", std::process::id()));
        let path = dir.join("config.json");
        let fresh = AppConfig::load(&path);
        assert_eq!(fresh.speech_engine, SpeechEngine::Tinyasr);
        assert_eq!(fresh.cleanup_provider, CleanupProvider::RulesOnly);
        assert!(fresh.tinyasr_offer_dismissed);
        // Versions without TinyASR read this field and need a Whisper model in it.
        assert!(crate::models::find_spec(&fresh.model_id)
            .is_some_and(|m| m.filename.starts_with("ggml-")));

        std::fs::create_dir_all(&dir).unwrap();
        for existing in [r#"{"model_id":"small","onboarding_completed":true}"#, "not json"] {
            std::fs::write(&path, existing).unwrap();
            let kept = AppConfig::load(&path);
            assert_eq!(kept.speech_engine, SpeechEngine::Whisper);
            assert_eq!(kept.cleanup_provider, CleanupProvider::InApp);
            assert!(!kept.tinyasr_offer_dismissed);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_finished_download_respects_a_choice_made_meanwhile() {
        let start = AppConfig::new_install();
        let mut untouched = AppConfig {
            language: LanguageChoice::Es,
            ..start.clone()
        };
        assert!(untouched.select_downloaded(crate::models::TINYASR_MODEL_ID, &start));
        assert_eq!(untouched.speech_engine, SpeechEngine::Tinyasr);

        let mut own_file = AppConfig {
            speech_engine: SpeechEngine::Whisper,
            custom_model_path: Some("/tmp/mine.bin".to_string()),
            ..start.clone()
        };
        assert!(!own_file.select_downloaded(crate::models::TINYASR_MODEL_ID, &start));
        assert_eq!(own_file.speech_engine, SpeechEngine::Whisper);
        assert_eq!(own_file.custom_model_path.as_deref(), Some("/tmp/mine.bin"));
    }

    #[test]
    fn tinyasr_choice_never_lands_in_model_id() {
        let mut cfg = AppConfig {
            model_id: "large-v3-turbo-q5_0".to_string(),
            ..Default::default()
        };
        cfg.select_model(crate::models::TINYASR_MODEL_ID);
        assert_eq!(cfg.speech_engine, SpeechEngine::Tinyasr);
        assert_eq!(cfg.model_id, "large-v3-turbo-q5_0");
        let dir = Path::new("/models");
        assert!(cfg.resolved_model_path(dir).ends_with(crate::models::TINYASR_ASR_FILE));
        cfg.select_model("small");
        assert_eq!(cfg.speech_engine, SpeechEngine::Whisper);
        assert!(cfg.resolved_model_path(dir).ends_with("ggml-small.bin"));
    }

    #[test]
    fn early_tinyasr_config_is_migrated_once() {
        let dir = std::env::temp_dir().join(format!("dicta-migrate-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("ggml-large-v3-turbo-q5_0.bin"), vec![0; 1_100_000]).unwrap();
        let mut cfg: AppConfig =
            serde_json::from_str(r#"{"model_id":"tinyasr-es-en","language":"es"}"#).unwrap();
        assert!(cfg.migrate_tinyasr_choice(&dir));
        assert_eq!(cfg.speech_engine, SpeechEngine::Tinyasr);
        assert_eq!(cfg.model_id, "large-v3-turbo-q5_0");
        assert_eq!(cfg.language, LanguageChoice::Es);
        assert!(!cfg.migrate_tinyasr_choice(&dir));
        fs::remove_dir_all(&dir).unwrap();

        let mut fresh = AppConfig {
            model_id: "tinyasr-es-en".to_string(),
            ..Default::default()
        };
        assert!(fresh.migrate_tinyasr_choice(Path::new("/nonexistent")));
        assert_eq!(fresh.model_id, "small");
    }

    #[test]
    fn minimal_bar_mode_roundtrips() {
        let cfg = AppConfig {
            hud_idle_mode: HudIdleMode::MinimalBar,
            ..Default::default()
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let parsed: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.hud_idle_mode, HudIdleMode::MinimalBar);
    }

    #[test]
    fn legacy_config_without_ui_language_defaults_to_system() {
        let legacy = r#"{
            "hotkey": "fn_key",
            "language": "auto",
            "hud_idle_mode": "hidden",
            "onboarding_completed": true
        }"#;
        let parsed: AppConfig = serde_json::from_str(legacy).expect("parse legacy config");
        assert_eq!(parsed.ui_language, UiLanguage::System);
        assert_eq!(parsed.hotkey, HotkeyChoice::FnKey);
    }

    #[test]
    fn ui_language_roundtrips_all_variants() {
        for lang in [UiLanguage::System, UiLanguage::En, UiLanguage::Es] {
            let cfg = AppConfig {
                ui_language: lang,
                ..Default::default()
            };
            let json = serde_json::to_string(&cfg).unwrap();
            let parsed: AppConfig = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.ui_language, lang);
        }
    }

    #[test]
    fn resolves_system_language_from_preferred_tags() {
        assert_eq!(
            resolve_language_from_tags(&["en-US", "es-AR"]),
            ResolvedUiLanguage::En
        );
        assert_eq!(
            resolve_language_from_tags(&["en-GB"]),
            ResolvedUiLanguage::En
        );
        assert_eq!(
            resolve_language_from_tags(&["es-AR", "en-US"]),
            ResolvedUiLanguage::Es
        );
        assert_eq!(
            resolve_language_from_tags(&["es-419"]),
            ResolvedUiLanguage::Es
        );
        assert_eq!(
            resolve_language_from_tags(&["ES_ES"]),
            ResolvedUiLanguage::Es
        );
        assert_eq!(resolve_language_from_tags(&["es"]), ResolvedUiLanguage::Es);
        assert_eq!(
            resolve_language_from_tags(&["fr-FR", "es-ES"]),
            ResolvedUiLanguage::En
        );
        assert_eq!(
            resolve_language_from_tags(&["et-EE"]),
            ResolvedUiLanguage::En
        );
        assert_eq!(resolve_language_from_tags::<&str>(&[]), ResolvedUiLanguage::En);
    }

    #[test]
    fn manual_ui_language_overrides_system_tags() {
        assert_eq!(
            UiLanguage::En.resolve(&["es-AR", "es-419"]),
            ResolvedUiLanguage::En
        );
        assert_eq!(
            UiLanguage::Es.resolve(&["en-US"]),
            ResolvedUiLanguage::Es
        );
        assert_eq!(
            UiLanguage::System.resolve(&["en-US", "es-AR"]),
            ResolvedUiLanguage::En
        );
        assert_eq!(
            UiLanguage::System.resolve(&["es-MX", "en-US"]),
            ResolvedUiLanguage::Es
        );
    }

    #[test]
    fn cleanup_provider_enforces_single_active_engine() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.cleanup_provider, CleanupProvider::InApp);
        assert!(cfg.should_use_in_app_llm());

        cfg.cleanup_provider = CleanupProvider::ExternalServer;
        assert!(!cfg.should_use_in_app_llm());

        cfg.cleanup_provider = CleanupProvider::RulesOnly;
        assert!(!cfg.should_use_in_app_llm());

        cfg.cleanup_provider = CleanupProvider::InApp;
        cfg.cleanup_enabled = false;
        assert!(!cfg.should_use_in_app_llm());

        cfg.cleanup_enabled = true;
        cfg.cleanup_intensity = CleanupIntensity::None;
        assert!(!cfg.should_use_in_app_llm());
    }

    #[test]
    fn resolved_cleanup_model_path_prefers_custom_gguf() {
        let cfg = AppConfig {
            custom_cleanup_model_path: Some("/tmp/my-custom.gguf".to_string()),
            ..Default::default()
        };
        assert_eq!(
            cfg.resolved_cleanup_model_path(Path::new("/models")),
            PathBuf::from("/tmp/my-custom.gguf")
        );
    }
}
