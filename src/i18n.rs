use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct I18n {
    pub current_lang: String,
    langs: HashMap<String, HashMap<String, String>>,
    lang_names: Vec<(String, String)>,
}

impl I18n {
    pub fn new(lang_code: &str, config_dir: Option<&Path>) -> Self {
        let mut langs = HashMap::new();
        langs.insert("zh_TW".to_string(), builtin_zh_tw());
        langs.insert("zh_CN".to_string(), builtin_zh_cn());
        langs.insert("en_US".to_string(), builtin_en_us());
        langs.insert("ja_JP".to_string(), builtin_ja_jp());
        langs.insert("ko_KR".to_string(), builtin_ko_kr());

        // Optional external languages.json alongside config.json
        if let Some(dir) = config_dir {
            let ext_path = dir.join("languages.json");
            if ext_path.exists() {
                if let Ok(raw) = fs::read_to_string(&ext_path) {
                    if let Ok(ext) =
                        serde_json::from_str::<HashMap<String, HashMap<String, String>>>(&raw)
                    {
                        for (code, map) in ext {
                            langs.entry(code).or_default().extend(map);
                        }
                    }
                }
            }
        }

        let mut lang_names: Vec<(String, String)> = langs
            .iter()
            .map(|(code, map)| {
                let name = map
                    .get("lang_name")
                    .cloned()
                    .unwrap_or_else(|| code.clone());
                (code.clone(), name)
            })
            .collect();
        lang_names.sort_by(|a, b| a.0.cmp(&b.0));

        let current_lang = if langs.contains_key(lang_code) {
            lang_code.to_string()
        } else {
            "zh_TW".to_string()
        };

        Self {
            current_lang,
            langs,
            lang_names,
        }
    }

    pub fn set_language(&mut self, code: &str) {
        if self.langs.contains_key(code) {
            self.current_lang = code.to_string();
        }
    }

    pub fn available_languages(&self) -> &[(String, String)] {
        &self.lang_names
    }

    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(map) = self.langs.get(&self.current_lang) {
            if let Some(val) = map.get(key) {
                return val.as_str();
            }
        }
        if let Some(map) = self.langs.get("en_US") {
            if let Some(val) = map.get(key) {
                return val.as_str();
            }
        }
        key
    }
}

