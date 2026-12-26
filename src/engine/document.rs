// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::adjust::{apply_raster, Adjustment};
use super::blend::BlendMode;
use super::brush::{self, BrushSettings};
use super::color::Rgba;
use super::composite::{composite_document, flatten_on_white};
use super::filters::{apply_filter_masked, Filter};
use super::layer::{Layer, LayerKind, Mask};
use super::raster::Raster;
use super::selection::Selection;
use super::shapes::{ShapeKind, ShapeLayer};
use super::text::TextLayer;
use super::transform;
use crate::error::{LpError, LpResult};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Document {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Layer>,
    pub active: usize,
    pub selection: Option<Selection>,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub fg: Rgba,
    pub bg: Rgba,
    pub next_id: u64,
    pub title: String,
    pub dpi: f32,
}

impl Document {
    pub fn new(width: u32, height: u32, background: Rgba) -> LpResult<Self> {
        Raster::validate(width, height)?;
        let pixels = Raster::filled(width, height, background)?;
        let layer = Layer::raster(1, "Background", pixels);
        Ok(Self {
            width,
            height,
            layers: vec![layer],
            active: 0,
            selection: None,
            path: None,
            dirty: false,
            fg: Rgba::BLACK,
            bg: Rgba::WHITE,
            next_id: 2,
            title: "Untitled".into(),
            dpi: 300.0,
        })
    }

