use crate::config::PositionMode;
use display_info::DisplayInfo;
use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::path::Path;
use std::sync::Arc;
use tray_icon::menu::ContextMenu;

#[derive(Debug, Clone)]
pub struct MonitorRect {
    pub index: usize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub fn get_monitors() -> Vec<MonitorRect> {
    match DisplayInfo::all() {
        Ok(list) if !list.is_empty() => list
            .into_iter()
            .enumerate()
            .map(|(i, d)| {
                // On Windows, DisplayInfo returns physical pixels while egui/winit positions use logical points.
                #[cfg(target_os = "windows")]
                let scale = if d.scale_factor > 0.0 {
                    d.scale_factor
                } else {
                    1.0
                };
                #[cfg(not(target_os = "windows"))]
                let scale = 1.0_f32;

                MonitorRect {
                    index: i,
                    name: if d.name.is_empty() {
                        format!("Display {}", i + 1)
                    } else {
                        d.name
                    },
                    x: (d.x as f32 / scale).round() as i32,
                    y: (d.y as f32 / scale).round() as i32,
                    width: (d.width as f32 / scale).round() as u32,
                    height: (d.height as f32 / scale).round() as u32,
                }
            })
            .collect(),
        _ => vec![MonitorRect {
            index: 0,
            name: "Primary".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        }],
    }
}

pub fn compute_window_position(
    pos: PositionMode,
    monitor_idx: usize,
    win_w: f32,
    win_h: f32,
    margin: i32,
) -> (f32, f32) {
    if let PositionMode::Manual { x, y } = pos {
        return (x as f32, y as f32);
    }

    let monitors = get_monitors();
    let m = monitors
        .get(monitor_idx)
        .or_else(|| monitors.first())
        .expect("at least one monitor");

    let mx = m.x as f32;
    let my = m.y as f32;
    let mw = m.width as f32;
    let mh = m.height as f32;
    let pad = margin as f32;

    let (raw_x, raw_y) = match pos {
        PositionMode::TopLeft => (mx + pad, my + pad),
        PositionMode::TopRight => (mx + mw - win_w - pad, my + pad),
        PositionMode::BottomLeft => (mx + pad, my + mh - win_h - pad),
        PositionMode::BottomRight => (mx + mw - win_w - pad, my + mh - win_h - pad),
        PositionMode::Manual { x, y } => (x as f32, y as f32),
    };

    let max_x = (mx + mw - win_w).max(mx);
    let max_y = (my + mh - win_h).max(my);
    (raw_x.clamp(mx, max_x), raw_y.clamp(my, max_y))
}

/// Initialize platform-specific theming (e.g. Windows dark-mode context menu support).
pub fn init_platform_theme() {
    #[cfg(target_os = "macos")]
    disable_app_nap();

    #[cfg(target_os = "windows")]
    unsafe {
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        let dll: Vec<u16> = "uxtheme.dll\0".encode_utf16().collect();
        let hmod = LoadLibraryW(dll.as_ptr());
        if !hmod.is_null() {
            // Ordinal 135 = SetPreferredAppMode(AllowDark = 1)
            if let Some(func) = GetProcAddress(hmod, 135usize as *const u8) {
                let set_mode: extern "system" fn(i32) -> i32 = std::mem::transmute(func);
                set_mode(1);
            }
            // Ordinal 136 = FlushMenuThemes()
            if let Some(func) = GetProcAddress(hmod, 136usize as *const u8) {
                let flush: extern "system" fn() = std::mem::transmute(func);
                flush();
            }
        }
    }
}

/// Prevent macOS App Nap from throttling or freezing the timer event loop
/// when switching spaces or when windows are occluded.
#[allow(dead_code)]
pub fn disable_app_nap() {
    #[cfg(target_os = "macos")]
    {
        use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
        let process_info = NSProcessInfo::processInfo();
        let reason = NSString::from_str("PPT Timer countdown and tray status must not sleep");
        let options = NSActivityOptions::UserInitiated | NSActivityOptions::LatencyCritical;
        let activity = process_info.beginActivityWithOptions_reason(options, &reason);
        std::mem::forget(activity);
    }
}

/// Activate application and bring its modal/dialog windows (e.g. Settings dialog) to the foreground on the active Space.
pub fn activate_app() {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{
            NSApplication, NSFloatingWindowLevel, NSWindowCollectionBehavior,
        };
        use objc2_foundation::MainThreadMarker;
        if let Some(mtm) = MainThreadMarker::new() {
            let app = NSApplication::sharedApplication(mtm);
            #[allow(deprecated)]
            app.activateIgnoringOtherApps(true);
            for win in app.windows().iter() {
                let title = win.title().to_string();
                if title.contains("Settings")
                    || title.contains("設定")
                    || title.contains("Custom")
                    || title.contains("自訂")
                    || title.contains("時間")
                    || title.contains("Time")
                {
                    win.setCollectionBehavior(NSWindowCollectionBehavior::MoveToActiveSpace);
                    win.setLevel(NSFloatingWindowLevel);
                    win.orderFrontRegardless();
                    win.makeKeyAndOrderFront(None);
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            BringWindowToTop, GetForegroundWindow, SetForegroundWindow,
        };
        let fg = GetForegroundWindow();
        if !fg.is_null() {
            BringWindowToTop(fg);
            SetForegroundWindow(fg);
        }
    }
}

#[cfg(target_os = "macos")]
mod skylight {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::NSString;
    use std::ffi::{c_char, c_int, c_void, CStr};
    use std::sync::OnceLock;

    const RTLD_LAZY: c_int = 0x1;

    unsafe extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn CFRelease(cf: *const c_void);
    }

    struct SkyLightApi {
        main_connection_id: unsafe extern "C" fn() -> u32,
        get_active_space: unsafe extern "C" fn(u32) -> u64,
        copy_managed_display_spaces: unsafe extern "C" fn(u32) -> *const c_void,
        add_windows_to_spaces: unsafe extern "C" fn(u32, *const c_void, *const c_void),
        copy_spaces_for_windows: unsafe extern "C" fn(u32, u32, *const c_void) -> *const c_void,
    }

    static API: OnceLock<Option<SkyLightApi>> = OnceLock::new();

    fn api() -> Option<&'static SkyLightApi> {
        API.get_or_init(|| unsafe {
            let path =
                CStr::from_bytes_with_nul(b"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight\0")
                    .ok()?;
            let handle = dlopen(path.as_ptr(), RTLD_LAZY);
            if handle.is_null() {
                return None;
            }
            let load = |name: &[u8]| -> Option<*mut c_void> {
                let cstr = CStr::from_bytes_with_nul(name).ok()?;
                let ptr = dlsym(handle, cstr.as_ptr());
                if ptr.is_null() { None } else { Some(ptr) }
            };
            Some(SkyLightApi {
                main_connection_id: std::mem::transmute(load(b"CGSMainConnectionID\0")?),
                get_active_space: std::mem::transmute(load(b"CGSGetActiveSpace\0")?),
                copy_managed_display_spaces: std::mem::transmute(load(
                    b"CGSCopyManagedDisplaySpaces\0",
                )?),
                add_windows_to_spaces: std::mem::transmute(load(b"CGSAddWindowsToSpaces\0")?),
                copy_spaces_for_windows: std::mem::transmute(load(b"CGSCopySpacesForWindows\0")?),
            })
        })
        .as_ref()
    }

