use crate::storage::Storage;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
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

fn parse_site_host(raw_url: &str) -> Option<(String, String, String, bool)> {
    let parsed = url::Url::parse(raw_url).ok()?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let full_host = parsed.host_str()?.to_ascii_lowercase();
    if full_host.is_empty() || full_host == "rustbrowser.localhost" {
        return None;
    }
    let bare_host = full_host.strip_prefix("www.").unwrap_or(&full_host).to_string();
    let is_root = (parsed.path().is_empty() || parsed.path() == "/")
        && parsed.query().is_none()
        && parsed.fragment().is_none();
    let root_url = format!("{scheme}://{full_host}/");
    Some((bare_host, full_host, root_url, is_root))
}

fn domain_label(bare_host: &str) -> &str {
    // Handle common two-part prefixes like "mail.google.com" -> keep full matchable host,
    // while for "youtube.com" / "github.com" / "reddit.com" return "youtube" / "github" / "reddit".
    let parts: Vec<&str> = bare_host.split('.').collect();
    if parts.len() == 2 {
        parts[0]
    } else if parts.len() >= 3 && parts[parts.len() - 2].len() <= 3 && parts[parts.len() - 1].len() == 2 {
        parts[parts.len() - 3]
    } else {
        parts[0]
    }
}

fn nice_domain_title(bare_host: &str) -> String {
    let lbl = domain_label(bare_host);
    let mut chars = lbl.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
        None => bare_host.to_string(),
    }
}

#[derive(Default)]
struct SiteCandidate {
    bare_host: String,
    root_url: String,
    title: String,
    title_priority: u8, // 3 = popular/bookmark/shortcut, 2 = root history, 1 = synthesized from host
    total_visits: u64,
    latest_at: u64,
    is_bookmarked_or_shortcut: bool,
    is_popular: bool,
    kind: &'static str,
}

fn host_match_tier(q: &str, bare_host: &str, title: &str) -> Option<(u64, bool)> {
    let t_low = title.to_ascii_lowercase();
    let lbl = domain_label(bare_host);
    if bare_host == q || lbl == q || t_low == q {
        return Some((10_000, true));
    }
    if bare_host.starts_with(q) || lbl.starts_with(q) || t_low.starts_with(q) {
        return Some((6_000, true));
    }
    if bare_host.contains(q) || t_low.contains(q) {
        return Some((2_500, false));
    }
    None
}

