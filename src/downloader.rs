use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadMode {
    Video,
    Audio,
    Direct,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DownloadItem {
    pub id: u64,
    pub url: String,
    pub mode: DownloadMode,
    pub kind: String,
    pub file_name: String,
    pub file_path: String,
    pub status: String,
    pub progress: f32,
    pub bytes_received: u64,
    pub total_bytes: u64,
    pub speed_bps: u64,
    pub eta_secs: Option<u64>,
    pub timestamp: u64,
    pub done: bool,
    pub failed: bool,
    pub output_dir: String,
}

impl Default for DownloadItem {
    fn default() -> Self {
        Self {
            id: 0,
            url: String::new(),
            mode: DownloadMode::Direct,
            kind: "file".to_string(),
            file_name: String::new(),
            file_path: String::new(),
            status: String::new(),
            progress: 0.0,
            bytes_received: 0,
            total_bytes: 0,
            speed_bps: 0,
            eta_secs: None,
            timestamp: 0,
            done: false,
            failed: false,
            output_dir: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloaderSnapshot {
    pub yt_dlp_ready: bool,
    pub ffmpeg_ready: bool,
    pub installing_tools: bool,
    pub install_status: String,
    pub output_dir: String,
    pub items: Vec<DownloadItem>,
}

pub struct Downloader {
    pub bin_dir: PathBuf,
    pub default_output_dir: PathBuf,
    history_path: PathBuf,
    inner: Mutex<DownloaderInner>,
}

struct DownloaderInner {
    next_id: u64,
    output_dir: PathBuf,
    yt_dlp_cached: Option<PathBuf>,
    ffmpeg_cached: Option<PathBuf>,
    installing_tools: bool,
    install_status: String,
    items: Vec<DownloadItem>,
    cancel_ids: std::collections::HashSet<u64>,
}

impl Downloader {
    pub fn new(app_data_dir: &Path, custom_output_dir: &str) -> Arc<Self> {
        let bin_dir = app_data_dir.join("bin");
        let _ = std::fs::create_dir_all(&bin_dir);
        let default_output_dir = dirs::download_dir()
            .unwrap_or_else(|| app_data_dir.to_path_buf())
            .join("Sequoia");
        let _ = std::fs::create_dir_all(&default_output_dir);

        let output_dir = if !custom_output_dir.trim().is_empty() {
            let p = ensure_sequoia_subfolder(&PathBuf::from(custom_output_dir.trim()));
            let _ = std::fs::create_dir_all(&p);
            if p.is_dir() { p } else { default_output_dir.clone() }
        } else {
            default_output_dir.clone()
        };

        let local_yt = bin_dir.join("yt-dlp.exe");
        let local_ff = bin_dir.join("ffmpeg.exe");
        let history_path = app_data_dir.join("downloads.json");
        let loaded_items: Vec<DownloadItem> = std::fs::read_to_string(&history_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<DownloadItem>>(&s).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|mut it| {
                if !it.done {
                    it.done = true;
                    it.failed = true;
                    it.speed_bps = 0;
                    it.eta_secs = None;
                    it.status = "Interrupted".to_string();
                }
                it
            })
            .collect();
        let next_id = loaded_items.iter().map(|i| i.id).max().unwrap_or(0) + 1;
        let dl = Arc::new(Self {
            bin_dir,
            default_output_dir,
            history_path,
            inner: Mutex::new(DownloaderInner {
                next_id,
                output_dir,
                yt_dlp_cached: if local_yt.exists() { Some(local_yt) } else { None },
                ffmpeg_cached: if local_ff.exists() { Some(local_ff) } else { None },
                installing_tools: false,
                install_status: String::new(),
                items: loaded_items,
                cancel_ids: std::collections::HashSet::new(),
            }),
        });

        // Probe PATH & known WinGet dirs asynchronously so UI thread NEVER blocks!
        let bg = dl.clone();
        thread::spawn(move || {
            bg.refresh_tools_cache();
        });
        dl
    }

    pub fn output_dir(&self) -> PathBuf {
        self.inner
            .lock()
            .map(|g| g.output_dir.clone())
            .unwrap_or_else(|_| self.default_output_dir.clone())
    }

    pub fn set_output_dir(&self, path: Option<PathBuf>) -> PathBuf {
        let next = path
            .map(|p| ensure_sequoia_subfolder(&p))
            .filter(|p| {
                let _ = std::fs::create_dir_all(p);
                p.is_dir()
            })
            .unwrap_or_else(|| self.default_output_dir.clone());
        let _ = std::fs::create_dir_all(&next);
        if let Ok(mut g) = self.inner.lock() {
            g.output_dir = next.clone();
        }
        next
    }

    pub fn refresh_tools_cache(&self) {
        let local_yt = self.bin_dir.join("yt-dlp.exe");
        let yt = if local_yt.exists() {
            Some(local_yt)
        } else {
            which("yt-dlp").or_else(|| find_winget_exe("yt-dlp.exe"))
        };
        let local_ff = self.bin_dir.join("ffmpeg.exe");
        let ff = if local_ff.exists() {
            Some(local_ff)
        } else {
            which("ffmpeg").or_else(|| find_winget_exe("ffmpeg.exe"))
        };
        if let Ok(mut g) = self.inner.lock() {
            g.yt_dlp_cached = yt;
            g.ffmpeg_cached = ff;
        }
    }

    pub fn yt_dlp_path(&self) -> Option<PathBuf> {
        let local = self.bin_dir.join("yt-dlp.exe");
        if local.exists() {
            return Some(local);
        }
        if let Some(p) = self.inner.lock().ok().and_then(|g| g.yt_dlp_cached.clone()) {
            if p.exists() {
                return Some(p);
            }
        }
        let found = which("yt-dlp").or_else(|| find_winget_exe("yt-dlp.exe"));
        if let Some(ref p) = found {
            if let Ok(mut g) = self.inner.lock() {
                g.yt_dlp_cached = Some(p.clone());
            }
        }
        found
    }

    pub fn ffmpeg_path(&self) -> Option<PathBuf> {
        let local = self.bin_dir.join("ffmpeg.exe");
        if local.exists() {
            return Some(local);
        }
        if let Some(p) = self.inner.lock().ok().and_then(|g| g.ffmpeg_cached.clone()) {
            if p.exists() {
                return Some(p);
            }
        }
        let found = which("ffmpeg").or_else(|| find_winget_exe("ffmpeg.exe"));
        if let Some(ref p) = found {
            if let Ok(mut g) = self.inner.lock() {
                g.ffmpeg_cached = Some(p.clone());
            }
        }
        found
    }

    #[allow(dead_code)]
    pub fn is_youtube_url(url: &str) -> bool {
        let lower = url.to_ascii_lowercase();
        lower.contains("youtube.com/watch")
            || lower.contains("youtube.com/shorts/")
            || lower.contains("music.youtube.com/watch")
            || lower.contains("youtu.be/")
    }

    pub fn snapshot(&self) -> DownloaderSnapshot {
        let guard = self.inner.lock().unwrap();
        let local_yt = self.bin_dir.join("yt-dlp.exe");
        let local_ff = self.bin_dir.join("ffmpeg.exe");
        DownloaderSnapshot {
            yt_dlp_ready: local_yt.exists() || guard.yt_dlp_cached.is_some(),
            ffmpeg_ready: local_ff.exists() || guard.ffmpeg_cached.is_some(),
            installing_tools: guard.installing_tools,
            install_status: guard.install_status.clone(),
            output_dir: guard.output_dir.display().to_string(),
            items: guard.items.clone(),
        }
    }

    pub fn install_tools<F>(self: &Arc<Self>, on_update: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        {
            let mut g = self.inner.lock().unwrap();
            if g.installing_tools {
                return;
            }
            g.installing_tools = true;
            g.install_status = "Installing yt-dlp & ffmpeg via winget...".to_string();
        }
        on_update();

        let this = self.clone();
        thread::spawn(move || {
            let mut c1 = Command::new("winget");
            c1.args([
                "install",
                "--id",
                "yt-dlp.yt-dlp",
                "--accept-package-agreements",
                "--accept-source-agreements",
                "--silent",
            ]);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                c1.creation_flags(0x0800_0000);
            }
            let status = c1.status();

            let mut c2 = Command::new("winget");
            c2.args([
                "install",
                "--id",
                "Gyan.FFmpeg",
                "--accept-package-agreements",
                "--accept-source-agreements",
                "--silent",
            ]);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                c2.creation_flags(0x0800_0000);
            }
            let ff_status = c2.status();

            this.refresh_tools_cache();
            let mut g = this.inner.lock().unwrap();
            g.installing_tools = false;
            match (status, ff_status) {
                (Ok(s1), Ok(s2)) if s1.success() && s2.success() => {
                    g.install_status = "Ready! Highest quality downloads enabled.".to_string();
                }
                _ => {
                    g.install_status = if g.yt_dlp_cached.is_some() && g.ffmpeg_cached.is_some() {
                        "Tools found and ready for highest quality downloads!".to_string()
                    } else {
                        "Install finished — click Retry or restart Sequoia if PATH updated.".to_string()
                    };
                }
            }
            drop(g);
            on_update();
        });
    }

    pub fn start_download_with_opts<F>(
        self: &Arc<Self>,
        raw_url: String,
        mode: DownloadMode,
        fallback_url: Option<String>,
        referer: Option<String>,
        desired_ext: Option<String>,
        on_update: F,
    ) where
        F: Fn() + Send + Sync + 'static,
    {
        let url = raw_url.trim().to_string();
        if url.is_empty() {
            return;
        }
        let is_data_url = url.starts_with("data:image/");
        if !is_data_url && !url.starts_with("http://") && !url.starts_with("https://") {
            return;
        }
        let effective_mode = if is_data_url || mode == DownloadMode::Direct || is_direct_media_url(&url) {
            if mode == DownloadMode::Audio { DownloadMode::Audio } else { DownloadMode::Direct }
        } else {
            mode
        };
        if effective_mode == DownloadMode::Direct {
            let out_dir = self.output_dir();
            let id = {
                let mut g = self.inner.lock().unwrap();
                let id = g.next_id; g.next_id += 1;
                let hint_name = if is_data_url {
                    "inline_image".to_string()
                } else {
                    url.split('?').next().unwrap_or(&url).rsplit('/').next().unwrap_or("media").to_string()
                };
                g.items.insert(0, DownloadItem {
                    id,
                    url: if is_data_url { "inline-image".to_string() } else { url.clone() },
                    mode: DownloadMode::Direct,
                    kind: if is_data_url || is_image_url(&url) { "image".to_string() } else { "file".to_string() },
                    file_name: hint_name,
                    file_path: String::new(),
                    status: "Downloading highest quality...".to_string(),
                    progress: 12.0,
                    bytes_received: 0,
                    total_bytes: 0,
                    speed_bps: 0,
                    eta_secs: None,
                    timestamp: crate::storage::now_unix(),
                    done: false,
                    failed: false,
                    output_dir: out_dir.display().to_string(),
                });
                if g.items.len() > 100 { g.items.truncate(100); }
                id
            };
            on_update();
            let this = self.clone();
            let ffmpeg = self.ffmpeg_path();
            thread::spawn(move || {
                let started = std::time::Instant::now();
                let res = download_direct_media(
                    &url,
                    fallback_url.as_deref(),
                    referer.as_deref(),
                    desired_ext.as_deref(),
                    ffmpeg.as_deref(),
                    &out_dir,
                );
                match res {
                    Ok(saved_name) => {
                        let full_path = out_dir.join(&saved_name);
                        let fsize = std::fs::metadata(&full_path).map(|m| m.len()).unwrap_or(0);
                        let elapsed = started.elapsed().as_secs_f64().max(0.1);
                        let spd = (fsize as f64 / elapsed) as u64;
                        this.finish_item_with_path(id, &saved_name, &full_path.display().to_string(), fsize, spd, &format!("Saved: {saved_name}"), true);
                    }
                    Err(msg) => {
                        this.finish_item_with_path(id, "", "", 0, 0, &msg, false);
                    }
                }
                on_update();
            });
            return;
        }
        let Some(yt_dlp) = self.yt_dlp_path() else {
            let mut g = self.inner.lock().unwrap();
            g.install_status = "yt-dlp not found. Click 'Install yt-dlp & ffmpeg' first.".to_string();
            drop(g);
            on_update();
            return;
        };
        let ffmpeg = self.ffmpeg_path();
        if mode == DownloadMode::Audio && ffmpeg.is_none() {
            let mut g = self.inner.lock().unwrap();
            g.install_status = "ffmpeg is required for MP3 extraction. Click Install Tools first.".to_string();
            drop(g);
            on_update();
            return;
        }

        let out_dir = self.output_dir();
        let id = {
            let mut g = self.inner.lock().unwrap();
            let id = g.next_id;
            g.next_id += 1;
            g.items.insert(
                0,
                DownloadItem {
                    id,
                    url: url.clone(),
                    mode,
                    kind: if mode == DownloadMode::Audio { "audio".to_string() } else { "video".to_string() },
                    file_name: if mode == DownloadMode::Audio { "Audio Download".to_string() } else { "Video Download".to_string() },
                    file_path: String::new(),
                    status: "Starting yt-dlp...".to_string(),
                    progress: 2.0,
                    bytes_received: 0,
                    total_bytes: 0,
                    speed_bps: 0,
                    eta_secs: None,
                    timestamp: crate::storage::now_unix(),
                    done: false,
                    failed: false,
                    output_dir: out_dir.display().to_string(),
                },
            );
            if g.items.len() > 100 {
                g.items.truncate(100);
            }
            id
        };
        on_update();

        let this = self.clone();

        thread::spawn(move || {
            let mut cmd = Command::new(&yt_dlp);
            cmd.arg("--newline")
                .arg("--no-warnings")
                .arg("--no-playlist")
                .arg("--windows-filenames")
                .arg("--progress-template")
                .arg("download:SQPROG|%(progress._percent_str)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s")
                .arg("--retries")
                .arg("3")
                .arg("--fragment-retries")
                .arg("3")
                .arg("-P")
                .arg(&out_dir)
                .arg("-o")
                .arg("%(title).120s.%(ext)s");

            // Make deno / winget tools visible even when Sequoia launched from Start Menu / explorer!
            if let Some(extra_path) = extended_path_env() {
                cmd.env("PATH", extra_path);
            }

            if let Some(ref ff) = ffmpeg {
                if let Some(parent) = ff.parent() {
                    cmd.arg("--ffmpeg-location").arg(parent);
                }
            }

            match mode {
                DownloadMode::Video => {
                    if ffmpeg.is_some() {
                        // Max resolution & FPS first (4K/8K/1440p/1080p60), then fast hardware-decoded H.264/AAC for instant crisp playback!
                        cmd.args([
                            "-f",
                            "bv*+ba/b",
                            "-S",
                            "res,fps,hdr:12,vcodec:h264,acodec:aac,br",
                            "--merge-output-format",
                            "mp4",
                        ]);
                    } else {
                        cmd.args(["-f", "best[ext=mp4]/best"]);
                    }
                }
                DownloadMode::Audio => {
                    // Highest bitrate audio extracted as V0/320kbps MP3 with cover art & metadata!
                    cmd.args([
                        "-f",
                        "bestaudio/best",
                        "-x",
                        "--audio-format",
                        "mp3",
                        "--audio-quality",
                        "0",
                        "--embed-thumbnail",
                        "--add-metadata",
                    ]);
                }
                DownloadMode::Direct => {}
            }

            cmd.arg(&url)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
            }

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    this.update_item(id, &format!("Launch failed: {e}"), 0.0, true, true);
                    on_update();
                    return;
                }
            };

            // Drain stderr concurrently so yt-dlp NEVER deadlocks on a full pipe and we capture real error text!
            let stderr_handle = child.stderr.take().map(|stderr| {
                thread::spawn(move || {
                    let mut last_err = String::new();
                    let reader = BufReader::new(stderr);
                    for line in reader.lines().map_while(Result::ok) {
                        let t = line.trim();
                        if !t.is_empty() && (t.contains("ERROR") || last_err.is_empty() || !t.starts_with("WARNING")) {
                            last_err = t.to_string();
                        }
                    }
                    last_err
                })
            });

            let mut last_file = String::new();
            let mut last_full_path = String::new();
            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    if let Some(rest) = line.strip_prefix("SQPROG|") {
                        let cols: Vec<&str> = rest.split('|').collect();
                        let pct = cols.first().and_then(|s| parse_percent(s)).unwrap_or(0.0);
                        let got = cols.get(1).and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
                        let tot = cols.get(2).and_then(|s| s.trim().parse::<u64>().ok())
                            .or_else(|| cols.get(3).and_then(|s| s.trim().parse::<u64>().ok()))
                            .unwrap_or(0);
                        let spd = cols.get(4).and_then(|s| s.trim().parse::<f64>().ok()).map(|v| v.max(0.0) as u64).unwrap_or(0);
                        let eta = cols.get(5).and_then(|s| s.trim().parse::<f64>().ok()).map(|v| v.max(0.0) as u64);
                        this.update_progress_metrics(id, pct, got, tot, spd, eta, "Downloading...");
                        on_update();
                    } else if let Some(pct) = parse_percent(&line) {
                        this.update_item(id, line.trim(), pct, false, false);
                        on_update();
                    } else if line.contains("Destination:") {
                        if let Some(name) = line.split("Destination:").nth(1) {
                            let full = name.trim();
                            let base = Path::new(full)
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            if !base.is_empty() {
                                last_file = base.clone();
                                last_full_path = full.to_string();
                                if let Ok(mut g) = this.inner.lock() {
                                    if let Some(it) = g.items.iter_mut().find(|i| i.id == id) {
                                        it.file_name = base;
                                        it.file_path = full.to_string();
                                    }
                                }
                            }
                        }
                        this.update_item(id, "Downloading stream...", 5.0, false, false);
                        on_update();
                    } else if line.contains("[Merger] Merging formats into") {
                        if let Some(p) = line.split('"').nth(1) {
                            last_full_path = p.to_string();
                            if let Some(n) = Path::new(p).file_name().map(|n| n.to_string_lossy().to_string()) {
                                last_file = n;
                            }
                        }
                        this.update_item(id, "Merging video & audio...", 99.0, false, false);
                        on_update();
                    } else if line.contains("[ExtractAudio] Destination:") {
                        if let Some(p) = line.split("Destination:").nth(1) {
                            let full = p.trim();
                            last_full_path = full.to_string();
                            if let Some(n) = Path::new(full).file_name().map(|n| n.to_string_lossy().to_string()) {
                                last_file = n;
                            }
                        }
                        this.update_item(id, "Extracting high-quality MP3...", 99.0, false, false);
                        on_update();
                    } else if line.contains("has already been downloaded") {
                        this.update_item(id, "Already in Downloads\\Sequoia", 100.0, false, false);
                        on_update();
                    } else if line.contains("[Merger]") || line.contains("[ExtractAudio]") || line.contains("[VideoConvertor]") {
                        this.update_item(id, "Finalizing highest quality...", 99.0, false, false);
                        on_update();
                    }
                }
            }

            let err_msg = stderr_handle
                .and_then(|h| h.join().ok())
                .unwrap_or_default();

            let exit = child.wait();
            match exit {
                Ok(s) if s.success() => {
                    let fsize = if !last_full_path.is_empty() {
                        std::fs::metadata(&last_full_path).map(|m| m.len()).unwrap_or(0)
                    } else { 0 };
                    let done_msg = if last_file.is_empty() {
                        format!("Saved to {}", out_dir.display())
                    } else {
                        format!("Saved: {last_file}")
                    };
                    this.finish_item_with_path(id, &last_file, &last_full_path, fsize, 0, &done_msg, true);
                }
                _ => {
                    let clean_err = err_msg
                        .trim_start_matches("ERROR:")
                        .trim();
                    let msg = if clean_err.is_empty() {
                        "Download failed — check URL or update yt-dlp.".to_string()
                    } else {
                        clean_err.to_string()
                    };
                    this.finish_item_with_path(id, &last_file, "", 0, 0, &msg, false);
                }
            }
            on_update();
        });
    }

    pub fn register_browser_download(&self, url: &str, file_path: &str, total_bytes: u64) -> u64 {
        let p = Path::new(file_path);
        let file_name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "download".to_string());
        let dir = p.parent().map(|d| d.display().to_string()).unwrap_or_else(|| self.output_dir().display().to_string());
        let mut g = self.inner.lock().unwrap();
        let id = g.next_id;
        g.next_id += 1;
        g.items.insert(0, DownloadItem {
            id,
            url: url.to_string(),
            mode: DownloadMode::Direct,
            kind: "file".to_string(),
            file_name,
            file_path: file_path.to_string(),
            status: "Starting download...".to_string(),
            progress: 0.0,
            bytes_received: 0,
            total_bytes,
            speed_bps: 0,
            eta_secs: None,
            timestamp: crate::storage::now_unix(),
            done: false,
            failed: false,
            output_dir: dir,
        });
        if g.items.len() > 100 { g.items.truncate(100); }
        id
    }

    pub fn update_browser_download(&self, id: u64, bytes_received: u64, total_bytes: u64, speed_bps: u64, eta_secs: Option<u64>) {
        let pct = if total_bytes > 0 {
            (bytes_received as f64 * 100.0 / total_bytes as f64) as f32
        } else {
            0.0
        };
        self.update_progress_metrics(id, pct, bytes_received, total_bytes, speed_bps, eta_secs, "Downloading...");
    }

    pub fn finish_browser_download(&self, id: u64, file_path: &str, final_bytes: u64, ok: bool, err_msg: &str) {
        let name = Path::new(file_path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let status = if ok {
            if name.is_empty() { "Completed".to_string() } else { format!("Saved: {name}") }
        } else if !err_msg.is_empty() {
            err_msg.to_string()
        } else {
            "Interrupted".to_string()
        };
        self.finish_item_with_path(id, &name, file_path, final_bytes, 0, &status, ok);
    }

    pub fn request_cancel(&self, id: u64) -> bool {
        if let Ok(mut g) = self.inner.lock() {
            if g.items.iter().any(|i| i.id == id && !i.done) {
                g.cancel_ids.insert(id);
                return true;
            }
        }
        false
    }

    pub fn is_cancel_requested(&self, id: u64) -> bool {
        self.inner.lock().map(|g| g.cancel_ids.contains(&id)).unwrap_or(false)
    }

    pub fn remove_item(&self, id: u64) {
        if let Ok(mut g) = self.inner.lock() {
            g.cancel_ids.remove(&id);
            g.items.retain(|i| i.id != id);
            self.save_history_locked(&g.items);
        }
    }

    pub fn clear_history(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.items.retain(|i| !i.done);
            self.save_history_locked(&g.items);
        }
    }

    pub fn open_file(path: &str) {
        #[cfg(target_os = "windows")]
        {
            let p = Path::new(path);
            if p.is_file() {
                let _ = Command::new("explorer.exe").arg(p).spawn();
            }
        }
    }

    pub fn reveal_in_folder(path: &str) {
        #[cfg(target_os = "windows")]
        {
            let p = Path::new(path);
            if p.exists() {
                let _ = Command::new("explorer.exe").arg(format!("/select,{}", p.display())).spawn();
            } else if let Some(parent) = p.parent().filter(|d| d.is_dir()) {
                let _ = Command::new("explorer.exe").arg(parent).spawn();
            }
        }
    }

    pub fn open_downloads_folder(&self) {
        #[cfg(target_os = "windows")]
        {
            let dir = self.output_dir();
            let _ = std::fs::create_dir_all(&dir);
            let _ = Command::new("explorer.exe").arg(dir).spawn();
        }
    }

    fn save_history_locked(&self, items: &[DownloadItem]) {
        if let Ok(json) = serde_json::to_string_pretty(items) {
            let _ = std::fs::write(&self.history_path, json);
        }
    }

    fn update_progress_metrics(&self, id: u64, progress: f32, got: u64, total: u64, speed_bps: u64, eta_secs: Option<u64>, status: &str) {
        if let Ok(mut g) = self.inner.lock() {
            if let Some(item) = g.items.iter_mut().find(|i| i.id == id) {
                item.progress = progress.clamp(0.0, 100.0);
                item.bytes_received = got;
                if total > 0 { item.total_bytes = total; }
                item.speed_bps = speed_bps;
                item.eta_secs = eta_secs;
                item.status = status.chars().take(96).collect();
            }
        }
    }

    fn finish_item_with_path(&self, id: u64, file_name: &str, file_path: &str, final_bytes: u64, avg_speed: u64, status: &str, ok: bool) {
        if let Ok(mut g) = self.inner.lock() {
            if let Some(item) = g.items.iter_mut().find(|i| i.id == id) {
                if !file_name.is_empty() { item.file_name = file_name.to_string(); }
                if !file_path.is_empty() {
                    item.file_path = file_path.to_string();
                    if let Some(parent) = Path::new(file_path).parent() {
                        item.output_dir = parent.display().to_string();
                    }
                }
                if final_bytes > 0 {
                    item.bytes_received = final_bytes;
                    item.total_bytes = final_bytes;
                }
                item.speed_bps = avg_speed;
                item.eta_secs = Some(0);
                item.progress = if ok { 100.0 } else { 0.0 };
                item.done = true;
                item.failed = !ok;
                item.status = status.chars().take(120).collect();
            }
            self.save_history_locked(&g.items);
        }
    }

    fn update_item(&self, id: u64, status: &str, progress: f32, done: bool, failed: bool) {
        if let Ok(mut g) = self.inner.lock() {
            if let Some(item) = g.items.iter_mut().find(|i| i.id == id) {
                item.status = status.chars().take(96).collect();
                item.progress = progress.clamp(0.0, 100.0);
                item.done = done;
                item.failed = failed;
            }
            if done {
                self.save_history_locked(&g.items);
            }
        }
    }
}

