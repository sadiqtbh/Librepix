// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::Rgba;
use super::raster::Raster;
use crate::error::LpResult;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeKind {
    Rectangle,
    Ellipse,
    Line,
    Triangle,
    RoundedRect,
    Polygon,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShapeLayer {
    pub kind: ShapeKind,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub fill: [u8; 4],
    pub stroke: [u8; 4],
    pub stroke_width: f32,
    pub filled: bool,
    #[serde(default = "default_radius")]
    pub radius: f32,
    #[serde(default = "default_sides")]
    pub sides: u32,
}

fn default_radius() -> f32 { 16.0 }
fn default_sides() -> u32 { 6 }

impl ShapeLayer {
    pub fn rasterize(&self, width: u32, height: u32) -> LpResult<Raster> {
        let mut r = Raster::new(width, height)?;
        match self.kind {
            ShapeKind::Rectangle => draw_rect(&mut r, self),
            ShapeKind::Ellipse => draw_ellipse(&mut r, self),
            ShapeKind::Line => draw_line(&mut r, self),
            ShapeKind::Triangle => draw_triangle(&mut r, self),
            ShapeKind::RoundedRect => draw_rounded(&mut r, self),
            ShapeKind::Polygon => draw_polygon(&mut r, self),
        }
        Ok(r)
    }
}

fn put(r: &mut Raster, x: i32, y: i32, c: Rgba) {
    if r.in_bounds(x, y) {
        r.set(x, y, c);
    }
}

fn draw_rect(r: &mut Raster, s: &ShapeLayer) {
    let xa = s.x0.min(s.x1).floor() as i32;
    let xb = s.x0.max(s.x1).ceil() as i32;
    let ya = s.y0.min(s.y1).floor() as i32;
    let yb = s.y0.max(s.y1).ceil() as i32;
    let fill = Rgba::from_array(s.fill);
    let stroke = Rgba::from_array(s.stroke);
    let sw = s.stroke_width.max(0.0);
    for y in ya..=yb {
        for x in xa..=xb {
            let on_edge = (x as f32) < xa as f32 + sw
                || (x as f32) > xb as f32 - sw
                || (y as f32) < ya as f32 + sw
                || (y as f32) > yb as f32 - sw;
            if on_edge && sw > 0.0 {
                put(r, x, y, stroke);
            } else if s.filled {
                put(r, x, y, fill);
            }
        }
    }
}

fn draw_ellipse(r: &mut Raster, s: &ShapeLayer) {
    let xa = s.x0.min(s.x1);
    let xb = s.x0.max(s.x1);
    let ya = s.y0.min(s.y1);
    let yb = s.y0.max(s.y1);
    let cx = (xa + xb) * 0.5;
    let cy = (ya + yb) * 0.5;
    let rx = ((xb - xa) * 0.5).max(0.5);
    let ry = ((yb - ya) * 0.5).max(0.5);
    let fill = Rgba::from_array(s.fill);
    let stroke = Rgba::from_array(s.stroke);
    let sw = s.stroke_width.max(0.0);
    for y in ya.floor() as i32..=yb.ceil() as i32 {
        for x in xa.floor() as i32..=xb.ceil() as i32 {
            let nx = (x as f32 + 0.5 - cx) / rx;
            let ny = (y as f32 + 0.5 - cy) / ry;
            let d = (nx * nx + ny * ny).sqrt();
            if d <= 1.0 {
                let edge = d >= 1.0 - (sw / rx.min(ry)).min(0.95);
                if edge && sw > 0.0 {
                    put(r, x, y, stroke);
                } else if s.filled {
                    put(r, x, y, fill);
                }
            }
        }
    }
}

fn draw_line(r: &mut Raster, s: &ShapeLayer) {
    let stroke = Rgba::from_array(s.stroke);
    let width = s.stroke_width.max(1.0);
    let dx = s.x1 - s.x0;
    let dy = s.y1 - s.y0;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let steps = len.ceil() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let cx = s.x0 + dx * t;
        let cy = s.y0 + dy * t;
        let rad = width * 0.5;
        for y in (cy - rad).floor() as i32..=(cy + rad).ceil() as i32 {
            for x in (cx - rad).floor() as i32..=(cx + rad).ceil() as i32 {
                let ddx = x as f32 + 0.5 - cx;
                let ddy = y as f32 + 0.5 - cy;
                if ddx * ddx + ddy * ddy <= rad * rad {
                    put(r, x, y, stroke);
                }
            }
        }
    }
}

