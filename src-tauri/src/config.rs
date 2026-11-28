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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HudIdleMode {
    #[default]
    Hidden,
    MinimalBar,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub hotkey: HotkeyChoice,
    pub trigger_mode: TriggerMode,
    pub language: LanguageChoice,
    pub model_id: String,
    pub custom_model_path: Option<String>,
    pub cleanup_enabled: bool,
    pub cleanup_intensity: CleanupIntensity,
    pub ollama_url: String,
    pub ollama_model: String,
    pub auto_paste: bool,
    pub hud_idle_mode: HudIdleMode,
    pub ui_language: UiLanguage,
    pub onboarding_completed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            hotkey: HotkeyChoice::RightOption,
            trigger_mode: TriggerMode::Hold,
            language: LanguageChoice::Auto,
            model_id: "small".to_string(),
            custom_model_path: None,
            cleanup_enabled: true,
            cleanup_intensity: CleanupIntensity::Medium,
            ollama_url: "http://127.0.0.1:11434".to_string(),
            ollama_model: "qwen2.5:3b".to_string(),
            auto_paste: true,
            hud_idle_mode: HudIdleMode::Hidden,
            ui_language: UiLanguage::System,
            onboarding_completed: false,
        }
    }
}

impl AppConfig {
    pub fn load(config_path: &Path) -> Self {
        match fs::read_to_string(config_path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
