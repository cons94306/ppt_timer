use crate::audio::SoundPlayer;
use crate::config::{
    format_hex_color, parse_hex_color, AppConfig, PositionMode, ProfileConfig, ThemeMode,
};
use crate::i18n::I18n;
use crate::platform::{self, MonitorRect};
use crate::tray::MenuAction;
use eframe::egui;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Appearance,
    Alert,
    Hotkey,
    About,
}

pub struct SettingsWindowState {
    pub open: bool,
    pub original: AppConfig,
    pub draft: AppConfig,
    pub selected_profile: usize,
    pub active_tab: SettingsTab,
    pub saved_toast: Option<String>,
    pub confirm_close: bool,
}

impl SettingsWindowState {
    pub fn closed() -> Self {
        Self {
            open: false,
            original: AppConfig::default(),
            draft: AppConfig::default(),
            selected_profile: 0,
            active_tab: SettingsTab::General,
            saved_toast: None,
            confirm_close: false,
        }
    }

    pub fn open_with(&mut self, config: &AppConfig) {
        self.original = config.clone();
        self.draft = config.clone();
        self.selected_profile = config
            .status
            .last_profile_index
            .min(self.draft.profiles.len().saturating_sub(1));
        self.saved_toast = None;
        self.confirm_close = false;
        self.open = true;
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.draft != self.original
    }
}

pub struct CustomTimeState {
    pub open: bool,
    pub input: String,
    pub should_focus: bool,
}

impl CustomTimeState {
    pub fn closed() -> Self {
        Self {
            open: false,
            input: "05:00".to_string(),
            should_focus: false,
        }
    }

    pub fn open_with(&mut self, current_secs: u64) {
        let m = current_secs / 60;
        let s = current_secs % 60;
        self.input = format!("{:02}:{:02}", m, s);
        self.should_focus = true;
        self.open = true;
    }
}

pub fn resolve_visuals(mode: ThemeMode) -> egui::Visuals {
    let is_dark = match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => matches!(dark_light::detect(), Ok(dark_light::Mode::Dark)),
    };
    if is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    }
}

pub struct ContextMenuState {
    pub open: bool,
    pub pos: egui::Pos2,
    pub opened_at: Instant,
    pub seen_focus: bool,
    pub elevated: bool,
    pub expand_position: bool,
    pub expand_profiles: bool,
}

impl ContextMenuState {
    pub fn closed() -> Self {
        Self {
            open: false,
            pos: egui::pos2(100.0, 100.0),
            opened_at: Instant::now(),
            seen_focus: false,
            elevated: false,
            expand_position: false,
            expand_profiles: false,
        }
    }

    pub fn open_at(&mut self, pos: egui::Pos2) {
        self.open = true;
        self.pos = pos;
        self.opened_at = Instant::now();
        self.seen_focus = false;
        self.elevated = false;
        self.expand_position = false;
        self.expand_profiles = false;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.seen_focus = false;
        self.elevated = false;
    }
}

