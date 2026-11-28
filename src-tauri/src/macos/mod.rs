use serde::{Deserialize, Serialize};
use tauri::{PhysicalPosition, WebviewWindow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionsStatus {
    /// "authorized" | "not_determined" | "denied" | "restricted" | "unknown"
    pub microphone: String,
    pub accessibility: bool,
    pub hotkey_active: bool,
}

#[cfg(target_os = "macos")]
pub fn is_accessibility_trusted() -> bool {
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }
    unsafe { AXIsProcessTrusted() }
}

#[cfg(not(target_os = "macos"))]
pub fn is_accessibility_trusted() -> bool {
    true
}

#[cfg(target_os = "macos")]
pub fn prompt_accessibility_permission() -> bool {
    use core_foundation::base::TCFType;
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
    use core_foundation::string::CFString;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
    }

    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let value = CFBoolean::true_value();
    let dict = CFDictionary::from_CFType_pairs(&[(key, value)]);
    unsafe { AXIsProcessTrustedWithOptions(dict.as_concrete_TypeRef()) }
}

#[cfg(not(target_os = "macos"))]
pub fn prompt_accessibility_permission() -> bool {
    true
}

#[cfg(target_os = "macos")]
pub fn microphone_authorization_status() -> String {
    use objc2::runtime::AnyClass;
    use objc2::{msg_send};
    use objc2_foundation::NSString;

    let Some(cls) = AnyClass::get(c"AVCaptureDevice") else {
        return "unknown".to_string();
    };
    let media_type = NSString::from_str("soun");
    let status: isize = unsafe { msg_send![cls, authorizationStatusForMediaType: &*media_type] };
    match status {
        0 => "not_determined".to_string(),
        1 => "restricted".to_string(),
        2 => "denied".to_string(),
        3 => "authorized".to_string(),
        _ => "unknown".to_string(),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn microphone_authorization_status() -> String {
    "authorized".to_string()
}

pub fn open_privacy_pane(pane: &str) -> Result<(), String> {
    let url = match pane {
        "microphone" => "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone",
        "accessibility" => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        }
        "input_monitoring" => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent"
        }
        _ => "x-apple.systempreferences:com.apple.preference.security",
    };

    std::process::Command::new("open")
        .arg(url)
        .spawn()
        .map_err(|e| format!("No se pudo abrir Ajustes del Sistema: {e}"))?;
    Ok(())
}

/// Configures the floating HUD window so it stays on top of every Space and fullscreen app,
/// never hides when dicta is inactive, and never steals focus or mouse clicks.
pub fn configure_hud_window(window: &WebviewWindow) {
    let _ = window.set_ignore_cursor_events(true);
    let _ = window.set_always_on_top(true);

    position_hud_bottom_center(window);

    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

        if let Ok(raw_ptr) = window.ns_window() {
            if !raw_ptr.is_null() {
                unsafe {
                    let ns_win = &*(raw_ptr as *const NSWindow);
                    // NSStatusWindowLevel (25) floats reliably above regular and full-screen windows
                    ns_win.setLevel(25);
                    ns_win.setHidesOnDeactivate(false);
                    ns_win.setIgnoresMouseEvents(true);
                    let behavior = NSWindowCollectionBehavior::CanJoinAllSpaces
                        | NSWindowCollectionBehavior::Stationary
                        | NSWindowCollectionBehavior::FullScreenAuxiliary
                        | NSWindowCollectionBehavior::IgnoresCycle;
                    ns_win.setCollectionBehavior(behavior);
                }
            }
        }
    }
}

pub fn position_hud_bottom_center(window: &WebviewWindow) {
    let Ok(Some(monitor)) = window.primary_monitor() else {
        return;
    };
    let scale = monitor.scale_factor();
    let mon_size = monitor.size();
    let mon_pos = monitor.position();

    let hud_w = (320.0 * scale) as i32;
    let hud_h = (84.0 * scale) as i32;
    let bottom_margin = (72.0 * scale) as i32;

    let x = mon_pos.x + ((mon_size.width as i32 - hud_w) / 2);
    let y = mon_pos.y + (mon_size.height as i32 - hud_h - bottom_margin);

    let _ = window.set_position(PhysicalPosition::new(x, y));
}
