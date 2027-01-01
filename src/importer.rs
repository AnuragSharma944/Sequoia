use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct DetectedBrowser {
    pub id: String,
    pub name: String,
    pub kind: String, // "chromium" | "gecko"
    pub profile_path: String,
    pub has_bookmarks: bool,
    pub has_history: bool,
}

#[derive(Debug, Clone)]
pub struct ImportedBookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct ImportedHistory {
    pub title: String,
    pub url: String,
    pub visit_count: u32,
}

pub fn detect_browsers() -> Vec<DetectedBrowser> {
    let mut found = Vec::new();
    let local = dirs::data_local_dir().unwrap_or_default();
    let roaming = dirs::config_dir().unwrap_or_default();

    let chromium_candidates: Vec<(&str, &str, PathBuf)> = vec![
        ("chrome", "Google Chrome", local.join("Google").join("Chrome").join("User Data").join("Default")),
        ("brave", "Brave", local.join("BraveSoftware").join("Brave-Browser").join("User Data").join("Default")),
        ("edge", "Microsoft Edge", local.join("Microsoft").join("Edge").join("User Data").join("Default")),
        ("vivaldi", "Vivaldi", local.join("Vivaldi").join("User Data").join("Default")),
        ("opera", "Opera", roaming.join("Opera Software").join("Opera Stable")),
        ("opera_gx", "Opera GX", roaming.join("Opera Software").join("Opera GX Stable")),
        ("arc", "Arc", local.join("Arc").join("User Data").join("Default")),
    ];

    for (id, name, dir) in chromium_candidates {
        if dir.is_dir() {
            let has_bm = dir.join("Bookmarks").is_file();
            let has_hist = dir.join("History").is_file();
            if has_bm || has_hist {
                found.push(DetectedBrowser {
                    id: id.to_string(),
                    name: name.to_string(),
                    kind: "chromium".to_string(),
                    profile_path: dir.display().to_string(),
                    has_bookmarks: has_bm,
                    has_history: has_hist,
                });
            }
        }
    }

    // Arc Windows Store package path fallback
    if !found.iter().any(|b| b.id == "arc") {
        let pkgs = local.join("Packages");
        if let Ok(entries) = fs::read_dir(&pkgs) {
            for e in entries.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with("TheBrowserCompany.Arc") {
                    let dir = e.path().join("LocalCache").join("Local").join("Arc").join("User Data").join("Default");
                    if dir.is_dir() {
                        let has_bm = dir.join("Bookmarks").is_file();
                        let has_hist = dir.join("History").is_file();
                        if has_bm || has_hist {
                            found.push(DetectedBrowser {
                                id: "arc".to_string(),
                                name: "Arc".to_string(),
                                kind: "chromium".to_string(),
                                profile_path: dir.display().to_string(),
                                has_bookmarks: has_bm,
                                has_history: has_hist,
                            });
                            break;
                        }
                    }
                }
            }
        }
    }

    // Gecko browsers (Zen Browser & Firefox) — pick the newest modified profile with places.sqlite
    for (id, name, root) in [
        ("zen", "Zen Browser", roaming.join("zen").join("Profiles")),
        ("firefox", "Firefox", roaming.join("Mozilla").join("Firefox").join("Profiles")),
    ] {
        if let Some(profile_dir) = newest_gecko_profile(&root) {
            let places = profile_dir.join("places.sqlite");
            if places.is_file() {
                found.push(DetectedBrowser {
                    id: id.to_string(),
                    name: name.to_string(),
                    kind: "gecko".to_string(),
                    profile_path: profile_dir.display().to_string(),
                    has_bookmarks: true,
                    has_history: true,
                });
            }
        }
    }

    found
}

fn newest_gecko_profile(profiles_root: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(profiles_root).ok()?;
    let mut best: Option<(std::time::SystemTime, u64, PathBuf)> = None;
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let places = p.join("places.sqlite");
        if let Ok(meta) = fs::metadata(&places) {
            let mtime = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            let len = meta.len();
            let replace = match &best {
                None => true,
                Some((bm, bl, _)) => len > 0 && (*bl == 0 || mtime > *bm),
            };
            if replace {
                best = Some((mtime, len, p));
            }
        }
    }
    best.map(|(_, _, p)| p)
}

