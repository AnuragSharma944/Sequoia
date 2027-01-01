use crate::storage::Storage;
use serde::Serialize;
use std::collections::HashSet;
use std::process::{Command, Stdio};
use std::thread;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const POPULAR_SITES: &[(&str, &str)] = &[
    ("YouTube", "https://www.youtube.com/"),
    ("GitHub", "https://github.com/"),
    ("ChatGPT", "https://chatgpt.com/"),
    ("Reddit", "https://www.reddit.com/"),
    ("Google", "https://www.google.com/"),
    ("Gmail", "https://mail.google.com/"),
    ("Instagram", "https://www.instagram.com/"),
    ("WhatsApp Web", "https://web.whatsapp.com/"),
    ("Netflix", "https://www.netflix.com/"),
    ("Udemy", "https://www.udemy.com/"),
    ("Prime Video", "https://www.primevideo.com/"),
    ("Hotstar", "https://www.hotstar.com/"),
    ("Spotify", "https://open.spotify.com/"),
    ("Pinterest", "https://www.pinterest.com/"),
    ("Wikipedia", "https://www.wikipedia.org/"),
    ("Stack Overflow", "https://stackoverflow.com/"),
    ("Hacker News", "https://news.ycombinator.com/"),
    ("Rust Language", "https://www.rust-lang.org/"),
    ("X", "https://x.com/"),
    ("LinkedIn", "https://www.linkedin.com/"),
    ("Discord", "https://discord.com/app"),
    ("Twitch", "https://www.twitch.tv/"),
];

#[derive(Debug, Clone, Serialize)]
pub struct Suggestion {
    pub kind: &'static str, // "search", "url", "bookmark", "history", "shortcut", "site"
    pub title: String,
    pub subtitle: String,
    pub value: String,
}

fn looks_like_url(q: &str) -> bool {
    let t = q.trim();
    if t.is_empty() || t.chars().any(|c| c.is_whitespace()) {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower == "localhost" || lower.starts_with("localhost:") {
        return true;
    }
    if let Some(host) = t.split('/').next() {
        host.contains('.') && !host.starts_with('.') && !host.ends_with('.') && host.len() >= 4
    } else {
        false
    }
}

fn clean_host(url: &str) -> String {
    url.trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/')
        .to_string()
}

/// Instant 0ms local recommendations from bookmarks, history, home shortcuts, and popular sites.
pub fn local_suggestions(query: &str, storage: &Storage, max_total: usize) -> Vec<Suggestion> {
    let trimmed = query.trim();
    let q = trimmed.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let dismissed: HashSet<String> = storage
        .data
        .dismissed_suggestions
        .iter()
        .map(|s| s.to_ascii_lowercase().trim_end_matches('/').to_string())
        .collect();

    let mut push = |kind: &'static str, title: String, subtitle: String, value: String, can_dismiss: bool| {
        if out.len() >= max_total {
            return;
        }
        let key = value.to_ascii_lowercase().trim_end_matches('/').to_string();
        if can_dismiss && dismissed.contains(&key) {
            return;
        }
        if seen.insert(key) {
            out.push(Suggestion { kind, title, subtitle, value });
        }
    };

    if trimmed.is_empty() {
        return out;
    }

    if looks_like_url(trimmed) {
        let val = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            trimmed.to_string()
        } else {
            format!("https://{trimmed}")
        };
        push("url", trimmed.to_string(), "Go to website".to_string(), val, false);
    } else {
        let engine_label = match storage.data.search_engine.as_str() {
            "google" => "Google",
            "brave" => "Brave",
            "bing" => "Bing",
            _ => "DuckDuckGo",
        };
        push("search", trimmed.to_string(), format!("Search with {engine_label}"), trimmed.to_string(), false);
    }

    for b in &storage.data.bookmarks {
        if b.title.to_ascii_lowercase().contains(&q) || b.url.to_ascii_lowercase().contains(&q) {
            push("bookmark", b.title.clone(), clean_host(&b.url), b.url.clone(), true);
        }
    }
    for s in &storage.data.home_config.shortcuts {
        if s.title.to_ascii_lowercase().contains(&q) || s.url.to_ascii_lowercase().contains(&q) {
            push("shortcut", s.title.clone(), clean_host(&s.url), s.url.clone(), true);
        }
    }
    for h in &storage.data.history {
        if h.title.to_ascii_lowercase().contains(&q) || h.url.to_ascii_lowercase().contains(&q) {
            push("history", h.title.clone(), clean_host(&h.url), h.url.clone(), true);
        }
    }
    for &(title, url) in POPULAR_SITES {
        if title.to_ascii_lowercase().contains(&q) || url.to_ascii_lowercase().contains(&q) {
            push("site", title.to_string(), clean_host(url), url.to_string(), true);
        }
    }

    out
}

/// Fetches live search autocomplete recommendations on a background thread (zero console flash, zero new crates).
pub fn fetch_web_suggestions<F>(query: String, on_done: F)
where
    F: FnOnce(Vec<String>) + Send + 'static,
{
    let trimmed = query.trim().to_string();
    if trimmed.len() < 2 || looks_like_url(&trimmed) {
        on_done(Vec::new());
        return;
    }

    thread::spawn(move || {
        let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
        let endpoint = format!(
            "https://suggestqueries.google.com/complete/search?client=firefox&q={encoded}"
        );

        let mut cmd = Command::new("curl.exe");
        cmd.args(["-s", "--max-time", "2", &endpoint])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped());
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut results = Vec::new();
        if let Ok(output) = cmd.output() {
            if output.status.success() {
                if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&output.stdout) {
                    if let Some(arr) = val.get(1).and_then(|v| v.as_array()) {
                        for item in arr.iter().take(6) {
                            if let Some(s) = item.as_str() {
                                let clean = s.trim();
                                if !clean.is_empty() && !clean.eq_ignore_ascii_case(&trimmed) {
                                    results.push(clean.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
        on_done(results);
    });
}
