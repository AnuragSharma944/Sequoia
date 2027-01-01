#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod browser;
mod darkmode;
mod downloader;
mod importer;
mod storage;
mod suggest;
mod ui;
mod volume;

use adblock::{AdBlockSnapshot, AdBlocker, UBLOCK_COSMETIC_SCRIPT, extract_host};
use browser::{EXTENSIONS_URL, NEWTAB_URL, WELCOME_URL, SidePanel, TabMeta, display_url, is_extensions_url, is_newtab_url, is_welcome_url, normalize_input};
use darkmode::DarkModeConfig;
use volume::VolumeBoosterConfig;
use downloader::{DownloadMode, Downloader, DownloaderSnapshot};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use storage::{Bookmark, HistoryEntry, HomeConfig, Storage, decode_base64};
use suggest::Suggestion;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Fullscreen, Icon, ResizeDirection, Theme as TaoTheme, Window, WindowBuilder};
use wry::dpi::{LogicalPosition, LogicalSize as WryLogicalSize, Position, Size};
use wry::http::{HeaderValue, Response, StatusCode};
#[cfg(target_os = "windows")]
use wry::WebViewBuilderExtWindows;
use wry::{PageLoadEvent, Rect, Theme, WebContext, WebView, WebViewBuilder};

const SIDEBAR_MIN_W: f64 = 180.0;
const SIDEBAR_MAX_W: f64 = 420.0;

// Centered Settings Modal (includes 32px transparent shadow padding on each side — zero clipping!)
const MODAL_PAD: f64 = 32.0;
const MODAL_MAX_W: f64 = 880.0 + MODAL_PAD * 2.0;
const MODAL_MAX_H: f64 = 590.0 + MODAL_PAD * 2.0;

// Single rounded Windows Controls Pill (`⋯ — □ ×`) + generous transparent shadow padding
const WINCTL_PILL_W: f64 = 152.0;
const WINCTL_PILL_H: f64 = 36.0;
const WINCTL_WIN_W: f64 = WINCTL_PILL_W + 40.0; // 192.0 (20px side pad)
const WINCTL_WIN_H: f64 = WINCTL_PILL_H + 38.0; // 74.0 (10px top + 28px bottom pad)

// Options dropdown menu + generous transparent shadow padding
const MENU_WIN_W: f64 = 294.0;
const MENU_WIN_H: f64 = 422.0;

// Floating Topbar cluster (includes 24px side pad & 10px top / 28px bottom shadow pad)
const TOPBAR_H: f64 = 44.0;
const TOPBAR_PAD_X: f64 = 24.0;
const TOPBAR_COMPACT_H: f64 = 82.0;
const TOPBAR_REC_ROW_H: f64 = 40.0;
const TOPBAR_MAX_DROPDOWN_H: f64 = 332.0;

const WALLPAPER_JPG: &[u8] = include_bytes!("../assets/wallpaper.jpg");
const SEQUOIA_ICON_RGBA: &[u8] = include_bytes!("../assets/sequoia_64.rgba");

#[derive(Clone)]
struct MediaAssets {
    wp_version: u64,
    wp_bytes: Arc<Vec<u8>>,
    wp_mime: &'static str,
    has_custom_wp: bool,
}

impl MediaAssets {
    fn from_storage(storage: &Storage) -> Self {
        if let Some((bytes, mime)) = storage.custom_wallpaper_bytes() {
            Self {
                wp_version: 1,
                wp_bytes: Arc::new(bytes),
                wp_mime: mime,
                has_custom_wp: true,
            }
        } else {
            Self {
                wp_version: 0,
                wp_bytes: Arc::new(WALLPAPER_JPG.to_vec()),
                wp_mime: "image/jpeg",
                has_custom_wp: false,
            }
        }
    }
}

#[derive(Debug, Default, Deserialize)]
struct HomeConfigPatch {
    show_clock: Option<bool>,
    clock_24h: Option<bool>,
    show_seconds: Option<bool>,
    show_date: Option<bool>,
    clock_size: Option<u32>,
    clock_pill: Option<bool>,
    clock_pill_alpha: Option<u32>,
    clock_weight: Option<u32>,
    clock_color: Option<String>,
    greeting: Option<String>,
    show_shortcuts: Option<bool>,
    wallpaper_dim: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum SidebarMsg {
    Ready,
    WindowDrag,
    WindowToggleMaximize,
    ResizeWindow { dir: String },
    ToggleSidebar,
    SidebarResize { width: f64 },
    SidebarResizeEnd,
    ClearOtherTabs,
    ShowTopbarFocus,
    NewTab,
    CloseTab { id: u64 },
    CloseActiveTab,
    SwitchTab { id: u64 },
    SwitchTabIndex { index: usize },
    CycleTab { forward: bool },
    GoBack,
    GoForward,
    Reload,
    ToggleBookmark,
    TogglePanel { panel: SidePanel },
    ClosePanel,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum TopbarMsg {
    Ready,
    HideTopbar,
    TopbarFocus { focused: bool },
    QuerySuggestions { query: String },
    DismissSuggestion { kind: String, value: String },
    CloseSuggestions,
    Navigate { input: String },
    GoBack,
    GoForward,
    Reload,
    Stop,
    ToggleBookmark,
    TogglePanel { panel: SidePanel },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum WinctlMsg {
    Ready,
    ToggleMenu,
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MenuMsg {
    Close,
    Action { name: String },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum PanelMsg {
    Ready,
    ClosePanel,
    DragPanel,
    SwitchPanel { panel: SidePanel },
    OpenUrl { url: String, new_tab: bool },
    ToggleBookmark,
    RemoveBookmark { id: u64 },
    RemoveHistory { url: String },
    ClearHistory,
    SetAdblockEnabled { enabled: bool },
    AddCustomBlock { domain: String },
    RemoveCustomBlock { domain: String },
    ToggleAllowlist { domain: String },
    RemoveAllowlist { domain: String },
    SetSearchEngine { engine: String },
    SetDarkModeSites { enabled: bool },
    SetDarkModeTuning { brightness: u32, contrast: u32 },
    ToggleDarkModeHost { domain: String },
    SetVolumeBooster { enabled: bool, boost: u32, limiter: bool },
    SetThemeColor { color: String },
    OpenWelcomePage,
    ImportBrowserData { browser_id: String, bookmarks: bool, history: bool },
    ImportBookmarksHtml,
    SetSidebarSide { side: String },
    SetAccentMode { mode: String },
    SetAccentColor { color: String },
    SetWallpaperAccent { color: String },
    SetPinChrome { enabled: bool },
    SetReducedMotion { enabled: bool },
    SetCustomWallpaper { ext: String, data_b64: String },
    ResetWallpaper,
    UpdateHomeConfig { patch: HomeConfigPatch },
    AddHomeShortcut { title: String, url: String, color: String },
    RemoveHomeShortcut { url: String },
    ResetHomeShortcuts,
    InstallDlTools,
    DownloadMedia { url: String, mode: DownloadMode },
    OpenDownloadsDir,
    PickDownloadDir,
    ResetDownloadDir,
    OpenExtensionsDir,
    OpenExtensionsPage,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ContentMsg {
    NewTab,
    CloseActiveTab,
    FocusAddress,
    ToggleSidebar,
    Reload,
    GoBack,
    GoForward,
    ToggleBookmark,
    TogglePanel { panel: SidePanel },
    RemoveHomeShortcut { url: String },
    SetAdblockEnabled { enabled: bool },
    SetDarkModeSites { enabled: bool },
    SetVolumeBooster { enabled: bool, boost: u32, limiter: bool },
    SetThemeColor { color: String },
    SetSidebarSide { side: String },
    SetSearchEngine { engine: String },
    SetClock24h { enabled: bool },
    CompleteOnboarding,
    InstallDlTools,
    DownloadMedia { url: String, mode: DownloadMode },
    OpenDownloadsDir,
    PickDownloadDir,
    ResetDownloadDir,
    OpenExtensionsDir,
    RefreshExtensions,
    OpenUrlNewTab { url: String },
    ResizeWindow { dir: String },
    CycleTab { forward: bool },
    SwitchTabIndex { index: usize },
    ClosePanel,
}

#[derive(Debug, Clone, Serialize)]
struct ExtensionMeta {
    folder: String,
    name: String,
    version: String,
    description: String,
}

#[derive(Debug, Serialize)]
struct ExtPagePayload {
    adblock: AdBlockSnapshot,
    downloader: DownloaderSnapshot,
    dark_mode_sites: bool,
    volume_boost_enabled: bool,
    volume_boost_pct: u32,
    volume_boost_limiter: bool,
    theme_color: String,
    accent_mode: String,
    accent_color: String,
    wallpaper_accent_color: String,
    extensions_dir: String,
    extensions: Vec<ExtensionMeta>,
    store_catalog: Vec<serde_json::Value>,
}

#[derive(Debug)]
enum UserEvent {
    Sidebar(SidebarMsg),
    Topbar(TopbarMsg),
    Winctl(WinctlMsg),
    Menu(MenuMsg),
    Panel(PanelMsg),
    Content(ContentMsg),
    NewWindow(String),
    TitleChanged(u64, String),
    PageLoadStarted(u64, String),
    PageLoadFinished(u64, String),
    HistoryChanged(u64),
    BlockedHit(u64),
    FullScreenChanged(bool),
    SuggestionsReady { req_id: u64, web_terms: Vec<String> },
    DownloadDirPicked(String),
    ImportHtmlPicked(String),
    DownloaderUpdate,
}

#[derive(Debug, Serialize)]
struct ChromeSyncPayload {
    tabs: Vec<TabMeta>,
    active_tab_id: u64,
    adblock_enabled: bool,
    total_blocked: u64,
    open_panel: Option<SidePanel>,
    reduced_motion: bool,
    sidebar_collapsed: bool,
    sidebar_side: String,
    theme_color: String,
}

#[derive(Debug, Serialize)]
struct PanelSyncPayload {
    panel: SidePanel,
    active_url: String,
    active_bookmarked: bool,
    bookmarks: Vec<Bookmark>,
    history: Vec<HistoryEntry>,
    adblock: AdBlockSnapshot,
    downloader: DownloaderSnapshot,
    extensions_dir: String,
    loaded_extensions: Vec<String>,
    search_engine: String,
    dark_mode_sites: bool,
    dark_mode_disabled_hosts: Vec<String>,
    dark_mode_brightness: u32,
    dark_mode_contrast: u32,
    volume_boost_enabled: bool,
    volume_boost_pct: u32,
    volume_boost_limiter: bool,
    theme_color: String,
    sidebar_side: String,
    accent_mode: String,
    accent_color: String,
    wallpaper_accent_color: String,
    pin_chrome: bool,
    reduced_motion: bool,
    home_config: HomeConfig,
    has_custom_wallpaper: bool,
    wallpaper_version: u64,
    detected_browsers: Vec<importer::DetectedBrowser>,
    import_status: String,
    storage_path: String,
}

struct Tab {
    id: u64,
    webview: WebView,
    title: String,
    url: String,
    is_loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
}

#[derive(Clone)]
struct SharedNewtabData {
    home_config: HomeConfig,
    reduced_motion: bool,
    has_custom_wp: bool,
    theme_tint_hex: String,
    monochrome_tint: bool,
}

#[derive(Clone, Copy)]
struct SpringChan {
    pos: f64,
    vel: f64,
}

impl SpringChan {
    fn new(pos: f64) -> Self { Self { pos, vel: 0.0 } }

    fn step(&mut self, target: f64, dt: f64, stiffness: f64, damping: f64) -> bool {
        let disp = self.pos - target;
        if disp.abs() > 0.002 || self.vel.abs() > 0.006 {
            let accel = -stiffness * disp - damping * self.vel;
            self.vel += accel * dt;
            self.pos += self.vel * dt;
            if target == 0.0 && self.pos < 0.0 {
                self.pos = 0.0; self.vel = 0.0;
            }
            true
        } else {
            self.pos = target; self.vel = 0.0;
            false
        }
    }

    fn moving(&self, target: f64) -> bool {
        (self.pos - target).abs() > 0.002 || self.vel.abs() > 0.006
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        position: Position::Logical(LogicalPosition::new(x, y)),
        size: Size::Logical(WryLogicalSize::new(w.max(0.0), h.max(0.0))),
    }
}

fn window_logical_size(window: &Window) -> (f64, f64) {
    let scale = window.scale_factor();
    let phys = window.inner_size();
    let logical = phys.to_logical::<f64>(scale);
    (logical.width.max(480.0), logical.height.max(320.0))
}

fn place_overlay(main_win: &Window, overlay: &Window, lx: f64, ly: f64, lw: f64, lh: f64) {
    let scale = main_win.scale_factor();
    if let Ok(origin) = main_win.inner_position() {
        let px = origin.x + (lx * scale).round() as i32;
        let py = origin.y + (ly * scale).round() as i32;
        overlay.set_outer_position(PhysicalPosition::new(px, py));
    }
    overlay.set_inner_size(LogicalSize::new(lw.max(10.0), lh.max(10.0)));
}

fn normalized_sidebar_side(side: &str) -> &'static str {
    if side.eq_ignore_ascii_case("right") { "right" } else { "left" }
}

fn content_bounds(w: f64, storage: &Storage) -> (f64, f64, f64, bool) {
    let sb_w = storage.data.sidebar_width.clamp(SIDEBAR_MIN_W, SIDEBAR_MAX_W);
    let is_right = normalized_sidebar_side(&storage.data.sidebar_side) == "right";
    let docked_sb_w = if storage.data.sidebar_collapsed { 0.0 } else { sb_w };
    let content_x = if is_right { 0.0 } else { docked_sb_w };
    let content_w = (w - docked_sb_w).max(0.0);
    (content_x, content_w, sb_w, is_right)
}

fn topbar_geometry(w: f64, storage: &Storage) -> (f64, f64) {
    let (content_x, content_w, _, is_right) = content_bounds(w, storage);
    let content_right = content_x + content_w;
    let docked_sb_w = w - content_w;
    let avail = if is_right {
        (content_w - 40.0).min(w - WINCTL_PILL_W - 56.0)
    } else {
        w - docked_sb_w - WINCTL_PILL_W - 56.0
    };
    let bar_w = avail.clamp(420.0, 760.0);
    let max_right = (w - WINCTL_PILL_W - 22.0).min(content_right - 12.0);
    let ideal_x = content_x + (content_w - bar_w) / 2.0;
    let bar_x = ideal_x
        .max(content_x + 12.0)
        .min((max_right - bar_w).max(content_x + 8.0));
    (bar_x, bar_w)
}

fn dropdown_height_for(count: usize) -> f64 {
    if count == 0 {
        0.0
    } else {
        (16.0 + count as f64 * TOPBAR_REC_ROW_H).min(TOPBAR_MAX_DROPDOWN_H)
    }
}

fn create_overlay_window(event_loop: &EventLoop<UserEvent>, owner: &Window, w: f64, h: f64) -> Window {
    let mut builder = WindowBuilder::new()
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_visible(false)
        .with_focused(false)
        .with_inner_size(LogicalSize::new(w, h));

    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
        builder = builder
            .with_owner_window(owner.hwnd())
            .with_skip_taskbar(true)
            .with_undecorated_shadow(false);
    }

    builder.build(event_loop).expect("Failed to create overlay window")
}

fn list_unpacked_extensions(dir: &Path) -> Vec<ExtensionMeta> {
    let mut items = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let manifest_path = p.join("manifest.json");
            if p.is_dir() && manifest_path.exists() {
                let folder = p.file_name().and_then(|n| n.to_str()).unwrap_or("extension").to_string();
                let mut name = folder.clone();
                let mut version = "1.0".to_string();
                let mut description = String::new();
                if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                        if let Some(n) = val.get("name").and_then(|v| v.as_str()) {
                            if !n.starts_with("__MSG_") { name = n.to_string(); }
                        }
                        if let Some(v) = val.get("version").and_then(|v| v.as_str()) {
                            version = v.to_string();
                        }
                        if let Some(d) = val.get("description").and_then(|v| v.as_str()) {
                            if !d.starts_with("__MSG_") { description = d.to_string(); }
                        }
                    }
                }
                items.push(ExtensionMeta { folder, name, version, description });
            }
        }
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

fn build_ext_page_json(
    adblock: &AdBlocker,
    downloader: &Downloader,
    dark_mode_sites: bool,
    volume_boost_enabled: bool,
    volume_boost_pct: u32,
    volume_boost_limiter: bool,
    theme_color: &str,
    accent_mode: &str,
    accent_color: &str,
    wallpaper_accent_color: &str,
    extensions_dir: &Path,
    cached_extensions: &[ExtensionMeta],
) -> String {
    let store_catalog = extensions_dir
        .parent()
        .map(|d| d.join("store_catalog.json"))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str::<Vec<serde_json::Value>>(&raw).ok())
        .unwrap_or_default();
    let payload = ExtPagePayload {
        adblock: adblock.snapshot(0, ""),
        downloader: downloader.snapshot(),
        dark_mode_sites,
        volume_boost_enabled,
        volume_boost_pct,
        volume_boost_limiter,
        theme_color: theme_color.to_string(),
        accent_mode: accent_mode.to_string(),
        accent_color: accent_color.to_string(),
        wallpaper_accent_color: wallpaper_accent_color.to_string(),
        extensions_dir: extensions_dir.display().to_string(),
        extensions: cached_extensions.to_vec(),
        store_catalog,
    };
    serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string())
}