/// Renders a non-blocking floating context menu viewport so the countdown overlay
/// keeps updating smoothly while the menu is open on both macOS and Windows.
pub fn show_context_menu_viewport(
    ctx: &egui::Context,
    state: &mut ContextMenuState,
    config: &AppConfig,
    i18n: &I18n,
    monitors: &[MonitorRect],
    is_hidden: bool,
) -> Option<MenuAction> {
    if !state.open {
        return None;
    }

    let menu_w = 230.0_f32;
    let base_h = 285.0_f32;
    let pos_extra = if state.expand_position {
        4.0 * 24.0 + if monitors.len() > 1 {
            8.0 + monitors.len() as f32 * 24.0
        } else {
            0.0
        }
    } else {
        0.0
    };
    let prof_extra = if state.expand_profiles {
        config.profiles.len() as f32 * 24.0
    } else {
        0.0
    };
    let menu_h = (base_h + pos_extra + prof_extra).min(560.0);
    let (clamped_x, clamped_y) = platform::clamp_popup_position(state.pos.x, state.pos.y, menu_w, menu_h);

    let title = "PPT Timer Menu";
    let viewport_id = egui::ViewportId::from_hash_of("ppt_timer_context_menu");
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_decorations(false)
        .with_always_on_top()
        .with_active(true)
        .with_resizable(false)
        .with_transparent(false)
        .with_has_shadow(true)
        .with_inner_size([menu_w, menu_h])
        .with_position([clamped_x, clamped_y]);

    let mut chosen: Option<MenuAction> = None;
    let mut should_close = false;

    ctx.show_viewport_immediate(viewport_id, builder, |ui, _class| {
        let visuals = resolve_visuals(config.general.theme_mode);
        let panel_fill = visuals.panel_fill;
        let stroke_color = visuals.widgets.noninteractive.bg_stroke.color;
        ui.ctx().set_visuals(visuals);

        // Keep dynamic height / position in sync when expanding submenus
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(menu_w, menu_h)));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(clamped_x, clamped_y)));

        if !state.elevated {
            state.elevated = platform::elevate_popup_window(title);
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        let (focused, esc, close_req) = ui.ctx().input(|i| {
            (
                i.viewport().focused.unwrap_or(false),
                i.key_pressed(egui::Key::Escape),
                i.viewport().close_requested(),
            )
        });
        if focused {
            state.seen_focus = true;
        }
        if esc
            || close_req
            || (state.seen_focus
                && !focused
                && state.opened_at.elapsed() > std::time::Duration::from_millis(120))
        {
            should_close = true;
            return;
        }

        let frame = egui::Frame::central_panel(ui.style())
            .fill(panel_fill)
            .stroke(egui::Stroke::new(1.0, stroke_color))
            .inner_margin(egui::Margin::symmetric(6, 6));

        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.spacing_mut().button_padding = egui::vec2(10.0, 4.0);

                    if menu_row(ui, i18n.t("start")) {
                        chosen = Some(MenuAction::Start);
                    }
                    if menu_row(ui, i18n.t("pause")) {
                        chosen = Some(MenuAction::Pause);
                    }
                    if menu_row(ui, i18n.t("reset")) {
                        chosen = Some(MenuAction::Reset);
                    }
                    if menu_row(ui, i18n.t("custom_time")) {
                        chosen = Some(MenuAction::CustomTime);
                    }

                    ui.separator();

                    let vis_label = if is_hidden {
                        i18n.t("show_timer")
                    } else {
                        i18n.t("hide_timer")
                    };
                    if menu_row(ui, vis_label) {
                        chosen = Some(MenuAction::ToggleVisibility);
                    }

                    ui.separator();

                    let pos_arrow = if state.expand_position { "▾" } else { "▸" };
                    if menu_row(ui, &format!("{pos_arrow} {}", i18n.t("position"))) {
                        state.expand_position = !state.expand_position;
                    }
                    if state.expand_position {
                        let current_pos = config.status.position;
                        let pos_options = [
                            (i18n.t("pos_tl"), PositionMode::TopLeft),
                            (i18n.t("pos_tr"), PositionMode::TopRight),
                            (i18n.t("pos_bl"), PositionMode::BottomLeft),
                            (i18n.t("pos_br"), PositionMode::BottomRight),
                        ];
                        for (label, mode) in pos_options {
                            let mark = if current_pos.code() == mode.code() {
                                "✓"
                            } else {
                                " "
                            };
                            if menu_row(ui, &format!("   {mark} {label}")) {
                                chosen = Some(MenuAction::SetPosition(mode));
                            }
                        }
                        if monitors.len() > 1 {
                            ui.add_space(2.0);
                            for m in monitors {
                                let mark = if config.status.last_monitor == m.index {
                                    "✓"
                                } else {
                                    " "
                                };
                                let label = format!(
                                    "   {mark} {} {}: {} ({}x{})",
                                    i18n.t("monitor"),
                                    m.index + 1,
                                    m.name,
                                    m.width,
                                    m.height
                                );
                                if menu_row(ui, &label) {
                                    chosen = Some(MenuAction::SetMonitor(m.index));
                                }
                            }
                        }
                    }

                    let prof_arrow = if state.expand_profiles { "▾" } else { "▸" };
                    if menu_row(ui, &format!("{prof_arrow} {}", i18n.t("profiles"))) {
                        state.expand_profiles = !state.expand_profiles;
                    }
                    if state.expand_profiles {
                        for (idx, p) in config.profiles.iter().enumerate() {
                            let mark = if idx == config.status.last_profile_index {
                                "✓"
                            } else {
                                " "
                            };
                            let mins = p.duration_secs / 60;
                            let secs = p.duration_secs % 60;
                            let time_tag = if secs == 0 {
                                format!("{}m", mins)
                            } else {
                                format!("{:02}:{:02}", mins, secs)
                            };
                            if menu_row(ui, &format!("   {mark} {} ({time_tag})", p.name)) {
                                chosen = Some(MenuAction::SelectProfile(idx));
                            }
                        }
                    }

                    ui.separator();

                    if menu_row(ui, i18n.t("settings")) {
                        chosen = Some(MenuAction::OpenSettings);
                    }
                    if menu_row(ui, i18n.t("reload")) {
                        chosen = Some(MenuAction::ReloadConfig);
                    }

                    ui.separator();

                    if menu_row(ui, i18n.t("quit")) {
                        chosen = Some(MenuAction::Quit);
                    }
                });
        });
    });

    if chosen.is_some() || should_close {
        state.close();
    }

    chosen
}

