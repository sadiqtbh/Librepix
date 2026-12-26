// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::Rgba;
use crate::error::{LpError, LpResult};

pub const MAX_CANVAS: u32 = 16384;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Raster {
    pub fn new(width: u32, height: u32) -> LpResult<Self> {
        Self::validate(width, height)?;
        let len = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4))
            .ok_or(LpError::InvalidCanvas { width, height })?;
        Ok(Self {
            width,
            height,
            pixels: vec![0; len],
        })
    }

    pub fn filled(width: u32, height: u32, color: Rgba) -> LpResult<Self> {
        let mut r = Self::new(width, height)?;
        r.fill(color);
        Ok(r)
    }

    pub fn from_rgba(width: u32, height: u32, pixels: Vec<u8>) -> LpResult<Self> {
        Self::validate(width, height)?;
        let expected = width as usize * height as usize * 4;
        if pixels.len() != expected {
            return Err(LpError::Corrupt(format!(
                "pixel buffer length {} does not match {width}×{height}",
                pixels.len()
            )));
        }
        Ok(Self { width, height, pixels })
    }

    pub fn validate(width: u32, height: u32) -> LpResult<()> {
        if width == 0 || height == 0 || width > MAX_CANVAS || height > MAX_CANVAS {
            Err(LpError::InvalidCanvas { width, height })
        } else {
            Ok(())
        }
    }

    pub fn fill(&mut self, color: Rgba) {
        for px in self.pixels.chunks_exact_mut(4) {
            px.copy_from_slice(&color.to_array());
        }
    }

    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.width && (y as u32) < self.height
    }

    #[inline]
    pub fn index(&self, x: u32, y: u32) -> usize {
        ((y * self.width + x) * 4) as usize
    }

    pub fn get(&self, x: i32, y: i32) -> Rgba {
        if !self.in_bounds(x, y) {
            return Rgba::TRANSPARENT;
        }
        let i = self.index(x as u32, y as u32);
        Rgba::from_array([
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ])
    }

    pub fn get_array(&self, x: u32, y: u32) -> [u8; 4] {
        let i = self.index(x, y);
        [
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ]
    }

    pub fn set(&mut self, x: i32, y: i32, color: Rgba) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.index(x as u32, y as u32);
        self.pixels[i..i + 4].copy_from_slice(&color.to_array());
    }

    pub fn set_array(&mut self, x: u32, y: u32, px: [u8; 4]) {
        let i = self.index(x, y);
        self.pixels[i..i + 4].copy_from_slice(&px);
    }

    pub fn sample_bilinear(&self, x: f32, y: f32) -> Rgba {
        if self.width == 0 || self.height == 0 {
            return Rgba::TRANSPARENT;
        }
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let tx = x - x0 as f32;
        let ty = y - y0 as f32;
        let c00 = self.get(x0, y0).to_f32();
        let c10 = self.get(x0 + 1, y0).to_f32();
        let c01 = self.get(x0, y0 + 1).to_f32();
        let c11 = self.get(x0 + 1, y0 + 1).to_f32();
        let mut out = [0.0; 4];
        for i in 0..4 {
            let a = c00[i] + (c10[i] - c00[i]) * tx;
            let b = c01[i] + (c11[i] - c01[i]) * tx;
            out[i] = a + (b - a) * ty;
        }
        Rgba::from_f32(out)
    }

    pub fn blit(&mut self, src: &Raster, dx: i32, dy: i32) {
        for y in 0..src.height as i32 {
            for x in 0..src.width as i32 {
                let px = src.get(x, y);
                if px.a == 0 {
                    continue;
                }
                let tx = x + dx;
                let ty = y + dy;
                if self.in_bounds(tx, ty) {
                    self.set(tx, ty, px);
                }
            }
        }
    }

    pub fn crop(&self, x: i32, y: i32, w: u32, h: u32) -> LpResult<Raster> {
        let mut out = Raster::new(w, h)?;
        for yy in 0..h as i32 {
            for xx in 0..w as i32 {
                out.set(xx, yy, self.get(x + xx, y + yy));
            }
        }
        Ok(out)
    }

    pub fn resized(&self, w: u32, h: u32) -> LpResult<Raster> {
        let mut out = Raster::new(w, h)?;
        if self.width == 0 || self.height == 0 {
            return Ok(out);
        }
        let sx = self.width as f32 / w as f32;
        let sy = self.height as f32 / h as f32;
        for y in 0..h {
            for x in 0..w {
                let src_x = (x as f32 + 0.5) * sx - 0.5;
                let src_y = (y as f32 + 0.5) * sy - 0.5;
                out.set(x as i32, y as i32, self.sample_bilinear(src_x, src_y));
            }
        }
        Ok(out)
    }

    pub fn flip_horizontal(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width / 2 {
                let a = self.get_array(x, y);
                let b = self.get_array(self.width - 1 - x, y);
                self.set_array(x, y, b);
                self.set_array(self.width - 1 - x, y, a);
            }
        }
    }

    pub fn flip_vertical(&mut self) {
        for y in 0..self.height / 2 {
            for x in 0..self.width {
                let a = self.get_array(x, y);
                let b = self.get_array(x, self.height - 1 - y);
                self.set_array(x, y, b);
                self.set_array(x, self.height - 1 - y, a);
            }
        }
    }

    pub fn rotate_90_cw(&self) -> LpResult<Raster> {
        let mut out = Raster::new(self.height, self.width)?;
        for y in 0..self.height {
            for x in 0..self.width {
                let nx = self.height - 1 - y;
                let ny = x;
                out.set_array(nx, ny, self.get_array(x, y));
            }
        }
        Ok(out)
    }

    pub fn histogram(&self) -> ([u32; 256], [u32; 256], [u32; 256], [u32; 256]) {
        let mut r = [0u32; 256];
        let mut g = [0u32; 256];
        let mut b = [0u32; 256];
        let mut l = [0u32; 256];
        for px in self.pixels.chunks_exact(4) {
            if px[3] == 0 {
                continue;
            }
            r[px[0] as usize] += 1;
            g[px[1] as usize] += 1;
            b[px[2] as usize] += 1;
            let lum = (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32)
                .round()
                .clamp(0.0, 255.0) as usize;
            l[lum] += 1;
        }
        (r, g, b, l)
    }
}
