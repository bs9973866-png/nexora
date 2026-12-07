use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalProfile {
    pub id: Uuid,
    pub name: String,
    pub kind: ProfileKind,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProfileKind { Offline }
impl LocalProfile {
    pub fn new(name: &str) -> Result<Self> {
        let name = name.trim();
        if name.is_empty() || name.len() > 16 || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            bail!("Player name must be 1-16 ASCII letters, digits or underscores");
        }
        Ok(Self { id: Uuid::new_v4(), name: name.to_owned(), kind: ProfileKind::Offline })
    }
}
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ProfileStore { pub profiles: Vec<LocalProfile>, pub selected: Option<Uuid> }
impl ProfileStore {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() { return Ok(Self::default()); }
        let raw = fs::read(path)?;
        Ok(serde_json::from_slice(&raw).context("Invalid profiles file")?)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        // Windows rename cannot replace an existing destination.
        if path.exists() {
            fs::remove_file(path).context("Removing previous profiles file")?;
        }
        fs::rename(tmp, path).context("Replacing profiles file")?;
        Ok(())
    }
    pub fn add_offline(&mut self, name: &str) -> Result<&LocalProfile> {
        let profile = LocalProfile::new(name)?;
        self.profiles.push(profile);
        let index = self.profiles.len() - 1;
        self.selected = Some(self.profiles[index].id);
        Ok(&self.profiles[index])
    }
    pub fn remove(&mut self, id: Uuid) {
        self.profiles.retain(|p| p.id != id);
        if self.selected == Some(id) { self.selected = self.profiles.first().map(|p| p.id); }
    }
    pub fn selected(&self) -> Option<&LocalProfile> {
        self.profiles.iter().find(|p| Some(p.id) == self.selected)
    }
    pub fn default_path(root: &Path) -> PathBuf { root.join("profiles.json") }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_names_and_selects_new_profile() {
        let mut store = ProfileStore::default();
        assert!(store.add_offline("../bad").is_err());
        store.add_offline("Player_01").unwrap();
        assert_eq!(store.selected().unwrap().name, "Player_01");

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profiles.json");
        store.save(&path).unwrap();
        store.add_offline("Player_02").unwrap();
        store.save(&path).unwrap();
        let loaded = ProfileStore::load(&path).unwrap();
        assert_eq!(loaded.profiles.len(), 2);
        assert_eq!(loaded.selected().unwrap().name, "Player_02");
    }
}
