// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
//! PSD reader/writer implemented from the public layered-image file format specification.
//! Supports 8-bit RGB documents with raster layers, opacity, visibility, blend modes, and names.

use crate::engine::blend::BlendMode;
use crate::engine::document::Document;
use crate::engine::layer::Layer;
use crate::engine::raster::Raster;
use crate::error::{LpError, LpResult};
use std::fs;
use std::path::Path;

const SIG: &[u8; 4] = b"8BPS";

pub fn load(path: &Path) -> LpResult<Document> {
    let data = fs::read(path).map_err(|e| LpError::io(path, e))?;
    parse(&data, path)
}

pub fn save(doc: &Document, path: &Path) -> LpResult<()> {
    let bytes = write_bytes(doc)?;
    fs::write(path, bytes).map_err(|e| LpError::io(path, e))?;
    Ok(())
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }
    fn need(&self, n: usize) -> LpResult<()> {
        if self.remaining() < n {
            Err(LpError::Corrupt("PSD ended unexpectedly".into()))
        } else {
            Ok(())
        }
    }
    fn u8(&mut self) -> LpResult<u8> {
        self.need(1)?;
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }
    fn u16(&mut self) -> LpResult<u16> {
        self.need(2)?;
        let v = u16::from_be_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }
    fn i16(&mut self) -> LpResult<i16> {
        Ok(self.u16()? as i16)
    }
    fn u32(&mut self) -> LpResult<u32> {
        self.need(4)?;
        let v = u32::from_be_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }
    fn i32(&mut self) -> LpResult<i32> {
        Ok(self.u32()? as i32)
    }
    fn bytes(&mut self, n: usize) -> LpResult<&'a [u8]> {
        self.need(n)?;
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn skip(&mut self, n: usize) -> LpResult<()> {
        self.need(n)?;
        self.pos += n;
        Ok(())
    }
}

fn parse(data: &[u8], path: &Path) -> LpResult<Document> {
    let mut c = Cursor::new(data);
    if c.bytes(4)? != SIG {
        return Err(LpError::Corrupt("missing PSD signature".into()));
    }
    let version = c.u16()?;
    if version != 1 {
        return Err(LpError::UnsupportedFeature(format!(
            "PSD version {version} (PSB is not supported)"
        )));
    }
    c.skip(6)?;
    let channels = c.u16()?;
    let height = c.u32()?;
    let width = c.u32()?;
    let depth = c.u16()?;
    let mode = c.u16()?;
    Raster::validate(width, height)?;
    if depth != 8 {
        return Err(LpError::UnsupportedFeature(format!("{depth}-bit PSD")));
    }
    if mode != 3 {
        return Err(LpError::UnsupportedFeature(
            "only RGB PSD documents can be opened".into(),
        ));
    }
    if channels < 3 {
        return Err(LpError::Corrupt("RGB PSD is missing color channels".into()));
    }
    let cm_len = c.u32()? as usize;
    c.skip(cm_len)?;
    let res_len = c.u32()? as usize;
    let res_end = c.pos + res_len;
    let mut dpi = 300.0f32;
    while c.pos + 12 <= res_end {
        let sig = c.bytes(4)?;
        if sig != b"8BIM" {
            break;
        }
        let id = c.u16()?;
        let name_len = c.u8()? as usize;
        c.skip(name_len)?;
        if (1 + name_len) % 2 == 1 {
            c.skip(1)?;
        }
        let size = c.u32()? as usize;
        let payload = c.pos;
        if id == 1005 && size >= 4 {
            let fixed = c.u32()?;
            dpi = (fixed >> 16) as f32;
        }
        c.pos = payload + size;
        if size % 2 == 1 {
            c.pos += 1;
        }
    }
    c.pos = res_end;
    let layer_len = c.u32()? as usize;
    let layer_end = c.pos + layer_len;
    if layer_end > data.len() {
        return Err(LpError::Corrupt("layer section overruns the file".into()));
    }
    let mut layers = Vec::new();
    if layer_len >= 2 {
        layers = read_layers(&mut c, width, height)?;
    }
    c.pos = layer_end;
    if layers.is_empty() {
        let composite = read_image_data(&mut c, width, height, channels)?;
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();
        return Ok(Document::from_raster(composite, title));
    }
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();
    let next_id = layers.iter().map(|l| l.id).max().unwrap_or(1) + 1;
    Ok(Document {
        width,
        height,
        layers,
        active: 0,
        selection: None,
        path: Some(path.to_path_buf()),
        dirty: false,
        fg: crate::engine::color::Rgba::BLACK,
        bg: crate::engine::color::Rgba::WHITE,
        next_id,
        title,
        dpi: if dpi > 1.0 { dpi } else { 300.0 },
    })
}

