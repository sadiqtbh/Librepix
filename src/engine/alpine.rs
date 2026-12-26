// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
//! Original Alpine Dusk studio composition used by the approved workspace.

use super::adjust::Adjustment;
use super::blend::BlendMode;
use super::color::Rgba;
use super::document::Document;
use super::layer::{Layer, LayerKind, Mask};
use super::raster::Raster;
use super::styles::{DropShadow, LayerStyles, OuterGlow};
use super::text::{TextAlign, TextLayer};
use crate::error::LpResult;

pub const ALPINE_TITLE: &str = "alpine-sunset";
const W: u32 = 1600;
const H: u32 = 900;

pub fn build_alpine_dusk() -> LpResult<Document> {
    let sky = paint_sky()?;
    let mut doc = Document::from_raster(sky, ALPINE_TITLE);
    doc.dpi = 300.0;
    doc.layers[0].name = "Background".into();
    doc.layers[0].locked = true;

    push_raster(&mut doc, "Mountains & Lake", paint_mountains()?);
    let mut glow = Layer::raster(doc.layers.len() as u64 + 1, "Sun Glow", paint_glow()?);
    glow.id = next_id(&doc);
    glow.blend = BlendMode::Screen;
    glow.opacity = 0.82;
    doc.layers.push(glow);

    let (hiker, mask) = paint_hiker()?;
    let mut hiker_layer = Layer::raster(next_id(&doc), "Hiker", hiker);
    hiker_layer.mask = Some(mask);
    doc.layers.push(hiker_layer);

    doc.add_adjustment(Adjustment::Curves {
        points: vec![(0.0, 0.0), (66.0, 54.0), (190.0, 203.0), (255.0, 255.0)],
        red: vec![(0.0, 0.0), (255.0, 255.0)],
        green: vec![(0.0, 0.0), (255.0, 255.0)],
        blue: vec![(0.0, 0.0), (255.0, 255.0)],
    });
    doc.active_layer_mut().name = "Curves 1".into();

    let title = paint_title()?;
    let mut text = Layer::raster(next_id(&doc), "ALPINE DUSK", title);
    text.kind = LayerKind::Text(TextLayer {
        content: "ALPINE DUSK".into(),
        x: 104.0,
        y: 182.0,
        size: 108.0,
        color: [255, 244, 234, 255],
        bold: true,
        align: TextAlign::Left,
        tracking: 4.0,
    });
    text.styles = LayerStyles {
        drop_shadow: Some(DropShadow {
            color: [11, 6, 24, 255],
            opacity: 0.65,
            angle: 120.0,
            distance: 14.0,
            size: 18.0,
            spread: 4.0,
            contour: "Linear".into(),
            blend: "Multiply".into(),
        }),
        outer_glow: Some(OuterGlow {
            color: [255, 154, 114, 255],
            opacity: 0.35,
            size: 34.0,
            spread: 8.0,
            range: 50.0,
            blend: "Screen".into(),
        }),
        ..LayerStyles::default()
    };
    doc.layers.push(text);

    let subtitle = subtitle_layer();
    let mut sub = Layer::raster(next_id(&doc), subtitle.content.clone(), subtitle.rasterize(W, H)?);
    sub.kind = LayerKind::Text(subtitle);
    sub.styles.drop_shadow = Some(DropShadow {
        color: [11, 6, 24, 255],
        opacity: 0.45,
        angle: 120.0,
        distance: 4.0,
        size: 8.0,
        spread: 0.0,
        contour: "Linear".into(),
        blend: "Multiply".into(),
    });
    doc.layers.push(sub);
    doc.active = doc.layers.len() - 2;
    doc.next_id = doc.layers.iter().map(|l| l.id).max().unwrap_or(1) + 1;
    doc.dirty = false;
    Ok(doc)
}

fn next_id(doc: &Document) -> u64 {
    doc.layers.iter().map(|l| l.id).max().unwrap_or(0) + 1
}

