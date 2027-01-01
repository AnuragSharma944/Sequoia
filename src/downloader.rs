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
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadItem {
    pub id: u64,
    pub url: String,
    pub mode: DownloadMode,
    pub status: String,
    pub progress: f32,
    pub done: bool,
    pub failed: bool,
    pub output_dir: String,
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
        let dl = Arc::new(Self {
            bin_dir,
            default_output_dir,
            inner: Mutex::new(DownloaderInner {
                next_id: 1,
                output_dir,
                yt_dlp_cached: if local_yt.exists() { Some(local_yt) } else { None },
                ffmpeg_cached: if local_ff.exists() { Some(local_ff) } else { None },
                installing_tools: false,
                install_status: String::new(),
                items: Vec::new(),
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

    pub fn start_download<F>(self: &Arc<Self>, raw_url: String, mode: DownloadMode, on_update: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let url = raw_url.trim().to_string();
        if url.is_empty() {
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
                    status: "Starting yt-dlp...".to_string(),
                    progress: 2.0,
                    done: false,
                    failed: false,
                    output_dir: out_dir.display().to_string(),
                },
            );
            if g.items.len() > 20 {
                g.items.truncate(20);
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
            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    if let Some(pct) = parse_percent(&line) {
                        this.update_item(id, line.trim(), pct, false, false);
                        on_update();
                    } else if line.contains("Destination:") {
                        if let Some(name) = line.split("Destination:").nth(1) {
                            let base = Path::new(name.trim())
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            if !base.is_empty() {
                                last_file = base;
                            }
                        }
                        this.update_item(id, "Downloading stream...", 5.0, false, false);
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
                    let folder_name = out_dir.display().to_string();
                    let done_msg = if last_file.is_empty() {
                        format!("Saved to {folder_name}")
                    } else {
                        format!("Saved: {last_file}")
                    };
                    this.update_item(id, &done_msg, 100.0, true, false);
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
                    this.update_item(id, &msg, 0.0, true, true);
                }
            }
            on_update();
        });
    }

    pub fn open_downloads_folder(&self) {
        #[cfg(target_os = "windows")]
        {
            let dir = self.output_dir();
            let _ = std::fs::create_dir_all(&dir);
            let _ = Command::new("explorer.exe").arg(dir).spawn();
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
        }
    }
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