pub fn read_browser_data(
    browser: &DetectedBrowser,
    want_bookmarks: bool,
    want_history: bool,
) -> (Vec<ImportedBookmark>, Vec<ImportedHistory>, Option<String>) {
    let profile = PathBuf::from(&browser.profile_path);
    let mut bms = Vec::new();
    let mut hist = Vec::new();
    let mut err = None;

    if browser.kind == "chromium" {
        if want_bookmarks {
            let bm_file = profile.join("Bookmarks");
            if bm_file.is_file() {
                match fs::read_to_string(&bm_file) {
                    Ok(raw) => match serde_json::from_str::<Value>(&raw) {
                        Ok(val) => collect_chromium_bookmarks(&val, &mut bms),
                        Err(e) => err = Some(format!("Bookmarks JSON error: {e}")),
                    },
                    Err(e) => err = Some(format!("Could not read Bookmarks: {e}")),
                }
            }
        }
        if want_history {
            let hist_file = profile.join("History");
            if hist_file.is_file() {
                match read_sqlite_copy(&hist_file, "SELECT url, title, visit_count FROM urls WHERE url LIKE 'http%' ORDER BY last_visit_time DESC LIMIT 300;") {
                    Ok(rows) => {
                        for (url, title, vc) in rows {
                            hist.push(ImportedHistory { url, title, visit_count: vc.max(1) });
                        }
                    }
                    Err(e) => {
                        if err.is_none() {
                            err = Some(e);
                        }
                    }
                }
            }
        }
    } else {
        // Firefox / Zen Browser (places.sqlite)
        let places = profile.join("places.sqlite");
        if places.is_file() {
            if want_bookmarks {
                let q = "SELECT p.url, COALESCE(b.title, p.title, ''), 1 FROM moz_bookmarks b JOIN moz_places p ON b.fk = p.id WHERE b.type = 1 AND p.url LIKE 'http%' LIMIT 500;";
                match read_sqlite_copy(&places, q) {
                    Ok(rows) => {
                        for (url, title, _) in rows {
                            bms.push(ImportedBookmark { title, url });
                        }
                    }
                    Err(e) => err = Some(e),
                }
            }
            if want_history {
                let q = "SELECT url, COALESCE(title, ''), COALESCE(visit_count, 1) FROM moz_places WHERE url LIKE 'http%' AND visit_count > 0 ORDER BY last_visit_date DESC LIMIT 300;";
                match read_sqlite_copy(&places, q) {
                    Ok(rows) => {
                        for (url, title, vc) in rows {
                            hist.push(ImportedHistory { url, title, visit_count: vc.max(1) });
                        }
                    }
                    Err(e) => {
                        if err.is_none() {
                            err = Some(e);
                        }
                    }
                }
            }
        }
    }

    (bms, hist, err)
}

fn collect_chromium_bookmarks(root: &Value, out: &mut Vec<ImportedBookmark>) {
    if let Some(roots) = root.get("roots").and_then(|v| v.as_object()) {
        for (_k, node) in roots {
            walk_chromium_node(node, out);
        }
    }
}

fn walk_chromium_node(node: &Value, out: &mut Vec<ImportedBookmark>) {
    if out.len() >= 1000 {
        return;
    }
    let kind = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if kind == "url" {
        if let Some(url) = node.get("url").and_then(|v| v.as_str()) {
            if url.starts_with("http://") || url.starts_with("https://") {
                let title = node.get("name").and_then(|v| v.as_str()).unwrap_or(url).to_string();
                out.push(ImportedBookmark { title, url: url.to_string() });
            }
        }
    }
    if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        for ch in children {
            walk_chromium_node(ch, out);
        }
    }
}

pub fn parse_html_bookmarks(html: &str) -> Vec<ImportedBookmark> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut idx = 0;
    while out.len() < 1000 {
        let Some(pos) = lower[idx..].find("<a ") else { break; };
        let start = idx + pos;
        let Some(end_tag) = html[start..].find('>') else { break; };
        let attrs = &html[start..start + end_tag];
        let after_tag = start + end_tag + 1;
        let Some(close_pos) = lower[after_tag..].find("</a>") else { break; };
        let title = html[after_tag..after_tag + close_pos].trim().to_string();
        idx = after_tag + close_pos + 4;

        let attrs_lower = attrs.to_ascii_lowercase();
        if let Some(hpos) = attrs_lower.find("href=\"") {
            let ustart = hpos + 6;
            if let Some(uend) = attrs[ustart..].find('"') {
                let url = &attrs[ustart..ustart + uend];
                if url.starts_with("http://") || url.starts_with("https://") {
                    out.push(ImportedBookmark {
                        title: if title.is_empty() { url.to_string() } else { title },
                        url: url.to_string(),
                    });
                }
            }
        }
    }
    out
}

