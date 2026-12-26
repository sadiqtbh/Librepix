// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::color::{hsl_to_rgb, rgb_to_hsl};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
    LinearDodge,
    LinearBurn,
    Subtract,
    Divide,
    Dissolve,
    VividLight,
    LinearLight,
    PinLight,
    HardMix,
}

impl BlendMode {
    pub const ALL: [BlendMode; 25] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::Darken,
        BlendMode::Lighten,
        BlendMode::ColorDodge,
        BlendMode::ColorBurn,
        BlendMode::HardLight,
        BlendMode::SoftLight,
        BlendMode::Difference,
        BlendMode::Exclusion,
        BlendMode::Hue,
        BlendMode::Saturation,
        BlendMode::Color,
        BlendMode::Luminosity,
        BlendMode::LinearDodge,
        BlendMode::LinearBurn,
        BlendMode::Subtract,
        BlendMode::Divide,
        BlendMode::Dissolve,
        BlendMode::VividLight,
        BlendMode::LinearLight,
        BlendMode::PinLight,
        BlendMode::HardMix,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BlendMode::Normal => "Normal",
            BlendMode::Multiply => "Multiply",
            BlendMode::Screen => "Screen",
            BlendMode::Overlay => "Overlay",
            BlendMode::Darken => "Darken",
            BlendMode::Lighten => "Lighten",
            BlendMode::ColorDodge => "Color Dodge",
            BlendMode::ColorBurn => "Color Burn",
            BlendMode::HardLight => "Hard Light",
            BlendMode::SoftLight => "Soft Light",
            BlendMode::Difference => "Difference",
            BlendMode::Exclusion => "Exclusion",
            BlendMode::Hue => "Hue",
            BlendMode::Saturation => "Saturation",
            BlendMode::Color => "Color",
            BlendMode::Luminosity => "Luminosity",
            BlendMode::LinearDodge => "Linear Dodge",
            BlendMode::LinearBurn => "Linear Burn",
            BlendMode::Subtract => "Subtract",
            BlendMode::Divide => "Divide",
            BlendMode::Dissolve => "Dissolve",
            BlendMode::VividLight => "Vivid Light",
            BlendMode::LinearLight => "Linear Light",
            BlendMode::PinLight => "Pin Light",
            BlendMode::HardMix => "Hard Mix",
        }
    }

    pub fn psd_key(self) -> &'static [u8; 4] {
        match self {
            BlendMode::Normal => b"norm",
            BlendMode::Multiply => b"mul ",
            BlendMode::Screen => b"scrn",
            BlendMode::Overlay => b"over",
            BlendMode::Darken => b"dark",
            BlendMode::Lighten => b"lite",
            BlendMode::ColorDodge => b"div ",
            BlendMode::ColorBurn => b"idiv",
            BlendMode::HardLight => b"hLit",
            BlendMode::SoftLight => b"sLit",
            BlendMode::Difference => b"diff",
            BlendMode::Exclusion => b"smud",
            BlendMode::Hue => b"hue ",
            BlendMode::Saturation => b"sat ",
            BlendMode::Color => b"colr",
            BlendMode::Luminosity => b"lum ",
            BlendMode::LinearDodge => b"lddg",
            BlendMode::LinearBurn => b"lbrn",
            BlendMode::Subtract => b"fsub",
            BlendMode::Divide => b"fdiv",
            BlendMode::Dissolve => b"diss",
            BlendMode::VividLight => b"vLit",
            BlendMode::LinearLight => b"lLit",
            BlendMode::PinLight => b"pLit",
            BlendMode::HardMix => b"hMix",
        }
    }

    pub fn from_psd_key(key: &[u8]) -> Self {
        match key {
            b"mul " => BlendMode::Multiply,
            b"scrn" => BlendMode::Screen,
            b"over" => BlendMode::Overlay,
            b"dark" => BlendMode::Darken,
            b"lite" => BlendMode::Lighten,
            b"div " => BlendMode::ColorDodge,
            b"idiv" => BlendMode::ColorBurn,
            b"hLit" => BlendMode::HardLight,
            b"sLit" => BlendMode::SoftLight,
            b"diff" => BlendMode::Difference,
            b"smud" => BlendMode::Exclusion,
            b"hue " => BlendMode::Hue,
            b"sat " => BlendMode::Saturation,
            b"colr" => BlendMode::Color,
            b"lum " => BlendMode::Luminosity,
            b"lddg" => BlendMode::LinearDodge,
            b"lbrn" => BlendMode::LinearBurn,
            b"fsub" => BlendMode::Subtract,
            b"fdiv" => BlendMode::Divide,
            b"diss" => BlendMode::Dissolve,
            b"vLit" => BlendMode::VividLight,
            b"lLit" => BlendMode::LinearLight,
            b"pLit" => BlendMode::PinLight,
            b"hMix" => BlendMode::HardMix,
            _ => BlendMode::Normal,
        }
    }
}