fn is_image_url(url: &str) -> bool {
    let base = url.split('?').next().unwrap_or(url).to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".webp", ".gif", ".avif", ".bmp"]
        .iter()
        .any(|ext| base.ends_with(ext))
}

fn is_direct_media_url(url: &str) -> bool {
    let base = url.split('?').next().unwrap_or(url).to_ascii_lowercase();
    [".mp4", ".mkv", ".webm", ".mov", ".m4v", ".avi", ".mp3", ".wav", ".flac", ".m4a", ".ogg", ".png", ".jpg", ".jpeg", ".webp", ".gif", ".avif"]
        .iter()
        .any(|ext| base.ends_with(ext))
}

fn ensure_sequoia_subfolder(path: &Path) -> PathBuf {
    let already_named = path
        .file_name()
        .map(|n| n.to_string_lossy().eq_ignore_ascii_case("Sequoia"))
        .unwrap_or(false);
    if already_named {
        path.to_path_buf()
    } else {
        path.join("Sequoia")
    }
}

fn extended_path_env() -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Ok(cur) = std::env::var("PATH") {
        parts.push(cur);
    }
    if let Some(local) = dirs::data_local_dir() {
        let links = local.join("Microsoft").join("WinGet").join("Links");
        if links.is_dir() {
            parts.push(links.display().to_string());
        }
        let pkgs = local.join("Microsoft").join("WinGet").join("Packages");
        if let Ok(entries) = std::fs::read_dir(&pkgs) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                if name.contains("deno") || name.contains("yt-dlp") || name.contains("ffmpeg") {
                    parts.push(e.path().display().to_string());
                }
            }
        }
    }
    if parts.is_empty() { None } else { Some(parts.join(";")) }
}

