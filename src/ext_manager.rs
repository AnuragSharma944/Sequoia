use std::path::{Path, PathBuf};
use std::process::Command;

pub const PROTON_PASS_ID: &str = "ghmbeldphafepmbegfdlkpapadhbakde";
pub const BITWARDEN_ID: &str = "nngceckbapebfimnlniiiahkandclblb";

/// Extracts a 32-character Chrome Web Store extension ID from a raw ID or full CWS URL.
pub fn extract_cws_id(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.len() == 32 && s.chars().all(|c| c.is_ascii_lowercase() && ('a'..='p').contains(&c)) {
        return Some(s.to_string());
    }
    for part in s.split(['/', '?', '&', '=', '#']) {
        let p = part.trim().to_ascii_lowercase();
        if p.len() == 32 && p.chars().all(|c| ('a'..='p').contains(&c)) {
            return Some(p);
        }
    }
    None
}

/// Returns the byte offset where the embedded ZIP payload starts inside a CRX2 or CRX3 buffer.
pub fn crx_zip_offset(data: &[u8]) -> Option<usize> {
    if data.len() < 16 || &data[0..4] != b"Cr24" {
        // Already a plain ZIP?
        if data.len() >= 4 && &data[0..4] == b"PK\x03\x04" {
            return Some(0);
        }
        return None;
    }
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    match version {
        3 => {
            let header_len = u32::from_le_bytes([data[8], data[9], data[10], data[11]]) as usize;
            let off = 12usize.checked_add(header_len)?;
            if off < data.len() && &data[off..off.saturating_add(4)] == b"PK\x03\x04" {
                Some(off)
            } else if off < data.len() {
                // Fallback: locate first PK\x03\x04 near header end
                data[off..].windows(4).position(|w| w == b"PK\x03\x04").map(|p| off + p)
            } else {
                None
            }
        }
        2 => {
            let pub_len = u32::from_le_bytes([data[8], data[9], data[10], data[11]]) as usize;
            let sig_len = u32::from_le_bytes([data[12], data[13], data[14], data[15]]) as usize;
            let off = 16usize.checked_add(pub_len)?.checked_add(sig_len)?;
            if off < data.len() { Some(off) } else { None }
        }
        _ => None,
    }
}

/// Reads the manifest's `action.default_popup` or `browser_action.default_popup` (if present).
pub fn read_manifest_popup(ext_dir: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(ext_dir.join("manifest.json")).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    val.get("action")
        .and_then(|a| a.get("default_popup"))
        .and_then(|v| v.as_str())
        .or_else(|| {
            val.get("browser_action")
                .and_then(|a| a.get("default_popup"))
                .and_then(|v| v.as_str())
        })
        .map(|s| s.trim_start_matches('/').to_string())
        .filter(|s| !s.is_empty())
}