    pub fn current_active_space() -> u64 {
        let Some(api) = api() else { return 0 };
        unsafe {
            let cid = (api.main_connection_id)();
            (api.get_active_space)(cid)
        }
    }

    pub fn pin_window_to_all_spaces(window_number: isize) {
        if window_number <= 0 {
            return;
        }
        let Some(api) = api() else { return };
        unsafe {
            let cid = (api.main_connection_id)();
            let active_space = (api.get_active_space)(cid);
            let wid = window_number as u32;

            let wid_num: *mut AnyObject = msg_send![class!(NSNumber), numberWithUnsignedInt: wid];
            let win_arr: *mut AnyObject = msg_send![class!(NSArray), arrayWithObject: wid_num];

            // Collect all managed space IDs across all displays (desktops + fullscreen spaces)
            let mut all_spaces: Vec<u64> = Vec::new();
            let displays_cf = (api.copy_managed_display_spaces)(cid);
            if !displays_cf.is_null() {
                let displays_arr = displays_cf as *const AnyObject;
                let d_count: usize = msg_send![displays_arr, count];
                let key_spaces = NSString::from_str("Spaces");
                let key_id = NSString::from_str("ManagedSpaceID");
                for i in 0..d_count {
                    let dict: *mut AnyObject = msg_send![displays_arr, objectAtIndex: i];
                    let spaces_arr: *mut AnyObject =
                        msg_send![dict, objectForKey: &*key_spaces];
                    if !spaces_arr.is_null() {
                        let s_count: usize = msg_send![spaces_arr, count];
                        for j in 0..s_count {
                            let s_dict: *mut AnyObject = msg_send![spaces_arr, objectAtIndex: j];
                            let sid_num: *mut AnyObject =
                                msg_send![s_dict, objectForKey: &*key_id];
                            if !sid_num.is_null() {
                                let sid: u64 = msg_send![sid_num, unsignedLongLongValue];
                                if sid != 0 && !all_spaces.contains(&sid) {
                                    all_spaces.push(sid);
                                }
                            }
                        }
                    }
                }
                CFRelease(displays_cf);
            }
            if active_space != 0 && !all_spaces.contains(&active_space) {
                all_spaces.push(active_space);
            }
            if all_spaces.is_empty() {
                return;
            }

            // Check if window is already in all spaces (and specifically in active_space)
            let mut needs_add = false;
            let cur_cf = (api.copy_spaces_for_windows)(cid, 7, win_arr as *const c_void);
            if cur_cf.is_null() {
                needs_add = true;
            } else {
                let cur_arr = cur_cf as *const AnyObject;
                let cur_count: usize = msg_send![cur_arr, count];
                let mut cur_spaces: Vec<u64> = Vec::with_capacity(cur_count);
                for i in 0..cur_count {
                    let num: *mut AnyObject = msg_send![cur_arr, objectAtIndex: i];
                    let sid: u64 = msg_send![num, unsignedLongLongValue];
                    cur_spaces.push(sid);
                }
                CFRelease(cur_cf);
                // If cur_spaces is non-empty, ensure every managed space is present;
                // even if empty (pure CanJoinAllSpaces), explicitly add when active_space != 0
                // so regular NSWindow is forced onto newly created fullscreen spaces.
                if cur_spaces.is_empty()
                    || all_spaces.iter().any(|sid| !cur_spaces.contains(sid))
                {
                    needs_add = true;
                }
            }

            if needs_add {
                let space_nums: Vec<*mut AnyObject> = all_spaces
                    .iter()
                    .map(|&sid| msg_send![class!(NSNumber), numberWithUnsignedLongLong: sid])
                    .collect();
                let spaces_arr: *mut AnyObject = msg_send![
                    class!(NSArray),
                    arrayWithObjects: space_nums.as_ptr(),
                    count: space_nums.len()
                ];
                (api.add_windows_to_spaces)(
                    cid,
                    win_arr as *const c_void,
                    spaces_arr as *const c_void,
                );
            }
        }
    }
}

