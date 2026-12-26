// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefs {
    pub dark_theme: bool,
    pub default_width: u32,
    pub default_height: u32,
    pub history_limit: usize,
    pub checkerboard: bool,
    pub zoom_with_wheel: bool,
    pub show_rulers: bool,
    pub recent: Vec<String>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            dark_theme: true,
            default_width: 1280,
            default_height: 800,
            history_limit: 40,
            checkerboard: true,
            zoom_with_wheel: true,
            show_rulers: false,
            recent: Vec::new(),
        }
    }
}

impl Prefs {
    pub fn path() -> Option<PathBuf> {
        ProjectDirs::from("dev", "sadiqtbh", "LibrePix").map(|d| d.config_dir().join("prefs.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into()))
    }

    pub fn remember(&mut self, path: &str) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_string());
        self.recent.truncate(12);
    }
}
