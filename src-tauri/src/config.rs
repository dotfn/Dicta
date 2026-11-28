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
        match self {
            HotkeyChoice::RightOption => "Option ⌥ derecha",
            HotkeyChoice::LeftOption => "Option ⌥ izquierda",
            HotkeyChoice::RightCommand => "Command ⌘ derecha",
            HotkeyChoice::RightControl => "Control ⌃ derecha",
            HotkeyChoice::FnKey => "Fn / Globe 🌐",
        }
    }

    pub fn short_cap(self) -> &'static str {
        match self {
            HotkeyChoice::RightOption => "⌥ Der",
            HotkeyChoice::LeftOption => "⌥ Izq",
            HotkeyChoice::RightCommand => "⌘ Der",
            HotkeyChoice::RightControl => "⌃ Der",
            HotkeyChoice::FnKey => "fn",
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
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                format!("No se pudo crear el directorio de configuración: {e}")
            })?;
        }
        let body = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Error serializando configuración: {e}"))?;
        fs::write(config_path, body)
            .map_err(|e| format!("No se pudo guardar config.json: {e}"))
    }

    pub fn resolved_model_path(&self, models_dir: &Path) -> PathBuf {
        if let Some(custom) = &self.custom_model_path {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
        crate::models::model_file_path(models_dir, &self.model_id)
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
}
