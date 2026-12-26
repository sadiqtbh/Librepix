// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::Rgba;
use super::raster::Raster;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Filter {
    GaussianBlur { radius: f32 },
    BoxBlur { radius: u32 },
    MotionBlur { radius: u32, angle: f32 },
    Sharpen { amount: f32 },
    UnsharpMask { radius: f32, amount: f32, threshold: f32 },
    Median { radius: u32 },
    Pixelate { size: u32 },
    Emboss,
    FindEdges,
    AddNoise { amount: f32, seed: u32 },
    Vignette { strength: f32 },
    Twirl { angle: f32 },
    Wave { amplitude: f32, wavelength: f32 },
    RadialBlur { amount: f32 },
    HighPass { radius: f32 },
    ReduceNoise { radius: u32 },
}

impl Filter {
    pub fn label(&self) -> &'static str {
        match self {
            Filter::GaussianBlur { .. } => "Gaussian Blur",
            Filter::BoxBlur { .. } => "Box Blur",
            Filter::MotionBlur { .. } => "Motion Blur",
            Filter::Sharpen { .. } => "Sharpen",
            Filter::UnsharpMask { .. } => "Unsharp Mask",
            Filter::Median { .. } => "Median",
            Filter::Pixelate { .. } => "Pixelate",
            Filter::Emboss => "Emboss",
            Filter::FindEdges => "Find Edges",
            Filter::AddNoise { .. } => "Add Noise",
            Filter::Vignette { .. } => "Vignette",
            Filter::Twirl { .. } => "Twirl",
            Filter::Wave { .. } => "Wave",
            Filter::RadialBlur { .. } => "Radial Blur",
            Filter::HighPass { .. } => "High Pass",
            Filter::ReduceNoise { .. } => "Reduce Noise",
        }
    }
}

fn gaussian_kernel(radius: f32) -> Vec<f32> {
    let r = radius.max(0.1);
    let sigma = r / 2.0;
    let n = (r.ceil() as i32).max(1);
    let mut k = Vec::new();
    let mut sum = 0.0;
    for i in -n..=n {
        let v = (-((i * i) as f32) / (2.0 * sigma * sigma)).exp();
        k.push(v);
        sum += v;
    }
    for v in &mut k {
        *v /= sum;
    }
    k
}

fn convolve_separable(src: &Raster, kernel: &[f32]) -> Raster {
    let n = (kernel.len() / 2) as i32;
    let mut tmp = src.clone();
    for y in 0..src.height as i32 {
        for x in 0..src.width as i32 {
            let mut acc = [0.0f32; 4];
            for (ki, w) in kernel.iter().enumerate() {
                let px = src.get(x + ki as i32 - n, y).to_f32();
                for c in 0..4 {
                    acc[c] += px[c] * w;
                }
            }
            tmp.set(x, y, Rgba::from_f32(acc));
        }
    }
    let mut out = tmp.clone();
    for y in 0..src.height as i32 {
        for x in 0..src.width as i32 {
            let mut acc = [0.0f32; 4];
            for (ki, w) in kernel.iter().enumerate() {
                let px = tmp.get(x, y + ki as i32 - n).to_f32();
                for c in 0..4 {
                    acc[c] += px[c] * w;
                }
            }
            out.set(x, y, Rgba::from_f32(acc));
        }
    }
    out
}

fn box_blur(src: &Raster, radius: u32) -> Raster {
    let r = radius.max(1) as i32;
    let mut tmp = src.clone();
    for y in 0..src.height as i32 {
        for x in 0..src.width as i32 {
            let mut acc = [0.0f32; 4];
            let mut count = 0.0;
            for ox in -r..=r {
                let px = src.get(x + ox, y).to_f32();
                for c in 0..4 {
                    acc[c] += px[c];
                }
                count += 1.0;
            }
            for c in 0..4 {
                acc[c] /= count;
            }
            tmp.set(x, y, Rgba::from_f32(acc));
        }
    }
    let mut out = tmp.clone();
    for y in 0..src.height as i32 {
        for x in 0..src.width as i32 {
            let mut acc = [0.0f32; 4];
            let mut count = 0.0;
            for oy in -r..=r {
                let px = tmp.get(x, y + oy).to_f32();
                for c in 0..4 {
                    acc[c] += px[c];
                }
                count += 1.0;
            }
            for c in 0..4 {
                acc[c] /= count;
            }
            out.set(x, y, Rgba::from_f32(acc));
        }
    }
    out
}