/// Hide or show the overlay window without stopping the macOS event loop.
/// On macOS, `ViewportCommand::Visible(false)` (`orderOut`) suspends `winit` redraw/event
/// delivery so F7 or tray restore cannot run. Using `alphaValue(0)` + `ignoresMouseEvents(true)`
/// makes the overlay completely invisible and click-through while keeping hotkeys and tray responsive.
pub fn set_overlay_hidden(frame: &eframe::Frame, hidden: bool) {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::NSView;
        if let Ok(wh) = frame.window_handle() {
            if let RawWindowHandle::AppKit(appkit) = wh.as_raw() {
                unsafe {
                    let ns_view: &NSView = appkit.ns_view.cast().as_ref();
                    if let Some(ns_window) = ns_view.window() {
                        if hidden {
                            ns_window.setAlphaValue(0.0);
                            ns_window.setIgnoresMouseEvents(true);
                        } else {
                            ns_window.setAlphaValue(1.0);
                            ns_window.setIgnoresMouseEvents(false);
                            ns_window.orderFrontRegardless();
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (frame, hidden);
    }
}

/// Returns the current active macOS Space ID (0 on non-macOS).
pub fn current_active_space() -> u64 {
    #[cfg(target_os = "macos")]
    {
        skylight::current_active_space()
    }
    #[cfg(not(target_os = "macos"))]
    {
        0
    }
}

/// Configure overlay window so it floats above fullscreen presentations (Keynote / PowerPoint)
/// and respects taskbar/dock visibility (and clips rounded corners on Windows).
#[cfg_attr(not(target_os = "windows"), allow(unused_variables))]
pub fn configure_overlay_window(
    frame: &eframe::Frame,
    show_taskbar_icon: bool,
    width: f32,
    height: f32,
    corner_radius: f32,
) -> bool {
    let Ok(wh) = frame.window_handle() else {
        return false;
    };
    match wh.as_raw() {
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(appkit) => {
            use objc2_app_kit::{
                NSApplication, NSApplicationActivationPolicy, NSScreenSaverWindowLevel, NSView,
                NSWindow, NSWindowCollectionBehavior,
            };
            use objc2_foundation::MainThreadMarker;
            use std::sync::atomic::{AtomicIsize, Ordering};

            static LAST_POLICY: AtomicIsize = AtomicIsize::new(-1);

            unsafe {
                let mut configured = false;
                let mtm_opt = MainThreadMarker::new();

                if let Some(mtm) = mtm_opt {
                    let desired = if show_taskbar_icon { 0 } else { 1 };
                    if LAST_POLICY.load(Ordering::Relaxed) != desired {
                        let app = NSApplication::sharedApplication(mtm);
                        let policy = if show_taskbar_icon {
                            NSApplicationActivationPolicy::Regular
                        } else {
                            NSApplicationActivationPolicy::Accessory
                        };
                        app.setActivationPolicy(policy);
                        LAST_POLICY.store(desired, Ordering::Relaxed);
                    }
                }

                // Multi-space overlay behaviors:
                // - CanJoinAllSpaces: window appears across all virtual desktops simultaneously.
                // - FullScreenAuxiliary: window remains visible over native full-screen apps (Keynote / PowerPoint presentations).
                // - IgnoresCycle: excluded from Cmd+` application window cycling.
                // NOTE: Do NOT add `Stationary`, as Apple AppKit's `Stationary` binds the window to
                // the canvas of its initial desktop space (like wallpaper), preventing it from transitioning.
                let behavior = NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary
                    | NSWindowCollectionBehavior::IgnoresCycle;

                // Level: NSScreenSaverWindowLevel (1000) ensures the timer stays on top of
                // Keynote / PowerPoint full-screen slideshows and macOS menu bar, while staying
                // strictly below the context menu (NSScreenSaverWindowLevel + 1 = 1001).
                let overlay_level = NSScreenSaverWindowLevel;

                let apply_to_win = |win: &NSWindow| {
                    if win.level() != overlay_level {
                        win.setLevel(overlay_level);
                    }
                    if win.collectionBehavior() != behavior {
                        win.setCollectionBehavior(behavior);
                    }
                    win.setHidesOnDeactivate(false);
                    win.setHasShadow(false);
                    skylight::pin_window_to_all_spaces(win.windowNumber());
                    win.orderFrontRegardless();
                };

                // Direct handle view attachment (only configure our own overlay NSWindow,
                // never touch internal AppKit windows like NSStatusBarWindow or tooltip/menu windows)
                let ns_view: &NSView = appkit.ns_view.cast().as_ref();
                if let Some(ns_window) = ns_view.window() {
                    apply_to_win(&ns_window);
                    configured = true;
                }

                configured
            }
        }
        #[cfg(target_os = "windows")]
        RawWindowHandle::Win32(win32) => {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::Graphics::Dwm::{
                DwmSetWindowAttribute, DWMWCP_DONOTROUND, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
                DWMWA_WINDOW_CORNER_PREFERENCE,
            };
            use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
            use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_EXSTYLE, GWL_STYLE,
                SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
                WS_BORDER, WS_CAPTION, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW, WS_THICKFRAME,
            };

            let hwnd = win32.hwnd.get() as HWND;
            unsafe {
                // Remove Windows 11 1px border & default DWM corner rounding without disabling DWM composition
                let border_none = DWMWA_COLOR_NONE;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_BORDER_COLOR as u32,
                    &border_none as *const _ as *const _,
                    std::mem::size_of_val(&border_none) as u32,
                );
                let no_round = DWMWCP_DONOTROUND;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                    &no_round as *const _ as *const _,
                    std::mem::size_of_val(&no_round) as u32,
                );

                // Strip WS_CAPTION / WS_THICKFRAME / WS_BORDER so no top white line appears
                let style = GetWindowLongW(hwnd, GWL_STYLE);
                let clean_style = style & !((WS_CAPTION | WS_THICKFRAME | WS_BORDER) as i32);
                if clean_style != style {
                    SetWindowLongW(hwnd, GWL_STYLE, clean_style);
                }

                let mut ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
                if show_taskbar_icon {
                    ex_style &= !(WS_EX_TOOLWINDOW as i32);
                    ex_style |= WS_EX_APPWINDOW as i32;
                } else {
                    ex_style &= !(WS_EX_APPWINDOW as i32);
                    ex_style |= WS_EX_TOOLWINDOW as i32;
                }
                SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style);

                // Clip HWND to rounded rectangle
                let dpi = GetDpiForWindow(hwnd);
                let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
                let w_px = (width * scale).round() as i32;
                let h_px = (height * scale).round() as i32;
                let ellipse = (corner_radius.max(0.0) * 2.0 * scale).round() as i32;
                let rgn = CreateRoundRectRgn(0, 0, w_px, h_px, ellipse, ellipse);
                if !rgn.is_null() {
                    SetWindowRgn(hwnd, rgn, 1);
                }

                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
                true
            }
        }
        _ => true,
    }
}