fn push_raster(doc: &mut Document, name: &str, pixels: Raster) {
    let id = next_id(doc);
    doc.layers.push(Layer::raster(id, name, pixels));
}

struct Rng(u32);
impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(16807) % 2147483647;
        self.0 as f32 / 2147483647.0
    }
}

fn paint_sky() -> LpResult<Raster> {
    let mut img = Raster::new(W, H)?;
    for y in 0..H {
        let t = y as f32 / 640.0;
        let c = sky_color(t.min(1.15));
        for x in 0..W {
            img.set(x as i32, y as i32, c);
        }
    }
    let mut rng = Rng::new(11);
    for _ in 0..260 {
        let y = rng.next() * 300.0;
        let x = rng.next() * W as f32;
        let a = rng.next() * 0.8 * (1.0 - y / 320.0).max(0.0);
        let r = rng.next() * 1.5 + 0.3;
        stamp_disc(&mut img, x, y, r, Rgba::new(255, 255, 255, (a * 255.0) as u8));
    }
    let mut rng = Rng::new(19);
    for i in 0..46 {
        let y = 250.0 + rng.next() * 250.0;
        let x = rng.next() * W as f32;
        let warm = i % 3 != 0;
        let a = if warm { 0.10 + rng.next() * 0.22 } else { 0.18 + rng.next() * 0.25 };
        let col = if warm {
            Rgba::new(255, 168, 128, (a * 255.0) as u8)
        } else {
            Rgba::new(62, 38, 100, (a * 255.0) as u8)
        };
        stamp_ellipse(&mut img, x, y, 60.0 + rng.next() * 210.0, 3.0 + rng.next() * 9.0, col);
    }
    Ok(img)
}

fn sky_color(t: f32) -> Rgba {
    let stops = [
        (0.00, [16.0, 22.0, 58.0]),
        (0.30, [43.0, 42.0, 104.0]),
        (0.55, [122.0, 74.0, 134.0]),
        (0.75, [217.0, 106.0, 120.0]),
        (0.90, [248.0, 160.0, 106.0]),
        (1.00, [255.0, 207.0, 138.0]),
    ];
    let t = t.clamp(0.0, 1.0);
    for pair in stops.windows(2) {
        if t <= pair[1].0 {
            let u = (t - pair[0].0) / (pair[1].0 - pair[0].0);
            return Rgba::new(
                lerp(pair[0].1[0], pair[1].1[0], u) as u8,
                lerp(pair[0].1[1], pair[1].1[1], u) as u8,
                lerp(pair[0].1[2], pair[1].1[2], u) as u8,
                255,
            );
        }
    }
    Rgba::new(255, 207, 138, 255)
}

