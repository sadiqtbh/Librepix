// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use super::adjust::Adjustment;
use super::blend::BlendMode;
use super::raster::Raster;
use super::shapes::ShapeLayer;
use super::styles::LayerStyles;
use super::text::TextLayer;

#[derive(Clone, Debug)]
pub struct Mask {
    pub width: u32,
    pub height: u32,
    pub enabled: bool,
    pub data: Vec<u8>,
}

impl Mask {
    pub fn full(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            enabled: true,
            data: vec![255; (width * height) as usize],
        }
    }

    pub fn from_selection(width: u32, height: u32, sel: &[u8]) -> Self {
        Self {
            width,
            height,
            enabled: true,
            data: sel.to_vec(),
        }
    }

    pub fn sample(&self, x: i32, y: i32) -> u8 {
        if !self.enabled {
            return 255;
        }
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return 0;
        }
        self.data[(y as u32 * self.width + x as u32) as usize]
    }

    pub fn invert(&mut self) {
        for v in &mut self.data {
            *v = 255 - *v;
        }
    }
}

#[derive(Clone, Debug)]
pub enum LayerKind {
    Raster,
    Adjustment(Adjustment),
    Text(TextLayer),
    Shape(ShapeLayer),
    Group { expanded: bool },
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub id: u64,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    #[allow(dead_code)]
    pub lock_transparent: bool,
    pub lock_pixels: bool,
    pub lock_position: bool,
    pub linked: bool,
    pub opacity: f32,
    pub fill: f32,
    pub blend: BlendMode,
    pub offset_x: i32,
    pub offset_y: i32,
    pub kind: LayerKind,
    pub pixels: Option<Raster>,
    pub mask: Option<Mask>,
    pub children: Vec<Layer>,
    pub styles: LayerStyles,
    pub clip: bool,
}

impl Layer {
    pub fn raster(id: u64, name: impl Into<String>, pixels: Raster) -> Self {
        Self {
            id,
            name: name.into(),
            visible: true,
            locked: false,
            lock_transparent: false,
            lock_pixels: false,
            lock_position: false,
            linked: false,
            opacity: 1.0,
            fill: 1.0,
            blend: BlendMode::Normal,
            offset_x: 0,
            offset_y: 0,
            kind: LayerKind::Raster,
            pixels: Some(pixels),
            mask: None,
            children: Vec::new(),
            styles: LayerStyles::default(),
            clip: false,
        }
    }

    pub fn adjustment(id: u64, name: impl Into<String>, adj: Adjustment) -> Self {
        Self {
            id,
            name: name.into(),
            visible: true,
            locked: false,
            lock_transparent: false,
            lock_pixels: false,
            lock_position: false,
            linked: false,
            opacity: 1.0,
            fill: 1.0,
            blend: BlendMode::Normal,
            offset_x: 0,
            offset_y: 0,
            kind: LayerKind::Adjustment(adj),
            pixels: None,
            mask: None,
            children: Vec::new(),
            styles: LayerStyles::default(),
            clip: false,
        }
    }

    pub fn group(id: u64, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            visible: true,
            locked: false,
            lock_transparent: false,
            lock_pixels: false,
            lock_position: false,
            linked: false,
            opacity: 1.0,
            fill: 1.0,
            blend: BlendMode::Normal,
            offset_x: 0,
            offset_y: 0,
            kind: LayerKind::Group { expanded: true },
            pixels: None,
            mask: None,
            children: Vec::new(),
            styles: LayerStyles::default(),
            clip: false,
        }
    }

    pub fn is_raster_paintable(&self) -> bool {
        matches!(self.kind, LayerKind::Raster | LayerKind::Text(_) | LayerKind::Shape(_))
            && self.pixels.is_some()
            && !self.locked
            && !self.lock_pixels
    }

    pub fn kind_label(&self) -> &'static str {
        match self.kind {
            LayerKind::Raster => "Pixels",
            LayerKind::Adjustment(_) => "Adjustment",
            LayerKind::Text(_) => "Type",
            LayerKind::Shape(_) => "Shape",
            LayerKind::Group { .. } => "Group",
        }
    }

    pub fn subtype_label(&self) -> &'static str {
        match &self.kind {
            LayerKind::Adjustment(adj) => adj.label(),
            _ => self.kind_label(),
        }
    }
}
