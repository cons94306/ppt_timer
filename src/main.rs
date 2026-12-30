#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod hotkeys;
mod i18n;
mod platform;
mod tray;
mod ui_settings;

use audio::SoundPlayer;
use config::{parse_hex_color, AppConfig, PositionMode, TimerMode};
use eframe::egui;
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use hotkeys::{HotkeyAction, HotkeyRegistry};
use i18n::I18n;
use platform::MonitorRect;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use tray::{MenuAction, TrayManager, TraySyncSnapshot};
use tray_icon::menu::MenuEvent;
use ui_settings::{
    show_context_menu_viewport, show_custom_time_viewport, show_settings_viewport,
    ContextMenuState, CustomTimeState, SettingsWindowState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimerState {
    Stopped,
    Running,
    Paused,
}

enum WakeEvent {
    HotKey(u32),
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    HotkeyActionDirect(HotkeyAction),
    Menu(tray_icon::menu::MenuId),
    #[cfg(target_os = "macos")]
    TrayClick(f64, f64),
}

struct PptTimerApp {
    config: AppConfig,
    config_path: PathBuf,
    i18n: I18n,
    monitors: Vec<MonitorRect>,
    sound: SoundPlayer,
    hotkeys: HotkeyRegistry,
    tray: TrayManager,

    state: TimerState,
    duration_secs: u64,
    custom_duration: Option<u64>,
    target_instant: Option<Instant>,
    paused_remaining: Duration,
    paused_overtime: Option<Duration>,
    warning_triggered: bool,
    finish_triggered: bool,

    is_hidden: bool,
    platform_initialized: bool,
    init_frames: u32,
    was_dragging: bool,

    settings_win: SettingsWindowState,
    custom_time_win: CustomTimeState,
    context_menu: ContextMenuState,

    last_taskbar_text: Option<String>,
    last_mac_space: u64,
    tray_snapshot: Arc<Mutex<TraySyncSnapshot>>,
    running_flag: Arc<AtomicBool>,
    event_rx: mpsc::Receiver<WakeEvent>,
}

impl PptTimerApp {
    fn new(cc: &eframe::CreationContext<'_>, config: AppConfig, config_path: PathBuf) -> Self {
        let i18n = I18n::new(&config.general.language, config_path.parent());
        let monitors = platform::get_monitors();

        let active = config.active_profile();
        platform::setup_fonts(&cc.egui_ctx, &active.font_face, active.font_bold);

        let mut hotkeys = HotkeyRegistry::new();
        hotkeys.reload(&config.shortcuts);

        let tray = TrayManager::new(&config, &i18n, &monitors, false);
        let duration_secs = config.active_profile().duration_secs;

        // Bridge GlobalHotKeyEvent + MenuEvent to wake egui immediately (even when hidden)
        let (tx, event_rx) = mpsc::channel();
        #[cfg(target_os = "windows")]
        {
            let ctx_fb = cc.egui_ctx.clone();
            let tx_fb = tx.clone();
            hotkeys.set_fallback_sender(move |action| {
                let _ = tx_fb.send(WakeEvent::HotkeyActionDirect(action));
                ctx_fb.request_repaint();
            });
        }
        let ctx_hk = cc.egui_ctx.clone();
        let tx_hk = tx.clone();
        std::thread::spawn(move || {
            let rx = GlobalHotKeyEvent::receiver();
            while let Ok(ev) = rx.recv() {
                if ev.state == HotKeyState::Pressed {
                    let _ = tx_hk.send(WakeEvent::HotKey(ev.id));
                    ctx_hk.request_repaint();
                }
            }
        });

        let ctx_menu = cc.egui_ctx.clone();
        let tx_menu = tx.clone();
        std::thread::spawn(move || {
            let rx = MenuEvent::receiver();
            while let Ok(ev) = rx.recv() {
                let _ = tx_menu.send(WakeEvent::Menu(ev.id));
                ctx_menu.request_repaint();
            }
        });

        #[cfg(target_os = "macos")]
        {
            let ctx_tray = cc.egui_ctx.clone();
            let tx_tray = tx.clone();
            std::thread::spawn(move || {
                let rx = tray_icon::TrayIconEvent::receiver();
                while let Ok(ev) = rx.recv() {
                    if let tray_icon::TrayIconEvent::Click {
                        button_state: tray_icon::MouseButtonState::Up,
                        rect,
                        ..
                    } = ev
                    {
                        let _ = tx_tray.send(WakeEvent::TrayClick(
                            rect.position.x,
                            rect.position.y + rect.size.height as f64,
                        ));
                        ctx_tray.request_repaint_of(egui::ViewportId::ROOT);
                    }
                }
            });
        }

        let running_flag = Arc::new(AtomicBool::new(false));
        let running_ticker = Arc::clone(&running_flag);
        let ctx_ticker = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            let mut last_space = platform::current_active_space();
            loop {
                if running_ticker.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(50));
                    ctx_ticker.request_repaint_of(egui::ViewportId::ROOT);
                } else {
                    std::thread::sleep(Duration::from_millis(120));
                    let cur_space = platform::current_active_space();
                    if cur_space != 0 && cur_space != last_space {
                        last_space = cur_space;
                        ctx_ticker.request_repaint_of(egui::ViewportId::ROOT);
                    }
                }
            }
        });

        let is_stopwatch = config.active_profile().timer_mode == TimerMode::Stopwatch;
        let tray_snapshot = Arc::new(Mutex::new(TraySyncSnapshot {
            enabled: config.general.show_taskbar_countdown,
            is_stopwatch,
            state: 0,
            target_instant: None,
            paused_remaining: if is_stopwatch {
                Duration::ZERO
            } else {
                Duration::from_secs(duration_secs)
            },
            paused_overtime: None,
        }));
        #[cfg(target_os = "macos")]
        tray::start_macos_tray_timer(Arc::clone(&tray_snapshot));

        Self {
            config,
            config_path,
            i18n,
            monitors,
            sound: SoundPlayer::new(),
            hotkeys,
            tray,
            state: TimerState::Stopped,
            duration_secs,
            custom_duration: None,
            target_instant: None,
            paused_remaining: Duration::from_secs(duration_secs),
            paused_overtime: None,
            warning_triggered: false,
            finish_triggered: false,
            is_hidden: false,
            platform_initialized: false,
            init_frames: 0,
            was_dragging: false,
            settings_win: SettingsWindowState::closed(),
            custom_time_win: CustomTimeState::closed(),
            context_menu: ContextMenuState::closed(),
            last_taskbar_text: None,
            last_mac_space: platform::current_active_space(),
            tray_snapshot,
            running_flag,
            event_rx,
        }
    }

    fn current_tray_snapshot(&self) -> TraySyncSnapshot {
        TraySyncSnapshot {
            enabled: self.config.general.show_taskbar_countdown,
            is_stopwatch: self.config.active_profile().timer_mode == TimerMode::Stopwatch,
            state: match self.state {
                TimerState::Stopped => 0,
                TimerState::Running => 1,
                TimerState::Paused => 2,
            },
            target_instant: self.target_instant,
            paused_remaining: self.paused_remaining,
            paused_overtime: self.paused_overtime,
        }
    }

    fn sync_tray_snapshot(&self) {
        let snap = self.current_tray_snapshot();
        if let Ok(mut guard) = self.tray_snapshot.lock() {
            *guard = snap;
        }
    }

    fn save_config(&self) {
        let _ = self.config.save_to(&self.config_path);
    }

    fn quit_app(&mut self, ctx: &egui::Context) {
        self.sound.stop();
        self.running_flag.store(false, Ordering::Relaxed);
        self.save_config();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        std::process::exit(0);
    }

    fn start_timer(&mut self) {
        let is_stopwatch = self.config.active_profile().timer_mode == TimerMode::Stopwatch;
        match self.state {
            TimerState::Running => return,
            TimerState::Stopped => {
                if is_stopwatch {
                    self.target_instant = Some(Instant::now());
                    self.paused_remaining = Duration::ZERO;
                } else {
                    self.target_instant =
                        Some(Instant::now() + Duration::from_secs(self.duration_secs));
                }
                self.warning_triggered = false;
                self.finish_triggered = false;
            }
            TimerState::Paused => {
                if is_stopwatch {
                    self.target_instant = Some(Instant::now() - self.paused_remaining);
                } else if let Some(over) = self.paused_overtime {
                    self.target_instant = Some(Instant::now() - over);
                } else {
                    self.target_instant = Some(Instant::now() + self.paused_remaining);
                }
            }
        }
        self.state = TimerState::Running;
        self.sync_tray_snapshot();
    }

    fn pause_timer(&mut self) {
        if self.state == TimerState::Running {
            let now = Instant::now();
            let is_stopwatch = self.config.active_profile().timer_mode == TimerMode::Stopwatch;
            if let Some(target) = self.target_instant {
                if is_stopwatch {
                    self.paused_remaining = now.saturating_duration_since(target);
                    self.paused_overtime = None;
                } else if target > now {
                    self.paused_remaining = target.duration_since(now);
                    self.paused_overtime = None;
                } else {
                    self.paused_remaining = Duration::ZERO;
                    self.paused_overtime = Some(now.duration_since(target));
                }
            }
            self.state = TimerState::Paused;
            self.sync_tray_snapshot();
        }
    }

    fn reset_timer(&mut self) {
        self.state = TimerState::Stopped;
        self.sound.stop();
        self.warning_triggered = false;
        self.finish_triggered = false;
        self.target_instant = None;
        let is_stopwatch = self.config.active_profile().timer_mode == TimerMode::Stopwatch;
        self.duration_secs = self
            .custom_duration
            .unwrap_or_else(|| self.config.active_profile().duration_secs);
        self.paused_remaining = if is_stopwatch {
            Duration::ZERO
        } else {
            Duration::from_secs(self.duration_secs)
        };
        self.paused_overtime = None;
        self.sync_tray_snapshot();
    }

    fn toggle_visibility(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        self.is_hidden = !self.is_hidden;
        self.context_menu.close();
        #[cfg(target_os = "macos")]
        {
            platform::set_overlay_hidden(frame, self.is_hidden);
            if !self.is_hidden {
                let p = self.config.active_profile();
                platform::configure_overlay_window(
                    frame,
                    self.config.general.show_taskbar_icon,
                    p.width,
                    p.height,
                    p.corner_radius,
                );
            }
        }
        #[cfg(not(target_os = "macos"))]
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(!self.is_hidden));
        self.tray
            .rebuild_menu(&self.config, &self.i18n, &self.monitors, self.is_hidden);
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    fn apply_position(&mut self, ctx: &egui::Context) {
        let p = self.config.active_profile();
        let (x, y) = platform::compute_window_position(
            self.config.status.position,
            self.config.status.last_monitor,
            p.width,
            p.height,
            p.margin,
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
    }

    fn apply_layout(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let p = self.config.active_profile().clone();
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            p.width, p.height,
        )));
        self.apply_position(ctx);
        platform::setup_fonts(ctx, &p.font_face, p.font_bold);
        platform::configure_overlay_window(
            frame,
            self.config.general.show_taskbar_icon,
            p.width,
            p.height,
            p.corner_radius,
        );
        self.tray
            .rebuild_menu(&self.config, &self.i18n, &self.monitors, self.is_hidden);
    }

    fn apply_profile_and_layout(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        self.apply_layout(ctx, frame);
        self.reset_timer();
    }

    fn reload_from_disk(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let (cfg, path) = AppConfig::load_or_create();
        self.config = cfg;
        self.config_path = path;
        self.i18n = I18n::new(&self.config.general.language, self.config_path.parent());
        self.monitors = platform::get_monitors();
        self.hotkeys.reload(&self.config.shortcuts);
        self.custom_duration = None;
        self.apply_profile_and_layout(ctx, frame);
    }

    fn handle_menu_action(
        &mut self,
        action: MenuAction,
        ctx: &egui::Context,
        frame: &eframe::Frame,
    ) {
        match action {
            MenuAction::Start => self.start_timer(),
            MenuAction::Pause => self.pause_timer(),
            MenuAction::Reset => self.reset_timer(),
            MenuAction::CustomTime => {
                platform::activate_app();
                self.custom_time_win.open_with(self.duration_secs);
            }
            MenuAction::ToggleVisibility => self.toggle_visibility(ctx, frame),
            MenuAction::SetPosition(pos) => {
                self.config.status.position = pos;
                self.save_config();
                self.apply_position(ctx);
                self.tray.rebuild_menu(
                    &self.config,
                    &self.i18n,
                    &self.monitors,
                    self.is_hidden,
                );
            }
            MenuAction::SetMonitor(idx) => {
                self.config.status.last_monitor = idx;
                if matches!(self.config.status.position, PositionMode::Manual { .. }) {
                    self.config.status.position = PositionMode::TopRight;
                }
                self.save_config();
                self.apply_position(ctx);
                self.tray.rebuild_menu(
                    &self.config,
                    &self.i18n,
                    &self.monitors,
                    self.is_hidden,
                );
            }
            MenuAction::SelectProfile(idx) => {
                if idx < self.config.profiles.len() {
                    self.config.status.last_profile_index = idx;
                    self.custom_duration = None;
                    self.save_config();
                    self.apply_profile_and_layout(ctx, frame);
                }
            }
            MenuAction::OpenSettings => {
                platform::activate_app();
                self.settings_win.open_with(&self.config);
            }
            MenuAction::ReloadConfig => {
                self.reload_from_disk(ctx, frame);
            }
            MenuAction::Quit => self.quit_app(ctx),
        }
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    fn run_hotkey_action(
        &mut self,
        action: HotkeyAction,
        ctx: &egui::Context,
        frame: &eframe::Frame,
    ) {
        match action {
            HotkeyAction::Start => self.start_timer(),
            HotkeyAction::Pause => self.pause_timer(),
            HotkeyAction::Reset => self.reset_timer(),
            HotkeyAction::Toggle => self.toggle_visibility(ctx, frame),
            HotkeyAction::Quit => self.quit_app(ctx),
        }
    }

    fn process_events(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        while let Ok(ev) = self.event_rx.try_recv() {
            match ev {
                WakeEvent::HotKey(id) => {
                    if let Some(action) = self.hotkeys.action_for_id(id) {
                        self.run_hotkey_action(action, ctx, frame);
                    }
                }
                WakeEvent::HotkeyActionDirect(action) => {
                    self.run_hotkey_action(action, ctx, frame);
                }
                WakeEvent::Menu(menu_id) => {
                    if let Some(action) = self.tray.action_for(&menu_id) {
                        self.handle_menu_action(action, ctx, frame);
                    }
                }
                #[cfg(target_os = "macos")]
                WakeEvent::TrayClick(px, py) => {
                    let scale = ctx.pixels_per_point().max(1.0);
                    let pos = egui::pos2((px as f32) / scale, (py as f32) / scale + 4.0);
                    self.context_menu.open_at(pos);
                    ctx.request_repaint_of(egui::ViewportId::ROOT);
                }
            }
        }
    }

    fn compute_display(&mut self) -> (String, [u8; 3]) {
        let profile = self.config.active_profile().clone();
        let normal_rgb = parse_hex_color(&profile.text_color, [0, 0, 0]);
        let ahead_rgb = parse_hex_color(&profile.ahead_color, [0, 0, 0]);
        let timeout_rgb = parse_hex_color(&profile.timeout_color, [188, 15, 42]);

        if profile.timer_mode == TimerMode::Stopwatch {
            let elapsed = match self.state {
                TimerState::Stopped => 0,
                TimerState::Paused => self.paused_remaining.as_secs(),
                TimerState::Running => {
                    let now = Instant::now();
                    let start = self.target_instant.unwrap_or(now);
                    now.saturating_duration_since(start).as_secs()
                }
            };
            return (
                format!("{:02}:{:02}", elapsed / 60, elapsed % 60),
                normal_rgb,
            );
        }

        match self.state {
            TimerState::Stopped => {
                let m = self.duration_secs / 60;
                let s = self.duration_secs % 60;
                (format!("{:02}:{:02}", m, s), normal_rgb)
            }
            TimerState::Paused => {
                if let Some(over) = self.paused_overtime {
                    let over_secs = over.as_secs();
                    let m = over_secs / 60;
                    let s = over_secs % 60;
                    (format!("{:02}:{:02}", m, s), timeout_rgb)
                } else {
                    let display_secs = self.paused_remaining.as_secs_f64().ceil() as u64;
                    let m = display_secs / 60;
                    let s = display_secs % 60;
                    let rgb = if self.warning_triggered {
                        ahead_rgb
                    } else {
                        normal_rgb
                    };
                    (format!("{:02}:{:02}", m, s), rgb)
                }
            }
            TimerState::Running => {
                let now = Instant::now();
                let target = self.target_instant.unwrap_or(now);

                if target > now {
                    let rem = target.duration_since(now);
                    let rem_f = rem.as_secs_f64();
                    let display_secs = rem_f.ceil() as u64;
                    let m = display_secs / 60;
                    let s = display_secs % 60;

                    if rem_f <= (profile.ahead_secs as f64 + 0.1) && !self.warning_triggered {
                        self.warning_triggered = true;
                        if profile.play_warning_sound {
                            self.sound.play(&profile.warning_sound_file);
                        }
                    }

                    let rgb = if self.warning_triggered {
                        ahead_rgb
                    } else {
                        normal_rgb
                    };
                    (format!("{:02}:{:02}", m, s), rgb)
                } else {
                    if !self.finish_triggered {
                        self.finish_triggered = true;
                        if profile.play_finish_sound {
                            self.sound.play(&profile.finish_sound_file);
                        }
                    }
                    let over_secs = now.duration_since(target).as_secs();
                    let m = over_secs / 60;
                    let s = over_secs % 60;
                    (format!("{:02}:{:02}", m, s), timeout_rgb)
                }
            }
        }
    }
}

