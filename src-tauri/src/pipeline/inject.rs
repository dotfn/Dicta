use crate::config::ResolvedUiLanguage;
use crate::macos::CursorPrecedingChar;
use arboard::Clipboard;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const CONSECUTIVE_FALLBACK_WINDOW: Duration = Duration::from_secs(45);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InjectOutcome {
    Pasted,
    CopiedOnly,
    Empty,
}

pub struct InjectResult {
    pub outcome: InjectOutcome,
    pub elapsed_ms: u64,
    pub note: Option<String>,
    pub note_code: Option<&'static str>,
}

/// Decides whether a single leading space should be prepended before pasting `next_text`
/// so consecutive dictations in the same input don't glue together (e.g. `control.Además`).
pub fn should_prepend_space(
    preceding: CursorPrecedingChar,
    prev_text: Option<&str>,
    elapsed_since_prev: Option<Duration>,
    same_app: bool,
    next_text: &str,
) -> bool {
    let trimmed = next_text.trim();
    let Some(first_next) = trimmed.chars().next() else {
        return false;
    };

    // Never prepend space before closing punctuation
    if matches!(
        first_next,
        '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}' | '»'
    ) {
        return false;
    }

    match preceding {
        CursorPrecedingChar::AtStart => false,
        CursorPrecedingChar::Char(prev_ch) => {
            if prev_ch.is_whitespace()
                || matches!(prev_ch, '(' | '[' | '{' | '"' | '\'' | '«' | '¿' | '¡' | '\n' | '\r')
            {
                return false;
            }
            true
        }
        CursorPrecedingChar::Unknown => {
            if !same_app {
                return false;
            }
            let Some(elapsed) = elapsed_since_prev else {
                return false;
            };
            if elapsed > CONSECUTIVE_FALLBACK_WINDOW {
                return false;
            }
            let Some(prev) = prev_text.map(str::trim).filter(|s| !s.is_empty()) else {
                return false;
            };
            let Some(last_prev) = prev.chars().last() else {
                return false;
            };
            last_prev.is_alphanumeric()
                || matches!(last_prev, '.' | '!' | '?' | ',' | ';' | ':' | ')' | ']')
        }
    }
}

/// Injects text into the frontmost macOS application by placing it on the pasteboard
/// and synthesizing Cmd+V via CoreGraphics.
///
/// The pasteboard deliberately keeps the dictated text. Restoring the previous clipboard
/// after Cmd+V races apps that read NSPasteboard late (Electron/Slack/Chrome), which makes
/// them paste the old content instead of the dictation.
pub fn inject_text(
    text: &str,
    auto_paste: bool,
    prepend_space: bool,
    lang: ResolvedUiLanguage,
) -> Result<InjectResult, String> {
    let started = Instant::now();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(InjectResult {
            outcome: InjectOutcome::Empty,
            elapsed_ms: 0,
            note: None,
            note_code: None,
        });
    }

    let payload = if prepend_space {
        format!(" {trimmed}")
    } else {
        trimmed.to_string()
    };

    let mut clipboard = Clipboard::new().map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not access clipboard: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo acceder al portapapeles: {e}"),
    })?;

    clipboard
        .set_text(if auto_paste { payload } else { trimmed.to_string() })
        .map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Could not write to clipboard: {e}"),
            ResolvedUiLanguage::Es => format!("No se pudo escribir en el portapapeles: {e}"),
        })?;

    if !auto_paste {
        return Ok(InjectResult {
            outcome: InjectOutcome::CopiedOnly,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => "Copied to clipboard".to_string(),
                ResolvedUiLanguage::Es => "Copiado al portapapeles".to_string(),
            }),
            note_code: Some("copied"),
        });
    }

    if !crate::macos::is_accessibility_trusted() {
        return Ok(InjectResult {
            outcome: InjectOutcome::CopiedOnly,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(match lang {
                ResolvedUiLanguage::En => "Copied (enable Accessibility to auto-paste)".to_string(),
                ResolvedUiLanguage::Es => {
                    "Copiado (activa Accesibilidad para pegar automáticamente)".to_string()
                }
            }),
            note_code: Some("copied_no_accessibility"),
        });
    }

    // Small pause to guarantee NSPasteboard has settled before Cmd+V reaches the target app
    std::thread::sleep(Duration::from_millis(18));
    post_cmd_v(lang)?;

    Ok(InjectResult {
        outcome: InjectOutcome::Pasted,
        elapsed_ms: started.elapsed().as_millis() as u64,
        note: None,
        note_code: None,
    })
}

