// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
//! Original procedural showcase composition used by the studio workspace.

use super::adjust::Adjustment;
use super::color::Rgba;
use super::document::Document;
use super::layer::{LayerKind, Mask};
use super::raster::Raster;
use super::shapes::{ShapeKind, ShapeLayer};
use super::styles::LayerStyles;
use super::text::{TextAlign, TextLayer};
use crate::error::LpResult;

pub const SHOWCASE_TITLE: &str = "sunset-harbor";

pub fn build_showcase() -> LpResult<Document> {
    let width = 1440;
    let height = 900;
    let art = paint_harbor(width, height)?;
    let mut doc = Document::from_raster(art, SHOWCASE_TITLE);
    doc.dpi = 300.0;
    doc.layers[0].name = "Harbor Plate".into();
    doc.layers[0].mask = Some(Mask::full(width, height));

    doc.add_shape_layer(ShapeLayer {
        kind: ShapeKind::RoundedRect,
        x0: 56.0,
        y0: 628.0,
        x1: 620.0,
        y1: 848.0,
        fill: [16, 22, 34, 230],
        stroke: [232, 196, 132, 255],
        stroke_width: 2.0,
        filled: true,
        radius: 18.0,
        sides: 6,
    })?;
    doc.active_layer_mut().name = "Caption Card".into();
    doc.active_layer_mut().styles = LayerStyles::studio_shadow();

    let mut title = TextLayer::default();
    title.content = "Harbor Light".into();
    title.x = 88.0;
    title.y = 728.0;
    title.size = 58.0;
    title.bold = true;
    title.color = [248, 244, 236, 255];
    title.align = TextAlign::Left;
    title.tracking = 0.6;
    doc.add_text_layer(title)?;
    doc.active_layer_mut().name = "Title".into();

    let mut credit = TextLayer::default();
    credit.content = "LibrePix studio study  ·  original composition".into();
    credit.x = 90.0;
    credit.y = 786.0;
    credit.size = 22.0;
    credit.color = [214, 206, 190, 255];
    credit.tracking = 0.4;
    doc.add_text_layer(credit)?;
    doc.active_layer_mut().name = "Credit".into();

    doc.add_adjustment(Adjustment::Vibrance { amount: 28.0 });
    doc.active_layer_mut().name = "Vibrance 1".into();

    doc.add_adjustment(Adjustment::Curves {
        points: vec![(0.0, 0.0), (64.0, 48.0), (128.0, 138.0), (196.0, 214.0), (255.0, 255.0)],
        red: vec![(0.0, 0.0), (128.0, 136.0), (255.0, 255.0)],
        green: Vec::new(),
        blue: vec![(0.0, 8.0), (128.0, 122.0), (255.0, 248.0)],
    });
    doc.active_layer_mut().name = "Curves 1".into();

    // Keep the Curves layer selected so the studio workspace opens on the curve editor.
    if let Some(i) = doc.layers.iter().position(|l| matches!(l.kind, LayerKind::Adjustment(Adjustment::Curves { .. }))) {
        doc.active = i;
    }
    doc.dirty = false;
    Ok(doc)
}

fn paint_harbor(width: u32, height: u32) -> LpResult<Raster> {
    let mut img = Raster::new(width, height)?;
    let w = width as f32;
    let h = height as f32;
    let horizon = h * 0.58;
    for y in 0..height {
        for x in 0..width {
            let fx = x as f32;
            let fy = y as f32;
            let px = if fy < horizon {
                sky(fx, fy, w, horizon)
            } else {
                water(fx, fy, w, h, horizon)
            };
            img.set(x as i32, y as i32, px);
        }
    }
    paint_sun(&mut img, w * 0.72, horizon - 78.0);
    paint_headland(&mut img, w, h, horizon);
    paint_boats(&mut img, w, horizon);
    paint_foam(&mut img, w, h, horizon);
    grain(&mut img);
    Ok(img)
}