/// Instant 0ms local recommendations — aggregates visit frequency by website so frequent sites
/// (e.g. youtube.com, github.com, reddit.com) always rank FIRST ahead of deep individual links!
pub fn local_suggestions(query: &str, storage: &Storage, max_total: usize) -> Vec<Suggestion> {
    let trimmed = query.trim();
    let q = trimmed.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if trimmed.is_empty() || max_total == 0 {
        return out;
    }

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

    let is_url = looks_like_url(trimmed);
    let echo_item = if is_url {
        let val = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            trimmed.to_string()
        } else {
            format!("https://{trimmed}")
        };
        Suggestion {
            kind: "url",
            title: trimmed.to_string(),
            subtitle: "Go to website".to_string(),
            value: val,
        }
    } else {
        let engine_label = match storage.data.search_engine.as_str() {
            "google" => "Google",
            "brave" => "Brave",
            "bing" => "Bing",
            _ => "DuckDuckGo",
        };
        Suggestion {
            kind: "search",
            title: trimmed.to_string(),
            subtitle: format!("Search with {engine_label}"),
            value: trimmed.to_string(),
        }
    };

    // 1. Aggregate site-level frequency across history, bookmarks, shortcuts, and popular sites.
    let mut sites: HashMap<String, SiteCandidate> = HashMap::new();

    for h in &storage.data.history {
        let Some((bare_host, _full_host, root_url, is_root)) = parse_site_host(&h.url) else {
            continue;
        };
        let entry = sites.entry(bare_host.clone()).or_insert_with(|| SiteCandidate {
            bare_host: bare_host.clone(),
            root_url: root_url.clone(),
            title: nice_domain_title(&bare_host),
            title_priority: 1,
            total_visits: 0,
            latest_at: 0,
            is_bookmarked_or_shortcut: false,
            is_popular: false,
            kind: "history",
        });
        entry.total_visits = entry.total_visits.saturating_add(h.visit_count.max(1) as u64);
        if h.visited_at > entry.latest_at {
            entry.latest_at = h.visited_at;
        }
        if is_root {
            entry.root_url = h.url.clone();
            let clean_t = h.title.trim();
            if entry.title_priority < 2 && !clean_t.is_empty() && !clean_t.starts_with("http") {
                entry.title = clean_t.to_string();
                entry.title_priority = 2;
            }
        }
    }

    for &(title, url) in POPULAR_SITES {
        let Some((bare_host, _full_host, root_url, _)) = parse_site_host(url) else {
            continue;
        };
        let entry = sites.entry(bare_host.clone()).or_insert_with(|| SiteCandidate {
            bare_host: bare_host.clone(),
            root_url: root_url.clone(),
            title: title.to_string(),
            title_priority: 3,
            total_visits: 0,
            latest_at: 0,
            is_bookmarked_or_shortcut: false,
            is_popular: true,
            kind: "site",
        });
        entry.is_popular = true;
        if entry.title_priority <= 2 {
            entry.title = title.to_string();
            entry.title_priority = 3;
        }
        if url.ends_with('/') {
            entry.root_url = url.to_string();
        }
    }

    for b in &storage.data.bookmarks {
        if let Some((bare_host, _full_host, root_url, is_root)) = parse_site_host(&b.url) {
            let entry = sites.entry(bare_host.clone()).or_insert_with(|| SiteCandidate {
                bare_host: bare_host.clone(),
                root_url: if is_root { b.url.clone() } else { root_url },
                title: if is_root && !b.title.trim().is_empty() { b.title.clone() } else { nice_domain_title(&bare_host) },
                title_priority: if is_root { 3 } else { 1 },
                total_visits: 0,
                latest_at: 0,
                is_bookmarked_or_shortcut: true,
                is_popular: false,
                kind: "bookmark",
            });
            entry.is_bookmarked_or_shortcut = true;
            if is_root {
                entry.root_url = b.url.clone();
                entry.kind = "bookmark";
                if !b.title.trim().is_empty() {
                    entry.title = b.title.clone();
                    entry.title_priority = 3;
                }
            }
        }
    }

    for s in &storage.data.home_config.shortcuts {
        if let Some((bare_host, _full_host, root_url, is_root)) = parse_site_host(&s.url) {
            let entry = sites.entry(bare_host.clone()).or_insert_with(|| SiteCandidate {
                bare_host: bare_host.clone(),
                root_url: if is_root { s.url.clone() } else { root_url },
                title: if is_root && !s.title.trim().is_empty() { s.title.clone() } else { nice_domain_title(&bare_host) },
                title_priority: if is_root { 3 } else { 1 },
                total_visits: 0,
                latest_at: 0,
                is_bookmarked_or_shortcut: true,
                is_popular: false,
                kind: "shortcut",
            });
            entry.is_bookmarked_or_shortcut = true;
            if is_root {
                entry.root_url = s.url.clone();
                entry.kind = "shortcut";
                if !s.title.trim().is_empty() {
                    entry.title = s.title.clone();
                    entry.title_priority = 3;
                }
            }
        }
    }

    // 2. Score matching website roots (only when query has no whitespace).
    let mut ranked_sites: Vec<(u64, bool, SiteCandidate)> = if !q.chars().any(|c| c.is_whitespace()) {
        sites
            .into_values()
            .filter_map(|site| {
                let key = site.root_url.to_ascii_lowercase().trim_end_matches('/').to_string();
                if dismissed.contains(&key) {
                    return None;
                }
                let (tier, strong) = host_match_tier(&q, &site.bare_host, &site.title)?;
                let visit_bonus = site.total_visits.min(500) * 150;
                let bm_bonus = if site.is_bookmarked_or_shortcut { 400 } else { 0 };
                let pop_bonus = if site.is_popular { 200 } else { 0 };
                let recency = (site.latest_at / 86_400).min(1_000);
                let score = tier + visit_bonus + bm_bonus + pop_bonus + recency;
                Some((score, strong, site))
            })
            .collect()
    } else {
        Vec::new()
    };
    ranked_sites.sort_by(|a, b| b.0.cmp(&a.0));

    // 3. Emit top-ranked frequent site FIRST for search queries matching a real website root!
    if is_url {
        push(echo_item.kind, echo_item.title, echo_item.subtitle, echo_item.value, false);
        for (_, _, site) in ranked_sites {
            let sub = site.bare_host.clone();
            push(site.kind, site.title, sub, site.root_url, true);
        }
    } else {
        let has_leading_site = ranked_sites
            .first()
            .map(|(_, strong, site)| *strong && (site.total_visits > 0 || site.is_bookmarked_or_shortcut || site.is_popular))
            .unwrap_or(false);
        if has_leading_site {
            if let Some((_, _, site)) = ranked_sites.first() {
                push(site.kind, site.title.clone(), site.bare_host.clone(), site.root_url.clone(), true);
            }
            push(echo_item.kind, echo_item.title, echo_item.subtitle, echo_item.value, false);
            for (_, _, site) in ranked_sites.into_iter().skip(1) {
                let sub = site.bare_host.clone();
                push(site.kind, site.title, sub, site.root_url, true);
            }
        } else {
            push(echo_item.kind, echo_item.title, echo_item.subtitle, echo_item.value, false);
            for (_, _, site) in ranked_sites {
                let sub = site.bare_host.clone();
                push(site.kind, site.title, sub, site.root_url, true);
            }
        }
    }

    // 4. Individual bookmarks & shortcuts matching query (after site roots).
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

    // 5. Individual history pages ranked by visit_count desc, then recency desc.
    let mut matching_history: Vec<_> = storage
        .data
        .history
        .iter()
        .filter(|h| h.title.to_ascii_lowercase().contains(&q) || h.url.to_ascii_lowercase().contains(&q))
        .collect();
    matching_history.sort_by(|a, b| {
        b.visit_count
            .cmp(&a.visit_count)
            .then_with(|| b.visited_at.cmp(&a.visited_at))
    });
    for h in matching_history {
        push("history", h.title.clone(), clean_host(&h.url), h.url.clone(), true);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::HistoryEntry;

    #[test]
    fn frequent_website_root_ranks_first_before_deep_links() {
        let mut storage = Storage::load();
        storage.data.bookmarks.clear();
        storage.data.home_config.shortcuts.clear();
        storage.data.dismissed_suggestions.clear();
        storage.data.history = vec![
            HistoryEntry {
                title: "Shark Dentist Gameplay - YouTube".to_string(),
                url: "https://www.youtube.com/watch?v=abc123".to_string(),
                visited_at: 2000,
                visit_count: 1,
            },
            HistoryEntry {
                title: "Rust Tutorial - YouTube".to_string(),
                url: "https://www.youtube.com/watch?v=def456".to_string(),
                visited_at: 1990,
                visit_count: 2,
            },
            HistoryEntry {
                title: "My Custom Tool Docs".to_string(),
                url: "https://mytool.dev/docs/setup".to_string(),
                visited_at: 1980,
                visit_count: 15,
            },
        ];

        let yt = local_suggestions("youtube", &storage, 6);
        assert!(!yt.is_empty());
        assert_eq!(yt[0].value, "https://www.youtube.com/");
        assert_eq!(yt[0].subtitle, "youtube.com");

        let tool = local_suggestions("mytool", &storage, 6);
        assert!(!tool.is_empty());
        assert_eq!(tool[0].value, "https://mytool.dev/");
        assert_eq!(tool[0].subtitle, "mytool.dev");
    }
}