fn menu_row(ui: &mut egui::Ui, label: &str) -> bool {
    let w = ui.available_width();
    ui.add_sized(
        [w, 22.0],
        egui::Button::new(label)
            .frame(false)
            .truncate()
            .wrap_mode(egui::TextWrapMode::Truncate),
    )
    .clicked()
}

/// Renders the Settings window as an independent OS viewport.
/// Returns `Some(updated_config)` if the user clicked Save.
pub fn show_settings_viewport(
    ctx: &egui::Context,
    state: &mut SettingsWindowState,
    i18n: &I18n,
    config_path: &Path,
    sound: &mut SoundPlayer,
) -> Option<AppConfig> {
    if !state.open {
        return None;
    }

    let mut saved_config: Option<AppConfig> = None;
    let title = i18n.t("settings_title").to_string();

    let viewport_id = egui::ViewportId::from_hash_of("ppt_timer_settings");
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([740.0, 680.0])
        .with_min_inner_size([660.0, 580.0])
        .with_transparent(false)
        .with_resizable(true);

    ctx.show_viewport_immediate(viewport_id, builder, |ui, _class| {
        let visuals = resolve_visuals(state.draft.general.theme_mode);
        let panel_fill = visuals.panel_fill;
        ui.ctx().set_visuals(visuals);

        if ui.ctx().input(|i| i.viewport().close_requested()) {
            if state.has_unsaved_changes() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
                state.confirm_close = true;
            } else {
                state.open = false;
                return;
            }
        }

        let bar_frame = egui::Frame::side_top_panel(ui.style())
            .fill(panel_fill)
            .inner_margin(egui::Margin::symmetric(14, 10));

        egui::Panel::top("settings_header")
            .frame(bar_frame)
            .show(ui, |ui| {
                // Profile bar
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{}:", i18n.t("profiles")));
                    let current_name = state
                        .draft
                        .profiles
                        .get(state.selected_profile)
                        .map(|p| p.name.clone())
                        .unwrap_or_default();

                    egui::ComboBox::from_id_salt("profile_selector")
                        .selected_text(current_name)
                        .width(190.0)
                        .show_ui(ui, |ui| {
                            for (idx, p) in state.draft.profiles.iter().enumerate() {
                                ui.selectable_value(&mut state.selected_profile, idx, &p.name);
                            }
                        });

                    if ui.button(format!("+ {}", i18n.t("add_profile"))).clicked() {
                        let new_name = format!(
                            "{} {}",
                            i18n.t("new_profile_default"),
                            state.draft.profiles.len() + 1
                        );
                        state
                            .draft
                            .profiles
                            .push(ProfileConfig::with_name_and_duration(&new_name, 300));
                        state.selected_profile = state.draft.profiles.len() - 1;
                    }

                    let can_delete = state.draft.profiles.len() > 1;
                    if ui
                        .add_enabled(
                            can_delete,
                            egui::Button::new(format!("- {}", i18n.t("delete_profile"))),
                        )
                        .clicked()
                    {
                        state.draft.profiles.remove(state.selected_profile);
                        if state.selected_profile >= state.draft.profiles.len() {
                            state.selected_profile = state.draft.profiles.len() - 1;
                        }
                        if state.draft.status.last_profile_index >= state.draft.profiles.len() {
                            state.draft.status.last_profile_index = 0;
                        }
                    }

                    if ui
                        .add_enabled(
                            state.selected_profile > 0,
                            egui::Button::new(i18n.t("move_up")),
                        )
                        .clicked()
                    {
                        let idx = state.selected_profile;
                        state.draft.profiles.swap(idx, idx - 1);
                        state.selected_profile -= 1;
                    }

                    if ui
                        .add_enabled(
                            state.selected_profile + 1 < state.draft.profiles.len(),
                            egui::Button::new(i18n.t("move_down")),
                        )
                        .clicked()
                    {
                        let idx = state.selected_profile;
                        state.draft.profiles.swap(idx, idx + 1);
                        state.selected_profile += 1;
                    }
                });

                ui.add_space(6.0);

                // Tabs
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut state.active_tab, SettingsTab::General, i18n.t("tab_general"));
                    ui.selectable_value(&mut state.active_tab, SettingsTab::Appearance, i18n.t("tab_appearance"));
                    ui.selectable_value(&mut state.active_tab, SettingsTab::Alert, i18n.t("tab_alert"));
                    ui.selectable_value(&mut state.active_tab, SettingsTab::Hotkey, i18n.t("tab_hotkey"));
                    ui.selectable_value(&mut state.active_tab, SettingsTab::About, i18n.t("tab_about"));
                });
            });

        egui::Panel::bottom("settings_footer")
            .frame(bar_frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(msg) = &state.saved_toast {
                        ui.colored_label(egui::Color32::from_rgb(34, 197, 94), msg);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(i18n.t("close")).clicked() {
                            if state.has_unsaved_changes() {
                                state.confirm_close = true;
                            } else {
                                state.open = false;
                            }
                        }
                        if ui.button(i18n.t("save")).clicked() {
                            state.draft.status.last_profile_index = state.selected_profile;
                            state.original = state.draft.clone();
                            saved_config = Some(state.draft.clone());
                            state.saved_toast = Some(i18n.t("saved_success").to_string());
                        }
                    });
                });
            });

        let body_frame = egui::Frame::central_panel(ui.style())
            .fill(panel_fill)
            .inner_margin(egui::Margin::symmetric(16, 12));

        egui::CentralPanel::default().frame(body_frame).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    match state.active_tab {
                        SettingsTab::General => render_general_tab(ui, state, i18n),
                        SettingsTab::Appearance => render_appearance_tab(ui, state, i18n),
                        SettingsTab::Alert => render_alert_tab(ui, state, i18n, sound),
                        SettingsTab::Hotkey => render_hotkey_tab(ui, state, i18n),
                        SettingsTab::About => {
                            if render_about_tab(ui, i18n, config_path) {
                                state.draft = AppConfig::default();
                                state.selected_profile = 0;
                                state.original = state.draft.clone();
                                state.saved_toast =
                                    Some(i18n.t("reset_defaults_done").to_string());
                                saved_config = Some(state.draft.clone());
                            }
                        }
                    }
                });

            if state.confirm_close {
                egui::Window::new(i18n.t("unsaved_title"))
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ui.ctx(), |ui| {
                        ui.label(i18n.t("unsaved_msg"));
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui.button(i18n.t("save_and_close")).clicked() {
                                state.draft.status.last_profile_index = state.selected_profile;
                                state.original = state.draft.clone();
                                saved_config = Some(state.draft.clone());
                                state.confirm_close = false;
                                state.open = false;
                            }
                            if ui.button(i18n.t("discard_and_close")).clicked() {
                                state.confirm_close = false;
                                state.open = false;
                            }
                            if ui.button(i18n.t("cancel")).clicked() {
                                state.confirm_close = false;
                            }
                        });
                    });
            }
        });
    });

    saved_config
}

