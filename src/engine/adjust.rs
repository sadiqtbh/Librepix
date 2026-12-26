// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::{hsl_to_rgb, rgb_to_hsl, Rgba};
use super::raster::Raster;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Adjustment {
    BrightnessContrast { brightness: f32, contrast: f32 },
    Levels {
        in_black: f32,
        in_white: f32,
        gamma: f32,
        out_black: f32,
        out_white: f32,
    },
    Curves {
        points: Vec<(f32, f32)>,
        #[serde(default)]
        red: Vec<(f32, f32)>,
        #[serde(default)]
        green: Vec<(f32, f32)>,
        #[serde(default)]
        blue: Vec<(f32, f32)>,
    },
    HueSaturation {
        hue: f32,
        saturation: f32,
        lightness: f32,
        #[serde(default)]
        colorize: bool,
    },
    ColorBalance {
        cyan_red: f32,
        magenta_green: f32,
        yellow_blue: f32,
        #[serde(default)]
        shadow_cyan_red: f32,
        #[serde(default)]
        highlight_cyan_red: f32,
    },
    Vibrance { amount: f32 },
    Exposure { exposure: f32, offset: f32, gamma: f32 },
    BlackWhite { r: f32, g: f32, b: f32 },
    Invert,
    Posterize { levels: u8 },
    Threshold { level: u8 },
    GradientMap { start: [u8; 3], end: [u8; 3] },
    ChannelMixer { rr: f32, rg: f32, rb: f32, gr: f32, gg: f32, gb: f32, br: f32, bg: f32, bb: f32 },
    PhotoFilter { color: [u8; 3], density: f32 },
    Desaturate,
}

impl Adjustment {
    pub fn default_brightness() -> Self {
        Adjustment::BrightnessContrast { brightness: 0.0, contrast: 0.0 }
    }
    pub fn default_levels() -> Self {
        Adjustment::Levels {
            in_black: 0.0,
            in_white: 255.0,
            gamma: 1.0,
            out_black: 0.0,
            out_white: 255.0,
        }
    }
    pub fn default_curves() -> Self {
        Adjustment::Curves {
            points: vec![(0.0, 0.0), (255.0, 255.0)],
            red: Vec::new(),
            green: Vec::new(),
            blue: Vec::new(),
        }
    }
    pub fn default_hue() -> Self {
        Adjustment::HueSaturation { hue: 0.0, saturation: 0.0, lightness: 0.0, colorize: false }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Adjustment::BrightnessContrast { .. } => "Brightness/Contrast",
            Adjustment::Levels { .. } => "Levels",
            Adjustment::Curves { .. } => "Curves",
            Adjustment::HueSaturation { .. } => "Hue/Saturation",
            Adjustment::ColorBalance { .. } => "Color Balance",
            Adjustment::Vibrance { .. } => "Vibrance",
            Adjustment::Exposure { .. } => "Exposure",
            Adjustment::BlackWhite { .. } => "Black & White",
            Adjustment::Invert => "Invert",
            Adjustment::Posterize { .. } => "Posterize",
            Adjustment::Threshold { .. } => "Threshold",
            Adjustment::GradientMap { .. } => "Gradient Map",
            Adjustment::ChannelMixer { .. } => "Channel Mixer",
            Adjustment::PhotoFilter { .. } => "Photo Filter",
            Adjustment::Desaturate => "Desaturate",
        }
    }
}

pub fn eval_curve(points: &[(f32, f32)], x: f32) -> f32 {
    curve_eval(points, x)
}

