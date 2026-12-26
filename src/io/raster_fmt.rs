// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use crate::engine::raster::Raster;
use crate::error::{LpError, LpResult};
use image::{DynamicImage, ImageBuffer, ImageFormat, RgbaImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

pub fn load(path: &Path) -> LpResult<Raster> {
    let img = image::open(path).map_err(|e| {
        LpError::Corrupt(format!("{} ({e})", path.display()))
    })?;
    let rgba = img.to_rgba8();
    Raster::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
}

fn to_image(raster: &Raster) -> LpResult<RgbaImage> {
    ImageBuffer::from_raw(raster.width, raster.height, raster.pixels.clone()).ok_or_else(|| {
        LpError::Save("pixel buffer could not be wrapped as an image".into())
    })
}

pub fn save_png(raster: &Raster, path: &Path) -> LpResult<()> {
    to_image(raster)?
        .save_with_format(path, ImageFormat::Png)
        .map_err(|e| LpError::Save(e.to_string()))
}

pub fn save_jpeg(raster: &Raster, path: &Path, quality: u8) -> LpResult<()> {
    let rgb = DynamicImage::ImageRgba8(to_image(raster)?).to_rgb8();
    let file = File::create(path).map_err(|e| LpError::io(path, e))?;
    let mut writer = BufWriter::new(file);
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, quality.clamp(1, 100));
    encoder
        .encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)
        .map_err(|e| LpError::Save(e.to_string()))
}

pub fn save_webp(raster: &Raster, path: &Path) -> LpResult<()> {
    to_image(raster)?
        .save_with_format(path, ImageFormat::WebP)
        .map_err(|e| LpError::Save(e.to_string()))
}

pub fn save_bmp(raster: &Raster, path: &Path) -> LpResult<()> {
    to_image(raster)?
        .save_with_format(path, ImageFormat::Bmp)
        .map_err(|e| LpError::Save(e.to_string()))
}

pub fn save_tiff(raster: &Raster, path: &Path) -> LpResult<()> {
    to_image(raster)?
        .save_with_format(path, ImageFormat::Tiff)
        .map_err(|e| LpError::Save(e.to_string()))
}

pub fn encode_png_bytes(raster: &Raster) -> LpResult<Vec<u8>> {
    let mut buf = Vec::new();
    to_image(raster)?
        .write_to(&mut std::io::Cursor::new(&mut buf), ImageFormat::Png)
        .map_err(|e| LpError::Save(e.to_string()))?;
    Ok(buf)
}

pub fn decode_png_bytes(bytes: &[u8]) -> LpResult<Raster> {
    let img = image::load_from_memory_with_format(bytes, ImageFormat::Png)
        .map_err(|e| LpError::Corrupt(e.to_string()))?;
    let rgba = img.to_rgba8();
    Raster::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
}