fn xorshift(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

pub fn apply_filter(src: &Raster, filter: &Filter) -> Raster {
    match filter {
        Filter::GaussianBlur { radius } => convolve_separable(src, &gaussian_kernel(*radius)),
        Filter::BoxBlur { radius } => box_blur(src, *radius),
        Filter::MotionBlur { radius, angle } => {
            let r = (*radius).max(1) as i32;
            let rad = angle.to_radians();
            let dx = rad.cos();
            let dy = rad.sin();
            let mut out = src.clone();
            for y in 0..src.height as i32 {
                for x in 0..src.width as i32 {
                    let mut acc = [0.0f32; 4];
                    let mut count = 0.0;
                    for i in -r..=r {
                        let px = src
                            .sample_bilinear(x as f32 + dx * i as f32, y as f32 + dy * i as f32)
                            .to_f32();
                        for c in 0..4 {
                            acc[c] += px[c];
                        }
                        count += 1.0;
                    }
                    for c in 0..4 {
                        acc[c] /= count;
                    }
                    out.set(x, y, Rgba::from_f32(acc));
                }
            }
            out
        }
        Filter::Sharpen { amount } => {
            let blur = convolve_separable(src, &gaussian_kernel(1.2));
            let mut out = src.clone();
            for i in (0..src.pixels.len()).step_by(4) {
                for c in 0..3 {
                    let s = src.pixels[i + c] as f32;
                    let b = blur.pixels[i + c] as f32;
                    out.pixels[i + c] = (s + (s - b) * amount).round().clamp(0.0, 255.0) as u8;
                }
            }
            out
        }
        Filter::UnsharpMask { radius, amount, threshold } => {
            let blur = convolve_separable(src, &gaussian_kernel(*radius));
            let mut out = src.clone();
            for i in (0..src.pixels.len()).step_by(4) {
                for c in 0..3 {
                    let s = src.pixels[i + c] as f32;
                    let b = blur.pixels[i + c] as f32;
                    let diff = s - b;
                    if diff.abs() >= *threshold {
                        out.pixels[i + c] = (s + diff * amount).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
            out
        }
        Filter::Median { radius } => {
            let r = (*radius).max(1) as i32;
            let mut out = src.clone();
            for y in 0..src.height as i32 {
                for x in 0..src.width as i32 {
                    let mut rs = Vec::new();
                    let mut gs = Vec::new();
                    let mut bs = Vec::new();
                    let mut als = Vec::new();
                    for oy in -r..=r {
                        for ox in -r..=r {
                            let p = src.get(x + ox, y + oy);
                            rs.push(p.r);
                            gs.push(p.g);
                            bs.push(p.b);
                            als.push(p.a);
                        }
                    }
                    rs.sort_unstable();
                    gs.sort_unstable();
                    bs.sort_unstable();
                    als.sort_unstable();
                    let m = rs.len() / 2;
                    out.set(x, y, Rgba::new(rs[m], gs[m], bs[m], als[m]));
                }
            }
            out
        }
        Filter::Pixelate { size } => {
            let s = (*size).max(1);
            let mut out = src.clone();
            let mut y = 0;
            while y < src.height {
                let mut x = 0;
                while x < src.width {
                    let mut acc = [0u32; 4];
                    let mut count = 0u32;
                    for yy in y..(y + s).min(src.height) {
                        for xx in x..(x + s).min(src.width) {
                            let p = src.get_array(xx, yy);
                            for c in 0..4 {
                                acc[c] += p[c] as u32;
                            }
                            count += 1;
                        }
                    }
                    let avg = [
                        (acc[0] / count) as u8,
                        (acc[1] / count) as u8,
                        (acc[2] / count) as u8,
                        (acc[3] / count) as u8,
                    ];
                    for yy in y..(y + s).min(src.height) {
                        for xx in x..(x + s).min(src.width) {
                            out.set_array(xx, yy, avg);
                        }
                    }
                    x += s;
                }
                y += s;
            }
            out
        }
        Filter::Emboss => {
            let mut out = src.clone();
            for y in 0..src.height as i32 {
                for x in 0..src.width as i32 {
                    let a = src.get(x - 1, y - 1);
                    let b = src.get(x + 1, y + 1);
                    let r = (b.r as i16 - a.r as i16 + 128).clamp(0, 255) as u8;
                    let g = (b.g as i16 - a.g as i16 + 128).clamp(0, 255) as u8;
                    let bl = (b.b as i16 - a.b as i16 + 128).clamp(0, 255) as u8;
                    out.set(x, y, Rgba::new(r, g, bl, src.get(x, y).a));
                }
            }
            out
        }
        Filter::FindEdges => {
            let mut out = src.clone();
            for y in 0..src.height as i32 {
                for x in 0..src.width as i32 {
                    let gx = src.get(x + 1, y).luminance() - src.get(x - 1, y).luminance();
                    let gy = src.get(x, y + 1).luminance() - src.get(x, y - 1).luminance();
                    let m = (gx * gx + gy * gy).sqrt().clamp(0.0, 255.0) as u8;
                    out.set(x, y, Rgba::new(m, m, m, src.get(x, y).a));
                }
            }
            out
        }
        Filter::AddNoise { amount, seed } => {
            let mut out = src.clone();
            let mut state = (*seed).max(1);
            let amp = amount.clamp(0.0, 100.0) * 2.55;
            for px in out.pixels.chunks_exact_mut(4) {
                if px[3] == 0 {
                    continue;
                }
                for c in 0..3 {
                    let n = (xorshift(&mut state) % 256) as f32 - 128.0;
                    px[c] = (px[c] as f32 + n * amp / 128.0).round().clamp(0.0, 255.0) as u8;
                }
            }
            out
        }
        Filter::Vignette { strength } => {
            let mut out = src.clone();
            let cx = src.width as f32 * 0.5;
            let cy = src.height as f32 * 0.5;
            let maxd = (cx * cx + cy * cy).sqrt();
            let s = strength.clamp(0.0, 1.0);
            for y in 0..src.height {
                for x in 0..src.width {
                    let dx = x as f32 + 0.5 - cx;
                    let dy = y as f32 + 0.5 - cy;
                    let t = ((dx * dx + dy * dy).sqrt() / maxd).clamp(0.0, 1.0);
                    let f = 1.0 - s * t * t;
                    let mut p = src.get_array(x, y);
                    p[0] = (p[0] as f32 * f).round() as u8;
                    p[1] = (p[1] as f32 * f).round() as u8;
                    p[2] = (p[2] as f32 * f).round() as u8;
                    out.set_array(x, y, p);
                }
            }
            out
        }
        Filter::Twirl { angle } => {
            let mut out = Raster::new(src.width, src.height).unwrap();
            let cx = src.width as f32 * 0.5;
            let cy = src.height as f32 * 0.5;
            let maxr = cx.min(cy).max(1.0);
            let ang = angle.to_radians();
            for y in 0..src.height {
                for x in 0..src.width {
                    let dx = x as f32 + 0.5 - cx;
                    let dy = y as f32 + 0.5 - cy;
                    let r = (dx * dx + dy * dy).sqrt();
                    let t = (1.0 - (r / maxr).min(1.0)) * ang;
                    let (s, c) = t.sin_cos();
                    let sx = cx + dx * c - dy * s;
                    let sy = cy + dx * s + dy * c;
                    out.set(x as i32, y as i32, src.sample_bilinear(sx - 0.5, sy - 0.5));
                }
            }
            out
        }
        Filter::Wave { amplitude, wavelength } => {
            let mut out = Raster::new(src.width, src.height).unwrap();
            let wl = wavelength.max(1.0);
            for y in 0..src.height {
                for x in 0..src.width {
                    let sx = x as f32 + (y as f32 / wl * std::f32::consts::TAU).sin() * amplitude;
                    let sy = y as f32 + (x as f32 / wl * std::f32::consts::TAU).cos() * amplitude;
                    out.set(x as i32, y as i32, src.sample_bilinear(sx, sy));
                }
            }
            out
        }
        Filter::RadialBlur { amount } => {
            let mut out = Raster::new(src.width, src.height).unwrap();
            let cx = src.width as f32 * 0.5;
            let cy = src.height as f32 * 0.5;
            let steps = ((*amount).abs() * 8.0).clamp(2.0, 24.0) as i32;
            let spin = amount.to_radians() * 0.15;
            for y in 0..src.height {
                for x in 0..src.width {
                    let dx = x as f32 + 0.5 - cx;
                    let dy = y as f32 + 0.5 - cy;
                    let mut acc = [0.0f32; 4];
                    for i in 0..steps {
                        let t = (i as f32 / steps as f32 - 0.5) * spin;
                        let (s, c) = t.sin_cos();
                        let sx = cx + dx * c - dy * s;
                        let sy = cy + dx * s + dy * c;
                        let px = src.sample_bilinear(sx - 0.5, sy - 0.5).to_f32();
                        for ch in 0..4 {
                            acc[ch] += px[ch];
                        }
                    }
                    for ch in 0..4 {
                        acc[ch] /= steps as f32;
                    }
                    out.set(x as i32, y as i32, Rgba::from_f32(acc));
                }
            }
            out
        }
        Filter::HighPass { radius } => {
            let blur = convolve_separable(src, &gaussian_kernel(*radius));
            let mut out = src.clone();
            for i in (0..src.pixels.len()).step_by(4) {
                for c in 0..3 {
                    let v = src.pixels[i + c] as f32 - blur.pixels[i + c] as f32 + 128.0;
                    out.pixels[i + c] = v.round().clamp(0.0, 255.0) as u8;
                }
            }
            out
        }
        Filter::ReduceNoise { radius } => apply_filter(src, &Filter::Median { radius: (*radius).max(1) }),
    }
}

pub fn apply_filter_masked(src: &Raster, filter: &Filter, mask: Option<&[u8]>) -> Raster {
    let filtered = apply_filter(src, filter);
    let Some(mask) = mask else {
        return filtered;
    };
    let mut out = src.clone();
    for y in 0..src.height {
        for x in 0..src.width {
            let cov = mask[(y * src.width + x) as usize] as f32 / 255.0;
            if cov <= 0.0 {
                continue;
            }
            let a = src.get_array(x, y);
            let b = filtered.get_array(x, y);
            let mut p = [0u8; 4];
            for c in 0..4 {
                p[c] = (a[c] as f32 + (b[c] as f32 - a[c] as f32) * cov).round() as u8;
            }
            out.set_array(x, y, p);
        }
    }
    out
}