fn curve_eval(points: &[(f32, f32)], x: f32) -> f32 {
    if points.is_empty() {
        return x;
    }
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    if x <= pts[0].0 {
        return pts[0].1;
    }
    if x >= pts[pts.len() - 1].0 {
        return pts[pts.len() - 1].1;
    }
    for w in pts.windows(2) {
        if x >= w[0].0 && x <= w[1].0 {
            let t = if (w[1].0 - w[0].0).abs() < 1e-5 {
                0.0
            } else {
                (x - w[0].0) / (w[1].0 - w[0].0)
            };
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    x
}

pub fn apply_pixel(adj: &Adjustment, px: Rgba) -> Rgba {
    if px.a == 0 {
        return px;
    }
    let mut r = px.r as f32;
    let mut g = px.g as f32;
    let mut b = px.b as f32;
    match adj {
        Adjustment::BrightnessContrast { brightness, contrast } => {
            let c = (contrast + 100.0) / 100.0;
            let factor = c * c;
            r = ((r / 255.0 - 0.5) * factor + 0.5) * 255.0 + brightness;
            g = ((g / 255.0 - 0.5) * factor + 0.5) * 255.0 + brightness;
            b = ((b / 255.0 - 0.5) * factor + 0.5) * 255.0 + brightness;
        }
        Adjustment::Levels { in_black, in_white, gamma, out_black, out_white } => {
            let map = |v: f32| {
                let t = ((v - in_black) / (in_white - in_black).max(1.0)).clamp(0.0, 1.0);
                let t = t.powf(1.0 / gamma.max(0.01));
                out_black + t * (out_white - out_black)
            };
            r = map(r);
            g = map(g);
            b = map(b);
        }
        Adjustment::Curves { points, red, green, blue } => {
            r = curve_eval(points, r);
            g = curve_eval(points, g);
            b = curve_eval(points, b);
            if !red.is_empty() {
                r = curve_eval(red, r);
            }
            if !green.is_empty() {
                g = curve_eval(green, g);
            }
            if !blue.is_empty() {
                b = curve_eval(blue, b);
            }
        }
        Adjustment::HueSaturation { hue, saturation, lightness, colorize } => {
            let (h, s, l) = rgb_to_hsl(r / 255.0, g / 255.0, b / 255.0);
            let nh = if *colorize { (hue / 360.0).rem_euclid(1.0) } else { (h + hue / 360.0).rem_euclid(1.0) };
            let ns = if *colorize { (saturation / 100.0).clamp(0.0, 1.0) } else { (s + saturation / 100.0).clamp(0.0, 1.0) };
            let nl = (l + lightness / 100.0).clamp(0.0, 1.0);
            let (nr, ng, nb) = hsl_to_rgb(nh, ns, nl);
            r = nr * 255.0;
            g = ng * 255.0;
            b = nb * 255.0;
        }
        Adjustment::ColorBalance {
            cyan_red,
            magenta_green,
            yellow_blue,
            shadow_cyan_red,
            highlight_cyan_red,
        } => {
            let luma = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
            let shadow = (1.0 - luma).clamp(0.0, 1.0);
            let highlight = luma.clamp(0.0, 1.0);
            r += cyan_red + shadow_cyan_red * shadow + highlight_cyan_red * highlight;
            g += magenta_green;
            b += yellow_blue;
        }
        Adjustment::Vibrance { amount } => {
            let max = r.max(g).max(b);
            let avg = (r + g + b) / 3.0;
            let sat = (max - avg) / 255.0;
            let boost = (amount / 100.0) * (1.0 - sat);
            r += (r - avg) * boost;
            g += (g - avg) * boost;
            b += (b - avg) * boost;
        }
        Adjustment::Exposure { exposure, offset, gamma } => {
            let map = |v: f32| {
                let mut x = v / 255.0;
                x = x * 2f32.powf(*exposure) + offset;
                x = x.max(0.0).powf(1.0 / gamma.max(0.01));
                x * 255.0
            };
            r = map(r);
            g = map(g);
            b = map(b);
        }
        Adjustment::BlackWhite { r: wr, g: wg, b: wb } => {
            let sum = (wr + wg + wb).max(0.001);
            let y = (r * wr + g * wg + b * wb) / sum;
            r = y;
            g = y;
            b = y;
        }
        Adjustment::Invert => {
            r = 255.0 - r;
            g = 255.0 - g;
            b = 255.0 - b;
        }
        Adjustment::Posterize { levels } => {
            let n = (*levels).max(2) as f32;
            let q = |v: f32| (v / 255.0 * (n - 1.0)).round() / (n - 1.0) * 255.0;
            r = q(r);
            g = q(g);
            b = q(b);
        }
        Adjustment::Threshold { level } => {
            let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let v = if y >= *level as f32 { 255.0 } else { 0.0 };
            r = v;
            g = v;
            b = v;
        }
        Adjustment::GradientMap { start, end } => {
            let t = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
            r = start[0] as f32 + (end[0] as f32 - start[0] as f32) * t;
            g = start[1] as f32 + (end[1] as f32 - start[1] as f32) * t;
            b = start[2] as f32 + (end[2] as f32 - start[2] as f32) * t;
        }
        Adjustment::ChannelMixer { rr, rg, rb, gr, gg, gb, br, bg, bb } => {
            let nr = r * rr + g * rg + b * rb;
            let ng = r * gr + g * gg + b * gb;
            let nb = r * br + g * bg + b * bb;
            r = nr;
            g = ng;
            b = nb;
        }
        Adjustment::PhotoFilter { color, density } => {
            let d = (density / 100.0).clamp(0.0, 1.0);
            r = r * (1.0 - d) + (r * color[0] as f32 / 255.0) * d;
            g = g * (1.0 - d) + (g * color[1] as f32 / 255.0) * d;
            b = b * (1.0 - d) + (b * color[2] as f32 / 255.0) * d;
        }
        Adjustment::Desaturate => {
            let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            r = y;
            g = y;
            b = y;
        }
    }
    Rgba::new(
        r.round().clamp(0.0, 255.0) as u8,
        g.round().clamp(0.0, 255.0) as u8,
        b.round().clamp(0.0, 255.0) as u8,
        px.a,
    )
}

pub fn apply_raster(adj: &Adjustment, raster: &mut Raster, mask: Option<&[u8]>) {
    for y in 0..raster.height {
        for x in 0..raster.width {
            let i = raster.index(x, y);
            let px = Rgba::from_array([
                raster.pixels[i],
                raster.pixels[i + 1],
                raster.pixels[i + 2],
                raster.pixels[i + 3],
            ]);
            let mut out = apply_pixel(adj, px);
            if let Some(m) = mask {
                let cov = m[(y * raster.width + x) as usize] as f32 / 255.0;
                out = Rgba::new(
                    (px.r as f32 + (out.r as f32 - px.r as f32) * cov).round() as u8,
                    (px.g as f32 + (out.g as f32 - px.g as f32) * cov).round() as u8,
                    (px.b as f32 + (out.b as f32 - px.b as f32) * cov).round() as u8,
                    px.a,
                );
            }
            raster.pixels[i..i + 4].copy_from_slice(&out.to_array());
        }
    }
}
