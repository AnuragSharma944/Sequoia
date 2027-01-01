# Sequoia

A fast, minimalist dark-mode desktop web browser built in **Rust** using [`wry`](https://github.com/tauri-apps/wry) + [`tao`](https://github.com/tauri-apps/tao) (Microsoft WebView2 on Windows 11).

## Features (v0.2.0)
- **Zen-style Collapsible Sidebar**: Resizable (`180–420px`), dockable left or right, auto edge-hover peek, and zero clutter.
- **Floating Search Pill & Controls**: Hover near top-center to reveal with smooth cascading in/out animations. Hover shows the pill; click focuses with centered input, live suggestions with `×` remove, and zero hover popups.
- **Anti-Aliased Native Windows 11 Shell**: Transparent DWM overlay chrome, native rounded corners when unmaximized (square when maximized), zero top black bar, draggable empty areas, and edge/corner resizing.
- **Centered Settings Modal**: Draggable centered modal containing General, Home Page customization (wallpaper, clock, shortcuts), uBlock Shield, Extensions & YouTube Downloader, Bookmarks, and History.
- **Dynamic Accent Color**: Automatically extracts accent color from your wallpaper, pick a custom color, or turn it off (applied inside Settings & Extensions Store).
- **Sequoia Dark Mode**: Smart color-preserving dark mode engine (`extensions/sequoia-dark`) with cool slate-dark map canvas support (Google Maps & others), per-site pause, and brightness/contrast controls. Also works as a standalone Manifest V3 extension in Chrome/Edge/Brave.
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