fn render_general_tab(ui: &mut egui::Ui, state: &mut SettingsWindowState, i18n: &I18n) {
    egui::Grid::new("general_grid")
        .num_columns(2)
        .spacing([16.0, 10.0])
        .show(ui, |ui| {
            ui.label(i18n.t("lbl_language"));
            let langs = i18n.available_languages();
            let current_lang_name = langs
                .iter()
                .find(|(c, _)| c == &state.draft.general.language)
                .map(|(_, n)| n.as_str())
                .unwrap_or(&state.draft.general.language);
            egui::ComboBox::from_id_salt("lang_combo")
                .selected_text(current_lang_name)
                .show_ui(ui, |ui| {
                    for (code, name) in langs {
                        ui.selectable_value(&mut state.draft.general.language, code.clone(), name);
                    }
                });
            ui.end_row();

            ui.label(i18n.t("lbl_theme_mode"));
            let theme_lbl = match state.draft.general.theme_mode {
                ThemeMode::System => i18n.t("theme_system"),
                ThemeMode::Dark => i18n.t("theme_dark"),
                ThemeMode::Light => i18n.t("theme_light"),
            };
            egui::ComboBox::from_id_salt("theme_combo")
                .selected_text(theme_lbl)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.draft.general.theme_mode,
                        ThemeMode::System,
                        i18n.t("theme_system"),
                    );
                    ui.selectable_value(
                        &mut state.draft.general.theme_mode,
                        ThemeMode::Dark,
                        i18n.t("theme_dark"),
                    );
                    ui.selectable_value(
                        &mut state.draft.general.theme_mode,
                        ThemeMode::Light,
                        i18n.t("theme_light"),
                    );
                });
            ui.end_row();

            ui.label(i18n.t("lbl_show_taskbar"));
            ui.checkbox(&mut state.draft.general.show_taskbar_icon, "");
            ui.end_row();

            ui.label(i18n.t("lbl_show_tooltip"));
            ui.checkbox(&mut state.draft.general.show_tooltip, "");
            ui.end_row();
        });
}

