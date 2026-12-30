use crate::config::{AppConfig, PositionMode};
use crate::i18n::I18n;
use crate::platform::MonitorRect;
use std::cell::RefCell;
use std::collections::HashMap;
#[cfg(target_os = "macos")]
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

thread_local! {
    static TRAY_ICON_HANDLE: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
    static LAST_TRAY_TEXT: RefCell<Option<String>> = const { RefCell::new(None) };
}

#[derive(Clone, Debug)]
pub struct TraySyncSnapshot {
    pub enabled: bool,
    pub is_stopwatch: bool,
    pub state: u8, // 0 = Stopped, 1 = Running, 2 = Paused
    pub target_instant: Option<Instant>,
    pub paused_remaining: Duration,
    pub paused_overtime: Option<Duration>,
}

impl Default for TraySyncSnapshot {
    fn default() -> Self {
        Self {
            enabled: true,
            is_stopwatch: false,
            state: 0,
            target_instant: None,
            paused_remaining: Duration::ZERO,
            paused_overtime: None,
        }
    }
}

pub fn format_tray_status(snap: &TraySyncSnapshot) -> Option<String> {
    if !snap.enabled {
        return None;
    }
    if snap.is_stopwatch {
        return match snap.state {
            0 => None,
            1 => {
                let now = Instant::now();
                let start = snap.target_instant.unwrap_or(now);
                let elapsed = now.saturating_duration_since(start).as_secs();
                Some(format!("{:02}:{:02}", elapsed / 60, elapsed % 60))
            }
            2 => {
                let elapsed = snap.paused_remaining.as_secs();
                Some(format!("⏸ {:02}:{:02}", elapsed / 60, elapsed % 60))
            }
            _ => None,
        };
    }
    match snap.state {
        0 => None,
        1 => {
            let now = Instant::now();
            let target = snap.target_instant.unwrap_or(now);
            if target > now {
                let display_secs = target.duration_since(now).as_secs_f64().ceil() as u64;
                Some(format!("{:02}:{:02}", display_secs / 60, display_secs % 60))
            } else {
                let over_secs = now.duration_since(target).as_secs();
                Some(format!("+{:02}:{:02}", over_secs / 60, over_secs % 60))
            }
        }
        2 => {
            if let Some(over) = snap.paused_overtime {
                let over_secs = over.as_secs();
                Some(format!("⏸ +{:02}:{:02}", over_secs / 60, over_secs % 60))
            } else {
                let display_secs = snap.paused_remaining.as_secs_f64().ceil() as u64;
                Some(format!("⏸ {:02}:{:02}", display_secs / 60, display_secs % 60))
            }
        }
        _ => None,
    }
}

pub fn apply_tray_status_text(text: Option<&str>) {
    let changed = LAST_TRAY_TEXT.with(|last| {
        let mut last_ref = last.borrow_mut();
        if last_ref.as_deref() == text {
            false
        } else {
            *last_ref = text.map(|s| s.to_string());
            true
        }
    });
    if !changed {
        return;
    }

    TRAY_ICON_HANDLE.with(|cell| {
        if let Some(tray) = cell.borrow().as_ref() {
            let tooltip = match text {
                Some(t) => format!("PPT Timer - {}", t),
                None => "PPT Timer".to_string(),
            };
            let _ = tray.set_tooltip(Some(tooltip));
            #[cfg(target_os = "macos")]
            {
                let _ = tray.set_title(text);
                apply_macos_monospaced_tray_font(tray);
            }
        }
    });
}