impl eframe::App for PptTimerApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let cur_space = platform::current_active_space();
        let space_changed = cur_space != 0 && cur_space != self.last_mac_space;
        let should_configure = !self.is_hidden
            && (self.init_frames < 30
                || space_changed
                || (cfg!(target_os = "macos") && ui.ctx().input(|i| i.time).fract() < 0.05));

        if should_configure {
            let p = self.config.active_profile();
            if platform::configure_overlay_window(
                frame,
                self.config.general.show_taskbar_icon,
                p.width,
                p.height,
                p.corner_radius,
            ) {
                self.platform_initialized = true;
                self.last_mac_space = cur_space;
                if self.init_frames < 30 {
                    self.init_frames += 1;
                }
            }
        }

        self.process_events(&ctx, frame);

        // Render non-blocking context menu viewport if open
        if let Some(action) = show_context_menu_viewport(
            &ctx,
            &mut self.context_menu,
            &self.config,
            &self.i18n,
            &self.monitors,
            self.is_hidden,
        ) {
            self.handle_menu_action(action, &ctx, frame);
        }

        // Render Settings & Custom Time viewports if open
        if let Some(updated) = show_settings_viewport(
            &ctx,
            &mut self.settings_win,
            &self.i18n,
            &self.config_path,
            &mut self.sound,
        ) {
            let prev_profile_idx = self.config.status.last_profile_index;
            let switched_profile = updated.status.last_profile_index != prev_profile_idx;

            self.config = updated;
            self.i18n.set_language(&self.config.general.language);
            self.hotkeys.reload(&self.config.shortcuts);
            self.save_config();

            if switched_profile {
                self.custom_duration = None;
                self.apply_profile_and_layout(&ctx, frame);
            } else {
                if self.state == TimerState::Stopped && self.custom_duration.is_none() {
                    self.duration_secs = self.config.active_profile().duration_secs;
                    self.paused_remaining = Duration::from_secs(self.duration_secs);
                }
                self.apply_layout(&ctx, frame);
            }
        }

        if let Some(custom_secs) = show_custom_time_viewport(
            &ctx,
            &mut self.custom_time_win,
            &self.i18n,
            self.config.general.theme_mode,
        ) {
            self.custom_duration = Some(custom_secs);
            self.reset_timer();
        }

        let (_time_text, fg_rgb) = self.compute_display();
        let time_text = _time_text;

        // Sync tray snapshot and update taskbar / menu bar live countdown status if enabled
        let snap = self.current_tray_snapshot();
        if let Ok(mut guard) = self.tray_snapshot.lock() {
            *guard = snap.clone();
        }
        let taskbar_text = tray::format_tray_status(&snap);

        if taskbar_text != self.last_taskbar_text {
            self.tray.update_status_text(taskbar_text.as_deref());
            let win_title = match &taskbar_text {
                Some(s) => format!("PPT Timer - {}", s),
                None => "PPT Timer".to_string(),
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(win_title));
            self.last_taskbar_text = taskbar_text;

            #[cfg(target_os = "macos")]
            if !self.is_hidden {
                let p = self.config.active_profile();
                platform::configure_overlay_window(
                    frame,
                    self.config.general.show_taskbar_icon,
                    p.width,
                    p.height,
                    p.corner_radius,
                );
            }
        }

        let profile = self.config.active_profile().clone();
        let bg_rgb = parse_hex_color(&profile.background_color, [255, 255, 255]);
        let bg_color =
            egui::Color32::from_rgba_unmultiplied(bg_rgb[0], bg_rgb[1], bg_rgb[2], profile.opacity);
        let fg_color = egui::Color32::from_rgb(fg_rgb[0], fg_rgb[1], fg_rgb[2]);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let rect = ui.max_rect();
                let resp = ui.interact(
                    rect,
                    ui.scope_id().with("overlay_area"),
                    egui::Sense::click_and_drag(),
                );

                // Background rounded pill
                let painter = ui.painter();
                painter.rect_filled(rect, profile.corner_radius, bg_color);

                // Timer text
                let font_id =
                    egui::FontId::new(profile.font_size, egui::FontFamily::Name("timer".into()));
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &time_text,
                    font_id,
                    fg_color,
                );

                // Status indicator (vector icon in top-right)
                if profile.show_status_indicator {
                    draw_status_indicator(painter, rect, self.state, fg_color);
                }

                // Hover tooltip with hotkeys
                if self.config.general.show_tooltip && resp.hovered() {
                    let tip = format!(
                        "▶ {}  |  ⏸ {}  |  ⟳ {}",
                        hotkeys::format_hotkey_display(&self.config.shortcuts.start_key),
                        hotkeys::format_hotkey_display(&self.config.shortcuts.pause_key),
                        hotkeys::format_hotkey_display(&self.config.shortcuts.reset_key),
                    );
                    let tip_rect = egui::Rect::from_center_size(
                        egui::pos2(rect.center().x, rect.bottom() - 12.0),
                        egui::vec2((rect.width() - 16.0).max(80.0), 18.0),
                    );
                    painter.rect_filled(
                        tip_rect,
                        4.0,
                        egui::Color32::from_rgba_unmultiplied(24, 24, 27, 220),
                    );
                    painter.text(
                        tip_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        tip,
                        egui::FontId::proportional(10.0),
                        egui::Color32::WHITE,
                    );
                }

                // Dragging
                if resp.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    self.was_dragging = true;
                }
                if self.was_dragging && !resp.dragged_by(egui::PointerButton::Primary) {
                    self.was_dragging = false;
                    if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                        self.config.status.position = PositionMode::Manual {
                            x: outer.min.x.round() as i32,
                            y: outer.min.y.round() as i32,
                        };
                        self.save_config();
                        self.tray.rebuild_menu(
                            &self.config,
                            &self.i18n,
                            &self.monitors,
                            self.is_hidden,
                        );
                    }
                }

                // Right-click non-blocking floating context menu (keeps countdown ticking smoothly)
                if resp.secondary_clicked() {
                    let screen_pos = ctx
                        .input(|i| {
                            let outer = i.viewport().outer_rect?;
                            let ptr = i.pointer.interact_pos().or_else(|| i.pointer.hover_pos())?;
                            Some(egui::pos2(outer.min.x + ptr.x, outer.min.y + ptr.y))
                        })
                        .unwrap_or_else(|| {
                            let p = self.config.active_profile();
                            let (x, y) = platform::compute_window_position(
                                self.config.status.position,
                                self.config.status.last_monitor,
                                p.width,
                                p.height,
                                p.margin,
                            );
                            egui::pos2(x + rect.left(), y + rect.bottom())
                        });
                    self.context_menu.open_at(screen_pos);
                }
            });

        let is_running = self.state == TimerState::Running;
        self.running_flag.store(is_running, Ordering::Relaxed);
        if is_running {
            ctx.request_repaint_after_for(Duration::from_millis(50), egui::ViewportId::ROOT);
        }
    }
}

