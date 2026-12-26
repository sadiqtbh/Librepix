// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
//! Native LibrePix project format: a ZIP container with a JSON manifest and PNG layer payloads.

use crate::engine::adjust::Adjustment;
use crate::engine::blend::BlendMode;
use crate::engine::document::Document;
use crate::engine::layer::{Layer, LayerKind, Mask};
use crate::engine::raster::Raster;
use crate::engine::selection::Selection;
use crate::engine::shapes::ShapeLayer;
use crate::engine::styles::LayerStyles;
use crate::engine::text::TextLayer;
use crate::error::{LpError, LpResult};
use crate::io::raster_fmt::{decode_png_bytes, encode_png_bytes};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const MAGIC: &str = "LibrePix";
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Manifest {
    magic: String,
    version: u32,
    title: String,
    width: u32,
    height: u32,
    active: usize,
    fg: [u8; 4],
    bg: [u8; 4],
    next_id: u64,
    layers: Vec<LayerRecord>,
    selection: Option<String>,
    #[serde(default = "default_dpi")]
    dpi: f32,
}

fn default_dpi() -> f32 { 300.0 }

#[derive(Serialize, Deserialize)]
struct LayerRecord {
    id: u64,
    name: String,
    visible: bool,
    locked: bool,
    #[serde(default)]
    lock_transparent: bool,
    #[serde(default)]
    lock_pixels: bool,
    #[serde(default)]
    lock_position: bool,
    #[serde(default)]
    linked: bool,
    opacity: f32,
    fill: f32,
    blend: BlendMode,
    offset_x: i32,
    offset_y: i32,
    kind: KindRecord,
    pixels: Option<String>,
    mask: Option<MaskRecord>,
    children: Vec<LayerRecord>,
    #[serde(default)]
    styles: LayerStyles,
    #[serde(default)]
    clip: bool,
}

#[derive(Serialize, Deserialize)]
struct MaskRecord {
    enabled: bool,
    file: String,
}

#[derive(Serialize, Deserialize)]
enum KindRecord {
    Raster,
    Adjustment(Adjustment),
    Text(TextLayer),
    Shape(ShapeLayer),
    Group { expanded: bool },
}

pub fn save(doc: &Document, path: &Path) -> LpResult<()> {
    let file = File::create(path).map_err(|e| LpError::io(path, e))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut counter = 0u32;
    let layers = write_layers(&mut zip, opts, &doc.layers, &mut counter)?;
    let selection = if let Some(sel) = &doc.selection {
        let name = "selection.png".to_string();
        let raster = mask_to_raster(sel.width, sel.height, &sel.mask)?;
        zip.start_file(&name, opts)
            .map_err(|e| LpError::Save(e.to_string()))?;
        zip.write_all(&encode_png_bytes(&raster)?)
            .map_err(|e| LpError::Save(e.to_string()))?;
        Some(name)
    } else {
        None
    };
    let preview = doc.composite()?;
    zip.start_file("preview.png", opts)
        .map_err(|e| LpError::Save(e.to_string()))?;
    zip.write_all(&encode_png_bytes(&preview)?)
        .map_err(|e| LpError::Save(e.to_string()))?;
    let manifest = Manifest {
        magic: MAGIC.into(),
        version: VERSION,
        title: doc.title.clone(),
        width: doc.width,
        height: doc.height,
        active: doc.active,
        fg: doc.fg.to_array(),
        bg: doc.bg.to_array(),
        next_id: doc.next_id,
        layers,
        selection,
        dpi: doc.dpi,
    };
    zip.start_file("manifest.json", opts)
        .map_err(|e| LpError::Save(e.to_string()))?;
    zip.write_all(serde_json::to_string_pretty(&manifest).unwrap().as_bytes())
        .map_err(|e| LpError::Save(e.to_string()))?;
    zip.finish().map_err(|e| LpError::Save(e.to_string()))?;
    Ok(())
}

fn write_layers(
    zip: &mut ZipWriter<File>,
    opts: SimpleFileOptions,
    layers: &[Layer],
    counter: &mut u32,
) -> LpResult<Vec<LayerRecord>> {
    let mut out = Vec::new();
    for layer in layers {
        let pixels = if let Some(px) = &layer.pixels {
            let name = format!("layers/{:04}.png", *counter);
            *counter += 1;
            zip.start_file(&name, opts)
                .map_err(|e| LpError::Save(e.to_string()))?;
            zip.write_all(&encode_png_bytes(px)?)
                .map_err(|e| LpError::Save(e.to_string()))?;
            Some(name)
        } else {
            None
        };
        let mask = if let Some(mask) = &layer.mask {
            let name = format!("masks/{:04}.png", *counter);
            *counter += 1;
            let raster = mask_to_raster(mask.width, mask.height, &mask.data)?;
            zip.start_file(&name, opts)
                .map_err(|e| LpError::Save(e.to_string()))?;
            zip.write_all(&encode_png_bytes(&raster)?)
                .map_err(|e| LpError::Save(e.to_string()))?;
            Some(MaskRecord { enabled: mask.enabled, file: name })
        } else {
            None
        };
        let children = write_layers(zip, opts, &layer.children, counter)?;
        out.push(LayerRecord {
            id: layer.id,
            name: layer.name.clone(),
            visible: layer.visible,
            locked: layer.locked,
            lock_transparent: layer.lock_transparent,
            lock_pixels: layer.lock_pixels,
            lock_position: layer.lock_position,
            linked: layer.linked,
            opacity: layer.opacity,
            fill: layer.fill,
            blend: layer.blend,
            offset_x: layer.offset_x,
            offset_y: layer.offset_y,
            kind: match &layer.kind {
                LayerKind::Raster => KindRecord::Raster,
                LayerKind::Adjustment(a) => KindRecord::Adjustment(a.clone()),
                LayerKind::Text(t) => KindRecord::Text(t.clone()),
                LayerKind::Shape(s) => KindRecord::Shape(s.clone()),
                LayerKind::Group { expanded } => KindRecord::Group { expanded: *expanded },
            },
            pixels,
            mask,
            children,
            styles: layer.styles.clone(),
            clip: layer.clip,
        });
    }
    Ok(out)
}

