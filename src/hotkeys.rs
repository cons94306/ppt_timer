use crate::config::ShortcutsConfig;
use global_hotkey::hotkey::HotKey;
use global_hotkey::GlobalHotKeyManager;
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    Start,
    Pause,
    Reset,
    Toggle,
    Quit,
}

pub struct HotkeyRegistry {
    manager: Option<GlobalHotKeyManager>,
    registered: Vec<HotKey>,
    id_to_action: HashMap<u32, HotkeyAction>,
    #[cfg(target_os = "windows")]
    win_fallback: win_fallback::WinFallbackHook,
}

impl HotkeyRegistry {
    pub fn new() -> Self {
        let manager = GlobalHotKeyManager::new().ok();
        Self {
            manager,
            registered: Vec::new(),
            id_to_action: HashMap::new(),
            #[cfg(target_os = "windows")]
            win_fallback: win_fallback::WinFallbackHook::new(),
        }
    }

    #[cfg(target_os = "windows")]
    pub fn set_fallback_sender(&self, on_action: impl Fn(HotkeyAction) + Send + Sync + 'static) {
        self.win_fallback.set_callback(on_action);
    }

    pub fn reload(&mut self, shortcuts: &ShortcutsConfig) {
        if let Some(manager) = &self.manager {
            if !self.registered.is_empty() {
                let _ = manager.unregister_all(&self.registered);
                self.registered.clear();
                self.id_to_action.clear();
            }
        }

        #[cfg(target_os = "windows")]
        let mut fallback_entries: Vec<(HotKey, HotkeyAction)> = Vec::new();

        let entries = [
            (&shortcuts.start_key, HotkeyAction::Start),
            (&shortcuts.pause_key, HotkeyAction::Pause),
            (&shortcuts.reset_key, HotkeyAction::Reset),
            (&shortcuts.toggle_key, HotkeyAction::Toggle),
            (&shortcuts.quit_key, HotkeyAction::Quit),
        ];

        for (raw, action) in entries {
            if let Some(hk) = parse_hotkey_flexible(raw) {
                let reg_ok = self
                    .manager
                    .as_ref()
                    .is_some_and(|m| m.register(hk).is_ok());
                if reg_ok {
                    self.id_to_action.insert(hk.id(), action);
                    self.registered.push(hk);
                } else {
                    #[cfg(target_os = "windows")]
                    fallback_entries.push((hk, action));
                }
            }
        }

        #[cfg(target_os = "windows")]
        self.win_fallback.set_entries(fallback_entries);
    }

    pub fn action_for_id(&self, id: u32) -> Option<HotkeyAction> {
        self.id_to_action.get(&id).copied()
    }
}

impl Drop for HotkeyRegistry {
    fn drop(&mut self) {
        if let Some(manager) = &self.manager {
            if !self.registered.is_empty() {
                let _ = manager.unregister_all(&self.registered);
            }
        }
    }
}

fn parse_hotkey_flexible(raw: &str) -> Option<HotKey> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parts: Vec<String> = trimmed
        .split('+')
        .map(|p| {
            let low = p.trim().to_ascii_lowercase();
            match low.as_str() {
                "mod" | "primary" | "cmdorctrl" | "cmdorcontrol" => {
                    if cfg!(target_os = "macos") {
                        "super".to_string()
                    } else {
                        "control".to_string()
                    }
                }
                "cmd" | "command" | "win" | "meta" | "super" => "super".to_string(),
                "ctrl" | "control" => "control".to_string(),
                "opt" | "option" | "alt" => "alt".to_string(),
                s if s.len() == 1 && s.chars().all(|c| c.is_ascii_alphabetic()) => {
                    format!("Key{}", s.to_ascii_uppercase())
                }
                s if s.len() == 1 && s.chars().all(|c| c.is_ascii_digit()) => {
                    format!("Digit{}", s)
                }
                _ => p.trim().to_string(),
            }
        })
        .collect();
    HotKey::from_str(&parts.join("+"))
        .ok()
        .or_else(|| HotKey::from_str(trimmed).ok())
}

