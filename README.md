<div align="center">

<br/>

<img src=".github/assets/sequoia-icon.png" alt="Sequoia" width="96" height="96" />

# Sequoia

### Built for speed. Designed to disappear.

A fast, minimalist desktop browser built in **Rust** for Windows.<br/>
Collapsible sidebar, floating search pill, built-in ad shield, and zero clutter.<br/>
<sub><em>Crafted to stay out of your way so the web takes center stage.</em></sub>

<br/>

<a href="https://github.com/AnuragSharma944/Sequoia/releases/latest">
  <img src=".github/assets/download-windows.svg" alt="Download for Windows" height="44" />
</a>

<br/><br/>

<sub>
  <a href="https://sequoia-website-seven.vercel.app">Website</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/AnuragSharma944/Sequoia/releases/latest">Latest Release</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#features">Features</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#protection">Protection</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#shortcuts">Shortcuts</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#specifications">Specifications</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://sequoia-website-seven.vercel.app/privacy">Privacy</a>
</sub>

<br/><br/>

<img src=".github/assets/hero-wallpaper.jpg" alt="Sequoia New Tab Aesthetic" width="100%" />

<br/>

<sub>
  Windows 10 / 11 (x64) &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/AnuragSharma944/Sequoia/releases/latest">
    <img src="https://img.shields.io/github/v/release/AnuragSharma944/Sequoia?label=&color=0a84ff&labelColor=0a1728&style=flat-square" alt="Release" align="center" />
  </a> &nbsp;&nbsp;·&nbsp;&nbsp;
  ~37 MB idle RAM &nbsp;&nbsp;·&nbsp;&nbsp;
  Zero telemetry
</sub>

</div>

<br/>
<p align="center"><img src=".github/assets/divider.svg" alt="" width="100%" /></p>
<br/>

<div align="center">

## Designed to disappear.

Auto-hiding chrome, a resizable left/right sidebar, and a floating rounded search pill.<br/>
Every animation answers your cursor — nothing steals focus from the page.

</div>

<br/>

<a id="features"></a>

### Collapsible Focus Sidebar

Keep your tabs calm and vertical. Resize freely between `180–420px`, dock to the **left or right**, reorder tabs with drag-and-drop, or collapse it completely with edge-hover peek.

### Floating Search Pill & Smart Suggestions

Hover near the top center to reveal separate circular navigation controls and the centered address pill. Local history is aggregated by website frequency so typing `you` puts **`youtube.com`** right at the top in `0 ms` — ahead of individual page links. Optionally pin the top bar permanently when you want chrome always visible.

### Themes, Custom Wallpaper & Color-Safe Dark Mode

Pick from **Obsidian**, **Sapphire**, **Pine**, **Plum**, **Rose**, **Amber**, or **Ocean** — Sequoia dynamically tints its surfaces, controls, and default wallpaper to match. Or drop in any custom photo for your New Tab, and toggle **Dark Mode on Websites** (including maps) with tunable brightness and contrast.

### Fullscreen Hover Exit

During fullscreen YouTube videos, movies, or embedded players, move your cursor to the top center to reveal a clean native floating **`×`** Exit button — no hunting for keyboard shortcuts.

<br/>
<p align="center"><img src=".github/assets/divider.svg" alt="" width="100%" /></p>
<br/>

<a id="protection"></a>

<div align="center">

## Private by architecture.

Your history, bookmarks, downloads, and settings stay strictly on your PC.

</div>

