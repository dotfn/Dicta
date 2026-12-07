//! Target-anchor & focus-intent preservation for macOS dictation.
//!
//! Captures a lightweight snapshot (`DictationTarget`) of the focused app, window, tab title,
//! and Accessibility element at the moment dictation *begins* (not when STT finishes).
//! When injection runs, if the user temporarily switched to another window or browser tab
//! just to read something (non-editable focus), dicta restores the original app/window/tab
//! or holds the text safely in the clipboard and auto-pastes as soon as the user returns.

use super::{
    focused_cursor_context, frontmost_application_bundle_id, frontmost_application_pid,
    is_accessibility_trusted, CursorContext,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusEditability {
    /// Focused UI element clearly accepts typed/pasted text.
    Editable,
    /// Focused UI element is read-only / structural (web page body, button, scroll area, desktop).
    NonEditable,
    /// Accessibility unavailable or element did not expose enough attributes; fail-open.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetResolution {
    /// Paste directly at current focus (same field, or user intentionally focused a new input).
    PasteAtCurrent,
    /// Original app/window/tab/field was automatically restored; paste now.
    RestoredAndPaste,
    /// User is viewing a non-editable window/tab and automatic restore wasn't possible.
    /// Hold text in clipboard and watch briefly for user to return to the original target.
    WaitForReturn,
    /// No editable field was focused at start or end; keep text safely copied without firing ⌘V.
    CopyOnlyNoField,
}

/// Pure decision helper so every focus transition scenario is unit-tested independently of AppKit.
///
/// Key macOS reality: Electron, Chromium, WKWebView, and custom-canvas apps (Slack, Orca,
/// Notion, Claude, Chrome) often report `AXWebArea`/`AXGroup`/`AXWindow` instead of
/// `AXTextArea` even when a text input has active keyboard focus and `⌘V` works.
/// Therefore:
/// - Staying in the **same app & same window/tab** ALWAYS pastes (never falsely blocks `⌘V`).
/// - Switching to a **different app or tab** while dictating checks whether the new view
///   has an explicitly editable input (`Editable` -> user clicked a new input intentionally,
///   paste there; otherwise -> restore the anchored original app/window/tab or wait for return).
pub fn classify_focus_transition(
    anchor_enabled: bool,
    same_app: bool,
    same_window_title: bool,
    current_editability: FocusEditability,
) -> FocusTransition {
    // Same app & same window/tab: always honor the user's current position so Electron/WebView
    // inputs where AX doesn't report `AXEditable` never get falsely blocked.
    if same_app && same_window_title {
        return FocusTransition::PasteAtCurrent;
    }

    // User switched to a different app or tab.
    if !anchor_enabled {
        return FocusTransition::PasteAtCurrent;
    }

    match current_editability {
        // User explicitly focused a text input in the new app/tab -> respect their new target.
        FocusEditability::Editable => FocusTransition::PasteAtCurrent,
        // New app/tab is read-only / non-editable (or unknown web page) -> user only switched to
        // look something up; restore the original app/window/tab (or hold until they return).
        FocusEditability::NonEditable | FocusEditability::Unknown => {
            FocusTransition::TryRestoreOriginal
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusTransition {
    PasteAtCurrent,
    TryRestoreOriginal,
    CopyOnlyNoField,
}

/// Strips trailing browser application suffixes from window titles so Chrome/Brave/Safari/Edge
/// window titles match their corresponding tab `AXTitle` values cleanly.
pub fn normalize_window_title(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    const SUFFIXES: &[&str] = &[
        " - Google Chrome",
        " - Chromium",
        " - Brave",
        " - Microsoft Edge",
        " — Mozilla Firefox",
        " - Mozilla Firefox",
        " - Arc",
        " - Vivaldi",
        " - Opera",
        " - Safari",
        " – Safari",
        " — Safari",
    ];
    for suffix in SUFFIXES {
        if let Some(stripped) = trimmed.strip_suffix(suffix) {
            return stripped.trim().to_string();
        }
    }
    trimmed.to_string()
}

/// Returns true when two normalized window/tab titles represent the same tab or document,
/// tolerating minor unread-count or truncation differences.
pub fn titles_match(target_norm: &str, candidate_raw: &str) -> bool {
    let t = target_norm.trim().to_lowercase();
    let c = normalize_window_title(candidate_raw).to_lowercase();
    if t.is_empty() || c.is_empty() {
        return false;
    }
    if t == c {
        return true;
    }
    // Strip trailing Chromium status tags like " - Audio playing"
    let c_clean = c
        .strip_suffix(" - audio playing")
        .or_else(|| c.strip_suffix(" - audio muted"))
        .or_else(|| c.strip_suffix(" - reproduciendo audio"))
        .unwrap_or(&c)
        .trim();
    if t == c_clean {
        return true;
    }
    if t.len() >= 6 && c_clean.len() >= 6 {
        return c_clean.starts_with(&t) || t.starts_with(c_clean);
    }
    false
}

/// Terminal emulators often don't expose `AXEditable = true` or settable `AXValue`
/// even though keyboard paste works directly in their main view.
pub fn is_terminal_bundle(bundle_id: Option<&str>) -> bool {
    let Some(id) = bundle_id else {
        return false;
    };
    let lower = id.to_ascii_lowercase();
    lower.contains("com.apple.terminal")
        || lower.contains("iterm")
        || lower.contains("ghostty")
        || lower.contains("warp")
        || lower.contains("alacritty")
        || lower.contains("kitty")
        || lower.contains("wezterm")
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use core_foundation::array::{CFArrayGetCount, CFArrayGetTypeID, CFArrayGetValueAtIndex, CFArrayRef};
    use core_foundation::base::{CFGetTypeID, CFRelease, CFRetain, CFTypeRef, TCFType};
    use core_foundation::boolean::{CFBoolean, CFBooleanGetTypeID, CFBooleanRef};
    use core_foundation::string::{
        CFString, CFStringGetCharacters, CFStringGetLength, CFStringGetTypeID, CFStringRef,
    };
    use core_foundation::base::CFRange;
    use std::collections::VecDeque;
    use std::ffi::c_void;
    use std::time::Duration;

    type AXUIElementRef = *const c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateSystemWide() -> AXUIElementRef;
        fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
        fn AXUIElementCopyAttributeValue(
            element: AXUIElementRef,
            attribute: CFStringRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXUIElementIsAttributeSettable(
            element: AXUIElementRef,
            attribute: CFStringRef,
            settable: *mut u8,
        ) -> i32;
        fn AXUIElementSetAttributeValue(
            element: AXUIElementRef,
            attribute: CFStringRef,
            value: CFTypeRef,
        ) -> i32;
        fn AXUIElementPerformAction(element: AXUIElementRef, action: CFStringRef) -> i32;
    }

    /// RAII wrapper for a retained `AXUIElementRef` (CFType).
    pub struct OwnedAxElement(AXUIElementRef);

    // Apple Accessibility IPC element handles are thread-safe immutable references.
    unsafe impl Send for OwnedAxElement {}
    unsafe impl Sync for OwnedAxElement {}

    impl OwnedAxElement {
        /// Takes ownership of an already-retained `AXUIElementRef` (Create/Copy rule).
        unsafe fn from_owned(raw: AXUIElementRef) -> Option<Self> {
            if raw.is_null() {
                None
            } else {
                Some(Self(raw))
            }
        }

        /// Retains a borrowed `AXUIElementRef` (Get rule, e.g. from `CFArrayGetValueAtIndex`).
        unsafe fn from_borrowed(raw: AXUIElementRef) -> Option<Self> {
            if raw.is_null() {
                None
            } else {
                CFRetain(raw);
                Some(Self(raw))
            }
        }

        fn as_ptr(&self) -> AXUIElementRef {
            self.0
        }
    }

    impl Clone for OwnedAxElement {
        fn clone(&self) -> Self {
            unsafe {
                CFRetain(self.0);
            }
            Self(self.0)
        }
    }

    impl Drop for OwnedAxElement {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    struct CfGuard(CFTypeRef);
    impl Drop for CfGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    #[derive(Clone)]
    pub struct DictationTarget {
        pub pid: Option<i32>,
        pub bundle_id: Option<String>,
        pub window_title: Option<String>,
        pub normalized_window_title: String,
        pub was_editable: bool,
        pub cursor_context: CursorContext,
        pub window_ref: Option<OwnedAxElement>,
        pub element_ref: Option<OwnedAxElement>,
    }

    impl Default for DictationTarget {
        fn default() -> Self {
            Self {
                pid: None,
                bundle_id: None,
                window_title: None,
                normalized_window_title: String::new(),
                was_editable: false,
                cursor_context: CursorContext::default(),
                window_ref: None,
                element_ref: None,
            }
        }
    }

    fn cf_string_to_rust(cf_raw: CFTypeRef) -> Option<String> {
        if cf_raw.is_null() {
            return None;
        }
        unsafe {
            if CFGetTypeID(cf_raw) != CFStringGetTypeID() {
                return None;
            }
            let cf_str = cf_raw as CFStringRef;
            let len = CFStringGetLength(cf_str);
            if len <= 0 {
                return Some(String::new());
            }
            let mut buf = vec![0u16; len as usize];
            CFStringGetCharacters(
                cf_str,
                CFRange {
                    location: 0,
                    length: len,
                },
                buf.as_mut_ptr(),
            );
            Some(String::from_utf16_lossy(&buf))
        }
    }

    fn copy_attr_raw(el: AXUIElementRef, attr: &str) -> Option<CfGuard> {
        if el.is_null() {
            return None;
        }
        let key = CFString::new(attr);
        let mut raw: CFTypeRef = std::ptr::null();
        let err = unsafe { AXUIElementCopyAttributeValue(el, key.as_concrete_TypeRef(), &mut raw) };
        if err == 0 && !raw.is_null() {
            Some(CfGuard(raw))
        } else {
            None
        }
    }

    fn copy_attr_string(el: AXUIElementRef, attr: &str) -> Option<String> {
        let guard = copy_attr_raw(el, attr)?;
        cf_string_to_rust(guard.0)
    }

    fn copy_attr_bool(el: AXUIElementRef, attr: &str) -> Option<bool> {
        let guard = copy_attr_raw(el, attr)?;
        unsafe {
            if CFGetTypeID(guard.0) == CFBooleanGetTypeID() {
                let b = CFBoolean::wrap_under_get_rule(guard.0 as CFBooleanRef);
                Some(bool::from(b))
            } else {
                None
            }
        }
    }

    fn is_attr_settable(el: AXUIElementRef, attr: &str) -> bool {
        if el.is_null() {
            return false;
        }
        let key = CFString::new(attr);
        let mut settable: u8 = 0;
        let err = unsafe {
            AXUIElementIsAttributeSettable(el, key.as_concrete_TypeRef(), &mut settable)
        };
        err == 0 && settable != 0
    }

    fn copy_focused_element() -> Option<OwnedAxElement> {
        let sys = unsafe { OwnedAxElement::from_owned(AXUIElementCreateSystemWide()) }?;
        let key = CFString::new("AXFocusedUIElement");
        let mut raw: CFTypeRef = std::ptr::null();
        let err = unsafe {
            AXUIElementCopyAttributeValue(sys.as_ptr(), key.as_concrete_TypeRef(), &mut raw)
        };
        if err == 0 {
            unsafe { OwnedAxElement::from_owned(raw) }
        } else {
            None
        }
    }

    fn copy_focused_window(pid: i32) -> Option<OwnedAxElement> {
        let app_ax = unsafe { OwnedAxElement::from_owned(AXUIElementCreateApplication(pid)) }?;
        for attr in ["AXFocusedWindow", "AXMainWindow"] {
            let key = CFString::new(attr);
            let mut raw: CFTypeRef = std::ptr::null();
            let err = unsafe {
                AXUIElementCopyAttributeValue(app_ax.as_ptr(), key.as_concrete_TypeRef(), &mut raw)
            };
            if err == 0 && !raw.is_null() {
                return unsafe { OwnedAxElement::from_owned(raw) };
            }
        }
        None
    }

    fn classify_ax_element(el: AXUIElementRef, bundle_id: Option<&str>) -> FocusEditability {
        let role = copy_attr_string(el, "AXRole").unwrap_or_default();
        let subrole = copy_attr_string(el, "AXSubrole").unwrap_or_default();

        // Explicit editable roles across AppKit, WebKit, Chromium, and Electron
        if matches!(
            role.as_str(),
            "AXTextField" | "AXTextArea" | "AXComboBox" | "AXSearchField"
        ) || matches!(subrole.as_str(), "AXSearchField" | "AXSecureTextField")
        {
            if copy_attr_bool(el, "AXEnabled") == Some(false) {
                return FocusEditability::NonEditable;
            }
            return FocusEditability::Editable;
        }

        // Chromium / WebKit expose `AXEditable` on contenteditable / rich-text editors
        if copy_attr_bool(el, "AXEditable") == Some(true) {
            return FocusEditability::Editable;
        }

        // Any element where `AXSelectedText` or `AXValue` is settable accepts text input
        if is_attr_settable(el, "AXSelectedText") || is_attr_settable(el, "AXValue") {
            return FocusEditability::Editable;
        }

        // Terminal emulators accept keystrokes/paste in their main canvas without AXValue settable
        if is_terminal_bundle(bundle_id)
            && !matches!(
                role.as_str(),
                "AXMenuItem" | "AXMenu" | "AXButton" | "AXToolbar" | "AXTabGroup"
            )
        {
            return FocusEditability::Editable;
        }

        // Clearly non-editable structural/read-only elements (e.g. web article body, tab bar,
        // buttons, links, scroll areas, Finder icons, desktop).
        if matches!(
            role.as_str(),
            "AXWebArea"
                | "AXWindow"
                | "AXScrollArea"
                | "AXGroup"
                | "AXStaticText"
                | "AXButton"
                | "AXLink"
                | "AXImage"
                | "AXToolbar"
                | "AXTabGroup"
                | "AXRadioButton"
                | "AXList"
                | "AXOutline"
                | "AXTable"
                | "AXRow"
                | "AXCell"
                | "AXHeading"
                | "AXApplication"
        ) {
            return FocusEditability::NonEditable;
        }

        FocusEditability::Unknown
    }

    pub fn current_focus_editability() -> FocusEditability {
        if !is_accessibility_trusted() {
            return FocusEditability::Unknown;
        }
        let bundle_id = frontmost_application_bundle_id();
        let Some(focused) = copy_focused_element() else {
            // If a terminal is frontmost and didn't report AXFocusedUIElement, fail-open
            if is_terminal_bundle(bundle_id.as_deref()) {
                return FocusEditability::Editable;
            }
            return FocusEditability::NonEditable;
        };
        classify_ax_element(focused.as_ptr(), bundle_id.as_deref())
    }

    pub fn current_window_title(pid: Option<i32>) -> Option<String> {
        if !is_accessibility_trusted() {
            return None;
        }
        let pid = pid?;
        let win = copy_focused_window(pid)?;
        copy_attr_string(win.as_ptr(), "AXTitle").filter(|s| !s.trim().is_empty())
    }

    /// Captures the user's intended dictation destination right when recording starts (< 2 ms).
    pub fn capture_dictation_target() -> DictationTarget {
        let pid = frontmost_application_pid();
        let bundle_id = frontmost_application_bundle_id();
        let cursor_context = focused_cursor_context();

        if !is_accessibility_trusted() {
            return DictationTarget {
                pid,
                bundle_id,
                cursor_context,
                ..Default::default()
            };
        }

        let window_ref = pid.and_then(copy_focused_window);
        let window_title = window_ref
            .as_ref()
            .and_then(|w| copy_attr_string(w.as_ptr(), "AXTitle"))
            .filter(|s| !s.trim().is_empty());
        let normalized_window_title = window_title
            .as_deref()
            .map(normalize_window_title)
            .unwrap_or_default();

        let element_ref = copy_focused_element();
        let editability = match &element_ref {
            Some(el) => classify_ax_element(el.as_ptr(), bundle_id.as_deref()),
            None => {
                if is_terminal_bundle(bundle_id.as_deref()) {
                    FocusEditability::Editable
                } else {
                    FocusEditability::NonEditable
                }
            }
        };

        DictationTarget {
            pid,
            bundle_id,
            window_title,
            normalized_window_title,
            was_editable: editability == FocusEditability::Editable,
            cursor_context,
            window_ref,
            element_ref,
        }
    }

    fn activate_app_pid(pid: i32) -> bool {
        use objc2::msg_send;
        use objc2::runtime::{AnyClass, AnyObject, Bool};

        let Some(cls) = AnyClass::get(c"NSRunningApplication") else {
            return false;
        };
        let app: *const AnyObject =
            unsafe { msg_send![cls, runningApplicationWithProcessIdentifier: pid] };
        if app.is_null() {
            return false;
        }
        // NSApplicationActivateIgnoringOtherApps = 1 << 1 (2)
        let ok: Bool = unsafe { msg_send![app, activateWithOptions: 2usize] };
        ok.as_bool()
    }

    fn raise_window(window: &OwnedAxElement) -> bool {
        let action = CFString::new("AXRaise");
        let err = unsafe { AXUIElementPerformAction(window.as_ptr(), action.as_concrete_TypeRef()) };
        err == 0
    }

    fn focus_element(element: &OwnedAxElement) -> bool {
        let attr = CFString::new("AXFocused");
        let val = CFBoolean::true_value();
        let err = unsafe {
            AXUIElementSetAttributeValue(
                element.as_ptr(),
                attr.as_concrete_TypeRef(),
                val.as_CFTypeRef(),
            )
        };
        err == 0
    }

    /// Bounded BFS inside `window` to find a browser tab (`AXRadioButton` inside an `AXTabGroup`)
    /// matching `target_norm_title` and press it (`AXPress`). Works on Safari, Chrome, Brave, Edge.
    fn try_activate_browser_tab(window: &OwnedAxElement, target_norm_title: &str) -> bool {
        if target_norm_title.is_empty() {
            return false;
        }

        const MAX_DEPTH: usize = 6;
        const MAX_NODES: usize = 200;

        let mut queue: VecDeque<(OwnedAxElement, usize, bool)> = VecDeque::new();
        queue.push_back((window.clone(), 0, false));
        let mut visited = 0usize;

        while let Some((node, depth, inside_tab_group)) = queue.pop_front() {
            visited += 1;
            if visited > MAX_NODES {
                break;
            }

            let role = copy_attr_string(node.as_ptr(), "AXRole").unwrap_or_default();
            let now_in_tabs = inside_tab_group || role == "AXTabGroup";

            if now_in_tabs && matches!(role.as_str(), "AXRadioButton" | "AXTab") {
                let title = copy_attr_string(node.as_ptr(), "AXTitle")
                    .or_else(|| copy_attr_string(node.as_ptr(), "AXDescription"))
                    .unwrap_or_default();
                if titles_match(target_norm_title, &title) {
                    let press = CFString::new("AXPress");
                    let err = unsafe {
                        AXUIElementPerformAction(node.as_ptr(), press.as_concrete_TypeRef())
                    };
                    if err == 0 {
                        return true;
                    }
                }
                continue;
            }

            // Skip deep web DOM content so we only inspect window chrome / tab strip
            if role == "AXWebArea" || depth >= MAX_DEPTH {
                continue;
            }

            // Prefer AXTabs when directly on an AXTabGroup, otherwise AXChildren
            let attr_name = if role == "AXTabGroup" {
                "AXTabs"
            } else {
                "AXChildren"
            };
            let Some(children_guard) = copy_attr_raw(node.as_ptr(), attr_name)
                .or_else(|| copy_attr_raw(node.as_ptr(), "AXChildren"))
            else {
                continue;
            };

            unsafe {
                if CFGetTypeID(children_guard.0) != CFArrayGetTypeID() {
                    continue;
                }
                let arr = children_guard.0 as CFArrayRef;
                let count = CFArrayGetCount(arr).min(48);
                for idx in 0..count {
                    let item = CFArrayGetValueAtIndex(arr, idx);
                    if let Some(child) = OwnedAxElement::from_borrowed(item) {
                        queue.push_back((child, depth + 1, now_in_tabs));
                    }
                }
            }
        }

        false
    }

    /// Evaluates current focus vs the anchored `DictationTarget` and, when appropriate,
    /// restores the original app, window, browser tab, and/or input field before pasting.
    pub fn resolve_and_restore_target(
        target: Option<&DictationTarget>,
        anchor_enabled: bool,
    ) -> TargetResolution {
        if !is_accessibility_trusted() {
            return TargetResolution::PasteAtCurrent;
        }

        let current_pid = frontmost_application_pid();
        let current_edit = current_focus_editability();
        let current_title_norm = current_window_title(current_pid)
            .as_deref()
            .map(normalize_window_title)
            .unwrap_or_default();

        let Some(target) = target else {
            return TargetResolution::PasteAtCurrent;
        };

        let same_app = target.pid.is_some() && target.pid == current_pid;
        let same_window_title = target.normalized_window_title.is_empty()
            || current_title_norm.is_empty()
            || titles_match(&target.normalized_window_title, &current_title_norm);

        match classify_focus_transition(
            anchor_enabled,
            same_app,
            same_window_title,
            current_edit,
        ) {
            FocusTransition::PasteAtCurrent => {
                // If user stayed on the same page but accidentally blurred a known native input,
                // gently refocus it before pasting; still paste even if AX doesn't confirm.
                if same_app
                    && same_window_title
                    && target.was_editable
                    && current_edit == FocusEditability::NonEditable
                {
                    if let Some(el) = &target.element_ref {
                        if focus_element(el) {
                            std::thread::sleep(Duration::from_millis(30));
                        }
                    }
                }
                TargetResolution::PasteAtCurrent
            }
            FocusTransition::CopyOnlyNoField => TargetResolution::CopyOnlyNoField,
            FocusTransition::TryRestoreOriginal => {
                // Step 1: If we switched to a different app, reactivate the original app & window.
                if !same_app {
                    if let Some(pid) = target.pid {
                        activate_app_pid(pid);
                        if let Some(win) = &target.window_ref {
                            let _ = raise_window(win);
                        }
                        if let Some(el) = &target.element_ref {
                            let _ = focus_element(el);
                        }
                        std::thread::sleep(Duration::from_millis(70));
                        if frontmost_application_pid() == Some(pid) {
                            return TargetResolution::RestoredAndPaste;
                        }
                    }
                    return TargetResolution::WaitForReturn;
                }

                // Step 2: Same app, different tab/window title -> try switching back to original tab/window.
                if !same_window_title {
                    let mut restored = false;
                    if let Some(win) = &target.window_ref {
                        let _ = raise_window(win);
                        if !target.normalized_window_title.is_empty() {
                            restored = try_activate_browser_tab(win, &target.normalized_window_title);
                        }
                    }
                    if restored {
                        std::thread::sleep(Duration::from_millis(80));
                        if let Some(el) = &target.element_ref {
                            let _ = focus_element(el);
                            std::thread::sleep(Duration::from_millis(25));
                        }
                        let after_title = current_window_title(current_pid)
                            .as_deref()
                            .map(normalize_window_title)
                            .unwrap_or_default();
                        if after_title.is_empty()
                            || titles_match(&target.normalized_window_title, &after_title)
                        {
                            return TargetResolution::RestoredAndPaste;
                        }
                    }
                    return TargetResolution::WaitForReturn;
                }

                TargetResolution::PasteAtCurrent
            }
        }
    }

    /// Checks whether the user has returned to the anchored app and window/tab.
    pub fn has_returned_to_target(target: &DictationTarget) -> bool {
        if !is_accessibility_trusted() {
            return false;
        }
        let current_pid = frontmost_application_pid();
        if target.pid.is_some() && current_pid != target.pid {
            return false;
        }
        if !target.normalized_window_title.is_empty() {
            let current_title = current_window_title(current_pid)
                .as_deref()
                .map(normalize_window_title)
                .unwrap_or_default();
            if current_title.is_empty()
                || !titles_match(&target.normalized_window_title, &current_title)
            {
                return false;
            }
        }
        // User returned to the original app & tab: refocus original element if still valid,
        // and allow auto-paste even in Electron/WebView apps where AXEditable isn't exposed.
        if let Some(el) = &target.element_ref {
            let _ = focus_element(el);
            std::thread::sleep(Duration::from_millis(35));
        }
        true
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;

    #[derive(Clone, Default)]
    pub struct DictationTarget {
        pub pid: Option<i32>,
        pub bundle_id: Option<String>,
        pub window_title: Option<String>,
        pub normalized_window_title: String,
        pub was_editable: bool,
        pub cursor_context: CursorContext,
    }

    pub fn capture_dictation_target() -> DictationTarget {
        DictationTarget::default()
    }

    pub fn resolve_and_restore_target(
        _target: Option<&DictationTarget>,
        _anchor_enabled: bool,
    ) -> TargetResolution {
        TargetResolution::PasteAtCurrent
    }

    pub fn has_returned_to_target(_target: &DictationTarget) -> bool {
        false
    }
}

pub use imp::{
    capture_dictation_target, has_returned_to_target, resolve_and_restore_target, DictationTarget,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_browser_window_titles_and_matches_tabs() {
        assert_eq!(
            normalize_window_title("Inbox (3) - Gmail - Google Chrome"),
            "Inbox (3) - Gmail"
        );
        assert_eq!(
            normalize_window_title("PR #2 · dotfn/dicta — Mozilla Firefox"),
            "PR #2 · dotfn/dicta"
        );
        assert!(titles_match(
            "Inbox (3) - Gmail",
            "Inbox (3) - Gmail - Audio playing"
        ));
        assert!(titles_match("GitHub - dotfn/dicta", "GitHub - dotfn/dicta - Brave"));
        assert!(!titles_match("Slack | general", "YouTube - Music"));
    }

    #[test]
    fn classifies_focus_transitions_preserving_user_intent() {
        // Same app & same window/tab -> ALWAYS paste (even in Electron/WebView where AX reports NonEditable/Unknown)
        assert_eq!(
            classify_focus_transition(true, true, true, FocusEditability::Editable),
            FocusTransition::PasteAtCurrent
        );
        assert_eq!(
            classify_focus_transition(true, true, true, FocusEditability::NonEditable),
            FocusTransition::PasteAtCurrent
        );
        assert_eq!(
            classify_focus_transition(true, true, true, FocusEditability::Unknown),
            FocusTransition::PasteAtCurrent
        );
        // Switched to another tab/app AND clicked an editable input -> respect explicit new focus
        assert_eq!(
            classify_focus_transition(true, false, false, FocusEditability::Editable),
            FocusTransition::PasteAtCurrent
        );
        // Switched to another tab to read (non-editable or unknown web page) -> try restoring original tab
        assert_eq!(
            classify_focus_transition(true, true, false, FocusEditability::NonEditable),
            FocusTransition::TryRestoreOriginal
        );
        assert_eq!(
            classify_focus_transition(true, true, false, FocusEditability::Unknown),
            FocusTransition::TryRestoreOriginal
        );
        // Switched to another app to read -> try restoring original app/window
        assert_eq!(
            classify_focus_transition(true, false, false, FocusEditability::NonEditable),
            FocusTransition::TryRestoreOriginal
        );
        // Anchor disabled -> always paste at current focus
        assert_eq!(
            classify_focus_transition(false, true, false, FocusEditability::NonEditable),
            FocusTransition::PasteAtCurrent
        );
    }
}
