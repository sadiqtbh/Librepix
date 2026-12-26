// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::adjust::{apply_pixel, Adjustment};
use super::blend::{composite_pixel, BlendMode};
use super::color::Rgba;
use super::layer::{Layer, LayerKind};
use super::raster::Raster;
use super::styles::render_styled;
use crate::error::LpResult;

pub fn composite_document(width: u32, height: u32, layers: &[Layer]) -> LpResult<Raster> {
    let mut canvas = Raster::filled(width, height, Rgba::TRANSPARENT)?;
    composite_layers(&mut canvas, layers)?;
    Ok(canvas)
}

fn composite_layers(canvas: &mut Raster, layers: &[Layer]) -> LpResult<()> {
    let mut below_alpha: Option<Vec<u8>> = None;
    for layer in layers {
        if !layer.visible || layer.opacity <= 0.0 {
            continue;
        }
        match &layer.kind {
            LayerKind::Group { .. } => {
                let mut group = Raster::filled(canvas.width, canvas.height, Rgba::TRANSPARENT)?;
                composite_layers(&mut group, &layer.children)?;
                blit_layer(canvas, layer, &group)?;
                below_alpha = Some(alpha_of(canvas, layer, &group));
            }
            LayerKind::Adjustment(adj) => {
                let clip = if layer.clip { below_alpha.as_deref() } else { None };
                apply_adjustment_layer(canvas, layer, adj, clip);
            }
            _ => {
                if let Some(pixels) = &layer.pixels {
                    if layer.clip {
                        if let Some(below) = below_alpha.as_deref() {
                            blit_clipped(canvas, layer, pixels, below)?;
                        } else {
                            blit_layer(canvas, layer, pixels)?;
                        }
                    } else {
                        blit_layer(canvas, layer, pixels)?;
                    }
                    below_alpha = Some(alpha_of(canvas, layer, pixels));
                }
            }
        }
    }
    Ok(())
}

fn alpha_of(canvas: &Raster, layer: &Layer, pixels: &Raster) -> Vec<u8> {
    let mut out = vec![0u8; (canvas.width * canvas.height) as usize];
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            let px = sample_layer_pixel(layer, pixels, x as i32, y as i32);
            out[(y * canvas.width + x) as usize] = px.a;
        }
    }
    out
}

fn sample_layer_pixel(layer: &Layer, pixels: &Raster, x: i32, y: i32) -> Rgba {
    let mut px = pixels.get(x - layer.offset_x, y - layer.offset_y);
    if let Some(mask) = &layer.mask {
        let m = mask.sample(x, y) as u16;
        px.a = ((px.a as u16 * m) / 255) as u8;
    }
    let fill = (layer.fill.clamp(0.0, 1.0) * 255.0).round() as u16;
    px.a = ((px.a as u16 * fill) / 255) as u8;
    px
}

fn content_raster(canvas: &Raster, layer: &Layer, pixels: &Raster) -> LpResult<Raster> {
    let mut content = Raster::new(canvas.width, canvas.height)?;
    for y in 0..canvas.height as i32 {
        for x in 0..canvas.width as i32 {
            let src = sample_layer_pixel(layer, pixels, x, y);
            content.set(x, y, src);
        }
    }
    Ok(content)
}

fn blit_layer(canvas: &mut Raster, layer: &Layer, pixels: &Raster) -> LpResult<()> {
    if layer.styles.is_empty() {
        blit_pixels(canvas, layer, pixels);
        return Ok(());
    }
    let content = content_raster(canvas, layer, pixels)?;
    let styled = render_styled(canvas.width, canvas.height, &content, &layer.styles)?;
    blend_raster(canvas, &styled, layer.blend, layer.opacity);
    Ok(())
}

fn blit_clipped(canvas: &mut Raster, layer: &Layer, pixels: &Raster, below: &[u8]) -> LpResult<()> {
    let mut content = content_raster(canvas, layer, pixels)?;
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            let i = (y * canvas.width + x) as usize;
            let mut px = content.get_array(x, y);
            let cov = below.get(i).copied().unwrap_or(0) as u16;
            px[3] = ((px[3] as u16 * cov) / 255) as u8;
            content.set_array(x, y, px);
        }
    }
    if layer.styles.is_empty() {
        blend_raster(canvas, &content, layer.blend, layer.opacity);
        Ok(())
    } else {
        let styled = render_styled(canvas.width, canvas.height, &content, &layer.styles)?;
        blend_raster(canvas, &styled, layer.blend, layer.opacity);
        Ok(())
    }
}

fn blit_pixels(canvas: &mut Raster, layer: &Layer, pixels: &Raster) {
    for y in 0..canvas.height as i32 {
        for x in 0..canvas.width as i32 {
            let src = sample_layer_pixel(layer, pixels, x, y);
            if src.a == 0 {
                continue;
            }
            let dst = canvas.get_array(x as u32, y as u32);
            let out = composite_pixel(dst, src.to_array(), layer.blend, layer.opacity);
            canvas.set_array(x as u32, y as u32, out);
        }
    }
}

fn blend_raster(canvas: &mut Raster, src: &Raster, blend: BlendMode, opacity: f32) {
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            let px = src.get_array(x, y);
            if px[3] == 0 {
                continue;
            }
            let dst = canvas.get_array(x, y);
            let out = composite_pixel(dst, px, blend, opacity);
            canvas.set_array(x, y, out);
        }
    }
}

fn apply_adjustment_layer(canvas: &mut Raster, layer: &Layer, adj: &Adjustment, clip: Option<&[u8]>) {
    for y in 0..canvas.height as i32 {
        for x in 0..canvas.width as i32 {
            let mut cov = layer.opacity * layer.fill;
            if let Some(mask) = &layer.mask {
                cov *= mask.sample(x, y) as f32 / 255.0;
            }
            if let Some(below) = clip {
                let i = (y as u32 * canvas.width + x as u32) as usize;
                if i < below.len() {
                    cov *= below[i] as f32 / 255.0;
                }
            }
            if cov <= 0.0 {
                continue;
            }
            let src = canvas.get(x, y);
            let adjusted = apply_pixel(adj, src);
            let out = Rgba::new(
                (src.r as f32 + (adjusted.r as f32 - src.r as f32) * cov).round() as u8,
                (src.g as f32 + (adjusted.g as f32 - src.g as f32) * cov).round() as u8,
                (src.b as f32 + (adjusted.b as f32 - src.b as f32) * cov).round() as u8,
                src.a,
            );
            canvas.set(x, y, out);
        }
    }
}

pub fn flatten_on_white(src: &Raster) -> Raster {
    let mut out = src.clone();
    for px in out.pixels.chunks_exact_mut(4) {
        let a = px[3] as f32 / 255.0;
        px[0] = (px[0] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        px[1] = (px[1] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        px[2] = (px[2] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        px[3] = 255;
    }
    out
}