fn paint_mountains() -> LpResult<Raster> {
    let mut img = Raster::new(W, H)?;
    let far = ridge(5, &[(0.0, 520.0), (170.0, 455.0), (330.0, 500.0), (520.0, 385.0), (700.0, 500.0), (860.0, 470.0), (1040.0, 520.0), (1250.0, 400.0), (1420.0, 480.0), (1600.0, 430.0)], 60.0);
    fill_ridge(&mut img, &far, 660.0, |y| mix([109.0, 74.0, 134.0], [201.0, 114.0, 138.0], ((y - 380.0) / 280.0).clamp(0.0, 1.0)));
    let main = ridge(23, &[(0.0, 610.0), (180.0, 520.0), (300.0, 560.0), (470.0, 330.0), (560.0, 420.0), (640.0, 380.0), (830.0, 590.0), (960.0, 540.0), (1140.0, 300.0), (1270.0, 450.0), (1340.0, 420.0), (1600.0, 600.0)], 74.0);
    fill_ridge(&mut img, &main, 672.0, |y| {
        let t = ((y - 300.0) / 372.0).clamp(0.0, 1.0);
        if t < 0.6 {
            mix([58.0, 44.0, 98.0], [77.0, 54.0, 112.0], t / 0.6)
        } else {
            mix([77.0, 54.0, 112.0], [138.0, 79.0, 124.0], (t - 0.6) / 0.4)
        }
    });
    paint_snow(&mut img, &main, 470.0);
    let near = ridge(41, &[(0.0, 570.0), (150.0, 590.0), (360.0, 650.0), (620.0, 668.0), (900.0, 660.0), (1120.0, 640.0), (1330.0, 600.0), (1600.0, 560.0)], 38.0);
    fill_ridge(&mut img, &near, 672.0, |y| mix([38.0, 29.0, 70.0], [59.0, 39.0, 84.0], ((y - 560.0) / 112.0).clamp(0.0, 1.0)));

    for y in 668..H {
        let t = (y - 668) as f32 / (H - 668) as f32;
        let c = if t < 0.18 {
            mix([229.0, 140.0, 120.0], [154.0, 91.0, 132.0], t / 0.18)
        } else if t < 0.55 {
            mix([154.0, 91.0, 132.0], [59.0, 49.0, 104.0], (t - 0.18) / 0.37)
        } else {
            mix([59.0, 49.0, 104.0], [20.0, 21.0, 50.0], (t - 0.55) / 0.45)
        };
        for x in 0..W {
            img.set(x as i32, y as i32, Rgba::new(c[0] as u8, c[1] as u8, c[2] as u8, 255));
        }
    }
    // Soft mirrored ridge in the lake.
    for y in 668..H {
        let src_y = (668 * 2 - y as i32).clamp(0, 667) as u32;
        let fade = 0.42 * (1.0 - (y - 668) as f32 / 232.0).clamp(0.0, 1.0);
        for x in 0..W {
            let src = img.get(x as i32, src_y as i32);
            if src.a < 8 {
                continue;
            }
            let dst = img.get(x as i32, y as i32);
            img.set(x as i32, y as i32, blend(dst, src, fade));
        }
    }
    let mut rng = Rng::new(77);
    for _ in 0..420 {
        let y = 674.0 + rng.next().powf(1.6) * 220.0;
        let w = 8.0 + rng.next() * 70.0;
        let x = if rng.next() < 0.45 { 1010.0 + (rng.next() - 0.5) * (60.0 + (y - 668.0) * 2.0) } else { rng.next() * W as f32 };
        let a = rng.next() * 0.28 * (1.0 - (y - 668.0) / 280.0).max(0.0);
        let col = Rgba::new(255, (170.0 + rng.next() * 60.0) as u8, (140.0 + rng.next() * 60.0) as u8, (a * 255.0) as u8);
        for dx in 0..w as i32 {
            over(&mut img, (x - w * 0.5) as i32 + dx, y as i32, col);
        }
    }
    let mut rng = Rng::new(5);
    for _ in 0..70 {
        let x = rng.next() * 330.0;
        pine(&mut img, x, 716.0 + x * 0.06 + rng.next() * 14.0, 26.0 + rng.next() * 62.0 * (1.0 - x / 420.0), [21, 19, 48]);
    }
    let mut rng = Rng::new(8);
    for _ in 0..60 {
        let x = 1330.0 + rng.next() * 280.0;
        pine(&mut img, x, 700.0 + (1600.0 - x) * 0.1 + rng.next() * 14.0, 24.0 + (x - 1300.0) / 3.0 * rng.next() + 18.0, [21, 19, 48]);
    }
    let left = ridge(8, &[(0.0, 700.0), (170.0, 724.0), (330.0, 790.0), (430.0, 905.0)], 14.0);
    fill_ridge(&mut img, &left, H as f32, |_| [18.0, 16.0, 41.0]);
    let right = ridge(9, &[(1190.0, 905.0), (1310.0, 790.0), (1440.0, 712.0), (1600.0, 690.0)], 14.0);
    fill_ridge(&mut img, &right, H as f32, |_| [18.0, 16.0, 41.0]);
    Ok(img)
}

