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
    pub output_dir: PathBuf,
    inner: Mutex<DownloaderInner>,
}

struct DownloaderInner {
    next_id: u64,
    yt_dlp_cached: Option<PathBuf>,
    ffmpeg_cached: Option<PathBuf>,
    installing_tools: bool,
    install_status: String,
    items: Vec<DownloadItem>,
}

impl Downloader {
    pub fn new(app_data_dir: &Path) -> Arc<Self> {
        let bin_dir = app_data_dir.join("bin");
        let _ = std::fs::create_dir_all(&bin_dir);
        let output_dir = dirs::download_dir()
            .unwrap_or_else(|| app_data_dir.to_path_buf())
            .join("Sequoia");
        let _ = std::fs::create_dir_all(&output_dir);

        let local_yt = bin_dir.join("yt-dlp.exe");
        let local_ff = bin_dir.join("ffmpeg.exe");
        let dl = Arc::new(Self {
            bin_dir,
            output_dir,
            inner: Mutex::new(DownloaderInner {
                next_id: 1,
                yt_dlp_cached: if local_yt.exists() { Some(local_yt) } else { None },
                ffmpeg_cached: if local_ff.exists() { Some(local_ff) } else { None },
                installing_tools: false,
                install_status: String::new(),
                items: Vec::new(),
            }),
        });

        // Probe PATH asynchronously on startup so UI thread NEVER blocks on where.exe!
        let bg = dl.clone();
        thread::spawn(move || {
            bg.refresh_tools_cache();
        });
        dl
    }

    pub fn refresh_tools_cache(&self) {
        let local_yt = self.bin_dir.join("yt-dlp.exe");
        let yt = if local_yt.exists() { Some(local_yt) } else { which("yt-dlp") };
        let local_ff = self.bin_dir.join("ffmpeg.exe");
        let ff = if local_ff.exists() { Some(local_ff) } else { which("ffmpeg") };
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
        self.inner.lock().ok().and_then(|g| g.yt_dlp_cached.clone())
    }

    pub fn ffmpeg_path(&self) -> Option<PathBuf> {
        let local = self.bin_dir.join("ffmpeg.exe");
        if local.exists() {
            return Some(local);
        }
        self.inner.lock().ok().and_then(|g| g.ffmpeg_cached.clone())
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
            output_dir: self.output_dir.display().to_string(),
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
            let status = Command::new("winget")
                .args([
                    "install",
                    "--id",
                    "yt-dlp.yt-dlp",
                    "--accept-package-agreements",
                    "--accept-source-agreements",
                    "--silent",
                ])
                .status();

            let ff_status = Command::new("winget")
                .args([
                    "install",
                    "--id",
                    "Gyan.FFmpeg",
                    "--accept-package-agreements",
                    "--accept-source-agreements",
                    "--silent",
                ])
                .status();

            this.refresh_tools_cache();
            let mut g = this.inner.lock().unwrap();
            g.installing_tools = false;
            match (status, ff_status) {
                (Ok(s1), Ok(s2)) if s1.success() && s2.success() => {
                    g.install_status = "Ready! Highest quality downloads enabled.".to_string();
                }
                _ => {
                    g.install_status =
                        "Install finished — restart Sequoia if PATH updated, or install yt-dlp/ffmpeg manually."
                            .to_string();
                }
            }
            drop(g);
            on_update();
        });
    }

    pub fn start_download<F>(self: &Arc<Self>, url: String, mode: DownloadMode, on_update: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let Some(yt_dlp) = self.yt_dlp_path() else {
            let mut g = self.inner.lock().unwrap();
            g.install_status = "yt-dlp not found. Click 'Install Tools' below first.".to_string();
            drop(g);
            on_update();
            return;
        };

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
                    status: "Starting...".to_string(),
                    progress: 0.0,
                    done: false,
                    failed: false,
                    output_dir: self.output_dir.display().to_string(),
                },
            );
            if g.items.len() > 20 {
                g.items.truncate(20);
            }
            id
        };
        on_update();

        let this = self.clone();
        let out_dir = self.output_dir.clone();
        let ffmpeg = self.ffmpeg_path();

        thread::spawn(move || {
            let mut cmd = Command::new(yt_dlp);
            cmd.arg("--newline")
                .arg("--no-warnings")
                .arg("-P")
                .arg(&out_dir)
                .arg("-o")
                .arg("%(title)s.%(ext)s");

            if let Some(ff) = ffmpeg {
                if let Some(parent) = ff.parent() {
                    cmd.arg("--ffmpeg-location").arg(parent);
                }
            }

            match mode {
                DownloadMode::Video => {
                    cmd.args(["-f", "bv*+ba/b", "--merge-output-format", "mp4"]);
                }
                DownloadMode::Audio => {
                    cmd.args(["-x", "--audio-format", "mp3", "--audio-quality", "0"]);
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
                    this.update_item(id, &format!("Failed: {e}"), 0.0, true, true);
                    on_update();
                    return;
                }
            };

            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    if let Some(pct) = parse_percent(&line) {
                        this.update_item(id, line.trim(), pct, false, false);
                        on_update();
                    } else if line.contains("[Merger]") || line.contains("[ExtractAudio]") {
                        this.update_item(id, "Finalizing highest quality...", 99.0, false, false);
                        on_update();
                    }
                }
            }

            let exit = child.wait();
            match exit {
                Ok(s) if s.success() => {
                    this.update_item(id, "Saved to Downloads\\Sequoia", 100.0, true, false);
                }
                _ => {
                    this.update_item(id, "Download failed — check link or ffmpeg.", 0.0, true, true);
                }
            }
            on_update();
        });
    }

    pub fn open_downloads_folder(&self) {
        #[cfg(target_os = "windows")]
        {
            let _ = Command::new("explorer.exe").arg(&self.output_dir).spawn();
        }
    }

    fn update_item(&self, id: u64, status: &str, progress: f32, done: bool, failed: bool) {
        if let Ok(mut g) = self.inner.lock() {
            if let Some(item) = g.items.iter_mut().find(|i| i.id == id) {
                item.status = status.chars().take(68).collect();
                item.progress = progress.clamp(0.0, 100.0);
                item.done = done;
                item.failed = failed;
            }
        }
    }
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