struct LayerMeta {
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    channels: Vec<(i16, u32)>,
    blend: BlendMode,
    opacity: u8,
    visible: bool,
    name: String,
    clip: bool,
    mask: Option<(i32, i32, i32, i32)>,
}

fn read_layers(c: &mut Cursor, canvas_w: u32, canvas_h: u32) -> LpResult<Vec<Layer>> {
    let layer_info_len = c.u32()? as usize;
    if layer_info_len == 0 {
        return Ok(Vec::new());
    }
    let start = c.pos;
    let count = c.i16()?.unsigned_abs() as usize;
    if count > 4096 {
        return Err(LpError::Corrupt("too many PSD layers".into()));
    }
    let mut metas = Vec::with_capacity(count);
    for _ in 0..count {
        let top = c.i32()?;
        let left = c.i32()?;
        let bottom = c.i32()?;
        let right = c.i32()?;
        let ch_count = c.u16()? as usize;
        if ch_count > 16 {
            return Err(LpError::Corrupt("layer has too many channels".into()));
        }
        let mut channels = Vec::new();
        for _ in 0..ch_count {
            let id = c.i16()?;
            let len = c.u32()?;
            channels.push((id, len));
        }
        let sig = c.bytes(4)?;
        if sig != b"8BIM" {
            return Err(LpError::Corrupt("bad layer blend signature".into()));
        }
        let key = c.bytes(4)?;
        let blend = BlendMode::from_psd_key(key);
        let opacity = c.u8()?;
        let clipping = c.u8()?;
        let flags = c.u8()?;
        c.u8()?;
        let extra_len = c.u32()? as usize;
        let extra_end = c.pos + extra_len;
        if extra_end > c.data.len() {
            return Err(LpError::Corrupt("layer extra data overruns the file".into()));
        }
        let mask_len = c.u32()? as usize;
        let mask = if mask_len >= 20 {
            let top = c.i32()?;
            let left = c.i32()?;
            let bottom = c.i32()?;
            let right = c.i32()?;
            c.skip(mask_len - 16)?;
            Some((top, left, bottom, right))
        } else {
            c.skip(mask_len)?;
            None
        };
        let ranges_len = c.u32()? as usize;
        c.skip(ranges_len)?;
        let name_len = c.u8()? as usize;
        let name_bytes = c.bytes(name_len)?;
        let mut name = String::from_utf8_lossy(name_bytes).to_string();
        let consumed = 1 + name_len;
        let pad = (4 - (consumed % 4)) % 4;
        c.skip(pad)?;
        // Additional layer information may include a Unicode name.
        while c.pos + 12 <= extra_end {
            let asig = c.bytes(4)?;
            if asig != b"8BIM" && asig != b"8B64" {
                break;
            }
            let akey = c.bytes(4)?.to_vec();
            let alen = c.u32()? as usize;
            let payload_end = c.pos + alen;
            if payload_end > extra_end {
                break;
            }
            if akey == b"luni" && alen >= 4 {
                let n = c.u32()? as usize;
                let mut units = Vec::new();
                for _ in 0..n {
                    if c.pos + 2 > payload_end {
                        break;
                    }
                    units.push(c.u16()?);
                }
                if let Ok(s) = String::from_utf16(&units) {
                    if !s.is_empty() {
                        name = s.trim_end_matches('\0').to_string();
                    }
                }
            }
            c.pos = payload_end;
            if alen % 2 == 1 && c.pos < extra_end {
                c.pos += 1;
            }
        }
        c.pos = extra_end;
        metas.push(LayerMeta {
            top,
            left,
            bottom,
            right,
            channels,
            blend,
            opacity,
            visible: flags & 0x02 == 0,
            name: if name.is_empty() { "Layer".into() } else { name },
            clip: clipping != 0,
            mask,
        });
    }

    let mut layers = Vec::new();
    for (i, meta) in metas.iter().enumerate() {
        let lw = (meta.right - meta.left).max(0) as u32;
        let lh = (meta.bottom - meta.top).max(0) as u32;
        let mut planes: Vec<(i16, Vec<u8>)> = Vec::new();
        for (id, declared) in &meta.channels {
            let plane = if lw == 0 || lh == 0 {
                c.skip(*declared as usize)?;
                Vec::new()
            } else {
                read_channel(c, lw, lh, *declared)?
            };
            planes.push((*id, plane));
        }
        if lw == 0 || lh == 0 {
            continue;
        }
        let mut pixels = Raster::new(lw, lh)?;
        let r = plane(&planes, 0);
        let g = plane(&planes, 1);
        let b = plane(&planes, 2);
        let a = plane(&planes, -1);
        for y in 0..lh {
            for x in 0..lw {
                let idx = (y * lw + x) as usize;
                let pr = r.and_then(|p| p.get(idx).copied()).unwrap_or(0);
                let pg = g.and_then(|p| p.get(idx).copied()).unwrap_or(0);
                let pb = b.and_then(|p| p.get(idx).copied()).unwrap_or(0);
                let pa = a.and_then(|p| p.get(idx).copied()).unwrap_or(255);
                pixels.set_array(x, y, [pr, pg, pb, pa]);
            }
        }
        let mut layer = Layer::raster((i as u64) + 1, meta.name.clone(), pixels);
        layer.offset_x = meta.left;
        layer.offset_y = meta.top;
        layer.opacity = meta.opacity as f32 / 255.0;
        layer.visible = meta.visible;
        layer.blend = meta.blend;
        layer.clip = meta.clip;
        if let Some((mt, ml, mb, mr)) = meta.mask {
            if let Some(plane) = plane(&planes, -2) {
                let mw = (mr - ml).max(0) as u32;
                let mh = (mb - mt).max(0) as u32;
                if mw > 0 && mh > 0 && plane.len() >= (mw * mh) as usize {
                    let mut data = vec![255u8; (canvas_w * canvas_h) as usize];
                    for y in 0..mh {
                        for x in 0..mw {
                            let dx = ml + x as i32;
                            let dy = mt + y as i32;
                            if dx >= 0 && dy >= 0 && (dx as u32) < canvas_w && (dy as u32) < canvas_h {
                                data[(dy as u32 * canvas_w + dx as u32) as usize] = plane[(y * mw + x) as usize];
                            }
                        }
                    }
                    layer.mask = Some(crate::engine::layer::Mask {
                        width: canvas_w,
                        height: canvas_h,
                        enabled: true,
                        data,
                    });
                }
            }
        }
        layers.push(layer);
    }
    // PSD stores layers bottom-to-top, matching our compositor.
    let consumed = c.pos - start;
    if consumed < layer_info_len {
        c.skip(layer_info_len - consumed)?;
    }
    Ok(layers)
}