fn builtin_zh_tw() -> HashMap<String, String> {
    HashMap::from([
        ("lang_name".into(), "繁體中文".into()),
        ("start".into(), "開始".into()),
        ("pause".into(), "暫停".into()),
        ("reset".into(), "重置".into()),
        ("custom_time".into(), "自訂時間...".into()),
        ("settings".into(), "設定...".into()),
        ("reload".into(), "重新讀取設定".into()),
        ("quit".into(), "離開".into()),
        ("show_timer".into(), "顯示計時器".into()),
        ("hide_timer".into(), "隱藏計時器".into()),
        ("position".into(), "位置".into()),
        ("pos_tl".into(), "左上".into()),
        ("pos_tr".into(), "右上".into()),
        ("pos_bl".into(), "左下".into()),
        ("pos_br".into(), "右下".into()),
        ("monitor".into(), "螢幕".into()),
        ("profiles".into(), "設定檔".into()),
        ("settings_title".into(), "PPT Timer 設定".into()),
        ("custom_time_title".into(), "自訂倒數時間".into()),
        ("custom_time_prompt".into(), "請輸入時間（格式 MM:SS 或總秒數）：".into()),
        ("apply".into(), "套用".into()),
        ("cancel".into(), "取消".into()),
        ("close".into(), "關閉".into()),
        ("save".into(), "儲存".into()),
        ("saved_success".into(), "設定已儲存".into()),
        ("add_profile".into(), "新增".into()),
        ("delete_profile".into(), "刪除".into()),
        ("move_up".into(), "↑ 上移".into()),
        ("move_down".into(), "↓ 下移".into()),
        ("unsaved_title".into(), "尚未儲存變更".into()),
        ("unsaved_msg".into(), "您有尚未儲存的設定變更，確定要關閉嗎？".into()),
        ("save_and_close".into(), "儲存並關閉".into()),
        ("discard_and_close".into(), "不儲存關閉".into()),
        ("new_profile_default".into(), "新設定檔".into()),
        ("tab_general".into(), "一般".into()),
        ("tab_appearance".into(), "外觀".into()),
        ("tab_alert".into(), "警示".into()),
        ("tab_hotkey".into(), "快捷鍵".into()),
        ("tab_about".into(), "關於".into()),
        ("lbl_language".into(), "介面語言".into()),
        ("lbl_theme_mode".into(), "設定視窗主題".into()),
        ("theme_system".into(), "跟隨系統".into()),
        ("theme_dark".into(), "深色".into()),
        ("theme_light".into(), "淺色".into()),
        ("lbl_show_taskbar".into(), "在工作列 / Dock 顯示圖示".into()),
        ("lbl_show_taskbar_countdown".into(), "在工作列 / 選單列顯示倒數狀態".into()),
        ("lbl_show_tooltip".into(), "滑鼠懸停顯示快捷鍵提示".into()),
        ("lbl_profile_name".into(), "設定檔名稱".into()),
        ("lbl_timer_mode".into(), "計時模式".into()),
        ("mode_countdown".into(), "倒數計時".into()),
        ("mode_stopwatch".into(), "正計時 (碼表)".into()),
        ("lbl_duration".into(), "倒數時間 (秒)".into()),
        ("lbl_width".into(), "視窗寬度".into()),
        ("lbl_height".into(), "視窗高度".into()),
        ("lbl_opacity".into(), "不透明度 (0-255)".into()),
        ("lbl_margin".into(), "邊緣距離".into()),
        ("lbl_corner_radius".into(), "圓角半徑".into()),
        ("apply_appearance_all".into(), "將此頁外觀套用到所有設定檔".into()),
        ("applied_all_toast".into(), "已套用到所有設定檔（尚未儲存）".into()),
        ("lbl_fontsize".into(), "字體大小".into()),
        ("lbl_fontface".into(), "字體名稱 (留空使用預設)".into()),
        ("lbl_fontbold".into(), "粗體顯示".into()),
        ("lbl_show_indicator".into(), "顯示狀態指示符號".into()),
        ("lbl_bg_color".into(), "背景顏色".into()),
        ("lbl_text_color".into(), "文字顏色".into()),
        ("lbl_ahead".into(), "倒數前警告 (秒)".into()),
        ("lbl_ahead_color".into(), "警告文字顏色".into()),
        ("lbl_timeout_color".into(), "時間到文字顏色".into()),
        ("lbl_play_warn".into(), "播放警告音效".into()),
        ("lbl_warn_file".into(), "警告音效檔 (留空使用內建鈴聲)".into()),
        ("lbl_play_finish".into(), "播放結束音效".into()),
        ("lbl_finish_file".into(), "結束音效檔 (留空使用內建鈴聲)".into()),
        ("browse".into(), "瀏覽...".into()),
        ("test_sound".into(), "試聽".into()),
        ("lbl_key_start".into(), "開始計時".into()),
        ("lbl_key_pause".into(), "暫停計時".into()),
        ("lbl_key_reset".into(), "重置計時".into()),
        ("lbl_key_toggle".into(), "顯示 / 隱藏計時器".into()),
        ("lbl_key_quit".into(), "離開程式".into()),
        ("hotkey_hint".into(), "可使用 Mod 自動依系統切換 (macOS=Cmd ⌘ / Windows=Ctrl)，例如：Mod+Shift+K、F9、F12".into()),
        ("about_desc".into(), "跨平台 (macOS / Windows) 輕量置頂簡報倒數計時器。\n使用 Rust + egui 開發。".into()),
        ("config_path_lbl".into(), "設定檔路徑".into()),
        ("reset_defaults".into(), "一鍵還原為預設值".into()),
        ("reset_defaults_done".into(), "已還原為預設設定".into()),
    ])
}