fn find_winget_exe(exe_name: &str) -> Option<PathBuf> {
    let local = dirs::data_local_dir()?;
    let direct = local.join("Microsoft").join("WinGet").join("Links").join(exe_name);
    if direct.exists() {
        return Some(direct);
    }
    let pkgs = local.join("Microsoft").join("WinGet").join("Packages");
    let entries = std::fs::read_dir(&pkgs).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        if let Some(found) = find_file_recursive(&p, exe_name, 3) {
            return Some(found);
        }
    }
    None
}

fn find_file_recursive(dir: &Path, target_name: &str, depth: usize) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file()
            && p.file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case(target_name))
                .unwrap_or(false)
        {
            return Some(p);
        }
        if depth > 0 && p.is_dir() {
            if let Some(found) = find_file_recursive(&p, target_name, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn which(name: &str) -> Option<PathBuf> {
    let mut cmd = Command::new("where.exe");
    cmd.arg(name);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let first = text.lines().next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(PathBuf::from(first))
    }
}

fn parse_percent(line: &str) -> Option<f32> {
    let idx = line.find('%')?;
    let start = line[..idx]
        .rfind(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|i| i + 1)
        .unwrap_or(0);
    line[start..idx].trim().parse::<f32>().ok()
}

fn detect_image_ext_from_bytes(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Some("png");
    }
    if bytes.len() >= 6 && (&bytes[0..6] == b"GIF87a" || &bytes[0..6] == b"GIF89a") {
        return Some("gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        if brand == b"avif" || brand == b"avis" || brand == b"mif1" {
            return Some("avif");
        }
    }
    if bytes.len() >= 2 && &bytes[0..2] == b"BM" {
        return Some("bmp");
    }
    None
}

