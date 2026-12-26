use crate::config::PositionMode;
use display_info::DisplayInfo;
use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::path::Path;
use std::sync::Arc;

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

/// Configure overlay window so it floats above fullscreen presentations (Keynote / PowerPoint)
/// and respects taskbar/dock visibility (and clips rounded corners on Windows).
#[cfg_attr(not(target_os = "windows"), allow(unused_variables))]
pub fn configure_overlay_window(
    frame: &eframe::Frame,
    show_taskbar_icon: bool,
    width: f32,
    height: f32,
    corner_radius: f32,
) {
    let Ok(wh) = frame.window_handle() else {
        return;
    };
    match wh.as_raw() {
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(appkit) => {
            use objc2_app_kit::{
                NSApplication, NSApplicationActivationPolicy, NSPopUpMenuWindowLevel, NSView,
                NSWindowCollectionBehavior,
            };
            use objc2_foundation::MainThreadMarker;

            unsafe {
                let ns_view: &NSView = appkit.ns_view.cast().as_ref();
                if let Some(ns_window) = ns_view.window() {
                    // Sit above fullscreen presentations/menu bar, but strictly below NSMenu (NSPopUpMenuWindowLevel)
                    ns_window.setLevel(NSPopUpMenuWindowLevel - 1);
                    ns_window.setCollectionBehavior(
                        NSWindowCollectionBehavior::CanJoinAllSpaces
                            | NSWindowCollectionBehavior::FullScreenAuxiliary
                            | NSWindowCollectionBehavior::Stationary,
                    );
                    ns_window.setHasShadow(false);
                }

                if let Some(mtm) = MainThreadMarker::new() {
                    let app = NSApplication::sharedApplication(mtm);
                    let policy = if show_taskbar_icon {
                        NSApplicationActivationPolicy::Regular
                    } else {
                        NSApplicationActivationPolicy::Accessory
                    };
                    app.setActivationPolicy(policy);
                }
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
            }
        }
        _ => {}
    }
}

/// Clamp a floating popup menu inside the monitor containing `(x, y)` (or the primary monitor).
pub fn clamp_popup_position(x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
    let monitors = get_monitors();
    let m = monitors
        .iter()
        .find(|m| {
            let mx = m.x as f32;
            let my = m.y as f32;
            x >= mx && x <= mx + m.width as f32 && y >= my && y <= my + m.height as f32
        })
        .or_else(|| monitors.first())
        .expect("at least one monitor");

    let pad = 4.0_f32;
    let mx = m.x as f32;
    let my = m.y as f32;
    let max_x = (mx + m.width as f32 - w - pad).max(mx + pad);
    let max_y = (my + m.height as f32 - h - pad).max(my + pad);
    (x.clamp(mx + pad, max_x), y.clamp(my + pad, max_y))
}

/// Elevate the non-blocking right-click context menu window above the overlay timer on macOS.
/// Returns `true` if the window was found and configured.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
pub fn elevate_popup_window(title: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSApplication, NSPopUpMenuWindowLevel, NSWindowCollectionBehavior};
        use objc2_foundation::MainThreadMarker;

        if let Some(mtm) = MainThreadMarker::new() {
            let app = NSApplication::sharedApplication(mtm);
            for win in app.windows().iter() {
                if win.title().to_string() == title {
                    win.setLevel(NSPopUpMenuWindowLevel);
                    win.setCollectionBehavior(
                        NSWindowCollectionBehavior::CanJoinAllSpaces
                            | NSWindowCollectionBehavior::FullScreenAuxiliary
                            | NSWindowCollectionBehavior::Stationary,
                    );
                    win.makeKeyAndOrderFront(None);
                    return true;
                }
            }
        }
        false
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

/// Load system CJK fonts (and optional user font) into egui so Chinese/English UI and timer digits render crisply.
pub fn setup_fonts(ctx: &egui::Context, custom_font_face: &str, font_bold: bool) {
    let mut fonts = egui::FontDefinitions::default();

    // 1. Try loading a CJK fallback font from OS standard paths
    let cjk_candidates: &[(&str, &str)] = &[
        #[cfg(target_os = "macos")]
        ("cjk_zh", "/System/Library/Fonts/PingFang.ttc"),
        #[cfg(target_os = "macos")]
        ("cjk_jp", "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc"),
        #[cfg(target_os = "macos")]
        ("cjk_ko", "/System/Library/Fonts/AppleSDGothicNeo.ttc"),
        #[cfg(target_os = "macos")]
        ("cjk_uni", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf"),
        #[cfg(target_os = "windows")]
        ("cjk_zh", r"C:\Windows\Fonts\msjh.ttc"),
        #[cfg(target_os = "windows")]
        ("cjk_zh_cn", r"C:\Windows\Fonts\msyh.ttc"),
        #[cfg(target_os = "windows")]
        ("cjk_jp", r"C:\Windows\Fonts\meiryo.ttc"),
        #[cfg(target_os = "windows")]
        ("cjk_ko", r"C:\Windows\Fonts\malgun.ttf"),
    ];

    let mut has_cjk_fallback = false;
    for (id, path) in cjk_candidates {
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
                has_cjk_fallback = true;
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
    } else if has_cjk_fallback {
        for (id, _) in cjk_candidates {
            if fonts.font_data.contains_key(*id) {
                fonts
                    .families
                    .entry(timer_family.clone())
                    .or_default()
                    .push((*id).into());
            }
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