fn paint_glow() -> LpResult<Raster> {
    let mut img = Raster::new(W, H)?;
    let cx = 1000.0;
    let cy = 560.0;
    for y in 0..H {
        for x in 0..W {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            let a = if d < 28.0 {
                0.95
            } else {
                (1.0 - d / 420.0).clamp(0.0, 1.0).powf(1.8) * 0.72
            };
            if a > 0.01 {
                img.set(x as i32, y as i32, Rgba::new(255, 214, 160, (a * 255.0) as u8));
            }
        }
    }
    Ok(img)
}

fn paint_hiker() -> LpResult<(Raster, Mask)> {
    let mut img = Raster::new(W, H)?;
    let mut mask = Mask {
        width: W,
        height: H,
        enabled: true,
        data: vec![0; (W * H) as usize],
    };
    // Rock shelf and figure, matching the studio preview silhouette.
    let rock = [
        (230.0, 900.0), (262.0, 840.0), (318.0, 812.0), (352.0, 770.0), (420.0, 752.0),
        (512.0, 748.0), (590.0, 766.0), (628.0, 800.0), (664.0, 808.0), (700.0, 850.0), (770.0, 900.0),
    ];
    fill_poly(&mut img, &mut mask, &rock, [13, 11, 31, 255]);
    stroke_line(&mut img, &mut mask, 466.0, 668.0, 446.0, 712.0, 10.0);
    stroke_line(&mut img, &mut mask, 446.0, 712.0, 440.0, 752.0, 10.0);
    stroke_line(&mut img, &mut mask, 482.0, 668.0, 504.0, 708.0, 10.0);
    stroke_line(&mut img, &mut mask, 504.0, 708.0, 510.0, 750.0, 10.0);
    let torso = [(458.0, 672.0), (456.0, 606.0), (468.0, 588.0), (492.0, 590.0), (498.0, 612.0), (494.0, 672.0)];
    fill_poly(&mut img, &mut mask, &torso, [13, 11, 31, 255]);
    fill_rect(&mut img, &mut mask, 428.0, 598.0, 34.0, 62.0, [13, 11, 31, 255]);
    fill_rect(&mut img, &mut mask, 431.0, 587.0, 28.0, 16.0, [13, 11, 31, 255]);
    stamp_disc_mask(&mut img, &mut mask, 481.0, 570.0, 15.0);
    stamp_ellipse_mask(&mut img, &mut mask, 482.0, 561.0, 18.0, 9.0);
    stroke_line(&mut img, &mut mask, 488.0, 608.0, 512.0, 636.0, 4.5);
    stroke_line(&mut img, &mut mask, 512.0, 636.0, 534.0, 646.0, 4.5);
    stroke_line(&mut img, &mut mask, 534.0, 640.0, 556.0, 752.0, 1.8);
    // Warm rim on the sun side.
    for y in 540..900 {
        for x in 420..780 {
            let i = (y * W + x) as usize;
            if mask.data[i] > 0 {
                let right = x + 1 < W && mask.data[(y * W + x + 1) as usize] == 0;
                if right {
                    over(&mut img, x as i32, y as i32, Rgba::new(255, 157, 120, 180));
                }
            }
        }
    }
    Ok((img, mask))
}

fn paint_title() -> LpResult<Raster> {
    let mut title = TextLayer::default();
    title.content = "ALPINE DUSK".into();
    title.x = 104.0;
    title.y = 182.0;
    title.size = 108.0;
    title.bold = true;
    title.color = [255, 244, 234, 255];
    title.tracking = 4.0;
    title.rasterize(W, H)
}

fn subtitle_layer() -> TextLayer {
    let mut sub = TextLayer::default();
    sub.content = "WRITTEN IN RUST BY YEASIN ARAFAT SADIQ".into();
    sub.x = 108.0;
    sub.y = 228.0;
    sub.size = 20.0;
    sub.bold = false;
    sub.color = [255, 236, 220, 235];
    sub.tracking = 3.4;
    sub.align = TextAlign::Left;
    sub
}

