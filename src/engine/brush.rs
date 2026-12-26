// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::blend::composite_pixel;
use super::color::Rgba;
use super::raster::Raster;
use super::selection::Selection;

#[derive(Clone, Copy, Debug)]
pub struct BrushSettings {
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub spacing: f32,
}

impl Default for BrushSettings {
    fn default() -> Self {
        Self { size: 18.0, hardness: 0.75, opacity: 1.0, spacing: 0.18 }
    }
}

fn stamp_weight(dx: f32, dy: f32, radius: f32, hardness: f32) -> f32 {
    let d = (dx * dx + dy * dy).sqrt();
    if d >= radius {
        return 0.0;
    }
    let inner = radius * hardness.clamp(0.0, 0.99);
    if d <= inner {
        1.0
    } else {
        1.0 - (d - inner) / (radius - inner).max(0.001)
    }
}

pub fn stamp(
    raster: &mut Raster,
    cx: f32,
    cy: f32,
    color: Rgba,
    settings: BrushSettings,
    erase: bool,
    selection: Option<&Selection>,
) {
    let radius = (settings.size * 0.5).max(0.5);
    let min_x = (cx - radius - 1.0).floor() as i32;
    let max_x = (cx + radius + 1.0).ceil() as i32;
    let min_y = (cy - radius - 1.0).floor() as i32;
    let max_y = (cy + radius + 1.0).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if !raster.in_bounds(x, y) {
                continue;
            }
            let mut w = stamp_weight(x as f32 + 0.5 - cx, y as f32 + 0.5 - cy, radius, settings.hardness);
            if w <= 0.0 {
                continue;
            }
            if let Some(sel) = selection {
                w *= sel.coverage(x, y) as f32 / 255.0;
            }
            if w <= 0.0 {
                continue;
            }
            let opacity = settings.opacity * w;
            if erase {
                let mut px = raster.get(x, y);
                px.a = ((px.a as f32) * (1.0 - opacity)).round().clamp(0.0, 255.0) as u8;
                raster.set(x, y, px);
            } else {
                let dst = raster.get_array(x as u32, y as u32);
                let src = [color.r, color.g, color.b, color.a];
                let out = composite_pixel(dst, src, super::blend::BlendMode::Normal, opacity);
                raster.set_array(x as u32, y as u32, out);
            }
        }
    }
}

pub fn stroke(
    raster: &mut Raster,
    from: (f32, f32),
    to: (f32, f32),
    color: Rgba,
    settings: BrushSettings,
    erase: bool,
    selection: Option<&Selection>,
) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let dist = (dx * dx + dy * dy).sqrt();
    let step = (settings.size * settings.spacing).max(0.6);
    let n = (dist / step).ceil().max(1.0) as i32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        stamp(
            raster,
            from.0 + dx * t,
            from.1 + dy * t,
            color,
            settings,
            erase,
            selection,
        );
    }
}

pub fn clone_stamp(
    dest: &mut Raster,
    source: &Raster,
    dest_pt: (f32, f32),
    source_pt: (f32, f32),
    settings: BrushSettings,
    selection: Option<&Selection>,
) {
    let radius = (settings.size * 0.5).max(0.5);
    let min_x = (dest_pt.0 - radius - 1.0).floor() as i32;
    let max_x = (dest_pt.0 + radius + 1.0).ceil() as i32;
    let min_y = (dest_pt.1 - radius - 1.0).floor() as i32;
    let max_y = (dest_pt.1 + radius + 1.0).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if !dest.in_bounds(x, y) {
                continue;
            }
            let mut w = stamp_weight(
                x as f32 + 0.5 - dest_pt.0,
                y as f32 + 0.5 - dest_pt.1,
                radius,
                settings.hardness,
            );
            if let Some(sel) = selection {
                w *= sel.coverage(x, y) as f32 / 255.0;
            }
            if w <= 0.0 {
                continue;
            }
            let sx = source_pt.0 + (x as f32 + 0.5 - dest_pt.0);
            let sy = source_pt.1 + (y as f32 + 0.5 - dest_pt.1);
            let sample = source.sample_bilinear(sx - 0.5, sy - 0.5);
            let dst = dest.get_array(x as u32, y as u32);
            let out = composite_pixel(dst, sample.to_array(), super::blend::BlendMode::Normal, settings.opacity * w);
            dest.set_array(x as u32, y as u32, out);
        }
    }
}

pub fn flood_fill(
    raster: &mut Raster,
    x: i32,
    y: i32,
    color: Rgba,
    tolerance: f32,
    selection: Option<&Selection>,
) {
    if !raster.in_bounds(x, y) {
        return;
    }
    if let Some(sel) = selection {
        if sel.coverage(x, y) == 0 {
            return;
        }
    }
    let target = raster.get(x, y);
    if target.distance(color) < 0.5 && target.a == color.a {
        return;
    }
    let mut stack = vec![(x, y)];
    let mut seen = vec![false; (raster.width * raster.height) as usize];
    while let Some((cx, cy)) = stack.pop() {
        if !raster.in_bounds(cx, cy) {
            continue;
        }
        let idx = (cy as u32 * raster.width + cx as u32) as usize;
        if seen[idx] {
            continue;
        }
        seen[idx] = true;
        if let Some(sel) = selection {
            if sel.coverage(cx, cy) == 0 {
                continue;
            }
        }
        if raster.get(cx, cy).distance(target) > tolerance {
            continue;
        }
        raster.set(cx, cy, color);
        stack.push((cx + 1, cy));
        stack.push((cx - 1, cy));
        stack.push((cx, cy + 1));
        stack.push((cx, cy - 1));
    }
}

pub fn linear_gradient(
    raster: &mut Raster,
    from: (f32, f32),
    to: (f32, f32),
    start: Rgba,
    end: Rgba,
    selection: Option<&Selection>,
) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let len2 = (dx * dx + dy * dy).max(1e-4);
    for y in 0..raster.height as i32 {
        for x in 0..raster.width as i32 {
            let mut cov = 1.0;
            if let Some(sel) = selection {
                cov = sel.coverage(x, y) as f32 / 255.0;
                if cov <= 0.0 {
                    continue;
                }
            }
            let t = (((x as f32 + 0.5 - from.0) * dx + (y as f32 + 0.5 - from.1) * dy) / len2)
                .clamp(0.0, 1.0);
            let c = Rgba::new(
                super::color::lerp_u8(start.r, end.r, t),
                super::color::lerp_u8(start.g, end.g, t),
                super::color::lerp_u8(start.b, end.b, t),
                super::color::lerp_u8(start.a, end.a, t),
            );
            let dst = raster.get_array(x as u32, y as u32);
            let out = composite_pixel(dst, c.to_array(), super::blend::BlendMode::Normal, cov);
            raster.set_array(x as u32, y as u32, out);
        }
    }
}