fn draw_triangle(r: &mut Raster, s: &ShapeLayer) {
    let xa = s.x0.min(s.x1);
    let xb = s.x0.max(s.x1);
    let ya = s.y0.min(s.y1);
    let yb = s.y0.max(s.y1);
    let pts = [
        ((xa + xb) * 0.5, ya),
        (xa, yb),
        (xb, yb),
    ];
    let fill = Rgba::from_array(s.fill);
    for y in ya.floor() as i32..=yb.ceil() as i32 {
        for x in xa.floor() as i32..=xb.ceil() as i32 {
            if point_in_tri(x as f32 + 0.5, y as f32 + 0.5, pts) && s.filled {
                put(r, x, y, fill);
            }
        }
    }
}

fn draw_rounded(r: &mut Raster, s: &ShapeLayer) {
    let xa = s.x0.min(s.x1);
    let xb = s.x0.max(s.x1);
    let ya = s.y0.min(s.y1);
    let yb = s.y0.max(s.y1);
    let rad = s.radius.max(0.0).min((xb - xa) * 0.5).min((yb - ya) * 0.5);
    let fill = Rgba::from_array(s.fill);
    let stroke = Rgba::from_array(s.stroke);
    let sw = s.stroke_width.max(0.0);
    for y in ya.floor() as i32..=yb.ceil() as i32 {
        for x in xa.floor() as i32..=xb.ceil() as i32 {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let inside = rounded_contains(px, py, xa, ya, xb, yb, rad);
            if !inside {
                continue;
            }
            let inner = rounded_contains(px, py, xa + sw, ya + sw, xb - sw, yb - sw, (rad - sw).max(0.0));
            if !inner && sw > 0.0 {
                put(r, x, y, stroke);
            } else if s.filled {
                put(r, x, y, fill);
            }
        }
    }
}

fn rounded_contains(px: f32, py: f32, xa: f32, ya: f32, xb: f32, yb: f32, rad: f32) -> bool {
    if px < xa || py < ya || px > xb || py > yb {
        return false;
    }
    let cx = px.clamp(xa + rad, xb - rad);
    let cy = py.clamp(ya + rad, yb - rad);
    let dx = px - cx;
    let dy = py - cy;
    dx * dx + dy * dy <= rad * rad + 0.35 || (px >= xa + rad && px <= xb - rad) || (py >= ya + rad && py <= yb - rad)
}

fn draw_polygon(r: &mut Raster, s: &ShapeLayer) {
    let xa = s.x0.min(s.x1);
    let xb = s.x0.max(s.x1);
    let ya = s.y0.min(s.y1);
    let yb = s.y0.max(s.y1);
    let cx = (xa + xb) * 0.5;
    let cy = (ya + yb) * 0.5;
    let rx = ((xb - xa) * 0.5).max(1.0);
    let ry = ((yb - ya) * 0.5).max(1.0);
    let sides = s.sides.max(3) as usize;
    let mut pts = Vec::with_capacity(sides);
    for i in 0..sides {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / sides as f32;
        pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
    }
    let fill = Rgba::from_array(s.fill);
    for y in ya.floor() as i32..=yb.ceil() as i32 {
        for x in xa.floor() as i32..=xb.ceil() as i32 {
            if point_in_poly(x as f32 + 0.5, y as f32 + 0.5, &pts) && s.filled {
                put(r, x, y, fill);
            }
        }
    }
}

fn point_in_poly(px: f32, py: f32, pts: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        let intersect = ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-6) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn point_in_tri(px: f32, py: f32, t: [(f32, f32); 3]) -> bool {
    let sign = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
        (a.0 - c.0) * (b.1 - c.1) - (b.0 - c.0) * (a.1 - c.1)
    };
    let p = (px, py);
    let b1 = sign(p, t[0], t[1]) < 0.0;
    let b2 = sign(p, t[1], t[2]) < 0.0;
    let b3 = sign(p, t[2], t[0]) < 0.0;
    b1 == b2 && b2 == b3
}