fn plane(planes: &[(i16, Vec<u8>)], id: i16) -> Option<&[u8]> {
    planes.iter().find(|(i, _)| *i == id).map(|(_, p)| p.as_slice())
}

fn read_channel(c: &mut Cursor, width: u32, height: u32, declared: u32) -> LpResult<Vec<u8>> {
    let start = c.pos;
    let compression = c.u16()?;
    let expected = (width * height) as usize;
    let plane = match compression {
        0 => c.bytes(expected)?.to_vec(),
        1 => {
            let mut counts = Vec::with_capacity(height as usize);
            for _ in 0..height {
                counts.push(c.u16()? as usize);
            }
            let mut out = vec![0u8; expected];
            for y in 0..height as usize {
                let packed = c.bytes(counts[y])?;
                let row = unpack_bits(packed, width as usize)?;
                out[y * width as usize..(y + 1) * width as usize].copy_from_slice(&row);
            }
            out
        }
        other => {
            return Err(LpError::UnsupportedFeature(format!(
                "PSD channel compression {other}"
            )))
        }
    };
    let used = c.pos - start;
    if (declared as usize) > used {
        c.skip(declared as usize - used)?;
    }
    Ok(plane)
}

fn unpack_bits(src: &[u8], expected: usize) -> LpResult<Vec<u8>> {
    let mut out = Vec::with_capacity(expected);
    let mut i = 0;
    while i < src.len() && out.len() < expected {
        let n = src[i] as i8;
        i += 1;
        if n >= 0 {
            let count = n as usize + 1;
            if i + count > src.len() {
                return Err(LpError::Corrupt("truncated PackBits literal".into()));
            }
            out.extend_from_slice(&src[i..i + count]);
            i += count;
        } else if n != -128 {
            let count = (1 - n as i16) as usize;
            if i >= src.len() {
                return Err(LpError::Corrupt("truncated PackBits repeat".into()));
            }
            let v = src[i];
            i += 1;
            out.extend(std::iter::repeat(v).take(count));
        }
    }
    if out.len() < expected {
        out.resize(expected, 0);
    }
    out.truncate(expected);
    Ok(out)
}