/// Clamps a popup or context menu within the visible bounds of the monitor containing (raw_x, raw_y).
pub fn clamp_popup_position(raw_x: f32, raw_y: f32, width: f32, height: f32) -> (f32, f32) {
    let monitors = get_monitors();
    let m = monitors
        .iter()
        .find(|m| {
            let rx = raw_x as i32;
            let ry = raw_y as i32;
            rx >= m.x && rx < m.x + m.width as i32 && ry >= m.y && ry < m.y + m.height as i32
        })
        .or_else(|| monitors.first());

    if let Some(m) = m {
        let mx = m.x as f32;
        let my = m.y as f32;
        let mw = m.width as f32;
        let mh = m.height as f32;

        let max_x = (mx + mw - width - 8.0).max(mx);
        let max_y = (my + mh - height - 8.0).max(my);

        (raw_x.clamp(mx + 8.0, max_x), raw_y.clamp(my + 8.0, max_y))
    } else {
        (raw_x, raw_y)
    }
}

/// Elevates a secondary popup viewport (like the non-blocking context menu)
/// so it floats above the main timer overlay on macOS.
pub fn elevate_popup_window(title: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        use objc2_app_kit::{
            NSApplication, NSColor, NSScreenSaverWindowLevel, NSWindowCollectionBehavior,
        };
        use objc2_foundation::{MainThreadMarker, NSRect};

        if let Some(mtm) = MainThreadMarker::new() {
            let app = NSApplication::sharedApplication(mtm);
            for win in app.windows().iter() {
                if win.title().to_string() == title {
                    win.setLevel(NSScreenSaverWindowLevel + 1);
                    win.setCollectionBehavior(
                        NSWindowCollectionBehavior::CanJoinAllSpaces
                            | NSWindowCollectionBehavior::FullScreenAuxiliary
                            | NSWindowCollectionBehavior::IgnoresCycle,
                    );
                    win.setHidesOnDeactivate(false);
                    win.setOpaque(false);
                    win.setBackgroundColor(Some(&NSColor::clearColor()));
                    win.setHasShadow(true);

                    // Attach native macOS frosted glass (NSVisualEffectView) behind contentView once
                    unsafe {
                        let content_view: *mut AnyObject = msg_send![&*win, contentView];
                        if !content_view.is_null() {
                            let superview: *mut AnyObject = msg_send![content_view, superview];
                            let host = if !superview.is_null() { superview } else { content_view };
                            let existing: *mut AnyObject = msg_send![host, viewWithTag: 94306_isize];
                            if existing.is_null() {
                                let bounds: NSRect = msg_send![content_view, bounds];
                                let alloc: *mut AnyObject = msg_send![class!(NSVisualEffectView), alloc];
                                let vev: *mut AnyObject = msg_send![alloc, initWithFrame: bounds];
                                let _: () = msg_send![vev, setTag: 94306_isize];
                                let _: () = msg_send![vev, setMaterial: 5_isize]; // NSVisualEffectMaterialMenu
                                let _: () = msg_send![vev, setBlendingMode: 0_isize]; // BehindWindow
                                let _: () = msg_send![vev, setState: 1_isize]; // Active
                                let _: () = msg_send![vev, setAutoresizingMask: 18_usize]; // WidthSizable | HeightSizable
                                let _: () = msg_send![vev, setWantsLayer: true];
                                let layer: *mut AnyObject = msg_send![vev, layer];
                                if !layer.is_null() {
                                    let _: () = msg_send![layer, setCornerRadius: 10.0_f64];
                                    let _: () = msg_send![layer, setMasksToBounds: true];
                                }
                                // Insert below content_view (-1 = NSWindowBelow)
                                let _: () = msg_send![
                                    host,
                                    addSubview: vev,
                                    positioned: -1_isize,
                                    relativeTo: content_view
                                ];
                            }
                        }
                    }

                    skylight::pin_window_to_all_spaces(win.windowNumber());
                    win.makeKeyAndOrderFront(None);
                    return true;
                }
            }
        }
        false
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = title;
        true
    }
}