fn builtin_en_us() -> HashMap<String, String> {
    HashMap::from([
        ("lang_name".into(), "English".into()),
        ("start".into(), "Start".into()),
        ("pause".into(), "Pause".into()),
        ("reset".into(), "Reset".into()),
        ("custom_time".into(), "Custom Time...".into()),
        ("settings".into(), "Settings...".into()),
        ("reload".into(), "Reload Config".into()),
        ("quit".into(), "Quit".into()),
        ("show_timer".into(), "Show Timer".into()),
        ("hide_timer".into(), "Hide Timer".into()),
        ("position".into(), "Position".into()),
        ("pos_tl".into(), "Top Left".into()),
        ("pos_tr".into(), "Top Right".into()),
        ("pos_bl".into(), "Bottom Left".into()),
        ("pos_br".into(), "Bottom Right".into()),
        ("monitor".into(), "Monitor".into()),
        ("profiles".into(), "Profiles".into()),
        ("settings_title".into(), "PPT Timer Settings".into()),
        ("custom_time_title".into(), "Custom Countdown".into()),
        ("custom_time_prompt".into(), "Enter time (MM:SS or total seconds):".into()),
        ("apply".into(), "Apply".into()),
        ("cancel".into(), "Cancel".into()),
        ("close".into(), "Close".into()),
        ("save".into(), "Save".into()),
        ("saved_success".into(), "Settings saved".into()),
        ("add_profile".into(), "Add".into()),
        ("delete_profile".into(), "Delete".into()),
        ("move_up".into(), "↑ Up".into()),
        ("move_down".into(), "↓ Down".into()),
        ("unsaved_title".into(), "Unsaved Changes".into()),
        ("unsaved_msg".into(), "You have unsaved changes. Close without saving?".into()),
        ("save_and_close".into(), "Save & Close".into()),
        ("discard_and_close".into(), "Discard".into()),
        ("new_profile_default".into(), "New Profile".into()),
        ("tab_general".into(), "General".into()),
        ("tab_appearance".into(), "Appearance".into()),
        ("tab_alert".into(), "Alert".into()),
        ("tab_hotkey".into(), "Hotkeys".into()),
        ("tab_about".into(), "About".into()),
        ("lbl_language".into(), "Language".into()),
        ("lbl_theme_mode".into(), "Settings Theme".into()),
        ("theme_system".into(), "System".into()),
        ("theme_dark".into(), "Dark".into()),
        ("theme_light".into(), "Light".into()),
        ("lbl_show_taskbar".into(), "Show icon in Taskbar / Dock".into()),
        ("lbl_show_taskbar_countdown".into(), "Show countdown in Taskbar / Menu Bar".into()),
        ("lbl_show_tooltip".into(), "Show hotkey tooltip on hover".into()),
        ("lbl_profile_name".into(), "Profile Name".into()),
        ("lbl_timer_mode".into(), "Timer Mode".into()),
        ("mode_countdown".into(), "Countdown".into()),
        ("mode_stopwatch".into(), "Stopwatch".into()),
        ("lbl_duration".into(), "Duration (seconds)".into()),
        ("lbl_width".into(), "Window Width".into()),
        ("lbl_height".into(), "Window Height".into()),
        ("lbl_opacity".into(), "Opacity (0-255)".into()),
        ("lbl_margin".into(), "Screen Margin".into()),
        ("lbl_corner_radius".into(), "Corner Radius".into()),
        ("apply_appearance_all".into(), "Apply Appearance to All Profiles".into()),
        ("applied_all_toast".into(), "Applied to all profiles (unsaved)".into()),
        ("lbl_fontsize".into(), "Font Size".into()),
        ("lbl_fontface".into(), "Font Family (blank = default)".into()),
        ("lbl_fontbold".into(), "Bold Text".into()),
        ("lbl_show_indicator".into(), "Show Status Indicator".into()),
        ("lbl_bg_color".into(), "Background Color".into()),
        ("lbl_text_color".into(), "Text Color".into()),
        ("lbl_ahead".into(), "Warning Threshold (seconds)".into()),
        ("lbl_ahead_color".into(), "Warning Color".into()),
        ("lbl_timeout_color".into(), "Timeout Color".into()),
        ("lbl_play_warn".into(), "Play Warning Sound".into()),
        ("lbl_warn_file".into(), "Warning Sound (blank = built-in)".into()),
        ("lbl_play_finish".into(), "Play Finish Sound".into()),
        ("lbl_finish_file".into(), "Finish Sound (blank = built-in)".into()),
        ("browse".into(), "Browse...".into()),
        ("test_sound".into(), "Test".into()),
        ("lbl_key_start".into(), "Start Timer".into()),
        ("lbl_key_pause".into(), "Pause Timer".into()),
        ("lbl_key_reset".into(), "Reset Timer".into()),
        ("lbl_key_toggle".into(), "Show / Hide Timer".into()),
        ("lbl_key_quit".into(), "Quit App".into()),
        ("hotkey_hint".into(), "Use Mod to adapt automatically (macOS=Cmd ⌘ / Windows=Ctrl), e.g. Mod+Shift+K, F9, F12".into()),
        ("about_desc".into(), "Cross-platform (macOS / Windows) lightweight always-on-top presentation timer.\nBuilt with Rust + egui.".into()),
        ("config_path_lbl".into(), "Config Path".into()),
        ("reset_defaults".into(), "Reset to Defaults".into()),
        ("reset_defaults_done".into(), "Restored to default settings".into()),
    ])
}

