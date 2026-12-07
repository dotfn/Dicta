use crate::config::{AppConfig, HotkeyChoice, TriggerMode};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    HoldDown,
    HoldUp,
    Toggle,
    Cancel,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const KEYCODE_ESCAPE: u16 = 53;

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_SHIFT: u64 = 0x0002_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_CONTROL: u64 = 0x0004_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_ALTERNATE: u64 = 0x0008_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_COMMAND: u64 = 0x0010_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_SECONDARY_FN: u64 = 0x0080_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const PRIMARY_MODIFIERS_MASK: u64 = FLAG_SHIFT | FLAG_CONTROL | FLAG_ALTERNATE | FLAG_COMMAND;

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn target_flag_for(hotkey: HotkeyChoice) -> u64 {
    match hotkey {
        HotkeyChoice::RightOption | HotkeyChoice::LeftOption => FLAG_ALTERNATE,
        HotkeyChoice::RightCommand => FLAG_COMMAND,
        HotkeyChoice::RightControl => FLAG_CONTROL,
        HotkeyChoice::FnKey => FLAG_SECONDARY_FN,
    }
}

/// Pure modifier state machine step for `CGEventTap` `FlagsChanged` events.
///
/// Key guarantees:
/// - Prevents stuck `is_pressed` when macOS clears the modifier flag under a
///   different keycode (e.g. concurrent modifier press/release or mixed `63`/`179`
///   keycodes on Apple Silicon `fn`/Globe).
/// - Accepts both `kVK_Function` (`63`) and Apple Silicon Globe (`179` / `0xB3`)
///   for `HotkeyChoice::FnKey`.
/// - Rejects keys that macOS implicitly tags with `SecondaryFn` (arrows, F1–F20,
///   Home/End/PageUp/PageDown, Forward Delete) because their keycodes do not match
///   `63`/`179`, and ignores `fn` presses made while another primary modifier
///   (Shift/Control/Option/Command) is already held.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn step_modifier_state(
    is_pressed: &mut bool,
    hotkey: HotkeyChoice,
    mode: TriggerMode,
    keycode: u16,
    flags: u64,
) -> Option<HotkeyEvent> {
    let target_flag = target_flag_for(hotkey);
    let flag_active = (flags & target_flag) != 0;

    // If we thought the key was held, ANY event where the modifier flag is now 0
    // guarantees the key has been released even if keycode differed.
    if *is_pressed && !flag_active {
        *is_pressed = false;
        return match mode {
            TriggerMode::Hold => Some(HotkeyEvent::HoldUp),
            TriggerMode::Toggle => None,
        };
    }

    if !hotkey.matches_mac_keycode(keycode) {
        return None;
    }

    // Do not start dictation when pressing `fn` as part of a chord with another
    // primary modifier (e.g. Ctrl+fn+F2 or Cmd+fn), while still allowing Caps Lock.
    if hotkey == HotkeyChoice::FnKey
        && flag_active
        && !*is_pressed
        && (flags & PRIMARY_MODIFIERS_MASK) != 0
    {
        return None;
    }

    if flag_active && !*is_pressed {
        *is_pressed = true;
        match mode {
            TriggerMode::Hold => Some(HotkeyEvent::HoldDown),
            TriggerMode::Toggle => Some(HotkeyEvent::Toggle),
        }
    } else if !flag_active && *is_pressed {
        *is_pressed = false;
        match mode {
            TriggerMode::Hold => Some(HotkeyEvent::HoldUp),
            TriggerMode::Toggle => None,
        }
    } else {
        None
    }
}

/// Handles `kCGEventKeyDown` events in the global `CGEventTap`:
/// - `Esc` (keycode 53) always emits `HotkeyEvent::Cancel` so the user can abort an active
///   recording immediately (in both Hold and Toggle modes).
/// - In `Hold` mode, pressing ANY regular key while the hotkey modifier is held down
///   (e.g. `⌥+←`, `⌘+C`, `Fn+Backspace`) marks `chord_cancelled = true` and emits
///   `HotkeyEvent::Cancel`, suppressing the subsequent `HoldUp` so shortcuts never dictate.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn step_keydown_state(
    is_pressed: &mut bool,
    chord_cancelled: &mut bool,
    mode: TriggerMode,
    keycode: u16,
) -> Option<HotkeyEvent> {
    if keycode == KEYCODE_ESCAPE {
        if *is_pressed && mode == TriggerMode::Hold {
            *chord_cancelled = true;
        }
        return Some(HotkeyEvent::Cancel);
    }

    if *is_pressed && mode == TriggerMode::Hold && !*chord_cancelled {
        *chord_cancelled = true;
        return Some(HotkeyEvent::Cancel);
    }

    None
}