/// Show native OS context menu at cursor (never clipped by small overlay window bounds).
#[allow(dead_code)]
pub fn show_native_context_menu(
    frame: &eframe::Frame,
    menu: &dyn ContextMenu,
    click_pos: Option<tray_icon::menu::dpi::Position>,
) {
    let Ok(wh) = frame.window_handle() else {
        return;
    };
    match wh.as_raw() {
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(appkit) => unsafe {
            use objc2_app_kit::{NSApplication, NSView};
            use objc2_foundation::MainThreadMarker;

            let ns_view: &NSView = &*(appkit.ns_view.as_ptr() as *const NSView);
            if let Some(win) = ns_view.window() {
                win.makeKeyAndOrderFront(None);
            }
            if let Some(mtm) = MainThreadMarker::new() {
                let app = NSApplication::sharedApplication(mtm);
                #[allow(deprecated)]
                app.activateIgnoringOtherApps(true);
            }

            let _ = menu.show_context_menu_for_nsview(appkit.ns_view.as_ptr(), click_pos);
        },
        #[cfg(target_os = "windows")]
        RawWindowHandle::Win32(win32) => unsafe {
            let _ = menu.show_context_menu_for_hwnd(win32.hwnd.get(), click_pos);
        },
        _ => {}
    }
}

