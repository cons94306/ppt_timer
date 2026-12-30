use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimerMode {
    #[default]
    Countdown,
    Stopwatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PositionMode {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Manual { x: i32, y: i32 },
}

impl Default for PositionMode {
    fn default() -> Self {
        Self::TopRight
    }
}

impl PositionMode {
    pub fn code(&self) -> &'static str {
        match self {
            Self::TopLeft => "TL",
            Self::TopRight => "TR",
            Self::BottomLeft => "BL",
            Self::BottomRight => "BR",
            Self::Manual { .. } => "MANUAL",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub language: String,
    pub theme_mode: ThemeMode,
    pub show_taskbar_icon: bool,
    pub show_tooltip: bool,
    pub show_taskbar_countdown: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            language: "zh_TW".to_string(),
            theme_mode: ThemeMode::System,
            show_taskbar_icon: true,
            show_tooltip: true,
            show_taskbar_countdown: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortcutsConfig {
    pub start_key: String,
    pub pause_key: String,
    pub reset_key: String,
    pub toggle_key: String,
    pub quit_key: String,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        Self {
            start_key: "F9".to_string(),
            pause_key: "F10".to_string(),
            reset_key: "F12".to_string(),
            toggle_key: "F7".to_string(),
            quit_key: "Mod+Shift+K".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatusConfig {
    pub last_profile_index: usize,
    pub last_monitor: usize,
    pub position: PositionMode,
}

impl Default for StatusConfig {
    fn default() -> Self {
        Self {
            last_profile_index: 0,
            last_monitor: 0,
            position: PositionMode::TopRight,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileConfig {
    pub name: String,
    pub timer_mode: TimerMode,
    pub duration_secs: u64,
    pub ahead_secs: u64,
    pub width: f32,
    pub height: f32,
    pub margin: i32,
    pub corner_radius: f32,
    pub opacity: u8,
    pub font_size: f32,
    pub font_face: String,
    pub font_bold: bool,
    pub background_color: String,
    pub text_color: String,
    pub ahead_color: String,
    pub timeout_color: String,
    pub play_warning_sound: bool,
    pub warning_sound_file: String,
    pub play_finish_sound: bool,
    pub finish_sound_file: String,
    pub show_status_indicator: bool,
}

impl Default for ProfileConfig {
    fn default() -> Self {
        Self {
            name: "Default".to_string(),
            timer_mode: TimerMode::Countdown,
            duration_secs: 1200,
            ahead_secs: 0,
            width: 170.0,
            height: 60.0,
            margin: 6,
            corner_radius: 10.0,
            opacity: 230,
            font_size: 48.0,
            font_face: String::new(),
            font_bold: true,
            background_color: "#FFFFFF".to_string(),
            text_color: "#000000".to_string(),
            ahead_color: "#000000".to_string(),
            timeout_color: "#BC0F2A".to_string(),
            play_warning_sound: false,
            warning_sound_file: String::new(),
            play_finish_sound: false,
            finish_sound_file: String::new(),
            show_status_indicator: true,
        }
    }
}

impl ProfileConfig {
    pub fn with_name_and_duration(name: &str, duration_secs: u64) -> Self {
        Self {
            name: name.to_string(),
            duration_secs,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub general: GeneralConfig,
    pub shortcuts: ShortcutsConfig,
    pub status: StatusConfig,
    pub profiles: Vec<ProfileConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut demo = ProfileConfig::with_name_and_duration("10s Test", 10);
        demo.ahead_secs = 3;
        demo.opacity = 180;
        demo.play_finish_sound = true;

        let mut stopwatch = ProfileConfig::with_name_and_duration("Stopwatch", 0);
        stopwatch.timer_mode = TimerMode::Stopwatch;

        Self {
            general: GeneralConfig::default(),
            shortcuts: ShortcutsConfig::default(),
            status: StatusConfig::default(),
            profiles: vec![
                ProfileConfig::with_name_and_duration("10 min", 600),
                ProfileConfig::with_name_and_duration("12 min", 720),
                ProfileConfig::with_name_and_duration("15 min", 900),
                ProfileConfig::with_name_and_duration("20 min", 1200),
                stopwatch,
                demo,
            ],
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        // 1. Portable path: next to executable (unless inside a macOS .app bundle Contents/MacOS)
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let in_app_bundle = dir
                    .to_string_lossy()
                    .contains(".app/Contents/MacOS");
                if !in_app_bundle {
                    let portable = dir.join("config.json");
                    if portable.exists() || is_dir_writable(dir) {
                        return portable;
                    }
                }
            }
        }

        // 2. Standard user config directory fallback
        #[cfg(target_os = "macos")]
        if let Some(home) = std::env::var_os("HOME") {
            let dir = PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("ppt_timer");
            let _ = fs::create_dir_all(&dir);
            return dir.join("config.json");
        }

        #[cfg(target_os = "windows")]
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let dir = PathBuf::from(appdata).join("ppt_timer");
            let _ = fs::create_dir_all(&dir);
            return dir.join("config.json");
        }

        PathBuf::from("config.json")
    }

    pub fn load_or_create() -> (Self, PathBuf) {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                    if cfg.profiles.is_empty() {
                        cfg.profiles = Self::default().profiles;
                    }
                    if cfg.status.last_profile_index >= cfg.profiles.len() {
                        cfg.status.last_profile_index = 0;
                    }
                    return (cfg, path);
                }
            }
        }
        let cfg = Self::default();
        let _ = cfg.save_to(&path);
        (cfg, path)
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn active_profile(&self) -> &ProfileConfig {
        let idx = self
            .status
            .last_profile_index
            .min(self.profiles.len().saturating_sub(1));
        &self.profiles[idx]
    }
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".ppt_timer_write_probe");
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

pub fn parse_hex_color(hex: &str, fallback: [u8; 3]) -> [u8; 3] {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return [r, g, b];
        }
    }
    fallback
}

pub fn format_hex_color(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_color_roundtrip() {
        assert_eq!(parse_hex_color("#F87171", [0, 0, 0]), [248, 113, 113]);
        assert_eq!(parse_hex_color("FFFFFF", [0, 0, 0]), [255, 255, 255]);
        assert_eq!(parse_hex_color("invalid", [1, 2, 3]), [1, 2, 3]);
        assert_eq!(format_hex_color([10, 20, 30]), "#0A141E");
    }

    #[test]
    fn default_config_serializes_and_deserializes() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string_pretty(&cfg).unwrap();
        let parsed: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.profiles.len(), cfg.profiles.len());
        assert_eq!(parsed.shortcuts.start_key, "F9");
    }
}