fn builtin_zh_cn() -> HashMap<String, String> {
    HashMap::from([
        ("lang_name".into(), "简体中文".into()),
        ("start".into(), "开始".into()),
        ("pause".into(), "暂停".into()),
        ("reset".into(), "重置".into()),
        ("custom_time".into(), "自定义时间...".into()),
        ("settings".into(), "设置...".into()),
        ("reload".into(), "重新加载配置".into()),
        ("quit".into(), "退出".into()),
        ("show_timer".into(), "显示计时器".into()),
        ("hide_timer".into(), "隐藏计时器".into()),
        ("position".into(), "位置".into()),
        ("pos_tl".into(), "左上".into()),
        ("pos_tr".into(), "右上".into()),
        ("pos_bl".into(), "左下".into()),
        ("pos_br".into(), "右下".into()),
        ("monitor".into(), "显示器".into()),
        ("profiles".into(), "配置文件".into()),
        ("settings_title".into(), "PPT Timer 设置".into()),
        ("custom_time_title".into(), "自定义倒计时".into()),
        ("custom_time_prompt".into(), "请输入时间（格式 MM:SS 或总秒数）：".into()),
        ("apply".into(), "应用".into()),
        ("cancel".into(), "取消".into()),
        ("close".into(), "关闭".into()),
        ("save".into(), "保存".into()),
        ("saved_success".into(), "设置已保存".into()),
        ("add_profile".into(), "新建".into()),
        ("delete_profile".into(), "删除".into()),
        ("move_up".into(), "↑ 上移".into()),
        ("move_down".into(), "↓ 下移".into()),
        ("unsaved_title".into(), "未保存的更改".into()),
        ("unsaved_msg".into(), "您有尚未保存的更改，确定要关闭吗？".into()),
        ("save_and_close".into(), "保存并关闭".into()),
        ("discard_and_close".into(), "不保存关闭".into()),
        ("new_profile_default".into(), "新配置".into()),
        ("tab_general".into(), "常规".into()),
        ("tab_appearance".into(), "外观".into()),
        ("tab_alert".into(), "提醒".into()),
        ("tab_hotkey".into(), "快捷键".into()),
        ("tab_about".into(), "关于".into()),
        ("lbl_language".into(), "界面语言".into()),
        ("lbl_theme_mode".into(), "设置窗口主题".into()),
        ("theme_system".into(), "跟随系统".into()),
        ("theme_dark".into(), "深色".into()),
        ("theme_light".into(), "浅色".into()),
        ("lbl_show_taskbar".into(), "在任务栏 / Dock 显示图标".into()),
        ("lbl_show_taskbar_countdown".into(), "在任务栏 / 菜单栏显示倒计时状态".into()),
        ("lbl_show_tooltip".into(), "鼠标悬停显示快捷键提示".into()),
        ("lbl_profile_name".into(), "配置名称".into()),
        ("lbl_timer_mode".into(), "计时模式".into()),
        ("mode_countdown".into(), "倒计时".into()),
        ("mode_stopwatch".into(), "正计时 (秒表)".into()),
        ("lbl_duration".into(), "倒计时长 (秒)".into()),
        ("lbl_width".into(), "窗口宽度".into()),
        ("lbl_height".into(), "窗口高度".into()),
        ("lbl_opacity".into(), "不透明度 (0-255)".into()),
        ("lbl_margin".into(), "屏幕边距".into()),
        ("lbl_corner_radius".into(), "圆角半径".into()),
        ("apply_appearance_all".into(), "将此页外观应用到所有配置".into()),
        ("applied_all_toast".into(), "已应用到所有配置（尚未保存）".into()),
        ("lbl_fontsize".into(), "字体大小".into()),
        ("lbl_fontface".into(), "字体名称 (留空使用默认)".into()),
        ("lbl_fontbold".into(), "粗体显示".into()),
        ("lbl_show_indicator".into(), "显示状态指示符".into()),
        ("lbl_bg_color".into(), "背景颜色".into()),
        ("lbl_text_color".into(), "文字颜色".into()),
        ("lbl_ahead".into(), "提前警告 (秒)".into()),
        ("lbl_ahead_color".into(), "警告文字颜色".into()),
        ("lbl_timeout_color".into(), "超时文字颜色".into()),
        ("lbl_play_warn".into(), "播放警告音效".into()),
        ("lbl_warn_file".into(), "警告音效文件 (留空使用内置)".into()),
        ("lbl_play_finish".into(), "播放结束音效".into()),
        ("lbl_finish_file".into(), "结束音效文件 (留空使用内置)".into()),
        ("browse".into(), "浏览...".into()),
        ("test_sound".into(), "试听".into()),
        ("lbl_key_start".into(), "开始计时".into()),
        ("lbl_key_pause".into(), "暂停计时".into()),
        ("lbl_key_reset".into(), "重置计时".into()),
        ("lbl_key_toggle".into(), "显示 / 隐藏计时器".into()),
        ("lbl_key_quit".into(), "退出程序".into()),
        ("hotkey_hint".into(), "可使用 Mod 自动随系统切换 (macOS=Cmd ⌘ / Windows=Ctrl)，示例：Mod+Shift+K、F9、F12".into()),
        ("about_desc".into(), "跨平台 (macOS / Windows) 轻量置顶演讲倒计时器。\n使用 Rust + egui 开发。".into()),
        ("config_path_lbl".into(), "配置文件路径".into()),
        ("reset_defaults".into(), "一键恢复为默认值".into()),
        ("reset_defaults_done".into(), "已恢复为默认设置".into()),
    ])
}

