use crate::config::{AppConfig, HotkeyChoice, TriggerMode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    HoldDown,
    HoldUp,
    Toggle,
}

pub struct GlobalHotkeyManager {
    active: Arc<AtomicBool>,
    config: Arc<RwLock<AppConfig>>,
    callback: Arc<dyn Fn(HotkeyEvent) + Send + Sync + 'static>,
}

impl GlobalHotkeyManager {
    pub fn new(
        config: Arc<RwLock<AppConfig>>,
        callback: impl Fn(HotkeyEvent) + Send + Sync + 'static,
    ) -> Self {
        let manager = Self {
            active: Arc::new(AtomicBool::new(false)),
            config,
            callback: Arc::new(callback),
        };
        manager.try_arm();
        manager
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::SeqCst)
    }

    /// Attempts to install the macOS CGEventTap if not already active.
    /// Safe to call repeatedly (e.g. after user grants Accessibility permission).
    pub fn try_arm(&self) -> bool {
        if self.active.load(Ordering::SeqCst) {
            return true;
        }

        #[cfg(target_os = "macos")]
        {
            return self.spawn_macos_event_tap();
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
        const KCG_KEYBOARD_EVENT_KEYCODE: u32 = 9;

        const FLAG_ALTERNATE: u64 = 0x0008_0000;
        const FLAG_COMMAND: u64 = 0x0010_0000;
        const FLAG_CONTROL: u64 = 0x0004_0000;
        const FLAG_SECONDARY_FN: u64 = 0x0080_0000;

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
            callback: Arc<dyn Fn(HotkeyEvent) + Send + Sync + 'static>,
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

            if event_type == KCG_EVENT_TAP_DISABLED_BY_TIMEOUT {
                if !ctx.mach_port.is_null() {
                    unsafe { CGEventTapEnable(ctx.mach_port, true) };
                }
                return event;
            }

            if event_type != KCG_EVENT_FLAGS_CHANGED || event.is_null() {
                return event;
            }

            let keycode = unsafe { CGEventGetIntegerValueField(event, KCG_KEYBOARD_EVENT_KEYCODE) } as u16;
            let flags = unsafe { CGEventGetFlags(event) };

            let (hotkey, mode) = match ctx.config.read() {
                Ok(cfg) => (cfg.hotkey, cfg.trigger_mode),
                Err(_) => return event,
            };

            if keycode != hotkey.mac_keycode() {
                return event;
            }

            let target_flag = match hotkey {
                HotkeyChoice::RightOption | HotkeyChoice::LeftOption => FLAG_ALTERNATE,
                HotkeyChoice::RightCommand => FLAG_COMMAND,
                HotkeyChoice::RightControl => FLAG_CONTROL,
                HotkeyChoice::FnKey => FLAG_SECONDARY_FN,
            };

            let now_pressed = (flags & target_flag) != 0;

            if now_pressed && !ctx.is_pressed {
                ctx.is_pressed = true;
                match mode {
                    TriggerMode::Hold => (ctx.callback)(HotkeyEvent::HoldDown),
                    TriggerMode::Toggle => (ctx.callback)(HotkeyEvent::Toggle),
                }
            } else if !now_pressed && ctx.is_pressed {
                ctx.is_pressed = false;
                if mode == TriggerMode::Hold {
                    (ctx.callback)(HotkeyEvent::HoldUp);
                }
            }

            event
        }

        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        let active_flag = Arc::clone(&self.active);
        let config_arc = Arc::clone(&self.config);
        let callback_arc = Arc::clone(&self.callback);

        let spawn_res = std::thread::Builder::new()
            .name("dicta-hotkey-tap".to_string())
            .spawn(move || {
                let ctx_box = Box::new(TapContext {
                    config: config_arc,
                    callback: callback_arc,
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