fn render_appearance_tab(ui: &mut egui::Ui, state: &mut SettingsWindowState, i18n: &I18n) {
    let Some(p) = state.draft.profiles.get_mut(state.selected_profile) else {
        return;
    };

    egui::Grid::new("appearance_grid")
        .num_columns(2)
        .spacing([16.0, 10.0])
        .show(ui, |ui| {
            ui.label(i18n.t("lbl_profile_name"));
            ui.text_edit_singleline(&mut p.name);
            ui.end_row();

            ui.label(i18n.t("lbl_duration"));
            ui.add(egui::DragValue::new(&mut p.duration_secs).range(1..=86400).speed(1.0));
            ui.end_row();

            ui.label(i18n.t("lbl_width"));
            ui.add(egui::DragValue::new(&mut p.width).range(80.0..=1200.0).speed(1.0));
            ui.end_row();

            ui.label(i18n.t("lbl_height"));
            ui.add(egui::DragValue::new(&mut p.height).range(36.0..=600.0).speed(1.0));
            ui.end_row();

            ui.label(i18n.t("lbl_opacity"));
            ui.add(egui::Slider::new(&mut p.opacity, 0..=255));
            ui.end_row();

            ui.label(i18n.t("lbl_margin"));
            ui.add(egui::DragValue::new(&mut p.margin).range(0..=500).speed(1.0));
            ui.end_row();

            ui.label(i18n.t("lbl_corner_radius"));
            ui.add(egui::Slider::new(&mut p.corner_radius, 0.0..=40.0).step_by(1.0));
            ui.end_row();

            ui.label(i18n.t("lbl_fontsize"));
            ui.add(egui::DragValue::new(&mut p.font_size).range(12.0..=240.0).speed(0.5));
            ui.end_row();

            ui.label(i18n.t("lbl_fontface"));
            ui.text_edit_singleline(&mut p.font_face);
            ui.end_row();

            ui.label(i18n.t("lbl_fontbold"));
            ui.checkbox(&mut p.font_bold, "");
            ui.end_row();

            ui.label(i18n.t("lbl_show_indicator"));
            ui.checkbox(&mut p.show_status_indicator, "");
            ui.end_row();

            ui.label(i18n.t("lbl_bg_color"));
            color_row(ui, &mut p.background_color, [255, 255, 255]);
            ui.end_row();

            ui.label(i18n.t("lbl_text_color"));
            color_row(ui, &mut p.text_color, [0, 0, 0]);
            ui.end_row();
        });

    ui.add_space(10.0);
    if ui.button(i18n.t("apply_appearance_all")).clicked() {
        if let Some(src) = state.draft.profiles.get(state.selected_profile).cloned() {
            for (idx, prof) in state.draft.profiles.iter_mut().enumerate() {
                if idx != state.selected_profile {
                    prof.width = src.width;
                    prof.height = src.height;
                    prof.opacity = src.opacity;
                    prof.margin = src.margin;
                    prof.corner_radius = src.corner_radius;
                    prof.font_size = src.font_size;
                    prof.font_face = src.font_face.clone();
                    prof.font_bold = src.font_bold;
                    prof.show_status_indicator = src.show_status_indicator;
                    prof.background_color = src.background_color.clone();
                    prof.text_color = src.text_color.clone();
                }
            }
            state.saved_toast = Some(i18n.t("applied_all_toast").to_string());
        }
    }
}

