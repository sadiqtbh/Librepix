// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
//! Rasterizes the approved 68 LibrePix SVG icons with resvg and tints them for idle, hover, and active states.
use eframe::egui::{self, Color32, TextureHandle, TextureOptions, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Move,
    Marquee,
    Lasso,
    MagicWand,
    Crop,
    Eyedropper,
    SpotHealing,
    Brush,
    CloneStamp,
    Eraser,
    Gradient,
    Pen,
    Type,
    Shape,
    Hand,
    Zoom,
    QuickMask,
    ScreenMode,
    SwapColors,
    DefaultColors,
    EyeOpen,
    EyeClosed,
    LockTransparent,
    LockPixels,
    LockPosition,
    LockAll,
    Link,
    Fx,
    LayerMask,
    AdjustmentLayer,
    NewGroup,
    NewLayer,
    Trash,
    Curves,
    Levels,
    HueSat,
    Navigator,
    Histogram,
    Info,
    Properties,
    Layers,
    Channels,
    Paths,
    Search,
    MenuHamburger,
    ChevronDown,
    ChevronRight,
    Close,
    Check,
    AlignLeft,
    AlignCenterH,
    AlignRight,
    AlignTop,
    AlignMiddleV,
    AlignBottom,
    DistributeH,
    SelectNew,
    SelectAdd,
    SelectSubtract,
    SelectIntersect,
    TextAlignLeft,
    TextAlignCenter,
    TextAlignRight,
    Airbrush,
    Pressure,
    CollapsePanels,
    ClipToLayer,
    Reset,
}

impl Icon {
    pub const Wand: Icon = Icon::MagicWand;
    pub const Dropper: Icon = Icon::Eyedropper;
    pub const Clone: Icon = Icon::CloneStamp;
    pub const Eye: Icon = Icon::EyeOpen;
    pub const EyeOff: Icon = Icon::EyeClosed;
    pub const Lock: Icon = Icon::LockAll;
    pub const Mask: Icon = Icon::LayerMask;
    pub const Adjust: Icon = Icon::AdjustmentLayer;
    pub const Folder: Icon = Icon::NewGroup;
    pub const Plus: Icon = Icon::NewLayer;
    pub const Copy: Icon = Icon::NewLayer;
    pub const Swap: Icon = Icon::SwapColors;
    pub const QuickMask: Icon = Icon::QuickMask;
    pub const Screen: Icon = Icon::ScreenMode;
}

impl Icon {
    pub const ALL: [Icon; 68] = [
        Icon::Move,
        Icon::Marquee,
        Icon::Lasso,
        Icon::MagicWand,
        Icon::Crop,
        Icon::Eyedropper,
        Icon::SpotHealing,
        Icon::Brush,
        Icon::CloneStamp,
        Icon::Eraser,
        Icon::Gradient,
        Icon::Pen,
        Icon::Type,
        Icon::Shape,
        Icon::Hand,
        Icon::Zoom,
        Icon::QuickMask,
        Icon::ScreenMode,
        Icon::SwapColors,
        Icon::DefaultColors,
        Icon::EyeOpen,
        Icon::EyeClosed,
        Icon::LockTransparent,
        Icon::LockPixels,
        Icon::LockPosition,
        Icon::LockAll,
        Icon::Link,
        Icon::Fx,
        Icon::LayerMask,
        Icon::AdjustmentLayer,
        Icon::NewGroup,
        Icon::NewLayer,
        Icon::Trash,
        Icon::Curves,
        Icon::Levels,
        Icon::HueSat,
        Icon::Navigator,
        Icon::Histogram,
        Icon::Info,
        Icon::Properties,
        Icon::Layers,
        Icon::Channels,
        Icon::Paths,
        Icon::Search,
        Icon::MenuHamburger,
        Icon::ChevronDown,
        Icon::ChevronRight,
        Icon::Close,
        Icon::Check,
        Icon::AlignLeft,
        Icon::AlignCenterH,
        Icon::AlignRight,
        Icon::AlignTop,
        Icon::AlignMiddleV,
        Icon::AlignBottom,
        Icon::DistributeH,
        Icon::SelectNew,
        Icon::SelectAdd,
        Icon::SelectSubtract,
        Icon::SelectIntersect,
        Icon::TextAlignLeft,
        Icon::TextAlignCenter,
        Icon::TextAlignRight,
        Icon::Airbrush,
        Icon::Pressure,
        Icon::CollapsePanels,
        Icon::ClipToLayer,
        Icon::Reset,
    ];

