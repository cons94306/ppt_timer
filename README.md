# ⏱️ PPT Timer (v4.0.0 — macOS & Windows)

**PPT Timer** 是一個專為演講者、簡報者與直播主設計的**跨平台（macOS / Windows）、輕量級、透明置頂**倒數計時器。
已從舊版 Python/Tkinter 完整改寫為 **Rust + egui** 原生應用程式，單一執行檔即可運作，啟動快速、低記憶體佔用。

## ✨ 主要特色 (Features)

* **🖥️ 支援 macOS 與 Windows 雙平台**：
  * **macOS**：提供獨立 `PPT Timer.app` 套件，透過 `NSWindow`（`NSPopUpMenuWindowLevel - 1` + `CanJoinAllSpaces` + `FullScreenAuxiliary`）穩定浮在 Keynote / PowerPoint 全螢幕簡報上方，且右鍵選單永不被遮擋。
  * **Windows**：採用 `glow` 透明渲染與 `CreateRoundRectRgn` 圓角裁切，無外框陰影、無頂部白線、無黑角，並依高 DPI 縮放自動換算螢幕邊界。
* **🔤 內嵌 Google Noto Sans 字體**：無需系統額外安裝字體，雙平台皆呈現清晰、無斜線 `0` 的等寬數字，亦支援自訂字體名稱。
* **🛡️ 永遠置頂與多螢幕定位**：支援左上 / 右上 / 左下 / 右下固定位置、自訂邊距（預設 `6px`）、圓角半徑（`0 ~ 40`）、不透明度（`0 ~ 255`）、多螢幕選擇與滑鼠拖曳自由定位。
* **⌨️ 原生全域快捷鍵**：即使焦點在簡報軟體中依然有效；Windows 針對系統保留的 `F12` 自動啟用低階鍵盤 Hook (`WH_KEYBOARD_LL`) 備援，確保 `F12` 重置正常運作。
* **🔔 內建音效與自訂提示**：內建 `ring.wav` 鈴聲，亦支援自訂 `.wav` / `.mp3` / `.ogg` / `.flac` 警告與結束音效。
* **💾 多組設定檔 (Profiles)**：
  * 預設提供 `10 min`、`12 min`、`15 min`、`20 min`、`10s Test`（超時文字為 `#BC0F2A`）。
  * 支援新增、刪除、上移 / 下移排序、**一鍵將外觀套用到所有設定檔**、**一鍵還原預設值**，以及修改目前設定檔時**不重置進行中的倒數狀態**。
* **🌍 5 種內建語系與深淺色主題**：內建繁體中文 (`zh_TW`)、簡體中文 (`zh_CN`)、English (`en_US`)、日本語 (`ja_JP`)、한국어 (`ko_KR`)，支援外部 `languages.json` 擴充與跟隨系統 / 深 / 淺色主題。

## 🎮 操作說明 (Controls)

### 🖱️ 滑鼠操作
* **左鍵拖曳**：移動計時器位置（自動切換為手動位置）
* **左鍵雙擊**：關閉程式
* **右鍵點擊** 或 **系統匣 / 選單列圖示**：開啟功能選單（開始 / 暫停 / 重置 / 自訂時間 / 顯示或隱藏 / 位置 / 設定檔 / 設定 / 重新讀取 / 離開）

### ⌨️ 預設全域快捷鍵 (Hotkeys)

| 功能 | 預設按鍵 | 說明 |
|---|---|---|
| 開始 (Start) | `F9` | 開始或繼續倒數計時 |
| 暫停 (Pause) | `F10` | 暫停計時 |
| 重置 (Reset) | `F12` | 重置回初始時間並停止音效 |
| 隱藏/顯示 (Toggle) | `F7` | 隱藏或顯示計時器畫面 |
| 離開 (Quit) | `Ctrl + Shift + K` | 關閉程式 |

> ⚙️ 所有快捷鍵皆可在右鍵選單 > **「設定...」** 中自訂（支援 `Cmd+...`、`Ctrl+...`、`Alt+...`、`Shift+...`）。

## ⚙️ 設定檔位置 (Configuration)

程式啟動時若找不到 `config.json`（或檔案損壞），會自動生成預設設定檔：

* **macOS `PPT Timer.app`**：儲存於 `~/Library/Application Support/ppt_timer/config.json`
* **Windows `ppt_timer.exe` / macOS 單一執行檔**：優先儲存於執行檔相同目錄下的 `config.json`（可攜模式）；若目錄為唯讀，則自動改存 `%APPDATA%\ppt_timer\config.json`
* 實際路徑可在 **「設定 > 關於」** 分頁中查看，並可直接點擊 **「一鍵還原為預設值」**。

## 🛠️ 建置與打包 (Build & Package)

需要安裝 [Rust](https://rustup.rs/) 工具鏈：

```bash
# 執行單元測試
cargo test

# 編譯並打包 macOS 獨立 App (target/release/PPT Timer.app)
./scripts/package_macos.sh

# 編譯 Windows Release 執行檔
cargo build --release --target x86_64-pc-windows-gnu
```

## 📝 License
MIT License.
