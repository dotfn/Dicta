pub mod target_anchor;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorPrecedingChar {
    /// Cursor is at position 0 of the focused text field.
    AtStart,
    /// Exact character immediately before the cursor.
    Char(char),
    /// Could not inspect focused text field (e.g. non-AX web/Electron field or permission denied).
    #[default]
    Unknown,
}

/// Snapshot of the focused macOS input element read in < 2 ms via Accessibility (`AXUIElement`).
/// Feeds Whisper's `initial_prompt` and cursor-aware casing/formatting.
#[derive(Debug, Clone, Default)]
pub struct CursorContext {
    pub preceding_char: CursorPrecedingChar,
    /// Up to the last ~160 characters immediately before the caret.
    pub preceding_text: String,
    /// Frontmost macOS application bundle identifier (e.g. `com.apple.Terminal`).
    pub bundle_id: Option<String>,
}

/// Returns true when the focused macOS app is a terminal or code editor where
/// forced capitalization or prose punctuation can break commands/identifiers.
pub fn is_code_or_terminal_app(bundle_id: Option<&str>) -> bool {
    let Some(id) = bundle_id else {
        return false;
    };
    let lower = id.to_ascii_lowercase();
    lower.contains("terminal")
        || lower.contains("iterm")
        || lower.contains("ghostty")
        || lower.contains("warp")
        || lower.contains("alacritty")
        || lower.contains("kitty")
        || lower.contains("wezterm")
        || lower.contains("vscode")
        || lower.contains("todesktop.230313mzl4w4u92") // Cursor
        || lower.contains("dev.zed.zed")
        || lower.contains("xcode")
        || lower.contains("jetbrains")
        || lower.contains("windsurf")
        || lower.contains("orca")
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

#[cfg(target_os = "macos")]
pub fn frontmost_application_bundle_id() -> Option<String> {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSString;

    let cls = AnyClass::get(c"NSWorkspace")?;
    let workspace: *const AnyObject = unsafe { msg_send![cls, sharedWorkspace] };
    if workspace.is_null() {
        return None;
    }
    let app: *const AnyObject = unsafe { msg_send![workspace, frontmostApplication] };
    if app.is_null() {
        return None;
    }
    let bundle_ns: *const NSString = unsafe { msg_send![app, bundleIdentifier] };
    if bundle_ns.is_null() {
        return None;
    }
    Some(unsafe { &*bundle_ns }.to_string())
}

#[cfg(not(target_os = "macos"))]
pub fn frontmost_application_bundle_id() -> Option<String> {
    None
}

/// Inspects the focused macOS UI element via Accessibility API to learn both the
/// preceding character and up to ~160 characters of text before the caret, along with
/// the frontmost application's bundle identifier.
#[cfg(target_os = "macos")]
pub fn focused_cursor_context() -> CursorContext {
    use core_foundation::base::{CFGetTypeID, CFRelease, CFRange, CFTypeRef, TCFType};
    use core_foundation::string::{
        CFString, CFStringGetCharacters, CFStringGetLength, CFStringGetTypeID, CFStringRef,
    };
    use std::ffi::c_void;

    let bundle_id = frontmost_application_bundle_id();
    let mut ctx = CursorContext {
        preceding_char: CursorPrecedingChar::Unknown,
        preceding_text: String::new(),
        bundle_id,
    };

    if !is_accessibility_trusted() {
        return ctx;
    }

    type AXUIElementRef = *const c_void;
    type AXValueRef = *const c_void;

    const K_AX_VALUE_CF_RANGE_TYPE: u32 = 4;
    const MAX_PRECEDING_UNITS: isize = 160;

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
        return ctx;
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
        return ctx;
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
        return ctx;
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
        return ctx;
    }
    if range.location == 0 {
        ctx.preceding_char = CursorPrecedingChar::AtStart;
        return ctx;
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
        return ctx;
    }
    let text_guard = CfGuard(text_raw);

    unsafe {
        if CFGetTypeID(text_guard.0) != CFStringGetTypeID() {
            return ctx;
        }
        let cf_str = text_guard.0 as CFStringRef;
        let len = CFStringGetLength(cf_str);
        if range.location > len {
            return ctx;
        }
        let window_start = (range.location - MAX_PRECEDING_UNITS).max(0);
        let window_len = (range.location - window_start) as usize;
        let mut utf16 = vec![0u16; window_len];
        CFStringGetCharacters(
            cf_str,
            CFRange {
                location: window_start,
                length: window_len as isize,
            },
            utf16.as_mut_ptr(),
        );
        let preceding = String::from_utf16_lossy(&utf16);
        ctx.preceding_char = match preceding.chars().last() {
            Some(ch) => CursorPrecedingChar::Char(ch),
            None => CursorPrecedingChar::Unknown,
        };
        ctx.preceding_text = preceding;
    }
    ctx
}

#[cfg(not(target_os = "macos"))]
pub fn focused_cursor_context() -> CursorContext {
    CursorContext::default()
}

/// Inspects the focused macOS UI element via Accessibility API to learn the character
/// immediately before the caret, so consecutive dictations insert a space only when needed.
pub fn char_before_focused_cursor() -> CursorPrecedingChar {
    focused_cursor_context().preceding_char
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

/// Registers a macOS `NSWorkspaceDidWakeNotification` observer so `dicta` automatically
/// re-enables its global `CGEventTap` after the MacBook wakes from sleep.
#[cfg(target_os = "macos")]
pub fn register_wake_observer(on_wake: impl Fn() + Send + Sync + 'static) {
    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSString;

    let Some(ws_cls) = AnyClass::get(c"NSWorkspace") else {
        return;
    };
    let workspace: *const AnyObject = unsafe { msg_send![ws_cls, sharedWorkspace] };
    if workspace.is_null() {
        return;
    }
    let center: *const AnyObject = unsafe { msg_send![workspace, notificationCenter] };
    if center.is_null() {
        return;
    }

    let name = NSString::from_str("NSWorkspaceDidWakeNotification");
    let block = RcBlock::new(move |_notif: *const AnyObject| {
        on_wake();
    });
    let _observer: *const AnyObject = unsafe {
        msg_send![
            center,
            addObserverForName: &*name,
            object: std::ptr::null::<AnyObject>(),
            queue: std::ptr::null::<AnyObject>(),
            usingBlock: &*block
        ]
    };
    // Intentionally leak the long-lived app-lifetime observer block so it stays valid until quit.
    std::mem::forget(block);
}

#[cfg(not(target_os = "macos"))]
pub fn register_wake_observer(_on_wake: impl Fn() + Send + Sync + 'static) {}