    fn svg(self) -> &'static str {
        match self {
            Icon::Move => include_str!("../../assets/icons/svg/move.svg"),
            Icon::Marquee => include_str!("../../assets/icons/svg/marquee.svg"),
            Icon::Lasso => include_str!("../../assets/icons/svg/lasso.svg"),
            Icon::MagicWand => include_str!("../../assets/icons/svg/magic-wand.svg"),
            Icon::Crop => include_str!("../../assets/icons/svg/crop.svg"),
            Icon::Eyedropper => include_str!("../../assets/icons/svg/eyedropper.svg"),
            Icon::SpotHealing => include_str!("../../assets/icons/svg/spot-healing.svg"),
            Icon::Brush => include_str!("../../assets/icons/svg/brush.svg"),
            Icon::CloneStamp => include_str!("../../assets/icons/svg/clone-stamp.svg"),
            Icon::Eraser => include_str!("../../assets/icons/svg/eraser.svg"),
            Icon::Gradient => include_str!("../../assets/icons/svg/gradient.svg"),
            Icon::Pen => include_str!("../../assets/icons/svg/pen.svg"),
            Icon::Type => include_str!("../../assets/icons/svg/type.svg"),
            Icon::Shape => include_str!("../../assets/icons/svg/shape.svg"),
            Icon::Hand => include_str!("../../assets/icons/svg/hand.svg"),
            Icon::Zoom => include_str!("../../assets/icons/svg/zoom.svg"),
            Icon::QuickMask => include_str!("../../assets/icons/svg/quick-mask.svg"),
            Icon::ScreenMode => include_str!("../../assets/icons/svg/screen-mode.svg"),
            Icon::SwapColors => include_str!("../../assets/icons/svg/swap-colors.svg"),
            Icon::DefaultColors => include_str!("../../assets/icons/svg/default-colors.svg"),
            Icon::EyeOpen => include_str!("../../assets/icons/svg/eye-open.svg"),
            Icon::EyeClosed => include_str!("../../assets/icons/svg/eye-closed.svg"),
            Icon::LockTransparent => include_str!("../../assets/icons/svg/lock-transparent.svg"),
            Icon::LockPixels => include_str!("../../assets/icons/svg/lock-pixels.svg"),
            Icon::LockPosition => include_str!("../../assets/icons/svg/lock-position.svg"),
            Icon::LockAll => include_str!("../../assets/icons/svg/lock-all.svg"),
            Icon::Link => include_str!("../../assets/icons/svg/link.svg"),
            Icon::Fx => include_str!("../../assets/icons/svg/fx.svg"),
            Icon::LayerMask => include_str!("../../assets/icons/svg/layer-mask.svg"),
            Icon::AdjustmentLayer => include_str!("../../assets/icons/svg/adjustment-layer.svg"),
            Icon::NewGroup => include_str!("../../assets/icons/svg/new-group.svg"),
            Icon::NewLayer => include_str!("../../assets/icons/svg/new-layer.svg"),
            Icon::Trash => include_str!("../../assets/icons/svg/trash.svg"),
            Icon::Curves => include_str!("../../assets/icons/svg/curves.svg"),
            Icon::Levels => include_str!("../../assets/icons/svg/levels.svg"),
            Icon::HueSat => include_str!("../../assets/icons/svg/hue-sat.svg"),
            Icon::Navigator => include_str!("../../assets/icons/svg/navigator.svg"),
            Icon::Histogram => include_str!("../../assets/icons/svg/histogram.svg"),
            Icon::Info => include_str!("../../assets/icons/svg/info.svg"),
            Icon::Properties => include_str!("../../assets/icons/svg/properties.svg"),
            Icon::Layers => include_str!("../../assets/icons/svg/layers.svg"),
            Icon::Channels => include_str!("../../assets/icons/svg/channels.svg"),
            Icon::Paths => include_str!("../../assets/icons/svg/paths.svg"),
            Icon::Search => include_str!("../../assets/icons/svg/search.svg"),
            Icon::MenuHamburger => include_str!("../../assets/icons/svg/menu-hamburger.svg"),
            Icon::ChevronDown => include_str!("../../assets/icons/svg/chevron-down.svg"),
            Icon::ChevronRight => include_str!("../../assets/icons/svg/chevron-right.svg"),
            Icon::Close => include_str!("../../assets/icons/svg/close.svg"),
            Icon::Check => include_str!("../../assets/icons/svg/check.svg"),
            Icon::AlignLeft => include_str!("../../assets/icons/svg/align-left.svg"),
            Icon::AlignCenterH => include_str!("../../assets/icons/svg/align-center-h.svg"),
            Icon::AlignRight => include_str!("../../assets/icons/svg/align-right.svg"),
            Icon::AlignTop => include_str!("../../assets/icons/svg/align-top.svg"),
            Icon::AlignMiddleV => include_str!("../../assets/icons/svg/align-middle-v.svg"),
            Icon::AlignBottom => include_str!("../../assets/icons/svg/align-bottom.svg"),
            Icon::DistributeH => include_str!("../../assets/icons/svg/distribute-h.svg"),
            Icon::SelectNew => include_str!("../../assets/icons/svg/select-new.svg"),
            Icon::SelectAdd => include_str!("../../assets/icons/svg/select-add.svg"),
            Icon::SelectSubtract => include_str!("../../assets/icons/svg/select-subtract.svg"),
            Icon::SelectIntersect => include_str!("../../assets/icons/svg/select-intersect.svg"),
            Icon::TextAlignLeft => include_str!("../../assets/icons/svg/text-align-left.svg"),
            Icon::TextAlignCenter => include_str!("../../assets/icons/svg/text-align-center.svg"),
            Icon::TextAlignRight => include_str!("../../assets/icons/svg/text-align-right.svg"),
            Icon::Airbrush => include_str!("../../assets/icons/svg/airbrush.svg"),
            Icon::Pressure => include_str!("../../assets/icons/svg/pressure.svg"),
            Icon::CollapsePanels => include_str!("../../assets/icons/svg/collapse-panels.svg"),
            Icon::ClipToLayer => include_str!("../../assets/icons/svg/clip-to-layer.svg"),
            Icon::Reset => include_str!("../../assets/icons/svg/reset.svg"),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Icon::Move => "svg-move",
            Icon::Marquee => "svg-marquee",
            Icon::Lasso => "svg-lasso",
            Icon::MagicWand => "svg-magic-wand",
            Icon::Crop => "svg-crop",
            Icon::Eyedropper => "svg-eyedropper",
            Icon::SpotHealing => "svg-spot-healing",
            Icon::Brush => "svg-brush",
            Icon::CloneStamp => "svg-clone-stamp",
            Icon::Eraser => "svg-eraser",
            Icon::Gradient => "svg-gradient",
            Icon::Pen => "svg-pen",
            Icon::Type => "svg-type",
            Icon::Shape => "svg-shape",
            Icon::Hand => "svg-hand",
            Icon::Zoom => "svg-zoom",
            Icon::QuickMask => "svg-quick-mask",
            Icon::ScreenMode => "svg-screen-mode",
            Icon::SwapColors => "svg-swap-colors",
            Icon::DefaultColors => "svg-default-colors",
            Icon::EyeOpen => "svg-eye-open",
            Icon::EyeClosed => "svg-eye-closed",
            Icon::LockTransparent => "svg-lock-transparent",
            Icon::LockPixels => "svg-lock-pixels",
            Icon::LockPosition => "svg-lock-position",
            Icon::LockAll => "svg-lock-all",
            Icon::Link => "svg-link",
            Icon::Fx => "svg-fx",
            Icon::LayerMask => "svg-layer-mask",
            Icon::AdjustmentLayer => "svg-adjustment-layer",
            Icon::NewGroup => "svg-new-group",
            Icon::NewLayer => "svg-new-layer",
            Icon::Trash => "svg-trash",
            Icon::Curves => "svg-curves",
            Icon::Levels => "svg-levels",
            Icon::HueSat => "svg-hue-sat",
            Icon::Navigator => "svg-navigator",
            Icon::Histogram => "svg-histogram",
            Icon::Info => "svg-info",
            Icon::Properties => "svg-properties",
            Icon::Layers => "svg-layers",
            Icon::Channels => "svg-channels",
            Icon::Paths => "svg-paths",
            Icon::Search => "svg-search",
            Icon::MenuHamburger => "svg-menu-hamburger",
            Icon::ChevronDown => "svg-chevron-down",
            Icon::ChevronRight => "svg-chevron-right",
            Icon::Close => "svg-close",
            Icon::Check => "svg-check",
            Icon::AlignLeft => "svg-align-left",
            Icon::AlignCenterH => "svg-align-center-h",
            Icon::AlignRight => "svg-align-right",
            Icon::AlignTop => "svg-align-top",
            Icon::AlignMiddleV => "svg-align-middle-v",
            Icon::AlignBottom => "svg-align-bottom",
            Icon::DistributeH => "svg-distribute-h",
            Icon::SelectNew => "svg-select-new",
            Icon::SelectAdd => "svg-select-add",
            Icon::SelectSubtract => "svg-select-subtract",
            Icon::SelectIntersect => "svg-select-intersect",
            Icon::TextAlignLeft => "svg-text-align-left",
            Icon::TextAlignCenter => "svg-text-align-center",
            Icon::TextAlignRight => "svg-text-align-right",
            Icon::Airbrush => "svg-airbrush",
            Icon::Pressure => "svg-pressure",
            Icon::CollapsePanels => "svg-collapse-panels",
            Icon::ClipToLayer => "svg-clip-to-layer",
            Icon::Reset => "svg-reset",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Icon::Move => "move",
            Icon::Marquee => "marquee",
            Icon::Lasso => "lasso",
            Icon::MagicWand => "magic-wand",
            Icon::Crop => "crop",
            Icon::Eyedropper => "eyedropper",
            Icon::SpotHealing => "spot-healing",
            Icon::Brush => "brush",
            Icon::CloneStamp => "clone-stamp",
            Icon::Eraser => "eraser",
            Icon::Gradient => "gradient",
            Icon::Pen => "pen",
            Icon::Type => "type",
            Icon::Shape => "shape",
            Icon::Hand => "hand",
            Icon::Zoom => "zoom",
            Icon::QuickMask => "quick-mask",
            Icon::ScreenMode => "screen-mode",
            Icon::SwapColors => "swap-colors",
            Icon::DefaultColors => "default-colors",
            Icon::EyeOpen => "eye-open",
            Icon::EyeClosed => "eye-closed",
            Icon::LockTransparent => "lock-transparent",
            Icon::LockPixels => "lock-pixels",
            Icon::LockPosition => "lock-position",
            Icon::LockAll => "lock-all",
            Icon::Link => "link",
            Icon::Fx => "fx",
            Icon::LayerMask => "layer-mask",
            Icon::AdjustmentLayer => "adjustment-layer",
            Icon::NewGroup => "new-group",
            Icon::NewLayer => "new-layer",
            Icon::Trash => "trash",
            Icon::Curves => "curves",
            Icon::Levels => "levels",
            Icon::HueSat => "hue-sat",
            Icon::Navigator => "navigator",
            Icon::Histogram => "histogram",
            Icon::Info => "info",
            Icon::Properties => "properties",
            Icon::Layers => "layers",
            Icon::Channels => "channels",
            Icon::Paths => "paths",
            Icon::Search => "search",
            Icon::MenuHamburger => "menu-hamburger",
            Icon::ChevronDown => "chevron-down",
            Icon::ChevronRight => "chevron-right",
            Icon::Close => "close",
            Icon::Check => "check",
            Icon::AlignLeft => "align-left",
            Icon::AlignCenterH => "align-center-h",
            Icon::AlignRight => "align-right",
            Icon::AlignTop => "align-top",
            Icon::AlignMiddleV => "align-middle-v",
            Icon::AlignBottom => "align-bottom",
            Icon::DistributeH => "distribute-h",
            Icon::SelectNew => "select-new",
            Icon::SelectAdd => "select-add",
            Icon::SelectSubtract => "select-subtract",
            Icon::SelectIntersect => "select-intersect",
            Icon::TextAlignLeft => "text-align-left",
            Icon::TextAlignCenter => "text-align-center",
            Icon::TextAlignRight => "text-align-right",
            Icon::Airbrush => "airbrush",
            Icon::Pressure => "pressure",
            Icon::CollapsePanels => "collapse-panels",
            Icon::ClipToLayer => "clip-to-layer",
            Icon::Reset => "reset",
        }
    }
}