fn overlay_channel(s: f32, d: f32) -> f32 {
    if d < 0.5 {
        2.0 * s * d
    } else {
        1.0 - 2.0 * (1.0 - s) * (1.0 - d)
    }
}

fn soft_light_channel(s: f32, d: f32) -> f32 {
    if s < 0.5 {
        d - (1.0 - 2.0 * s) * d * (1.0 - d)
    } else {
        let g = if d <= 0.25 {
            ((16.0 * d - 12.0) * d + 4.0) * d
        } else {
            d.sqrt()
        };
        d + (2.0 * s - 1.0) * (g - d)
    }
}

fn dodge(s: f32, d: f32) -> f32 {
    if s >= 1.0 {
        1.0
    } else {
        (d / (1.0 - s)).min(1.0)
    }
}

fn burn(s: f32, d: f32) -> f32 {
    if s <= 0.0 {
        0.0
    } else {
        1.0 - ((1.0 - d) / s).min(1.0)
    }
}

pub fn blend_rgb(mode: BlendMode, src: [f32; 3], dst: [f32; 3]) -> [f32; 3] {
    let (sr, sg, sb) = (src[0], src[1], src[2]);
    let (dr, dg, db) = (dst[0], dst[1], dst[2]);
    match mode {
        BlendMode::Normal => src,
        BlendMode::Multiply => [sr * dr, sg * dg, sb * db],
        BlendMode::Screen => [
            1.0 - (1.0 - sr) * (1.0 - dr),
            1.0 - (1.0 - sg) * (1.0 - dg),
            1.0 - (1.0 - sb) * (1.0 - db),
        ],
        BlendMode::Overlay => [
            overlay_channel(sr, dr),
            overlay_channel(sg, dg),
            overlay_channel(sb, db),
        ],
        BlendMode::Darken => [sr.min(dr), sg.min(dg), sb.min(db)],
        BlendMode::Lighten => [sr.max(dr), sg.max(dg), sb.max(db)],
        BlendMode::ColorDodge => [dodge(sr, dr), dodge(sg, dg), dodge(sb, db)],
        BlendMode::ColorBurn => [burn(sr, dr), burn(sg, dg), burn(sb, db)],
        BlendMode::HardLight => [
            overlay_channel(dr, sr),
            overlay_channel(dg, sg),
            overlay_channel(db, sb),
        ],
        BlendMode::SoftLight => [
            soft_light_channel(sr, dr),
            soft_light_channel(sg, dg),
            soft_light_channel(sb, db),
        ],
        BlendMode::Difference => [(sr - dr).abs(), (sg - dg).abs(), (sb - db).abs()],
        BlendMode::Exclusion => [
            sr + dr - 2.0 * sr * dr,
            sg + dg - 2.0 * sg * dg,
            sb + db - 2.0 * sb * db,
        ],
        BlendMode::LinearDodge => [(sr + dr).min(1.0), (sg + dg).min(1.0), (sb + db).min(1.0)],
        BlendMode::LinearBurn => [
            (sr + dr - 1.0).max(0.0),
            (sg + dg - 1.0).max(0.0),
            (sb + db - 1.0).max(0.0),
        ],
        BlendMode::Subtract => [(dr - sr).max(0.0), (dg - sg).max(0.0), (db - sb).max(0.0)],
        BlendMode::Divide => [
            if sr <= 0.0 { 1.0 } else { (dr / sr).min(1.0) },
            if sg <= 0.0 { 1.0 } else { (dg / sg).min(1.0) },
            if sb <= 0.0 { 1.0 } else { (db / sb).min(1.0) },
        ],
        BlendMode::Hue => {
            let (sh, ss, _) = rgb_to_hsl(sr, sg, sb);
            let (_, ds, dl) = rgb_to_hsl(dr, dg, db);
            let (r, g, b) = hsl_to_rgb(sh, if ss < 1e-5 { ds } else { ss }, dl);
            [r, g, b]
        }
        BlendMode::Saturation => {
            let (_, ss, _) = rgb_to_hsl(sr, sg, sb);
            let (dh, _, dl) = rgb_to_hsl(dr, dg, db);
            let (r, g, b) = hsl_to_rgb(dh, ss, dl);
            [r, g, b]
        }
        BlendMode::Color => {
            let (sh, ss, _) = rgb_to_hsl(sr, sg, sb);
            let (_, _, dl) = rgb_to_hsl(dr, dg, db);
            let (r, g, b) = hsl_to_rgb(sh, ss, dl);
            [r, g, b]
        }
        BlendMode::Luminosity => {
            let (_, _, sl) = rgb_to_hsl(sr, sg, sb);
            let (dh, ds, _) = rgb_to_hsl(dr, dg, db);
            let (r, g, b) = hsl_to_rgb(dh, ds, sl);
            [r, g, b]
        }
        BlendMode::Dissolve => src,
        BlendMode::VividLight => [
            vivid_light(sr, dr),
            vivid_light(sg, dg),
            vivid_light(sb, db),
        ],
        BlendMode::LinearLight => [
            linear_light(sr, dr),
            linear_light(sg, dg),
            linear_light(sb, db),
        ],
        BlendMode::PinLight => [
            pin_light(sr, dr),
            pin_light(sg, dg),
            pin_light(sb, db),
        ],
        BlendMode::HardMix => [
            if vivid_light(sr, dr) < 0.5 { 0.0 } else { 1.0 },
            if vivid_light(sg, dg) < 0.5 { 0.0 } else { 1.0 },
            if vivid_light(sb, db) < 0.5 { 0.0 } else { 1.0 },
        ],
    }
}