<br/>

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>Sequoia Shield</strong><br/><br/>
      Built-in ad and tracker blocking powered by Rust rules and live community blocklists, with strict popunder/redirect trap protection, per-site allowlisting, media ad stripping, and DRM-friendly playback for Netflix, Udemy, and Prime Video.
    </td>
    <td width="50%" valign="top">
      <strong>Downloads Hub &amp; Universal Downloader</strong><br/><br/>
      Native Windows Save As dialog for file downloads, an Apple-style floating Downloads popover, and a dedicated Downloads page (<code>Ctrl+J</code>) with live progress, speed, and ETA. Right-click any video, audio stream, or carousel image to save it at peak quality.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <strong>Sequoia Store &amp; Extensions</strong><br/><br/>
      One-click installs for <strong>uBlock Origin Lite</strong>, <strong>Proton Pass</strong>, <strong>Bitwarden</strong>, <strong>Sequoia Dark</strong>, and <strong>Volume Booster</strong> — plus unpacked Chromium extension loading and standalone MV3 folders.
    </td>
    <td width="50%" valign="top">
      <strong>One-Click Migration &amp; Auto-Updates</strong><br/><br/>
      Bring bookmarks and history over from Chrome, Brave, Firefox, Zen, Edge, or Arc. Built-in update checker monitors official GitHub Releases and notifies you quietly inside Settings.
    </td>
  </tr>
</table>

<br/>
<p align="center"><img src=".github/assets/divider.svg" alt="" width="100%" /></p>
<br/>

## Getting Started

1. Download **`Sequoia-Setup-v0.4.0.exe`** (or the portable **`Sequoia-v0.4.0-windows-x64.zip`**) from [Releases](https://github.com/AnuragSharma944/Sequoia/releases/latest).
2. Run the installer — creates Start Menu & Desktop shortcuts with no admin required.
3. Complete the quick first-run setup to choose your theme, sidebar side, search engine, and clock format.

> <sub>Requires Microsoft Edge WebView2 Runtime (pre-installed on Windows 11). If Windows SmartScreen warns on an unsigned build, click **More info → Run anyway**.</sub>

<br/>

<a id="shortcuts"></a>

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + \` | Show / hide sidebar |
| `Ctrl + L` | Show & focus search pill |
| `Ctrl + T` / `Ctrl + W` | New tab / Close tab |
| `Ctrl + R` / `F5` | Reload page |
| `Ctrl + D` | Toggle bookmark |
| `Ctrl + B` / `Ctrl + H` | Open Bookmarks / History |
| `Ctrl + J` | Open Downloads page |
| `Ctrl + Shift + A` | Open Sequoia Shield |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Cycle tabs |
| `Ctrl + 1..9` | Jump to tab |
| `Alt + Left` / `Alt + Right` | Back / Forward |
| `Esc` | Close modal / exit fullscreen |

<br/>
<p align="center"><img src=".github/assets/divider.svg" alt="" width="100%" /></p>
<br/>

<a id="specifications"></a>

## Specifications

| | |
| :--- | :--- |
| **Runtime** | Rust (Edition 2024) · [`wry`](https://github.com/tauri-apps/wry) `0.58` · [`tao`](https://github.com/tauri-apps/tao) `0.38` · WebView2 |
| **Release Profile** | `opt-level = 3` · Full LTO · Single codegen unit · Stripped binary |
| **Protection** | Sequoia Shield · Live blocklists · Redirect & popup trap blocker |
| **Security** | Origin-locked IPC · Sanitized extension slugs · Trusted updater URL allowlist |
| **Extensions** | Sequoia Store · CRX2/CRX3 unpacker · Built-in Dark Mode & Volume Booster |
| **Local Storage** | `%APPDATA%\Sequoia\` · Downloads default to `Downloads\Sequoia` |
| **Build from Source** | `cargo run` · `cargo test` · `cargo build --release` |
| **Platform** | Windows 10 / 11 (x64) |

<br/>

<div align="center">

<p><img src=".github/assets/divider.svg" alt="" width="100%" /></p>

<sub>
  <a href="https://sequoia-website-seven.vercel.app">Website</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/AnuragSharma944/Sequoia/releases/latest">Releases</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://sequoia-website-seven.vercel.app/privacy">Privacy Policy</a> &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/AnuragSharma944/Sequoia/issues">Issues</a>
</sub>

<br/><br/>

<sub>
  Built with zero telemetry and local-first privacy.<br/>
  Made by <a href="https://github.com/AnuragSharma944">Anurag Sharma</a>.
</sub>

<br/>

</div>
