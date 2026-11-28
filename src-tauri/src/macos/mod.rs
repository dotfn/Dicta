use crate::config::{resolve_language_from_tags, ResolvedUiLanguage};
use serde::{Deserialize, Serialize};
use tauri::{PhysicalPosition, WebviewWindow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemLocaleInfo {
    pub preferred_languages: Vec<String>,
    pub resolved: ResolvedUiLanguage,
}

/// Reads macOS `NSLocale.preferredLanguages` directly from Foundation so OS language
/// detection stays accurate even when WKWebView's `navigator.language` disagrees.
#[cfg(target_os = "macos")]
pub fn preferred_languages() -> Vec<String> {
    use objc2_foundation::NSLocale;

    NSLocale::preferredLanguages()
        .iter()
        .map(|lang| lang.to_string())
        .collect()
}

#[cfg(not(target_os = "macos"))]
pub fn preferred_languages() -> Vec<String> {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.split('.').next().unwrap_or("").trim();
            if !trimmed.is_empty() && trimmed != "C" && trimmed != "POSIX" {
                return vec![trimmed.replace('_', "-")];
            }
        }
    }
    vec![]
}

pub fn system_locale_info() -> SystemLocaleInfo {
    let preferred_languages = preferred_languages();
    let resolved = resolve_language_from_tags(&preferred_languages);
    SystemLocaleInfo {
        preferred_languages,
        resolved,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionsStatus {
    /// "authorized" | "not_determined" | "denied" | "restricted" | "unknown"
    pub microphone: String,
    pub accessibility: bool,
    pub hotkey_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorPrecedingChar {
    /// Cursor is at position 0 of the focused text field.
    AtStart,
    /// Exact character immediately before the cursor.
    Char(char),
    /// Could not inspect focused text field (e.g. non-AX web/Electron field or permission denied).
    Unknown,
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

/// Returns a brief user-facing HUD notice when Microphone access is not authorized,
/// or `None` when recording is allowed to proceed.
pub fn microphone_missing_message(status: &str) -> Option<&'static str> {
    microphone_missing_message_for(status, ResolvedUiLanguage::Es)
}

pub fn microphone_missing_message_for(
    status: &str,
    lang: ResolvedUiLanguage,
) -> Option<&'static str> {
    if status == "authorized" {
        None
    } else {
        Some(match lang {
            ResolvedUiLanguage::En => "Microphone permission required",
            ResolvedUiLanguage::Es => "Falta permiso de Micrófono",
        })
    }
}

#[cfg(target_os = "macos")]
pub fn microphone_authorization_status() -> String {
    use objc2::msg_send;
    use objc2::runtime::AnyClass;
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

/// Triggers the native macOS Microphone TCC prompt via
/// `+[AVCaptureDevice requestAccessForMediaType:completionHandler:]` when status is
/// `not_determined`, ensuring `dicta` is registered in System Settings → Privacy & Security → Microphone.
/// If status is already decided (`authorized`, `denied`, `restricted`), returns it immediately.
#[cfg(target_os = "macos")]
pub async fn request_microphone_access() -> String {
    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, Bool};
    use objc2_foundation::NSString;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    let current = microphone_authorization_status();
    if current != "not_determined" {
        return current;
    }

    let (tx, rx) = tokio::sync::oneshot::channel::<bool>();
    let dispatched = {
        if let Some(cls) = AnyClass::get(c"AVCaptureDevice") {
            let tx_slot = Arc::new(Mutex::new(Some(tx)));
            let block = RcBlock::new(move |granted: Bool| {
                if let Ok(mut guard) = tx_slot.lock() {
                    if let Some(sender) = guard.take() {
                        let _ = sender.send(granted.as_bool());
                    }
                }
            });

            let media_type = NSString::from_str("soun");
            unsafe {
                let _: () = msg_send![
                    cls,
                    requestAccessForMediaType: &*media_type,
                    completionHandler: &*block
                ];
            }
            true
        } else {
            false
        }
    };

    if !dispatched {
        return "unknown".to_string();
    }

    let _ = tokio::time::timeout(Duration::from_secs(120), rx).await;
    microphone_authorization_status()
}

#[cfg(not(target_os = "macos"))]
pub async fn request_microphone_access() -> String {
    "authorized".to_string()
}

pub fn open_privacy_pane(pane: &str, lang: ResolvedUiLanguage) -> Result<(), String> {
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
        .map_err(|e| match lang {
            ResolvedUiLanguage::En => format!("Could not open System Settings: {e}"),
            ResolvedUiLanguage::Es => format!("No se pudo abrir Ajustes del Sistema: {e}"),
        })?;
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn frontmost_application_pid() -> Option<i32> {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};

    let cls = AnyClass::get(c"NSWorkspace")?;
    let workspace: *const AnyObject = unsafe { msg_send![cls, sharedWorkspace] };
    if workspace.is_null() {
        return None;
    }
    let app: *const AnyObject = unsafe { msg_send![workspace, frontmostApplication] };
    if app.is_null() {
        return None;
    }
    let pid: i32 = unsafe { msg_send![app, processIdentifier] };
    Some(pid)
}

#[cfg(not(target_os = "macos"))]
pub fn frontmost_application_pid() -> Option<i32> {
    None
}

/// Inspects the focused macOS UI element via Accessibility API to learn the character
/// immediately before the caret, so consecutive dictations insert a space only when needed.
#[cfg(target_os = "macos")]
pub fn char_before_focused_cursor() -> CursorPrecedingChar {
    use core_foundation::base::{CFGetTypeID, CFRelease, CFRange, CFTypeRef, TCFType};
    use core_foundation::string::{
        CFString, CFStringGetCharacterAtIndex, CFStringGetLength, CFStringGetTypeID, CFStringRef,
    };
    use std::ffi::c_void;

    if !is_accessibility_trusted() {
        return CursorPrecedingChar::Unknown;
    }

    type AXUIElementRef = *const c_void;
    type AXValueRef = *const c_void;

    const K_AX_VALUE_CF_RANGE_TYPE: u32 = 4;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateSystemWide() -> AXUIElementRef;
        fn AXUIElementCopyAttributeValue(
            element: AXUIElementRef,
            attribute: CFStringRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXValueGetValue(value: AXValueRef, value_type: u32, value_ptr: *mut c_void) -> bool;
    }

    struct CfGuard(CFTypeRef);
    impl Drop for CfGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    let system_wide = CfGuard(unsafe { AXUIElementCreateSystemWide() });
    if system_wide.0.is_null() {
        return CursorPrecedingChar::Unknown;
    }

    let attr_focused = CFString::new("AXFocusedUIElement");
    let mut focused_raw: CFTypeRef = std::ptr::null();
    let err = unsafe {
        AXUIElementCopyAttributeValue(
            system_wide.0,
            attr_focused.as_concrete_TypeRef(),
            &mut focused_raw,
        )
    };
    if err != 0 || focused_raw.is_null() {
        return CursorPrecedingChar::Unknown;
    }
    let focused = CfGuard(focused_raw);

    let attr_range = CFString::new("AXSelectedTextRange");
    let mut range_val_raw: CFTypeRef = std::ptr::null();
    let err = unsafe {
        AXUIElementCopyAttributeValue(
            focused.0,
            attr_range.as_concrete_TypeRef(),
            &mut range_val_raw,
        )
    };
    if err != 0 || range_val_raw.is_null() {
        return CursorPrecedingChar::Unknown;
    }
    let range_val = CfGuard(range_val_raw);

    let mut range = CFRange {
        location: 0,
        length: 0,
    };
    let ok = unsafe {
        AXValueGetValue(
            range_val.0,
            K_AX_VALUE_CF_RANGE_TYPE,
            (&mut range as *mut CFRange).cast::<c_void>(),
        )
    };
    if !ok || range.location < 0 {
        return CursorPrecedingChar::Unknown;
    }
    if range.location == 0 {
        return CursorPrecedingChar::AtStart;
    }

    let attr_value = CFString::new("AXValue");
    let mut text_raw: CFTypeRef = std::ptr::null();
    let err = unsafe {
        AXUIElementCopyAttributeValue(
            focused.0,
            attr_value.as_concrete_TypeRef(),
            &mut text_raw,
        )
    };
    if err != 0 || text_raw.is_null() {
        return CursorPrecedingChar::Unknown;
    }
    let text_guard = CfGuard(text_raw);

    unsafe {
        if CFGetTypeID(text_guard.0) != CFStringGetTypeID() {
            return CursorPrecedingChar::Unknown;
        }
        let cf_str = text_guard.0 as CFStringRef;
        let len = CFStringGetLength(cf_str);
        if range.location > len {
            return CursorPrecedingChar::Unknown;
        }
        let prev_unit = CFStringGetCharacterAtIndex(cf_str, range.location - 1);
        if let Some(ch) = char::from_u32(u32::from(prev_unit)) {
            CursorPrecedingChar::Char(ch)
        } else {
            // Surrogate pair (e.g. emoji right before cursor): treat as non-whitespace word char
            CursorPrecedingChar::Char('a')
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn char_before_focused_cursor() -> CursorPrecedingChar {
    CursorPrecedingChar::Unknown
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

/// Shows the HUD window above all spaces without making it key or activating dicta.
pub fn show_hud_no_focus(window: &WebviewWindow) {
    let win = window.clone();
    let _ = window.run_on_main_thread(move || {
        configure_hud_window(&win);

        #[cfg(target_os = "macos")]
        {
            use objc2::msg_send;
            use objc2_app_kit::NSWindow;

            if let Ok(raw_ptr) = win.ns_window() {
                if !raw_ptr.is_null() {
                    unsafe {
                        let ns_win = &*(raw_ptr as *const NSWindow);
                        let _: () = msg_send![ns_win, orderFrontRegardless];
                    }
                    return;
                }
            }
        }

        let _ = win.show();
    });
}

/// Hides the HUD window natively without disturbing the frontmost application's focus.
pub fn hide_hud_window(window: &WebviewWindow) {
    let win = window.clone();
    let _ = window.run_on_main_thread(move || {
        #[cfg(target_os = "macos")]
        {
            use objc2::msg_send;
            use objc2::runtime::AnyObject;
            use objc2_app_kit::NSWindow;

            if let Ok(raw_ptr) = win.ns_window() {
                if !raw_ptr.is_null() {
                    unsafe {
                        let ns_win = &*(raw_ptr as *const NSWindow);
                        let _: () = msg_send![ns_win, orderOut: std::ptr::null::<AnyObject>()];
                    }
                    return;
                }
            }
        }

        let _ = win.hide();
    });
}

pub fn position_hud_bottom_center(window: &WebviewWindow) {
    let Ok(Some(monitor)) = window.primary_monitor() else {
        return;
    };
    let scale = monitor.scale_factor();
    let work = monitor.work_area();

    let hud_w = (280.0 * scale) as i32;
    let hud_h = (60.0 * scale) as i32;
    let bottom_margin = (10.0 * scale) as i32;

    let x = work.position.x + ((work.size.width as i32 - hud_w) / 2);
    let y = work.position.y + (work.size.height as i32 - hud_h - bottom_margin);

    let _ = window.set_position(PhysicalPosition::new(x, y));
}