fn vivid_light(s: f32, d: f32) -> f32 {
    if s < 0.5 {
        burn((2.0 * s).clamp(0.0, 1.0), d)
    } else {
        dodge((2.0 * (s - 0.5)).clamp(0.0, 1.0), d)
    }
}

fn linear_light(s: f32, d: f32) -> f32 {
    (d + 2.0 * s - 1.0).clamp(0.0, 1.0)
}

fn pin_light(s: f32, d: f32) -> f32 {
    if s < 0.5 {
        d.min(2.0 * s)
    } else {
        d.max(2.0 * s - 1.0)
    }
}

/// Porter-Duff source-over with blend mode and opacity.
pub fn composite_pixel(dst: [u8; 4], src: [u8; 4], mode: BlendMode, opacity: f32) -> [u8; 4] {
    let mut sa = (src[3] as f32 / 255.0) * opacity.clamp(0.0, 1.0);
    if sa <= 0.0 {
        return dst;
    }
    if mode == BlendMode::Dissolve {
        let hash = (dst[0] as u32)
            .wrapping_mul(73856093)
            ^ (dst[1] as u32).wrapping_mul(19349663)
            ^ (src[0] as u32).wrapping_mul(83492791)
            ^ (src[2] as u32).wrapping_mul(2654435761);
        let threshold = (hash % 1000) as f32 / 1000.0;
        if threshold > sa {
            return dst;
        }
        sa = 1.0;
    }
    let da = dst[3] as f32 / 255.0;
    let s = [
        src[0] as f32 / 255.0,
        src[1] as f32 / 255.0,
        src[2] as f32 / 255.0,
    ];
    let d = [
        dst[0] as f32 / 255.0,
        dst[1] as f32 / 255.0,
        dst[2] as f32 / 255.0,
    ];
    let blended = blend_rgb(mode, s, d);
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return [0, 0, 0, 0];
    }
    let mut out = [0u8; 4];
    for i in 0..3 {
        let c = (blended[i] * sa + d[i] * da * (1.0 - sa)) / out_a;
        out[i] = (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    out[3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
    out
}