pub fn load(path: &Path) -> LpResult<Document> {
    let file = File::open(path).map_err(|e| LpError::io(path, e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| LpError::Corrupt(e.to_string()))?;
    let manifest: Manifest = {
        let mut entry = zip
            .by_name("manifest.json")
            .map_err(|_| LpError::Corrupt("LibrePix project is missing manifest.json".into()))?;
        let mut text = String::new();
        entry
            .read_to_string(&mut text)
            .map_err(|e| LpError::Corrupt(e.to_string()))?;
        serde_json::from_str(&text).map_err(|e| LpError::Corrupt(e.to_string()))?
    };
    if manifest.magic != MAGIC {
        return Err(LpError::Corrupt("not a LibrePix project".into()));
    }
    if manifest.version > VERSION {
        return Err(LpError::UnsupportedFeature(format!(
            "project version {}",
            manifest.version
        )));
    }
    Raster::validate(manifest.width, manifest.height)?;
    let layers = read_layers(&mut zip, &manifest.layers)?;
    if layers.is_empty() {
        return Err(LpError::Corrupt("project contains no layers".into()));
    }
    let selection = if let Some(name) = manifest.selection {
        let raster = read_png(&mut zip, &name)?;
        let mut mask = vec![0u8; (raster.width * raster.height) as usize];
        for y in 0..raster.height {
            for x in 0..raster.width {
                mask[(y * raster.width + x) as usize] = raster.get_array(x, y)[0];
            }
        }
        Some(Selection { width: raster.width, height: raster.height, mask })
    } else {
        None
    };
    let active = manifest.active.min(layers.len() - 1);
    Ok(Document {
        width: manifest.width,
        height: manifest.height,
        layers,
        active,
        selection,
        path: Some(path.to_path_buf()),
        dirty: false,
        fg: crate::engine::color::Rgba::from_array(manifest.fg),
        bg: crate::engine::color::Rgba::from_array(manifest.bg),
        next_id: manifest.next_id.max(2),
        title: manifest.title,
        dpi: if manifest.dpi > 1.0 { manifest.dpi } else { 300.0 },
    })
}

fn read_layers(zip: &mut ZipArchive<File>, records: &[LayerRecord]) -> LpResult<Vec<Layer>> {
    let mut out = Vec::new();
    for rec in records {
        let pixels = if let Some(name) = &rec.pixels {
            Some(read_png(zip, name)?)
        } else {
            None
        };
        let mask = if let Some(m) = &rec.mask {
            let raster = read_png(zip, &m.file)?;
            let mut data = vec![0u8; (raster.width * raster.height) as usize];
            for y in 0..raster.height {
                for x in 0..raster.width {
                    data[(y * raster.width + x) as usize] = raster.get_array(x, y)[0];
                }
            }
            Some(Mask {
                width: raster.width,
                height: raster.height,
                enabled: m.enabled,
                data,
            })
        } else {
            None
        };
        out.push(Layer {
            id: rec.id,
            name: rec.name.clone(),
            visible: rec.visible,
            locked: rec.locked,
            lock_transparent: rec.lock_transparent,
            lock_pixels: rec.lock_pixels,
            lock_position: rec.lock_position,
            linked: rec.linked,
            opacity: rec.opacity,
            fill: rec.fill,
            blend: rec.blend,
            offset_x: rec.offset_x,
            offset_y: rec.offset_y,
            kind: match &rec.kind {
                KindRecord::Raster => LayerKind::Raster,
                KindRecord::Adjustment(a) => LayerKind::Adjustment(a.clone()),
                KindRecord::Text(t) => LayerKind::Text(t.clone()),
                KindRecord::Shape(s) => LayerKind::Shape(s.clone()),
                KindRecord::Group { expanded } => LayerKind::Group { expanded: *expanded },
            },
            pixels,
            mask,
            children: read_layers(zip, &rec.children)?,
            styles: rec.styles.clone(),
            clip: rec.clip,
        });
    }
    Ok(out)
}

fn read_png(zip: &mut ZipArchive<File>, name: &str) -> LpResult<Raster> {
    let mut entry = zip
        .by_name(name)
        .map_err(|_| LpError::Corrupt(format!("missing {name}")))?;
    let mut buf = Vec::new();
    entry
        .read_to_end(&mut buf)
        .map_err(|e| LpError::Corrupt(e.to_string()))?;
    decode_png_bytes(&buf)
}

fn mask_to_raster(width: u32, height: u32, data: &[u8]) -> LpResult<Raster> {
    let mut r = Raster::new(width, height)?;
    for y in 0..height {
        for x in 0..width {
            let v = data[(y * width + x) as usize];
            r.set_array(x, y, [v, v, v, 255]);
        }
    }
    Ok(r)
}