fn render_alert_tab(
    ui: &mut egui::Ui,
    state: &mut SettingsWindowState,
    i18n: &I18n,
    sound: &mut SoundPlayer,
) {
    let Some(p) = state.draft.profiles.get_mut(state.selected_profile) else {
        return;
    };

    egui::Grid::new("alert_grid")
        .num_columns(2)
        .spacing([16.0, 10.0])
        .show(ui, |ui| {
            ui.label(i18n.t("lbl_ahead"));
            ui.add(egui::DragValue::new(&mut p.ahead_secs).range(0..=3600).speed(1.0));
            ui.end_row();

            ui.label(i18n.t("lbl_ahead_color"));
            color_row(ui, &mut p.ahead_color, [0, 0, 0]);
            ui.end_row();

            ui.label(i18n.t("lbl_timeout_color"));
            color_row(ui, &mut p.timeout_color, [188, 15, 42]);
            ui.end_row();

            ui.label(i18n.t("lbl_play_warn"));
            ui.checkbox(&mut p.play_warning_sound, "");
            ui.end_row();

            ui.label(i18n.t("lbl_warn_file"));
            sound_file_row(ui, &mut p.warning_sound_file, i18n, sound);
            ui.end_row();

            ui.label(i18n.t("lbl_play_finish"));
            ui.checkbox(&mut p.play_finish_sound, "");
            ui.end_row();

            ui.label(i18n.t("lbl_finish_file"));
            sound_file_row(ui, &mut p.finish_sound_file, i18n, sound);
            ui.end_row();
        });
}

fn render_hotkey_tab(ui: &mut egui::Ui, state: &mut SettingsWindowState, i18n: &I18n) {
    egui::Grid::new("hotkey_grid")
        .num_columns(2)
        .spacing([16.0, 10.0])
        .show(ui, |ui| {
            ui.label(i18n.t("lbl_key_start"));
            ui.text_edit_singleline(&mut state.draft.shortcuts.start_key);
            ui.end_row();

            ui.label(i18n.t("lbl_key_pause"));
            ui.text_edit_singleline(&mut state.draft.shortcuts.pause_key);
            ui.end_row();

            ui.label(i18n.t("lbl_key_reset"));
            ui.text_edit_singleline(&mut state.draft.shortcuts.reset_key);
            ui.end_row();

            ui.label(i18n.t("lbl_key_toggle"));
            ui.text_edit_singleline(&mut state.draft.shortcuts.toggle_key);
            ui.end_row();

            ui.label(i18n.t("lbl_key_quit"));
            ui.text_edit_singleline(&mut state.draft.shortcuts.quit_key);
            ui.end_row();
        });
    ui.add_space(10.0);
    ui.weak(i18n.t("hotkey_hint"));
}