fn sanitize_stem(raw: &str) -> String {
    let s: String = raw
        .chars()
        .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    let trimmed = s.trim_matches(|c: char| c == ' ' || c == '.');
    if trimmed.is_empty() {
        format!("sequoia_image_{}", crate::storage::now_unix())
    } else if trimmed.len() > 80 {
        trimmed[..80].to_string()
    } else {
        trimmed.to_string()
    }
}

fn unique_dest_path(out_dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let ext = ext.trim_start_matches('.').to_ascii_lowercase();
    let first = out_dir.join(format!("{stem}.{ext}"));
    if !first.exists() {
        return first;
    }
    for n in 1..1000u32 {
        let candidate = out_dir.join(format!("{stem}_{n}.{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    out_dir.join(format!("{stem}_{}.{ext}", crate::storage::now_unix()))
}

fn curl_download_to(url: &str, dest: &Path, referer: Option<&str>) -> bool {
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-fsSL", "-L", "--max-time", "45",
        "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
    ]);
    if let Some(r) = referer.filter(|s| s.starts_with("http://") || s.starts_with("https://")) {
        cmd.arg("-H").arg(format!("Referer: {r}"));
    }
    cmd.arg("-o").arg(dest).arg("--").arg(url);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.status().map(|s| s.success()).unwrap_or(false)
        && dest.is_file()
        && std::fs::metadata(dest).map(|m| m.len() > 32).unwrap_or(false)
}

fn download_direct_media(
    url: &str,
    fallback_url: Option<&str>,
    referer: Option<&str>,
    desired_ext: Option<&str>,
    ffmpeg: Option<&Path>,
    out_dir: &Path,
) -> Result<String, String> {
    let _ = std::fs::create_dir_all(out_dir);
    let tmp_path = out_dir.join(format!(".sq_dl_{}.tmp", crate::storage::now_unix()));

    let mut url_ext_hint = String::new();
    let mut stem = String::new();

    if url.starts_with("data:image/") {
        let Some((header, b64)) = url.split_once(',') else {
            return Err("Invalid inline image data.".to_string());
        };
        let bytes = crate::storage::decode_base64(b64)
            .ok_or_else(|| "Failed decoding inline image.".to_string())?;
        std::fs::write(&tmp_path, &bytes).map_err(|e| format!("Failed saving image: {e}"))?;
        if let Some(mime) = header.strip_prefix("data:image/").and_then(|s| s.split(';').next()) {
            url_ext_hint = if mime == "jpeg" { "jpg".to_string() } else { mime.to_ascii_lowercase() };
        }
        stem = format!("sequoia_image_{}", crate::storage::now_unix());
    } else {
        let clean = url.split('?').next().unwrap_or(url);
        let raw_file = clean.rsplit('/').next().unwrap_or("media_download");
        if let Some((s, e)) = raw_file.rsplit_once('.') {
            if matches!(e.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp" | "gif" | "avif" | "bmp" | "mp4" | "mkv" | "webm" | "mov" | "mp3" | "wav" | "flac" | "m4a" | "ogg") {
                stem = sanitize_stem(s);
                url_ext_hint = if e.eq_ignore_ascii_case("jpeg") { "jpg".to_string() } else { e.to_ascii_lowercase() };
            }
        }
        if stem.is_empty() {
            stem = sanitize_stem(raw_file);
        }
        let mut ok = curl_download_to(url, &tmp_path, referer);
        if !ok {
            if let Some(fb) = fallback_url.filter(|s| !s.is_empty() && *s != url) {
                ok = curl_download_to(fb, &tmp_path, referer);
            }
        }
        if !ok {
            let _ = std::fs::remove_file(&tmp_path);
            return Err("Direct download failed.".to_string());
        }
    }

    // Inspect magic bytes so extension ALWAYS matches true media format!
    let mut head = [0u8; 32];
    let n = std::fs::File::open(&tmp_path)
        .and_then(|mut f| std::io::Read::read(&mut f, &mut head))
        .unwrap_or(0);
    let actual_ext = detect_image_ext_from_bytes(&head[..n])
        .map(String::from)
        .or_else(|| if !url_ext_hint.is_empty() { Some(url_ext_hint.clone()) } else { None })
        .unwrap_or_else(|| "jpg".to_string());

    let want_ext = desired_ext
        .map(|s| s.trim_start_matches('.').to_ascii_lowercase())
        .map(|s| if s == "jpeg" { "jpg".to_string() } else { s })
        .filter(|s| matches!(s.as_str(), "jpg" | "png" | "webp" | "gif" | "avif"));

    // Convert losslessly / max quality via ffmpeg when user specifically clicked JPG or PNG and source is e.g. WEBP/AVIF
    if let (Some(target), Some(ff)) = (want_ext.as_deref(), ffmpeg) {
        if (target == "jpg" || target == "png") && actual_ext != target && matches!(actual_ext.as_str(), "webp" | "avif" | "png" | "jpg" | "bmp") {
            let final_path = unique_dest_path(out_dir, &stem, target);
            let mut cmd = Command::new(ff);
            cmd.arg("-y").arg("-i").arg(&tmp_path);
            if target == "jpg" {
                cmd.args(["-q:v", "1"]);
            }
            cmd.arg(&final_path);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            if cmd.status().map(|s| s.success()).unwrap_or(false) && final_path.is_file() {
                let _ = std::fs::remove_file(&tmp_path);
                return Ok(final_path.file_name().unwrap_or_default().to_string_lossy().to_string());
            }
        }
    }

    let final_path = unique_dest_path(out_dir, &stem, &actual_ext);
    if std::fs::rename(&tmp_path, &final_path).is_err() {
        std::fs::copy(&tmp_path, &final_path).map_err(|e| format!("Failed saving file: {e}"))?;
        let _ = std::fs::remove_file(&tmp_path);
    }
    Ok(final_path.file_name().unwrap_or_default().to_string_lossy().to_string())
}