    pub fn from_raster(pixels: Raster, title: impl Into<String>) -> Self {
        let width = pixels.width;
        let height = pixels.height;
        Self {
            width,
            height,
            layers: vec![Layer::raster(1, "Background", pixels)],
            active: 0,
            selection: None,
            path: None,
            dirty: false,
            fg: Rgba::BLACK,
            bg: Rgba::WHITE,
            next_id: 2,
            title: title.into(),
            dpi: 300.0,
        }
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn active_layer(&self) -> &Layer {
        &self.layers[self.active.min(self.layers.len().saturating_sub(1))]
    }

    pub fn active_layer_mut(&mut self) -> &mut Layer {
        let i = self.active.min(self.layers.len().saturating_sub(1));
        &mut self.layers[i]
    }

    pub fn composite(&self) -> LpResult<Raster> {
        composite_document(self.width, self.height, &self.layers)
    }

    pub fn composite_opaque(&self) -> LpResult<Raster> {
        Ok(flatten_on_white(&self.composite()?))
    }

    pub fn selection_mask(&self) -> Option<Vec<u8>> {
        self.selection.as_ref().and_then(|s| {
            if s.is_empty() {
                None
            } else {
                Some(s.mask.clone())
            }
        })
    }

    pub fn add_raster_layer(&mut self, name: impl Into<String>) -> LpResult<()> {
        let pixels = Raster::new(self.width, self.height)?;
        let id = self.alloc_id();
        let insert = (self.active + 1).min(self.layers.len());
        self.layers.insert(insert, Layer::raster(id, name, pixels));
        self.active = insert;
        self.dirty = true;
        Ok(())
    }

    pub fn add_adjustment(&mut self, adj: Adjustment) {
        let id = self.alloc_id();
        let name = adj.label().to_string();
        let mut layer = Layer::adjustment(id, name, adj);
        if let Some(sel) = &self.selection {
            if !sel.is_empty() {
                layer.mask = Some(Mask::from_selection(self.width, self.height, &sel.mask));
            }
        }
        let insert = (self.active + 1).min(self.layers.len());
        self.layers.insert(insert, layer);
        self.active = insert;
        self.dirty = true;
    }

    pub fn add_text_layer(&mut self, text: TextLayer) -> LpResult<()> {
        let pixels = text.rasterize(self.width, self.height)?;
        let id = self.alloc_id();
        let mut layer = Layer::raster(id, "Type", pixels);
        layer.kind = LayerKind::Text(text);
        let insert = (self.active + 1).min(self.layers.len());
        self.layers.insert(insert, layer);
        self.active = insert;
        self.dirty = true;
        Ok(())
    }

    pub fn add_shape_layer(&mut self, shape: ShapeLayer) -> LpResult<()> {
        let pixels = shape.rasterize(self.width, self.height)?;
        let id = self.alloc_id();
        let name = match shape.kind {
            ShapeKind::Rectangle => "Rectangle",
            ShapeKind::Ellipse => "Ellipse",
            ShapeKind::Line => "Line",
            ShapeKind::Triangle => "Triangle",
            ShapeKind::RoundedRect => "Rounded Rectangle",
            ShapeKind::Polygon => "Polygon",
        };
        let mut layer = Layer::raster(id, name, pixels);
        layer.kind = LayerKind::Shape(shape);
        let insert = (self.active + 1).min(self.layers.len());
        self.layers.insert(insert, layer);
        self.active = insert;
        self.dirty = true;
        Ok(())
    }

    pub fn add_group(&mut self) {
        let id = self.alloc_id();
        let insert = (self.active + 1).min(self.layers.len());
        self.layers.insert(insert, Layer::group(id, "Group"));
        self.active = insert;
        self.dirty = true;
    }

    pub fn duplicate_active(&mut self) -> LpResult<()> {
        let mut copy = self.active_layer().clone();
        copy.id = self.alloc_id();
        copy.name = format!("{} copy", copy.name);
        let insert = self.active + 1;
        self.layers.insert(insert, copy);
        self.active = insert;
        self.dirty = true;
        Ok(())
    }

    pub fn delete_active(&mut self) -> LpResult<()> {
        if self.layers.len() <= 1 {
            return Err(LpError::Message(
                "A document needs at least one layer.".into(),
            ));
        }
        self.layers.remove(self.active);
        if self.active >= self.layers.len() {
            self.active = self.layers.len() - 1;
        }
        self.dirty = true;
        Ok(())
    }

    pub fn move_active(&mut self, delta: i32) {
        let i = self.active as i32;
        let j = i + delta;
        if j < 0 || j >= self.layers.len() as i32 {
            return;
        }
        self.layers.swap(i as usize, j as usize);
        self.active = j as usize;
        self.dirty = true;
    }

    pub fn merge_down(&mut self) -> LpResult<()> {
        if self.active == 0 {
            return Err(LpError::Message("There is no layer below to merge into.".into()));
        }
        let top = self.layers.remove(self.active);
        let bottom_idx = self.active - 1;
        let mut pair = vec![self.layers[bottom_idx].clone(), top];
        // Render the two layers onto a transparent canvas, then store as raster.
        let merged = composite_document(self.width, self.height, &pair)?;
        pair.clear();
        let mut layer = Layer::raster(self.layers[bottom_idx].id, self.layers[bottom_idx].name.clone(), merged);
        layer.opacity = 1.0;
        layer.blend = BlendMode::Normal;
        self.layers[bottom_idx] = layer;
        self.active = bottom_idx;
        self.dirty = true;
        Ok(())
    }

    pub fn flatten(&mut self) -> LpResult<()> {
        let pixels = self.composite()?;
        let id = self.alloc_id();
        self.layers = vec![Layer::raster(id, "Background", pixels)];
        self.active = 0;
        self.dirty = true;
        Ok(())
    }

    pub fn rasterize_active(&mut self) -> LpResult<()> {
        let layer = self.active_layer_mut();
        if matches!(layer.kind, LayerKind::Raster) {
            return Ok(());
        }
        if layer.pixels.is_none() {
            return Err(LpError::Message(
                "This layer has no pixels to rasterize. Flatten or merge it instead.".into(),
            ));
        }
        layer.kind = LayerKind::Raster;
        layer.name = format!("{} (pixels)", layer.name);
        self.dirty = true;
        Ok(())
    }

    pub fn set_active_opacity(&mut self, opacity: f32) {
        self.active_layer_mut().opacity = opacity.clamp(0.0, 1.0);
        self.dirty = true;
    }

    pub fn set_active_blend(&mut self, blend: BlendMode) {
        self.active_layer_mut().blend = blend;
        self.dirty = true;
    }

    pub fn toggle_active_visible(&mut self) {
        let v = self.active_layer().visible;
        self.active_layer_mut().visible = !v;
        self.dirty = true;
    }

    pub fn add_mask_from_selection(&mut self) -> LpResult<()> {
        let sel = self.selection.clone().ok_or(LpError::EmptySelection)?;
        if sel.is_empty() {
            return Err(LpError::EmptySelection);
        }
        self.active_layer_mut().mask = Some(Mask::from_selection(self.width, self.height, &sel.mask));
        self.dirty = true;
        Ok(())
    }

    pub fn add_reveal_mask(&mut self) {
        self.active_layer_mut().mask = Some(Mask::full(self.width, self.height));
        self.dirty = true;
    }

    pub fn delete_mask(&mut self) {
        self.active_layer_mut().mask = None;
        self.dirty = true;
    }

    pub fn apply_mask(&mut self) -> LpResult<()> {
        let width = self.width;
        let layer = self.active_layer_mut();
        let Some(mask) = layer.mask.take() else {
            return Err(LpError::Message("The active layer has no mask.".into()));
        };
        if let Some(pixels) = layer.pixels.as_mut() {
            for y in 0..pixels.height {
                for x in 0..pixels.width {
                    let mut px = pixels.get_array(x, y);
                    let m = mask.sample(x as i32 + layer.offset_x, y as i32 + layer.offset_y) as u16;
                    px[3] = ((px[3] as u16 * m) / 255) as u8;
                    pixels.set_array(x, y, px);
                }
            }
        }
        let _ = width;
        self.dirty = true;
        Ok(())
    }

    pub fn trim_transparent(&mut self) -> LpResult<()> {
        let img = self.composite()?;
        let mut x0 = img.width;
        let mut y0 = img.height;
        let mut x1 = 0;
        let mut y1 = 0;
        for y in 0..img.height {
            for x in 0..img.width {
                if img.get(x as i32, y as i32).a > 8 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        if x1 <= x0 || y1 <= y0 {
            return Err(LpError::Message("Nothing to trim.".into()));
        }
        self.crop_rect(x0 as i32, y0 as i32, x1 - x0, y1 - y0)
    }

    pub fn eyedrop_average(&self, x: i32, y: i32, radius: i32) -> LpResult<Rgba> {
        let img = self.composite()?;
        let mut acc = [0u32; 4];
        let mut n = 0u32;
        for yy in (y - radius)..=(y + radius) {
            for xx in (x - radius)..=(x + radius) {
                if img.in_bounds(xx, yy) {
                    let p = img.get(xx, yy);
                    acc[0] += p.r as u32;
                    acc[1] += p.g as u32;
                    acc[2] += p.b as u32;
                    acc[3] += p.a as u32;
                    n += 1;
                }
            }
        }
        if n == 0 {
            return self.eyedrop(x, y);
        }
        Ok(Rgba::new((acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8, (acc[3] / n) as u8))
    }

    pub fn toggle_mask(&mut self) -> LpResult<()> {
        let layer = self.active_layer_mut();
        match &mut layer.mask {
            Some(mask) => {
                mask.enabled = !mask.enabled;
                self.dirty = true;
                Ok(())
            }
            None => Err(LpError::Message("The active layer has no mask.".into())),
        }
    }

    pub fn paint_mask_stamp(&mut self, x: f32, y: f32, size: f32, reveal: bool) -> LpResult<()> {
        let width = self.width;
        let height = self.height;
        let layer = self.active_layer_mut();
        if layer.locked {
            return Err(LpError::Message("The active layer is locked.".into()));
        }
        let mask = layer.mask.get_or_insert_with(|| Mask::full(width, height));
        let radius = (size * 0.5).max(0.5);
        let value = if reveal { 255u8 } else { 0u8 };
        let x0 = (x - radius).floor() as i32;
        let x1 = (x + radius).ceil() as i32;
        let y0 = (y - radius).floor() as i32;
        let y1 = (y + radius).ceil() as i32;
        for py in y0..=y1 {
            for px in x0..=x1 {
                if px < 0 || py < 0 || px as u32 >= width || py as u32 >= height {
                    continue;
                }
                let dx = px as f32 + 0.5 - x;
                let dy = py as f32 + 0.5 - y;
                if dx * dx + dy * dy <= radius * radius {
                    mask.data[(py as u32 * width + px as u32) as usize] = value;
                }
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn set_drop_shadow(&mut self, enabled: bool) {
        if enabled {
            self.active_layer_mut().styles.drop_shadow = Some(crate::engine::styles::DropShadow::default());
        } else {
            self.active_layer_mut().styles.drop_shadow = None;
        }
        self.dirty = true;
    }

    pub fn invert_mask(&mut self) -> LpResult<()> {
        let layer = self.active_layer_mut();
        match &mut layer.mask {
            Some(m) => {
                m.invert();
                self.dirty = true;
                Ok(())
            }
            None => Err(LpError::Message("The active layer has no mask.".into())),
        }
    }

    pub fn require_paintable(&self) -> LpResult<()> {
        let layer = self.active_layer();
        if layer.locked || layer.lock_pixels {
            return Err(LpError::LayerLocked);
        }
        if !layer.is_raster_paintable() {
            return Err(LpError::NotRaster);
        }
        Ok(())
    }

    pub fn paint_stamp(&mut self, x: f32, y: f32, settings: BrushSettings, erase: bool) -> LpResult<()> {
        self.require_paintable()?;
        let color = self.fg;
        let sel = self.selection.clone();
        let layer = self.active_layer_mut();
        let ox = layer.offset_x as f32;
        let oy = layer.offset_y as f32;
        let lock_transparent = layer.lock_transparent;
        let before = if lock_transparent { layer.pixels.clone() } else { None };
        if let Some(pixels) = layer.pixels.as_mut() {
            brush::stamp(pixels, x - ox, y - oy, color, settings, erase, sel.as_ref());
            if let Some(before) = before {
                restore_transparent(pixels, &before);
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn paint_stroke(
        &mut self,
        from: (f32, f32),
        to: (f32, f32),
        settings: BrushSettings,
        erase: bool,
    ) -> LpResult<()> {
        self.require_paintable()?;
        let color = self.fg;
        let sel = self.selection.clone();
        let layer = self.active_layer_mut();
        let ox = layer.offset_x as f32;
        let oy = layer.offset_y as f32;
        let lock_transparent = layer.lock_transparent;
        let before = if lock_transparent { layer.pixels.clone() } else { None };
        if let Some(pixels) = layer.pixels.as_mut() {
            brush::stroke(
                pixels,
                (from.0 - ox, from.1 - oy),
                (to.0 - ox, to.1 - oy),
                color,
                settings,
                erase,
                sel.as_ref(),
            );
            if let Some(before) = before {
                restore_transparent(pixels, &before);
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn clone_stamp_at(
        &mut self,
        dest: (f32, f32),
        source: (f32, f32),
        settings: BrushSettings,
        snapshot: &Raster,
    ) -> LpResult<()> {
        self.require_paintable()?;
        let sel = self.selection.clone();
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            brush::clone_stamp(pixels, snapshot, dest, source, settings, sel.as_ref());
        }
        self.dirty = true;
        Ok(())
    }

    pub fn fill_at(&mut self, x: i32, y: i32, tolerance: f32) -> LpResult<()> {
        self.require_paintable()?;
        let color = self.fg;
        let sel = self.selection.clone();
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            brush::flood_fill(pixels, x, y, color, tolerance, sel.as_ref());
        }
        self.dirty = true;
        Ok(())
    }

    pub fn gradient(&mut self, from: (f32, f32), to: (f32, f32)) -> LpResult<()> {
        self.gradient_shaped(from, to, 0, false)
    }

    pub fn gradient_shaped(&mut self, from: (f32, f32), to: (f32, f32), kind: u8, transparent: bool) -> LpResult<()> {
        self.require_paintable()?;
        let start = self.fg;
        let mut end = self.bg;
        if transparent {
            end.a = 0;
        }
        let sel = self.selection.clone();
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            if kind == 0 {
                brush::linear_gradient(pixels, from, to, start, end, sel.as_ref());
            } else {
                let dx = to.0 - from.0;
                let dy = to.1 - from.1;
                let len = (dx * dx + dy * dy).sqrt().max(1.0);
                for y in 0..pixels.height as i32 {
                    for x in 0..pixels.width as i32 {
                        let cov = sel.as_ref().map(|s| s.coverage(x, y)).unwrap_or(255);
                        if cov == 0 {
                            continue;
                        }
                        let px = x as f32 + 0.5 - from.0;
                        let py = y as f32 + 0.5 - from.1;
                        let t = match kind {
                            1 => ((px * px + py * py).sqrt() / len).clamp(0.0, 1.0),
                            2 => (py.atan2(px) / std::f32::consts::TAU + 1.0).fract(),
                            3 => ((px * dx + py * dy) / (len * len)).abs().clamp(0.0, 1.0),
                            _ => {
                                let u = ((px * dx + py * dy) / (len * len)).abs();
                                let v = ((px * -dy + py * dx) / (len * len)).abs();
                                (u + v).clamp(0.0, 1.0)
                            }
                        };
                        let color = Rgba::new(
                            super::color::lerp_u8(start.r, end.r, t),
                            super::color::lerp_u8(start.g, end.g, t),
                            super::color::lerp_u8(start.b, end.b, t),
                            super::color::lerp_u8(start.a, end.a, t),
                        );
                        let dst = pixels.get(x, y);
                        let a = cov as f32 / 255.0;
                        pixels.set(
                            x,
                            y,
                            Rgba::new(
                                super::color::lerp_u8(dst.r, color.r, a),
                                super::color::lerp_u8(dst.g, color.g, a),
                                super::color::lerp_u8(dst.b, color.b, a),
                                super::color::lerp_u8(dst.a, color.a, a),
                            ),
                        );
                    }
                }
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn fill_selection_or_layer(&mut self, color: Rgba) -> LpResult<()> {
        self.require_paintable()?;
        let sel = self.selection.clone();
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            for y in 0..pixels.height as i32 {
                for x in 0..pixels.width as i32 {
                    let cov = sel.as_ref().map(|s| s.coverage(x, y)).unwrap_or(255);
                    if cov == 0 {
                        continue;
                    }
                    if cov == 255 {
                        pixels.set(x, y, color);
                    } else {
                        let dst = pixels.get(x, y);
                        let t = cov as f32 / 255.0;
                        pixels.set(
                            x,
                            y,
                            Rgba::new(
                                super::color::lerp_u8(dst.r, color.r, t),
                                super::color::lerp_u8(dst.g, color.g, t),
                                super::color::lerp_u8(dst.b, color.b, t),
                                super::color::lerp_u8(dst.a, color.a, t),
                            ),
                        );
                    }
                }
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn clear_selection_pixels(&mut self) -> LpResult<()> {
        self.require_paintable()?;
        let sel = self.selection.clone().ok_or(LpError::EmptySelection)?;
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            for y in 0..pixels.height as i32 {
                for x in 0..pixels.width as i32 {
                    if sel.coverage(x, y) > 0 {
                        pixels.set(x, y, Rgba::TRANSPARENT);
                    }
                }
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn apply_adjustment_direct(&mut self, adj: &Adjustment) -> LpResult<()> {
        self.require_paintable()?;
        let mask = self.selection_mask();
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            apply_raster(adj, pixels, mask.as_deref());
        }
        self.dirty = true;
        Ok(())
    }

    pub fn apply_filter_active(&mut self, filter: &Filter) -> LpResult<()> {
        self.require_paintable()?;
        let mask = self.selection_mask();
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            *pixels = apply_filter_masked(pixels, filter, mask.as_deref());
        }
        self.dirty = true;
        Ok(())
    }

    pub fn heal_stamp(&mut self, x: f32, y: f32, size: f32) -> LpResult<()> {
        self.require_paintable()?;
        let radius = (size * 0.5).max(1.0);
        let sample = self.composite()?;
        let sel = self.selection.clone();
        let layer = self.active_layer_mut();
        let ox = layer.offset_x;
        let oy = layer.offset_y;
        let Some(pixels) = layer.pixels.as_mut() else {
            return Err(LpError::NotRaster);
        };
        let cx = x - ox as f32;
        let cy = y - oy as f32;
        let r = radius.ceil() as i32;
        for dy in -r..=r {
            for dx in -r..=r {
                if (dx * dx + dy * dy) as f32 > radius * radius {
                    continue;
                }
                let px = (cx + dx as f32).round() as i32;
                let py = (cy + dy as f32).round() as i32;
                if px < 0 || py < 0 || px as u32 >= pixels.width || py as u32 >= pixels.height {
                    continue;
                }
                if let Some(sel) = &sel {
                    if sel.coverage(px + ox, py + oy) == 0 {
                        continue;
                    }
                }
                // Patch heal: average a ring of nearby pixels outside the brush.
                let mut acc = [0u32; 3];
                let mut n = 0u32;
                for k in 0..8 {
                    let ang = k as f32 * std::f32::consts::TAU / 8.0;
                    let sx = (x + ang.cos() * radius * 1.6).round() as i32;
                    let sy = (y + ang.sin() * radius * 1.6).round() as i32;
                    let p = sample.get(sx.clamp(0, sample.width as i32 - 1), sy.clamp(0, sample.height as i32 - 1));
                    acc[0] += p.r as u32;
                    acc[1] += p.g as u32;
                    acc[2] += p.b as u32;
                    n += 1;
                }
                let src = Rgba::new((acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8, 255);
                let dst = pixels.get(px, py);
                let edge = 1.0 - ((dx * dx + dy * dy) as f32).sqrt() / radius;
                let a = edge.clamp(0.15, 1.0);
                pixels.set(
                    px,
                    py,
                    Rgba::new(
                        (dst.r as f32 + (src.r as f32 - dst.r as f32) * a) as u8,
                        (dst.g as f32 + (src.g as f32 - dst.g as f32) * a) as u8,
                        (dst.b as f32 + (src.b as f32 - dst.b as f32) * a) as u8,
                        dst.a,
                    ),
                );
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn align_active(&mut self, edge: &str) {
        let layer = self.active_layer();
        if layer.locked || layer.lock_position {
            return;
        }
        let Some(pixels) = layer.pixels.as_ref() else { return };
        let mut x0 = pixels.width;
        let mut y0 = pixels.height;
        let mut x1 = 0;
        let mut y1 = 0;
        let mut any = false;
        for y in 0..pixels.height {
            for x in 0..pixels.width {
                if pixels.get(x as i32, y as i32).a > 12 {
                    any = true;
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        if !any {
            return;
        }
        let (dx, dy) = match edge {
            "left" => (-(x0 as i32) - layer.offset_x, 0),
            "right" => (self.width as i32 - x1 as i32 - layer.offset_x, 0),
            "center" => (((self.width as i32 - (x1 - x0) as i32) / 2) - x0 as i32 - layer.offset_x, 0),
            "top" => (0, -(y0 as i32) - layer.offset_y),
            "bottom" => (0, self.height as i32 - y1 as i32 - layer.offset_y),
            "middle" => (0, ((self.height as i32 - (y1 - y0) as i32) / 2) - y0 as i32 - layer.offset_y),
            _ => (0, 0),
        };
        self.move_active_by(dx, dy);
    }

    pub fn move_active_by(&mut self, dx: i32, dy: i32) {
        let layer = self.active_layer_mut();
        if layer.locked || layer.lock_position {
            return;
        }
        layer.offset_x += dx;
        layer.offset_y += dy;
        self.dirty = true;
    }

    pub fn select_all(&mut self) {
        self.selection = Some(Selection::all(self.width, self.height));
    }

    pub fn deselect(&mut self) {
        self.selection = None;
    }

    pub fn invert_selection(&mut self) {
        match &mut self.selection {
            Some(s) => s.invert(),
            None => {
                let mut s = Selection::empty(self.width, self.height);
                s.invert();
                self.selection = Some(s);
            }
        }
    }

    pub fn set_selection(&mut self, sel: Selection) {
        if sel.is_empty() {
            self.selection = None;
        } else {
            self.selection = Some(sel);
        }
    }

    pub fn crop_to_selection(&mut self) -> LpResult<()> {
        let sel = self.selection.clone().ok_or(LpError::EmptySelection)?;
        let (x0, y0, x1, y1) = sel.bounds().ok_or(LpError::EmptySelection)?;
        let w = (x1 - x0 + 1) as u32;
        let h = (y1 - y0 + 1) as u32;
        self.crop_rect(x0, y0, w, h)
    }

    pub fn crop_rect(&mut self, x: i32, y: i32, w: u32, h: u32) -> LpResult<()> {
        Raster::validate(w, h)?;
        for layer in &mut self.layers {
            crop_layer(layer, x, y, w, h)?;
        }
        self.width = w;
        self.height = h;
        self.selection = None;
        self.dirty = true;
        Ok(())
    }

    pub fn resize_image(&mut self, w: u32, h: u32) -> LpResult<()> {
        Raster::validate(w, h)?;
        let sx = w as f32 / self.width as f32;
        let sy = h as f32 / self.height as f32;
        for layer in &mut self.layers {
            resize_layer(layer, w, h, sx, sy)?;
        }
        self.width = w;
        self.height = h;
        self.selection = None;
        self.dirty = true;
        Ok(())
    }

    pub fn resize_canvas(&mut self, w: u32, h: u32) -> LpResult<()> {
        Raster::validate(w, h)?;
        for layer in &mut self.layers {
            canvas_layer(layer, w, h)?;
        }
        self.width = w;
        self.height = h;
        self.selection = None;
        self.dirty = true;
        Ok(())
    }

    pub fn rotate_90(&mut self) -> LpResult<()> {
        for layer in &mut self.layers {
            rotate_layer_90(layer)?;
        }
        std::mem::swap(&mut self.width, &mut self.height);
        self.selection = None;
        self.dirty = true;
        Ok(())
    }

    pub fn flip_horizontal(&mut self) {
        for layer in &mut self.layers {
            flip_layer(layer, true);
        }
        self.dirty = true;
    }

    pub fn flip_vertical(&mut self) {
        for layer in &mut self.layers {
            flip_layer(layer, false);
        }
        self.dirty = true;
    }

    pub fn rotate_canvas(&mut self, degrees: f32) -> LpResult<()> {
        for layer in &mut self.layers {
            if let Some(pixels) = layer.pixels.as_mut() {
                let rotated = transform::rotate_raster(pixels, degrees)?;
                let mut canvas = Raster::new(self.width, self.height)?;
                let ox = (self.width as i32 - rotated.width as i32) / 2;
                let oy = (self.height as i32 - rotated.height as i32) / 2;
                for y in 0..rotated.height {
                    for x in 0..rotated.width {
                        let dx = x as i32 + ox;
                        let dy = y as i32 + oy;
                        if canvas.in_bounds(dx, dy) {
                            canvas.set(dx, dy, rotated.get(x as i32, y as i32));
                        }
                    }
                }
                *pixels = canvas;
                layer.offset_x = 0;
                layer.offset_y = 0;
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn transform_active(&mut self, scale: f32, rotate_deg: f32) -> LpResult<()> {
        self.require_paintable()?;
        let layer = self.active_layer_mut();
        if let Some(pixels) = layer.pixels.as_mut() {
            let mut next = pixels.clone();
            if (scale - 1.0).abs() > 0.001 {
                next = transform::scale_raster(&next, scale, scale)?;
            }
            if rotate_deg.abs() > 0.01 {
                next = transform::rotate_raster(&next, rotate_deg)?;
            }
            *pixels = next;
        }
        self.dirty = true;
        Ok(())
    }

    pub fn eyedrop(&self, x: i32, y: i32) -> LpResult<Rgba> {
        let img = self.composite()?;
        if !img.in_bounds(x, y) {
            return Err(LpError::Message("The eyedropper is outside the canvas.".into()));
        }
        Ok(img.get(x, y))
    }

    pub fn update_text_active(&mut self, text: TextLayer) -> LpResult<()> {
        let pixels = text.rasterize(self.width, self.height)?;
        let layer = self.active_layer_mut();
        if !matches!(layer.kind, LayerKind::Text(_)) {
            return Err(LpError::Message("The active layer is not a type layer.".into()));
        }
        layer.kind = LayerKind::Text(text);
        layer.pixels = Some(pixels);
        self.dirty = true;
        Ok(())
    }
}

fn crop_layer(layer: &mut Layer, x: i32, y: i32, w: u32, h: u32) -> LpResult<()> {
    if let Some(pixels) = &layer.pixels {
        layer.pixels = Some(pixels.crop(x - layer.offset_x, y - layer.offset_y, w, h)?);
        layer.offset_x = 0;
        layer.offset_y = 0;
    }
    if let Some(mask) = &layer.mask {
        let mut data = vec![0u8; (w * h) as usize];
        for yy in 0..h as i32 {
            for xx in 0..w as i32 {
                data[(yy as u32 * w + xx as u32) as usize] = mask.sample(x + xx, y + yy);
            }
        }
        layer.mask = Some(Mask { width: w, height: h, enabled: mask.enabled, data });
    }
    for child in &mut layer.children {
        crop_layer(child, x, y, w, h)?;
    }
    Ok(())
}

fn resize_layer(layer: &mut Layer, w: u32, h: u32, sx: f32, sy: f32) -> LpResult<()> {
    if let Some(pixels) = &layer.pixels {
        layer.pixels = Some(pixels.resized(
            ((pixels.width as f32 * sx).round() as u32).max(1),
            ((pixels.height as f32 * sy).round() as u32).max(1),
        )?);
        layer.offset_x = (layer.offset_x as f32 * sx).round() as i32;
        layer.offset_y = (layer.offset_y as f32 * sy).round() as i32;
    }
    if layer.mask.is_some() {
        let mask = layer.mask.as_ref().unwrap();
        let mut src = Raster::new(mask.width, mask.height)?;
        for y in 0..mask.height {
            for x in 0..mask.width {
                let v = mask.data[(y * mask.width + x) as usize];
                src.set_array(x, y, [v, v, v, 255]);
            }
        }
        let resized = src.resized(w, h)?;
        let mut data = vec![0u8; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                data[(y * w + x) as usize] = resized.get_array(x, y)[0];
            }
        }
        layer.mask = Some(Mask { width: w, height: h, enabled: mask.enabled, data });
    }
    for child in &mut layer.children {
        resize_layer(child, w, h, sx, sy)?;
    }
    Ok(())
}

fn canvas_layer(layer: &mut Layer, w: u32, h: u32) -> LpResult<()> {
    if let Some(pixels) = &layer.pixels {
        layer.pixels = Some(transform::resize_canvas_content(pixels, w, h, true)?);
        layer.offset_x = 0;
        layer.offset_y = 0;
    }
    if let Some(mask) = &layer.mask {
        let mut data = vec![0u8; (w * h) as usize];
        let dx = (w as i32 - mask.width as i32) / 2;
        let dy = (h as i32 - mask.height as i32) / 2;
        for y in 0..mask.height as i32 {
            for x in 0..mask.width as i32 {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && ny >= 0 && (nx as u32) < w && (ny as u32) < h {
                    data[(ny as u32 * w + nx as u32) as usize] = mask.sample(x, y);
                }
            }
        }
        layer.mask = Some(Mask { width: w, height: h, enabled: mask.enabled, data });
    }
    for child in &mut layer.children {
        canvas_layer(child, w, h)?;
    }
    Ok(())
}

fn rotate_layer_90(layer: &mut Layer) -> LpResult<()> {
    if let Some(pixels) = &layer.pixels {
        layer.pixels = Some(pixels.rotate_90_cw()?);
    }
    if let Some(mask) = &layer.mask {
        let mut src = Raster::new(mask.width, mask.height)?;
        for y in 0..mask.height {
            for x in 0..mask.width {
                let v = mask.data[(y * mask.width + x) as usize];
                src.set_array(x, y, [v, v, v, 255]);
            }
        }
        let rot = src.rotate_90_cw()?;
        let mut data = vec![0u8; (rot.width * rot.height) as usize];
        for y in 0..rot.height {
            for x in 0..rot.width {
                data[(y * rot.width + x) as usize] = rot.get_array(x, y)[0];
            }
        }
        layer.mask = Some(Mask {
            width: rot.width,
            height: rot.height,
            enabled: mask.enabled,
            data,
        });
    }
    for child in &mut layer.children {
        rotate_layer_90(child)?;
    }
    Ok(())
}

fn flip_layer(layer: &mut Layer, horizontal: bool) {
    if let Some(pixels) = layer.pixels.as_mut() {
        if horizontal {
            pixels.flip_horizontal();
        } else {
            pixels.flip_vertical();
        }
    }
    if let Some(mask) = layer.mask.as_mut() {
        let mut next = mask.data.clone();
        for y in 0..mask.height {
            for x in 0..mask.width {
                let sx = if horizontal { mask.width - 1 - x } else { x };
                let sy = if horizontal { y } else { mask.height - 1 - y };
                next[(y * mask.width + x) as usize] = mask.data[(sy * mask.width + sx) as usize];
            }
        }
        mask.data = next;
    }
    for child in &mut layer.children {
        flip_layer(child, horizontal);
    }
}

fn restore_transparent(pixels: &mut Raster, before: &Raster) {
    let w = pixels.width.min(before.width);
    let h = pixels.height.min(before.height);
    for y in 0..h {
        for x in 0..w {
            if before.get_array(x, y)[3] == 0 {
                pixels.set_array(x, y, before.get_array(x, y));
            }
        }
    }
}
