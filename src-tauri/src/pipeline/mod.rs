pub mod capture;
pub mod cleanup;
pub mod external_llm;
pub mod inject;
pub mod learning;
pub mod local_llm;
pub mod repeats;
pub mod stt;
pub mod stt_engine;
pub mod stt_tiny;
pub mod tech_terms;

use crate::config::{HudIdleMode, ResolvedUiLanguage};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PipelinePhase {
    Idle,
    Recording,
    Transcribing,
    Cleaning,
    Done,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStateEvent {
    pub phase: PipelinePhase,
    pub message: Option<String>,
    pub message_code: Option<String>,
    pub preview: Option<String>,
    pub duration_ms: Option<u64>,
    pub cleanup_source: Option<cleanup::CleanupSource>,
    pub hotkey_cap: String,
    pub hud_idle_mode: HudIdleMode,
    pub ui_language: ResolvedUiLanguage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineMetrics {
    pub record_ms: u64,
    pub stt_ms: u64,
    pub cleanup_ms: u64,
    pub inject_ms: u64,
    pub total_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictationRecord {
    pub id: String,
    pub timestamp: String,
    pub raw_text: String,
    pub final_text: String,
    pub cleanup_source: cleanup::CleanupSource,
    pub inject_outcome: inject::InjectOutcome,
    pub metrics: PipelineMetrics,
}
