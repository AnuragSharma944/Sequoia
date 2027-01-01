use serde::Serialize;

/// Embeds the exact same standalone Manifest V3 engine used in Chrome/Edge/Brave/Arc!
pub const SEQUOIA_DARK_JS: &str = include_str!("../extensions/sequoia-dark/sequoia-dark.js");

#[derive(Debug, Clone, Serialize)]
pub struct DarkModeConfig {
    pub enabled: bool,
    #[serde(rename = "disabledHosts")]
    pub disabled_hosts: Vec<String>,
    pub brightness: u32,
    pub contrast: u32,
}

impl DarkModeConfig {
    pub fn build_init_script(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string());
        format!(
            "window.__SEQUOIA_DARK_BUILTIN__ = true;\nwindow.__SEQUOIA_DARK_CONFIG__ = {json};\n{SEQUOIA_DARK_JS}"
        )
    }

    pub fn build_apply_script(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string());
        format!("window.__SEQUOIA_DARK_APPLY__ && window.__SEQUOIA_DARK_APPLY__({json});")
    }
}