/// Recovery step when macOS disables the `CGEventTap` (by timeout or user input).
/// Resets `is_pressed` so the next press cannot be swallowed.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn recover_from_tap_disabled(
    is_pressed: &mut bool,
    mode: TriggerMode,
) -> Option<HotkeyEvent> {
    if *is_pressed {
        *is_pressed = false;
        if mode == TriggerMode::Hold {
            return Some(HotkeyEvent::HoldUp);
        }
    }
    None
}

pub struct GlobalHotkeyManager {
    active: Arc<AtomicBool>,
    key_held: Arc<AtomicBool>,
    mach_port_ptr: Arc<AtomicUsize>,
    config: Arc<RwLock<AppConfig>>,
    event_tx: std::sync::mpsc::Sender<HotkeyEvent>,
}

impl GlobalHotkeyManager {
    pub fn new(
        config: Arc<RwLock<AppConfig>>,
        callback: impl Fn(HotkeyEvent) + Send + Sync + 'static,
    ) -> Self {
        let (event_tx, event_rx) = std::sync::mpsc::channel::<HotkeyEvent>();

        // Dispatch hotkey callbacks on a dedicated worker thread so the macOS
        // CGEventTap callback NEVER blocks on CoreAudio or Tauri IPC and never times out.
        let _ = std::thread::Builder::new()
            .name("dicta-hotkey-dispatch".to_string())
            .spawn(move || {
                while let Ok(evt) = event_rx.recv() {
                    callback(evt);
                }
            });

        let manager = Self {
            active: Arc::new(AtomicBool::new(false)),
            key_held: Arc::new(AtomicBool::new(false)),
            mach_port_ptr: Arc::new(AtomicUsize::new(0)),
            config,
            event_tx,
        };
        manager.try_arm();
        manager
    }

    /// Re-enables the installed `CGEventTap` (e.g. after macOS wakes from sleep).
    pub fn reenable_tap(&self) {
        #[cfg(target_os = "macos")]
        {
            let raw = self.mach_port_ptr.load(Ordering::SeqCst);
            if raw != 0 {
                #[link(name = "CoreGraphics", kind = "framework")]
                extern "C" {
                    fn CGEventTapEnable(tap: *mut std::ffi::c_void, enable: bool);
                }
                unsafe { CGEventTapEnable(raw as *mut std::ffi::c_void, true) };
            }
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::SeqCst)
    }

    /// True while the configured push-to-talk modifier key is physically held down.
    pub fn is_key_held(&self) -> bool {
        self.key_held.load(Ordering::SeqCst)
    }