/// Format a hotkey string for human-friendly display on the current OS.
/// e.g. `Mod+Shift+K` -> `⌘⇧K` on macOS, `Ctrl+Shift+K` on Windows.
pub fn format_hotkey_display(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let is_mac = cfg!(target_os = "macos");
    let tokens: Vec<String> = trimmed
        .split('+')
        .map(|p| {
            let clean = p.trim();
            match clean.to_ascii_lowercase().as_str() {
                "mod" | "primary" | "cmdorctrl" | "cmdorcontrol" => {
                    if is_mac { "⌘" } else { "Ctrl" }.to_string()
                }
                "cmd" | "command" | "meta" | "super" | "win" => {
                    if is_mac { "⌘" } else { "Win" }.to_string()
                }
                "ctrl" | "control" => {
                    if is_mac { "⌃" } else { "Ctrl" }.to_string()
                }
                "alt" | "opt" | "option" => {
                    if is_mac { "⌥" } else { "Alt" }.to_string()
                }
                "shift" => {
                    if is_mac { "⇧" } else { "Shift" }.to_string()
                }
                other => {
                    if let Some(rest) = other.strip_prefix("key") {
                        rest.to_ascii_uppercase()
                    } else if let Some(rest) = other.strip_prefix("digit") {
                        rest.to_string()
                    } else {
                        clean.to_ascii_uppercase()
                    }
                }
            }
        })
        .collect();
    if is_mac {
        tokens.join("")
    } else {
        tokens.join("+")
    }
}