#[cfg(target_os = "macos")]
fn apply_macos_monospaced_tray_font(tray: &TrayIcon) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{NSFont, NSFontWeightRegular};

    if let Some(status_item) = tray.ns_status_item() {
        unsafe {
            let button: *mut AnyObject = msg_send![&*status_item, button];
            if !button.is_null() {
                let size = NSFont::menuBarFontOfSize(0.0).pointSize();
                let font = NSFont::monospacedDigitSystemFontOfSize_weight(size, NSFontWeightRegular);
                let _: () = msg_send![button, setFont: &*font];
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub fn start_macos_tray_timer(snapshot: Arc<Mutex<TraySyncSnapshot>>) {
    use block2::RcBlock;
    use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};
    use std::ptr::NonNull;

    let block = RcBlock::new(move |_timer: NonNull<NSTimer>| {
        if let Ok(snap) = snapshot.lock() {
            let text = format_tray_status(&snap);
            drop(snap);
            apply_tray_status_text(text.as_deref());
        }
    });

    unsafe {
        let timer = NSTimer::scheduledTimerWithTimeInterval_repeats_block(0.2, true, &block);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        std::mem::forget(timer);
    }
}

const EMBEDDED_ICO: &[u8] = include_bytes!("../app_icon.ico");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Start,
    Pause,
    Reset,
    CustomTime,
    ToggleVisibility,
    SetPosition(PositionMode),
    SetMonitor(usize),
    SelectProfile(usize),
    OpenSettings,
    ReloadConfig,
    Quit,
}

pub struct TrayManager {
    pub id_map: HashMap<MenuId, MenuAction>,
}

impl TrayManager {
    pub fn new(
        config: &AppConfig,
        i18n: &I18n,
        monitors: &[MonitorRect],
        is_hidden: bool,
    ) -> Self {
        let mut id_map = HashMap::new();
        let _menu = build_menu(config, i18n, monitors, is_hidden, &mut id_map);

        let icon = load_tray_icon();
        #[cfg(target_os = "macos")]
        let builder = TrayIconBuilder::new()
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(false)
            .with_tooltip("PPT Timer");
        #[cfg(not(target_os = "macos"))]
        let builder = TrayIconBuilder::new()
            .with_menu(Box::new(_menu))
            .with_menu_on_left_click(true)
            .with_menu_on_right_click(true)
            .with_tooltip("PPT Timer");
        let mut builder = builder;
        if let Some(ic) = icon {
            builder = builder.with_icon(ic);
        }

        let tray_icon = builder.build().ok();
        #[cfg(target_os = "macos")]
        if let Some(tray) = &tray_icon {
            apply_macos_monospaced_tray_font(tray);
        }
        TRAY_ICON_HANDLE.with(|cell| {
            *cell.borrow_mut() = tray_icon;
        });
        Self { id_map }
    }

    pub fn rebuild_menu(
        &mut self,
        config: &AppConfig,
        i18n: &I18n,
        monitors: &[MonitorRect],
        is_hidden: bool,
    ) {
        self.id_map.clear();
        let menu = build_menu(config, i18n, monitors, is_hidden, &mut self.id_map);
        TRAY_ICON_HANDLE.with(|cell| {
            if let Some(tray) = cell.borrow().as_ref() {
                tray.set_menu(Some(Box::new(menu)));
            }
        });
    }

    #[allow(dead_code)]
    pub fn build_context_menu(
        &mut self,
        config: &AppConfig,
        i18n: &I18n,
        monitors: &[MonitorRect],
        is_hidden: bool,
    ) -> Menu {
        // Keep existing tray IDs valid and add/overwrite for the context menu
        build_menu(config, i18n, monitors, is_hidden, &mut self.id_map)
    }

    pub fn action_for(&self, id: &MenuId) -> Option<MenuAction> {
        self.id_map.get(id).copied()
    }

    pub fn update_status_text(&self, text: Option<&str>) {
        apply_tray_status_text(text);
    }
}

fn append_menu_item(
    menu: &Menu,
    label: &str,
    action: MenuAction,
    id_map: &mut HashMap<MenuId, MenuAction>,
) {
    let item = MenuItem::new(label, true, None);
    id_map.insert(item.id().clone(), action);
    let _ = menu.append(&item);
}

fn build_menu(
    config: &AppConfig,
    i18n: &I18n,
    monitors: &[MonitorRect],
    is_hidden: bool,
    id_map: &mut HashMap<MenuId, MenuAction>,
) -> Menu {
    let menu = Menu::new();

    append_menu_item(&menu, i18n.t("start"), MenuAction::Start, id_map);
    append_menu_item(&menu, i18n.t("pause"), MenuAction::Pause, id_map);
    append_menu_item(&menu, i18n.t("reset"), MenuAction::Reset, id_map);
    append_menu_item(&menu, i18n.t("custom_time"), MenuAction::CustomTime, id_map);
    let _ = menu.append(&PredefinedMenuItem::separator());

    let vis_label = if is_hidden {
        i18n.t("show_timer")
    } else {
        i18n.t("hide_timer")
    };
    append_menu_item(&menu, vis_label, MenuAction::ToggleVisibility, id_map);
    let _ = menu.append(&PredefinedMenuItem::separator());

    // Position submenu
    let pos_sub = Submenu::new(i18n.t("position"), true);
    let current_pos = config.status.position;
    let pos_options = [
        (i18n.t("pos_tl"), PositionMode::TopLeft),
        (i18n.t("pos_tr"), PositionMode::TopRight),
        (i18n.t("pos_bl"), PositionMode::BottomLeft),
        (i18n.t("pos_br"), PositionMode::BottomRight),
    ];
    for (label, mode) in pos_options {
        let checked = current_pos.code() == mode.code();
        let item = CheckMenuItem::new(label, true, checked, None);
        id_map.insert(item.id().clone(), MenuAction::SetPosition(mode));
        let _ = pos_sub.append(&item);
    }
    if monitors.len() > 1 {
        let _ = pos_sub.append(&PredefinedMenuItem::separator());
        for m in monitors {
            let checked = config.status.last_monitor == m.index;
            let label = format!("{} {}: {} ({}x{})", i18n.t("monitor"), m.index + 1, m.name, m.width, m.height);
            let item = CheckMenuItem::new(&label, true, checked, None);
            id_map.insert(item.id().clone(), MenuAction::SetMonitor(m.index));
            let _ = pos_sub.append(&item);
        }
    }
    let _ = menu.append(&pos_sub);

    // Profiles submenu
    let prof_sub = Submenu::new(i18n.t("profiles"), true);
    for (idx, p) in config.profiles.iter().enumerate() {
        let checked = idx == config.status.last_profile_index;
        let label = if p.timer_mode == crate::config::TimerMode::Stopwatch {
            format!("{} (⏱)", p.name)
        } else {
            let mins = p.duration_secs / 60;
            let secs = p.duration_secs % 60;
            if secs == 0 {
                format!("{} ({}m)", p.name, mins)
            } else {
                format!("{} ({:02}:{:02})", p.name, mins, secs)
            }
        };
        let item = CheckMenuItem::new(&label, true, checked, None);
        id_map.insert(item.id().clone(), MenuAction::SelectProfile(idx));
        let _ = prof_sub.append(&item);
    }
    let _ = menu.append(&prof_sub);

    let _ = menu.append(&PredefinedMenuItem::separator());
    append_menu_item(&menu, i18n.t("settings"), MenuAction::OpenSettings, id_map);
    append_menu_item(&menu, i18n.t("reload"), MenuAction::ReloadConfig, id_map);
    let _ = menu.append(&PredefinedMenuItem::separator());
    append_menu_item(&menu, i18n.t("quit"), MenuAction::Quit, id_map);

    menu
}

fn load_tray_icon() -> Option<Icon> {
    let img = image::load_from_memory(EMBEDDED_ICO).ok()?;
    let rgba = img.resize(32, 32, image::imageops::FilterType::Lanczos3).to_rgba8();
    let (w, h) = rgba.dimensions();
    Icon::from_rgba(rgba.into_raw(), w, h).ok()
}

pub fn load_window_icon() -> Option<eframe::egui::IconData> {
    let img = image::load_from_memory(EMBEDDED_ICO).ok()?;
    #[cfg(target_os = "macos")]
    let rgba = {
        // Match Apple HIG icon grid (~78% foreground centered on transparent canvas)
        let mut canvas = image::RgbaImage::new(64, 64);
        let inner = img
            .resize(50, 50, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        let ox = (64 - inner.width()) / 2;
        let oy = (64 - inner.height()) / 2;
        image::imageops::overlay(&mut canvas, &inner, ox as i64, oy as i64);
        canvas
    };
    #[cfg(not(target_os = "macos"))]
    let rgba = img
        .resize(64, 64, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let (w, h) = rgba.dimensions();
    Some(eframe::egui::IconData {
        rgba: rgba.into_raw(),
        width: w,
        height: h,
    })
}
