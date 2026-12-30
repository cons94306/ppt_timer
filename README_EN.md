# ⏱️ PPT Timer

[繁體中文](README.md) | **English**

![Version](https://img.shields.io/badge/Version-4.0.0-blue.svg)
![Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-orange.svg)
![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-lightgrey.svg)
![License](https://img.shields.io/badge/License-MIT-green.svg)

**PPT Timer** is a **lightweight, transparent, always-on-top** countdown timer built for speakers, presenters, and streamers on **macOS and Windows**.

Starting with `v4.0.0`, it has been completely rewritten from Python / Tkinter into a native **Rust + egui (`eframe`)** application for instant startup, low memory usage, and single-binary portability.

---

## 📥 Download

Grab the latest build from the [Releases page](https://github.com/cons94306/ppt_timer/releases/latest):

| Platform | Asset | Notes |
|---|---|---|
| **macOS (Apple Silicon)** | `PPT_Timer_macOS_arm64.zip` | Unzip to get the standalone `PPT Timer.app` bundle (drag into Applications) |
| **Windows (x64)** | `ppt_timer.exe` | Portable single executable (statically linked runtime, no extra dependencies) |

> [!TIP]
> **macOS first launch**: Since the bundle is ad-hoc signed rather than Apple-notarized, right-click `PPT Timer.app` and choose **Open**, or run `xattr -cr "PPT Timer.app"` in Terminal.

---

## ✨ Features

* **🖥️ Native macOS & Windows Support**
  * **macOS**: Standalone `PPT Timer.app` bundle combining `NSScreenSaverWindowLevel`, `CanJoinAllSpaces`, `FullScreenAuxiliary`, and SkyLight space binding to float reliably across all Spaces and over fullscreen Keynote / PowerPoint presentations, with App Nap disabled and optional Dock icon toggle.
  * **Windows**: Uses the `glow` rendering backend with Win32 `CreateRoundRectRgn` clipping, dark-mode context menu support, and automatic high-DPI monitor scaling.
* **📋 Non-Blocking Floating Menu & Live Menu Bar Countdown**
  * Uses a compact, non-blocking floating context menu so **the countdown keeps ticking smoothly while the menu is open**.
  * Displays live countdown, pause (`⏸`), and overtime (`+00:05`) status in the menu bar / taskbar. On macOS, an independent main-runloop `NSTimer` keeps the status bar updated across Spaces, fullscreen apps, and hidden mode, and both left-click and right-click on the menu bar icon open the menu.
* **⏱️ Countdown & Stopwatch Modes**
  * Every profile can be configured as either **Countdown** or **Stopwatch** mode, ideal for speech rehearsals and Q&A timing.
* **🔤 Embedded Google Noto Sans Font**
  * Ships with `NotoSans-Bold` / `NotoSans-Regular` built in for crisp digits with an **unslashed `0`** on both platforms—no system font installation required. Custom font names or font file paths are also supported.
* **🎨 Customizable Appearance**
  * Configure window width, height, screen margin, corner radius (`0–40`), opacity (`0–255`, where `0` is a fully transparent background), font size, bold weight, background/text colors, and status indicator (`▶ / ⏸ / ■`).
  * Includes an **"Apply Appearance to All Profiles"** button to avoid repeating edits across profiles.
* **⌨️ Native Global Hotkeys**
  * Works even when a presentation app has focus or is in fullscreen mode.
  * On Windows, keys reserved by the OS (such as **`F12`**) automatically fall back to a `WH_KEYBOARD_LL` low-level keyboard hook so reset works reliably.
* **🔔 Built-In & Custom Audio Alerts**
  * Embeds `ring.wav` and supports custom `.wav` / `.mp3` / `.ogg` / `.flac` files for warning and finish alerts, with in-app preview playback.
* **💾 Multiple Profiles & Safe Editing**
  * Comes with `10 min`, `12 min`, `15 min`, `20 min`, `Stopwatch (⏱)`, and `10s Test` (timeout text in `#BC0F2A`). Supports add, delete, and **Move Up / Move Down** reordering.
  * **Saving changes to the active profile preserves the running countdown**; the timer only resets when switching to a different profile.
  * Settings uses pinned **Save / Close** buttons and prompts for confirmation if closed with unsaved changes (Save & Close / Discard / Cancel).
  * Includes a **Reset to Defaults** button in the **About** tab.
* **🌍 5 Built-In Languages & Theme Support**
  * Built in: Traditional Chinese (`zh_TW`), Simplified Chinese (`zh_CN`), English (`en_US`), Japanese (`ja_JP`), and Korean (`ko_KR`).
  * Settings window supports System / Dark / Light themes.
  * Drop a `languages.json` file next to `config.json` to add or override translations.

---

## 🎮 Controls

### 🖱️ Mouse Controls
* **Left-click & drag**: Reposition the timer anywhere on screen (saved automatically as a manual position)
* **Right-click timer** or **left/right-click tray / menu bar icon**: Open the menu (Start / Pause / Reset / Custom Time / Show or Hide / Position / Profiles / Settings / Reload Config / Quit)
* **Hover**: Show active hotkey hint (can be toggled off in Settings)

### ⌨️ Default Global Hotkeys

| Action | Default Key | Description |
|---|---|---|
| Start / Resume | `F9` | Start countdown or resume accurately from pause |
| Pause | `F10` | Pause countdown (no 1-second jump between pause/resume) |
| Reset | `F12` | Reset to initial duration and stop playing sounds |
| Show / Hide | `F7` | Toggle timer window visibility |
| Quit | `Ctrl + Shift + K` | Close the application |

> ⚙️ All hotkeys can be customized under **Settings → Hotkeys** (supports `F1–F12`, `Ctrl`, `Shift`, `Alt`, `Cmd` / `Super`, etc.).

---

## 🎛️ Default Profile & Appearance

| Setting | Default |
|---|---|
| Window Size (`W × H`) | `170 × 60` |
| Opacity (`0–255`) | `230` |
| Screen Margin | `6` |
| Corner Radius | `10` |
| Font Size | `48` (Noto Sans Bold) |
| Background / Text Color | `#FFFFFF` / `#000000` |
| Warning Threshold / Color | `0s` / `#000000` (color change off by default) |
| Timeout Text Color | `#BC0F2A` |
| Default Profiles | `10 min`, `12 min`, `15 min`, `20 min`, `Stopwatch (⏱)`, `10s Test` |

---

## ⚙️ Configuration

On launch, if `config.json` is missing or corrupted, it is **automatically generated** with default values:

* **macOS `PPT Timer.app`**: `~/Library/Application Support/ppt_timer/config.json`
* **Windows `ppt_timer.exe` / standalone binary**: Saved next to the executable (portable mode) if writable; otherwise falls back to `%APPDATA%\ppt_timer\config.json`
* View the exact active path—or restore defaults in one click—under **Settings → About**.

### Adding Custom Languages (`languages.json`)

Place a `languages.json` file alongside `config.json` to add or override UI strings:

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

## 🛠️ Build from Source

Requires [Rust](https://rustup.rs/) (Edition 2024):

```bash
# Run unit tests
cargo test

# Run in development mode
cargo run

# Build and package standalone macOS app (target/release/PPT Timer.app)
./scripts/package_macos.sh

# Build Windows x64 executable (target/x86_64-pc-windows-gnu/release/ppt_timer.exe)
# Cross-compiling from macOS requires: rustup target add x86_64-pc-windows-gnu && brew install mingw-w64
cargo build --release --target x86_64-pc-windows-gnu
```

---

## ❓ FAQ

**Q: I still see old defaults after upgrading. How do I reset?**  
A: Open **Settings → About** and click **Reset to Defaults**, or delete `config.json` and relaunch.

**Q: `F12` doesn't respond on Windows?**  
A: A `WH_KEYBOARD_LL` fallback hook automatically handles keys reserved by Windows (including `F12`). If another app intercepts the shortcut, rebind it under **Settings → Hotkeys**.

**Q: How do I recover the timer if it's dragged off-screen?**  
A: Click the PPT Timer tray / menu bar icon and pick a corner under **Position** (Top Left / Top Right / Bottom Left / Bottom Right).

---

## 📝 License

[MIT License](LICENSE)
