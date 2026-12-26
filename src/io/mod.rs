// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
pub mod lpx;
pub mod psd;
pub mod raster_fmt;

use crate::engine::document::Document;
use crate::error::{LpError, LpResult};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Png,
    Jpeg,
    Webp,
    Bmp,
    Tiff,
    Psd,
    Lpx,
}

impl FileKind {
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "png" => FileKind::Png,
            "jpg" | "jpeg" => FileKind::Jpeg,
            "webp" => FileKind::Webp,
            "bmp" => FileKind::Bmp,
            "tif" | "tiff" => FileKind::Tiff,
            "psd" => FileKind::Psd,
            "lpx" => FileKind::Lpx,
            _ => return None,
        })
    }

    pub fn keeps_layers(self) -> bool {
        matches!(self, FileKind::Psd | FileKind::Lpx)
    }
}

pub fn open_document(path: &Path) -> LpResult<Document> {
    if !path.exists() {
        return Err(LpError::NotFound(path.to_path_buf()));
    }
    let kind = FileKind::from_path(path).ok_or_else(|| {
        LpError::UnsupportedFormat(path.display().to_string())
    })?;
    let mut doc = match kind {
        FileKind::Lpx => lpx::load(path)?,
        FileKind::Psd => psd::load(path)?,
        _ => {
            let raster = raster_fmt::load(path)?;
            let title = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled")
                .to_string();
            Document::from_raster(raster, title)
        }
    };
    doc.path = Some(path.to_path_buf());
    doc.dirty = false;
    if doc.title == "Untitled" {
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            doc.title = stem.to_string();
        }
    }
    Ok(doc)
}

pub fn save_document(doc: &Document, path: &Path, jpeg_quality: u8) -> LpResult<()> {
    let kind = FileKind::from_path(path).ok_or_else(|| {
        LpError::UnsupportedFormat(path.display().to_string())
    })?;
    match kind {
        FileKind::Lpx => lpx::save(doc, path),
        FileKind::Psd => psd::save(doc, path),
        FileKind::Png => raster_fmt::save_png(&doc.composite()?, path),
        FileKind::Jpeg => raster_fmt::save_jpeg(&doc.composite_opaque()?, path, jpeg_quality),
        FileKind::Webp => raster_fmt::save_webp(&doc.composite()?, path),
        FileKind::Bmp => raster_fmt::save_bmp(&doc.composite_opaque()?, path),
        FileKind::Tiff => raster_fmt::save_tiff(&doc.composite()?, path),
    }
}

pub fn export_flat(doc: &Document, path: &Path, jpeg_quality: u8, scale: f32) -> LpResult<()> {
    let mut raster = doc.composite()?;
    if (scale - 1.0).abs() > 0.001 {
        let w = ((raster.width as f32 * scale).round() as u32).max(1);
        let h = ((raster.height as f32 * scale).round() as u32).max(1);
        raster = raster.resized(w, h)?;
    }
    let kind = FileKind::from_path(path).ok_or_else(|| {
        LpError::UnsupportedFormat(path.display().to_string())
    })?;
    match kind {
        FileKind::Png => raster_fmt::save_png(&raster, path),
        FileKind::Jpeg => raster_fmt::save_jpeg(&crate::engine::composite::flatten_on_white(&raster), path, jpeg_quality),
        FileKind::Webp => raster_fmt::save_webp(&raster, path),
        FileKind::Bmp => raster_fmt::save_bmp(&crate::engine::composite::flatten_on_white(&raster), path),
        FileKind::Tiff => raster_fmt::save_tiff(&raster, path),
        _ => Err(LpError::Message(
            "Export writes a flat image. Choose PNG, JPEG, WebP, BMP, or TIFF.".into(),
        )),
    }
}