/// Load system CJK fonts (and optional user font) into egui so Chinese/English UI and timer digits render crisply.
pub fn setup_fonts(ctx: &egui::Context, custom_font_face: &str, font_bold: bool) {
    let mut fonts = egui::FontDefinitions::default();

    // 1. Load CJK fallback fonts (first available per slot).
    //    On Windows, also check common legacy/Wine/CrossOver mapped macOS font paths.
    let cjk_groups: &[(&str, &[&str])] = &[
        #[cfg(target_os = "macos")]
        (
            "cjk_zh",
            &[
                "/System/Library/Fonts/PingFang.ttc",
                "/System/Library/Fonts/STHeiti Medium.ttc",
                "/System/Library/Fonts/Hiragino Sans GB.ttc",
            ],
        ),
        #[cfg(target_os = "macos")]
        (
            "cjk_jp",
            &["/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc"],
        ),
        #[cfg(target_os = "macos")]
        ("cjk_ko", &["/System/Library/Fonts/AppleSDGothicNeo.ttc"]),
        #[cfg(target_os = "macos")]
        (
            "cjk_uni",
            &["/System/Library/Fonts/Supplemental/Arial Unicode.ttf"],
        ),
        #[cfg(target_os = "windows")]
        (
            "cjk_zh",
            &[
                r"C:\Windows\Fonts\msjh.ttc",
                r"C:\Windows\Fonts\mingliu.ttc",
                r"C:\Windows\Fonts\msjhbd.ttc",
                r"C:\Windows\Fonts\NotoSansTC-Regular.otf",
                r"C:\Windows\Fonts\NotoSansCJK-Regular.ttc",
                r"C:\Windows\Fonts\wqy-zenhei.ttc",
                r"C:\Windows\Fonts\wqy-microhei.ttc",
                r"Z:\System\Library\Fonts\PingFang.ttc",
                r"Z:\System\Library\Fonts\STHeiti Medium.ttc",
                r"Z:\System\Library\Fonts\Supplemental\Arial Unicode.ttf",
            ],
        ),
        #[cfg(target_os = "windows")]
        (
            "cjk_zh_cn",
            &[
                r"C:\Windows\Fonts\msyh.ttc",
                r"C:\Windows\Fonts\simsun.ttc",
                r"C:\Windows\Fonts\simhei.ttf",
                r"Z:\System\Library\Fonts\Hiragino Sans GB.ttc",
            ],
        ),
        #[cfg(target_os = "windows")]
        (
            "cjk_jp",
            &[
                r"C:\Windows\Fonts\meiryo.ttc",
                r"C:\Windows\Fonts\YuGothR.ttc",
                r"C:\Windows\Fonts\msgothic.ttc",
                r"Z:\System\Library\Fonts\ヒラギノ角ゴシック W3.ttc",
            ],
        ),
        #[cfg(target_os = "windows")]
        (
            "cjk_ko",
            &[
                r"C:\Windows\Fonts\malgun.ttf",
                r"C:\Windows\Fonts\gulim.ttc",
                r"Z:\System\Library\Fonts\AppleSDGothicNeo.ttc",
            ],
        ),
    ];

    let mut loaded_cjk_ids: Vec<&str> = Vec::new();
    let mut loaded_uni_for_zh = false;
    for (id, paths) in cjk_groups {
        // Skip extra heavy CJK fallbacks if Arial Unicode was already loaded for cjk_zh
        if *id != "cjk_zh" && *id != "cjk_uni" && loaded_uni_for_zh {
            continue;
        }
        // Skip cjk_uni on macOS when cjk_zh + cjk_jp + cjk_ko are already available
        if *id == "cjk_uni"
            && loaded_cjk_ids.contains(&"cjk_zh")
            && loaded_cjk_ids.contains(&"cjk_jp")
            && loaded_cjk_ids.contains(&"cjk_ko")
        {
            continue;
        }
        for path in *paths {
            if Path::new(path).exists() {
                if let Ok(bytes) = std::fs::read(path) {
                    fonts
                        .font_data
                        .insert((*id).into(), Arc::new(egui::FontData::from_owned(bytes)));
                    fonts
                        .families
                        .entry(egui::FontFamily::Proportional)
                        .or_default()
                        .push((*id).into());
                    fonts
                        .families
                        .entry(egui::FontFamily::Monospace)
                        .or_default()
                        .push((*id).into());
                    loaded_cjk_ids.push(*id);
                    if *id == "cjk_zh" && path.contains("Arial Unicode") {
                        loaded_uni_for_zh = true;
                    }
                    break;
                }
            }
        }
    }

    // 2. Load timer digit font (custom font if specified, otherwise crisp system bold/regular sans)
    let custom = custom_font_face.trim();
    let timer_family = egui::FontFamily::Name("timer".into());
    let mut loaded_timer_font = false;

    if !custom.is_empty() {
        if let Some(bytes) = find_font_bytes(custom) {
            fonts
                .font_data
                .insert("timer_custom".into(), Arc::new(egui::FontData::from_owned(bytes)));
            fonts
                .families
                .entry(timer_family.clone())
                .or_default()
                .push("timer_custom".into());
            loaded_timer_font = true;
        }
    }

    if !loaded_timer_font {
        const TIMER_FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSans-Bold.ttf");
        const TIMER_FONT_REGULAR: &[u8] =
            include_bytes!("../assets/fonts/NotoSans-Regular.ttf");

        let bytes = if font_bold {
            TIMER_FONT_BOLD
        } else {
            TIMER_FONT_REGULAR
        };
        fonts.font_data.insert(
            "timer_default".into(),
            Arc::new(egui::FontData::from_static(bytes)),
        );
        fonts
            .families
            .entry(timer_family.clone())
            .or_default()
            .push("timer_default".into());
        loaded_timer_font = true;
    }

    if !loaded_timer_font {
        if let Some(prop) = fonts.families.get(&egui::FontFamily::Proportional).cloned() {
            fonts.families.insert(timer_family, prop);
        }
    } else if !loaded_cjk_ids.is_empty() {
        for id in loaded_cjk_ids {
            fonts
                .families
                .entry(timer_family.clone())
                .or_default()
                .push(id.into());
        }
    }

    ctx.set_fonts(fonts);
}

fn find_font_bytes(name_or_path: &str) -> Option<Vec<u8>> {
    let p = Path::new(name_or_path);
    if p.exists() && p.is_file() {
        return std::fs::read(p).ok();
    }

    let search_dirs: &[&str] = &[
        #[cfg(target_os = "macos")]
        "/System/Library/Fonts",
        #[cfg(target_os = "macos")]
        "/System/Library/Fonts/Supplemental",
        #[cfg(target_os = "macos")]
        "/Library/Fonts",
        #[cfg(target_os = "windows")]
        r"C:\Windows\Fonts",
    ];

    let target_lower = name_or_path.to_ascii_lowercase().replace(' ', "");
    for dir in search_dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    let stem_lower = stem.to_ascii_lowercase().replace(' ', "");
                    if stem_lower == target_lower || stem_lower.starts_with(&target_lower) {
                        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                            if matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc") {
                                if let Ok(bytes) = std::fs::read(&path) {
                                    return Some(bytes);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}