/// Copies `text` to the clipboard without posting `⌘V` (used when no editable field is active
/// or while waiting for the user to return to their anchored input field).
pub fn copy_text_only(
    text: &str,
    prepend_space: bool,
    lang: ResolvedUiLanguage,
    note: String,
    note_code: &'static str,
) -> Result<(InjectResult, String), String> {
    let started = Instant::now();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok((
            InjectResult {
                outcome: InjectOutcome::Empty,
                elapsed_ms: 0,
                note: None,
                note_code: None,
            },
            String::new(),
        ));
    }

    let payload = if prepend_space {
        format!(" {trimmed}")
    } else {
        trimmed.to_string()
    };

    let mut clipboard = Clipboard::new().map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not access clipboard: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo acceder al portapapeles: {e}"),
    })?;

    clipboard.set_text(payload.clone()).map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not write to clipboard: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo escribir en el portapapeles: {e}"),
    })?;

    Ok((
        InjectResult {
            outcome: InjectOutcome::CopiedOnly,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(note),
            note_code: Some(note_code),
        },
        payload,
    ))
}

/// Posts `⌘V` only if the clipboard still contains `expected_payload` (so a delayed
/// return-to-target auto-paste never accidentally pastes unrelated content).
pub fn paste_if_clipboard_matches(
    expected_payload: &str,
    lang: ResolvedUiLanguage,
) -> Result<bool, String> {
    let mut clipboard = Clipboard::new().map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not access clipboard: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo acceder al portapapeles: {e}"),
    })?;
    let Ok(current) = clipboard.get_text() else {
        return Ok(false);
    };
    if current != expected_payload {
        return Ok(false);
    }
    std::thread::sleep(Duration::from_millis(25));
    post_cmd_v(lang)?;
    Ok(true)
}

#[cfg(target_os = "macos")]
fn post_cmd_v(lang: ResolvedUiLanguage) -> Result<(), String> {
    use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

    const KVK_ANSI_V: u16 = 9;

    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState).map_err(|_| {
        match lang {
            ResolvedUiLanguage::En => "Could not create CGEventSource to paste".to_string(),
            ResolvedUiLanguage::Es => "No se pudo crear CGEventSource para pegar".to_string(),
        }
    })?;

    let key_down =
        CGEvent::new_keyboard_event(source.clone(), KVK_ANSI_V, true).map_err(|_| match lang {
            ResolvedUiLanguage::En => "Could not create key_down event for ⌘V".to_string(),
            ResolvedUiLanguage::Es => "No se pudo crear evento key_down para ⌘V".to_string(),
        })?;
    key_down.set_flags(CGEventFlags::CGEventFlagCommand);

    let key_up = CGEvent::new_keyboard_event(source, KVK_ANSI_V, false).map_err(|_| match lang {
        ResolvedUiLanguage::En => "Could not create key_up event for ⌘V".to_string(),
        ResolvedUiLanguage::Es => "No se pudo crear evento key_up para ⌘V".to_string(),
    })?;
    key_up.set_flags(CGEventFlags::CGEventFlagCommand);

    key_down.post(CGEventTapLocation::HID);
    std::thread::sleep(Duration::from_millis(8));
    key_up.post(CGEventTapLocation::HID);

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn post_cmd_v(lang: ResolvedUiLanguage) -> Result<(), String> {
    Err(match lang {
        ResolvedUiLanguage::En => "Auto-paste is only supported on macOS".to_string(),
        ResolvedUiLanguage::Es => "Pegado automático solo soportado en macOS".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepends_space_when_cursor_follows_sentence_period() {
        assert!(should_prepend_space(
            CursorPrecedingChar::Char('.'),
            None,
            None,
            false,
            "Además, la píldora"
        ));
    }

    #[test]
    fn skips_space_at_start_or_after_whitespace_or_before_punctuation() {
        assert!(!should_prepend_space(
            CursorPrecedingChar::AtStart,
            Some("control."),
            Some(Duration::from_secs(2)),
            true,
            "Además"
        ));
        assert!(!should_prepend_space(
            CursorPrecedingChar::Char(' '),
            Some("control."),
            Some(Duration::from_secs(2)),
            true,
            "Además"
        ));
        assert!(!should_prepend_space(
            CursorPrecedingChar::Char('a'),
            None,
            None,
            true,
            ", gracias"
        ));
    }

    #[test]
    fn fallback_handles_recent_consecutive_paste_in_same_app() {
        assert!(should_prepend_space(
            CursorPrecedingChar::Unknown,
            Some("parecido a lumus control."),
            Some(Duration::from_secs(4)),
            true,
            "Además, en pantalla"
        ));
        assert!(!should_prepend_space(
            CursorPrecedingChar::Unknown,
            Some("parecido a lumus control."),
            Some(Duration::from_secs(4)),
            false,
            "Además, en pantalla"
        ));
        assert!(!should_prepend_space(
            CursorPrecedingChar::Unknown,
            Some("parecido a lumus control."),
            Some(Duration::from_secs(60)),
            true,
            "Además, en pantalla"
        ));
    }
}
