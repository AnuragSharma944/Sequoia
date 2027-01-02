use serde::{Deserialize, Serialize};
use url::Url;

pub const NEWTAB_URL: &str = "http://rustbrowser.localhost/newtab";
pub const EXTENSIONS_URL: &str = "http://rustbrowser.localhost/extensions";
pub const WELCOME_URL: &str = "http://rustbrowser.localhost/welcome";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SidePanel {
    Bookmarks,
    History,
    Downloads,
    Adblock,
    Extensions,
    Home,
    Appearance,
    Settings,
    Updates,
}

#[derive(Debug, Clone, Serialize)]
pub struct TabMeta {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub display_url: String,
    pub is_loading: bool,
    pub is_bookmarked: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub blocked_count: u64,
    pub is_secure: bool,
    pub host: String,
}

pub fn is_newtab_url(url: &str) -> bool {
    url.is_empty()
        || url == "about:blank"
        || url == "rust://newtab"
        || url.starts_with("http://rustbrowser.localhost/newtab")
        || url.starts_with("https://rustbrowser.localhost/newtab")
        || url.starts_with("rustbrowser://newtab")
}

pub fn is_extensions_url(url: &str) -> bool {
    url.starts_with("http://rustbrowser.localhost/extensions")
        || url.starts_with("https://rustbrowser.localhost/extensions")
        || url == "sequoia://extensions"
        || url == "rust://extensions"
}

pub fn is_welcome_url(url: &str) -> bool {
    url.starts_with("http://rustbrowser.localhost/welcome")
        || url.starts_with("https://rustbrowser.localhost/welcome")
        || url == "sequoia://welcome"
}

pub fn display_url(url: &str) -> String {
    if is_newtab_url(url) {
        String::new()
    } else if is_extensions_url(url) {
        "sequoia://extensions".to_string()
    } else if is_welcome_url(url) {
        "sequoia://welcome".to_string()
    } else {
        url.to_string()
    }
}

pub fn search_url_for(engine: &str, query: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    match engine {
        "google" => format!("https://www.google.com/search?q={encoded}"),
        "brave" => format!("https://search.brave.com/search?q={encoded}"),
        "bing" => format!("https://www.bing.com/search?q={encoded}"),
        _ => format!("https://duckduckgo.com/?q={encoded}"),
    }
}

pub fn normalize_input(input: &str, search_engine: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed == "rust://newtab" || trimmed == "sequoia://newtab" || trimmed == "newtab" {
        return NEWTAB_URL.to_string();
    }
    if trimmed == "sequoia://extensions" || trimmed == "rust://extensions" || trimmed == "extensions" {
        return EXTENSIONS_URL.to_string();
    }
    if trimmed == "sequoia://welcome" || trimmed == "welcome" {
        return WELCOME_URL.to_string();
    }

    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("file://")
    {
        return trimmed.to_string();
    }

    if trimmed == "about:blank" {
        return trimmed.to_string();
    }

    let has_whitespace = trimmed.chars().any(|c| c.is_whitespace());
    if !has_whitespace {
        let lower = trimmed.to_ascii_lowercase();
        if lower == "localhost"
            || lower.starts_with("localhost:")
            || lower.starts_with("localhost/")
            || lower.starts_with("127.0.0.1")
            || lower.starts_with("[::1]")
        {
            return format!("http://{trimmed}");
        }

        if let Some(candidate) = trimmed.split('/').next() {
            if candidate.contains('.')
                && !candidate.starts_with('.')
                && !candidate.ends_with('.')
                && Url::parse(&format!("https://{trimmed}")).is_ok()
            {
                return format!("https://{trimmed}");
            }
        }
    }

    search_url_for(search_engine, trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_urls_and_searches() {
        assert_eq!(normalize_input("rust-lang.org", "duckduckgo"), "https://rust-lang.org");
        assert_eq!(normalize_input("localhost:3000/app", "google"), "http://localhost:3000/app");
        assert_eq!(normalize_input("https://github.com", "google"), "https://github.com");
        assert_eq!(
            normalize_input("rust wry browser", "google"),
            "https://www.google.com/search?q=rust+wry+browser"
        );
        assert!(is_newtab_url(NEWTAB_URL));
        assert_eq!(display_url(NEWTAB_URL), "");
    }
}