fn builtin_ja_jp() -> HashMap<String, String> {
    HashMap::from([
        ("lang_name".into(), "日本語".into()),
        ("start".into(), "開始".into()),
        ("pause".into(), "一時停止".into()),
        ("reset".into(), "リセット".into()),
        ("custom_time".into(), "時間指定...".into()),
        ("settings".into(), "設定...".into()),
        ("reload".into(), "設定を再読み込み".into()),
        ("quit".into(), "終了".into()),
        ("show_timer".into(), "タイマーを表示".into()),
        ("hide_timer".into(), "タイマーを隠す".into()),
        ("position".into(), "表示位置".into()),
        ("pos_tl".into(), "左上".into()),
        ("pos_tr".into(), "右上".into()),
        ("pos_bl".into(), "左下".into()),
        ("pos_br".into(), "右下".into()),
        ("monitor".into(), "モニター".into()),
        ("profiles".into(), "プロファイル".into()),
        ("settings_title".into(), "PPT Timer 設定".into()),
        ("custom_time_title".into(), "カウントダウン時間設定".into()),
        ("custom_time_prompt".into(), "時間を入力（MM:SS または秒数）：".into()),
        ("apply".into(), "適用".into()),
        ("cancel".into(), "キャンセル".into()),
        ("close".into(), "閉じる".into()),
        ("save".into(), "保存".into()),
        ("saved_success".into(), "設定を保存しました".into()),
        ("add_profile".into(), "追加".into()),
        ("delete_profile".into(), "削除".into()),
        ("move_up".into(), "↑ 上へ".into()),
        ("move_down".into(), "↓ 下へ".into()),
        ("unsaved_title".into(), "未保存の変更".into()),
        ("unsaved_msg".into(), "保存されていない変更があります。閉じてもよろしいですか？".into()),
        ("save_and_close".into(), "保存して閉じる".into()),
        ("discard_and_close".into(), "破棄して閉じる".into()),
        ("new_profile_default".into(), "新規プロファイル".into()),
        ("tab_general".into(), "一般".into()),
        ("tab_appearance".into(), "外観".into()),
        ("tab_alert".into(), "通知".into()),
        ("tab_hotkey".into(), "ショートカット".into()),
        ("tab_about".into(), "情報".into()),
        ("lbl_language".into(), "言語".into()),
        ("lbl_theme_mode".into(), "設定画面のテーマ".into()),
        ("theme_system".into(), "システムに従う".into()),
        ("theme_dark".into(), "ダーク".into()),
        ("theme_light".into(), "ライト".into()),
        ("lbl_show_taskbar".into(), "タスクバー / Dock にアイコンを表示".into()),
        ("lbl_show_taskbar_countdown".into(), "タスクバー / メニューバーにカウントダウンを表示".into()),
        ("lbl_show_tooltip".into(), "ホバー時にショートカットを表示".into()),
        ("lbl_profile_name".into(), "プロファイル名".into()),
        ("lbl_timer_mode".into(), "タイマーモード".into()),
        ("mode_countdown".into(), "カウントダウン".into()),
        ("mode_stopwatch".into(), "ストップウォッチ".into()),
        ("lbl_duration".into(), "時間 (秒)".into()),
        ("lbl_width".into(), "ウィンドウ幅".into()),
        ("lbl_height".into(), "ウィンドウ高さ".into()),
        ("lbl_opacity".into(), "不透明度 (0-255)".into()),
        ("lbl_margin".into(), "画面端の余白".into()),
        ("lbl_corner_radius".into(), "角丸の半径".into()),
        ("apply_appearance_all".into(), "この外観設定を全プロファイルに適用".into()),
        ("applied_all_toast".into(), "全プロファイルに適用しました（未保存）".into()),
        ("lbl_fontsize".into(), "フォントサイズ".into()),
        ("lbl_fontface".into(), "フォント名 (空欄で標準)".into()),
        ("lbl_fontbold".into(), "太字".into()),
        ("lbl_show_indicator".into(), "状態インジケーターを表示".into()),
        ("lbl_bg_color".into(), "背景色".into()),
        ("lbl_text_color".into(), "文字色".into()),
        ("lbl_ahead".into(), "事前警告 (秒)".into()),
        ("lbl_ahead_color".into(), "警告時の文字色".into()),
        ("lbl_timeout_color".into(), "時間切れの文字色".into()),
        ("lbl_play_warn".into(), "警告音を鳴らす".into()),
        ("lbl_warn_file".into(), "警告音ファイル (空欄で内蔵音)".into()),
        ("lbl_play_finish".into(), "終了音を鳴らす".into()),
        ("lbl_finish_file".into(), "終了音ファイル (空欄で内蔵音)".into()),
        ("browse".into(), "参照...".into()),
        ("test_sound".into(), "テスト".into()),
        ("lbl_key_start".into(), "開始".into()),
        ("lbl_key_pause".into(), "一時停止".into()),
        ("lbl_key_reset".into(), "リセット".into()),
        ("lbl_key_toggle".into(), "表示 / 非表示".into()),
        ("lbl_key_quit".into(), "アプリを終了".into()),
        ("hotkey_hint".into(), "Mod は OS に応じて自動切替 (macOS=Cmd ⌘ / Windows=Ctrl)。例: Mod+Shift+K, F9, F12".into()),
        ("about_desc".into(), "クロスプラットフォーム (macOS / Windows) 軽量最前面プレゼンタイマー。\nRust + egui 製。".into()),
        ("config_path_lbl".into(), "設定ファイルパス".into()),
        ("reset_defaults".into(), "初期設定に戻す".into()),
        ("reset_defaults_done".into(), "初期設定に戻しました".into()),
    ])
}