fn sky(x: f32, y: f32, w: f32, horizon: f32) -> Rgba {
    let t = (y / horizon).clamp(0.0, 1.0);
    let zenith = [28.0, 42.0, 86.0];
    let mid = [92.0, 78.0, 128.0];
    let glow = [242.0, 156.0, 92.0];
    let band = if t < 0.55 {
        mix3(zenith, mid, t / 0.55)
    } else {
        mix3(mid, glow, (t - 0.55) / 0.45)
    };
    let cloud = fbm(x * 0.0045, y * 0.01) ;
    let lift = ((cloud - 0.48) * 46.0).clamp(-18.0, 28.0) * (1.0 - t * 0.35);
    let haze = ((x / w) - 0.72).abs();
    rgba(
        band[0] + lift + (1.0 - haze) * 18.0 * t,
        band[1] + lift * 0.7 + (1.0 - haze) * 8.0 * t,
        band[2] + lift * 0.35,
    )
}

fn water(x: f32, y: f32, w: f32, h: f32, horizon: f32) -> Rgba {
    let t = ((y - horizon) / (h - horizon)).clamp(0.0, 1.0);
    let deep = [12.0, 38.0, 68.0];
    let near = [18.0, 72.0, 96.0];
    let mut c = mix3(deep, near, t);
    let wave = (x * 0.035 + (y * 0.08).sin() * 6.0).sin() * 0.5 + 0.5;
    let ripple = ((x * 0.11 + y * 0.045).sin() * 0.5 + 0.5) * (1.0 - t);
    c[0] += wave * 16.0 + ripple * 10.0;
    c[1] += wave * 22.0 + ripple * 14.0;
    c[2] += wave * 18.0;
    // Sun path
    let path = (1.0 - ((x / w) - 0.72).abs() * 7.0).clamp(0.0, 1.0);
    let shimmer = ((x * 0.2 + y * 0.15).sin() * 0.5 + 0.5) * path * (1.0 - t * 0.4);
    c[0] += shimmer * 90.0;
    c[1] += shimmer * 48.0;
    c[2] += shimmer * 16.0;
    rgba(c[0], c[1], c[2])
}

fn paint_sun(img: &mut Raster, cx: f32, cy: f32) {
    let w = img.width as i32;
    let h = img.height as i32;
    for y in (cy as i32 - 90)..(cy as i32 + 90) {
        for x in (cx as i32 - 90)..(cx as i32 + 90) {
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d > 86.0 {
                continue;
            }
            let core = (1.0 - d / 28.0).clamp(0.0, 1.0);
            let halo = (1.0 - d / 86.0).clamp(0.0, 1.0).powf(1.6);
            let dst = img.get(x, y);
            let add_r = core * 255.0 + halo * 180.0;
            let add_g = core * 210.0 + halo * 90.0;
            let add_b = core * 140.0 + halo * 30.0;
            img.set(
                x,
                y,
                Rgba::new(
                    (dst.r as f32 + add_r).min(255.0) as u8,
                    (dst.g as f32 + add_g).min(255.0) as u8,
                    (dst.b as f32 + add_b).min(255.0) as u8,
                    255,
                ),
            );
        }
    }
}

