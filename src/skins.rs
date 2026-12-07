use anyhow::{bail, Context, Result};
use eframe::egui;
use image::{GenericImageView, ImageReader};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skin {
    pub id: Uuid,
    pub name: String,
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub model: SkinModel,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SkinModel { Classic, Slim }

impl Skin {
    /// Import a Minecraft skin PNG. Supported layouts: 64x64 and legacy 64x32.
    pub fn import(source: &Path, skins_dir: &Path, model: SkinModel) -> Result<Self> {
        let image = ImageReader::open(source)?.with_guessed_format()?.decode()
            .context("The selected file is not a readable image")?;
        let (width, height) = image.dimensions();
        if width != 64 || (height != 64 && height != 32) {
            bail!("Minecraft skin must be 64x64 or legacy 64x32 PNG (got {width}x{height})");
        }
        fs::create_dir_all(skins_dir)?;
        let id = Uuid::new_v4();
        let destination = skins_dir.join(format!("{id}.png"));
        image.save_with_format(&destination, image::ImageFormat::Png)
            .context("Could not save imported skin as PNG")?;
        let name = source.file_stem().and_then(|s| s.to_str()).unwrap_or("Minecraft skin")
            .chars().take(48).collect::<String>();
        Ok(Self { id, name, path: destination, width, height, model })
    }
    pub fn load_texture(ctx: &egui::Context, path: &Path) -> Result<egui::TextureHandle> {
        let image = ImageReader::open(path)?.with_guessed_format()?.decode()?.to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let pixels = image.into_raw();
        let color = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
        Ok(ctx.load_texture("nexora-skin", color, egui::TextureOptions::NEAREST))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_non_skin_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wrong.png");
        image::RgbaImage::new(128, 128).save(&path).unwrap();
        assert!(Skin::import(&path, &dir.path().join("skins"), SkinModel::Classic).is_err());
    }
    #[test]
    fn imports_valid_skin() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("skin.png");
        image::RgbaImage::new(64, 64).save(&path).unwrap();
        let skin = Skin::import(&path, &dir.path().join("skins"), SkinModel::Slim).unwrap();
        assert_eq!((skin.width, skin.height), (64,64));
        assert!(skin.path.exists());
    }
}
