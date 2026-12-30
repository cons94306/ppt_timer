# ⏱️ PPT Timer

**繁體中文** | [English](README_EN.md)

![Version](https://img.shields.io/badge/Version-4.0.0-blue.svg)
![Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-orange.svg)
![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-lightgrey.svg)
![License](https://img.shields.io/badge/License-MIT-green.svg)

**PPT Timer** 是一個專為演講者、簡報者與直播主設計的**跨平台（macOS / Windows）、輕量級、透明置頂**倒數計時器。

自 `v4.0.0` 起已從舊版 Python / Tkinter 完整改寫為 **Rust + egui (`eframe`)** 原生應用程式，啟動迅速、低記憶體佔用、單一執行檔即開即用。

---

## 📥 下載與安裝 (Download)

請前往 [Releases 頁面](https://github.com/cons94306/ppt_timer/releases/latest) 下載對應平台的最新檔案：

| 平台 | 檔案名稱 | 說明 |
|---|---|---|
| **macOS (Apple Silicon)** | `PPT_Timer_macOS_arm64.zip` | 解壓縮後即為獨立 `PPT Timer.app`，可拖曳至「應用程式」資料夾 |
| **Windows (x64)** | `ppt_timer.exe` | 綠色可攜單一執行檔（已靜態連結執行期函式庫，無需額外安裝環境） |

> [!TIP]
> **macOS 首次開啟提示**：由於未經 Apple 公證（Notarization），若出現「無法驗證開發者」提示，請對 `PPT Timer.app` 按右鍵選擇 **「開啟」**，或於終端機執行 `xattr -cr "PPT Timer.app"`。

---

## ✨ 主要特色 (Features)

* **🖥️ 雙平台原生體驗（macOS & Windows）**
  * **macOS**：提供獨立 `PPT Timer.app` 套件，結合 `NSScreenSaverWindowLevel`、`CanJoinAllSpaces`、`FullScreenAuxiliary` 與 SkyLight 空間綁定，穩定浮動於 Keynote / PowerPoint 全螢幕簡報與所有虛擬桌面（Spaces）上方；內建防 App Nap 機制並可切換是否顯示 Dock 圖示。
  * **Windows**：採用 `glow` 透明渲染後端與 Win32 `CreateRoundRectRgn` 圓角裁切，支援深色模式右鍵選單、高 DPI 自動換算螢幕邊界，無外框陰影與黑角。
* **📋 非阻塞浮動選單與即時選單列倒數**
  * 採用緊湊型非阻塞浮動右鍵選單，開啟選單時**計時器數字依然流暢倒數不中斷**。
  * 支援在系統選單列／工作列即時顯示倒數時間、暫停狀態（`⏸`）與超時狀態（`+00:05`）；macOS 採用獨立主執行緒 `NSTimer` 同步更新，即使切換桌面、進入全螢幕或隱藏計時器也不會凍結，且左／右鍵點擊選單列圖示皆可展開選單。
* **⏱️ 支援倒數計時 & 正計時（Stopwatch / 碼表）模式**
  * 每個設定檔（Profile）皆可選擇 **倒數計時** 或 **正計時 (碼表)** 模式，方便演講排練與 Q&A 計時。
* **🔤 內嵌 Google Noto Sans 字體**
  * 內建 `NotoSans-Bold` / `NotoSans-Regular`，雙平台無需額外安裝字體即可顯示清晰、無斜線 `0` 的數字；亦可指定系統字體名稱或字體檔路徑。
* **🎨 高度客製化外觀**
  * 可自由調整視窗寬度、高度、螢幕邊距、圓角半徑（`0 ~ 40`）、不透明度（`0 ~ 255`，`0` 為完全透明背景）、字體大小、粗體、背景與文字顏色、狀態指示符號（`▶ / ⏸ / ■`）。
  * 提供 **「將此頁外觀套用到所有設定檔」** 一鍵同步按鈕，免去重複設定。
* **⌨️ 原生全域快捷鍵**
  * 即使焦點在簡報軟體或全螢幕播放中依然有效，免裝鍵盤鉤子驅動、降低防毒誤報。
  * Windows 針對系統保留的 **`F12`**（及其他註冊衝突的按鍵）自動啟用 `WH_KEYBOARD_LL` 低階 Hook 備援，確保重置熱鍵正常運作。
* **🔔 內建與自訂音效提示**
  * 內嵌 `ring.wav` 鈴聲，亦支援自訂 `.wav` / `.mp3` / `.ogg` / `.flac` 倒數警告與結束音效，並可於設定頁直接試聽。
* **💾 多組設定檔與安全儲存**
  * 內建 `10 min`、`12 min`、`15 min`、`20 min`、`Stopwatch (⏱)`、`10s Test`（支援新增、刪除、上移 / 下移排序）。
  * **修改目前設定檔並儲存時，不會重置進行中的倒數狀態**；僅在切換至其他設定檔時才重置時間。
  * 設定視窗設有 **「儲存」 / 「關閉」** 按鈕，有未儲存變更時關閉會跳出確認提示（儲存並關閉 / 不儲存關閉 / 取消）。
  * 「關於」分頁提供 **「一鍵還原為預設值」**。
* **🌍 5 種內建語系與深淺色主題**
  * 內建繁體中文 (`zh_TW`)、簡體中文 (`zh_CN`)、English (`en_US`)、日本語 (`ja_JP`)、한국어 (`ko_KR`)。
  * 設定視窗支援跟隨系統 / 深色 / 淺色主題。
  * 可在 `config.json` 同目錄放置 `languages.json` 擴充更多語系。

---

## 🎮 操作說明 (Controls)

### 🖱️ 滑鼠操作
* **左鍵拖曳**：自由移動計時器位置（自動切換並記住手動座標）
* **右鍵點擊計時器** / **左・右鍵點擊系統匣與選單列圖示**：開啟功能選單（開始 / 暫停 / 重置 / 自訂時間 / 顯示或隱藏 / 位置 / 設定檔 / 設定 / 重新讀取設定 / 離開）
* **滑鼠懸停**：顯示目前快捷鍵提示（可於設定關閉）

### ⌨️ 預設全域快捷鍵 (Hotkeys)

| 功能 | 預設按鍵 | 說明 |
|---|---|---|
| 開始 / 繼續 (Start) | `F9` | 開始倒數，或從暫停狀態精確接續 |
| 暫停 (Pause) | `F10` | 暫停計時（畫面與剩餘秒數一致不跳秒） |
| 重置 (Reset) | `F12` | 重置回初始時間並停止音效 |
| 顯示 / 隱藏 (Toggle) | `F7` | 隱藏或顯示計時器視窗 |
| 離開 (Quit) | `Ctrl + Shift + K` | 關閉程式 |

> ⚙️ 所有快捷鍵皆可在 **「設定 > 快捷鍵」** 中自訂（支援 `F1–F12`、`Ctrl`、`Shift`、`Alt`、`Cmd` / `Super` 等組合鍵）。

---

## 🎛️ 預設外觀與設定檔 (Defaults)

| 項目 | 預設值 |
|---|---|
| 視窗寬度 × 高度 | `170 × 60` |
| 不透明度 (`0 ~ 255`) | `230` |
| 邊緣距離 | `6` |
| 圓角半徑 | `10` |
| 字體大小 | `48`（Noto Sans Bold） |
| 背景色 / 文字色 | `#FFFFFF` / `#000000` |
| 警告秒數 / 警告色 | `0` 秒 / `#000000`（預設關閉變色） |
| 超時文字顏色 | `#BC0F2A` |
| 預設設定檔 | `10 min`、`12 min`、`15 min`、`20 min`、`Stopwatch (⏱)`、`10s Test` |

---

## ⚙️ 設定檔位置 (Configuration)

程式啟動時若找不到 `config.json`（或檔案損壞無法解析），會**自動生成**預設設定檔：

* **macOS `PPT Timer.app`**：`~/Library/Application Support/ppt_timer/config.json`
* **Windows `ppt_timer.exe` / macOS 單一執行檔**：優先建立於執行檔**相同目錄**（可攜模式）；若該目錄為唯讀（例如 `Program Files`），則自動改存 `%APPDATA%\ppt_timer\config.json`
* 可隨時在 **「設定 > 關於」** 查看目前實際使用的完整路徑，或點擊 **「一鍵還原為預設值」**。

### 擴充自訂語系 (`languages.json`)

在 `config.json` 相同目錄建立 `languages.json` 即可覆寫或新增語系，例如：

```json
{
  "fr_FR": {
    "lang_name": "Français",
    "start": "Démarrer",
    "pause": "Pause",
    "reset": "Réinitialiser",
    "quit": "Quitter"
  }
}
```

---

## 🛠️ 從原始碼建置 (Build from Source)

需要安裝 [Rust](https://rustup.rs/)（Edition 2024）：

```bash
# 執行單元測試
cargo test

# 開發模式執行
cargo run

# 編譯並打包 macOS 獨立 App (target/release/PPT Timer.app)
./scripts/package_macos.sh

# 編譯 Windows x64 執行檔 (target/x86_64-pc-windows-gnu/release/ppt_timer.exe)
# macOS 上交叉編譯需先安裝: rustup target add x86_64-pc-windows-gnu && brew install mingw-w64
cargo build --release --target x86_64-pc-windows-gnu
```

---

## ❓ 常見問題 (FAQ)

**Q: 升級新版後還保留舊預設值怎麼辦？**  
A: 請開啟 **「設定 > 關於」** 點擊 **「一鍵還原為預設值」**，或直接刪除 `config.json` 後重開程式。

**Q: Windows 上 `F12` 無法使用？**  
A: 新版已內建 `WH_KEYBOARD_LL` 低階 Hook 備援，若系統保留 `F12` 會自動切換接手。若仍與其他軟體衝突，請於 **「設定 > 快捷鍵」** 改為其他按鍵組合並儲存。

**Q: macOS 右鍵選單或設定視窗在全螢幕簡報時如何使用？**  
A: 計時器設定於 `NSPopUpMenuWindowLevel - 1` 與 `FullScreenAuxiliary` 層級，會浮在全螢幕簡報上方，且系統原生右鍵選單永遠顯示在計時器最前方不會被遮擋。

**Q: 視窗拖到奇怪的位置找不到了？**  
A: 點擊系統匣（Windows 右下角）或選單列（macOS 右上角）的 PPT Timer 圖示，在 **「位置」** 選擇左上 / 右上 / 左下 / 右下即可拉回螢幕內。

---

## 📝 授權條款 (License)

[MIT License](LICENSE)
