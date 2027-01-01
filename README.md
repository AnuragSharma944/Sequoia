# Sequoia

A fast, minimalist dark-mode desktop web browser built in **Rust** using [`wry`](https://github.com/tauri-apps/wry) + [`tao`](https://github.com/tauri-apps/tao) (Microsoft WebView2 on Windows 11).

## Download (Windows 10/11 x64)
- **[Download Sequoia Installer (Sequoia-Setup-v0.2.0.exe)](https://github.com/AnuragSharma944/Sequoia/raw/main/releases/Sequoia-Setup-v0.2.0.exe)** — Recommended! Installs Sequoia, creates Desktop & Start Menu shortcuts, and includes a clean uninstaller (no admin required).
- **[Download Portable ZIP (Sequoia-v0.2.0-windows-x64.zip)](https://github.com/AnuragSharma944/Sequoia/raw/main/releases/Sequoia-v0.2.0-windows-x64.zip)** — Unzip and run `Sequoia.exe` directly without installing.
- Includes standalone Chrome/Edge/Brave MV3 folders: `SequoiaDark-Extension/` and `VolumeBooster-Extension/`.
- *Note: Requires Microsoft Edge WebView2 Runtime (pre-installed on Windows 11). If Windows SmartScreen warns on an unsigned app, click **More info → Run anyway**.*

## Features (v0.2.0)
- **Zen-style Collapsible Sidebar**: Resizable (`180–420px`), dockable left or right, auto edge-hover peek, and zero clutter.
- **Floating Search Pill & Controls**: Hover near top-center to reveal with smooth cascading in/out animations. Hover shows the pill; click focuses with centered input, live suggestions with `×` remove, and zero hover popups.
- **Full Theme Color Engine**: Pick any theme color (or preset) to dynamically recolor the entire browser background, sidebar, menus, Settings, Store, and accents live.
- **First-Time Welcome Setup (`sequoia://welcome`)**: 3-step onboarding for new users to configure Theme Color, Sidebar side, Search Engine, Clock format, and built-in extensions.
- **Sequoia Volume Booster**: Studio-quality audio boost up to 600% with soft-knee `DynamicsCompressorNode` peak limiter so audio stays clear without clipping (`extensions/sequoia-volume-booster`, also works as a standalone MV3 extension).
- **Sequoia Dark Mode**: Smart color-preserving dark mode engine (`extensions/sequoia-dark`) with Dark Reader-style CSS rule rewriting, cool slate-dark map canvas support (Google Maps & others), per-site pause, and brightness/contrast controls. Also works as a standalone Manifest V3 extension in Chrome/Edge/Brave.
- **Anti-Aliased Native Windows 11 Shell**: Transparent DWM overlay chrome, Apple-style generous rounded corners when unmaximized (square when maximized), zero top black bar, draggable empty areas with `grab`/`grabbing` cursors, and outer-edge resize pointer cursors (`nwse`/`nesw`/`ew`/`ns-resize`).
- **Built-in Ad & Tracker Blocker**: WebView2 network-level request blocking with per-tab counter, site allowlist, custom block rules, and DRM-friendly domain protection.
- **Extensions & Store (`sequoia://extensions`)**: Built-in toggles, Store & Installed tabs, and unpacked Chrome/Edge MV3 extension loader.
- **Local Storage**: All data stays local at `%APPDATA%\Sequoia\data.json` (downloads go to `Downloads\Sequoia`).

## Run
```powershell
cargo run
```

## Release Build
```powershell
cargo build --release
```

## Tests
```powershell
cargo test
```

## Keyboard Shortcuts
| Shortcut | Action |
|---|---|
| `Ctrl + \` | Show / hide sidebar |
| `Ctrl + L` | Show & focus search bar |
| `Ctrl + T` / `Ctrl + W` | New / Close tab |
| `Ctrl + R` / `F5` | Reload page |
| `Ctrl + D` | Toggle bookmark |
| `Ctrl + B` / `Ctrl + H` | Open Bookmarks / History |
| `Ctrl + Shift + A` | Open uBlock Shield |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Cycle tabs |
| `Ctrl + 1..9` | Jump to tab |
| `Alt + Left` / `Alt + Right` | Back / Forward |
| `Esc` | Close modal / hide search bar |