fn paint_headland(img: &mut Raster, w: f32, h: f32, horizon: f32) {
    for y in 0..img.height {
        for x in 0..img.width {
            let fx = x as f32;
            let fy = y as f32;
            let wave = (fx * 0.009).sin() * 22.0 + (fx * 0.021).sin() * 10.0;
            let left_lift = ((w * 0.34 - fx).max(0.0) / w) * 70.0;
            let body = 28.0 + wave + left_lift;
            // Ease the headland down into the water so it does not end in a vertical cut.
            let tip = w * 0.58;
            let taper = ((tip - fx) / (w * 0.16)).clamp(0.0, 1.0);
            let taper = taper * taper * (3.0 - 2.0 * taper);
            let ridge = horizon - body * taper;
            // Keep the headland base on the water horizon so the left cliff
            // does not drop below the open-water line and end in a step.
            let waterline = horizon + 1.0;
            let land = fx < tip && fy < waterline + 2.0;
            if land && fy > ridge - 2.0 {
                let shade = ((fy - ridge) / 70.0).clamp(0.0, 1.0);
                let n = fbm(fx * 0.02, fy * 0.03);
                let rock = mix3([58.0 + n * 16.0, 46.0 + n * 10.0, 62.0], [24.0, 28.0, 40.0], shade);
                let dst = img.get(x as i32, y as i32);
                let mut a = if fy < ridge + 1.5 { ((fy - (ridge - 1.5)) / 3.0).clamp(0.0, 1.0) } else { 1.0 };
                if fy > waterline - 2.0 {
                    a *= ((waterline + 2.0 - fy) / 4.0).clamp(0.0, 1.0);
                }
                img.set(
                    x as i32,
                    y as i32,
                    Rgba::new(
                        (dst.r as f32 + (rock[0] - dst.r as f32) * a) as u8,
                        (dst.g as f32 + (rock[1] - dst.g as f32) * a) as u8,
                        (dst.b as f32 + (rock[2] - dst.b as f32) * a) as u8,
                        255,
                    ),
                );
            }
            let rock_tip = w * 0.50;
            let rock_fade = ((rock_tip - fx) / (w * 0.12)).clamp(0.0, 1.0);
            let rock_fade = rock_fade * rock_fade * (3.0 - 2.0 * rock_fade);
            let rock_line = h - (86.0 + (fx * 0.018).sin() * 18.0 + (fx * 0.05).sin() * 8.0
                + if fx < 280.0 { (280.0 - fx) * 0.16 } else { 0.0 })
                * rock_fade;
            if fy > rock_line && fx < rock_tip && rock_fade > 0.0 {
                let n = fbm(fx * 0.025, fy * 0.03);
                let edge = ((fy - rock_line) / 4.0).clamp(0.0, 1.0) * rock_fade;
                let dst = img.get(x as i32, y as i32);
                let rock = [42.0 + n * 30.0, 36.0 + n * 18.0, 34.0 + n * 12.0];
                img.set(
                    x as i32,
                    y as i32,
                    Rgba::new(
                        (dst.r as f32 + (rock[0] - dst.r as f32) * edge) as u8,
                        (dst.g as f32 + (rock[1] - dst.g as f32) * edge) as u8,
                        (dst.b as f32 + (rock[2] - dst.b as f32) * edge) as u8,
                        255,
                    ),
                );
            }
        }
    }
    paint_lighthouse(img, w * 0.30, horizon - 78.0);
}

fn paint_lighthouse(img: &mut Raster, x: f32, base: f32) {
    for y in (base - 78.0) as i32..=base as i32 {
        for dx in -7..=7 {
            let px = x as i32 + dx;
            if !img.in_bounds(px, y) {
                continue;
            }
            let band = ((base as i32 - y) / 10) % 2 == 0;
            let c = if band { Rgba::new(236, 228, 214, 255) } else { Rgba::new(168, 52, 48, 255) };
            img.set(px, y, c);
        }
    }
    for y in (base - 92.0) as i32..(base - 76.0) as i32 {
        for dx in -10..=10 {
            let px = x as i32 + dx;
            if img.in_bounds(px, y) {
                img.set(px, y, Rgba::new(42, 36, 40, 255));
            }
        }
    }
    for y in (base - 88.0) as i32..(base - 80.0) as i32 {
        for dx in -4..=4 {
            let px = x as i32 + dx;
            if img.in_bounds(px, y) {
                img.set(px, y, Rgba::new(255, 214, 120, 255));
            }
        }
    }
}