fn volume_config_from_storage(storage: &Storage) -> VolumeBoosterConfig {
    VolumeBoosterConfig {
        enabled: storage.data.volume_boost_enabled,
        boost: storage.data.volume_boost_pct.clamp(100, 600),
        limiter: storage.data.volume_boost_limiter,
    }
}

fn apply_volume_booster_to_all_tabs(tabs: &HashMap<u64, Tab>, storage: &Storage) {
    let script = volume_config_from_storage(storage).build_apply_script();
    for tab in tabs.values() {
        let _ = tab.webview.evaluate_script(&script);
    }
}

fn build_welcome_json(storage: &Storage) -> String {
    serde_json::json!({
        "theme_color": storage.data.theme_color,
        "sidebar_side": normalized_sidebar_side(&storage.data.sidebar_side),
        "search_engine": storage.data.search_engine,
        "clock_24h": storage.data.home_config.clock_24h,
        "adblock_enabled": storage.data.adblock_enabled,
        "dark_mode_sites": storage.data.dark_mode_sites,
        "volume_boost_enabled": storage.data.volume_boost_enabled,
    }).to_string()
}

fn dark_config_from_storage(storage: &Storage) -> DarkModeConfig {
    DarkModeConfig {
        enabled: storage.data.dark_mode_sites,
        disabled_hosts: storage.data.dark_mode_disabled_hosts.clone(),
        brightness: storage.data.dark_mode_brightness.clamp(70, 115),
        contrast: storage.data.dark_mode_contrast.clamp(85, 125),
    }
}

fn apply_dark_mode_to_all_tabs(tabs: &HashMap<u64, Tab>, storage: &Storage) {
    let script = dark_config_from_storage(storage).build_apply_script();
    for tab in tabs.values() {
        let _ = tab.webview.evaluate_script(&script);
    }
}

fn sync_open_ext_pages(
    tabs: &HashMap<u64, Tab>,
    adblock: &AdBlocker,
    downloader: &Downloader,
    storage: &Storage,
    extensions_dir: &Path,
    cached_extensions: &[ExtensionMeta],
) {
    let json = build_ext_page_json(
        adblock,
        downloader,
        storage.data.dark_mode_sites,
        storage.data.volume_boost_enabled,
        storage.data.volume_boost_pct,
        storage.data.volume_boost_limiter,
        &storage.data.theme_color,
        &storage.data.accent_mode,
        &storage.data.accent_color,
        &storage.data.wallpaper_accent_color,
        extensions_dir,
        cached_extensions,
    );
    let script = format!("window.__EXT_PAGE_SYNC__ && window.__EXT_PAGE_SYNC__({json});");
    for tab in tabs.values() {
        if is_extensions_url(&tab.url) {
            let _ = tab.webview.evaluate_script(&script);
        }
    }
}

fn build_tab_metas(tabs: &HashMap<u64, Tab>, tab_order: &[u64], storage: &Storage, adblock: &AdBlocker) -> Vec<TabMeta> {
    tab_order
        .iter()
        .filter_map(|id| tabs.get(id))
        .map(|t| TabMeta {
            id: t.id,
            title: if t.title.is_empty() { "New Tab".to_string() } else { t.title.clone() },
            url: t.url.clone(),
            is_secure: t.url.starts_with("https://"),
            display_url: display_url(&t.url),
            is_loading: t.is_loading,
            is_bookmarked: storage.is_bookmarked(&t.url),
            can_go_back: t.can_go_back,
            can_go_forward: t.can_go_forward,
            blocked_count: adblock.tab_blocked_count(t.id),
            host: if is_newtab_url(&t.url) { String::new() } else { extract_host(&t.url).unwrap_or_default() },
        })
        .collect()
}

fn sync_chrome_views(
    sidebar: &WebView,
    topbar: &WebView,
    menu: &WebView,
    tabs: &HashMap<u64, Tab>,
    tab_order: &[u64],
    active_id: u64,
    storage: &Storage,
    adblock: &AdBlocker,
    open_panel: Option<SidePanel>,
) {
    let side = normalized_sidebar_side(&storage.data.sidebar_side);
    let payload = ChromeSyncPayload {
        tabs: build_tab_metas(tabs, tab_order, storage, adblock),
        active_tab_id: active_id,
        adblock_enabled: adblock.is_enabled(),
        total_blocked: adblock.total_blocked(),
        open_panel,
        reduced_motion: storage.data.reduced_motion,
        sidebar_collapsed: storage.data.sidebar_collapsed,
        sidebar_side: side.to_string(),
        theme_color: storage.data.theme_color.clone(),
    };
    if let Ok(json) = serde_json::to_string(&payload) {
        let _ = sidebar.evaluate_script(&format!("window.__SIDEBAR_SYNC__ && window.__SIDEBAR_SYNC__({json});"));
        let _ = topbar.evaluate_script(&format!("window.__TOPBAR_SYNC__ && window.__TOPBAR_SYNC__({json});"));
    }
    let blocked_count = adblock.tab_blocked_count(active_id);
    let collapsed = storage.data.sidebar_collapsed;
    let pin_chrome = storage.data.pin_chrome;
    let theme_color = storage.data.theme_color.replace('\'', "");
    let _ = menu.evaluate_script(&format!(
        "window.__MENU_SYNC__ && window.__MENU_SYNC__({{blocked_count:{blocked_count},sidebar_collapsed:{collapsed},sidebar_side:'{side}',theme_color:'{theme_color}',pin_chrome:{pin_chrome}}});"
    ));
}

fn effective_wallpaper_tint(storage: &Storage) -> (String, bool) {
    if !storage.data.theme_color.is_empty() {
        return (storage.data.theme_color.clone(), false);
    }
    match storage.data.accent_mode.as_str() {
        "custom" => (storage.data.accent_color.clone(), false),
        "off" => (String::new(), true),
        _ => (String::new(), false),
    }
}

fn sync_open_newtabs(tabs: &HashMap<u64, Tab>, storage: &Storage, wp_version: u64, has_custom_wp: bool) {
    let motion = if storage.data.reduced_motion { "reduced" } else { "full" };
    let cfg_json = serde_json::to_string(&storage.data.home_config).unwrap_or_else(|_| "{}".to_string());
    let (tint_hex, mono) = effective_wallpaper_tint(storage);
    let tint_json = serde_json::to_string(&tint_hex).unwrap_or_else(|_| "\"\"".to_string());
    let script = format!(
        "document.documentElement.dataset.motion='{motion}';\
         window.__HOME_SYNC__ && window.__HOME_SYNC__({cfg_json}, {wp_version}, {has_custom_wp}, {tint_json}, {mono});"
    );
    for tab in tabs.values() {
        if is_newtab_url(&tab.url) {
            let _ = tab.webview.evaluate_script(&script);
        }
    }
}

