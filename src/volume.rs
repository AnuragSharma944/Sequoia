use serde::Serialize;

/// Embeds the exact same standalone Manifest V3 Volume Booster engine used in Chrome/Edge/Brave/Arc!
pub const SEQUOIA_VOLUME_JS: &str =
    include_str!("../extensions/sequoia-volume-booster/volume-booster.js");

#[derive(Debug, Clone, Serialize)]
pub struct VolumeBoosterConfig {
    pub enabled: bool,
    pub boost: u32,
    pub limiter: bool,
}

impl VolumeBoosterConfig {
    pub fn build_init_script(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string());
        format!(
            "window.__SEQUOIA_VOLUME_BUILTIN__ = true;\nwindow.__SEQUOIA_VOLUME_CONFIG__ = {json};\n{SEQUOIA_VOLUME_JS}"
        )
    }

    pub fn build_apply_script(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string());
        format!("window.__SEQUOIA_VOLUME_APPLY__ && window.__SEQUOIA_VOLUME_APPLY__({json});")
    }
}