fn read_image_data(c: &mut Cursor, width: u32, height: u32, channels: u16) -> LpResult<Raster> {
    if c.remaining() < 2 {
        return Err(LpError::Corrupt("missing composite image data".into()));
    }
    let compression = c.u16()?;
    let plane_len = (width * height) as usize;
    let mut planes = Vec::new();
    match compression {
        0 => {
            for _ in 0..channels.min(4) {
                planes.push(c.bytes(plane_len)?.to_vec());
            }
        }
        1 => {
            let mut counts = Vec::new();
            for _ in 0..channels {
                for _ in 0..height {
                    counts.push(c.u16()? as usize);
                }
            }
            for ch in 0..channels.min(4) as usize {
                let mut plane = vec![0u8; plane_len];
                for y in 0..height as usize {
                    let n = counts[ch * height as usize + y];
                    let packed = c.bytes(n)?;
                    let row = unpack_bits(packed, width as usize)?;
                    plane[y * width as usize..(y + 1) * width as usize].copy_from_slice(&row);
                }
                planes.push(plane);
            }
        }
        other => {
            return Err(LpError::UnsupportedFeature(format!(
                "PSD composite compression {other}"
            )))
        }
    }
    let mut raster = Raster::new(width, height)?;
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) as usize;
            let r = planes.first().and_then(|p| p.get(i).copied()).unwrap_or(0);
            let g = planes.get(1).and_then(|p| p.get(i).copied()).unwrap_or(0);
            let b = planes.get(2).and_then(|p| p.get(i).copied()).unwrap_or(0);
            let a = planes.get(3).and_then(|p| p.get(i).copied()).unwrap_or(255);
            raster.set_array(x, y, [r, g, b, a]);
        }
    }
    Ok(raster)
}