fn draw_status_indicator(
    painter: &egui::Painter,
    rect: egui::Rect,
    state: TimerState,
    color: egui::Color32,
) {
    let cx = rect.right() - 12.0;
    let cy = rect.top() + 12.0;
    let c = egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 180);

    match state {
        TimerState::Running => {
            let pts = vec![
                egui::pos2(cx - 3.5, cy - 4.5),
                egui::pos2(cx + 4.5, cy),
                egui::pos2(cx - 3.5, cy + 4.5),
            ];
            painter.add(egui::Shape::convex_polygon(pts, c, egui::Stroke::NONE));
        }
        TimerState::Paused => {
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(cx - 4.0, cy - 4.5), egui::pos2(cx - 1.2, cy + 4.5)),
                1.0,
                c,
            );
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(cx + 1.2, cy - 4.5), egui::pos2(cx + 4.0, cy + 4.5)),
                1.0,
                c,
            );
        }
        TimerState::Stopped => {
            painter.rect_filled(
                egui::Rect::from_center_size(egui::pos2(cx, cy), egui::vec2(8.0, 8.0)),
                1.0,
                c,
            );
        }
    }
}

fn main() -> eframe::Result<()> {
    platform::init_platform_theme();
    let (config, config_path) = AppConfig::load_or_create();
    let profile = config.active_profile().clone();
    let (pos_x, pos_y) = platform::compute_window_position(
        config.status.position,
        config.status.last_monitor,
        profile.width,
        profile.height,
        profile.margin,
    );

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("PPT Timer")
        .with_decorations(false)
        .with_transparent(true)
        .with_has_shadow(false)
        .with_always_on_top()
        .with_resizable(false)
        .with_inner_size([profile.width, profile.height])
        .with_position([pos_x, pos_y]);

    if let Some(icon) = tray::load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "PPT Timer",
        options,
        Box::new(move |cc| Ok(Box::new(PptTimerApp::new(cc, config, config_path)))),
    )
}
