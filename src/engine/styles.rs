// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::Rgba;
use super::raster::Raster;
use crate::error::LpResult;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DropShadow {
    pub color: [u8; 4],
    pub opacity: f32,
    pub angle: f32,
    pub distance: f32,
    pub size: f32,
    #[serde(default)]
    pub spread: f32,
    #[serde(default = "default_contour")]
    pub contour: String,
    #[serde(default = "default_shadow_blend")]
    pub blend: String,
}

fn default_contour() -> String {
    "Linear".into()
}

fn default_shadow_blend() -> String {
    "Multiply".into()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InnerShadow {
    pub color: [u8; 4],
    pub opacity: f32,
    pub angle: f32,
    pub distance: f32,
    pub size: f32,
}

fn default_glow_range() -> f32 {
    50.0
}

fn default_glow_blend() -> String {
    "Screen".into()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OuterGlow {
    pub color: [u8; 4],
    pub opacity: f32,
    pub size: f32,
    #[serde(default)]
    pub spread: f32,
    #[serde(default = "default_glow_range")]
    pub range: f32,
    #[serde(default = "default_glow_blend")]
    pub blend: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InnerGlow {
    pub color: [u8; 4],
    pub opacity: f32,
    pub size: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Satin {
    pub color: [u8; 4],
    pub opacity: f32,
    pub angle: f32,
    pub distance: f32,
    pub size: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GradientOverlay {
    pub start: [u8; 4],
    pub end: [u8; 4],
    pub opacity: f32,
    pub angle: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StrokeStyle {
    pub color: [u8; 4],
    pub size: f32,
    pub opacity: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColorOverlay {
    pub color: [u8; 4],
    pub opacity: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BevelEmboss {
    pub depth: f32,
    pub size: f32,
    pub angle: f32,
    pub highlight: [u8; 4],
    pub shadow: [u8; 4],
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LayerStyles {
    #[serde(default)]
    pub drop_shadow: Option<DropShadow>,
    #[serde(default)]
    pub inner_shadow: Option<InnerShadow>,
    #[serde(default)]
    pub outer_glow: Option<OuterGlow>,
    #[serde(default)]
    pub stroke: Option<StrokeStyle>,
    #[serde(default)]
    pub color_overlay: Option<ColorOverlay>,
    #[serde(default)]
    pub bevel: Option<BevelEmboss>,
    #[serde(default)]
    pub inner_glow: Option<InnerGlow>,
    #[serde(default)]
    pub satin: Option<Satin>,
    #[serde(default)]
    pub gradient_overlay: Option<GradientOverlay>,
}

impl LayerStyles {
    pub fn is_empty(&self) -> bool {
        self.drop_shadow.is_none()
            && self.inner_shadow.is_none()
            && self.outer_glow.is_none()
            && self.stroke.is_none()
            && self.color_overlay.is_none()
            && self.bevel.is_none()
            && self.inner_glow.is_none()
            && self.satin.is_none()
            && self.gradient_overlay.is_none()
    }

    pub fn labels(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.bevel.is_some() {
            out.push("Bevel & Emboss");
        }
        if self.stroke.is_some() {
            out.push("Stroke");
        }
        if self.inner_shadow.is_some() {
            out.push("Inner Shadow");
        }
        if self.inner_glow.is_some() {
            out.push("Inner Glow");
        }
        if self.satin.is_some() {
            out.push("Satin");
        }
        if self.color_overlay.is_some() {
            out.push("Color Overlay");
        }
        if self.gradient_overlay.is_some() {
            out.push("Gradient Overlay");
        }
        if self.outer_glow.is_some() {
            out.push("Outer Glow");
        }
        if self.drop_shadow.is_some() {
            out.push("Drop Shadow");
        }
        out
    }

    pub fn studio_shadow() -> Self {
        Self {
            drop_shadow: Some(DropShadow {
                color: [0, 0, 0, 255],
                opacity: 0.72,
                angle: 125.0,
                distance: 14.0,
                size: 22.0,
                spread: 0.0,
                contour: "Linear".into(),
                blend: "Multiply".into(),
            }),
            ..Self::default()
        }
    }
}

impl Default for DropShadow {
    fn default() -> Self {
        Self {
            color: [0, 0, 0, 255],
            opacity: 0.45,
            angle: 120.0,
            distance: 8.0,
            size: 12.0,
            spread: 0.0,
            contour: "Linear".into(),
            blend: "Multiply".into(),
        }
    }
}

/// Render a document-sized raster that already contains the layer pixels plus live effects.
/// Opacity is applied later by the compositor; fill and mask are baked into this buffer.
pub fn render_styled(
    width: u32,
    height: u32,
    content: &Raster,
    styles: &LayerStyles,
) -> LpResult<Raster> {
    let mut out = Raster::new(width, height)?;
    if styles.is_empty() {
        out.pixels.copy_from_slice(&content.pixels);
        return Ok(out);
    }

    let alpha = alpha_plane(content);
    if let Some(glow) = &styles.outer_glow {
        let mut plane = alpha.clone();
        blur_plane(&mut plane, width, height, glow.size.max(1.0));
        apply_glow_shape(&mut plane, glow.spread, glow.range);
        stamp_plane(&mut out, &plane, width, height, glow.color, glow.opacity);
    }
    if let Some(shadow) = &styles.drop_shadow {
        let rad = shadow.angle.to_radians();
        let dx = (rad.cos() * shadow.distance).round() as i32;
        let dy = (-rad.sin() * shadow.distance).round() as i32;
        let mut plane = shift_plane(&alpha, width, height, dx, dy);
        blur_plane(&mut plane, width, height, shadow.size.max(0.5));
        stamp_plane(&mut out, &plane, width, height, shadow.color, shadow.opacity);
    }

    let mut body = content.clone();
    if let Some(overlay) = &styles.color_overlay {
        apply_color_overlay(&mut body, overlay);
    }
    if let Some(gradient) = &styles.gradient_overlay {
        apply_gradient_overlay(&mut body, gradient);
    }
    if let Some(stroke) = &styles.stroke {
        apply_stroke(&mut body, &alpha, stroke);
    }
    if let Some(inner) = &styles.inner_shadow {
        apply_inner_shadow(&mut body, &alpha, inner);
    }
    if let Some(glow) = &styles.inner_glow {
        apply_inner_glow(&mut body, &alpha, glow);
    }
    if let Some(satin) = &styles.satin {
        apply_satin(&mut body, &alpha, satin);
    }
    if let Some(bevel) = &styles.bevel {
        apply_bevel(&mut body, &alpha, bevel);
    }
    over(&mut out, &body);
    Ok(out)
}

fn alpha_plane(src: &Raster) -> Vec<u8> {
    src.pixels.chunks_exact(4).map(|p| p[3]).collect()
}

fn shift_plane(src: &[u8], width: u32, height: u32, dx: i32, dy: i32) -> Vec<u8> {
    let mut out = vec![0u8; src.len()];
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            let sx = x - dx;
            let sy = y - dy;
            if sx < 0 || sy < 0 || sx >= width as i32 || sy >= height as i32 {
                continue;
            }
            out[(y as u32 * width + x as u32) as usize] = src[(sy as u32 * width + sx as u32) as usize];
        }
    }
    out
}

fn blur_plane(plane: &mut [u8], width: u32, height: u32, radius: f32) {
    let r = radius.round().clamp(1.0, 64.0) as i32;
    let mut tmp = vec![0u8; plane.len()];
    for _ in 0..3 {
        box_blur_h(plane, &mut tmp, width, height, r);
        box_blur_v(&tmp, plane, width, height, r);
    }
}

fn box_blur_h(src: &[u8], dst: &mut [u8], width: u32, height: u32, r: i32) {
    let w = width as i32;
    for y in 0..height as i32 {
        let mut sum = 0i32;
        let row = (y as u32 * width) as usize;
        for x in -r..=r {
            let xx = x.clamp(0, w - 1) as usize;
            sum += src[row + xx] as i32;
        }
        let denom = (r * 2 + 1) as i32;
        for x in 0..w {
            dst[row + x as usize] = (sum / denom) as u8;
            let leave = (x - r).clamp(0, w - 1) as usize;
            let enter = (x + r + 1).clamp(0, w - 1) as usize;
            sum += src[row + enter] as i32 - src[row + leave] as i32;
        }
    }
}

fn box_blur_v(src: &[u8], dst: &mut [u8], width: u32, height: u32, r: i32) {
    let h = height as i32;
    let w = width as usize;
    for x in 0..width as i32 {
        let mut sum = 0i32;
        for y in -r..=r {
            let yy = y.clamp(0, h - 1) as usize;
            sum += src[yy * w + x as usize] as i32;
        }
        let denom = (r * 2 + 1) as i32;
        for y in 0..h {
            dst[y as usize * w + x as usize] = (sum / denom) as u8;
            let leave = (y - r).clamp(0, h - 1) as usize;
            let enter = (y + r + 1).clamp(0, h - 1) as usize;
            sum += src[enter * w + x as usize] as i32 - src[leave * w + x as usize] as i32;
        }
    }
}

fn stamp_plane(dst: &mut Raster, plane: &[u8], width: u32, height: u32, color: [u8; 4], opacity: f32) {
    let op = opacity.clamp(0.0, 1.0);
    for y in 0..height {
        for x in 0..width {
            let a = plane[(y * width + x) as usize] as f32 / 255.0 * op * (color[3] as f32 / 255.0);
            if a <= 0.001 {
                continue;
            }
            let src = Rgba::new(color[0], color[1], color[2], (a * 255.0).round() as u8);
            let under = dst.get(x as i32, y as i32);
            dst.set(x as i32, y as i32, src_over(under, src));
        }
    }
}

fn apply_glow_shape(plane: &mut [u8], spread: f32, range: f32) {
    let choke = (spread / 100.0).clamp(0.0, 0.92);
    let falloff = (range / 100.0).clamp(0.08, 1.0);
    for v in plane.iter_mut() {
        let mut t = *v as f32 / 255.0;
        if choke > 0.0 {
            t = ((t - choke) / (1.0 - choke)).clamp(0.0, 1.0);
        }
        t = t.powf(1.0 / falloff);
        *v = (t * 255.0).round() as u8;
    }
}

fn apply_inner_glow(body: &mut Raster, alpha: &[u8], glow: &InnerGlow) {
    let mut inv: Vec<u8> = alpha.iter().map(|a| 255 - *a).collect();
    blur_plane(&mut inv, body.width, body.height, glow.size.max(0.5));
    let op = glow.opacity.clamp(0.0, 1.0);
    for y in 0..body.height {
        for x in 0..body.width {
            let i = (y * body.width + x) as usize;
            if alpha[i] == 0 {
                continue;
            }
            let cover = inv[i] as f32 / 255.0 * op * (alpha[i] as f32 / 255.0);
            if cover <= 0.001 {
                continue;
            }
            let dst = body.get(x as i32, y as i32);
            let src = Rgba::new(glow.color[0], glow.color[1], glow.color[2], (cover * 255.0).round() as u8);
            let mut out = src_over(dst, src);
            out.a = dst.a;
            body.set(x as i32, y as i32, out);
        }
    }
}

fn apply_satin(body: &mut Raster, alpha: &[u8], satin: &Satin) {
    let rad = satin.angle.to_radians();
    let dx = (rad.cos() * satin.distance).round() as i32;
    let dy = (-rad.sin() * satin.distance).round() as i32;
    let a = shift_plane(alpha, body.width, body.height, dx, dy);
    let b = shift_plane(alpha, body.width, body.height, -dx, -dy);
    let mut plane: Vec<u8> = a.iter().zip(b.iter()).map(|(l, r)| l.abs_diff(*r)).collect();
    blur_plane(&mut plane, body.width, body.height, satin.size.max(0.5));
    let op = satin.opacity.clamp(0.0, 1.0);
    for y in 0..body.height {
        for x in 0..body.width {
            let i = (y * body.width + x) as usize;
            if alpha[i] == 0 {
                continue;
            }
            let cover = plane[i] as f32 / 255.0 * op * (alpha[i] as f32 / 255.0);
            if cover <= 0.001 {
                continue;
            }
            let dst = body.get(x as i32, y as i32);
            let src = Rgba::new(satin.color[0], satin.color[1], satin.color[2], (cover * 255.0).round() as u8);
            let mut out = src_over(dst, src);
            out.a = dst.a;
            body.set(x as i32, y as i32, out);
        }
    }
}

fn apply_gradient_overlay(body: &mut Raster, overlay: &GradientOverlay) {
    let rad = overlay.angle.to_radians();
    let dx = rad.cos();
    let dy = -rad.sin();
    let op = overlay.opacity.clamp(0.0, 1.0);
    let w = body.width.max(1) as f32;
    let h = body.height.max(1) as f32;
    for y in 0..body.height {
        for x in 0..body.width {
            let i = ((y * body.width + x) * 4) as usize;
            if body.pixels[i + 3] == 0 {
                continue;
            }
            let nx = x as f32 / w - 0.5;
            let ny = y as f32 / h - 0.5;
            let t = (nx * dx + ny * dy + 0.5).clamp(0.0, 1.0);
            body.pixels[i] = lerp(body.pixels[i], lerp(overlay.start[0], overlay.end[0], t), op);
            body.pixels[i + 1] = lerp(body.pixels[i + 1], lerp(overlay.start[1], overlay.end[1], t), op);
            body.pixels[i + 2] = lerp(body.pixels[i + 2], lerp(overlay.start[2], overlay.end[2], t), op);
        }
    }
}

fn apply_color_overlay(body: &mut Raster, overlay: &ColorOverlay) {
    let op = overlay.opacity.clamp(0.0, 1.0);
    for px in body.pixels.chunks_exact_mut(4) {
        if px[3] == 0 {
            continue;
        }
        px[0] = lerp(px[0], overlay.color[0], op);
        px[1] = lerp(px[1], overlay.color[1], op);
        px[2] = lerp(px[2], overlay.color[2], op);
    }
}

fn apply_stroke(body: &mut Raster, alpha: &[u8], stroke: &StrokeStyle) {
    let radius = stroke.size.max(1.0).round() as i32;
    let w = body.width;
    let h = body.height;
    let mut edge = vec![0u8; alpha.len()];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let i = (y as u32 * w + x as u32) as usize;
            if alpha[i] > 8 {
                continue;
            }
            let mut hit = false;
            'scan: for oy in -radius..=radius {
                for ox in -radius..=radius {
                    if ox * ox + oy * oy > radius * radius {
                        continue;
                    }
                    let sx = x + ox;
                    let sy = y + oy;
                    if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
                        continue;
                    }
                    if alpha[(sy as u32 * w + sx as u32) as usize] > 8 {
                        hit = true;
                        break 'scan;
                    }
                }
            }
            if hit {
                edge[i] = 255;
            }
        }
    }
    stamp_plane(body, &edge, w, h, stroke.color, stroke.opacity);
}

fn apply_inner_shadow(body: &mut Raster, alpha: &[u8], shadow: &InnerShadow) {
    let rad = shadow.angle.to_radians();
    let dx = (rad.cos() * shadow.distance).round() as i32;
    let dy = (-rad.sin() * shadow.distance).round() as i32;
    let mut inv: Vec<u8> = alpha.iter().map(|a| 255 - *a).collect();
    inv = shift_plane(&inv, body.width, body.height, dx, dy);
    blur_plane(&mut inv, body.width, body.height, shadow.size.max(0.5));
    let op = shadow.opacity.clamp(0.0, 1.0);
    for y in 0..body.height {
        for x in 0..body.width {
            let i = (y * body.width + x) as usize;
            if alpha[i] == 0 {
                continue;
            }
            let cover = inv[i] as f32 / 255.0 * op * (alpha[i] as f32 / 255.0);
            if cover <= 0.001 {
                continue;
            }
            let dst = body.get(x as i32, y as i32);
            let src = Rgba::new(
                shadow.color[0],
                shadow.color[1],
                shadow.color[2],
                (cover * 255.0).round() as u8,
            );
            let mut out = src_over(dst, src);
            out.a = dst.a;
            body.set(x as i32, y as i32, out);
        }
    }
}

fn apply_bevel(body: &mut Raster, alpha: &[u8], bevel: &BevelEmboss) {
    let rad = bevel.angle.to_radians();
    let dist = bevel.size.max(1.0);
    let dx = (rad.cos() * dist).round() as i32;
    let dy = (-rad.sin() * dist).round() as i32;
    let w = body.width;
    let h = body.height;
    let depth = (bevel.depth / 100.0).clamp(0.05, 1.0);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let i = (y as u32 * w + x as u32) as usize;
            if alpha[i] < 8 {
                continue;
            }
            let hx = (x - dx).clamp(0, w as i32 - 1);
            let hy = (y - dy).clamp(0, h as i32 - 1);
            let sx = (x + dx).clamp(0, w as i32 - 1);
            let sy = (y + dy).clamp(0, h as i32 - 1);
            let hi = alpha[(hy as u32 * w + hx as u32) as usize] as i32;
            let sh = alpha[(sy as u32 * w + sx as u32) as usize] as i32;
            let delta = (hi - sh) as f32 / 255.0;
            if delta.abs() < 0.02 {
                continue;
            }
            let dst = body.get(x, y);
            let (col, amt) = if delta > 0.0 {
                (bevel.highlight, delta * depth)
            } else {
                (bevel.shadow, -delta * depth)
            };
            let src = Rgba::new(col[0], col[1], col[2], (amt.clamp(0.0, 1.0) * 255.0) as u8);
            let mut out = src_over(dst, src);
            out.a = dst.a;
            body.set(x, y, out);
        }
    }
}

fn over(dst: &mut Raster, src: &Raster) {
    for y in 0..dst.height {
        for x in 0..dst.width {
            let s = src.get(x as i32, y as i32);
            if s.a == 0 {
                continue;
            }
            let d = dst.get(x as i32, y as i32);
            dst.set(x as i32, y as i32, src_over(d, s));
        }
    }
}

fn src_over(dst: Rgba, src: Rgba) -> Rgba {
    let sa = src.a as f32 / 255.0;
    let da = dst.a as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return Rgba::TRANSPARENT;
    }
    let blend = |s: u8, d: u8| ((s as f32 * sa + d as f32 * da * (1.0 - sa)) / out_a).round() as u8;
    Rgba::new(blend(src.r, dst.r), blend(src.g, dst.g), blend(src.b, dst.b), (out_a * 255.0).round() as u8)
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8
}