    /// Attempts to install the macOS CGEventTap if not already active.
    /// Safe to call repeatedly (e.g. after user grants Accessibility permission).
    pub fn try_arm(&self) -> bool {
        if self.active.load(Ordering::SeqCst) {
            return true;
        }

        #[cfg(target_os = "macos")]
        {
            self.spawn_macos_event_tap()
        }

        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    #[cfg(target_os = "macos")]
    fn spawn_macos_event_tap(&self) -> bool {
        use std::ffi::c_void;
        use std::sync::mpsc;

        type CGEventTapProxy = *mut c_void;
        type CGEventRef = *mut c_void;
        type CFMachPortRef = *mut c_void;
        type CFRunLoopSourceRef = *mut c_void;
        type CFRunLoopRef = *mut c_void;
        type CFStringRef = *const c_void;
        type CGEventMask = u64;
        type CGEventType = u32;

        const KCG_HID_EVENT_TAP: u32 = 0;
        const KCG_SESSION_EVENT_TAP: u32 = 1;
        const KCG_HEAD_INSERT_EVENT_TAP: u32 = 0;
        const KCG_EVENT_TAP_OPTION_DEFAULT: u32 = 0;
        const KCG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;
        const KCG_EVENT_KEY_DOWN: CGEventType = 10;
        const KCG_EVENT_FLAGS_CHANGED: CGEventType = 12;
        const KCG_EVENT_TAP_DISABLED_BY_TIMEOUT: CGEventType = 0xFFFF_FFFE;
        const KCG_EVENT_TAP_DISABLED_BY_USER_INPUT: CGEventType = 0xFFFF_FFFF;
        const KCG_KEYBOARD_EVENT_KEYCODE: u32 = 9;

        #[link(name = "CoreGraphics", kind = "framework")]
        extern "C" {
            fn CGEventTapCreate(
                tap: u32,
                place: u32,
                options: u32,
                events_of_interest: CGEventMask,
                callback: extern "C" fn(
                    CGEventTapProxy,
                    CGEventType,
                    CGEventRef,
                    *mut c_void,
                ) -> CGEventRef,
                user_info: *mut c_void,
            ) -> CFMachPortRef;
            fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
            fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
            fn CGEventGetFlags(event: CGEventRef) -> u64;
            fn CGPreflightListenEventAccess() -> bool;
        }

        #[link(name = "CoreFoundation", kind = "framework")]
        extern "C" {
            fn CFMachPortCreateRunLoopSource(
                allocator: *const c_void,
                port: CFMachPortRef,
                order: isize,
            ) -> CFRunLoopSourceRef;
            fn CFRunLoopGetCurrent() -> CFRunLoopRef;
            fn CFRunLoopAddSource(
                rl: CFRunLoopRef,
                source: CFRunLoopSourceRef,
                mode: CFStringRef,
            );
            fn CFRunLoopRun();
            static kCFRunLoopCommonModes: CFStringRef;
        }

        struct TapContext {
            config: Arc<RwLock<AppConfig>>,
            event_tx: std::sync::mpsc::Sender<HotkeyEvent>,
            key_held: Arc<AtomicBool>,
            mach_port: CFMachPortRef,
            is_pressed: bool,
            chord_cancelled: bool,
            last_hotkey: Option<HotkeyChoice>,
        }

        extern "C" fn tap_callback(
            _proxy: CGEventTapProxy,
            event_type: CGEventType,
            event: CGEventRef,
            user_info: *mut c_void,
        ) -> CGEventRef {
            if user_info.is_null() {
                return event;
            }
            let ctx = unsafe { &mut *(user_info as *mut TapContext) };

            if event_type == KCG_EVENT_TAP_DISABLED_BY_TIMEOUT
                || event_type == KCG_EVENT_TAP_DISABLED_BY_USER_INPUT
            {
                if !ctx.mach_port.is_null() {
                    unsafe { CGEventTapEnable(ctx.mach_port, true) };
                }
                let mode = ctx
                    .config
                    .read()
                    .map(|c| c.trigger_mode)
                    .unwrap_or(TriggerMode::Hold);
                ctx.chord_cancelled = false;
                if let Some(evt) = recover_from_tap_disabled(&mut ctx.is_pressed, mode) {
                    ctx.key_held.store(false, Ordering::SeqCst);
                    let _ = ctx.event_tx.send(evt);
                } else {
                    ctx.key_held.store(ctx.is_pressed, Ordering::SeqCst);
                }
                return event;
            }

            if event.is_null() {
                return event;
            }

            let (hotkey, mode) = match ctx.config.read() {
                Ok(cfg) => (cfg.hotkey, cfg.trigger_mode),
                Err(_) => return event,
            };

            if event_type == KCG_EVENT_KEY_DOWN {
                let keycode =
                    unsafe { CGEventGetIntegerValueField(event, KCG_KEYBOARD_EVENT_KEYCODE) } as u16;
                if let Some(evt) = step_keydown_state(
                    &mut ctx.is_pressed,
                    &mut ctx.chord_cancelled,
                    mode,
                    keycode,
                ) {
                    if ctx.chord_cancelled {
                        ctx.key_held.store(false, Ordering::SeqCst);
                    }
                    let _ = ctx.event_tx.send(evt);
                }
                return event;
            }

            if event_type != KCG_EVENT_FLAGS_CHANGED {
                return event;
            }

            let keycode =
                unsafe { CGEventGetIntegerValueField(event, KCG_KEYBOARD_EVENT_KEYCODE) } as u16;
            let flags = unsafe { CGEventGetFlags(event) };

            if ctx.last_hotkey != Some(hotkey) {
                ctx.is_pressed = false;
                ctx.chord_cancelled = false;
                ctx.key_held.store(false, Ordering::SeqCst);
                ctx.last_hotkey = Some(hotkey);
            }

            let evt = step_modifier_state(&mut ctx.is_pressed, hotkey, mode, keycode, flags);
            // If this Hold press was already cancelled by a shortcut chord or Esc, suppress HoldUp.
            let final_evt = match evt {
                Some(HotkeyEvent::HoldUp) if ctx.chord_cancelled => {
                    ctx.chord_cancelled = false;
                    None
                }
                Some(HotkeyEvent::HoldDown) => {
                    ctx.chord_cancelled = false;
                    Some(HotkeyEvent::HoldDown)
                }
                other => other,
            };
            // Always synchronize `key_held` (including Toggle releases where evt is None).
            ctx.key_held
                .store(ctx.is_pressed && !ctx.chord_cancelled, Ordering::SeqCst);
            if let Some(evt) = final_evt {
                let _ = ctx.event_tx.send(evt);
            }

            event
        }

        // Only arm the global tap once macOS actually grants Accessibility or Input Monitoring;
        // otherwise a listen-only tap may return non-null while silently ignoring other apps.
        let ax_trusted = crate::macos::is_accessibility_trusted();
        let listen_trusted = unsafe { CGPreflightListenEventAccess() };
        if !ax_trusted && !listen_trusted {
            return false;
        }

        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        let active_flag = Arc::clone(&self.active);
        let key_held = Arc::clone(&self.key_held);
        let mach_port_ptr = Arc::clone(&self.mach_port_ptr);
        let config_arc = Arc::clone(&self.config);
        let event_tx = self.event_tx.clone();

        let spawn_res = std::thread::Builder::new()
            .name("dicta-hotkey-tap".to_string())
            .spawn(move || {
                let ctx_box = Box::new(TapContext {
                    config: config_arc,
                    event_tx,
                    key_held,
                    mach_port: std::ptr::null_mut(),
                    is_pressed: false,
                    chord_cancelled: false,
                    last_hotkey: None,
                });
                let ctx_ptr = Box::into_raw(ctx_box);

                let mask: CGEventMask =
                    (1u64 << KCG_EVENT_FLAGS_CHANGED) | (1u64 << KCG_EVENT_KEY_DOWN);
                let mut mach_port: CFMachPortRef = std::ptr::null_mut();

                // Prefer an active pass-through tap under Accessibility so global FlagsChanged
                // events (including fn/Globe) arrive reliably from every app without requiring
                // a separate Input Monitoring grant.
                if ax_trusted {
                    mach_port = unsafe {
                        CGEventTapCreate(
                            KCG_HID_EVENT_TAP,
                            KCG_HEAD_INSERT_EVENT_TAP,
                            KCG_EVENT_TAP_OPTION_DEFAULT,
                            mask,
                            tap_callback,
                            ctx_ptr as *mut c_void,
                        )
                    };
                    if mach_port.is_null() {
                        mach_port = unsafe {
                            CGEventTapCreate(
                                KCG_SESSION_EVENT_TAP,
                                KCG_HEAD_INSERT_EVENT_TAP,
                                KCG_EVENT_TAP_OPTION_DEFAULT,
                                mask,
                                tap_callback,
                                ctx_ptr as *mut c_void,
                            )
                        };
                    }
                }

                if mach_port.is_null() && listen_trusted {
                    mach_port = unsafe {
                        CGEventTapCreate(
                            KCG_HID_EVENT_TAP,
                            KCG_HEAD_INSERT_EVENT_TAP,
                            KCG_EVENT_TAP_OPTION_LISTEN_ONLY,
                            mask,
                            tap_callback,
                            ctx_ptr as *mut c_void,
                        )
                    };
                }

                if mach_port.is_null() {
                    // Reclaim box and signal failure (likely missing Accessibility/Input Monitoring)
                    unsafe { drop(Box::from_raw(ctx_ptr)) };
                    let _ = ready_tx.send(false);
                    return;
                }

                unsafe {
                    (*ctx_ptr).mach_port = mach_port;
                    mach_port_ptr.store(mach_port as usize, Ordering::SeqCst);
                    let source = CFMachPortCreateRunLoopSource(std::ptr::null(), mach_port, 0);
                    if source.is_null() {
                        mach_port_ptr.store(0, Ordering::SeqCst);
                        drop(Box::from_raw(ctx_ptr));
                        let _ = ready_tx.send(false);
                        return;
                    }
                    let run_loop = CFRunLoopGetCurrent();
                    CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
                    CGEventTapEnable(mach_port, true);
                    active_flag.store(true, Ordering::SeqCst);
                    let _ = ready_tx.send(true);
                    CFRunLoopRun();
                }
            });

        if spawn_res.is_err() {
            return false;
        }

        ready_rx.recv().unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold_press_and_release_cycle_works_repeatedly() {
        let mut pressed = false;
        let hk = HotkeyChoice::RightOption;
        let kc = hk.mac_keycode();

        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, kc, FLAG_ALTERNATE),
            Some(HotkeyEvent::HoldDown)
        );
        assert!(pressed);

        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, kc, 0),
            Some(HotkeyEvent::HoldUp)
        );
        assert!(!pressed);

        // Second cycle immediately after release must work identically
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, kc, FLAG_ALTERNATE),
            Some(HotkeyEvent::HoldDown)
        );
        assert!(pressed);
    }

    #[test]
    fn recovers_when_modifier_flag_clears_under_different_keycode() {
        let mut pressed = false;
        let hk = HotkeyChoice::RightOption;

        assert_eq!(
            step_modifier_state(
                &mut pressed,
                hk,
                TriggerMode::Hold,
                hk.mac_keycode(),
                FLAG_ALTERNATE
            ),
            Some(HotkeyEvent::HoldDown)
        );

        // macOS emits FlagsChanged with another keycode (e.g. Left Option 58) and alternate flag cleared
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, 58, 0),
            Some(HotkeyEvent::HoldUp)
        );
        assert!(!pressed);

        // Subsequent hold still triggers cleanly
        assert_eq!(
            step_modifier_state(
                &mut pressed,
                hk,
                TriggerMode::Hold,
                hk.mac_keycode(),
                FLAG_ALTERNATE
            ),
            Some(HotkeyEvent::HoldDown)
        );
    }

    #[test]
    fn tap_disabled_mid_hold_resets_pressed_and_emits_hold_up() {
        let mut pressed = true;
        assert_eq!(
            recover_from_tap_disabled(&mut pressed, TriggerMode::Hold),
            Some(HotkeyEvent::HoldUp)
        );
        assert!(!pressed);

        // No duplicate event if already idle
        assert_eq!(
            recover_from_tap_disabled(&mut pressed, TriggerMode::Hold),
            None
        );
    }

    #[test]
    fn fn_key_63_and_globe_179_hold_mode_work_and_deduplicate() {
        use crate::config::{KEYCODE_FN, KEYCODE_GLOBE};

        let mut pressed = false;
        let hk = HotkeyChoice::FnKey;

        // Standard kVK_Function (63) HoldDown -> HoldUp
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, KEYCODE_FN, FLAG_SECONDARY_FN),
            Some(HotkeyEvent::HoldDown)
        );
        assert!(pressed);
        // Duplicate Globe (179) press event while already held must be deduplicated
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, KEYCODE_GLOBE, FLAG_SECONDARY_FN),
            None
        );
        assert!(pressed);
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, KEYCODE_FN, 0),
            Some(HotkeyEvent::HoldUp)
        );
        assert!(!pressed);

        // Apple Silicon Globe (179) HoldDown -> HoldUp (even if release arrives on keycode 63)
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, KEYCODE_GLOBE, FLAG_SECONDARY_FN),
            Some(HotkeyEvent::HoldDown)
        );
        assert!(pressed);
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Hold, KEYCODE_FN, 0),
            Some(HotkeyEvent::HoldUp)
        );
        assert!(!pressed);
    }

    #[test]
    fn fn_key_63_and_globe_179_toggle_mode_work_repeatedly() {
        use crate::config::{KEYCODE_FN, KEYCODE_GLOBE};

        let mut pressed = false;
        let hk = HotkeyChoice::FnKey;

        // First toggle via Globe (179)
        assert_eq!(
            step_modifier_state(
                &mut pressed,
                hk,
                TriggerMode::Toggle,
                KEYCODE_GLOBE,
                FLAG_SECONDARY_FN
            ),
            Some(HotkeyEvent::Toggle)
        );
        assert!(pressed);
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Toggle, KEYCODE_GLOBE, 0),
            None
        );
        assert!(!pressed);

        // Second toggle via Fn (63)
        assert_eq!(
            step_modifier_state(
                &mut pressed,
                hk,
                TriggerMode::Toggle,
                KEYCODE_FN,
                FLAG_SECONDARY_FN
            ),
            Some(HotkeyEvent::Toggle)
        );
        assert!(pressed);
        assert_eq!(
            step_modifier_state(&mut pressed, hk, TriggerMode::Toggle, KEYCODE_FN, 0),
            None
        );
        assert!(!pressed);
    }

    #[test]
    fn fn_key_ignores_arrows_fkeys_forward_delete_and_modifier_chords_but_allows_caps_lock() {
        use crate::config::{KEYCODE_FN, KEYCODE_GLOBE};

        const FLAG_ALPHA_SHIFT: u64 = 0x0001_0000;
        const FLAG_NUMERIC_PAD: u64 = 0x0020_0000;

        let mut pressed = false;
        let hk = HotkeyChoice::FnKey;

        // Arrows (123..=126), Home/End/PgUp/PgDn (115, 119, 116, 121), Forward Delete (117),
        // F1-F12 (122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111) often carry SecondaryFn
        let implicit_fn_keycodes: &[u16] = &[
            123, 124, 125, 126, 115, 119, 116, 121, 117, 122, 120, 99, 118, 96, 97, 98, 100, 101,
            109, 103, 111,
        ];
        for &kc in implicit_fn_keycodes {
            assert_eq!(
                step_modifier_state(
                    &mut pressed,
                    hk,
                    TriggerMode::Hold,
                    kc,
                    FLAG_SECONDARY_FN | FLAG_NUMERIC_PAD
                ),
                None,
                "keycode {kc} must never trigger FnKey"
            );
            assert!(!pressed);
        }

        // Chords with primary modifiers (Cmd+fn, Ctrl+fn, Shift+fn, Option+fn) must not trigger
        for mod_flag in [FLAG_SHIFT, FLAG_CONTROL, FLAG_ALTERNATE, FLAG_COMMAND] {
            assert_eq!(
                step_modifier_state(
                    &mut pressed,
                    hk,
                    TriggerMode::Hold,
                    KEYCODE_FN,
                    FLAG_SECONDARY_FN | mod_flag
                ),
                None
            );
            assert!(!pressed);
        }

        // Caps Lock active must NOT block standalone fn / Globe
        assert_eq!(
            step_modifier_state(
                &mut pressed,
                hk,
                TriggerMode::Hold,
                KEYCODE_GLOBE,
                FLAG_SECONDARY_FN | FLAG_ALPHA_SHIFT
            ),
            Some(HotkeyEvent::HoldDown)
        );
        assert!(pressed);
        assert_eq!(
            step_modifier_state(
                &mut pressed,
                hk,
                TriggerMode::Hold,
                KEYCODE_GLOBE,
                FLAG_ALPHA_SHIFT
            ),
            Some(HotkeyEvent::HoldUp)
        );
        assert!(!pressed);
    }

    #[test]
    fn keydown_cancels_modifier_chords_and_escape_aborts_recording() {
        let mut pressed = true;
        let mut chord_cancelled = false;

        // Pressing Left Arrow (123) while holding RightOption cancels false shortcut dictation
        assert_eq!(
            step_keydown_state(&mut pressed, &mut chord_cancelled, TriggerMode::Hold, 123),
            Some(HotkeyEvent::Cancel)
        );
        assert!(chord_cancelled);
        // Repeated keydown while already cancelled does not spam Cancel
        assert_eq!(
            step_keydown_state(&mut pressed, &mut chord_cancelled, TriggerMode::Hold, 123),
            None
        );

        // In Toggle mode, normal keys do NOT cancel, but Escape (53) always cancels
        let mut toggle_pressed = false;
        let mut toggle_chord = false;
        assert_eq!(
            step_keydown_state(&mut toggle_pressed, &mut toggle_chord, TriggerMode::Toggle, 0),
            None
        );
        assert_eq!(
            step_keydown_state(
                &mut toggle_pressed,
                &mut toggle_chord,
                TriggerMode::Toggle,
                KEYCODE_ESCAPE
            ),
            Some(HotkeyEvent::Cancel)
        );
    }
}