#[cfg(target_os = "windows")]
fn read_sqlite_copy(src: &Path, sql: &str) -> Result<Vec<(String, String, u32)>, String> {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
    use windows_core::s;

    let tmp_name = format!("sequoia_imp_{}_{}.sqlite", std::process::id(), crate::storage::now_unix());
    let tmp_path = std::env::temp_dir().join(tmp_name);
    fs::copy(src, &tmp_path).map_err(|e| format!("Could not copy DB (close browser if locked): {e}"))?;
    // Also copy WAL file if present so latest history/bookmarks aren't missed!
    let wal_src = PathBuf::from(format!("{}-wal", src.display()));
    let wal_tmp = PathBuf::from(format!("{}-wal", tmp_path.display()));
    let has_wal = wal_src.is_file() && fs::copy(&wal_src, &wal_tmp).is_ok();

    type OpenFn = unsafe extern "C" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
    type CloseFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    type PrepFn = unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int;
    type StepFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    type FinFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    type ColTextFn = unsafe extern "C" fn(*mut c_void, c_int) -> *const c_char;
    type ColIntFn = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;

    let mut rows = Vec::new();
    let result = (|| -> Result<(), String> {
        unsafe {
            let lib = LoadLibraryA(s!("winsqlite3.dll")).map_err(|_| "winsqlite3.dll not available".to_string())?;
            macro_rules! sym {
                ($name:literal, $ty:ty) => {{
                    let addr = GetProcAddress(lib, s!($name)).ok_or_else(|| format!("Missing {}", $name))?;
                    std::mem::transmute::<_, $ty>(addr)
                }};
            }
            let open: OpenFn = sym!("sqlite3_open_v2", OpenFn);
            let close: CloseFn = sym!("sqlite3_close", CloseFn);
            let prep: PrepFn = sym!("sqlite3_prepare_v2", PrepFn);
            let step: StepFn = sym!("sqlite3_step", StepFn);
            let fin: FinFn = sym!("sqlite3_finalize", FinFn);
            let col_text: ColTextFn = sym!("sqlite3_column_text", ColTextFn);
            let col_int: ColIntFn = sym!("sqlite3_column_int", ColIntFn);

            let c_path = CString::new(tmp_path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
            let c_sql = CString::new(sql).map_err(|e| e.to_string())?;
            let mut db: *mut c_void = std::ptr::null_mut();
            // SQLITE_OPEN_READONLY = 1
            if open(c_path.as_ptr(), &mut db, 1, std::ptr::null()) != 0 || db.is_null() {
                if !db.is_null() { close(db); }
                return Err("Could not open browser database".to_string());
            }
            let mut stmt: *mut c_void = std::ptr::null_mut();
            if prep(db, c_sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut()) != 0 || stmt.is_null() {
                close(db);
                return Err("Could not query browser database".to_string());
            }
            while step(stmt) == 100 {
                // SQLITE_ROW = 100
                let u_ptr = col_text(stmt, 0);
                let t_ptr = col_text(stmt, 1);
                let vc = col_int(stmt, 2);
                let url = if u_ptr.is_null() { String::new() } else { CStr::from_ptr(u_ptr).to_string_lossy().to_string() };
                let title = if t_ptr.is_null() { String::new() } else { CStr::from_ptr(t_ptr).to_string_lossy().to_string() };
                if url.starts_with("http://") || url.starts_with("https://") {
                    rows.push((url, title, vc.max(0) as u32));
                }
            }
            fin(stmt);
            close(db);
        }
        Ok(())
    })();

    let _ = fs::remove_file(&tmp_path);
    if has_wal {
        let _ = fs::remove_file(&wal_tmp);
    }
    result.map(|_| rows)
}

#[cfg(not(target_os = "windows"))]
fn read_sqlite_copy(_src: &Path, _sql: &str) -> Result<Vec<(String, String, u32)>, String> {
    Err("SQLite import is currently Windows-only".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_html_bookmarks_export() {
        let html = r#"<DL><DT><A HREF="https://github.com/AnuragSharma944/Sequoia">Sequoia</A><DT><A HREF="https://example.com/">Example</A></DL>"#;
        let items = parse_html_bookmarks(html);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "Sequoia");
        assert_eq!(items[1].url, "https://example.com/");
    }
}
