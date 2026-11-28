use crate::config::{AppConfig, HotkeyChoice, TriggerMode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    HoldDown,
    HoldUp,
    Toggle,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_ALTERNATE: u64 = 0x0008_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_COMMAND: u64 = 0x0010_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_CONTROL: u64 = 0x0004_0000;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const FLAG_SECONDARY_FN: u64 = 0x0080_0000;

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
/// Prevents stuck `is_pressed` when macOS clears the modifier flag under a
/// different keycode (e.g. concurrent modifier press/release).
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

    if keycode != hotkey.mac_keycode() {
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
            config,
            event_tx,
        };
        manager.try_arm();
        manager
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
        const KCG_HEAD_INSERT_EVENT_TAP: u32 = 0;
        const KCG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;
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
                if let Some(evt) = recover_from_tap_disabled(&mut ctx.is_pressed, mode) {
                    ctx.key_held.store(false, Ordering::SeqCst);
                    let _ = ctx.event_tx.send(evt);
                } else {
                    ctx.key_held.store(ctx.is_pressed, Ordering::SeqCst);
                }
                return event;
            }

            if event_type != KCG_EVENT_FLAGS_CHANGED || event.is_null() {
                return event;
            }

            let keycode =
                unsafe { CGEventGetIntegerValueField(event, KCG_KEYBOARD_EVENT_KEYCODE) } as u16;
            let flags = unsafe { CGEventGetFlags(event) };

            let (hotkey, mode) = match ctx.config.read() {
                Ok(cfg) => (cfg.hotkey, cfg.trigger_mode),
                Err(_) => return event,
            };

            if let Some(evt) =
                step_modifier_state(&mut ctx.is_pressed, hotkey, mode, keycode, flags)
            {
                ctx.key_held.store(ctx.is_pressed, Ordering::SeqCst);
                let _ = ctx.event_tx.send(evt);
            }

            event
        }

        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        let active_flag = Arc::clone(&self.active);
        let key_held = Arc::clone(&self.key_held);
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
                });
                let ctx_ptr = Box::into_raw(ctx_box);

                let mask: CGEventMask = 1u64 << KCG_EVENT_FLAGS_CHANGED;
                let mach_port = unsafe {
                    CGEventTapCreate(
                        KCG_HID_EVENT_TAP,
                        KCG_HEAD_INSERT_EVENT_TAP,
                        KCG_EVENT_TAP_OPTION_LISTEN_ONLY,
                        mask,
                        tap_callback,
                        ctx_ptr as *mut c_void,
                    )
                };

                if mach_port.is_null() {
                    // Reclaim box and signal failure (likely missing Accessibility/Input Monitoring)
                    unsafe { drop(Box::from_raw(ctx_ptr)) };
                    let _ = ready_tx.send(false);
                    return;
                }

                unsafe {
                    (*ctx_ptr).mach_port = mach_port;
                    let source = CFMachPortCreateRunLoopSource(std::ptr::null(), mach_port, 0);
                    if source.is_null() {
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
}
