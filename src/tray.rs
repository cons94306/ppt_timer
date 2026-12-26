use crate::config::{AppConfig, PositionMode};
use crate::i18n::I18n;
use crate::platform::MonitorRect;
use std::collections::HashMap;
use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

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
    pub tray_icon: Option<TrayIcon>,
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
        let menu = build_menu(config, i18n, monitors, is_hidden, &mut id_map);

        let icon = load_tray_icon();
        let mut builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("PPT Timer");
        if let Some(ic) = icon {
            builder = builder.with_icon(ic);
        }

        let tray_icon = builder.build().ok();
        Self { tray_icon, id_map }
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
        if let Some(tray) = &self.tray_icon {
            tray.set_menu(Some(Box::new(menu)));
        }
    }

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
        let mins = p.duration_secs / 60;
        let secs = p.duration_secs % 60;
        let label = if secs == 0 {
            format!("{} ({}m)", p.name, mins)
        } else {
            format!("{} ({:02}:{:02})", p.name, mins, secs)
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
    let rgba = img.resize(64, 64, image::imageops::FilterType::Lanczos3).to_rgba8();
    let (w, h) = rgba.dimensions();
    Some(eframe::egui::IconData {
        rgba: rgba.into_raw(),
        width: w,
        height: h,
    })
}