const RASTER: u32 = 64;

#[derive(Clone)]
pub struct IconSet {
    textures: Vec<(Icon, TextureHandle)>,
}

impl IconSet {
    pub fn load(ctx: &egui::Context) -> Self {
        let mut textures = Vec::new();
        for icon in Icon::ALL {
            if let Some(rgba) = rasterize(icon.svg(), RASTER) {
                let color = egui::ColorImage::from_rgba_unmultiplied([RASTER as usize, RASTER as usize], &rgba);
                let handle = ctx.load_texture(icon.key(), color, TextureOptions::LINEAR);
                textures.push((icon, handle));
            }
        }
        Self { textures }
    }

    pub fn texture(&self, icon: Icon) -> Option<&TextureHandle> {
        self.textures.iter().find(|(k, _)| *k == icon).map(|(_, t)| t)
    }

    pub fn loaded_count(&self) -> usize {
        self.textures.len()
    }

    pub fn show(&self, ui: &mut egui::Ui, icon: Icon, size: f32, tint: Color32) {
        if let Some(tex) = self.texture(icon) {
            ui.add(egui::Image::new((tex.id(), Vec2::splat(size))).tint(tint));
        } else {
            ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
        }
    }

    pub fn paint(&self, painter: &egui::Painter, icon: Icon, rect: egui::Rect, tint: Color32) {
        if let Some(tex) = self.texture(icon) {
            painter.image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                tint,
            );
        }
    }
}

/// Rasterize one approved SVG to straight RGBA. `currentColor` is resolved to white so the UI can tint it.
pub fn rasterize(svg: &str, size: u32) -> Option<Vec<u8>> {
    let painted = svg.replace("currentColor", "#ffffff");
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(&painted, &opt).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)?;
    let scale = size as f32 / tree.size().width().max(1.0);
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for px in pixmap.pixels() {
        let c = px.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sixty_eight_icons_rasterize_with_visible_coverage() {
        assert_eq!(Icon::ALL.len(), 68);
        let mut ids = Vec::new();
        for icon in Icon::ALL {
            ids.push(icon.id());
            let rgba = rasterize(icon.svg(), 40).expect(icon.id());
            let covered = rgba.chunks_exact(4).filter(|p| p[3] > 12).count();
            assert!(covered > 8, "{} produced too little coverage ({covered})", icon.id());
        }
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 68);
    }
}