fn render_about_tab(ui: &mut egui::Ui, i18n: &I18n, config_path: &Path) -> bool {
    ui.heading(format!("PPT Timer v{}", env!("CARGO_PKG_VERSION")));
    ui.add_space(6.0);
    ui.label(i18n.t("about_desc"));
    ui.add_space(10.0);
    ui.label(format!("{}:", i18n.t("config_path_lbl")));
    ui.monospace(config_path.display().to_string());
    ui.add_space(14.0);
    ui.button(i18n.t("reset_defaults")).clicked()
}

fn color_row(ui: &mut egui::Ui, hex: &mut String, fallback: [u8; 3]) {
    ui.horizontal(|ui| {
        let mut rgb = parse_hex_color(hex, fallback);
        if egui::color_picker::color_edit_button_srgb(ui, &mut rgb).changed() {
            *hex = format_hex_color(rgb);
        }
        ui.add(egui::TextEdit::singleline(hex).desired_width(90.0));
    });
}

fn sound_file_row(
    ui: &mut egui::Ui,
    path_str: &mut String,
    i18n: &I18n,
    sound: &mut SoundPlayer,
) {
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(path_str).desired_width(230.0));
        if ui.button(i18n.t("browse")).clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Audio", &["wav", "mp3", "ogg", "flac"])
                .pick_file()
            {
                *path_str = path.display().to_string();
            }
        }
        if ui.button(i18n.t("test_sound")).clicked() {
            sound.play(path_str);
        }
    });
}

/// Renders the Custom Time dialog as an independent OS viewport.
/// Returns `Some(seconds)` if applied.
pub fn show_custom_time_viewport(
    ctx: &egui::Context,
    state: &mut CustomTimeState,
    i18n: &I18n,
    theme_mode: ThemeMode,
) -> Option<u64> {
    if !state.open {
        return None;
    }

    let mut applied_secs: Option<u64> = None;
    let title = i18n.t("custom_time_title").to_string();
    let viewport_id = egui::ViewportId::from_hash_of("ppt_timer_custom_time");
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([320.0, 140.0])
        .with_transparent(false)
        .with_resizable(false)
        .with_always_on_top();

    ctx.show_viewport_immediate(viewport_id, builder, |ui, _class| {
        let visuals = resolve_visuals(theme_mode);
        let panel_fill = visuals.panel_fill;
        ui.ctx().set_visuals(visuals);

        if ui.ctx().input(|i| i.viewport().close_requested()) {
            state.open = false;
            return;
        }

        let frame = egui::Frame::central_panel(ui.style()).fill(panel_fill);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            ui.label(i18n.t("custom_time_prompt"));
            ui.add_space(6.0);

            let resp = ui.text_edit_singleline(&mut state.input);
            if state.should_focus {
                resp.request_focus();
                state.should_focus = false;
            }

            let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
            let esc_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));

            if esc_pressed {
                state.open = false;
                return;
            }

            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(i18n.t("cancel")).clicked() {
                    state.open = false;
                }
                if ui.button(i18n.t("apply")).clicked() || enter_pressed {
                    if let Some(secs) = parse_duration_input(&state.input) {
                        applied_secs = Some(secs);
                        state.open = false;
                    }
                }
            });
        });
    });

    applied_secs
}

fn parse_duration_input(raw: &str) -> Option<u64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Some((m_str, s_str)) = s.split_once(':') {
        let m: u64 = m_str.trim().parse().ok()?;
        let sec: u64 = s_str.trim().parse().ok()?;
        Some(m * 60 + sec)
    } else {
        s.parse::<u64>().ok()
    }
}