/// Downloads a Chrome Web Store CRX extension and unpacks it into `extensions_dir/<slug>/`.
/// Returns `(unpacked_dir, display_name)`.
pub fn install_cws_extension(extensions_dir: &Path, cws_id_or_url: &str, slug_hint: Option<&str>) -> Result<(PathBuf, String), String> {
    let id = extract_cws_id(cws_id_or_url)
        .ok_or_else(|| "Invalid Chrome Web Store extension ID or URL.".to_string())?;
    let slug = match slug_hint {
        Some(s) if !s.trim().is_empty() => {
            let clean: String = s
                .trim()
                .to_ascii_lowercase()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if clean.is_empty() || clean.starts_with('.') {
                return Err("Invalid extension folder name.".to_string());
            }
            clean
        }
        _ if id == PROTON_PASS_ID => "proton-pass".to_string(),
        _ if id == BITWARDEN_ID => "bitwarden".to_string(),
        _ => format!("cws-{id}"),
    };

    let _ = std::fs::create_dir_all(extensions_dir);
    let tmp_dir = extensions_dir.join(format!(".tmp_{slug}"));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("Failed creating temp dir: {e}"))?;

    let crx_path = tmp_dir.join("ext.crx");
    let zip_path = tmp_dir.join("ext.zip");
    let download_url = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&prodversion=131.0.0.0&acceptformat=crx2,crx3&x=id%3D{id}%26installsource%3Dondemand%26uc"
    );

    let mut curl = Command::new("curl.exe");
    curl.args([
        "-fsSL", "-L", "--max-time", "90",
        "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        "-o",
    ])
    .arg(&crx_path)
    .arg(&download_url);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        curl.creation_flags(0x0800_0000);
    }
    let status = curl.status().map_err(|e| format!("curl.exe error: {e}"))?;
    if !status.success() || !crx_path.is_file() {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Err("Failed downloading extension package from Chrome Web Store.".to_string());
    }

    let bytes = std::fs::read(&crx_path).map_err(|e| {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        format!("Failed reading extension package: {e}")
    })?;
    let Some(off) = crx_zip_offset(&bytes) else {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Err("Downloaded file is not a valid CRX/ZIP extension archive.".to_string());
    };
    std::fs::write(&zip_path, &bytes[off..]).map_err(|e| {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        format!("Failed writing zip archive: {e}")
    })?;
    let _ = std::fs::remove_file(&crx_path);

    let dest_dir = extensions_dir.join(&slug);
    let _ = std::fs::remove_dir_all(&dest_dir);
    std::fs::create_dir_all(&dest_dir).map_err(|e| {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        format!("Failed creating extension folder: {e}")
    })?;

    let mut tar = Command::new("tar.exe");
    tar.arg("-xf").arg(&zip_path).arg("-C").arg(&dest_dir);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        tar.creation_flags(0x0800_0000);
    }
    let tar_ok = tar.status().map(|s| s.success()).unwrap_or(false);
    let _ = std::fs::remove_dir_all(&tmp_dir);

    if !tar_ok || !dest_dir.join("manifest.json").is_file() {
        let _ = std::fs::remove_dir_all(&dest_dir);
        return Err("Failed extracting extension archive (manifest.json missing).".to_string());
    }
    // Remove Chromium reserved `_metadata` folder so WebView2 loads cleanly without errors
    let _ = std::fs::remove_dir_all(dest_dir.join("_metadata"));

    // Store CWS ID marker for UI/uninstall/metadata
    let _ = std::fs::write(dest_dir.join(".sequoia_cws_id"), &id);

    let name = match slug.as_str() {
        "proton-pass" => "Proton Pass".to_string(),
        "bitwarden" => "Bitwarden".to_string(),
        _ => std::fs::read_to_string(dest_dir.join("manifest.json"))
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(String::from))
            .filter(|n| !n.starts_with("__MSG_"))
            .unwrap_or_else(|| slug.clone()),
    };

    Ok((dest_dir, name))
}

/// Removes an installed extension folder safely inside `extensions_dir`.
pub fn uninstall_extension(extensions_dir: &Path, folder: &str) -> Result<(), String> {
    if folder.is_empty() || folder.contains("..") || folder.contains('/') || folder.contains('\\') {
        return Err("Invalid extension folder.".to_string());
    }
    let target = extensions_dir.join(folder);
    if target.is_dir() {
        std::fs::remove_dir_all(&target).map_err(|e| format!("Failed removing extension: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_cws_ids() {
        assert_eq!(extract_cws_id(PROTON_PASS_ID), Some(PROTON_PASS_ID.into()));
        assert_eq!(
            extract_cws_id("https://chromewebstore.google.com/detail/bitwarden-password-manage/nngceckbapebfimnlniiiahkandclblb"),
            Some(BITWARDEN_ID.into())
        );
        assert_eq!(extract_cws_id("https://example.com/not-an-ext"), None);
    }

    #[test]
    fn strips_crx3_header() {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"Cr24");
        buf.extend_from_slice(&3u32.to_le_bytes());
        buf.extend_from_slice(&4u32.to_le_bytes());
        buf.extend_from_slice(&[1, 2, 3, 4]);
        buf.extend_from_slice(b"PK\x03\x04dummy");
        assert_eq!(crx_zip_offset(&buf), Some(16));
    }
}
