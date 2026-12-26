// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::Rgba;
use super::raster::Raster;

#[derive(Clone, Debug)]
pub struct Selection {
    pub width: u32,
    pub height: u32,
    pub mask: Vec<u8>,
}

impl Selection {
    pub fn empty(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            mask: vec![0; (width * height) as usize],
        }
    }

    pub fn all(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            mask: vec![255; (width * height) as usize],
        }
    }

    pub fn is_empty(&self) -> bool {
        self.mask.iter().all(|&v| v == 0)
    }

    pub fn coverage(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return 0;
        }
        self.mask[(y as u32 * self.width + x as u32) as usize]
    }

    pub fn set(&mut self, x: i32, y: i32, v: u8) {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return;
        }
        self.mask[(y as u32 * self.width + x as u32) as usize] = v;
    }

    pub fn invert(&mut self) {
        for v in &mut self.mask {
            *v = 255 - *v;
        }
    }

    pub fn clear(&mut self) {
        self.mask.fill(0);
    }

    pub fn bounds(&self) -> Option<(i32, i32, i32, i32)> {
        let mut min_x = self.width as i32;
        let mut min_y = self.height as i32;
        let mut max_x = -1;
        let mut max_y = -1;
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                if self.coverage(x, y) > 0 {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if max_x < 0 {
            None
        } else {
            Some((min_x, min_y, max_x, max_y))
        }
    }

    pub fn rect(width: u32, height: u32, x0: i32, y0: i32, x1: i32, y1: i32) -> Self {
        let mut s = Self::empty(width, height);
        let (xa, xb) = (x0.min(x1), x0.max(x1));
        let (ya, yb) = (y0.min(y1), y0.max(y1));
        for y in ya..=yb {
            for x in xa..=xb {
                s.set(x, y, 255);
            }
        }
        s
    }

    pub fn ellipse(width: u32, height: u32, x0: i32, y0: i32, x1: i32, y1: i32) -> Self {
        let mut s = Self::empty(width, height);
        let (xa, xb) = (x0.min(x1) as f32, x0.max(x1) as f32);
        let (ya, yb) = (y0.min(y1) as f32, y0.max(y1) as f32);
        let cx = (xa + xb) * 0.5;
        let cy = (ya + yb) * 0.5;
        let rx = ((xb - xa) * 0.5).max(0.5);
        let ry = ((yb - ya) * 0.5).max(0.5);
        for y in ya.floor() as i32..=yb.ceil() as i32 {
            for x in xa.floor() as i32..=xb.ceil() as i32 {
                let nx = (x as f32 + 0.5 - cx) / rx;
                let ny = (y as f32 + 0.5 - cy) / ry;
                if nx * nx + ny * ny <= 1.0 {
                    s.set(x, y, 255);
                }
            }
        }
        s
    }

    pub fn polygon(width: u32, height: u32, points: &[(i32, i32)]) -> Self {
        let mut s = Self::empty(width, height);
        if points.len() < 3 {
            return s;
        }
        let min_y = points.iter().map(|p| p.1).min().unwrap().max(0);
        let max_y = points.iter().map(|p| p.1).max().unwrap().min(height as i32 - 1);
        for y in min_y..=max_y {
            let mut nodes = Vec::new();
            let mut j = points.len() - 1;
            for i in 0..points.len() {
                let (xi, yi) = points[i];
                let (xj, yj) = points[j];
                if (yi < y && yj >= y) || (yj < y && yi >= y) {
                    let x = xi as f32
                        + (y - yi) as f32 / (yj - yi) as f32 * (xj - xi) as f32;
                    nodes.push(x);
                }
                j = i;
            }
            nodes.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut k = 0;
            while k + 1 < nodes.len() {
                let x_start = nodes[k].ceil() as i32;
                let x_end = nodes[k + 1].floor() as i32;
                for x in x_start..=x_end {
                    s.set(x, y, 255);
                }
                k += 2;
            }
        }
        s
    }

    pub fn magic_wand(image: &Raster, x: i32, y: i32, tolerance: f32, contiguous: bool) -> Self {
        let mut s = Self::empty(image.width, image.height);
        if !image.in_bounds(x, y) {
            return s;
        }
        let target = image.get(x, y);
        if !contiguous {
            for yy in 0..image.height as i32 {
                for xx in 0..image.width as i32 {
                    if image.get(xx, yy).distance(target) <= tolerance {
                        s.set(xx, yy, 255);
                    }
                }
            }
            return s;
        }
        let mut stack = vec![(x, y)];
        let mut seen = vec![false; (image.width * image.height) as usize];
        while let Some((cx, cy)) = stack.pop() {
            if !image.in_bounds(cx, cy) {
                continue;
            }
            let idx = (cy as u32 * image.width + cx as u32) as usize;
            if seen[idx] {
                continue;
            }
            seen[idx] = true;
            if image.get(cx, cy).distance(target) > tolerance {
                continue;
            }
            s.set(cx, cy, 255);
            stack.push((cx + 1, cy));
            stack.push((cx - 1, cy));
            stack.push((cx, cy + 1));
            stack.push((cx, cy - 1));
        }
        s
    }

    pub fn feather(&mut self, radius: u32) {
        if radius == 0 {
            return;
        }
        let r = radius as i32;
        let mut out = self.mask.clone();
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let mut sum = 0u32;
                let mut count = 0u32;
                for oy in -r..=r {
                    for ox in -r..=r {
                        let nx = x + ox;
                        let ny = y + oy;
                        if nx >= 0 && ny >= 0 && (nx as u32) < self.width && (ny as u32) < self.height
                        {
                            sum += self.coverage(nx, ny) as u32;
                            count += 1;
                        }
                    }
                }
                out[(y as u32 * self.width + x as u32) as usize] = (sum / count.max(1)) as u8;
            }
        }
        self.mask = out;
    }

    pub fn expand(&mut self, radius: u32) {
        self.morph(radius, true);
    }

    pub fn contract(&mut self, radius: u32) {
        self.morph(radius, false);
    }

    fn morph(&mut self, radius: u32, dilate: bool) {
        if radius == 0 {
            return;
        }
        let r = radius as i32;
        let mut out = vec![0u8; self.mask.len()];
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let mut best = if dilate { 0u8 } else { 255u8 };
                for oy in -r..=r {
                    for ox in -r..=r {
                        if ox * ox + oy * oy > r * r {
                            continue;
                        }
                        let v = self.coverage(x + ox, y + oy);
                        if dilate {
                            best = best.max(v);
                        } else {
                            best = best.min(v);
                        }
                    }
                }
                out[(y as u32 * self.width + x as u32) as usize] = best;
            }
        }
        self.mask = out;
    }

    pub fn combine_replace(&mut self, other: &Selection) {
        self.mask.copy_from_slice(&other.mask);
    }

    pub fn combine_add(&mut self, other: &Selection) {
        for (a, b) in self.mask.iter_mut().zip(other.mask.iter()) {
            *a = (*a).max(*b);
        }
    }

    pub fn combine_subtract(&mut self, other: &Selection) {
        for (a, b) in self.mask.iter_mut().zip(other.mask.iter()) {
            *a = a.saturating_sub(*b);
        }
    }

    pub fn combine_intersect(&mut self, other: &Selection) {
        for (a, b) in self.mask.iter_mut().zip(other.mask.iter()) {
            *a = (*a).min(*b);
        }
    }
}

pub fn apply_selection_alpha(px: Rgba, coverage: u8) -> Rgba {
    if coverage == 255 {
        px
    } else if coverage == 0 {
        Rgba::TRANSPARENT
    } else {
        Rgba::new(px.r, px.g, px.b, ((px.a as u16 * coverage as u16) / 255) as u8)
    }
}
