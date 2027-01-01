use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_HISTORY_ENTRIES: usize = 500;

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
    pub visit_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Essential {
    pub title: String,
    pub url: String,
    pub color: String,
    pub short: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeConfig {
    pub show_clock: bool,
    pub clock_24h: bool,
    pub show_seconds: bool,
    pub show_date: bool,
    pub clock_size: u32,
    pub clock_pill: bool,
    pub clock_pill_alpha: u32,
    pub clock_weight: u32,
    pub clock_color: String,
    pub greeting: String,
    pub show_shortcuts: bool,
    pub shortcuts: Vec<Essential>,
    pub wallpaper_dim: u32,
}

impl Default for HomeConfig {
    fn default() -> Self {
        Self {
            show_clock: true,
            clock_24h: false,
            show_seconds: false,
            show_date: false,
            clock_size: 100,
            clock_pill: true,
            clock_pill_alpha: 56,
            clock_weight: 400,
            clock_color: "#ffffff".to_string(),
            greeting: String::new(),
            show_shortcuts: true,
            shortcuts: default_essentials(),
            wallpaper_dim: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedData {
    pub bookmarks: Vec<Bookmark>,
    #[serde(default = "default_essentials")]
    pub essentials: Vec<Essential>,
    pub home_config: HomeConfig,
    pub history: Vec<HistoryEntry>,
    pub adblock_enabled: bool,
    pub custom_block_domains: Vec<String>,
    pub allowlisted_domains: Vec<String>,
    pub search_engine: String,
    pub dark_mode_sites: bool,
    #[serde(default)]
    pub dark_mode_disabled_hosts: Vec<String>,
    #[serde(default = "default_dark_pct")]
    pub dark_mode_brightness: u32,
    #[serde(default = "default_dark_pct")]
    pub dark_mode_contrast: u32,
    #[serde(default)]
    pub volume_boost_enabled: bool,
    #[serde(default = "default_volume_pct")]
    pub volume_boost_pct: u32,
    #[serde(default = "default_true")]
    pub volume_boost_limiter: bool,
    #[serde(default)]
    pub onboarding_done: bool,
    #[serde(default)]
    pub theme_color: String, // "" = default Obsidian, or "#rrggbb"
    #[serde(default)]
    pub download_dir: String, // "" = default Downloads\Sequoia
    #[serde(default)]
    pub pin_chrome: bool, // true = keep search bar + window controls permanently visible
    #[serde(default = "default_startup_mode")]
    pub startup_mode: String, // "start_new" | "continue" | "selected"
    #[serde(default)]
    pub startup_urls: Vec<String>,
    #[serde(default)]
    pub last_session_urls: Vec<String>,
    #[serde(default)]
    pub last_session_active: usize,
    #[serde(default)]
    pub dismissed_suggestions: Vec<String>,
    #[serde(default = "default_accent_mode")]
    pub accent_mode: String, // "wallpaper" | "custom" | "off"
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    #[serde(default = "default_accent_color")]
    pub wallpaper_accent_color: String,
    pub glass_enabled: bool,
    pub glass_blur: u32,
    pub glass_alpha: u32,
    pub reduced_motion: bool,
    pub sidebar_collapsed: bool,
    pub sidebar_width: f64,
    #[serde(default = "default_sidebar_side")]
    pub sidebar_side: String,
    pub custom_wallpaper_file: Option<String>,
    pub next_bookmark_id: u64,
}

fn default_sidebar_side() -> String {
    "left".to_string()
}

fn default_startup_mode() -> String {
    "start_new".to_string()
}

fn default_dark_pct() -> u32 {
    100
}

fn default_volume_pct() -> u32 {
    100
}

fn default_true() -> bool {
    true
}

fn default_accent_mode() -> String {
    "wallpaper".to_string()
}

fn default_accent_color() -> String {
    "#3b82f6".to_string()
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            bookmarks: vec![
                Bookmark {
                    id: 1,
                    title: "Rust Language".to_string(),
                    url: "https://www.rust-lang.org/".to_string(),
                    created_at: now_unix(),
                },
                Bookmark {
                    id: 2,
                    title: "GitHub".to_string(),
                    url: "https://github.com/".to_string(),
                    created_at: now_unix(),
                },
                Bookmark {
                    id: 3,
                    title: "Hacker News".to_string(),
                    url: "https://news.ycombinator.com/".to_string(),
                    created_at: now_unix(),
                },
            ],
            essentials: default_essentials(),
            home_config: HomeConfig::default(),
            history: Vec::new(),
            adblock_enabled: true,
            custom_block_domains: Vec::new(),
            allowlisted_domains: Vec::new(),
            search_engine: "duckduckgo".to_string(),
            dark_mode_sites: true,
            dark_mode_disabled_hosts: Vec::new(),
            dark_mode_brightness: 100,
            dark_mode_contrast: 100,
            volume_boost_enabled: false,
            volume_boost_pct: 100,
            volume_boost_limiter: true,
            onboarding_done: false,
            theme_color: String::new(),
            download_dir: String::new(),
            pin_chrome: false,
            startup_mode: "start_new".to_string(),
            startup_urls: Vec::new(),
            last_session_urls: Vec::new(),
            last_session_active: 0,
            dismissed_suggestions: Vec::new(),
            accent_mode: "wallpaper".to_string(),
            accent_color: "#3b82f6".to_string(),
            wallpaper_accent_color: "#3b82f6".to_string(),
            glass_enabled: true,
            glass_blur: 16,
            glass_alpha: 44,
            reduced_motion: false,
            sidebar_collapsed: false,
            sidebar_width: 236.0,
            sidebar_side: "left".to_string(),
            custom_wallpaper_file: None,
            next_bookmark_id: 4,
        }
    }
}

pub struct Storage {
    pub data_dir: PathBuf,
    file_path: PathBuf,
    pub data: PersistedData,
}

impl Storage {
    pub fn load() -> Self {
        let cfg_root = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        let data_dir = cfg_root.join("Sequoia");
        let _ = fs::create_dir_all(&data_dir);
        let file_path = data_dir.join("data.json");

        // Seamlessly migrate previous RustBrowser data on first Sequoia launch
        if !file_path.exists() {
            let legacy_dir = cfg_root.join("RustBrowser");
            let legacy_file = legacy_dir.join("data.json");
            if legacy_file.exists() {
                let _ = fs::copy(&legacy_file, &file_path);
            }
            if let Ok(entries) = fs::read_dir(&legacy_dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    if name.to_string_lossy().starts_with("custom_wallpaper.") {
                        let dest = data_dir.join(name);
                        if !dest.exists() {
                            let _ = fs::copy(entry.path(), dest);
                        }
                    }
                }
            }
            let legacy_ext = legacy_dir.join("extensions");
            let new_ext = data_dir.join("extensions");
            if legacy_ext.is_dir() && !new_ext.exists() {
                let _ = fs::create_dir_all(&new_ext);
                if let Ok(entries) = fs::read_dir(&legacy_ext) {
                    for entry in entries.flatten() {
                        let dest = new_ext.join(entry.file_name());
                        if !dest.exists() {
                            let _ = fs::rename(entry.path(), dest);
                        }
                    }
                }
            }
        }

        let mut data = match fs::read_to_string(&file_path) {
            Ok(raw) => serde_json::from_str::<PersistedData>(&raw).unwrap_or_default(),
            Err(_) => PersistedData::default(),
        };
        if data.essentials.is_empty() {
            data.essentials = default_essentials();
        }

        let storage = Self {
            data_dir,
            file_path,
            data,
        };
        let _ = storage.save();
        storage
    }

    pub fn file_path(&self) -> &Path {
        &self.file_path
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.data)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp_path = self.file_path.with_extension("json.tmp");
        fs::write(&tmp_path, json)?;
        fs::rename(tmp_path, &self.file_path)?;
        Ok(())
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        let normalized = url.trim_end_matches('/');
        self.data
            .bookmarks
            .iter()
            .any(|b| b.url.trim_end_matches('/') == normalized)
    }

    pub fn toggle_bookmark(&mut self, title: &str, url: &str) -> bool {
        if url.is_empty() || !url.starts_with("http") {
            return false;
        }
        let normalized = url.trim_end_matches('/');
        if let Some(pos) = self
            .data
            .bookmarks
            .iter()
            .position(|b| b.url.trim_end_matches('/') == normalized)
        {
            self.data.bookmarks.remove(pos);
            let _ = self.save();
            false
        } else {
            let id = self.data.next_bookmark_id;
            self.data.next_bookmark_id += 1;
            let clean_title = if title.trim().is_empty() {
                url.to_string()
            } else {
                title.trim().to_string()
            };
            self.data.bookmarks.insert(
                0,
                Bookmark {
                    id,
                    title: clean_title,
                    url: url.to_string(),
                    created_at: now_unix(),
                },
            );
            let _ = self.save();
            true
        }
    }

    pub fn remove_bookmark(&mut self, id: u64) {
        self.data.bookmarks.retain(|b| b.id != id);
        let _ = self.save();
    }

    pub fn import_bookmarks_and_history(
        &mut self,
        bms: Vec<crate::importer::ImportedBookmark>,
        hist: Vec<crate::importer::ImportedHistory>,
    ) -> (usize, usize) {
        use std::collections::HashSet;
        let mut bm_seen: HashSet<String> = self
            .data
            .bookmarks
            .iter()
            .map(|b| b.url.trim_end_matches('/').to_ascii_lowercase())
            .collect();
        let mut bm_added = 0usize;
        let now = now_unix();
        for b in bms {
            let key = b.url.trim_end_matches('/').to_ascii_lowercase();
            if key.is_empty() || !bm_seen.insert(key) {
                continue;
            }
            let id = self.data.next_bookmark_id;
            self.data.next_bookmark_id += 1;
            let title = if b.title.trim().is_empty() { b.url.clone() } else { b.title.trim().to_string() };
            self.data.bookmarks.push(Bookmark {
                id,
                title,
                url: b.url,
                created_at: now,
            });
            bm_added += 1;
        }

        let mut h_seen: HashSet<String> = self
            .data
            .history
            .iter()
            .map(|h| h.url.trim_end_matches('/').to_ascii_lowercase())
            .collect();
        let mut h_added = 0usize;
        for h in hist {
            if self.data.history.len() >= MAX_HISTORY_ENTRIES {
                break;
            }
            let key = h.url.trim_end_matches('/').to_ascii_lowercase();
            if key.is_empty() || h.url.contains("rustbrowser.localhost") || !h_seen.insert(key) {
                continue;
            }
            let title = if h.title.trim().is_empty() { h.url.clone() } else { h.title.trim().to_string() };
            self.data.history.push(HistoryEntry {
                title,
                url: h.url,
                visited_at: now,
                visit_count: h.visit_count.max(1),
            });
            h_added += 1;
        }

        if bm_added > 0 || h_added > 0 {
            let _ = self.save();
        }
        (bm_added, h_added)
    }

    pub fn record_history(&mut self, title: &str, url: &str) {
        if url.is_empty() || !url.starts_with("http") {
            return;
        }
        if url.contains("rustbrowser.localhost") {
            return;
        }

        let now = now_unix();
        let clean_title = if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        };

        if let Some(pos) = self.data.history.iter().position(|h| h.url == url) {
            let mut entry = self.data.history.remove(pos);
            if !title.trim().is_empty() && title != url {
                entry.title = clean_title;
            }
            // Don't double-increment count for near-duplicate updates within 3 seconds
            if now.saturating_sub(entry.visited_at) > 3 {
                entry.visit_count = entry.visit_count.saturating_add(1);
            }
            entry.visited_at = now;
            self.data.history.insert(0, entry);
        } else {
            self.data.history.insert(
                0,
                HistoryEntry {
                    title: clean_title,
                    url: url.to_string(),
                    visited_at: now,
                    visit_count: 1,
                },
            );
            if self.data.history.len() > MAX_HISTORY_ENTRIES {
                self.data.history.truncate(MAX_HISTORY_ENTRIES);
            }
        }

        let _ = self.save();
    }

    pub fn update_history_title(&mut self, url: &str, title: &str) {
        if title.trim().is_empty() || !url.starts_with("http") {
            return;
        }
        if let Some(entry) = self.data.history.iter_mut().find(|h| h.url == url) {
            if entry.title != title {
                entry.title = title.trim().to_string();
                let _ = self.save();
            }
        }
    }

    pub fn dismiss_suggestion(&mut self, value: &str) {
        let key = value.trim().to_ascii_lowercase().trim_end_matches('/').to_string();
        if key.is_empty() {
            return;
        }
        if !self.data.dismissed_suggestions.iter().any(|x| x == &key) {
            self.data.dismissed_suggestions.push(key);
            if self.data.dismissed_suggestions.len() > 300 {
                let drain = self.data.dismissed_suggestions.len() - 300;
                self.data.dismissed_suggestions.drain(0..drain);
            }
            let _ = self.save();
        }
    }

    pub fn remove_history(&mut self, url: &str) {
        self.data.history.retain(|h| h.url != url);
        let _ = self.save();
    }

    pub fn clear_history(&mut self) {
        self.data.history.clear();
        let _ = self.save();
    }

    pub fn add_home_shortcut(&mut self, title: &str, url: &str, color: &str) {
        let trimmed_url = url.trim();
        if trimmed_url.is_empty() {
            return;
        }
        let full_url = if trimmed_url.starts_with("http://") || trimmed_url.starts_with("https://") {
            trimmed_url.to_string()
        } else {
            format!("https://{trimmed_url}")
        };
        let norm = full_url.trim_end_matches('/');
        if self.data.home_config.shortcuts.iter().any(|e| e.url.trim_end_matches('/') == norm) {
            return;
        }
        let clean_title = if title.trim().is_empty() {
            full_url
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .trim_start_matches("www.")
                .split('/')
                .next()
                .unwrap_or("Link")
                .to_string()
        } else {
            title.trim().to_string()
        };
        let short = clean_title
            .chars()
            .next()
            .unwrap_or('W')
            .to_ascii_uppercase()
            .to_string();
        let safe_color = if color.trim().starts_with('#') && color.trim().len() >= 4 {
            color.trim().to_string()
        } else {
            "#60a5fa".to_string()
        };
        self.data.home_config.shortcuts.push(Essential {
            title: clean_title,
            url: full_url,
            color: safe_color,
            short,
        });
        let _ = self.save();
    }

    pub fn remove_home_shortcut(&mut self, url: &str) {
        let norm = url.trim_end_matches('/');
        self.data.home_config.shortcuts.retain(|e| e.url.trim_end_matches('/') != norm);
        let _ = self.save();
    }

    pub fn reset_home_shortcuts(&mut self) {
        self.data.home_config.shortcuts = default_essentials();
        let _ = self.save();
    }

    #[allow(dead_code)]
    pub fn add_essential(&mut self, title: &str, url: &str) {
        if !url.starts_with("http") {
            return;
        }
        let norm = url.trim_end_matches('/');
        if self.data.essentials.iter().any(|e| e.url.trim_end_matches('/') == norm) {
            return;
        }
        let short = title
            .trim()
            .chars()
            .next()
            .unwrap_or('W')
            .to_ascii_uppercase()
            .to_string();
        self.data.essentials.push(Essential {
            title: title.trim().to_string(),
            url: url.to_string(),
            color: "#5b8cff".to_string(),
            short,
        });
        let _ = self.save();
    }

    #[allow(dead_code)]
    pub fn remove_essential(&mut self, url: &str) {
        let norm = url.trim_end_matches('/');
        self.data.essentials.retain(|e| e.url.trim_end_matches('/') != norm);
        let _ = self.save();
    }

    pub fn save_custom_wallpaper(&mut self, ext: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
        let safe_ext = match ext.to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => ext.to_ascii_lowercase(),
            _ => "jpg".to_string(),
        };
        let filename = format!("custom_wallpaper.{safe_ext}");
        let dest = self.data_dir.join(&filename);
        fs::write(&dest, bytes)?;
        self.data.custom_wallpaper_file = Some(filename);
        let _ = self.save();
        Ok(dest)
    }

    pub fn clear_custom_wallpaper(&mut self) {
        if let Some(name) = self.data.custom_wallpaper_file.take() {
            let _ = fs::remove_file(self.data_dir.join(name));
        }
        let _ = self.save();
    }

    pub fn custom_wallpaper_bytes(&self) -> Option<(Vec<u8>, &'static str)> {
        let name = self.data.custom_wallpaper_file.as_ref()?;
        let path = self.data_dir.join(name);
        let bytes = fs::read(&path).ok()?;
        let lower = name.to_ascii_lowercase();
        let mime = if lower.ends_with(".png") {
            "image/png"
        } else if lower.ends_with(".webp") {
            "image/webp"
        } else if lower.ends_with(".gif") {
            "image/gif"
        } else if lower.ends_with(".bmp") {
            "image/bmp"
        } else {
            "image/jpeg"
        };
        Some((bytes, mime))
    }
}

