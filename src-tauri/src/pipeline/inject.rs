use arboard::Clipboard;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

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
}

/// Injects text into the frontmost macOS application by placing it on the pasteboard,
/// synthesizing Cmd+V via CoreGraphics, and restoring the user's previous clipboard.
pub fn inject_text(text: &str, auto_paste: bool) -> Result<InjectResult, String> {
    let started = Instant::now();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(InjectResult {
            outcome: InjectOutcome::Empty,
            elapsed_ms: 0,
            note: None,
        });
    }

    let mut clipboard =
        Clipboard::new().map_err(|e| format!("No se pudo acceder al portapapeles: {e}"))?;

    let previous_text = clipboard.get_text().ok();

    clipboard
        .set_text(trimmed.to_string())
        .map_err(|e| format!("No se pudo escribir en el portapapeles: {e}"))?;

    if !auto_paste {
        return Ok(InjectResult {
            outcome: InjectOutcome::CopiedOnly,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some("Copiado al portapapeles (pegado automático desactivado)".to_string()),
        });
    }

    if !crate::macos::is_accessibility_trusted() {
        return Ok(InjectResult {
            outcome: InjectOutcome::CopiedOnly,
            elapsed_ms: started.elapsed().as_millis() as u64,
            note: Some(
                "Copiado al portapapeles. Activa Accesibilidad para pegar automáticamente.".to_string(),
            ),
        });
    }

    // Small pause to guarantee NSPasteboard has settled before Cmd+V reaches the target app
    std::thread::sleep(Duration::from_millis(35));
    post_cmd_v()?;

    // Give the target app time to read NSPasteboard before restoring previous clipboard
    std::thread::sleep(Duration::from_millis(140));
    if let Some(prev) = previous_text {
        let _ = clipboard.set_text(prev);
    }

    Ok(InjectResult {
        outcome: InjectOutcome::Pasted,
        elapsed_ms: started.elapsed().as_millis() as u64,
        note: None,
    })
}

#[cfg(target_os = "macos")]
fn post_cmd_v() -> Result<(), String> {
    use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

    const KVK_ANSI_V: u16 = 9;

    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
        .map_err(|_| "No se pudo crear CGEventSource para pegar".to_string())?;

    let key_down = CGEvent::new_keyboard_event(source.clone(), KVK_ANSI_V, true)
        .map_err(|_| "No se pudo crear evento key_down para ⌘V".to_string())?;
    key_down.set_flags(CGEventFlags::CGEventFlagCommand);

    let key_up = CGEvent::new_keyboard_event(source, KVK_ANSI_V, false)
        .map_err(|_| "No se pudo crear evento key_up para ⌘V".to_string())?;
    key_up.set_flags(CGEventFlags::CGEventFlagCommand);

    key_down.post(CGEventTapLocation::HID);
    std::thread::sleep(Duration::from_millis(12));
    key_up.post(CGEventTapLocation::HID);

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn post_cmd_v() -> Result<(), String> {
    Err("Pegado automático solo soportado en macOS".to_string())
}