#[cfg(target_os = "windows")]
mod win_fallback {
    use super::HotkeyAction;
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use std::sync::{Arc, Mutex, OnceLock};
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
    };

    #[derive(Clone, Copy)]
    struct FallbackBinding {
        vk: u32,
        ctrl: bool,
        shift: bool,
        alt: bool,
        super_key: bool,
        action: HotkeyAction,
    }

    type Callback = Box<dyn Fn(HotkeyAction) + Send + Sync>;

    struct HookState {
        bindings: Mutex<Vec<FallbackBinding>>,
        callback: Mutex<Option<Callback>>,
    }

    static HOOK_STATE: OnceLock<Arc<HookState>> = OnceLock::new();

    fn shared_state() -> &'static Arc<HookState> {
        HOOK_STATE.get_or_init(|| {
            std::thread::spawn(|| unsafe {
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), std::ptr::null_mut(), 0);
                if !hook.is_null() {
                    let mut msg: MSG = std::mem::zeroed();
                    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            });
            Arc::new(HookState {
                bindings: Mutex::new(Vec::new()),
                callback: Mutex::new(None),
            })
        })
    }

    unsafe extern "system" fn ll_keyboard_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && (wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN) {
            let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
            let vk = kb.vkCode;
            let state = shared_state();

            let matched = if let Ok(bindings) = state.bindings.lock() {
                if bindings.is_empty() {
                    None
                } else {
                    let (ctrl, shift, alt, super_key) = unsafe {
                        (
                            GetAsyncKeyState(VK_CONTROL as i32) < 0,
                            GetAsyncKeyState(VK_SHIFT as i32) < 0,
                            GetAsyncKeyState(VK_MENU as i32) < 0,
                            GetAsyncKeyState(VK_LWIN as i32) < 0
                                || GetAsyncKeyState(VK_RWIN as i32) < 0,
                        )
                    };

                    bindings
                        .iter()
                        .find(|b| {
                            b.vk == vk
                                && b.ctrl == ctrl
                                && b.shift == shift
                                && b.alt == alt
                                && b.super_key == super_key
                        })
                        .map(|b| b.action)
                }
            } else {
                None
            };

            if let Some(action) = matched {
                if let Ok(cb_guard) = state.callback.lock() {
                    if let Some(cb) = cb_guard.as_ref() {
                        cb(action);
                    }
                }
            }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    pub struct WinFallbackHook;

    impl WinFallbackHook {
        pub fn new() -> Self {
            let _ = shared_state();
            Self
        }

        pub fn set_callback(&self, cb: impl Fn(HotkeyAction) + Send + Sync + 'static) {
            if let Ok(mut guard) = shared_state().callback.lock() {
                *guard = Some(Box::new(cb));
            }
        }

        pub fn set_entries(&self, entries: Vec<(HotKey, HotkeyAction)>) {
            let converted: Vec<FallbackBinding> = entries
                .into_iter()
                .filter_map(|(hk, action)| {
                    code_to_vk(hk.key).map(|vk| FallbackBinding {
                        vk,
                        ctrl: hk.mods.contains(Modifiers::CONTROL),
                        shift: hk.mods.contains(Modifiers::SHIFT),
                        alt: hk.mods.contains(Modifiers::ALT),
                        super_key: hk.mods.contains(Modifiers::META),
                        action,
                    })
                })
                .collect();

            if let Ok(mut guard) = shared_state().bindings.lock() {
                *guard = converted;
            }
        }
    }

    fn code_to_vk(code: Code) -> Option<u32> {
        match code {
            Code::F1 => Some(0x70),
            Code::F2 => Some(0x71),
            Code::F3 => Some(0x72),
            Code::F4 => Some(0x73),
            Code::F5 => Some(0x74),
            Code::F6 => Some(0x75),
            Code::F7 => Some(0x76),
            Code::F8 => Some(0x77),
            Code::F9 => Some(0x78),
            Code::F10 => Some(0x79),
            Code::F11 => Some(0x7A),
            Code::F12 => Some(0x7B),
            Code::KeyA => Some(0x41),
            Code::KeyB => Some(0x42),
            Code::KeyC => Some(0x43),
            Code::KeyD => Some(0x44),
            Code::KeyE => Some(0x45),
            Code::KeyF => Some(0x46),
            Code::KeyG => Some(0x47),
            Code::KeyH => Some(0x48),
            Code::KeyI => Some(0x49),
            Code::KeyJ => Some(0x4A),
            Code::KeyK => Some(0x4B),
            Code::KeyL => Some(0x4C),
            Code::KeyM => Some(0x4D),
            Code::KeyN => Some(0x4E),
            Code::KeyO => Some(0x4F),
            Code::KeyP => Some(0x50),
            Code::KeyQ => Some(0x51),
            Code::KeyR => Some(0x52),
            Code::KeyS => Some(0x53),
            Code::KeyT => Some(0x54),
            Code::KeyU => Some(0x55),
            Code::KeyV => Some(0x56),
            Code::KeyW => Some(0x57),
            Code::KeyX => Some(0x58),
            Code::KeyY => Some(0x59),
            Code::KeyZ => Some(0x5A),
            Code::Digit0 => Some(0x30),
            Code::Digit1 => Some(0x31),
            Code::Digit2 => Some(0x32),
            Code::Digit3 => Some(0x33),
            Code::Digit4 => Some(0x34),
            Code::Digit5 => Some(0x35),
            Code::Digit6 => Some(0x36),
            Code::Digit7 => Some(0x37),
            Code::Digit8 => Some(0x38),
            Code::Digit9 => Some(0x39),
            Code::Space => Some(0x20),
            Code::Escape => Some(0x1B),
            Code::Enter => Some(0x0D),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_and_aliased_hotkeys() {
        assert!(parse_hotkey_flexible("F9").is_some());
        assert!(parse_hotkey_flexible("F12").is_some());
        assert!(parse_hotkey_flexible("Mod+Shift+K").is_some());
        assert!(parse_hotkey_flexible("Ctrl+Shift+K").is_some());
        assert!(parse_hotkey_flexible("Cmd+Shift+K").is_some());
        assert!(parse_hotkey_flexible("").is_none());
    }

    #[test]
    fn formats_mod_hotkey_for_current_os() {
        let formatted = format_hotkey_display("Mod+Shift+K");
        if cfg!(target_os = "macos") {
            assert_eq!(formatted, "⌘⇧K");
        } else {
            assert_eq!(formatted, "Ctrl+Shift+K");
        }
    }
}