fn write_bytes(doc: &Document) -> LpResult<Vec<u8>> {
    let mut out = Vec::new();
    out.extend_from_slice(SIG);
    push_u16(&mut out, 1);
    out.extend_from_slice(&[0; 6]);
    push_u16(&mut out, 4); // RGBA composite
    push_u32(&mut out, doc.height);
    push_u32(&mut out, doc.width);
    push_u16(&mut out, 8);
    push_u16(&mut out, 3);
    push_u32(&mut out, 0); // color mode
    let resources = resolution_resource(doc.dpi);
    push_u32(&mut out, resources.len() as u32);
    out.extend_from_slice(&resources);

    let layer_section = write_layer_section(doc)?;
    push_u32(&mut out, layer_section.len() as u32);
    out.extend_from_slice(&layer_section);

    let composite = doc.composite()?;
    write_composite(&mut out, &composite);
    Ok(out)
}

fn write_layer_section(doc: &Document) -> LpResult<Vec<u8>> {
    let mut info = Vec::new();
    let flat = flatten_for_psd(&doc.layers);
    push_i16(&mut info, flat.len() as i16);
    let mut channel_blobs: Vec<Vec<u8>> = Vec::new();
    for layer in &flat {
        let pixels = layer_canvas_pixels(doc, layer)?;
        let (top, left, bottom, right) = (0i32, 0i32, doc.height as i32, doc.width as i32);
        push_i32(&mut info, top);
        push_i32(&mut info, left);
        push_i32(&mut info, bottom);
        push_i32(&mut info, right);
        let has_mask = layer.mask.is_some();
        push_u16(&mut info, if has_mask { 5 } else { 4 });
        let mut planes = Vec::new();
        let channels: &[i16] = if has_mask { &[-1, 0, 1, 2, -2] } else { &[-1, 0, 1, 2] };
        for ch in channels {
            let plane = if *ch == -2 {
                layer.mask.as_ref().map(|m| m.data.clone()).unwrap_or_else(|| vec![255; (doc.width * doc.height) as usize])
            } else {
                extract_plane(&pixels, *ch)
            };
            let encoded = encode_rle_channel(&plane, doc.width, doc.height);
            push_i16(&mut info, *ch);
            push_u32(&mut info, encoded.len() as u32);
            planes.push(encoded);
        }
        info.extend_from_slice(b"8BIM");
        info.extend_from_slice(layer.blend.psd_key());
        info.push((layer.opacity.clamp(0.0, 1.0) * 255.0).round() as u8);
        info.push(if layer.clip { 1 } else { 0 });
        info.push(if layer.visible { 0 } else { 0x02 });
        info.push(0);
        let extra = layer_extra(&layer.name, layer.mask.as_ref(), doc.width, doc.height);
        push_u32(&mut info, extra.len() as u32);
        info.extend_from_slice(&extra);
        channel_blobs.extend(planes);
    }
    for blob in channel_blobs {
        info.extend_from_slice(&blob);
    }
    if info.len() % 2 == 1 {
        info.push(0);
    }
    let mut section = Vec::new();
    push_u32(&mut section, info.len() as u32);
    section.extend_from_slice(&info);
    push_u32(&mut section, 0); // global layer mask
    Ok(section)
}

fn flatten_for_psd(layers: &[Layer]) -> Vec<Layer> {
    let mut out = Vec::new();
    for layer in layers {
        if matches!(layer.kind, crate::engine::layer::LayerKind::Group { .. }) {
            out.extend(flatten_for_psd(&layer.children));
        } else {
            out.push(layer.clone());
        }
    }
    out
}