pub fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in clean {
        if b == b'=' {
            break;
        }
        let v = val(b)?;
        buf = (buf << 6) | (v as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}

fn default_essentials() -> Vec<Essential> {
    let items = [
        ("GitHub", "https://github.com/", "#e6edf3", "G"),
        ("WhatsApp", "https://web.whatsapp.com/", "#25d366", "W"),
        ("Instagram", "https://www.instagram.com/", "#e1306c", "I"),
        ("YouTube", "https://www.youtube.com/", "#ff0033", "Y"),
        ("Pinterest", "https://www.pinterest.com/", "#e60023", "P"),
        ("Gmail", "https://mail.google.com/", "#ea4335", "M"),
        ("ChatGPT", "https://chatgpt.com/", "#10a37f", "C"),
        ("Reddit", "https://www.reddit.com/", "#ff4500", "R"),
        ("X", "https://x.com/", "#f5f5f7", "X"),
        ("Rust", "https://www.rust-lang.org/", "#f97316", "Rs"),
        ("Hacker News", "https://news.ycombinator.com/", "#ff6600", "HN"),
    ];
    items
        .into_iter()
        .map(|(title, url, color, short)| Essential {
            title: title.to_string(),
            url: url.to_string(),
            color: color.to_string(),
            short: short.to_string(),
        })
        .collect()
}
