use serde::Serialize;
use serde_json::Value;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_SLUG: &str = "AnuragSharma944/Sequoia";
pub const RELEASES_PAGE_URL: &str = "https://github.com/AnuragSharma944/Sequoia/releases";

#[derive(Debug, Clone, Serialize)]
pub struct UpdateSnapshot {
    pub current_version: String,
    pub checking: bool,
    pub update_available: bool,
    pub latest_version: String,
    pub release_notes: String,
    pub release_url: String,
    pub installer_url: String,
    pub status: String,
    pub last_checked: u64,
    pub downloading: bool,
    pub download_status: String,
}

impl Default for UpdateSnapshot {
    fn default() -> Self {
        Self {
            current_version: CURRENT_VERSION.to_string(),
            checking: false,
            update_available: false,
            latest_version: CURRENT_VERSION.to_string(),
            release_notes: String::new(),
            release_url: RELEASES_PAGE_URL.to_string(),
            installer_url: String::new(),
            status: "Not checked yet.".to_string(),
            last_checked: 0,
            downloading: false,
            download_status: String::new(),
        }
    }
}

pub struct Updater {
    inner: Mutex<UpdateSnapshot>,
}

impl Updater {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(UpdateSnapshot::default()),
        })
    }

    pub fn snapshot(&self) -> UpdateSnapshot {
        self.inner.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn check_for_updates<F>(self: &Arc<Self>, on_update: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        {
            let Ok(mut g) = self.inner.lock() else { return; };
            if g.checking {
                return;
            }
            g.checking = true;
            g.status = "Checking GitHub for updates...".to_string();
        }
        on_update();

        let this = self.clone();
        thread::spawn(move || {
            let url = format!("https://api.github.com/repos/{REPO_SLUG}/releases/latest");
            let fetched = fetch_url_text(&url);
            let now = crate::storage::now_unix();

            let mut g = match this.inner.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            g.checking = false;
            g.last_checked = now;

            match fetched {
                Ok(body) => match serde_json::from_str::<Value>(&body) {
                    Ok(json) => {
                        let tag = json.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").trim();
                        if tag.is_empty() {
                            g.status = "No published GitHub releases found yet.".to_string();
                            g.update_available = false;
                        } else {
                            let clean_latest = tag.trim_start_matches('v').trim_start_matches('V');
                            let notes = json.get("body").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                            let html_url = json.get("html_url").and_then(|v| v.as_str()).unwrap_or(RELEASES_PAGE_URL).to_string();
                            let mut installer_url = String::new();
                            if let Some(assets) = json.get("assets").and_then(|v| v.as_array()) {
                                for a in assets {
                                    let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
                                    let dl = a.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("");
                                    if name.ends_with(".exe") && is_trusted_release_url(dl) {
                                        installer_url = dl.to_string();
                                        break;
                                    }
                                }
                            }
                            g.latest_version = clean_latest.to_string();
                            g.release_notes = notes;
                            g.release_url = html_url;
                            g.installer_url = installer_url;

                            if is_newer_version(clean_latest, CURRENT_VERSION) {
                                g.update_available = true;
                                g.status = format!("New update available: Sequoia v{clean_latest}");
                            } else {
                                g.update_available = false;
                                g.status = format!("You're up to date! (v{CURRENT_VERSION})");
                            }
                        }
                    }
                    Err(_) => {
                        g.status = "Could not parse GitHub release response.".to_string();
                    }
                },
                Err(e) => {
                    g.status = format!("Update check failed: {e}");
                }
            }
            drop(g);
            on_update();
        });
    }

    pub fn download_and_install<F>(self: &Arc<Self>, on_update: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let (installer_url, version) = {
            let Ok(mut g) = self.inner.lock() else { return; };
            if g.downloading || g.installer_url.is_empty() {
                return;
            }
            g.downloading = true;
            g.download_status = format!("Downloading Sequoia v{} installer...", g.latest_version);
            (g.installer_url.clone(), g.latest_version.clone())
        };
        on_update();

        let this = self.clone();
        thread::spawn(move || {
            if !is_trusted_release_url(&installer_url) {
                if let Ok(mut g) = this.inner.lock() {
                    g.downloading = false;
                    g.download_status = "Blocked untrusted update URL.".to_string();
                }
                on_update();
                return;
            }
            let safe_ver: String = version.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
            let dest = std::env::temp_dir().join(format!("Sequoia-Setup-v{safe_ver}.exe"));
            let mut cmd = Command::new("curl.exe");
            cmd.args(["-fsSL", "-L", "-o"])
                .arg(&dest)
                .arg("--")
                .arg(&installer_url);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            let status = cmd.status();
            let mut g = match this.inner.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            g.downloading = false;
            match status {
                Ok(s) if s.success() && dest.is_file() => {
                    g.download_status = "Launching installer...".to_string();
                    drop(g);
                    on_update();
                    #[cfg(target_os = "windows")]
                    {
                        let _ = Command::new(&dest).spawn();
                    }
                }
                _ => {
                    g.download_status = "Download failed — use 'View on GitHub' to grab it manually.".to_string();
                    drop(g);
                    on_update();
                }
            }
        });
    }
}

fn is_trusted_release_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://github.com/anuragsharma944/sequoia/releases/download/")
        || lower.starts_with("https://objects.githubusercontent.com/")
}

fn fetch_url_text(url: &str) -> Result<String, String> {
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-fsSL",
        "--max-time",
        "12",
        "-H",
        "User-Agent: Sequoia-Browser-Updater",
        "-H",
        "Accept: application/vnd.github+json",
        url,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| format!("curl unavailable: {e}"))?;
    if !out.status.success() {
        return Err("Offline or GitHub rate limit".to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.trim_start_matches('v')
            .trim_start_matches('V')
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.parse::<u32>().ok())
            .collect()
    };
    let a = parse(latest);
    let b = parse(current);
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        if av != bv {
            return av > bv;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_correctly() {
        assert!(is_newer_version("0.2.1", "0.2.0"));
        assert!(is_newer_version("v0.3.0", "0.2.9"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("v0.1.9", "0.2.0"));
    }
}