fn layer_canvas_pixels(doc: &Document, layer: &Layer) -> LpResult<Raster> {
    let mut canvas = Raster::new(doc.width, doc.height)?;
    match &layer.kind {
        crate::engine::layer::LayerKind::Adjustment(_) => {
            // Adjustment layers are baked into the composite on export of flattened preview,
            // but we still write a transparent placeholder so the stack length stays honest.
            // Bake by compositing this layer alone is not meaningful; write transparent.
        }
        _ => {
            if let Some(pixels) = &layer.pixels {
                for y in 0..pixels.height as i32 {
                    for x in 0..pixels.width as i32 {
                        let mut px = pixels.get(x, y);
                        let cx = x + layer.offset_x;
                        let cy = y + layer.offset_y;
                        if let Some(mask) = &layer.mask {
                            let m = mask.sample(cx, cy) as u16;
                            px.a = ((px.a as u16 * m) / 255) as u8;
                        }
                        if canvas.in_bounds(cx, cy) {
                            canvas.set(cx, cy, px);
                        }
                    }
                }
            }
        }
    }
    Ok(canvas)
}

fn extract_plane(raster: &Raster, ch: i16) -> Vec<u8> {
    let mut out = vec![0u8; (raster.width * raster.height) as usize];
    for y in 0..raster.height {
        for x in 0..raster.width {
            let p = raster.get_array(x, y);
            let i = (y * raster.width + x) as usize;
            out[i] = match ch {
                0 => p[0],
                1 => p[1],
                2 => p[2],
                _ => p[3],
            };
        }
    }
    out
}

fn encode_rle_channel(plane: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut rows = Vec::new();
    let mut counts = Vec::new();
    for y in 0..height as usize {
        let row = &plane[y * width as usize..(y + 1) * width as usize];
        let packed = pack_bits(row);
        counts.push(packed.len() as u16);
        rows.extend_from_slice(&packed);
    }
    let mut out = Vec::new();
    push_u16(&mut out, 1);
    for c in counts {
        push_u16(&mut out, c);
    }
    out.extend_from_slice(&rows);
    out
}

fn pack_bits(row: &[u8]) -> Vec<u8> {
    // Literal PackBits: emit runs of up to 128 raw bytes. Simple and spec-valid.
    let mut out = Vec::new();
    let mut i = 0;
    while i < row.len() {
        let n = (row.len() - i).min(128);
        out.push((n - 1) as u8);
        out.extend_from_slice(&row[i..i + n]);
        i += n;
    }
    out
}

fn layer_extra(name: &str, mask: Option<&crate::engine::layer::Mask>, width: u32, height: u32) -> Vec<u8> {
    let mut extra = Vec::new();
    if mask.is_some() {
        push_u32(&mut extra, 20);
        push_i32(&mut extra, 0);
        push_i32(&mut extra, 0);
        push_i32(&mut extra, height as i32);
        push_i32(&mut extra, width as i32);
        extra.push(0); // default color
        extra.push(0); // flags
        extra.extend_from_slice(&[0, 0]);
    } else {
        push_u32(&mut extra, 0);
    }
    push_u32(&mut extra, 0); // blending ranges
    let bytes = name.as_bytes();
    let n = bytes.len().min(255);
    extra.push(n as u8);
    extra.extend_from_slice(&bytes[..n]);
    let consumed = 1 + n;
    let pad = (4 - (consumed % 4)) % 4;
    extra.extend(std::iter::repeat(0).take(pad));
    extra
}

fn write_composite(out: &mut Vec<u8>, raster: &Raster) {
    push_u16(out, 0); // raw planar
    for ch in [0usize, 1, 2, 3] {
        for y in 0..raster.height {
            for x in 0..raster.width {
                out.push(raster.get_array(x, y)[ch]);
            }
        }
    }
}

fn resolution_resource(dpi: f32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"8BIM");
    push_u16(&mut out, 1005);
    out.push(0); // empty Pascal name
    out.push(0); // pad
    push_u32(&mut out, 16);
    let fixed = ((dpi.max(1.0) as u32) << 16) | 0;
    push_u32(&mut out, fixed);
    push_u16(&mut out, 1);
    push_u16(&mut out, 1);
    push_u32(&mut out, fixed);
    push_u16(&mut out, 1);
    push_u16(&mut out, 1);
    out
}

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn push_i16(out: &mut Vec<u8>, v: i16) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn push_i32(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_be_bytes());
}