fn ridge(seed: u32, pts: &[(f32, f32)], mut rough: f32) -> Vec<(f32, f32)> {
    let mut rng = Rng::new(seed);
    let mut p = pts.to_vec();
    for _ in 0..6 {
        let mut n = vec![p[0]];
        for i in 1..p.len() {
            let a = p[i - 1];
            let b = p[i];
            n.push(((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5 + (rng.next() - 0.5) * rough));
            n.push(b);
        }
        p = n;
        rough *= 0.52;
    }
    p
}

fn fill_ridge(img: &mut Raster, pts: &[(f32, f32)], base: f32, color: impl Fn(f32) -> [f32; 3]) {
    for x in 0..img.width {
        let y_ridge = sample_ridge(pts, x as f32);
        let y0 = y_ridge.max(0.0) as u32;
        let y1 = base.min(img.height as f32) as u32;
        for y in y0..y1 {
            let c = color(y as f32);
            img.set(x as i32, y as i32, Rgba::new(c[0] as u8, c[1] as u8, c[2] as u8, 255));
        }
    }
}

fn sample_ridge(pts: &[(f32, f32)], x: f32) -> f32 {
    if x <= pts[0].0 {
        return pts[0].1;
    }
    for pair in pts.windows(2) {
        if x <= pair[1].0 {
            let t = (x - pair[0].0) / (pair[1].0 - pair[0].0).max(0.001);
            return lerp(pair[0].1, pair[1].1, t);
        }
    }
    pts.last().map(|p| p.1).unwrap_or(0.0)
}

fn paint_snow(img: &mut Raster, pts: &[(f32, f32)], line: f32) {
    let mut rng = Rng::new(9);
    for i in 2..pts.len().saturating_sub(2) {
        let (_x, y) = pts[i];
        if y > line {
            continue;
        }
        let depth = (line - y) * 0.62 + 8.0;
        let lit = pts[i + 1].1 > y;
        let col = if lit { [255.0, 195.0, 174.0] } else { [143.0, 127.0, 192.0] };
        let x0 = pts[i - 1].0;
        let x1 = pts[i + 1].0 + 6.0 + rng.next() * 18.0;
        for px in x0.max(0.0) as u32..x1.min(img.width as f32) as u32 {
            let top = sample_ridge(pts, px as f32);
            let bot = (top + depth * (0.35 + rng.next() * 0.15)).min(line + 8.0);
            for py in top.max(0.0) as u32..bot.min(img.height as f32) as u32 {
                let fade = 1.0 - ((py as f32 - top) / depth.max(1.0)).clamp(0.0, 1.0);
                if fade > 0.15 {
                    let dst = img.get(px as i32, py as i32);
                    img.set(px as i32, py as i32, blend(dst, Rgba::new(col[0] as u8, col[1] as u8, col[2] as u8, 255), fade * 0.85));
                }
            }
        }
    }
}

fn pine(img: &mut Raster, x: f32, y: f32, h: f32, color: [u8; 3]) {
    let n = 6;
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let w = h * 0.26 * t + 2.0;
        let yy = y - h + h * t * 0.95;
        for dx in -(w as i32)..=(w as i32) {
            let px = x as i32 + dx;
            let py = yy as i32;
            if img.in_bounds(px, py) {
                img.set(px, py, Rgba::new(color[0], color[1], color[2], 255));
            }
            if img.in_bounds(px, py + 1) {
                img.set(px, py + 1, Rgba::new(color[0], color[1], color[2], 255));
            }
        }
    }
}

fn fill_poly(img: &mut Raster, mask: &mut Mask, pts: &[(f32, f32)], color: [u8; 4]) {
    let min_y = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min).max(0.0) as i32;
    let max_y = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max).min(img.height as f32 - 1.0) as i32;
    for y in min_y..=max_y {
        let mut xs = Vec::new();
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            if (a.1 <= y as f32 && b.1 > y as f32) || (b.1 <= y as f32 && a.1 > y as f32) {
                let t = (y as f32 - a.1) / (b.1 - a.1);
                xs.push(a.0 + t * (b.0 - a.0));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for pair in xs.chunks(2) {
            if pair.len() < 2 {
                continue;
            }
            let x0 = pair[0].max(0.0) as i32;
            let x1 = pair[1].min(img.width as f32 - 1.0) as i32;
            for x in x0..=x1 {
                img.set(x, y, Rgba::new(color[0], color[1], color[2], color[3]));
                mask.data[(y as u32 * W + x as u32) as usize] = 255;
            }
        }
    }
}