fn push_suggestions(topbar: &WebView, items: &[Suggestion]) {
    if let Ok(json) = serde_json::to_string(items) {
        let _ = topbar.evaluate_script(&format!(
            "window.__TOPBAR_SUGGESTIONS__ && window.__TOPBAR_SUGGESTIONS__({json});"
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_panel(
    panel_wv: &WebView,
    open_panel: Option<SidePanel>,
    tabs: &HashMap<u64, Tab>,
    active_id: u64,
    storage: &Storage,
    adblock: &AdBlocker,
    downloader: &Downloader,
    extensions_dir: &Path,
    cached_extensions: &[ExtensionMeta],
    media: &MediaAssets,
    detected_browsers: &[importer::DetectedBrowser],
    import_status: &str,
) {
    let Some(panel) = open_panel else { return; };
    let active_url = tabs.get(&active_id).map(|t| t.url.as_str()).unwrap_or("");
    let payload = PanelSyncPayload {
        panel,
        active_url: active_url.to_string(),
        active_bookmarked: storage.is_bookmarked(active_url),
        bookmarks: storage.data.bookmarks.clone(),
        history: storage.data.history.clone(),
        adblock: adblock.snapshot(active_id, active_url),
        downloader: downloader.snapshot(),
        extensions_dir: extensions_dir.display().to_string(),
        loaded_extensions: cached_extensions.iter().map(|e| e.name.clone()).collect(),
        search_engine: storage.data.search_engine.clone(),
        dark_mode_sites: storage.data.dark_mode_sites,
        dark_mode_disabled_hosts: storage.data.dark_mode_disabled_hosts.clone(),
        dark_mode_brightness: storage.data.dark_mode_brightness,
        dark_mode_contrast: storage.data.dark_mode_contrast,
        volume_boost_enabled: storage.data.volume_boost_enabled,
        volume_boost_pct: storage.data.volume_boost_pct,
        volume_boost_limiter: storage.data.volume_boost_limiter,
        theme_color: storage.data.theme_color.clone(),
        sidebar_side: normalized_sidebar_side(&storage.data.sidebar_side).to_string(),
        accent_mode: storage.data.accent_mode.clone(),
        accent_color: storage.data.accent_color.clone(),
        wallpaper_accent_color: storage.data.wallpaper_accent_color.clone(),
        pin_chrome: storage.data.pin_chrome,
        reduced_motion: storage.data.reduced_motion,
        home_config: storage.data.home_config.clone(),
        has_custom_wallpaper: media.has_custom_wp,
        wallpaper_version: media.wp_version,
        detected_browsers: detected_browsers.to_vec(),
        import_status: import_status.to_string(),
        storage_path: storage.file_path().display().to_string(),
    };
    if let Ok(json) = serde_json::to_string(&payload) {
        let _ = panel_wv.evaluate_script(&format!("window.__PANEL_SYNC__ && window.__PANEL_SYNC__({json});"));
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_all(
    window: &Window,
    sidebar: &WebView,
    topbar_win: &Window,
    winctl_win: &Window,
    winctl_wv: &WebView,
    menu_win: &Window,
    panel_win: &Window,
    tabs: &HashMap<u64, Tab>,
    active_id: u64,
    open_panel: Option<SidePanel>,
    panel_offset: Option<(f64, f64)>,
    storage: &Storage,
    sidebar_pos: f64,
    topbar_shown: bool,
    dropdown_h: f64,
    winctl_shown: bool,
    menu_open: bool,
    fullscreen: bool,
) {
    let (w, h) = window_logical_size(window);

    if fullscreen || window.is_minimized() {
        let _ = sidebar.set_visible(false);
        topbar_win.set_visible(false);
        winctl_win.set_visible(false);
        menu_win.set_visible(false);
        panel_win.set_visible(false);
        for (&id, tab) in tabs {
            if id == active_id {
                let _ = tab.webview.set_bounds(rect(0.0, 0.0, w, h));
                let _ = tab.webview.set_visible(true);
            } else {
                let _ = tab.webview.set_visible(false);
            }
        }
        return;
    }

    let (content_x, content_w, sb_w, is_right) = content_bounds(w, storage);
    for (&id, tab) in tabs {
        if id == active_id {
            let _ = tab.webview.set_bounds(rect(content_x, 0.0, content_w, h));
            let _ = tab.webview.set_visible(true);
        } else {
            let _ = tab.webview.set_visible(false);
        }
    }

    if sidebar_pos > 0.01 || !storage.data.sidebar_collapsed {
        let sx = if is_right { w - sidebar_pos * sb_w } else { (sidebar_pos - 1.0) * sb_w };
        let _ = sidebar.set_bounds(rect(sx, 0.0, sb_w, h));
        let _ = sidebar.set_visible(true);
        win_webview::bring_to_top(sidebar);
    } else {
        let _ = sidebar.set_visible(false);
    }

    if open_panel.is_some() {
        let mw = MODAL_MAX_W.min((w - 20.0).max(460.0));
        let mh = MODAL_MAX_H.min((h - 48.0).max(340.0));
        let (mx, my) = if let Some((ox, oy)) = panel_offset {
            (ox, oy)
        } else {
            (((w - mw) * 0.5).max(0.0), ((h - mh) * 0.5).max(32.0))
        };
        place_overlay(window, panel_win, mx, my, mw, mh);
        panel_win.set_visible(true);
    } else {
        panel_win.set_visible(false);
    }

    if winctl_shown {
        let wx = (w - WINCTL_WIN_W).max(0.0);
        place_overlay(window, winctl_win, wx, 0.0, WINCTL_WIN_W, WINCTL_WIN_H);
        winctl_win.set_visible(true);
    } else {
        winctl_win.set_visible(false);
    }

    if menu_open {
        let mx = (w - MENU_WIN_W - 2.0).max(0.0);
        let my = 48.0;
        place_overlay(window, menu_win, mx, my, MENU_WIN_W, MENU_WIN_H);
        menu_win.set_visible(true);
    } else {
        menu_win.set_visible(false);
    }

    if topbar_shown {
        let (bar_x, bar_w) = topbar_geometry(w, storage);
        let win_w = bar_w + TOPBAR_PAD_X * 2.0;
        let win_h = TOPBAR_COMPACT_H + dropdown_h.max(0.0);
        place_overlay(window, topbar_win, (bar_x - TOPBAR_PAD_X).max(0.0), 0.0, win_w, win_h);
        topbar_win.set_visible(true);
    } else {
        topbar_win.set_visible(false);
    }

    let is_max = window.is_maximized();
    win_webview::set_window_corners(&window, !is_max && !fullscreen);
    let theme_color = storage.data.theme_color.replace('\'', "");
    static LAST_WINCTL: std::sync::Mutex<(String, bool, bool)> = std::sync::Mutex::new((String::new(), false, false));
    let winctl_sig = (theme_color.clone(), is_max, menu_open);
    let send_winctl = LAST_WINCTL.lock().map(|mut g| {
        if *g == winctl_sig { false } else { *g = winctl_sig; true }
    }).unwrap_or(true);
    if send_winctl {
        let _ = winctl_wv.evaluate_script(&format!(
            "window.__APPLY_THEME__ && window.__APPLY_THEME__('{theme_color}');\
             window.__SET_MAXIMIZED__ && window.__SET_MAXIMIZED__({is_max});\
             window.__SET_MENU_ACTIVE__ && window.__SET_MENU_ACTIVE__({menu_open});"
        ));
    }
    if let Some(active_tab) = tabs.get(&active_id) {
        let sb_open = sidebar_pos > 0.05 && !fullscreen;
        let sb_right = storage.data.sidebar_side == "right";
        let left_outer = !sb_open || sb_right;
        let right_outer = !sb_open || !sb_right;
        let max_or_fs = is_max || fullscreen;
        static LAST_CHROME: std::sync::Mutex<(u64, bool, bool, bool)> = std::sync::Mutex::new((0, false, false, false));
        let chrome_sig = (active_id, left_outer, right_outer, max_or_fs);
        let send_chrome = LAST_CHROME.lock().map(|mut g| {
            if *g == chrome_sig { false } else { *g = chrome_sig; true }
        }).unwrap_or(true);
        if send_chrome {
            let _ = active_tab.webview.evaluate_script(&format!(
                "window.__SQ_CHROME_INFO__ = {{ left: {left_outer}, right: {right_outer}, max: {max_or_fs} }};"
            ));
        }
    }
}

#[cfg(target_os = "windows")]
mod win_webview {
    use crate::UserEvent;
    use crate::adblock::AdBlocker;
    use std::sync::Arc;
    use tao::event_loop::EventLoopProxy;
    use tao::platform::windows::WindowExtWindows;
    use tao::window::Window;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        ICoreWebView2_22,
    };
    use webview2_com::{
        ContainsFullScreenElementChangedEventHandler, HistoryChangedEventHandler,
        WebResourceRequestedEventHandler, take_pwstr,
    };
    use windows::Win32::Foundation::{HWND, POINT};
    use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DwmSetWindowAttribute};
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, ScreenToClient, SetWindowRgn};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetForegroundWindow, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SetWindowPos,
    };
    use windows_core::{BOOL, HSTRING, Interface, PWSTR};
    use wry::{WebView, WebViewExtWindows};

    static LAST_RGN: std::sync::Mutex<(i32, i32, bool)> = std::sync::Mutex::new((0, 0, false));

    /// Apple-style generous rounded corners (~18px logical radius) when unmaximized, crisp square when maximized!
    pub fn set_window_corners(window: &Window, rounded: bool) {
        unsafe {
            let hwnd = HWND(window.hwnd() as *mut _);
            let size = window.inner_size();
            let w = size.width as i32;
            let h = size.height as i32;
            if let Ok(mut last) = LAST_RGN.lock() {
                if *last == (w, h, rounded) {
                    return;
                }
                *last = (w, h, rounded);
            }
            let pref: u32 = if rounded { 2 } else { 1 }; // DWMWCP_ROUND = 2, DWMWCP_DONOTROUND = 1
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &pref as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
            if rounded && w > 20 && h > 20 {
                let dia = (36.0 * window.scale_factor()).round() as i32; // ~18px Apple-like corner radius
                let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, dia, dia);
                let _ = SetWindowRgn(hwnd, Some(rgn), true);
            } else {
                let _ = SetWindowRgn(hwnd, None, true);
            }
        }
    }

    /// Returns true if the physical cursor is actually within `edge_px` of the requested outer window border.
    pub fn cursor_on_window_edge(main_win: &Window, dir: &str) -> bool {
        unsafe {
            let hwnd = HWND(main_win.hwnd() as *mut _);
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt).is_err() {
                return false;
            }
            if !ScreenToClient(hwnd, &mut pt).as_bool() {
                return false;
            }
            let size = main_win.inner_size();
            let scale = main_win.scale_factor();
            let edge = (10.0 * scale).round() as i32;
            let w = size.width as i32;
            let h = size.height as i32;
            let near_w = pt.x <= edge;
            let near_e = pt.x >= w - edge;
            let near_n = pt.y <= edge;
            let near_s = pt.y >= h - edge;
            match dir {
                "NorthWest" => near_n && near_w,
                "NorthEast" => near_n && near_e,
                "SouthWest" => near_s && near_w,
                "SouthEast" => near_s && near_e,
                "West" => near_w,
                "East" => near_e,
                "North" => near_n,
                "South" => near_s,
                _ => false,
            }
        }
    }

    pub fn cursor_in_app(main_win: &Window, overlays: &[&Window]) -> Option<(f64, f64)> {
        unsafe {
            let fg = GetForegroundWindow();
            let main_hwnd = HWND(main_win.hwnd() as *mut _);
            let mut ours = fg == main_hwnd;
            if !ours {
                for ow in overlays {
                    if fg == HWND(ow.hwnd() as *mut _) {
                        ours = true;
                        break;
                    }
                }
            }
            if !ours { return None; }
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt).is_err() { return None; }
            if !ScreenToClient(main_hwnd, &mut pt).as_bool() { return None; }
            let scale = main_win.scale_factor();
            Some((pt.x as f64 / scale, pt.y as f64 / scale))
        }
    }

    pub fn bring_to_top(webview: &WebView) {
        unsafe {
            let mut hwnd = HWND::default();
            if webview.controller().ParentWindow(&mut hwnd).is_ok() && !hwnd.is_invalid() {
                let _ = SetWindowPos(hwnd, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    pub fn install_tab_hooks(webview: &WebView, tab_id: u64, adblock: Arc<AdBlocker>, proxy: EventLoopProxy<UserEvent>) {
        let core = webview.webview();
        let env = webview.environment();
        unsafe {
            let filter = HSTRING::from("*");
            if let Ok(core_22) = core.cast::<ICoreWebView2_22>() {
                let _ = core_22.AddWebResourceRequestedFilterWithRequestSourceKinds(
                    &filter, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
                );
            } else {
                let _ = core.AddWebResourceRequestedFilter(&filter, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
            }
            let ab_clone = adblock.clone();
            let proxy_req = proxy.clone();
            let mut req_token = 0i64;
            let _ = core.add_WebResourceRequested(
                &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()); };
                    let request = args.Request()?;
                    let mut uri_ptr = PWSTR::null();
                    request.Uri(&mut uri_ptr)?;
                    let uri = take_pwstr(uri_ptr);
                    if ab_clone.check_and_record(tab_id, &uri).is_some() {
                        let status = HSTRING::from("Blocked");
                        let headers = HSTRING::from("Content-Type: text/plain");
                        if let Ok(response) = env.CreateWebResourceResponse(None, 403, &status, &headers) {
                            let _ = args.SetResponse(&response);
                        }
                        let _ = proxy_req.send_event(UserEvent::BlockedHit(tab_id));
                    }
                    Ok(())
                })),
                &mut req_token,
            );

            let mut hist_token = 0i64;
            let proxy_hist = proxy.clone();
            let _ = core.add_HistoryChanged(
                &HistoryChangedEventHandler::create(Box::new(move |_, _| {
                    let _ = proxy_hist.send_event(UserEvent::HistoryChanged(tab_id));
                    Ok(())
                })),
                &mut hist_token,
            );

            let mut fs_token = 0i64;
            let _ = core.add_ContainsFullScreenElementChanged(
                &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |wv, _| {
                    if let Some(wv) = wv {
                        let mut is_fs = BOOL(0);
                        if wv.ContainsFullScreenElement(&mut is_fs).is_ok() {
                            let _ = proxy.send_event(UserEvent::FullScreenChanged(is_fs.as_bool()));
                        }
                    }
                    Ok(())
                })),
                &mut fs_token,
            );
        }
    }

    pub fn go_back(wv: &WebView) { unsafe { let _ = wv.webview().GoBack(); } }
    pub fn go_forward(wv: &WebView) { unsafe { let _ = wv.webview().GoForward(); } }
    pub fn reload(wv: &WebView) { unsafe { let _ = wv.webview().Reload(); } }
    pub fn stop(wv: &WebView) { unsafe { let _ = wv.webview().Stop(); } }
    pub fn nav_state(wv: &WebView) -> (String, bool, bool) {
        unsafe {
            let core = wv.webview();
            let mut ptr = PWSTR::null();
            let source = if core.Source(&mut ptr).is_ok() { take_pwstr(ptr) } else { String::new() };
            let mut back = BOOL(0); let mut fwd = BOOL(0);
            let _ = core.CanGoBack(&mut back); let _ = core.CanGoForward(&mut fwd);
            (source, back.as_bool(), fwd.as_bool())
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod win_webview {
    use crate::UserEvent;
    use crate::adblock::AdBlocker;
    use std::sync::Arc;
    use tao::event_loop::EventLoopProxy;
    use tao::window::Window;
    use wry::WebView;
    pub fn cursor_on_window_edge(_main_win: &Window, _dir: &str) -> bool { true }
    pub fn set_window_corners(_w: &Window, _rounded: bool) {}
    pub fn cursor_in_app(_w: &Window, _o: &[&Window]) -> Option<(f64, f64)> { None }
    pub fn bring_to_top(_w: &WebView) {}
    pub fn install_tab_hooks(_w: &WebView, _id: u64, _ab: Arc<AdBlocker>, _p: EventLoopProxy<UserEvent>) {}
    pub fn go_back(_w: &WebView) {}
    pub fn go_forward(_w: &WebView) {}
    pub fn reload(w: &WebView) { let _ = w.evaluate_script("location.reload();"); }
    pub fn stop(w: &WebView) { let _ = w.evaluate_script("window.stop();"); }
    pub fn nav_state(w: &WebView) -> (String, bool, bool) { (w.url().unwrap_or_default(), false, false) }
}

fn serve_wallpaper_or_html(path: &str, html: &'static str, media: &Arc<Mutex<MediaAssets>>) -> Response<std::borrow::Cow<'static, [u8]>> {
    if path.starts_with("/wallpaper") {
        let (bytes, mime) = media.lock().map(|g| (g.wp_bytes.clone(), g.wp_mime)).unwrap_or_else(|_| (Arc::new(WALLPAPER_JPG.to_vec()), "image/jpeg"));
        return Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", HeaderValue::from_static(mime))
            .header("Cache-Control", HeaderValue::from_static("no-store"))
            .body(bytes.as_slice().to_vec().into())
            .unwrap();
    }
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", HeaderValue::from_static("text/html; charset=utf-8"))
        .body(html.as_bytes().into())
        .unwrap()
}

fn build_tab(
    window: &Window,
    web_context: &mut WebContext,
    tab_id: u64,
    initial_url: &str,
    adblock: Arc<AdBlocker>,
    downloader: Arc<Downloader>,
    newtab_data: Arc<Mutex<SharedNewtabData>>,
    media: Arc<Mutex<MediaAssets>>,
    extensions_dir: &Path,
    cached_extensions: Arc<Mutex<Vec<ExtensionMeta>>>,
    storage: &Storage,
    proxy: EventLoopProxy<UserEvent>,
) -> Tab {
    let nt_proto = newtab_data;
    let media_proto = media;
    let ab_proto = adblock.clone();
    let dl_proto = downloader.clone();
    let ext_dir_proto = extensions_dir.to_path_buf();
    let ext_cache_proto = cached_extensions.clone();
    let dark_proto = storage.data.dark_mode_sites;
    let vb_en_proto = storage.data.volume_boost_enabled;
    let vb_pct_proto = storage.data.volume_boost_pct;
    let vb_lim_proto = storage.data.volume_boost_limiter;
    let theme_proto = storage.data.theme_color.clone();
    let welcome_proto = build_welcome_json(storage);
    let amode_proto = storage.data.accent_mode.clone();
    let acolor_proto = storage.data.accent_color.clone();
    let wp_accent_proto = storage.data.wallpaper_accent_color.clone();
    let proxy_ipc = proxy.clone();
    let proxy_title = proxy.clone();
    let proxy_load = proxy.clone();
    let proxy_new_win = proxy.clone();
    let theme = if storage.data.dark_mode_sites { Theme::Dark } else { Theme::Auto };
    let (w, h) = window_logical_size(window);
    let (content_x, content_w, _, _) = content_bounds(w, storage);

    let dark_init_script = dark_config_from_storage(storage).build_init_script();
    let volume_init_script = volume_config_from_storage(storage).build_init_script();
    let mut builder = WebViewBuilder::new_with_web_context(web_context)
        .with_bounds(rect(content_x, 0.0, content_w.max(100.0), h))
        .with_theme(theme)
        .with_initialization_script(ui::CONTENT_INIT_SCRIPT)
        .with_initialization_script(UBLOCK_COSMETIC_SCRIPT)
        .with_initialization_script(dark_init_script)
        .with_initialization_script(volume_init_script);

    #[cfg(target_os = "windows")]
    {
        builder = builder
            .with_additional_browser_args("--ignore-gpu-blocklist --enable-gpu-rasterization --enable-zero-copy --enable-features=PlatformHEVCDecoderSupport,CanvasOopRasterization")
            .with_browser_extensions_enabled(true)
            .with_extensions_path(extensions_dir.to_path_buf());
    }

    let webview = builder
        .with_custom_protocol("rustbrowser".into(), move |_wv_id, req| {
            let path = req.uri().path();
            if path.starts_with("/wallpaper") {
                let (bytes, mime) = media_proto.lock().map(|g| (g.wp_bytes.clone(), g.wp_mime)).unwrap_or_else(|_| (Arc::new(WALLPAPER_JPG.to_vec()), "image/jpeg"));
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", HeaderValue::from_static(mime))
                    .header("Cache-Control", HeaderValue::from_static("no-store"))
                    .body(bytes.as_slice().to_vec().into())
                    .unwrap();
            }
            if path.starts_with("/extensions") {
                let list = ext_cache_proto.lock().map(|g| g.clone()).unwrap_or_default();
                let json = build_ext_page_json(&ab_proto, &dl_proto, dark_proto, vb_en_proto, vb_pct_proto, vb_lim_proto, &theme_proto, &amode_proto, &acolor_proto, &wp_accent_proto, &ext_dir_proto, &list);
                let html = ui::render_extensions_page_html(&json);
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", HeaderValue::from_static("text/html; charset=utf-8"))
                    .body(html.into_bytes().into())
                    .unwrap();
            }
            if path.starts_with("/welcome") {
                let html = ui::render_welcome_html(&welcome_proto);
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", HeaderValue::from_static("text/html; charset=utf-8"))
                    .body(html.into_bytes().into())
                    .unwrap();
            }
            let snap = nt_proto.lock().map(|g| g.clone()).unwrap_or(SharedNewtabData {
                home_config: HomeConfig::default(),
                reduced_motion: false,
                has_custom_wp: false,
                theme_tint_hex: String::new(),
                monochrome_tint: false,
            });
            let cfg_json = serde_json::to_string(&snap.home_config).unwrap_or_else(|_| "{}".to_string());
            let ver = media_proto.lock().map(|g| g.wp_version).unwrap_or(0);
            let html = ui::render_newtab_html(&cfg_json, snap.reduced_motion, ver, snap.has_custom_wp, &snap.theme_tint_hex, snap.monochrome_tint);
            Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", HeaderValue::from_static("text/html; charset=utf-8"))
                .body(html.into_bytes().into())
                .unwrap()
        })
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<ContentMsg>(req.body()) {
                let _ = proxy_ipc.send_event(UserEvent::Content(msg));
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = proxy_title.send_event(UserEvent::TitleChanged(tab_id, title));
        })
        .with_on_page_load_handler(move |event, url| match event {
            PageLoadEvent::Started => { let _ = proxy_load.send_event(UserEvent::PageLoadStarted(tab_id, url)); }
            PageLoadEvent::Finished => { let _ = proxy_load.send_event(UserEvent::PageLoadFinished(tab_id, url)); }
        })
        .with_new_window_req_handler(move |url, _features| {
            if url.starts_with("http://") || url.starts_with("https://") {
                let _ = proxy_new_win.send_event(UserEvent::NewWindow(url));
            }
            wry::NewWindowResponse::Deny
        })
        .with_url(initial_url)
        .build_as_child(window)
        .expect("Failed to create tab webview");

    adblock.set_tab_host(tab_id, initial_url);
    win_webview::install_tab_hooks(&webview, tab_id, adblock, proxy);

    Tab {
        id: tab_id, webview,
        title: if is_newtab_url(initial_url) { "New Tab".to_string() }
               else if is_extensions_url(initial_url) { "Extensions".to_string() }
               else if is_welcome_url(initial_url) { "Welcome".to_string() }
               else { extract_host(initial_url).unwrap_or_else(|| "Loading...".to_string()) },
        url: initial_url.to_string(),
        is_loading: !is_newtab_url(initial_url) && !is_extensions_url(initial_url) && !is_welcome_url(initial_url),
        can_go_back: false, can_go_forward: false,
    }
}

fn apply_home_patch(cfg: &mut HomeConfig, patch: HomeConfigPatch) {
    if let Some(v) = patch.show_clock { cfg.show_clock = v; }
    if let Some(v) = patch.clock_24h { cfg.clock_24h = v; }
    if let Some(v) = patch.show_seconds { cfg.show_seconds = v; }
    if let Some(v) = patch.show_date { cfg.show_date = v; }
    if let Some(v) = patch.clock_size { cfg.clock_size = v.clamp(60, 140); }
    if let Some(v) = patch.clock_pill { cfg.clock_pill = v; }
    if let Some(v) = patch.clock_pill_alpha { cfg.clock_pill_alpha = v.clamp(0, 90); }
    if let Some(v) = patch.clock_weight { cfg.clock_weight = v.clamp(200, 700); }
    if let Some(v) = patch.clock_color { cfg.clock_color = v; }
    if let Some(v) = patch.greeting { cfg.greeting = v; }
    if let Some(v) = patch.show_shortcuts { cfg.show_shortcuts = v; }
    if let Some(v) = patch.wallpaper_dim { cfg.wallpaper_dim = v.clamp(0, 70); }
}

fn main() {
    let mut storage = Storage::load();
    storage.data.sidebar_width = storage.data.sidebar_width.clamp(SIDEBAR_MIN_W, SIDEBAR_MAX_W);
    storage.data.sidebar_side = normalized_sidebar_side(&storage.data.sidebar_side).to_string();

    let extensions_dir = storage.data_dir.join("extensions");
    let _ = std::fs::create_dir_all(&extensions_dir);
    let cached_extensions = Arc::new(Mutex::new(list_unpacked_extensions(&extensions_dir)));

    let adblock = AdBlocker::new(
        storage.data.adblock_enabled,
        &storage.data.custom_block_domains,
        &storage.data.allowlisted_domains,
    );
    let downloader = Downloader::new(&storage.data_dir, &storage.data.download_dir);
    let detected_browsers = importer::detect_browsers();
    let mut import_status = String::new();
    let media = Arc::new(Mutex::new(MediaAssets::from_storage(&storage)));
    let (init_tint, init_mono) = effective_wallpaper_tint(&storage);
    let init_custom_wp = media.lock().map(|g| g.has_custom_wp).unwrap_or(false);
    let newtab_data = Arc::new(Mutex::new(SharedNewtabData {
        home_config: storage.data.home_config.clone(),
        reduced_motion: storage.data.reduced_motion,
        has_custom_wp: init_custom_wp,
        theme_tint_hex: init_tint,
        monochrome_tint: init_mono,
    }));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let app_icon = Icon::from_rgba(SEQUOIA_ICON_RGBA.to_vec(), 64, 64).ok();
    let mut win_builder = WindowBuilder::new()
        .with_title("Sequoia")
        .with_decorations(false)
        .with_resizable(true)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(620.0, 420.0))
        .with_theme(Some(TaoTheme::Dark));
    if let Some(ic) = app_icon {
        win_builder = win_builder.with_window_icon(Some(ic));
    }
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        // Eliminates the thin top black inset bar on undecorated Windows 11 windows!
        win_builder = win_builder.with_undecorated_shadow(false);
    }
    let window = win_builder.build(&event_loop).expect("Failed to create window");
    win_webview::set_window_corners(&window, true);

    let mut web_context = WebContext::new(Some(storage.data_dir.join("profile")));
    let mut ui_context = WebContext::new(Some(storage.data_dir.join("ui_profile")));
    let (init_w, init_h) = window_logical_size(&window);
    let init_sb_w = storage.data.sidebar_width;
    let init_sb_x = if storage.data.sidebar_side == "right" { init_w - init_sb_w } else { 0.0 };

    // Solid docked sidebar (child webview)
    let sb_proxy = proxy.clone();
    let sidebar = WebViewBuilder::new_with_web_context(&mut ui_context)
        .with_bounds(rect(init_sb_x, 0.0, init_sb_w, init_h))
        .with_theme(Theme::Dark)
        .with_html(ui::SIDEBAR_HTML)
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<SidebarMsg>(req.body()) {
                let _ = sb_proxy.send_event(UserEvent::Sidebar(msg));
            }
        })
        .build_as_child(&window)
        .expect("Failed to create sidebar");

    // 4 transparent GPU-composited DWM overlay windows (100% razor-sharp anti-aliasing, ZERO jaggies!)
    let topbar_win = create_overlay_window(&event_loop, &window, 600.0, TOPBAR_COMPACT_H);
    let winctl_win = create_overlay_window(&event_loop, &window, WINCTL_WIN_W, WINCTL_WIN_H);
    let menu_win = create_overlay_window(&event_loop, &window, MENU_WIN_W, MENU_WIN_H);
    let panel_win = create_overlay_window(&event_loop, &window, MODAL_MAX_W, MODAL_MAX_H);

    let panel_proxy = proxy.clone();
    let panel_media = media.clone();
    let panel = WebViewBuilder::new_with_web_context(&mut ui_context)
        .with_transparent(true)
        .with_theme(Theme::Dark)
        .with_custom_protocol("rustbrowser".into(), move |_id, req| {
            serve_wallpaper_or_html(req.uri().path(), ui::PANEL_HTML, &panel_media)
        })
        .with_url("http://rustbrowser.localhost/panel")
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<PanelMsg>(req.body()) {
                let _ = panel_proxy.send_event(UserEvent::Panel(msg));
            }
        })
        .build(&panel_win)
        .expect("Failed to create Sequoia settings modal");

    let winctl_proxy = proxy.clone();
    let winctl = WebViewBuilder::new_with_web_context(&mut ui_context)
        .with_transparent(true)
        .with_theme(Theme::Dark)
        .with_html(ui::WINCTL_HTML)
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<WinctlMsg>(req.body()) {
                let _ = winctl_proxy.send_event(UserEvent::Winctl(msg));
            }
        })
        .build(&winctl_win)
        .expect("Failed to create window controls");

    let menu_proxy = proxy.clone();
    let menu = WebViewBuilder::new_with_web_context(&mut ui_context)
        .with_transparent(true)
        .with_theme(Theme::Dark)
        .with_html(ui::MENU_HTML)
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<MenuMsg>(req.body()) {
                let _ = menu_proxy.send_event(UserEvent::Menu(msg));
            }
        })
        .build(&menu_win)
        .expect("Failed to create options menu");

    let topbar_proxy = proxy.clone();
    let topbar = WebViewBuilder::new_with_web_context(&mut ui_context)
        .with_transparent(true)
        .with_theme(Theme::Dark)
        .with_html(ui::TOPBAR_HTML)
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<TopbarMsg>(req.body()) {
                let _ = topbar_proxy.send_event(UserEvent::Topbar(msg));
            }
        })
        .build(&topbar_win)
        .expect("Failed to create search pill");

    let mut tabs: HashMap<u64, Tab> = HashMap::new();
    let mut tab_order: Vec<u64> = Vec::new();
    let mut next_tab_id: u64 = 1;
    let mut open_panel: Option<SidePanel> = None;
    let mut panel_offset: Option<(f64, f64)> = None;
    let mut panel_dragging = false;
    let mut sidebar_peeking = false;
    let mut sidebar_resizing = false;
    let mut topbar_visible = false;
    let mut topbar_focused = false;
    let mut topbar_open_sent = false;
    let mut topbar_hide_at: Option<Instant> = None;
    let mut winctl_visible = false;
    let mut winctl_open_sent = false;
    let mut winctl_hide_at: Option<Instant> = None;
    let mut menu_open = false;
    let mut is_fullscreen = false;

    let mut suggest_req_id: u64 = 0;
    let mut current_suggestions: Vec<Suggestion> = Vec::new();
    let mut dropdown_target_h: f64 = 0.0;
    let mut dropdown_shrink_at: Option<Instant> = None;
    let mut dropdown_win_h: f64 = 0.0;
    let mut sidebar_chan = SpringChan::new(if storage.data.sidebar_collapsed { 0.0 } else { 1.0 });
    let mut last_tick = Instant::now();

    let first_id = next_tab_id; next_tab_id += 1;
    let first_url = if !storage.data.onboarding_done { WELCOME_URL } else { NEWTAB_URL };
    let first_tab = build_tab(
        &window, &mut web_context, first_id, first_url,
        adblock.clone(), downloader.clone(), newtab_data.clone(), media.clone(), &extensions_dir,
        cached_extensions.clone(), &storage, proxy.clone(),
    );
    tabs.insert(first_id, first_tab);
    tab_order.push(first_id);
    let mut active_tab_id = first_id;

    let refresh_newtab_shared = |storage: &Storage, nt: &Arc<Mutex<SharedNewtabData>>, custom_wp: bool| {
        let (tint, mono) = effective_wallpaper_tint(storage);
        if let Ok(mut g) = nt.lock() {
            g.home_config = storage.data.home_config.clone();
            g.reduced_motion = storage.data.reduced_motion;
            g.has_custom_wp = custom_wp;
            g.theme_tint_hex = tint;
            g.monochrome_tint = mono;
        }
    };

    layout_all(
        &window, &sidebar, &topbar_win, &winctl_win, &winctl, &menu_win, &panel_win,
        &tabs, active_tab_id, open_panel, panel_offset, &storage, sidebar_chan.pos, false, 0.0, false, false, false,
    );

    event_loop.run(move |event, _, control_flow| {
        let mut need_layout = false;
        let mut need_chrome = false;
        let mut need_panel = false;

        match event {
            Event::WindowEvent { window_id, event: WindowEvent::CloseRequested, .. } if window_id == window.id() => {
                *control_flow = ControlFlow::Exit; return;
            }
            Event::WindowEvent { window_id, event: WindowEvent::Resized(_), .. } if window_id == window.id() => {
                need_layout = true;
            }
            Event::WindowEvent { window_id, event: WindowEvent::Moved(_), .. } if window_id == window.id() => {
                need_layout = true;
            }
            Event::WindowEvent { window_id, event: WindowEvent::Moved(pos), .. } if window_id == panel_win.id() => {
                if panel_dragging {
                    let scale = window.scale_factor();
                    if let Ok(origin) = window.inner_position() {
                        panel_offset = Some((
                            (pos.x - origin.x) as f64 / scale,
                            (pos.y - origin.y) as f64 / scale,
                        ));
                    }
                }
            }
            Event::NewEvents(_) | Event::MainEventsCleared => {}
            Event::UserEvent(user_event) => {
                match user_event {
                    UserEvent::FullScreenChanged(fs) => {
                        is_fullscreen = fs;
                        window.set_fullscreen(if fs { Some(Fullscreen::Borderless(None)) } else { None });
                        need_layout = true;
                    }
                    UserEvent::ImportHtmlPicked(path) => {
                        match std::fs::read_to_string(&path) {
                            Ok(html) => {
                                let bms = importer::parse_html_bookmarks(&html);
                                let (ba, _) = storage.import_bookmarks_and_history(bms, Vec::new());
                                import_status = format!("Imported {ba} bookmarks from HTML file!");
                            }
                            Err(e) => {
                                import_status = format!("Could not read HTML file: {e}");
                            }
                        }
                        need_panel = true;
                        need_chrome = true;
                    }
                    UserEvent::DownloadDirPicked(path) => {
                        let clean = path.trim().to_string();
                        if !clean.is_empty() {
                            let applied = downloader.set_output_dir(Some(std::path::PathBuf::from(&clean)));
                            storage.data.download_dir = applied.display().to_string();
                            let _ = storage.save();
                            need_panel = true;
                            let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                        }
                    }
                    UserEvent::DownloaderUpdate => {
                        if open_panel == Some(SidePanel::Extensions) { need_panel = true; }
                        let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                        sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                    }
                    UserEvent::SuggestionsReady { req_id, web_terms } => {
                        if req_id == suggest_req_id && topbar_focused {
                            let mut seen: HashSet<String> = current_suggestions
                                .iter()
                                .map(|s| s.title.to_ascii_lowercase())
                                .collect();
                            let dismissed: HashSet<String> = storage
                                .data
                                .dismissed_suggestions
                                .iter()
                                .map(|s| s.to_ascii_lowercase().trim_end_matches('/').to_string())
                                .collect();
                            for term in web_terms {
                                if current_suggestions.len() >= 8 { break; }
                                let lower = term.to_ascii_lowercase();
                                if !dismissed.contains(&lower) && seen.insert(lower) {
                                    current_suggestions.push(Suggestion {
                                        kind: "search",
                                        title: term.clone(),
                                        subtitle: "Search suggestion".to_string(),
                                        value: term,
                                    });
                                }
                            }
                            dropdown_target_h = dropdown_height_for(current_suggestions.len());
                            push_suggestions(&topbar, &current_suggestions);
                        }
                    }
                    UserEvent::Winctl(msg) => match msg {
                        WinctlMsg::Ready => need_layout = true,
                        WinctlMsg::ToggleMenu => { menu_open = !menu_open; need_layout = true; need_chrome = true; }
                        WinctlMsg::WindowMinimize => window.set_minimized(true),
                        WinctlMsg::WindowToggleMaximize => { window.set_maximized(!window.is_maximized()); need_layout = true; }
                        WinctlMsg::WindowClose => { *control_flow = ControlFlow::Exit; return; }
                    },
                    UserEvent::Menu(msg) => match msg {
                        MenuMsg::Close => { if menu_open { menu_open = false; need_layout = true; } }
                        MenuMsg::Action { name } => {
                            menu_open = false; need_layout = true;
                            match name.as_str() {
                                "bookmarks" => { open_panel = Some(SidePanel::Bookmarks); need_panel = true; }
                                "history" => { open_panel = Some(SidePanel::History); need_panel = true; }
                                "adblock" => { open_panel = Some(SidePanel::Adblock); need_panel = true; }
                                "extensions" => { open_panel = Some(SidePanel::Extensions); need_panel = true; }
                                "extensions_page" => {
                                    let _ = proxy.send_event(UserEvent::Panel(PanelMsg::OpenExtensionsPage));
                                }
                                "home" => { open_panel = Some(SidePanel::Home); need_panel = true; }
                                "settings" => { open_panel = Some(SidePanel::Settings); need_panel = true; }
                                "toggle_pin_chrome" => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::SetPinChrome { enabled: !storage.data.pin_chrome })); }
                                "toggle_sidebar_side" => {
                                    storage.data.sidebar_side = if storage.data.sidebar_side == "right" {
                                        "left".to_string()
                                    } else {
                                        "right".to_string()
                                    };
                                    sidebar_peeking = false; let _ = storage.save();
                                    need_chrome = true; need_panel = true;
                                }
                                "toggle_sidebar" => {
                                    storage.data.sidebar_collapsed = !storage.data.sidebar_collapsed;
                                    sidebar_peeking = false; let _ = storage.save(); need_chrome = true;
                                }
                                "search" => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::ShowTopbarFocus)); }
                                "new_tab" => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::NewTab)); }
                                _ => {}
                            }
                        }
                    },
                    UserEvent::Sidebar(msg) => match msg {
                        SidebarMsg::Ready => { need_chrome = true; need_layout = true; }
                        SidebarMsg::WindowDrag => { let _ = window.drag_window(); }
                        SidebarMsg::WindowToggleMaximize => { window.set_maximized(!window.is_maximized()); need_layout = true; }
                        SidebarMsg::ResizeWindow { dir } => {
                            if !window.is_maximized() && !is_fullscreen && win_webview::cursor_on_window_edge(&window, &dir) {
                                let rd = match dir.as_str() {
                                    "East" => Some(ResizeDirection::East),
                                    "West" => Some(ResizeDirection::West),
                                    "North" => Some(ResizeDirection::North),
                                    "South" => Some(ResizeDirection::South),
                                    "NorthEast" => Some(ResizeDirection::NorthEast),
                                    "NorthWest" => Some(ResizeDirection::NorthWest),
                                    "SouthEast" => Some(ResizeDirection::SouthEast),
                                    "SouthWest" => Some(ResizeDirection::SouthWest),
                                    _ => None,
                                };
                                if let Some(d) = rd { let _ = window.drag_resize_window(d); }
                            }
                        }
                        SidebarMsg::ToggleSidebar => {
                            storage.data.sidebar_collapsed = !storage.data.sidebar_collapsed;
                            sidebar_peeking = false; let _ = storage.save(); need_layout = true; need_chrome = true;
                        }
                        SidebarMsg::SidebarResize { width } => {
                            sidebar_resizing = true;
                            let clamped = width.clamp(SIDEBAR_MIN_W, SIDEBAR_MAX_W);
                            if (storage.data.sidebar_width - clamped).abs() >= 1.0 {
                                storage.data.sidebar_width = clamped; need_layout = true;
                            }
                        }
                        SidebarMsg::SidebarResizeEnd => { sidebar_resizing = false; let _ = storage.save(); }
                        SidebarMsg::ClearOtherTabs => {
                            let keep = active_tab_id;
                            let rm: Vec<u64> = tab_order.iter().copied().filter(|&id| id != keep).collect();
                            for id in rm { tabs.remove(&id); adblock.remove_tab(id); }
                            tab_order.retain(|&id| id == keep);
                            need_chrome = true; need_panel = true;
                        }
                        SidebarMsg::ShowTopbarFocus => {
                            menu_open = false;
                            topbar_visible = true; topbar_hide_at = None;
                            need_layout = true; need_chrome = true;
                            topbar_win.set_visible(true);
                            topbar_win.set_focus();
                            let _ = topbar.evaluate_script("window.__TOPBAR_SET_OPEN__ && window.__TOPBAR_SET_OPEN__(true); window.__FOCUS_ADDRESS__ && window.__FOCUS_ADDRESS__();");
                            topbar_open_sent = true;
                        }
                        SidebarMsg::NewTab => {
                            let id = next_tab_id; next_tab_id += 1;
                            let tab = build_tab(
                                &window, &mut web_context, id, NEWTAB_URL,
                                adblock.clone(), downloader.clone(), newtab_data.clone(), media.clone(), &extensions_dir,
                                cached_extensions.clone(), &storage, proxy.clone(),
                            );
                            tabs.insert(id, tab); tab_order.push(id); active_tab_id = id;
                            topbar_visible = false; topbar_focused = false; dropdown_target_h = 0.0;
                            need_layout = true; need_chrome = true; need_panel = true;
                        }
                        SidebarMsg::CloseTab { id } => {
                            if let Some(pos) = tab_order.iter().position(|&t| t == id) {
                                tab_order.remove(pos); tabs.remove(&id); adblock.remove_tab(id);
                                if tab_order.is_empty() {
                                    let nid = next_tab_id; next_tab_id += 1;
                                    let tab = build_tab(
                                        &window, &mut web_context, nid, NEWTAB_URL,
                                        adblock.clone(), downloader.clone(), newtab_data.clone(), media.clone(), &extensions_dir,
                                        cached_extensions.clone(), &storage, proxy.clone(),
                                    );
                                    tabs.insert(nid, tab); tab_order.push(nid); active_tab_id = nid;
                                } else if active_tab_id == id {
                                    active_tab_id = tab_order[pos.min(tab_order.len() - 1)];
                                }
                                need_layout = true; need_chrome = true; need_panel = true;
                            }
                        }
                        SidebarMsg::CloseActiveTab => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::CloseTab { id: active_tab_id })); }
                        SidebarMsg::SwitchTab { id } => {
                            if tabs.contains_key(&id) && active_tab_id != id {
                                active_tab_id = id; need_layout = true; need_chrome = true; need_panel = true;
                            }
                        }
                        SidebarMsg::SwitchTabIndex { index } => {
                            if let Some(&id) = tab_order.get(index) {
                                active_tab_id = id; need_layout = true; need_chrome = true; need_panel = true;
                            }
                        }
                        SidebarMsg::CycleTab { forward } => {
                            if tab_order.len() > 1 {
                                if let Some(pos) = tab_order.iter().position(|&t| t == active_tab_id) {
                                    let next = if forward { (pos + 1) % tab_order.len() } else { (pos + tab_order.len() - 1) % tab_order.len() };
                                    active_tab_id = tab_order[next]; need_layout = true; need_chrome = true; need_panel = true;
                                }
                            }
                        }
                        SidebarMsg::GoBack => { if let Some(t) = tabs.get(&active_tab_id) { win_webview::go_back(&t.webview); } }
                        SidebarMsg::GoForward => { if let Some(t) = tabs.get(&active_tab_id) { win_webview::go_forward(&t.webview); } }
                        SidebarMsg::Reload => {
                            if let Some(t) = tabs.get(&active_tab_id) {
                                adblock.reset_tab_count(t.id); win_webview::reload(&t.webview); need_chrome = true; need_panel = true;
                            }
                        }
                        SidebarMsg::ToggleBookmark => {
                            if let Some(t) = tabs.get(&active_tab_id) {
                                if !is_newtab_url(&t.url) { storage.toggle_bookmark(&t.title, &t.url); need_chrome = true; need_panel = true; }
                            }
                        }
                        SidebarMsg::TogglePanel { panel: target } => {
                            open_panel = if open_panel == Some(target) { None } else { Some(target) };
                            if open_panel.is_none() { panel_offset = None; }
                            menu_open = false; need_layout = true; need_chrome = true; need_panel = true;
                            if open_panel.is_some() { panel_win.set_focus(); }
                        }
                        SidebarMsg::ClosePanel => {
                            if open_panel.is_some() || menu_open {
                                open_panel = None; panel_offset = None; menu_open = false; need_layout = true; need_chrome = true;
                            }
                        }
                    },
                    UserEvent::Topbar(msg) => match msg {
                        TopbarMsg::Ready => { need_chrome = true; need_layout = true; }
                        TopbarMsg::HideTopbar => {
                            if topbar_visible && !topbar_focused {
                                topbar_visible = false; dropdown_target_h = 0.0;
                            }
                        }
                        TopbarMsg::TopbarFocus { focused } => {
                            topbar_focused = focused;
                            if !focused {
                                suggest_req_id = suggest_req_id.wrapping_add(1);
                                current_suggestions.clear();
                                dropdown_target_h = 0.0;
                            }
                        }
                        TopbarMsg::QuerySuggestions { query } => {
                            if query.trim().is_empty() {
                                suggest_req_id = suggest_req_id.wrapping_add(1);
                                current_suggestions.clear();
                                dropdown_target_h = 0.0;
                                push_suggestions(&topbar, &current_suggestions);
                            } else {
                                suggest_req_id = suggest_req_id.wrapping_add(1);
                                let req_id = suggest_req_id;
                                current_suggestions = suggest::local_suggestions(&query, &storage, 6);
                                dropdown_target_h = dropdown_height_for(current_suggestions.len());
                                push_suggestions(&topbar, &current_suggestions);

                                let p = proxy.clone();
                                suggest::fetch_web_suggestions(query, move |web_terms| {
                                    if !web_terms.is_empty() {
                                        let _ = p.send_event(UserEvent::SuggestionsReady { req_id, web_terms });
                                    }
                                });
                            }
                        }
                        TopbarMsg::DismissSuggestion { kind, value } => {
                            if kind == "history" {
                                storage.remove_history(&value);
                                need_panel = true;
                            } else {
                                storage.dismiss_suggestion(&value);
                            }
                            let key = value.trim().to_ascii_lowercase().trim_end_matches('/').to_string();
                            current_suggestions.retain(|s| s.value.trim().to_ascii_lowercase().trim_end_matches('/') != key);
                            dropdown_target_h = dropdown_height_for(current_suggestions.len());
                        }
                        TopbarMsg::CloseSuggestions => {
                            suggest_req_id = suggest_req_id.wrapping_add(1);
                            current_suggestions.clear();
                            dropdown_target_h = 0.0;
                        }
                        TopbarMsg::Navigate { input } => {
                            suggest_req_id = suggest_req_id.wrapping_add(1);
                            current_suggestions.clear();
                            dropdown_target_h = 0.0;
                            let target = normalize_input(&input, &storage.data.search_engine);
                            if let Some(t) = tabs.get_mut(&active_tab_id) {
                                t.url = target.clone(); t.is_loading = !is_newtab_url(&target);
                                adblock.set_tab_host(t.id, &target); adblock.reset_tab_count(t.id);
                                let _ = t.webview.load_url(&target);
                                need_chrome = true; need_panel = true; need_layout = true;
                            }
                        }
                        TopbarMsg::GoBack => { if let Some(t) = tabs.get(&active_tab_id) { win_webview::go_back(&t.webview); } }
                        TopbarMsg::GoForward => { if let Some(t) = tabs.get(&active_tab_id) { win_webview::go_forward(&t.webview); } }
                        TopbarMsg::Reload => {
                            if let Some(t) = tabs.get(&active_tab_id) {
                                adblock.reset_tab_count(t.id); win_webview::reload(&t.webview); need_chrome = true; need_panel = true;
                            }
                        }
                        TopbarMsg::Stop => {
                            if let Some(t) = tabs.get_mut(&active_tab_id) {
                                win_webview::stop(&t.webview); t.is_loading = false; need_chrome = true;
                            }
                        }
                        TopbarMsg::ToggleBookmark => {
                            if let Some(t) = tabs.get(&active_tab_id) {
                                if !is_newtab_url(&t.url) { storage.toggle_bookmark(&t.title, &t.url); need_chrome = true; need_panel = true; }
                            }
                        }
                        TopbarMsg::TogglePanel { panel: target } => {
                            open_panel = if open_panel == Some(target) { None } else { Some(target) };
                            topbar_visible = false; dropdown_target_h = 0.0; menu_open = false;
                            need_layout = true; need_chrome = true; need_panel = true;
                        }
                    },
                    UserEvent::Panel(msg) => match msg {
                        PanelMsg::Ready => { need_panel = true; need_layout = true; }
                        PanelMsg::ClosePanel => { open_panel = None; panel_offset = None; panel_dragging = false; need_layout = true; need_chrome = true; }
                        PanelMsg::DragPanel => {
                            panel_dragging = true;
                            let _ = panel_win.drag_window();
                            let scale = window.scale_factor();
                            if let (Ok(origin), Ok(pos)) = (window.inner_position(), panel_win.outer_position()) {
                                panel_offset = Some((
                                    (pos.x - origin.x) as f64 / scale,
                                    (pos.y - origin.y) as f64 / scale,
                                ));
                            }
                            panel_dragging = false;
                        }
                        // JS switches sections locally in 0ms! Just track the active section here.
                        PanelMsg::SwitchPanel { panel: target } => { open_panel = Some(target); }
                        PanelMsg::OpenUrl { url, new_tab } => {
                            let target = normalize_input(&url, &storage.data.search_engine);
                            if new_tab {
                                let id = next_tab_id; next_tab_id += 1;
                                let tab = build_tab(
                                    &window, &mut web_context, id, &target,
                                    adblock.clone(), downloader.clone(), newtab_data.clone(), media.clone(), &extensions_dir,
                                    cached_extensions.clone(), &storage, proxy.clone(),
                                );
                                tabs.insert(id, tab); tab_order.push(id); active_tab_id = id;
                            } else if let Some(t) = tabs.get_mut(&active_tab_id) {
                                t.url = target.clone(); t.is_loading = !is_newtab_url(&target);
                                adblock.set_tab_host(t.id, &target); adblock.reset_tab_count(t.id);
                                let _ = t.webview.load_url(&target);
                            }
                            open_panel = None; panel_offset = None; need_layout = true; need_chrome = true;
                        }
                        PanelMsg::ToggleBookmark => {
                            if let Some(t) = tabs.get(&active_tab_id) { storage.toggle_bookmark(&t.title, &t.url); need_chrome = true; need_panel = true; }
                        }
                        PanelMsg::RemoveBookmark { id } => { storage.remove_bookmark(id); need_chrome = true; need_panel = true; }
                        PanelMsg::RemoveHistory { url } => { storage.remove_history(&url); need_panel = true; }
                        PanelMsg::ClearHistory => { storage.clear_history(); need_panel = true; }
                        PanelMsg::SetAdblockEnabled { enabled } => {
                            adblock.set_enabled(enabled); storage.data.adblock_enabled = enabled;
                            let _ = storage.save(); need_chrome = true; need_panel = true;
                            let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                        }
                        PanelMsg::AddCustomBlock { domain } => {
                            if adblock.add_custom_domain(&domain).is_some() {
                                storage.data.custom_block_domains = adblock.custom_domains(); let _ = storage.save(); need_panel = true;
                            }
                        }
                        PanelMsg::RemoveCustomBlock { domain } => {
                            adblock.remove_custom_domain(&domain);
                            storage.data.custom_block_domains = adblock.custom_domains(); let _ = storage.save(); need_panel = true;
                        }
                        PanelMsg::ToggleAllowlist { domain } => {
                            if adblock.toggle_allowlist(&domain).is_some() {
                                storage.data.allowlisted_domains = adblock.allowlisted_domains(); let _ = storage.save(); need_chrome = true; need_panel = true;
                            }
                        }
                        PanelMsg::RemoveAllowlist { domain } => {
                            adblock.remove_allowlist_domain(&domain);
                            storage.data.allowlisted_domains = adblock.allowlisted_domains(); let _ = storage.save(); need_panel = true;
                        }
                        PanelMsg::SetSearchEngine { engine } => { storage.data.search_engine = engine; let _ = storage.save(); need_panel = true; }
                        PanelMsg::SetDarkModeSites { enabled } => {
                            storage.data.dark_mode_sites = enabled; let _ = storage.save();
                            #[cfg(target_os = "windows")]
                            {
                                use wry::WebViewExtWindows;
                                let theme = if enabled { Theme::Dark } else { Theme::Auto };
                                for t in tabs.values() { let _ = t.webview.set_theme(theme); }
                            }
                            apply_dark_mode_to_all_tabs(&tabs, &storage);
                            need_panel = true;
                            let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                        }
                        PanelMsg::SetDarkModeTuning { brightness, contrast } => {
                            storage.data.dark_mode_brightness = brightness.clamp(70, 115);
                            storage.data.dark_mode_contrast = contrast.clamp(85, 125);
                            let _ = storage.save();
                            apply_dark_mode_to_all_tabs(&tabs, &storage);
                            need_panel = true;
                        }
                        PanelMsg::SetVolumeBooster { enabled, boost, limiter } => {
                            storage.data.volume_boost_enabled = enabled;
                            storage.data.volume_boost_pct = boost.clamp(100, 600);
                            storage.data.volume_boost_limiter = limiter;
                            let _ = storage.save();
                            apply_volume_booster_to_all_tabs(&tabs, &storage);
                            need_panel = true;
                            let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                        }
                        PanelMsg::SetThemeColor { color } => {
                            let clean = if color.is_empty() {
                                String::new()
                            } else if color.starts_with('#') && color.len() == 7 {
                                color
                            } else {
                                storage.data.theme_color.clone()
                            };
                            storage.data.theme_color = clean;
                            let _ = storage.save();
                            let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            sync_open_newtabs(&tabs, &storage, v, custom);
                            need_chrome = true; need_panel = true; need_layout = true;
                            let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                        }
                        PanelMsg::OpenWelcomePage => {
                            open_panel = None; panel_offset = None;
                            let id = next_tab_id; next_tab_id += 1;
                            let tab = build_tab(
                                &window, &mut web_context, id, WELCOME_URL,
                                adblock.clone(), downloader.clone(), newtab_data.clone(), media.clone(), &extensions_dir,
                                cached_extensions.clone(), &storage, proxy.clone(),
                            );
                            tabs.insert(id, tab); tab_order.push(id); active_tab_id = id;
                            need_layout = true; need_chrome = true;
                        }
                        PanelMsg::ImportBrowserData { browser_id, bookmarks, history } => {
                            if let Some(browser) = detected_browsers.iter().find(|b| b.id == browser_id).cloned() {
                                let (bms, hist, err) = importer::read_browser_data(&browser, bookmarks, history);
                                let (ba, ha) = storage.import_bookmarks_and_history(bms, hist);
                                import_status = if let Some(e) = err {
                                    format!("Imported {ba} bookmarks & {ha} history from {} ({e})", browser.name)
                                } else {
                                    format!("Imported {ba} bookmarks & {ha} history from {}!", browser.name)
                                };
                                need_panel = true; need_chrome = true;
                            }
                        }
                        PanelMsg::ImportBookmarksHtml => {
                            let p = proxy.clone();
                            std::thread::spawn(move || {
                                #[cfg(target_os = "windows")]
                                {
                                    use std::os::windows::process::CommandExt;
                                    let ps = "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.OpenFileDialog; $f.Filter = 'HTML Bookmarks (*.html;*.htm)|*.html;*.htm'; $f.Title = 'Select exported bookmarks.html'; if ($f.ShowDialog() -eq 'OK') { [Console]::Out.Write($f.FileName) }";
                                    if let Ok(out) = std::process::Command::new("powershell")
                                        .args(["-NoProfile", "-Sta", "-Command", ps])
                                        .creation_flags(0x0800_0000)
                                        .output()
                                    {
                                        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                                        if !s.is_empty() {
                                            let _ = p.send_event(UserEvent::ImportHtmlPicked(s));
                                        }
                                    }
                                }
                            });
                        }
                        PanelMsg::ToggleDarkModeHost { domain } => {
                            let clean = domain.trim().to_ascii_lowercase().trim_start_matches("www.").to_string();
                            if !clean.is_empty() {
                                if let Some(pos) = storage.data.dark_mode_disabled_hosts.iter().position(|d| d == &clean) {
                                    storage.data.dark_mode_disabled_hosts.remove(pos);
                                } else {
                                    storage.data.dark_mode_disabled_hosts.push(clean);
                                }
                                let _ = storage.save();
                                apply_dark_mode_to_all_tabs(&tabs, &storage);
                                need_panel = true;
                            }
                        }
                        PanelMsg::SetSidebarSide { side } => {
                            let next_side = normalized_sidebar_side(&side).to_string();
                            if storage.data.sidebar_side != next_side {
                                storage.data.sidebar_side = next_side;
                                sidebar_peeking = false; let _ = storage.save();
                                need_layout = true; need_chrome = true; need_panel = true;
                            }
                        }
                        PanelMsg::SetAccentMode { mode } => {
                            let clean = match mode.as_str() { "custom" => "custom", "off" => "off", _ => "wallpaper" };
                            storage.data.accent_mode = clean.to_string();
                            let _ = storage.save();
                            let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            sync_open_newtabs(&tabs, &storage, v, custom);
                            need_panel = true;
                            let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                        }
                        PanelMsg::SetAccentColor { color } => {
                            if color.starts_with('#') && color.len() == 7 {
                                storage.data.accent_color = color;
                                let _ = storage.save();
                                let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                                refresh_newtab_shared(&storage, &newtab_data, custom);
                                sync_open_newtabs(&tabs, &storage, v, custom);
                                need_panel = true;
                                let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                                sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                            }
                        }
                        PanelMsg::SetPinChrome { enabled } => {
                            storage.data.pin_chrome = enabled;
                            let _ = storage.save();
                            if enabled {
                                topbar_visible = true;
                                winctl_visible = true;
                            }
                            need_chrome = true; need_panel = true; need_layout = true;
                        }
                        PanelMsg::SetWallpaperAccent { color } => {
                            if color.starts_with('#') && color.len() == 7 && storage.data.wallpaper_accent_color != color {
                                storage.data.wallpaper_accent_color = color;
                                let _ = storage.save();
                                need_panel = true;
                                let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                                sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                            }
                        }
                        PanelMsg::SetReducedMotion { enabled } => {
                            storage.data.reduced_motion = enabled; let _ = storage.save();
                            let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            sync_open_newtabs(&tabs, &storage, v, custom);
                            need_chrome = true; need_panel = true;
                        }
                        PanelMsg::SetCustomWallpaper { ext, data_b64 } => {
                            if let Some(bytes) = decode_base64(&data_b64) {
                                if storage.save_custom_wallpaper(&ext, &bytes).is_ok() {
                                    let mime = match ext.to_ascii_lowercase().as_str() {
                                        "png" => "image/png", "webp" => "image/webp", "gif" => "image/gif", "bmp" => "image/bmp", _ => "image/jpeg",
                                    };
                                    if let Ok(mut g) = media.lock() {
                                        g.wp_version = g.wp_version.wrapping_add(1);
                                        g.wp_bytes = Arc::new(bytes); g.wp_mime = mime; g.has_custom_wp = true;
                                        refresh_newtab_shared(&storage, &newtab_data, true);
                                        sync_open_newtabs(&tabs, &storage, g.wp_version, true);
                                    }
                                    need_panel = true;
                                }
                            }
                        }
                        PanelMsg::ResetWallpaper => {
                            storage.clear_custom_wallpaper();
                            if let Ok(mut g) = media.lock() {
                                g.wp_version = g.wp_version.wrapping_add(1);
                                g.wp_bytes = Arc::new(WALLPAPER_JPG.to_vec()); g.wp_mime = "image/jpeg"; g.has_custom_wp = false;
                                refresh_newtab_shared(&storage, &newtab_data, false);
                                sync_open_newtabs(&tabs, &storage, g.wp_version, false);
                            }
                            need_panel = true;
                        }
                        PanelMsg::UpdateHomeConfig { patch } => {
                            apply_home_patch(&mut storage.data.home_config, patch);
                            let _ = storage.save();
                            let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            sync_open_newtabs(&tabs, &storage, v, custom);
                            need_panel = true;
                        }
                        PanelMsg::AddHomeShortcut { title, url, color } => {
                            storage.add_home_shortcut(&title, &url, &color);
                            let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            sync_open_newtabs(&tabs, &storage, v, custom);
                            need_panel = true;
                        }
                        PanelMsg::RemoveHomeShortcut { url } => {
                            storage.remove_home_shortcut(&url);
                            let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            sync_open_newtabs(&tabs, &storage, v, custom);
                            need_panel = true;
                        }
                        PanelMsg::ResetHomeShortcuts => {
                            storage.reset_home_shortcuts();
                            let (v, custom) = media.lock().map(|g| (g.wp_version, g.has_custom_wp)).unwrap_or((0, false));
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            sync_open_newtabs(&tabs, &storage, v, custom);
                            need_panel = true;
                        }
                        PanelMsg::InstallDlTools => {
                            let p = proxy.clone();
                            downloader.install_tools(move || { let _ = p.send_event(UserEvent::DownloaderUpdate); });
                        }
                        PanelMsg::DownloadMedia { url, mode } => {
                            let p = proxy.clone();
                            downloader.start_download(url, mode, move || { let _ = p.send_event(UserEvent::DownloaderUpdate); });
                        }
                        PanelMsg::OpenDownloadsDir => downloader.open_downloads_folder(),
                        PanelMsg::PickDownloadDir => {
                            let p = proxy.clone();
                            std::thread::spawn(move || {
                                #[cfg(target_os = "windows")]
                                {
                                    use std::os::windows::process::CommandExt;
                                    let ps = "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = 'Select Downloads folder for Sequoia'; if ($f.ShowDialog() -eq 'OK') { [Console]::Out.Write($f.SelectedPath) }";
                                    if let Ok(out) = std::process::Command::new("powershell")
                                        .args(["-NoProfile", "-Sta", "-Command", ps])
                                        .creation_flags(0x0800_0000)
                                        .output()
                                    {
                                        let picked = String::from_utf8_lossy(&out.stdout).trim().to_string();
                                        if !picked.is_empty() {
                                            let _ = p.send_event(UserEvent::DownloadDirPicked(picked));
                                        }
                                    }
                                }
                            });
                        }
                        PanelMsg::ResetDownloadDir => {
                            downloader.set_output_dir(None);
                            storage.data.download_dir.clear();
                            let _ = storage.save();
                            need_panel = true;
                            let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &list);
                        }
                        PanelMsg::OpenExtensionsDir => {
                            #[cfg(target_os = "windows")]
                            { let _ = std::process::Command::new("explorer.exe").arg(&extensions_dir).spawn(); }
                        }
                        PanelMsg::OpenExtensionsPage => {
                            open_panel = None; panel_offset = None;
                            if let Some((&id, _)) = tabs.iter().find(|(_, t)| is_extensions_url(&t.url)) {
                                active_tab_id = id;
                            } else {
                                let id = next_tab_id; next_tab_id += 1;
                                let tab = build_tab(
                                    &window, &mut web_context, id, EXTENSIONS_URL,
                                    adblock.clone(), downloader.clone(), newtab_data.clone(), media.clone(), &extensions_dir,
                                    cached_extensions.clone(), &storage, proxy.clone(),
                                );
                                tabs.insert(id, tab); tab_order.push(id); active_tab_id = id;
                            }
                            need_layout = true; need_chrome = true;
                        }
                    },
                    UserEvent::Content(msg) => match msg {
                        ContentMsg::NewTab => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::NewTab)); }
                        ContentMsg::CloseActiveTab => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::CloseTab { id: active_tab_id })); }
                        ContentMsg::FocusAddress => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::ShowTopbarFocus)); }
                        ContentMsg::ToggleSidebar => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::ToggleSidebar)); }
                        ContentMsg::Reload => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::Reload)); }
                        ContentMsg::GoBack => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::GoBack)); }
                        ContentMsg::GoForward => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::GoForward)); }
                        ContentMsg::ToggleBookmark => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::ToggleBookmark)); }
                        ContentMsg::TogglePanel { panel } => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::TogglePanel { panel })); }
                        ContentMsg::RemoveHomeShortcut { url } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::RemoveHomeShortcut { url })); }
                        ContentMsg::SetAdblockEnabled { enabled } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::SetAdblockEnabled { enabled })); }
                        ContentMsg::SetDarkModeSites { enabled } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::SetDarkModeSites { enabled })); }
                        ContentMsg::SetVolumeBooster { enabled, boost, limiter } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::SetVolumeBooster { enabled, boost, limiter })); }
                        ContentMsg::SetThemeColor { color } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::SetThemeColor { color })); }
                        ContentMsg::SetSidebarSide { side } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::SetSidebarSide { side })); }
                        ContentMsg::SetSearchEngine { engine } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::SetSearchEngine { engine })); }
                        ContentMsg::SetClock24h { enabled } => {
                            storage.data.home_config.clock_24h = enabled;
                            let _ = storage.save();
                            let custom = media.lock().map(|g| g.has_custom_wp).unwrap_or(false);
                            refresh_newtab_shared(&storage, &newtab_data, custom);
                            need_panel = true;
                        }
                        ContentMsg::CompleteOnboarding => {
                            storage.data.onboarding_done = true;
                            let _ = storage.save();
                            if let Some(tab) = tabs.get(&active_tab_id) {
                                let _ = tab.webview.load_url(NEWTAB_URL);
                            }
                            need_chrome = true;
                        }
                        ContentMsg::InstallDlTools => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::InstallDlTools)); }
                        ContentMsg::DownloadMedia { url, mode } => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::DownloadMedia { url, mode })); }
                        ContentMsg::OpenDownloadsDir => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::OpenDownloadsDir)); }
                        ContentMsg::PickDownloadDir => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::PickDownloadDir)); }
                        ContentMsg::ResetDownloadDir => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::ResetDownloadDir)); }
                        ContentMsg::OpenExtensionsDir => { let _ = proxy.send_event(UserEvent::Panel(PanelMsg::OpenExtensionsDir)); }
                        ContentMsg::RefreshExtensions => {
                            let fresh = list_unpacked_extensions(&extensions_dir);
                            if let Ok(mut g) = cached_extensions.lock() { *g = fresh.clone(); }
                            sync_open_ext_pages(&tabs, &adblock, &downloader, &storage, &extensions_dir, &fresh);
                            need_panel = true;
                        }
                        ContentMsg::OpenUrlNewTab { url } => { let _ = proxy.send_event(UserEvent::NewWindow(url)); }
                        ContentMsg::ResizeWindow { dir } => {
                            if !window.is_maximized() && !is_fullscreen && win_webview::cursor_on_window_edge(&window, &dir) {
                                let rd = match dir.as_str() {
                                    "East" => Some(ResizeDirection::East),
                                    "West" => Some(ResizeDirection::West),
                                    "North" => Some(ResizeDirection::North),
                                    "South" => Some(ResizeDirection::South),
                                    "NorthEast" => Some(ResizeDirection::NorthEast),
                                    "NorthWest" => Some(ResizeDirection::NorthWest),
                                    "SouthEast" => Some(ResizeDirection::SouthEast),
                                    "SouthWest" => Some(ResizeDirection::SouthWest),
                                    _ => None,
                                };
                                if let Some(d) = rd {
                                    let _ = window.drag_resize_window(d);
                                }
                            }
                        }
                        ContentMsg::CycleTab { forward } => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::CycleTab { forward })); }
                        ContentMsg::SwitchTabIndex { index } => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::SwitchTabIndex { index })); }
                        ContentMsg::ClosePanel => { let _ = proxy.send_event(UserEvent::Sidebar(SidebarMsg::ClosePanel)); }
                    },
                    UserEvent::NewWindow(url) => {
                        let id = next_tab_id; next_tab_id += 1;
                        let tab = build_tab(
                            &window, &mut web_context, id, &url,
                            adblock.clone(), downloader.clone(), newtab_data.clone(), media.clone(), &extensions_dir,
                            cached_extensions.clone(), &storage, proxy.clone(),
                        );
                        tabs.insert(id, tab); tab_order.push(id); active_tab_id = id;
                        need_layout = true; need_chrome = true; need_panel = true;
                    }
                    UserEvent::TitleChanged(tab_id, title) => {
                        if let Some(t) = tabs.get_mut(&tab_id) {
                            t.title = if title.trim().is_empty() {
                                if is_newtab_url(&t.url) { "New Tab".to_string() }
                                else if is_extensions_url(&t.url) { "Extensions".to_string() }
                                else if is_welcome_url(&t.url) { "Welcome".to_string() }
                                else { extract_host(&t.url).unwrap_or_else(|| "New Tab".to_string()) }
                            } else { title.clone() };
                            if !is_newtab_url(&t.url) && !is_extensions_url(&t.url) { storage.update_history_title(&t.url, &t.title); }
                            if tab_id == active_tab_id { window.set_title(&format!("{} — Sequoia", t.title)); }
                            need_chrome = true;
                            if open_panel == Some(SidePanel::History) { need_panel = true; }
                        }
                    }
                    UserEvent::PageLoadStarted(tab_id, url) => {
                        if let Some(t) = tabs.get_mut(&tab_id) {
                            if extract_host(&url) != extract_host(&t.url) { adblock.reset_tab_count(tab_id); }
                            t.url = url.clone(); t.is_loading = !is_newtab_url(&url) && !is_extensions_url(&url);
                            adblock.set_tab_host(tab_id, &url);
                            if is_newtab_url(&url) { t.title = "New Tab".to_string(); }
                            else if is_extensions_url(&url) { t.title = "Extensions".to_string(); }
                            else if is_welcome_url(&url) { t.title = "Welcome".to_string(); }
                            need_chrome = true; need_layout = true;
                        }
                    }
                    UserEvent::PageLoadFinished(tab_id, url) => {
                        if let Some(t) = tabs.get_mut(&tab_id) {
                            let (src, back, fwd) = win_webview::nav_state(&t.webview);
                            let final_url = if !src.is_empty() { src } else { url };
                            t.url = final_url.clone(); t.is_loading = false;
                            t.can_go_back = back; t.can_go_forward = fwd;
                            adblock.set_tab_host(tab_id, &final_url);
                            if is_newtab_url(&final_url) { t.title = "New Tab".to_string(); }
                            else if is_extensions_url(&final_url) { t.title = "Extensions".to_string(); }
                            else if is_welcome_url(&final_url) { t.title = "Welcome".to_string(); }
                            else { storage.record_history(&t.title, &final_url); }
                            if tab_id == active_tab_id {
                                let wt = if is_newtab_url(&final_url) { "Sequoia".to_string() } else { format!("{} — Sequoia", t.title) };
                                window.set_title(&wt);
                            }
                            need_chrome = true; need_layout = true;
                        }
                    }
                    UserEvent::HistoryChanged(tab_id) => {
                        if let Some(t) = tabs.get_mut(&tab_id) {
                            let (src, back, fwd) = win_webview::nav_state(&t.webview);
                            if !src.is_empty() {
                                t.url = src.clone(); adblock.set_tab_host(tab_id, &src);
                                if !is_newtab_url(&src) { storage.record_history(&t.title, &src); }
                            }
                            t.can_go_back = back; t.can_go_forward = fwd;
                            need_chrome = true; need_layout = true;
                        }
                    }
                    UserEvent::BlockedHit(tab_id) => {
                        if tab_id == active_tab_id { need_chrome = true; }
                        if open_panel == Some(SidePanel::Adblock) { need_panel = true; }
                    }
                }
            }
            _ => {}
        }

        // Native Win32 cursor hit-testing across main window + all overlay windows
        if !sidebar_resizing && !is_fullscreen && !window.is_minimized() {
            let overlays = [&topbar_win, &winctl_win, &menu_win, &panel_win];
            if let Some((cx, cy)) = win_webview::cursor_in_app(&window, &overlays) {
                let (w, h) = window_logical_size(&window);
                if cx >= 0.0 && cy >= 0.0 && cx <= w && cy <= h {
                    let (_, _, sb_w, is_right) = content_bounds(w, &storage);
                    let (bar_x, bar_w) = topbar_geometry(w, &storage);

                    let in_top_show = cy <= 22.0 && cx >= bar_x - 24.0 && cx <= bar_x + bar_w + 24.0;
                    let keep_bottom = 10.0 + TOPBAR_H + dropdown_win_h + 24.0;
                    let in_top_keep = cy <= keep_bottom && cx >= bar_x - 36.0 && cx <= bar_x + bar_w + 36.0;
                    if in_top_show {
                        topbar_visible = true;
                    } else if topbar_visible && !topbar_focused && !in_top_keep {
                        topbar_visible = false;
                        dropdown_target_h = 0.0;
                    }

                    let in_ctl_show = cy <= 28.0 && cx >= w - WINCTL_WIN_W - 20.0;
                    let in_ctl_keep = cy <= WINCTL_WIN_H + 14.0 && cx >= w - WINCTL_WIN_W - 32.0;
                    winctl_visible = in_ctl_show || (winctl_visible && in_ctl_keep);

                    if storage.data.sidebar_collapsed {
                        if is_right {
                            if cx >= w - 10.0 { sidebar_peeking = true; }
                            else if sidebar_peeking && cx < w - sb_w - 16.0 { sidebar_peeking = false; }
                        } else if cx <= 10.0 { sidebar_peeking = true; }
                        else if sidebar_peeking && cx > sb_w + 16.0 { sidebar_peeking = false; }
                    }
                } else if !topbar_focused {
                    topbar_visible = false; dropdown_target_h = 0.0; winctl_visible = false; sidebar_peeking = false;
                }
            }
        }

        // Smooth CSS-driven open/close with delayed hide so OUT animations finish cleanly!
        let now = Instant::now();
        let topbar_want = (storage.data.pin_chrome || topbar_visible || topbar_focused) && !is_fullscreen;
        if topbar_want != topbar_open_sent {
            topbar_open_sent = topbar_want;
            if topbar_want {
                topbar_hide_at = None;
                let (w, _) = window_logical_size(&window);
                let (bar_x, bar_w) = topbar_geometry(w, &storage);
                place_overlay(&window, &topbar_win, (bar_x - TOPBAR_PAD_X).max(0.0), 0.0, bar_w + TOPBAR_PAD_X * 2.0, TOPBAR_COMPACT_H + dropdown_win_h.max(0.0));
                topbar_win.set_visible(true);
                let _ = topbar.evaluate_script("window.__TOPBAR_SET_OPEN__ && window.__TOPBAR_SET_OPEN__(true);");
            } else {
                let wait_ms = if storage.data.reduced_motion { 0 } else { 440 };
                topbar_hide_at = Some(now + Duration::from_millis(wait_ms));
                let _ = topbar.evaluate_script("window.__TOPBAR_SET_OPEN__ && window.__TOPBAR_SET_OPEN__(false);");
            }
        }
        if let Some(deadline) = topbar_hide_at {
            if now >= deadline {
                topbar_hide_at = None;
                topbar_win.set_visible(false);
                need_layout = true;
            }
        }

        let winctl_want = (storage.data.pin_chrome || winctl_visible || menu_open || open_panel.is_some()) && !is_fullscreen;
        if winctl_want != winctl_open_sent {
            winctl_open_sent = winctl_want;
            if winctl_want {
                winctl_hide_at = None;
                let (w, _) = window_logical_size(&window);
                place_overlay(&window, &winctl_win, (w - WINCTL_WIN_W).max(0.0), 0.0, WINCTL_WIN_W, WINCTL_WIN_H);
                winctl_win.set_visible(true);
                let _ = winctl.evaluate_script("window.__WINCTL_SET_OPEN__ && window.__WINCTL_SET_OPEN__(true);");
            } else {
                let wait_ms = if storage.data.reduced_motion { 0 } else { 260 };
                winctl_hide_at = Some(now + Duration::from_millis(wait_ms));
                let _ = winctl.evaluate_script("window.__WINCTL_SET_OPEN__ && window.__WINCTL_SET_OPEN__(false);");
            }
        }
        if let Some(deadline) = winctl_hide_at {
            if now >= deadline {
                winctl_hide_at = None;
                winctl_win.set_visible(false);
                need_layout = true;
            }
        }

        let dt = now.duration_since(last_tick).as_secs_f64().clamp(0.001, 0.025);
        last_tick = now;
        let sidebar_target = if (!storage.data.sidebar_collapsed || sidebar_peeking) && !is_fullscreen { 1.0 } else { 0.0 };
        let dd_target = if topbar_want { dropdown_target_h } else { 0.0 };

        // Ultra-snappy, silky spring slide!
        let sb_moved = if storage.data.reduced_motion {
            let changed = (sidebar_chan.pos - sidebar_target).abs() > 0.001;
            sidebar_chan.pos = sidebar_target; sidebar_chan.vel = 0.0; changed
        } else {
            sidebar_chan.step(sidebar_target, dt, 920.0, 58.0)
        };

        // Single-stage smooth search dropdown: grow overlay HWND immediately (so CSS animates at
        // full GPU 144Hz with zero per-frame HWND resize stutter!), shrink after CSS collapse finishes.
        let mut dd_moved = false;
        if dd_target > dropdown_win_h + 0.5 {
            dropdown_win_h = dd_target;
            dropdown_shrink_at = None;
            dd_moved = true;
        } else if dd_target < dropdown_win_h - 0.5 {
            if dropdown_shrink_at.is_none() {
                let wait_ms = if storage.data.reduced_motion { 0 } else { 460 };
                dropdown_shrink_at = Some(now + Duration::from_millis(wait_ms));
            }
            if let Some(deadline) = dropdown_shrink_at {
                if now >= deadline {
                    dropdown_win_h = dd_target;
                    dropdown_shrink_at = None;
                    dd_moved = true;
                }
            }
        } else {
            dropdown_shrink_at = None;
        }

        let topbar_shown = topbar_open_sent || topbar_hide_at.is_some();
        let winctl_shown = winctl_open_sent || winctl_hide_at.is_some();

        if need_layout || dd_moved {
            layout_all(
                &window, &sidebar, &topbar_win, &winctl_win, &winctl, &menu_win, &panel_win,
                &tabs, active_tab_id, open_panel, panel_offset, &storage,
                sidebar_chan.pos, topbar_shown, dropdown_win_h, winctl_shown, menu_open, is_fullscreen,
            );
        } else if sb_moved {
            // Slide ONLY the sidebar view during animation — zero YouTube HWND resize or JS IPC spam!
            let (w, h) = window_logical_size(&window);
            let sb_w = storage.data.sidebar_width;
            let is_right = storage.data.sidebar_side == "right";
            let sx = if is_right { w - sidebar_chan.pos * sb_w } else { (sidebar_chan.pos - 1.0) * sb_w };
            if sidebar_chan.pos > 0.01 || !storage.data.sidebar_collapsed {
                let _ = sidebar.set_bounds(rect(sx, 0.0, sb_w, h));
                let _ = sidebar.set_visible(true);
                win_webview::bring_to_top(&sidebar);
            } else {
                let _ = sidebar.set_visible(false);
            }
        }
        if need_chrome {
            sync_chrome_views(&sidebar, &topbar, &menu, &tabs, &tab_order, active_tab_id, &storage, &adblock, open_panel);
        }
        if need_panel {
            if let Ok(m) = media.lock() {
                let list = cached_extensions.lock().map(|g| g.clone()).unwrap_or_default();
                sync_panel(
                    &panel, open_panel, &tabs, active_tab_id, &storage, &adblock,
                    &downloader, &extensions_dir, &list, &m, &detected_browsers, &import_status,
                );
            }
        }

        let waiting_hide = topbar_hide_at.is_some() || winctl_hide_at.is_some() || dropdown_shrink_at.is_some();
        if sidebar_chan.moving(sidebar_target) || waiting_hide {
            *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(12));
        } else {
            // 24ms idle edge polling = instant sidebar & search bar hover response with near-zero CPU!
            *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(24));
        }
    });
}
