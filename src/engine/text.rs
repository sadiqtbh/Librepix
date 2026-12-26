// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::Rgba;
use super::raster::Raster;
use crate::error::{LpError, LpResult};
use fontdue::{Font, FontSettings};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

static FONT_REG: OnceLock<Font> = OnceLock::new();
static FONT_BOLD: OnceLock<Font> = OnceLock::new();

fn font(bold: bool) -> &'static Font {
    if bold {
        FONT_BOLD.get_or_init(|| {
            Font::from_bytes(
                include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf") as &[u8],
                FontSettings::default(),
            )
            .expect("bundled bold font")
        })
    } else {
        FONT_REG.get_or_init(|| {
            Font::from_bytes(
                include_bytes!("../../assets/fonts/DejaVuSans.ttf") as &[u8],
                FontSettings::default(),
            )
            .expect("bundled font")
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TextLayer {
    pub content: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub color: [u8; 4],
    pub bold: bool,
    pub align: TextAlign,
    #[serde(default)]
    pub tracking: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl Default for TextLayer {
    fn default() -> Self {
        Self {
            content: "LibrePix".into(),
            x: 24.0,
            y: 48.0,
            size: 36.0,
            color: [20, 24, 32, 255],
            bold: false,
            align: TextAlign::Left,
            tracking: 0.0,
        }
    }
}

impl TextLayer {
    pub fn rasterize(&self, width: u32, height: u32) -> LpResult<Raster> {
        let mut raster = Raster::new(width, height)?;
        let font = font(self.bold);
        let color = Rgba::from_array(self.color);
        let mut cursor_y = self.y;
        for line in self.content.split('\n') {
            let mut glyphs = Vec::new();
            let mut line_w = 0.0;
            for ch in line.chars() {
                let (metrics, bitmap) = font.rasterize(ch, self.size);
                line_w += metrics.advance_width + self.tracking;
                glyphs.push((metrics, bitmap));
            }
            let mut cursor_x = match self.align {
                TextAlign::Left => self.x,
                TextAlign::Center => self.x - line_w * 0.5,
                TextAlign::Right => self.x - line_w,
            };
            for (metrics, bitmap) in glyphs {
                let gx = cursor_x + metrics.xmin as f32;
                let gy = cursor_y - metrics.height as f32 - metrics.ymin as f32;
                for row in 0..metrics.height {
                    for col in 0..metrics.width {
                        let cov = bitmap[row * metrics.width + col];
                        if cov == 0 {
                            continue;
                        }
                        let x = (gx + col as f32).round() as i32;
                        let y = (gy + row as f32).round() as i32;
                        if !raster.in_bounds(x, y) {
                            continue;
                        }
                        let dst = raster.get(x, y);
                        let a = (cov as f32 / 255.0) * (color.a as f32 / 255.0);
                        let out_a = a + (dst.a as f32 / 255.0) * (1.0 - a);
                        if out_a <= 0.0 {
                            continue;
                        }
                        let blend = |s: u8, d: u8| {
                            ((s as f32 * a + d as f32 * (dst.a as f32 / 255.0) * (1.0 - a)) / out_a)
                                .round() as u8
                        };
                        raster.set(
                            x,
                            y,
                            Rgba::new(
                                blend(color.r, dst.r),
                                blend(color.g, dst.g),
                                blend(color.b, dst.b),
                                (out_a * 255.0).round() as u8,
                            ),
                        );
                    }
                }
                cursor_x += metrics.advance_width + self.tracking;
            }
            cursor_y += self.size * 1.25;
        }
        if self.content.is_empty() {
            return Err(LpError::Message("Type a caption before placing text.".into()));
        }
        Ok(raster)
    }
}
