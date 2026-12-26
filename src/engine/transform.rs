// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::raster::Raster;
use crate::error::LpResult;

pub fn scale_raster(src: &Raster, scale_x: f32, scale_y: f32) -> LpResult<Raster> {
    let w = ((src.width as f32 * scale_x.abs()).round() as u32).max(1);
    let h = ((src.height as f32 * scale_y.abs()).round() as u32).max(1);
    src.resized(w, h)
}

pub fn rotate_raster(src: &Raster, degrees: f32) -> LpResult<Raster> {
    let rad = degrees.to_radians();
    let (s, c) = rad.sin_cos();
    let w = src.width as f32;
    let h = src.height as f32;
    let corners = [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)];
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    let cx = w * 0.5;
    let cy = h * 0.5;
    for (x, y) in corners {
        let dx = x - cx;
        let dy = y - cy;
        let rx = cx + dx * c - dy * s;
        let ry = cy + dx * s + dy * c;
        min_x = min_x.min(rx);
        min_y = min_y.min(ry);
        max_x = max_x.max(rx);
        max_y = max_y.max(ry);
    }
    let nw = (max_x - min_x).ceil().max(1.0) as u32;
    let nh = (max_y - min_y).ceil().max(1.0) as u32;
    let mut out = Raster::new(nw, nh)?;
    let ic = (-rad).sin_cos();
    let ncx = nw as f32 * 0.5;
    let ncy = nh as f32 * 0.5;
    for y in 0..nh {
        for x in 0..nw {
            let dx = x as f32 + 0.5 - ncx;
            let dy = y as f32 + 0.5 - ncy;
            let sx = cx + dx * ic.1 - dy * ic.0;
            let sy = cy + dx * ic.0 + dy * ic.1;
            out.set(x as i32, y as i32, src.sample_bilinear(sx - 0.5, sy - 0.5));
        }
    }
    Ok(out)
}

pub fn resize_canvas_content(src: &Raster, new_w: u32, new_h: u32, anchor_center: bool) -> LpResult<Raster> {
    let mut out = Raster::new(new_w, new_h)?;
    let dx = if anchor_center {
        (new_w as i32 - src.width as i32) / 2
    } else {
        0
    };
    let dy = if anchor_center {
        (new_h as i32 - src.height as i32) / 2
    } else {
        0
    };
    out.blit(src, dx, dy);
    Ok(out)
}
