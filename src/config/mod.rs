mod autostart;
mod i18n;

pub use autostart::{is_autostart_enabled, set_autostart};
pub use i18n::{Language, Translations, tr};

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

fn default_notifications_enabled() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub enabled_device_ids: HashSet<String>,
    pub poll_interval_minutes: u32,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_notifications_enabled")]
    pub notifications_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled_device_ids: HashSet::new(),
            poll_interval_minutes: 5,
            language: Language::default(),
            notifications_enabled: true,
        }
    }
}

impl AppConfig {
    fn ads_path() -> Option<String> {
        std::env::current_exe()
            .ok()
            .map(|path| format!("{}:config", path.display()))
    }

    fn fallback_path() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(|appdata| {
            PathBuf::from(appdata)
                .join("setupercent")
                .join("config.json")
        })
    }

    fn legacy_path() -> Option<PathBuf> {
        std::env::current_exe().ok().map(|mut path| {
            path.set_file_name("setupercent.json");
            path
        })
    }

    fn parse(content: &str) -> Option<Self> {
        let mut cfg = serde_json::from_str::<AppConfig>(content).ok()?;
        cfg.poll_interval_minutes = cfg.poll_interval_minutes.clamp(1, 60);
        Some(cfg)
    }

    pub fn load() -> Self {
        if let Some(path) = Self::ads_path()
            && let Ok(content) = fs::read_to_string(&path)
            && let Some(cfg) = Self::parse(&content)
        {
            return cfg;
        }
        if let Some(path) = Self::fallback_path()
            && let Ok(content) = fs::read_to_string(&path)
            && let Some(cfg) = Self::parse(&content)
        {
            return cfg;
        }
        if let Some(path) = Self::legacy_path()
            && let Ok(content) = fs::read_to_string(&path)
            && let Some(cfg) = Self::parse(&content)
        {
            cfg.save();
            let _ = fs::remove_file(&path);
            return cfg;
        }
        Self::default()
    }

    pub fn save(&self) {
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        if let Some(path) = Self::ads_path()
            && fs::write(&path, &json).is_ok()
        {
            return;
        }
        if let Some(path) = Self::fallback_path()
            && let Some(parent) = path.parent()
            && fs::create_dir_all(parent).is_ok()
        {
            let _ = fs::write(path, json);
        }
    }
}