fn builtin_ko_kr() -> HashMap<String, String> {
    HashMap::from([
        ("lang_name".into(), "한국어".into()),
        ("start".into(), "시작".into()),
        ("pause".into(), "일시정지".into()),
        ("reset".into(), "초기화".into()),
        ("custom_time".into(), "시간 직접 설정...".into()),
        ("settings".into(), "설정...".into()),
        ("reload".into(), "설정 다시 불러오기".into()),
        ("quit".into(), "종료".into()),
        ("show_timer".into(), "타이머 표시".into()),
        ("hide_timer".into(), "타이머 숨기기".into()),
        ("position".into(), "위치".into()),
        ("pos_tl".into(), "왼쪽 위".into()),
        ("pos_tr".into(), "오른쪽 위".into()),
        ("pos_bl".into(), "왼쪽 아래".into()),
        ("pos_br".into(), "오른쪽 아래".into()),
        ("monitor".into(), "모니터".into()),
        ("profiles".into(), "프로필".into()),
        ("settings_title".into(), "PPT Timer 설정".into()),
        ("custom_time_title".into(), "카운트다운 시간 설정".into()),
        ("custom_time_prompt".into(), "시간을 입력하세요 (MM:SS 또는 초):".into()),
        ("apply".into(), "적용".into()),
        ("cancel".into(), "취소".into()),
        ("close".into(), "닫기".into()),
        ("save".into(), "저장".into()),
        ("saved_success".into(), "설정이 저장되었습니다".into()),
        ("add_profile".into(), "추가".into()),
        ("delete_profile".into(), "삭제".into()),
        ("move_up".into(), "↑ 위로".into()),
        ("move_down".into(), "↓ 아래로".into()),
        ("unsaved_title".into(), "저장되지 않은 변경 사항".into()),
        ("unsaved_msg".into(), "저장하지 않은 변경 사항이 있습니다. 닫으시겠습니까?".into()),
        ("save_and_close".into(), "저장 후 닫기".into()),
        ("discard_and_close".into(), "저장 안 함".into()),
        ("new_profile_default".into(), "새 프로필".into()),
        ("tab_general".into(), "일반".into()),
        ("tab_appearance".into(), "모양".into()),
        ("tab_alert".into(), "알림".into()),
        ("tab_hotkey".into(), "단축키".into()),
        ("tab_about".into(), "정보".into()),
        ("lbl_language".into(), "언어".into()),
        ("lbl_theme_mode".into(), "설정 창 테마".into()),
        ("theme_system".into(), "시스템 설정 따름".into()),
        ("theme_dark".into(), "다크".into()),
        ("theme_light".into(), "라이트".into()),
        ("lbl_show_taskbar".into(), "작업 표시줄 / Dock에 아이콘 표시".into()),
        ("lbl_show_taskbar_countdown".into(), "작업 표시줄 / 메뉴 막대에 카운트다운 상태 표시".into()),
        ("lbl_show_tooltip".into(), "마우스 오버 시 단축키 표시".into()),
        ("lbl_profile_name".into(), "프로필 이름".into()),
        ("lbl_timer_mode".into(), "타이머 모드".into()),
        ("mode_countdown".into(), "카운트다운".into()),
        ("mode_stopwatch".into(), "스톱워치".into()),
        ("lbl_duration".into(), "시간 (초)".into()),
        ("lbl_width".into(), "창 너비".into()),
        ("lbl_height".into(), "창 높이".into()),
        ("lbl_opacity".into(), "불투명도 (0-255)".into()),
        ("lbl_margin".into(), "화면 여백".into()),
        ("lbl_corner_radius".into(), "모서리 둥글기".into()),
        ("apply_appearance_all".into(), "모든 프로필에 이 모양 적용".into()),
        ("applied_all_toast".into(), "모든 프로필에 적용됨 (저장 전)".into()),
        ("lbl_fontsize".into(), "글꼴 크기".into()),
        ("lbl_fontface".into(), "글꼴 이름 (비우면 기본값)".into()),
        ("lbl_fontbold".into(), "굵게".into()),
        ("lbl_show_indicator".into(), "상태 표시기 보이기".into()),
        ("lbl_bg_color".into(), "배경색".into()),
        ("lbl_text_color".into(), "글자색".into()),
        ("lbl_ahead".into(), "사전 경고 (초)".into()),
        ("lbl_ahead_color".into(), "경고 글자색".into()),
        ("lbl_timeout_color".into(), "시간 초과 글자색".into()),
        ("lbl_play_warn".into(), "경고음 재생".into()),
        ("lbl_warn_file".into(), "경고음 파일 (비우면 기본음)".into()),
        ("lbl_play_finish".into(), "종료음 재생".into()),
        ("lbl_finish_file".into(), "종료음 파일 (비우면 기본음)".into()),
        ("browse".into(), "찾아보기...".into()),
        ("test_sound".into(), "미리듣기".into()),
        ("lbl_key_start".into(), "시작".into()),
        ("lbl_key_pause".into(), "일시정지".into()),
        ("lbl_key_reset".into(), "초기화".into()),
        ("lbl_key_toggle".into(), "표시 / 숨기기".into()),
        ("lbl_key_quit".into(), "앱 종료".into()),
        ("hotkey_hint".into(), "Mod는 OS에 맞게 자동 전환됩니다 (macOS=Cmd ⌘ / Windows=Ctrl). 예: Mod+Shift+K, F9, F12".into()),
        ("about_desc".into(), "크로스 플랫폼 (macOS / Windows) 경량 최상단 프레젠테이션 타이머.\nRust + egui로 제작.".into()),
        ("config_path_lbl".into(), "설정 파일 경로".into()),
        ("reset_defaults".into(), "기본값으로 초기화".into()),
        ("reset_defaults_done".into(), "기본 설정으로 복원되었습니다".into()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_languages_have_every_key() {
        let base = builtin_en_us();
        let others = [
            ("zh_TW", builtin_zh_tw()),
            ("zh_CN", builtin_zh_cn()),
            ("ja_JP", builtin_ja_jp()),
            ("ko_KR", builtin_ko_kr()),
        ];
        for (code, map) in others {
            for key in base.keys() {
                assert!(map.contains_key(key), "Language {code} missing key {key}");
            }
        }
    }
}