fn fill_rect(img: &mut Raster, mask: &mut Mask, x: f32, y: f32, w: f32, h: f32, color: [u8; 4]) {
    for py in y as i32..(y + h) as i32 {
        for px in x as i32..(x + w) as i32 {
            if img.in_bounds(px, py) {
                img.set(px, py, Rgba::new(color[0], color[1], color[2], color[3]));
                mask.data[(py as u32 * W + px as u32) as usize] = 255;
            }
        }
    }
}

fn stroke_line(img: &mut Raster, mask: &mut Mask, x0: f32, y0: f32, x1: f32, y1: f32, width: f32) {
    let steps = ((x1 - x0).hypot(y1 - y0) * 2.0).max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        stamp_disc_mask(img, mask, lerp(x0, x1, t), lerp(y0, y1, t), width);
    }
}

fn stamp_disc_mask(img: &mut Raster, mask: &mut Mask, cx: f32, cy: f32, r: f32) {
    let rr = r.ceil() as i32;
    for y in (cy as i32 - rr)..=(cy as i32 + rr) {
        for x in (cx as i32 - rr)..=(cx as i32 + rr) {
            if (x as f32 - cx).hypot(y as f32 - cy) <= r && img.in_bounds(x, y) {
                img.set(x, y, Rgba::new(13, 11, 31, 255));
                mask.data[(y as u32 * W + x as u32) as usize] = 255;
            }
        }
    }
}

fn stamp_ellipse_mask(img: &mut Raster, mask: &mut Mask, cx: f32, cy: f32, rx: f32, ry: f32) {
    for y in (cy - ry) as i32..=(cy + ry) as i32 {
        for x in (cx - rx) as i32..=(cx + rx) as i32 {
            let nx = (x as f32 - cx) / rx;
            let ny = (y as f32 - cy) / ry;
            if nx * nx + ny * ny <= 1.0 && img.in_bounds(x, y) {
                img.set(x, y, Rgba::new(13, 11, 31, 255));
                mask.data[(y as u32 * W + x as u32) as usize] = 255;
            }
        }
    }
}

fn stamp_disc(img: &mut Raster, cx: f32, cy: f32, r: f32, color: Rgba) {
    let rr = r.ceil() as i32 + 1;
    for y in (cy as i32 - rr)..=(cy as i32 + rr) {
        for x in (cx as i32 - rr)..=(cx as i32 + rr) {
            if (x as f32 - cx).hypot(y as f32 - cy) <= r {
                over(img, x, y, color);
            }
        }
    }
}

fn stamp_ellipse(img: &mut Raster, cx: f32, cy: f32, rx: f32, ry: f32, color: Rgba) {
    for y in (cy - ry) as i32..=(cy + ry) as i32 {
        for x in (cx - rx) as i32..=(cx + rx) as i32 {
            let nx = (x as f32 - cx) / rx.max(0.5);
            let ny = (y as f32 - cy) / ry.max(0.5);
            if nx * nx + ny * ny <= 1.0 {
                over(img, x, y, color);
            }
        }
    }
}

fn over(img: &mut Raster, x: i32, y: i32, src: Rgba) {
    if !img.in_bounds(x, y) || src.a == 0 {
        return;
    }
    let dst = img.get(x, y);
    img.set(x, y, blend(dst, src, src.a as f32 / 255.0));
}

fn blend(dst: Rgba, src: Rgba, a: f32) -> Rgba {
    let a = a.clamp(0.0, 1.0);
    Rgba::new(
        lerp(dst.r as f32, src.r as f32, a) as u8,
        lerp(dst.g as f32, src.g as f32, a) as u8,
        lerp(dst.b as f32, src.b as f32, a) as u8,
        255,
    )
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