fn paint_boats(img: &mut Raster, w: f32, horizon: f32) {
    hull(img, w * 0.58, horizon + 36.0, 78.0, 16.0, [236, 228, 210]);
    hull(img, w * 0.78, horizon + 78.0, 110.0, 20.0, [42, 48, 62]);
    sail(img, w * 0.58, horizon + 36.0, 46.0);
}

fn hull(img: &mut Raster, cx: f32, cy: f32, len: f32, thick: f32, color: [u8; 3]) {
    for y in (cy - thick) as i32..=(cy + thick) as i32 {
        for x in (cx - len * 0.5) as i32..=(cx + len * 0.5) as i32 {
            if !img.in_bounds(x, y) {
                continue;
            }
            let nx = ((x as f32 - cx) / (len * 0.5)).abs();
            let ny = ((y as f32 - cy) / thick).abs();
            if ny < (1.0 - nx * nx) {
                img.set(x, y, Rgba::new(color[0], color[1], color[2], 255));
            }
        }
    }
}

fn sail(img: &mut Raster, cx: f32, cy: f32, height: f32) {
    for y in (cy - height) as i32..=cy as i32 {
        let t = (cy - y as f32) / height;
        let half = 16.0 * (1.0 - t);
        for x in (cx - 2.0) as i32..=(cx + half) as i32 {
            if img.in_bounds(x, y) {
                img.set(x, y, Rgba::new(244, 236, 220, 255));
            }
        }
    }
    for y in (cy - height) as i32..=cy as i32 {
        if img.in_bounds(cx as i32, y) {
            img.set(cx as i32, y, Rgba::new(60, 48, 40, 255));
        }
    }
}

fn paint_foam(img: &mut Raster, w: f32, h: f32, horizon: f32) {
    for y in horizon as i32..h as i32 {
        for x in 0..w as i32 {
            let fy = y as f32;
            let fx = x as f32;
            let band = ((fy - horizon) / 18.0).sin().abs();
            if band > 0.92 && fbm(fx * 0.05, fy * 0.08) > 0.62 {
                let dst = img.get(x, y);
                img.set(
                    x,
                    y,
                    Rgba::new(
                        dst.r.saturating_add(40),
                        dst.g.saturating_add(46),
                        dst.b.saturating_add(42),
                        255,
                    ),
                );
            }
        }
    }
}

fn grain(img: &mut Raster) {
    for y in 0..img.height {
        for x in 0..img.width {
            let n = hash(x, y);
            let dst = img.get(x as i32, y as i32);
            let d = ((n - 0.5) * 10.0) as i16;
            img.set(
                x as i32,
                y as i32,
                Rgba::new(
                    (dst.r as i16 + d).clamp(0, 255) as u8,
                    (dst.g as i16 + d).clamp(0, 255) as u8,
                    (dst.b as i16 + d).clamp(0, 255) as u8,
                    255,
                ),
            );
        }
    }
}

fn fbm(x: f32, y: f32) -> f32 {
    let mut v = 0.0;
    let mut a = 0.5;
    let mut f = 1.0;
    for _ in 0..4 {
        v += a * value_noise(x * f, y * f);
        f *= 2.03;
        a *= 0.5;
    }
    v
}

fn value_noise(x: f32, y: f32) -> f32 {
    let x0 = x.floor();
    let y0 = y.floor();
    let tx = x - x0;
    let ty = y - y0;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let n00 = hash(x0 as u32, y0 as u32);
    let n10 = hash(x0 as u32 + 1, y0 as u32);
    let n01 = hash(x0 as u32, y0 as u32 + 1);
    let n11 = hash(x0 as u32 + 1, y0 as u32 + 1);
    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;
    nx0 + (nx1 - nx0) * sy
}

fn hash(x: u32, y: u32) -> f32 {
    let mut n = x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn rgba(r: f32, g: f32, b: f32) -> Rgba {
    Rgba::new(r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, b.clamp(0.0, 255.0) as u8, 255)
}
