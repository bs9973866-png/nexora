use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub game_directory: PathBuf,
    pub java_path: Option<PathBuf>,
    pub min_memory_mb: u32,
    pub max_memory_mb: u32,
    pub width: u32,
    pub height: u32,
    pub language: String,
    pub close_on_launch: bool,
    pub download_concurrency: usize,
}
impl Default for Settings {
    fn default() -> Self {
        let game_directory = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("NEXORA").join(".minecraft");
        Self {
            game_directory, java_path: None, min_memory_mb: 512,
            max_memory_mb: 4096, width: 1280, height: 720,
            language: "ru-RU".into(), close_on_launch: false,
            download_concurrency: 6,
        }
    }
}
impl Settings {
    pub fn path() -> Result<PathBuf> {
        let root = dirs::config_dir().context("Cannot locate OS config directory")?;
        Ok(root.join("NEXORA").join("settings.json"))
    }
    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() { return Ok(Self::default()); }
        let raw = fs::read_to_string(&path).with_context(|| format!("Reading {}", path.display()))?;
        let mut settings: Self = serde_json::from_str(&raw).context("Parsing settings.json")?;
        settings.validate();
        Ok(settings)
    }
    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        self.save_to(&path)
    }
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        let mut safe = self.clone();
        safe.validate();
        let data = serde_json::to_vec_pretty(&safe)?;
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, data)?;
        // std::fs::rename does not replace an existing destination on Windows.
        if path.exists() {
            fs::remove_file(path).context("Removing previous settings file")?;
        }
        fs::rename(temp, path).context("Replacing settings file")?;
        Ok(())
    }
    pub fn validate(&mut self) {
        self.min_memory_mb = self.min_memory_mb.clamp(256, 65536);
        self.max_memory_mb = self.max_memory_mb.clamp(self.min_memory_mb, 65536);
        self.width = self.width.clamp(640, 7680);
        self.height = self.height.clamp(480, 4320);
        self.download_concurrency = self.download_concurrency.clamp(1, 16);
        if self.language.trim().is_empty() { self.language = "ru-RU".into(); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamps_unsafe_values() {
        let mut s = Settings { min_memory_mb: 0, max_memory_mb: 1, width: 1, height: 1, download_concurrency: 99, ..Default::default() };
        s.validate();
        assert_eq!(s.min_memory_mb, 256);
        assert_eq!(s.max_memory_mb, 256);
        assert_eq!(s.width, 640);
        assert_eq!(s.height, 480);
        assert_eq!(s.download_concurrency, 16);
    }
    #[test]
    fn saves_and_loads_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let s = Settings::default();
        s.save_to(&path).unwrap();
        let loaded: Settings = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(loaded.language, "ru-RU");

        let mut updated = loaded;
        updated.width = 1600;
        updated.save_to(&path).unwrap();
        let reloaded: Settings = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(reloaded.width, 1600);
    }
}
