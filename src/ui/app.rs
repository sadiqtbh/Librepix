// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use crate::engine::adjust::Adjustment;
use crate::engine::blend::BlendMode;
use crate::engine::brush::BrushSettings;
use crate::engine::color::Rgba;
use crate::engine::document::Document;
use crate::engine::filters::Filter;
use crate::engine::history::History;
use crate::engine::layer::LayerKind;
use crate::engine::raster::Raster;
use crate::engine::selection::Selection;
use crate::engine::shapes::{ShapeKind, ShapeLayer};
use crate::engine::alpine::build_alpine_dusk;
use crate::engine::showcase::build_showcase;
use crate::engine::styles::DropShadow;
use crate::engine::text::{TextAlign, TextLayer};
use crate::io::{export_flat, open_document, save_document};
use crate::prefs::Prefs;
use crate::ui::icons::{Icon, IconSet};
use crate::ui::studio::{self, CurveChannel};
use eframe::egui::{
    self, Color32, ColorImage, Key, PointerButton, Pos2, Rect, Sense, TextureHandle, TextureOptions,
    Vec2,
};
use std::path::PathBuf;

const MORE_APPS: &[(&str, &str, &str)] = &[
    ("TypeGrid", "https://www.typegrid.site", "Offline notes"),
    ("Docklume", "https://docklume.click", "Windows 11 dock"),
    ("OneAppDock", "https://oneappdock.com", "Single-app dock"),
    ("DeskInbox", "https://deskinbox.online", "Desktop inbox"),
    ("LayerCraft", "https://www.layercraft.pics", "Photo editor"),
    ("NoTrace Files", "https://notracefiles.app", "Private files"),
    ("OVPNix", "https://ovpnix.xyz", "VPN client"),
    ("LibrePDF", "https://librepdf.sadiqtbh.app", "PDF workspace"),
    ("GrizzlyProxy", "https://grizzlyproxy.ovpnix.xyz", "Proxy utility"),
    ("PlaceShift", "https://sadiqtbh.dev/apps/placeshift", "Window placement"),
    ("MailPulse", "https://mailpulse.sadiqtbh.dev", "Mail utility"),
    ("OpenDeviceMirror", "https://opendevicemirror.online", "Device mirror"),
    ("WipeVault", "https://wipevault.pro", "Secure wipe"),
    ("Winlume", "https://sadiqtbh.dev", "Windows tune-up"),
    ("Tools by Sadiq", "https://tools.sadiqtbh.dev", "Free tools"),
    ("Sadiq UI", "https://ui.sadiqtbh.dev", "Interface kit"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    Move,
    RectSelect,
    EllipseSelect,
    Lasso,
    Wand,
    Crop,
    Eyedropper,
    Brush,
    Pencil,
    Eraser,
    Clone,
    Gradient,
    Fill,
    Text,
    RectShape,
    EllipseShape,
    LineShape,
    Hand,
    Zoom,
    Pen,
    SpotHeal,
    PolyLasso,
}

impl Tool {
    fn label(self) -> &'static str {
        match self {
            Tool::Move => "Move",
            Tool::RectSelect => "Marquee",
            Tool::EllipseSelect => "Ellipse",
            Tool::Lasso => "Lasso",
            Tool::Wand => "Wand",
            Tool::Crop => "Crop",
            Tool::Eyedropper => "Dropper",
            Tool::Brush => "Brush",
            Tool::Pencil => "Pencil",
            Tool::Eraser => "Eraser",
            Tool::Clone => "Clone",
            Tool::Gradient => "Gradient",
            Tool::Fill => "Fill",
            Tool::Text => "Type",
            Tool::RectShape => "Rect",
            Tool::EllipseShape => "Oval",
            Tool::LineShape => "Line",
            Tool::Hand => "Hand",
            Tool::Zoom => "Zoom",
            Tool::Pen => "Pen",
            Tool::SpotHeal => "Spot Healing",
            Tool::PolyLasso => "Polygonal Lasso",
        }
    }
    fn shortcut(self) -> &'static str {
        match self {
            Tool::Move => "V",
            Tool::RectSelect => "M",
            Tool::EllipseSelect => "Shift+M",
            Tool::Lasso => "L",
            Tool::Wand => "W",
            Tool::Crop => "C",
            Tool::Eyedropper => "I",
            Tool::Brush => "B",
            Tool::Pencil => "N",
            Tool::Eraser => "E",
            Tool::Clone => "S",
            Tool::Gradient => "G",
            Tool::Fill => "K",
            Tool::Text => "T",
            Tool::RectShape => "U",
            Tool::EllipseShape => "Shift+U",
            Tool::LineShape => "Shift+L",
            Tool::Hand => "H",
            Tool::Zoom => "Z",
            Tool::Pen => "P",
            Tool::SpotHeal => "J",
            Tool::PolyLasso => "Shift+L",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Tool::Move => Icon::Move,
            Tool::RectSelect | Tool::EllipseSelect => Icon::Marquee,
            Tool::Lasso => Icon::Lasso,
            Tool::Wand => Icon::Wand,
            Tool::Crop => Icon::Crop,
            Tool::Eyedropper => Icon::Dropper,
            Tool::Brush | Tool::Pencil => Icon::Brush,
            Tool::Eraser => Icon::Eraser,
            Tool::Clone => Icon::Clone,
            Tool::Gradient | Tool::Fill => Icon::Gradient,
            Tool::Text => Icon::Type,
            Tool::RectShape | Tool::EllipseShape | Tool::LineShape => Icon::Shape,
            Tool::Hand => Icon::Hand,
            Tool::Zoom => Icon::Zoom,
            Tool::Pen => Icon::Pen,
            Tool::SpotHeal => Icon::SpotHealing,
            Tool::PolyLasso => Icon::Lasso,
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Tool::Move => "Drag to move the selected layer",
            Tool::RectSelect | Tool::EllipseSelect => "Drag to make a rectangular selection",
            Tool::Lasso => "Drag to draw a freehand selection",
            Tool::Wand => "Click to select similar colors",
            Tool::Crop => "Drag to set the crop area",
            Tool::Eyedropper => "Click the image to sample a foreground color",
            Tool::SpotHeal => "Paint over a blemish to heal it",
            Tool::Brush | Tool::Pencil => "Paint on the selected layer with the foreground color",
            Tool::Clone => "Alt-click to set the source, then paint",
            Tool::Eraser => "Erase pixels on the selected layer",
            Tool::Gradient | Tool::Fill => "Drag to add a gradient",
            Tool::Pen => "Click to place anchor points",
            Tool::Text => "Click to add a type layer",
            Tool::RectShape | Tool::EllipseShape | Tool::LineShape => "Drag to draw a shape layer",
            Tool::Hand => "Drag to pan the view",
            Tool::Zoom => "Click to zoom in · Alt-click to zoom out",
            Tool::PolyLasso => "Click to place polygon corners · Enter to close",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PanelTab {
    Layers,
    Adjust,
    History,
    Color,
}

enum Dialog {
    None,
    New,
    About,
    Prefs,
    ImageSize,
    CanvasSize,
    Export,
    Filter,
    AdjustDirect,
    Text,
    Shortcuts,
    Unsaved { action: PendingAction },
    Error(String),
}

#[derive(Clone, Copy)]
enum PendingAction {
    New,
    Open,
    CloseDoc,
    Quit,
}

pub struct LibrePixApp {
    prefs: Prefs,
    doc: Option<Document>,
    history: Option<History>,
    tool: Tool,
    brush: BrushSettings,
    wand_tolerance: f32,
    fill_tolerance: f32,
    zoom: f32,
    pan: Vec2,
    tab: PanelTab,
    dialog: Dialog,
    status: String,
    canvas_tex: Option<TextureHandle>,
    icon_tex: Option<TextureHandle>,
    wordmark_tex: Option<TextureHandle>,
    icons: IconSet,
    canvas_gen: u64,
    painted_gen: u64,
    drag_start: Option<(f32, f32)>,
    last_paint: Option<(f32, f32)>,
    lasso_pts: Vec<(i32, i32)>,
    crop_rect: Option<(i32, i32, i32, i32)>,
    clone_source: Option<(f32, f32)>,
    clone_snapshot: Option<Raster>,
    space_pan: bool,
    new_w: u32,
    new_h: u32,
    new_bg: Color32,
    size_w: u32,
    size_h: u32,
    export_quality: u8,
    export_scale: f32,
    filter: Filter,
    direct_adj: Adjustment,
    text_draft: TextLayer,
    swatches: Vec<Rgba>,
    pending_quit: bool,
    jpeg_quality: u8,
    cursor: Option<(f32, f32)>,
    show_color: bool,
    show_adjust: bool,
    show_layers: bool,
    show_history: bool,
    curve_channel: CurveChannel,
    transform_on: bool,
    paint_mask: bool,
    feather: f32,
    wand_contiguous: bool,
    crop_aspect: f32,
    shape_radius: f32,
    shape_stroke: f32,
    hist_cache: Option<([u32; 256], [u32; 256], [u32; 256], [u32; 256])>,
    hist_gen: u64,
    thumbs: Vec<(u64, TextureHandle, Option<TextureHandle>)>,
    thumb_gen: u64,
    nav_tex: Option<TextureHandle>,
    sessions: Vec<DocSession>,
    pen_pts: Vec<(f32, f32)>,
    ants: f32,
    quick_mask: bool,
    screen_mode: bool,
    auto_select: bool,
    anti_alias: bool,
    marquee_style: String,
    dock_props: bool,
    nav_tab: u8,
    layers_tab: u8,
    kind_filter: u8,
    clip_below: bool,
    style_open: bool,
    style_page: u8,
    style_draft: crate::engine::styles::LayerStyles,
    style_preview: bool,
    effects_open: Vec<u64>,
    sel_mode: u8,
    adj_tab: u8,
    airbrush: bool,
    pressure: bool,
    zoom_out: bool,
    panels_collapsed: bool,
    screen_cycle: u8,
    brush_flow: f32,
    brush_smooth: f32,
    export_format: String,
    gradient_kind: u8,
    gradient_transparent: bool,
    sample_radius: i32,
    poly_pts: Vec<(i32, i32)>,
    guides: Vec<(bool, f32)>,
    channel_view: u8,
    pixel_grid: bool,
    crop_straighten: f32,
}

struct DocSession {
    doc: Document,
    history: History,
    zoom: f32,
    pan: Vec2,
}

impl LibrePixApp {
    pub fn new(cc: &eframe::CreationContext<'_>, open_path: Option<PathBuf>) -> Self {
        let prefs = Prefs::load();
        crate::ui::theme::apply(&cc.egui_ctx, prefs.dark_theme);
        let icon_tex = load_brand_texture(&cc.egui_ctx, "librepix-icon", include_bytes!("../../assets/brand/librepix-icon-256.png"));
        let wordmark_tex = load_brand_texture(&cc.egui_ctx, "librepix-wordmark", include_bytes!("../../assets/brand/librepix-wordmark-dark.png"));
        let mut app = Self {
            new_w: prefs.default_width,
            new_h: prefs.default_height,
            prefs,
            doc: None,
            history: None,
            tool: Tool::Brush,
            brush: BrushSettings::default(),
            wand_tolerance: 32.0,
            fill_tolerance: 24.0,
            zoom: 1.0,
            pan: Vec2::ZERO,
            tab: PanelTab::Layers,
            dialog: Dialog::None,
            status: "Create a document or open an image to begin.".into(),
            canvas_tex: None,
            icon_tex,
            wordmark_tex,
            icons: IconSet::load(&cc.egui_ctx),
            canvas_gen: 0,
            painted_gen: 1,
            drag_start: None,
            last_paint: None,
            lasso_pts: Vec::new(),
            crop_rect: None,
            clone_source: None,
            clone_snapshot: None,
            space_pan: false,
            new_bg: Color32::WHITE,
            size_w: 1280,
            size_h: 800,
            export_quality: 90,
            export_scale: 1.0,
            filter: Filter::GaussianBlur { radius: 4.0 },
            direct_adj: Adjustment::default_brightness(),
            text_draft: TextLayer::default(),
            swatches: vec![
                Rgba::BLACK,
                Rgba::WHITE,
                Rgba::new(46, 196, 182, 255),
                Rgba::new(232, 148, 90, 255),
                Rgba::new(220, 68, 80, 255),
                Rgba::new(64, 120, 220, 255),
                Rgba::new(240, 200, 70, 255),
                Rgba::new(120, 80, 180, 255),
            ],
            pending_quit: false,
            jpeg_quality: 90,
            cursor: None,
            show_color: true,
            show_adjust: true,
            show_layers: true,
            show_history: false,
            curve_channel: CurveChannel::Rgb,
            transform_on: false,
            paint_mask: false,
            feather: 0.0,
            wand_contiguous: true,
            crop_aspect: 0.0,
            shape_radius: 16.0,
            shape_stroke: 2.0,
            hist_cache: None,
            hist_gen: 0,
            thumbs: Vec::new(),
            thumb_gen: 0,
            nav_tex: None,
            sessions: Vec::new(),
            pen_pts: Vec::new(),
            ants: 0.0,
            quick_mask: false,
            screen_mode: false,
            auto_select: true,
            anti_alias: true,
            marquee_style: "Normal".into(),
            dock_props: true,
            nav_tab: 1,
            layers_tab: 0,
            kind_filter: 0,
            clip_below: false,
            style_open: false,
            style_page: 8,
            style_draft: crate::engine::styles::LayerStyles::default(),
            style_preview: true,
            effects_open: Vec::new(),
            sel_mode: 0,
            adj_tab: 0,
            airbrush: false,
            pressure: false,
            zoom_out: false,
            panels_collapsed: false,
            screen_cycle: 0,
            brush_flow: 1.0,
            brush_smooth: 0.1,
            export_format: "png".into(),
            gradient_kind: 0,
            gradient_transparent: false,
            sample_radius: 0,
            poly_pts: Vec::new(),
            guides: Vec::new(),
            channel_view: 0,
            pixel_grid: true,
            crop_straighten: 0.0,
        };
        if let Some(path) = open_path {
            app.open_path(path);
        }
        app
    }

    fn set_error(&mut self, err: impl ToString) {
        let msg = err.to_string();
        self.status = msg.clone();
        self.dialog = Dialog::Error(msg);
    }

    fn mark_dirty_view(&mut self) {
        self.painted_gen = self.painted_gen.wrapping_add(1);
    }

    fn commit(&mut self, label: &str) {
        if let (Some(doc), Some(history)) = (self.doc.as_ref(), self.history.as_mut()) {
            history.push(label, doc.clone());
        }
        self.mark_dirty_view();
    }

    fn with_doc<F: FnOnce(&mut Document) -> crate::LpResult<()>>(&mut self, label: &str, f: F) {
        let Some(doc) = self.doc.as_mut() else {
            self.set_error("Open or create a document first.");
            return;
        };
        match f(doc) {
            Ok(()) => {
                self.status = label.to_string();
                self.commit(label);
            }
            Err(err) => self.set_error(err),
        }
    }

    fn open_path(&mut self, path: PathBuf) {
        match open_document(&path) {
            Ok(doc) => {
                self.prefs.remember(&path.to_string_lossy());
                let _ = self.prefs.save();
                self.size_w = doc.width;
                self.size_h = doc.height;
                self.history = Some(History::new(doc.clone(), self.prefs.history_limit));
                self.status = format!("Opened {}", path.display());
                self.doc = Some(doc);
                self.zoom = 1.0;
                self.pan = Vec2::ZERO;
                self.mark_dirty_view();
            }
            Err(err) => self.set_error(err),
        }
    }

    fn request_new(&mut self) {
        if self.doc.as_ref().map(|d| d.dirty).unwrap_or(false) {
            self.dialog = Dialog::Unsaved { action: PendingAction::New };
        } else {
            self.dialog = Dialog::New;
        }
    }

    fn request_open(&mut self) {
        if self.doc.as_ref().map(|d| d.dirty).unwrap_or(false) {
            self.dialog = Dialog::Unsaved { action: PendingAction::Open };
        } else {
            self.pick_open();
        }
    }

    fn pick_open(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "LibrePix and images",
                &["lpx", "psd", "png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"],
            )
            .pick_file()
        {
            self.open_path(path);
        }
    }

    fn create_document(&mut self) {
        let bg = Rgba::new(self.new_bg.r(), self.new_bg.g(), self.new_bg.b(), 255);
        match Document::new(self.new_w, self.new_h, bg) {
            Ok(doc) => {
                self.size_w = doc.width;
                self.size_h = doc.height;
                self.history = Some(History::new(doc.clone(), self.prefs.history_limit));
                self.doc = Some(doc);
                self.status = format!("New document {}×{}", self.new_w, self.new_h);
                self.dialog = Dialog::None;
                self.zoom = 1.0;
                self.pan = Vec2::ZERO;
                self.mark_dirty_view();
            }
            Err(err) => self.set_error(err),
        }
    }

    fn save(&mut self, save_as: bool) {
        let Some(doc) = self.doc.as_ref() else {
            self.set_error("There is no document to save.");
            return;
        };
        let path = if save_as || doc.path.is_none() {
            rfd::FileDialog::new()
                .add_filter("LibrePix project", &["lpx"])
                .add_filter("PSD", &["psd"])
                .add_filter("PNG", &["png"])
                .add_filter("JPEG", &["jpg", "jpeg"])
                .add_filter("WebP", &["webp"])
                .add_filter("BMP", &["bmp"])
                .add_filter("TIFF", &["tif", "tiff"])
                .set_file_name("untitled.lpx")
                .save_file()
        } else {
            doc.path.clone()
        };
        let Some(path) = path else { return };
        match save_document(doc, &path, self.jpeg_quality) {
            Ok(()) => {
                if let Some(doc) = self.doc.as_mut() {
                    doc.path = Some(path.clone());
                    doc.dirty = false;
                    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                        doc.title = stem.to_string();
                    }
                }
                self.prefs.remember(&path.to_string_lossy());
                let _ = self.prefs.save();
                self.status = format!("Saved {}", path.display());
            }
            Err(err) => self.set_error(err),
        }
    }

    fn undo(&mut self) {
        if let Some(history) = self.history.as_mut() {
            if let Some(doc) = history.undo() {
                self.doc = Some(doc);
                self.status = "Undo".into();
                self.mark_dirty_view();
            }
        }
    }

    fn redo(&mut self) {
        if let Some(history) = self.history.as_mut() {
            if let Some(doc) = history.redo() {
                self.doc = Some(doc);
                self.status = "Redo".into();
                self.mark_dirty_view();
            }
        }
    }

    fn refresh_texture(&mut self, ctx: &egui::Context) {
        if self.canvas_gen == self.painted_gen {
            return;
        }
        let Some(doc) = self.doc.as_ref() else {
            self.canvas_tex = None;
            return;
        };
        let preview = if self.style_open && self.style_preview {
            let mut styled = doc.clone();
            styled.active_layer_mut().styles = self.style_draft.clone();
            styled.composite()
        } else {
            doc.composite()
        };
        match preview {
            Ok(mut raster) => {
                if self.channel_view > 0 {
                    for px in raster.pixels.chunks_exact_mut(4) {
                        match self.channel_view {
                            1 => { px[1] = px[0]; px[2] = px[0]; }
                            2 => { px[0] = px[1]; px[2] = px[1]; }
                            3 => { px[0] = px[2]; px[1] = px[2]; }
                            4 => { px[0] = px[3]; px[1] = px[3]; px[2] = px[3]; }
                            _ => {}
                        }
                    }
                }
                let image = ColorImage::from_rgba_unmultiplied(
                    [raster.width as usize, raster.height as usize],
                    &raster.pixels,
                );
                self.canvas_tex = Some(ctx.load_texture("librepix-canvas", image, TextureOptions::NEAREST));
                self.canvas_gen = self.painted_gen;
            }
            Err(err) => self.set_error(err),
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut cmd = None;
        ctx.input(|i| {
            self.space_pan = i.key_down(Key::Space);
            let ctrl = i.modifiers.command || i.modifiers.ctrl;
            if ctrl && i.key_pressed(Key::N) { cmd = Some("new"); }
            if ctrl && i.key_pressed(Key::O) { cmd = Some("open"); }
            if ctrl && i.key_pressed(Key::S) && i.modifiers.shift { cmd = Some("saveas"); }
            else if ctrl && i.key_pressed(Key::S) { cmd = Some("save"); }
            if ctrl && i.key_pressed(Key::Z) && i.modifiers.shift { cmd = Some("redo"); }
            else if ctrl && i.key_pressed(Key::Z) { cmd = Some("undo"); }
            if ctrl && i.key_pressed(Key::Y) { cmd = Some("redo"); }
            if ctrl && i.key_pressed(Key::A) { cmd = Some("selectall"); }
            if ctrl && i.key_pressed(Key::D) { cmd = Some("deselect"); }
            if ctrl && i.modifiers.shift && i.key_pressed(Key::I) { cmd = Some("invert"); }
            if ctrl && i.key_pressed(Key::J) { cmd = Some("dup"); }
            if ctrl && i.key_pressed(Key::T) { cmd = Some("transform"); }
            if ctrl && i.key_pressed(Key::E) && i.modifiers.shift { cmd = Some("flatten"); }
            else if ctrl && i.key_pressed(Key::E) { cmd = Some("merge"); }
            if ctrl && i.key_pressed(Key::Equals) { cmd = Some("zoomin"); }
            if ctrl && i.key_pressed(Key::Minus) { cmd = Some("zoomout"); }
            if ctrl && i.key_pressed(Key::Num0) { cmd = Some("fit"); }
            if ctrl && i.key_pressed(Key::Num1) { cmd = Some("zoom100"); }
            if !ctrl {
                if i.key_pressed(Key::V) { self.tool = Tool::Move; }
                if i.key_pressed(Key::M) && i.modifiers.shift { self.tool = Tool::EllipseSelect; }
                else if i.key_pressed(Key::M) { self.tool = Tool::RectSelect; }
                if i.key_pressed(Key::L) && i.modifiers.shift { self.tool = Tool::PolyLasso; }
                else if i.key_pressed(Key::L) { self.tool = Tool::Lasso; }
                if i.key_pressed(Key::Enter) && self.tool == Tool::PolyLasso && self.poly_pts.len() >= 3 {
                    if let Some(doc) = self.doc.as_mut() {
                        let sel = Selection::polygon(doc.width, doc.height, &self.poly_pts);
                        apply_selection_mode(doc, sel, self.sel_mode);
                        self.poly_pts.clear();
                        self.mark_dirty_view();
                    }
                }
                if i.key_pressed(Key::W) { self.tool = Tool::Wand; }
                if i.key_pressed(Key::C) { self.tool = Tool::Crop; }
                if i.key_pressed(Key::I) { self.tool = Tool::Eyedropper; }
                if i.key_pressed(Key::B) { self.tool = Tool::Brush; }
                if i.key_pressed(Key::N) { self.tool = Tool::Pencil; }
                if i.key_pressed(Key::E) { self.tool = Tool::Eraser; }
                if i.key_pressed(Key::S) { self.tool = Tool::Clone; }
                if i.key_pressed(Key::G) { self.tool = Tool::Gradient; }
                if i.key_pressed(Key::K) { self.tool = Tool::Fill; }
                if i.key_pressed(Key::T) { self.tool = Tool::Text; }
                if i.key_pressed(Key::U) && i.modifiers.shift { self.tool = Tool::EllipseShape; }
                else if i.key_pressed(Key::U) { self.tool = Tool::RectShape; }
                if i.key_pressed(Key::H) { self.tool = Tool::Hand; }
                if i.key_pressed(Key::Z) { self.tool = Tool::Zoom; }
                if i.key_pressed(Key::P) { self.tool = Tool::Pen; }
                if i.key_pressed(Key::J) { self.tool = Tool::SpotHeal; }
                if i.key_pressed(Key::F) { self.screen_cycle = (self.screen_cycle + 1) % 3; }
                if i.key_pressed(Key::Q) { self.quick_mask = !self.quick_mask; self.paint_mask = self.quick_mask; }
                if i.key_pressed(Key::X) {
                    if let Some(doc) = self.doc.as_mut() {
                        std::mem::swap(&mut doc.fg, &mut doc.bg);
                    }
                }
                if i.key_pressed(Key::D) {
                    if let Some(doc) = self.doc.as_mut() {
                        doc.fg = Rgba::BLACK;
                        doc.bg = Rgba::WHITE;
                    }
                }
                if i.key_pressed(Key::OpenBracket) {
                    self.brush.size = (self.brush.size - 2.0).max(1.0);
                }
                if i.key_pressed(Key::CloseBracket) {
                    self.brush.size = (self.brush.size + 2.0).min(400.0);
                }
                if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                    cmd = Some("clear");
                }
            }
        });
        match cmd {
            Some("new") => self.request_new(),
            Some("open") => self.request_open(),
            Some("save") => self.save(false),
            Some("saveas") => self.save(true),
            Some("undo") => self.undo(),
            Some("redo") => self.redo(),
            Some("selectall") => self.with_doc("Select all", |d| { d.select_all(); Ok(()) }),
            Some("deselect") => self.with_doc("Deselect", |d| { d.deselect(); Ok(()) }),
            Some("invert") => self.with_doc("Invert selection", |d| { d.invert_selection(); Ok(()) }),
            Some("dup") => self.with_doc("Duplicate layer", |d| d.duplicate_active()),
            Some("merge") => self.with_doc("Merge down", |d| d.merge_down()),
            Some("flatten") => self.with_doc("Flatten", |d| d.flatten()),
            Some("zoomin") => self.zoom = (self.zoom * 1.25).min(32.0),
            Some("zoomout") => self.zoom = (self.zoom / 1.25).max(0.05),
            Some("zoom100") => { self.zoom = 1.0; self.pan = Vec2::ZERO; }
            Some("fit") => self.zoom = 0.0, // resolved in canvas draw
            Some("clear") => self.with_doc("Clear", |d| d.clear_selection_pixels()),
            Some("transform") => {
                self.transform_on = !self.transform_on;
                self.status = if self.transform_on { "Free Transform".into() } else { "Transform applied".into() };
            }
            _ => {}
        }
    }

    pub fn open_studio_demo(&mut self) {
        let _ = build_showcase;
        match build_alpine_dusk() {
            Ok(doc) => {
                self.prefs.show_rulers = true;
                self.size_w = doc.width;
                self.size_h = doc.height;
                self.history = Some(History::new(doc.clone(), self.prefs.history_limit));
                if let Some(layer) = doc.layers.iter().find(|l| l.name == "ALPINE DUSK") {
                    self.effects_open.push(layer.id);
                }
                self.doc = Some(doc);
                self.tool = Tool::Move;
                self.zoom = 0.0;
                self.pan = Vec2::ZERO;
                self.show_color = false;
                self.show_adjust = true;
                self.show_layers = true;
                self.show_history = false;
                self.adj_tab = 0;
                self.nav_tab = 0;
                self.layers_tab = 0;
                self.status = "Studio composition".into();
                self.mark_dirty_view();
            }
            Err(err) => self.set_error(err),
        }
    }

    pub fn show_about_dialog(&mut self) {
        self.dialog = Dialog::About;
    }

    pub fn show_layer_style_dialog(&mut self) {
        if let Some(doc) = &self.doc {
            if let Some(i) = doc.layers.iter().position(|l| l.name == "ALPINE DUSK" || l.name == "Title") {
                self.doc.as_mut().unwrap().active = i;
            }
            self.style_draft = self.doc.as_ref().unwrap().active_layer().styles.clone();
            if self.style_draft.drop_shadow.is_none() {
                self.style_draft.drop_shadow = Some(crate::engine::styles::DropShadow {
                    color: [11, 6, 24, 255],
                    opacity: 0.65,
                    angle: 120.0,
                    distance: 14.0,
                    size: 18.0,
                    spread: 4.0,
                    contour: "Linear".into(),
                    blend: "Multiply".into(),
                });
            }
            if self.style_draft.stroke.is_none() {
                self.style_draft.stroke = Some(crate::engine::styles::StrokeStyle {
                    color: [42, 26, 74, 255],
                    size: 4.0,
                    opacity: 1.0,
                });
            }
            if self.style_draft.outer_glow.is_none() {
                self.style_draft.outer_glow = Some(crate::engine::styles::OuterGlow {
                    color: [255, 154, 114, 255],
                    opacity: 0.70,
                    size: 34.0,
                    spread: 8.0,
                    range: 50.0,
                    blend: "Screen".into(),
                });
            }
            self.style_page = 8;
            self.style_preview = true;
            self.style_open = true;
            self.dock_props = true;
        }
    }

    pub fn show_history_panel(&mut self) {
        self.tab = PanelTab::History;
    }

    pub fn show_export_dialog(&mut self) {
        self.dialog = Dialog::Export;
    }
}

impl eframe::App for LibrePixApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::ui::theme::apply(ctx, self.prefs.dark_theme);
        self.handle_shortcuts(ctx);
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped.into_iter().find_map(|f| f.path) {
            self.open_path(file);
        }
        self.refresh_texture(ctx);

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.doc.as_ref().map(|d| d.dirty).unwrap_or(false) && !self.pending_quit {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.dialog = Dialog::Unsaved { action: PendingAction::Quit };
            }
        }

        self.ants = (self.ants + ctx.input(|i| i.stable_dt) * 18.0) % 16.0;
        if self.doc.as_ref().and_then(|d| d.selection.as_ref()).is_some() || self.tool == Tool::Brush || self.tool == Tool::Eraser {
            ctx.request_repaint();
        }
        if self.screen_cycle < 2 {
            egui::TopBottomPanel::top("menu").exact_height(30.0).show(ctx, |ui| self.menu_bar(ui));
        }
        if self.screen_cycle < 2 {
            egui::TopBottomPanel::top("options").exact_height(38.0).show(ctx, |ui| self.options_bar(ui));
        }
        if self.screen_cycle == 0 {
            egui::TopBottomPanel::top("tabs").exact_height(30.0).show(ctx, |ui| self.doc_tabs(ui));
        }
        if self.screen_cycle == 0 {
            egui::TopBottomPanel::bottom("status").exact_height(24.0).show(ctx, |ui| self.status_bar(ui));
            egui::SidePanel::left("tools").resizable(false).exact_width(68.0).show(ctx, |ui| self.tool_rail(ui));
            if !self.panels_collapsed {
                egui::SidePanel::right("dock").resizable(false).exact_width(356.0).show(ctx, |ui| self.right_dock(ui));
            }
        }
        egui::CentralPanel::default().show(ctx, |ui| self.canvas(ui));
        self.dialogs(ctx);
        self.layer_style_dialog(ctx);
    }
}

impl LibrePixApp {
    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::MENU);
        egui::menu::bar(ui, |ui| {
            if let Some(tex) = &self.icon_tex {
                ui.add(egui::Image::new((tex.id(), Vec2::splat(20.0))));
            }
            ui.menu_button("File", |ui| {
                if ui.button("New…    Ctrl+N").clicked() { ui.close_menu(); self.request_new(); }
                if ui.button("Open…    Ctrl+O").clicked() { ui.close_menu(); self.request_open(); }
                ui.menu_button("Open Recent", |ui| {
                    if self.prefs.recent.is_empty() {
                        ui.label("No recent files");
                    }
                    let recent = self.prefs.recent.clone();
                    for path in recent {
                        if ui.button(&path).clicked() {
                            ui.close_menu();
                            self.open_path(PathBuf::from(path));
                        }
                    }
                });
                if ui.button("Save    Ctrl+S").clicked() { ui.close_menu(); self.save(false); }
                if ui.button("Save As…    Ctrl+Shift+S").clicked() { ui.close_menu(); self.save(true); }
                if ui.button("Export As…").clicked() { ui.close_menu(); self.dialog = Dialog::Export; }
                if ui.button("Quick Export PNG").clicked() {
                    ui.close_menu();
                    self.quick_export_png();
                }
                ui.separator();
                if ui.button("Close Document").clicked() {
                    ui.close_menu();
                    if self.doc.as_ref().map(|d| d.dirty).unwrap_or(false) {
                        self.dialog = Dialog::Unsaved { action: PendingAction::CloseDoc };
                    } else {
                        self.doc = None;
                        self.history = None;
                    }
                }
                if ui.button("Quit").clicked() {
                    ui.close_menu();
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui.button("Undo    Ctrl+Z").clicked() { ui.close_menu(); self.undo(); }
                if ui.button("Redo    Ctrl+Shift+Z").clicked() { ui.close_menu(); self.redo(); }
                ui.separator();
                if ui.button("Fill with Foreground").clicked() {
                    ui.close_menu();
                    let fg = self.doc.as_ref().map(|d| d.fg).unwrap_or(Rgba::BLACK);
                    self.with_doc("Fill", |d| d.fill_selection_or_layer(fg));
                }
                if ui.button("Fill with Background").clicked() {
                    ui.close_menu();
                    let bg = self.doc.as_ref().map(|d| d.bg).unwrap_or(Rgba::WHITE);
                    self.with_doc("Fill", |d| d.fill_selection_or_layer(bg));
                }
                if ui.button("Clear Selection    Del").clicked() {
                    ui.close_menu();
                    self.with_doc("Clear", |d| d.clear_selection_pixels());
                }
                ui.separator();
                if ui.button("Free Transform…").clicked() {
                    ui.close_menu();
                    self.with_doc("Transform", |d| d.transform_active(1.0, 0.0));
                    self.status = "Use Image › Transform to scale or rotate the active layer.".into();
                }
                if ui.button("Preferences…").clicked() { ui.close_menu(); self.dialog = Dialog::Prefs; }
            });
            ui.menu_button("Image", |ui| {
                if ui.button("Image Size…").clicked() {
                    ui.close_menu();
                    if let Some(doc) = &self.doc { self.size_w = doc.width; self.size_h = doc.height; }
                    self.dialog = Dialog::ImageSize;
                }
                if ui.button("Canvas Size…").clicked() {
                    ui.close_menu();
                    if let Some(doc) = &self.doc { self.size_w = doc.width; self.size_h = doc.height; }
                    self.dialog = Dialog::CanvasSize;
                }
                if ui.button("Crop to Selection").clicked() {
                    ui.close_menu();
                    self.with_doc("Crop", |d| d.crop_to_selection());
                }
                if ui.button("Trim Transparent Pixels").clicked() {
                    ui.close_menu();
                    self.with_doc("Trim", |d| d.trim_transparent());
                }
                ui.separator();
                if ui.button("Rotate 90° Clockwise").clicked() {
                    ui.close_menu();
                    self.with_doc("Rotate 90°", |d| d.rotate_90());
                }
                if ui.button("Flip Horizontal").clicked() {
                    ui.close_menu();
                    self.with_doc("Flip horizontal", |d| { d.flip_horizontal(); Ok(()) });
                }
                if ui.button("Flip Vertical").clicked() {
                    ui.close_menu();
                    self.with_doc("Flip vertical", |d| { d.flip_vertical(); Ok(()) });
                }
                ui.separator();
                ui.menu_button("Adjustments", |ui| {
                    if ui.button("Brightness/Contrast…").clicked() {
                        self.direct_adj = Adjustment::default_brightness();
                        self.dialog = Dialog::AdjustDirect;
                        ui.close_menu();
                    }
                    if ui.button("Levels…").clicked() {
                        self.direct_adj = Adjustment::default_levels();
                        self.dialog = Dialog::AdjustDirect;
                        ui.close_menu();
                    }
                    if ui.button("Curves…").clicked() {
                        self.direct_adj = Adjustment::default_curves();
                        self.dialog = Dialog::AdjustDirect;
                        ui.close_menu();
                    }
                    if ui.button("Hue/Saturation…").clicked() {
                        self.direct_adj = Adjustment::default_hue();
                        self.dialog = Dialog::AdjustDirect;
                        ui.close_menu();
                    }
                    if ui.button("Invert").clicked() {
                        ui.close_menu();
                        self.with_doc("Invert", |d| d.apply_adjustment_direct(&Adjustment::Invert));
                    }
                    if ui.button("Desaturate").clicked() {
                        ui.close_menu();
                        self.with_doc("Desaturate", |d| d.apply_adjustment_direct(&Adjustment::Desaturate));
                    }
                    if ui.button("Auto Contrast").clicked() {
                        ui.close_menu();
                        self.auto_contrast();
                    }
                });
                ui.menu_button("Transform", |ui| {
                    if ui.button("Scale 50%").clicked() {
                        ui.close_menu();
                        self.with_doc("Scale", |d| d.transform_active(0.5, 0.0));
                    }
                    if ui.button("Scale 200%").clicked() {
                        ui.close_menu();
                        self.with_doc("Scale", |d| d.transform_active(2.0, 0.0));
                    }
                    if ui.button("Rotate 15°").clicked() {
                        ui.close_menu();
                        self.with_doc("Rotate", |d| d.transform_active(1.0, 15.0));
                    }
                    if ui.button("Rotate −15°").clicked() {
                        ui.close_menu();
                        self.with_doc("Rotate", |d| d.transform_active(1.0, -15.0));
                    }
                });
            });
            ui.menu_button("Layer", |ui| {
                if ui.button("New Layer").clicked() {
                    ui.close_menu();
                    self.with_doc("New layer", |d| d.add_raster_layer("Layer"));
                }
                if ui.button("New Group").clicked() {
                    ui.close_menu();
                    self.with_doc("New group", |d| { d.add_group(); Ok(()) });
                }
                if ui.button("Duplicate Layer    Ctrl+J").clicked() {
                    ui.close_menu();
                    self.with_doc("Duplicate layer", |d| d.duplicate_active());
                }
                if ui.button("Delete Layer").clicked() {
                    ui.close_menu();
                    self.with_doc("Delete layer", |d| d.delete_active());
                }
                if ui.button("Raise Layer").clicked() {
                    ui.close_menu();
                    self.with_doc("Raise layer", |d| { d.move_active(1); Ok(()) });
                }
                if ui.button("Lower Layer").clicked() {
                    ui.close_menu();
                    self.with_doc("Lower layer", |d| { d.move_active(-1); Ok(()) });
                }
                ui.separator();
                if ui.button("Merge Down    Ctrl+E").clicked() {
                    ui.close_menu();
                    self.with_doc("Merge down", |d| d.merge_down());
                }
                if ui.button("Flatten Image    Ctrl+Shift+E").clicked() {
                    ui.close_menu();
                    self.with_doc("Flatten", |d| d.flatten());
                }
                if ui.button("Rasterize Layer").clicked() {
                    ui.close_menu();
                    self.with_doc("Rasterize", |d| d.rasterize_active());
                }
                ui.separator();
                if ui.button("Layer Mask from Selection").clicked() {
                    ui.close_menu();
                    self.with_doc("Add mask", |d| d.add_mask_from_selection());
                }
                if ui.button("Reveal All Mask").clicked() {
                    ui.close_menu();
                    self.with_doc("Reveal mask", |d| { d.add_reveal_mask(); Ok(()) });
                }
                if ui.button("Invert Mask").clicked() {
                    ui.close_menu();
                    self.with_doc("Invert mask", |d| d.invert_mask());
                }
                if ui.button("Delete Mask").clicked() {
                    ui.close_menu();
                    self.with_doc("Delete mask", |d| { d.delete_mask(); Ok(()) });
                }
                if ui.button("Apply Mask").clicked() {
                    ui.close_menu();
                    self.with_doc("Apply mask", |d| d.apply_mask());
                }
                if ui.button("Disable Mask").clicked() {
                    ui.close_menu();
                    self.with_doc("Toggle mask", |d| d.toggle_mask());
                }
                if ui.button("Clipping Mask").clicked() {
                    ui.close_menu();
                    if let Some(doc) = self.doc.as_mut() {
                        let clip = !doc.active_layer().clip;
                        doc.active_layer_mut().clip = clip;
                        doc.dirty = true;
                        self.mark_dirty_view();
                    }
                }
                ui.separator();
                ui.menu_button("New Adjustment Layer", |ui| {
                    let choices = [
                        Adjustment::default_brightness(),
                        Adjustment::default_levels(),
                        Adjustment::default_curves(),
                        Adjustment::default_hue(),
                        Adjustment::ColorBalance { cyan_red: 0.0, magenta_green: 0.0, yellow_blue: 0.0, shadow_cyan_red: 0.0, highlight_cyan_red: 0.0 },
                        Adjustment::Vibrance { amount: 20.0 },
                        Adjustment::Exposure { exposure: 0.0, offset: 0.0, gamma: 1.0 },
                        Adjustment::BlackWhite { r: 0.3, g: 0.59, b: 0.11 },
                        Adjustment::Invert,
                        Adjustment::Posterize { levels: 6 },
                        Adjustment::Threshold { level: 128 },
                        Adjustment::GradientMap { start: [20, 24, 40], end: [240, 220, 180] },
                        Adjustment::ChannelMixer { rr: 1.0, rg: 0.0, rb: 0.0, gr: 0.0, gg: 1.0, gb: 0.0, br: 0.0, bg: 0.0, bb: 1.0 },
                        Adjustment::PhotoFilter { color: [236, 168, 90], density: 25.0 },
                        Adjustment::Desaturate,
                    ];
                    for adj in choices {
                        if ui.button(adj.label()).clicked() {
                            let label = adj.label().to_string();
                            ui.close_menu();
                            self.with_doc(&label, |d| { d.add_adjustment(adj.clone()); Ok(()) });
                        }
                    }
                });
            });
            ui.menu_button("Select", |ui| {
                if ui.button("All    Ctrl+A").clicked() {
                    ui.close_menu();
                    self.with_doc("Select all", |d| { d.select_all(); Ok(()) });
                }
                if ui.button("Deselect    Ctrl+D").clicked() {
                    ui.close_menu();
                    self.with_doc("Deselect", |d| { d.deselect(); Ok(()) });
                }
                if ui.button("Invert    Ctrl+Shift+I").clicked() {
                    ui.close_menu();
                    self.with_doc("Invert selection", |d| { d.invert_selection(); Ok(()) });
                }
                if ui.button("Feather 4 px").clicked() {
                    ui.close_menu();
                    self.with_doc("Feather", |d| {
                        if let Some(sel) = d.selection.as_mut() { sel.feather(4); d.dirty = true; Ok(()) }
                        else { Err(crate::LpError::EmptySelection) }
                    });
                }
                if ui.button("Expand 4 px").clicked() {
                    ui.close_menu();
                    self.with_doc("Expand", |d| {
                        if let Some(sel) = d.selection.as_mut() { sel.expand(4); d.dirty = true; Ok(()) }
                        else { Err(crate::LpError::EmptySelection) }
                    });
                }
                if ui.button("Contract 4 px").clicked() {
                    ui.close_menu();
                    self.with_doc("Contract", |d| {
                        if let Some(sel) = d.selection.as_mut() { sel.contract(4); d.dirty = true; Ok(()) }
                        else { Err(crate::LpError::EmptySelection) }
                    });
                }
            });
            ui.menu_button("Filter", |ui| {
                let items: &[(&str, Filter)] = &[
                    ("Gaussian Blur…", Filter::GaussianBlur { radius: 4.0 }),
                    ("Box Blur…", Filter::BoxBlur { radius: 3 }),
                    ("Motion Blur…", Filter::MotionBlur { radius: 8, angle: 0.0 }),
                    ("Sharpen…", Filter::Sharpen { amount: 0.8 }),
                    ("Unsharp Mask…", Filter::UnsharpMask { radius: 2.0, amount: 0.8, threshold: 2.0 }),
                    ("Median…", Filter::Median { radius: 1 }),
                    ("Pixelate…", Filter::Pixelate { size: 8 }),
                    ("Emboss", Filter::Emboss),
                    ("Find Edges", Filter::FindEdges),
                    ("Add Noise…", Filter::AddNoise { amount: 12.0, seed: 7 }),
                    ("Vignette…", Filter::Vignette { strength: 0.45 }),
                    ("Twirl…", Filter::Twirl { angle: 40.0 }),
                    ("Wave…", Filter::Wave { amplitude: 6.0, wavelength: 24.0 }),
                    ("Radial Blur…", Filter::RadialBlur { amount: 12.0 }),
                    ("High Pass…", Filter::HighPass { radius: 4.0 }),
                    ("Reduce Noise…", Filter::ReduceNoise { radius: 1 }),
                ];
                for (label, filter) in items {
                    if ui.button(*label).clicked() {
                        ui.close_menu();
                        if matches!(filter, Filter::Emboss | Filter::FindEdges) {
                            let f = filter.clone();
                            self.with_doc(f.label(), |d| d.apply_filter_active(&f));
                        } else {
                            self.filter = filter.clone();
                            self.dialog = Dialog::Filter;
                        }
                    }
                }
            });
            ui.menu_button("Type", |ui| {
                if ui.button("New Type Layer…").clicked() {
                    ui.close_menu();
                    self.dialog = Dialog::Text;
                }
                if ui.button("Edit Active Type Layer…").clicked() {
                    ui.close_menu();
                    if let Some(doc) = &self.doc {
                        if let LayerKind::Text(t) = &doc.active_layer().kind {
                            self.text_draft = t.clone();
                            self.dialog = Dialog::Text;
                        } else {
                            self.set_error("The active layer is not a type layer.");
                        }
                    }
                }
            });
            ui.menu_button("View", |ui| {
                if ui.button("Zoom In    Ctrl++").clicked() { self.zoom = (self.zoom * 1.25).min(32.0); ui.close_menu(); }
                if ui.button("Zoom Out    Ctrl+-").clicked() { self.zoom = (self.zoom / 1.25).max(0.05); ui.close_menu(); }
                if ui.button("Actual Pixels    Ctrl+1").clicked() { self.zoom = 1.0; self.pan = Vec2::ZERO; ui.close_menu(); }
                if ui.button("Fit on Screen    Ctrl+0").clicked() { self.zoom = 0.0; ui.close_menu(); }
                ui.separator();
                ui.checkbox(&mut self.prefs.checkerboard, "Transparency checkerboard");
                ui.checkbox(&mut self.prefs.show_rulers, "Rulers");
            });
            ui.menu_button("Window", |ui| {
                if ui.button("Layers").clicked() { self.tab = PanelTab::Layers; ui.close_menu(); }
                if ui.button("Adjustments").clicked() { self.tab = PanelTab::Adjust; ui.close_menu(); }
                if ui.button("History").clicked() { self.tab = PanelTab::History; ui.close_menu(); }
                if ui.button("Color").clicked() { self.tab = PanelTab::Color; ui.close_menu(); }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("Keyboard Shortcuts").clicked() { self.dialog = Dialog::Shortcuts; ui.close_menu(); }
                if ui.button("About LibrePix").clicked() { self.dialog = Dialog::About; ui.close_menu(); }
                if ui.button("Official Website").clicked() {
                    ui.close_menu();
                    let _ = open_url("https://librepix.sadiqtbh.app");
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("About").min_size(Vec2::new(64.0, 22.0))).clicked() {
                    self.dialog = Dialog::About;
                }
                if ui.add(egui::Button::new("Layer Style").min_size(Vec2::new(92.0, 22.0))).clicked() {
                    if self.doc.is_some() {
                        self.style_draft = self.doc.as_ref().unwrap().active_layer().styles.clone();
                        self.style_open = true;
                        self.style_preview = true;
                    }
                }
            });
        });
    }

    fn quick_export_png(&mut self) {
        let Some(doc) = self.doc.as_ref() else {
            self.set_error("There is no document to export.");
            return;
        };
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG", &["png"])
            .set_file_name("export.png")
            .save_file()
        {
            match export_flat(doc, &path, 100, 1.0) {
                Ok(()) => self.status = format!("Exported {}", path.display()),
                Err(err) => self.set_error(err),
            }
        }
    }

    fn auto_contrast(&mut self) {
        self.with_doc("Auto contrast", |d| {
            let img = d.composite()?;
            let mut min_v = 255u8;
            let mut max_v = 0u8;
            for px in img.pixels.chunks_exact(4) {
                if px[3] == 0 { continue; }
                let y = (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32) as u8;
                min_v = min_v.min(y);
                max_v = max_v.max(y);
            }
            d.apply_adjustment_direct(&Adjustment::Levels {
                in_black: min_v as f32,
                in_white: max_v.max(min_v + 1) as f32,
                gamma: 1.0,
                out_black: 0.0,
                out_white: 255.0,
            })
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::BAR);
        ui.horizontal(|ui| {
            let mut zoom_pct = (self.zoom.max(0.05) * 100.0).round();
            let mut zoom_text = format!("{:.0}%", zoom_pct);
            if ui.add(egui::TextEdit::singleline(&mut zoom_text).desired_width(52.0)).lost_focus() {
                if let Ok(v) = zoom_text.trim().trim_end_matches('%').parse::<f32>() {
                    self.zoom = (v / 100.0).clamp(0.05, 32.0);
                    zoom_pct = v;
                }
            }
            ui.separator();
            if let Some(doc) = &self.doc {
                let bytes = (doc.width as u64) * (doc.height as u64) * 4 * doc.layers.len() as u64;
                ui.label(format!("Doc: {:.1}M / {:.1}M", bytes as f32 / 1_000_000.0, bytes as f32 / 450_000.0));
                ui.separator();
                ui.label(format!("{} × {} px ({:.0} ppi)", doc.width, doc.height, doc.dpi));
                ui.separator();
                ui.label(self.tool.hint());
                if doc.dirty {
                    ui.separator();
                    ui.colored_label(crate::ui::theme::COPPER, "Unsaved");
                }
            } else {
                ui.label(&self.status);
            }
            let _ = zoom_pct;
        });
    }

    fn tool_rail(&mut self, ui: &mut egui::Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::BAR);
        ui.add_space(4.0);
        let (grip, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
        for i in 0..8 {
            let x = grip.center().x - 14.0 + i as f32 * 4.0;
            ui.painter().rect_filled(Rect::from_min_size(Pos2::new(x, grip.center().y), Vec2::new(2.0, 2.0)), 0.0, Color32::from_rgb(90, 90, 90));
        }
        let rows: &[&[Option<Tool>]] = &[
            &[Some(Tool::Move), Some(Tool::RectSelect)],
            &[Some(Tool::Lasso), Some(Tool::Wand)],
            &[Some(Tool::Crop), Some(Tool::Eyedropper)],
            &[None, None],
            &[Some(Tool::SpotHeal), Some(Tool::Brush)],
            &[Some(Tool::Clone), Some(Tool::Eraser)],
            &[Some(Tool::Gradient), None],
            &[None, None],
            &[Some(Tool::Pen), Some(Tool::Text)],
            &[Some(Tool::RectShape), None],
            &[None, None],
            &[Some(Tool::Hand), Some(Tool::Zoom)],
        ];
        for row in rows {
            if row.iter().all(|t| t.is_none()) {
                ui.add_space(3.0);
                let (line, _) = ui.allocate_exact_size(Vec2::new(48.0, 1.0), Sense::hover());
                let line = line.translate(Vec2::new((ui.available_width() - 48.0) * 0.5 - 4.0, 0.0));
                ui.painter().rect_filled(line, 0.0, crate::ui::theme::LINE2);
                ui.add_space(3.0);
                continue;
            }
            ui.horizontal(|ui| {
                ui.add_space(3.0);
                ui.spacing_mut().item_spacing.x = 2.0;
                for tool in *row {
                    if let Some(tool) = tool {
                        self.tool_button(ui, *tool, true);
                    } else {
                        ui.allocate_exact_size(Vec2::new(30.0, 28.0), Sense::hover());
                    }
                }
            });
        }
        ui.add_space(10.0);
        let fg = self.doc.as_ref().map(|d| d.fg).unwrap_or(Rgba::BLACK);
        let bg = self.doc.as_ref().map(|d| d.bg).unwrap_or(Rgba::WHITE);
        let (stack, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 60.0), Sense::hover());
        let origin = Pos2::new(stack.center().x - 30.0, stack.top());
        let bg_r = Rect::from_min_size(origin + Vec2::new(22.0, 22.0), Vec2::splat(32.0));
        let fg_r = Rect::from_min_size(origin + Vec2::new(8.0, 8.0), Vec2::splat(32.0));
        ui.painter().rect_filled(bg_r, 0.0, Color32::from_rgb(bg.r, bg.g, bg.b));
        ui.painter().rect_stroke(bg_r, 0.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(17, 17, 17)));
        ui.painter().rect_stroke(bg_r.shrink(2.0), 0.0, egui::Stroke::new(2.0_f32, Color32::from_rgb(207, 207, 207)));
        ui.painter().rect_filled(fg_r, 0.0, Color32::from_rgb(fg.r, fg.g, fg.b));
        ui.painter().rect_stroke(fg_r, 0.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(17, 17, 17)));
        ui.painter().rect_stroke(fg_r.shrink(2.0), 0.0, egui::Stroke::new(2.0_f32, Color32::from_rgb(207, 207, 207)));
        let fg_resp = ui.interact(fg_r, ui.id().with("fg-swatch"), Sense::click());
        let bg_resp = ui.interact(bg_r, ui.id().with("bg-swatch"), Sense::click());
        if fg_resp.on_hover_text("Foreground color").clicked() {
            self.show_color = true;
        }
        if bg_resp.on_hover_text("Background color").clicked() {
            self.show_color = true;
        }
        let swap_r = Rect::from_min_size(origin + Vec2::new(44.0, 2.0), Vec2::splat(14.0));
        let def_r = Rect::from_min_size(origin + Vec2::new(2.0, 44.0), Vec2::splat(14.0));
        self.icons.paint(ui.painter(), Icon::SwapColors, swap_r, crate::ui::theme::ICON);
        self.icons.paint(ui.painter(), Icon::DefaultColors, def_r, crate::ui::theme::ICON);
        if ui.interact(swap_r, ui.id().with("swap-colors"), Sense::click()).on_hover_text("Swap colors (X)").clicked() {
            if let Some(doc) = self.doc.as_mut() {
                std::mem::swap(&mut doc.fg, &mut doc.bg);
            }
        }
        if ui.interact(def_r, ui.id().with("default-colors"), Sense::click()).on_hover_text("Default colors (D)").clicked() {
            if let Some(doc) = self.doc.as_mut() {
                doc.fg = Rgba::BLACK;
                doc.bg = Rgba::WHITE;
            }
        }
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            if self.rail_toggle(ui, Icon::QuickMask, self.quick_mask, "Edit in Quick Mask Mode (Q)").clicked() {
                self.quick_mask = !self.quick_mask;
                self.paint_mask = self.quick_mask;
            }
            let screen = self.rail_toggle(ui, Icon::ScreenMode, self.screen_cycle > 0, "Change Screen Mode (F)");
            if screen.clicked() {
                self.screen_cycle = (self.screen_cycle + 1) % 3;
            }
            let tip = screen.rect;
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(tip.right() - 3.0, tip.bottom() - 7.0),
                    Pos2::new(tip.right() - 3.0, tip.bottom() - 3.0),
                    Pos2::new(tip.right() - 7.0, tip.bottom() - 3.0),
                ],
                Color32::from_rgb(184, 184, 184),
                egui::Stroke::NONE,
            ));
        });
        if self.show_color {
            egui::Window::new("Color")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    if let Some(doc) = self.doc.as_mut() {
                        if studio::color_square(ui, &mut doc.fg) {
                            doc.dirty = true;
                        }
                    }
                    if ui.button("OK").clicked() {
                        self.show_color = false;
                    }
                });
        }
    }

    fn rail_toggle(&self, ui: &mut egui::Ui, icon: Icon, active: bool, tip: &str) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(36.0, 28.0), Sense::click());
        if active {
            ui.painter().rect_filled(rect, 3.0, crate::ui::theme::ON);
            ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0_f32, crate::ui::theme::ON_BORDER));
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(64, 64, 64));
        }
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(20.0));
        self.icons.paint(ui.painter(), icon, icon_rect, if active { Color32::WHITE } else { crate::ui::theme::ICON });
        response.on_hover_text(tip)
    }

    fn tool_button(&mut self, ui: &mut egui::Ui, tool: Tool, flyout: bool) {
        let selected = self.tool == tool
            || (tool == Tool::RectSelect && self.tool == Tool::EllipseSelect)
            || (tool == Tool::Brush && self.tool == Tool::Pencil)
            || (tool == Tool::Gradient && self.tool == Tool::Fill)
            || (tool == Tool::RectShape && matches!(self.tool, Tool::EllipseShape | Tool::LineShape));
        let (rect, response) = ui.allocate_exact_size(Vec2::new(30.0, 28.0), Sense::click());
        if selected {
            ui.painter().rect_filled(rect, 3.0, crate::ui::theme::ON);
            ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0_f32, crate::ui::theme::ON_BORDER));
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(64, 64, 64));
        }
        let tint = if selected { Color32::WHITE } else { crate::ui::theme::ICON };
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(19.0));
        self.icons.paint(ui.painter(), tool.icon(), icon_rect, tint);
        if flyout && tool != Tool::Zoom {
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(rect.right() - 2.0, rect.bottom() - 6.0),
                    Pos2::new(rect.right() - 2.0, rect.bottom() - 2.0),
                    Pos2::new(rect.right() - 6.0, rect.bottom() - 2.0),
                ],
                Color32::from_rgb(184, 184, 184),
                egui::Stroke::NONE,
            ));
        }
        let response = response.on_hover_text(format!("{}  {}", tool.label(), tool.shortcut()));
        if response.clicked() {
            self.tool = tool;
            self.status = tool.hint().into();
        }
        if response.secondary_clicked() {
            self.tool = match tool {
                Tool::RectSelect => Tool::EllipseSelect,
                Tool::Brush => Tool::Pencil,
                Tool::Gradient => Tool::Fill,
                Tool::RectShape => Tool::EllipseShape,
                other => other,
            };
        }
    }

    fn options_bar(&mut self, ui: &mut egui::Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::BAR);
        ui.horizontal_centered(|ui| {
            let icon_rect = {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                r
            };
            self.icons.paint(ui.painter(), self.tool.icon(), icon_rect, crate::ui::theme::ICON);
            let (chev, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
            self.icons.paint(ui.painter(), Icon::ChevronDown, chev, crate::ui::theme::MUTED);
            ui.separator();
            match self.tool {
                Tool::Move => {
                    ui.checkbox(&mut self.auto_select, "Auto-Select:");
                    egui::ComboBox::from_id_salt("auto-select-kind").selected_text("Layer").width(72.0).show_ui(ui, |ui| {
                        ui.label("Layer");
                        ui.label("Group");
                    });
                    ui.checkbox(&mut self.transform_on, "Show Transform Controls");
                    ui.separator();
                    for (icon, edge, tip) in [
                        (Icon::AlignLeft, "left", "Align left edges"),
                        (Icon::AlignCenterH, "center", "Align horizontal centers"),
                        (Icon::AlignRight, "right", "Align right edges"),
                        (Icon::AlignTop, "top", "Align top edges"),
                        (Icon::AlignMiddleV, "middle", "Align vertical centers"),
                        (Icon::AlignBottom, "bottom", "Align bottom edges"),
                    ] {
                        if self.icon_chip(ui, icon, false, tip).clicked() {
                            if let Some(doc) = self.doc.as_mut() {
                                doc.align_active(edge);
                                self.mark_dirty_view();
                            }
                        }
                    }
                    if self.icon_chip(ui, Icon::DistributeH, false, "Distribute horizontally").clicked() {
                        if let Some(doc) = self.doc.as_mut() {
                            doc.align_active("center");
                            self.mark_dirty_view();
                        }
                    }
                }
                Tool::RectSelect | Tool::EllipseSelect | Tool::Lasso | Tool::PolyLasso | Tool::Wand => {
                    for (i, icon, tip) in [
                        (0, Icon::SelectNew, "New selection"),
                        (1, Icon::SelectAdd, "Add to selection"),
                        (2, Icon::SelectSubtract, "Subtract from selection"),
                        (3, Icon::SelectIntersect, "Intersect with selection"),
                    ] {
                        if self.icon_chip(ui, icon, self.sel_mode == i, tip).clicked() {
                            self.sel_mode = i;
                        }
                    }
                    ui.separator();
                    ui.label("Feather");
                    ui.add(egui::DragValue::new(&mut self.feather).range(0.0..=64.0).suffix(" px"));
                    ui.checkbox(&mut self.anti_alias, "Anti-alias");
                    if matches!(self.tool, Tool::Wand) {
                        ui.label("Tolerance");
                        ui.add(egui::DragValue::new(&mut self.wand_tolerance).range(0.0..=120.0));
                        ui.checkbox(&mut self.wand_contiguous, "Contiguous");
                        if ui.button("Select Subject").clicked() {
                            self.with_doc("Select subject", |d| { d.select_all(); Ok(()) });
                        }
                    } else {
                        ui.label("Style");
                        egui::ComboBox::from_id_salt("marquee-style")
                            .selected_text(&self.marquee_style)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.marquee_style, "Normal".into(), "Normal");
                                ui.selectable_value(&mut self.marquee_style, "Fixed Ratio".into(), "Fixed Ratio");
                                ui.selectable_value(&mut self.marquee_style, "Fixed Size".into(), "Fixed Size");
                            });
                    }
                    if ui.button("Select and Mask…").clicked() {
                        if self.feather > 0.0 {
                            if let Some(doc) = self.doc.as_mut() {
                                if let Some(sel) = doc.selection.as_mut() {
                                    sel.feather(self.feather.round() as u32);
                                    self.mark_dirty_view();
                                }
                            }
                        }
                        self.status = "Selection feather applied".into();
                    }
                }
                Tool::Crop => {
                    egui::ComboBox::from_id_salt("crop-aspect")
                        .selected_text(if self.crop_aspect <= 0.0 { "Ratio" } else { "Fixed" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.crop_aspect, 0.0, "Ratio");
                            ui.selectable_value(&mut self.crop_aspect, 1.0, "1 : 1");
                            ui.selectable_value(&mut self.crop_aspect, 16.0 / 9.0, "16 : 9");
                        });
                    if ui.button("Clear").clicked() {
                        self.crop_rect = None;
                    }
                    ui.separator();
                    ui.label("Straighten");
                    ui.add(egui::Slider::new(&mut self.crop_straighten, -45.0..=45.0).show_value(false).suffix("°"));
                    if ui.button("Apply").clicked() {
                        if let Some((x0, y0, x1, y1)) = self.crop_rect {
                            let xa = x0.min(x1);
                            let ya = y0.min(y1);
                            let w = (x0 - x1).abs().max(1) as u32;
                            let h = (y0 - y1).abs().max(1) as u32;
                            let angle = self.crop_straighten;
                            self.with_doc("Crop", |d| {
                                if angle.abs() > 0.05 {
                                    d.rotate_canvas(angle)?;
                                }
                                d.crop_rect(xa, ya, w, h)
                            });
                            self.crop_rect = None;
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.crop_rect = None;
                    }
                }
                Tool::Eyedropper => {
                    ui.label("Sample Size");
                    egui::ComboBox::from_id_salt("sample-size")
                        .selected_text(match self.sample_radius { 1 => "3 by 3 Average", 2 => "5 by 5 Average", _ => "Point Sample" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.sample_radius, 0, "Point Sample");
                            ui.selectable_value(&mut self.sample_radius, 1, "3 by 3 Average");
                            ui.selectable_value(&mut self.sample_radius, 2, "5 by 5 Average");
                        });
                    ui.label("Sample");
                    egui::ComboBox::from_id_salt("sample-src").selected_text("All Layers").show_ui(ui, |ui| {
                        ui.label("All Layers");
                        ui.label("Current Layer");
                    });
                }
                Tool::Brush | Tool::Pencil | Tool::Eraser | Tool::Clone | Tool::SpotHeal => {
                    ui.label("Size");
                    ui.add(egui::Slider::new(&mut self.brush.size, 1.0..=300.0).show_value(false));
                    ui.label(format!("{:.0}", self.brush.size));
                    ui.label("Hardness");
                    ui.add(egui::Slider::new(&mut self.brush.hardness, 0.0..=1.0).show_value(false));
                    ui.separator();
                    ui.label("Opacity");
                    ui.add(egui::DragValue::new(&mut self.brush.opacity).range(0.01..=1.0).speed(0.01));
                    if self.icon_chip(ui, Icon::Pressure, self.pressure, "Pressure controls opacity").clicked() {
                        self.pressure = !self.pressure;
                    }
                    ui.label("Flow");
                    ui.add(egui::DragValue::new(&mut self.brush_flow).range(0.01..=1.0).speed(0.01));
                    if self.icon_chip(ui, Icon::Airbrush, self.airbrush, "Airbrush build-up").clicked() {
                        self.airbrush = !self.airbrush;
                    }
                    ui.label("Smoothing");
                    ui.add(egui::DragValue::new(&mut self.brush_smooth).range(0.0..=1.0).speed(0.01));
                    if self.tool == Tool::Clone {
                        ui.label(if self.clone_source.is_some() { "Source set" } else { "Alt-click to set source" });
                    }
                    if self.tool == Tool::SpotHeal {
                        ui.label("Type");
                        egui::ComboBox::from_id_salt("heal-type").selected_text("Proximity Match").show_ui(ui, |ui| {
                            ui.label("Content-Aware");
                            ui.label("Create Texture");
                            ui.label("Proximity Match");
                        });
                    }
                }
                Tool::Gradient | Tool::Fill => {
                    let fg = self.doc.as_ref().map(|d| d.fg).unwrap_or(Rgba::BLACK);
                    let bg = self.doc.as_ref().map(|d| d.bg).unwrap_or(Rgba::WHITE);
                    let (r, _) = ui.allocate_exact_size(Vec2::new(120.0, 20.0), Sense::hover());
                    for i in 0..24 {
                        let t = i as f32 / 23.0;
                        let c = Color32::from_rgb(
                            (fg.r as f32 + (bg.r as f32 - fg.r as f32) * t) as u8,
                            (fg.g as f32 + (bg.g as f32 - fg.g as f32) * t) as u8,
                            (fg.b as f32 + (bg.b as f32 - fg.b as f32) * t) as u8,
                        );
                        let x0 = r.left() + r.width() * i as f32 / 24.0;
                        let x1 = r.left() + r.width() * (i + 1) as f32 / 24.0;
                        ui.painter().rect_filled(Rect::from_min_max(Pos2::new(x0, r.top()), Pos2::new(x1, r.bottom())), 0.0, c);
                    }
                    for (kind, label) in [(0, "Linear"), (1, "Radial"), (2, "Angle"), (3, "Reflected"), (4, "Diamond")] {
                        ui.selectable_value(&mut self.gradient_kind, kind, label);
                    }
                    ui.checkbox(&mut self.gradient_transparent, "Transparency");
                    ui.checkbox(&mut self.anti_alias, "Dither");
                    if self.tool == Tool::Fill {
                        ui.label("Tolerance");
                        ui.add(egui::DragValue::new(&mut self.fill_tolerance).range(0.0..=120.0));
                    }
                }
                Tool::Text => {
                    ui.label("Size");
                    ui.add(egui::DragValue::new(&mut self.text_draft.size).range(8.0..=180.0).suffix(" pt"));
                    ui.checkbox(&mut self.text_draft.bold, "Bold");
                    for (align, icon, tip) in [
                        (TextAlign::Left, Icon::TextAlignLeft, "Left align text"),
                        (TextAlign::Center, Icon::TextAlignCenter, "Center text"),
                        (TextAlign::Right, Icon::TextAlignRight, "Right align text"),
                    ] {
                        if self.icon_chip(ui, icon, self.text_draft.align == align, tip).clicked() {
                            self.text_draft.align = align;
                        }
                    }
                }
                Tool::RectShape | Tool::EllipseShape | Tool::LineShape => {
                    ui.selectable_value(&mut self.tool, Tool::RectShape, "Rect");
                    ui.selectable_value(&mut self.tool, Tool::EllipseShape, "Ellipse");
                    ui.selectable_value(&mut self.tool, Tool::LineShape, "Line");
                    ui.label("Radius");
                    ui.add(egui::DragValue::new(&mut self.shape_radius).range(0.0..=80.0).suffix(" px"));
                    ui.label("Stroke");
                    ui.add(egui::DragValue::new(&mut self.shape_stroke).range(0.0..=24.0).suffix(" px"));
                }
                Tool::Pen => {
                    ui.label("Path");
                    if ui.button("Selection…").clicked() {
                        if self.pen_pts.len() >= 3 {
                            if let Some(doc) = self.doc.as_mut() {
                                let pts: Vec<(i32, i32)> = self.pen_pts.iter().map(|p| (p.0 as i32, p.1 as i32)).collect();
                                doc.set_selection(Selection::polygon(doc.width, doc.height, &pts));
                                self.mark_dirty_view();
                            }
                        }
                    }
                    if ui.button("Mask").clicked() {
                        self.with_doc("Mask from path", |d| { d.add_reveal_mask(); Ok(()) });
                    }
                    ui.checkbox(&mut self.anti_alias, "Auto Add/Delete");
                }
                Tool::Hand => {
                    if ui.button("100%").clicked() { self.zoom = 1.0; self.pan = Vec2::ZERO; }
                    if ui.button("Fit Screen").clicked() { self.zoom = 0.0; }
                    if ui.button("Fill Screen").clicked() { self.zoom = 1.3; }
                }
                Tool::Zoom => {
                    if self.icon_chip(ui, Icon::Zoom, !self.zoom_out, "Zoom in").clicked() { self.zoom_out = false; }
                    if self.icon_chip(ui, Icon::Search, self.zoom_out, "Zoom out").clicked() { self.zoom_out = true; }
                    ui.checkbox(&mut self.prefs.zoom_with_wheel, "Scrubby Zoom");
                    if ui.button("100%").clicked() { self.zoom = 1.0; self.pan = Vec2::ZERO; }
                    if ui.button("Fit Screen").clicked() { self.zoom = 0.0; }
                    if ui.button("Fill Screen").clicked() { self.zoom = 1.3; }
                    if self.icon_chip(ui, Icon::Reset, false, "Reset zoom").clicked() {
                        self.zoom = 1.0;
                        self.pan = Vec2::ZERO;
                    }
                }
            }
        });
    }

    fn icon_chip(&self, ui: &mut egui::Ui, icon: Icon, on: bool, tip: &str) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(26.0, 24.0), Sense::click());
        if on {
            ui.painter().rect_filled(rect, 3.0, crate::ui::theme::ON);
            ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0_f32, crate::ui::theme::ON_BORDER));
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(63, 63, 63));
        }
        self.icons.paint(ui.painter(), icon, Rect::from_center_size(rect.center(), Vec2::splat(16.0)), crate::ui::theme::ICON);
        response.on_hover_text(tip)
    }

    fn doc_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            if let Some(doc) = &self.doc {
                let dirty = if doc.dirty { "*" } else { "" };
                let title = format!(
                    "{}{}  @ {:.0}% (RGB/8)",
                    doc.title,
                    dirty,
                    self.zoom.max(0.05) * 100.0
                );
                let _ = ui.selectable_label(true, title);
            } else {
                ui.label("No document");
            }
            let mut switch = None;
            for (i, session) in self.sessions.iter().enumerate() {
                if ui.selectable_label(false, &session.doc.title).clicked() {
                    switch = Some(i);
                }
            }
            if let Some(i) = switch {
                self.switch_session(i);
            }
            if ui.small_button("+").on_hover_text("New document").clicked() {
                self.stash_session();
                self.request_new();
            }
        });
    }

    fn stash_session(&mut self) {
        if let (Some(doc), Some(history)) = (self.doc.take(), self.history.take()) {
            self.sessions.push(DocSession { doc, history, zoom: self.zoom, pan: self.pan });
        }
    }

    fn switch_session(&mut self, index: usize) {
        if index >= self.sessions.len() {
            return;
        }
        self.stash_session();
        let session = self.sessions.remove(index);
        self.size_w = session.doc.width;
        self.size_h = session.doc.height;
        self.doc = Some(session.doc);
        self.history = Some(session.history);
        self.zoom = session.zoom;
        self.pan = session.pan;
        self.mark_dirty_view();
    }

    fn right_dock(&mut self, ui: &mut egui::Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::HAIRLINE);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(36.0, ui.available_height()), egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::BAR2);
                if self.icon_chip(ui, Icon::CollapsePanels, self.panels_collapsed, "Collapse panels").clicked() {
                    self.panels_collapsed = !self.panels_collapsed;
                }
                ui.add_space(4.0);
                for (icon, tip, tab) in [
                    (Icon::Properties, "Properties", 0u8),
                    (Icon::Navigator, "Navigator", 1),
                    (Icon::Histogram, "Histogram", 2),
                    (Icon::Info, "Info", 3),
                ] {
                    let active = match tab {
                        0 => true,
                        1 => self.nav_tab == 0,
                        2 => self.nav_tab == 1,
                        _ => self.nav_tab == 2,
                    };
                    if self.icon_chip(ui, icon, active && tab != 0, tip).clicked() {
                        match tab {
                            1 => self.nav_tab = 0,
                            2 => self.nav_tab = 1,
                            3 => self.nav_tab = 2,
                            _ => self.adj_tab = 0,
                        }
                    }
                }
                ui.add_space(4.0);
                for (icon, tip, tab) in [
                    (Icon::Layers, "Layers", 0u8),
                    (Icon::Channels, "Channels", 1),
                    (Icon::Paths, "Paths", 2),
                ] {
                    if self.icon_chip(ui, icon, self.layers_tab == tab, tip).clicked() {
                        self.layers_tab = tab;
                    }
                }
            });
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
                let total = ui.available_height();
                let layers_reserve = 250.0;
                let adj_h = ((total - layers_reserve) * 0.58).clamp(220.0, 340.0);
                let nav_h = ((total - layers_reserve) * 0.32).clamp(120.0, 190.0);
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), adj_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::BAR);
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.adj_tab, 0, "Curves");
                        ui.selectable_value(&mut self.adj_tab, 1, "Levels");
                        ui.selectable_value(&mut self.adj_tab, 2, "Hue/Saturation");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let _ = self.icon_chip(ui, Icon::MenuHamburger, false, "Panel menu");
                        });
                    });
                    self.adjustment_dock(ui);
                });
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), nav_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::BAR);
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.nav_tab, 0, "Navigator");
                        ui.selectable_value(&mut self.nav_tab, 1, "Histogram");
                        ui.selectable_value(&mut self.nav_tab, 2, "Info");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let _ = self.icon_chip(ui, Icon::MenuHamburger, false, "Panel menu");
                        });
                    });
                    match self.nav_tab {
                        0 => {
                            let view = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                            let (w, h) = self.doc.as_ref().map(|d| (d.width as f32, d.height as f32)).unwrap_or((1.0, 1.0));
                            studio::navigator(ui, self.nav_tex.as_ref().or(self.canvas_tex.as_ref()), view, w, h);
                            ui.horizontal(|ui| {
                                ui.label(format!("{:.0}%", self.zoom.max(0.05) * 100.0));
                                let mut z = (self.zoom.max(0.05) * 100.0).clamp(25.0, 300.0);
                                if ui.add(egui::Slider::new(&mut z, 25.0..=300.0).show_value(false)).changed() {
                                    self.zoom = z / 100.0;
                                }
                            });
                        }
                        2 => self.info_panel(ui),
                        _ => {
                            self.refresh_histogram();
                            let hist = self.hist_cache.unwrap_or(([0; 256], [0; 256], [0; 256], [0; 256]));
                            studio::histogram_stats(ui, &hist);
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.layers_tab, 0, "Layers");
                    ui.selectable_value(&mut self.layers_tab, 1, "Channels");
                    ui.selectable_value(&mut self.layers_tab, 2, "Paths");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let _ = self.icon_chip(ui, Icon::MenuHamburger, false, "Panel menu");
                    });
                });
                if self.tab == PanelTab::History {
                    self.history_panel(ui);
                } else {
                    match self.layers_tab {
                        1 => self.channels_panel(ui),
                        2 => self.paths_panel(ui),
                        _ => self.layers_panel(ui),
                    }
                }
            });
        });
    }

    fn adjustment_dock(&mut self, ui: &mut egui::Ui) {
        self.refresh_histogram();
        let hist = self.hist_cache.unwrap_or(([0; 256], [0; 256], [0; 256], [0; 256]));
        let want = match self.adj_tab {
            1 => "Levels",
            2 => "Hue",
            _ => "Curves",
        };
        let mut channel = self.curve_channel;
        let mut changed = false;
        if let Some(doc) = self.doc.as_mut() {
            let idx = doc.layers.iter().position(|l| match &l.kind {
                LayerKind::Adjustment(Adjustment::Curves { .. }) if want == "Curves" => true,
                LayerKind::Adjustment(Adjustment::Levels { .. }) if want == "Levels" => true,
                LayerKind::Adjustment(Adjustment::HueSaturation { .. }) if want == "Hue" => true,
                _ => false,
            });
            let idx = if let Some(i) = idx {
                i
            } else {
                match want {
                    "Levels" => doc.add_adjustment(Adjustment::default_levels()),
                    "Hue" => doc.add_adjustment(Adjustment::default_hue()),
                    _ => doc.add_adjustment(Adjustment::default_curves()),
                }
                doc.active
            };
            if let LayerKind::Adjustment(adj) = &mut doc.layers[idx].kind {
                match adj {
                    Adjustment::Curves { .. } => {
                        ui.horizontal(|ui| {
                            ui.label("Preset");
                            egui::ComboBox::from_id_salt("curve-preset").selected_text("Custom").show_ui(ui, |ui| {
                                if ui.selectable_label(false, "Default").clicked() {
                                    *adj = Adjustment::default_curves();
                                    changed = true;
                                }
                                ui.label("Custom");
                            });
                            if ui.small_button("Reset").clicked() {
                                *adj = Adjustment::default_curves();
                                changed = true;
                            }
                        });
                        changed |= studio::histogram_curves(ui, &hist, adj, &mut channel);
                    }
                    Adjustment::Levels { .. } => changed |= studio::histogram_levels(ui, &hist, adj),
                    Adjustment::HueSaturation { .. } => changed |= studio::hue_panel(ui, adj),
                    _ => {}
                }
            }
            if changed {
                doc.dirty = true;
            }
        }
        self.curve_channel = channel;
        if changed {
            self.mark_dirty_view();
        }
    }

    fn channels_panel(&mut self, ui: &mut egui::Ui) {
        let composite = self.doc.as_ref().and_then(|d| d.composite().ok());
        for (i, (name, key)) in [("RGB", "Ctrl+2"), ("Red", "Ctrl+3"), ("Green", "Ctrl+4"), ("Blue", "Ctrl+5"), ("Alpha", "—")].iter().enumerate() {
            ui.horizontal(|ui| {
                let visible = self.channel_view == 0 || self.channel_view == i as u8;
                let (eye, eye_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                self.icons.paint(ui.painter(), if visible { Icon::EyeOpen } else { Icon::EyeClosed }, eye, crate::ui::theme::ICON);
                if eye_resp.clicked() {
                    self.channel_view = if self.channel_view == i as u8 { 0 } else { i as u8 };
                    self.mark_dirty_view();
                }
                if let Some(img) = &composite {
                    let thumb = channel_thumb(ui.ctx(), img, i);
                    ui.image((thumb.id(), Vec2::new(36.0, 22.0)));
                }
                if ui.selectable_label(self.channel_view == i as u8, *name).clicked() {
                    self.channel_view = i as u8;
                    self.mark_dirty_view();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(*key);
                });
            });
        }
    }

    fn paths_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Work Path");
        });
        if self.pen_pts.is_empty() {
            ui.label("Click with the Pen tool to place anchors.");
        } else {
            ui.label(format!("{} anchors", self.pen_pts.len()));
        }
        if ui.button("Make Selection").clicked() && self.pen_pts.len() >= 3 {
            if let Some(doc) = self.doc.as_mut() {
                let pts: Vec<(i32, i32)> = self.pen_pts.iter().map(|p| (p.0 as i32, p.1 as i32)).collect();
                doc.set_selection(Selection::polygon(doc.width, doc.height, &pts));
                self.mark_dirty_view();
            }
        }
        if ui.button("Stroke Path").clicked() && self.pen_pts.len() >= 2 {
            let pts = self.pen_pts.clone();
            let fg = self.doc.as_ref().map(|d| d.fg).unwrap_or(Rgba::BLACK);
            self.with_doc("Stroke path", |d| {
                for pair in pts.windows(2) {
                    d.add_shape_layer(ShapeLayer {
                        kind: ShapeKind::Line,
                        x0: pair[0].0,
                        y0: pair[0].1,
                        x1: pair[1].0,
                        y1: pair[1].1,
                        fill: fg.to_array(),
                        stroke: fg.to_array(),
                        stroke_width: 2.0,
                        filled: false,
                        radius: 0.0,
                        sides: 6,
                    })?;
                }
                Ok(())
            });
        }
        if ui.button("Fill Path").clicked() && self.pen_pts.len() >= 3 {
            if let Some(doc) = self.doc.as_mut() {
                let pts: Vec<(i32, i32)> = self.pen_pts.iter().map(|p| (p.0 as i32, p.1 as i32)).collect();
                doc.set_selection(Selection::polygon(doc.width, doc.height, &pts));
            }
            let fg = self.doc.as_ref().map(|d| d.fg).unwrap_or(Rgba::BLACK);
            self.with_doc("Fill path", |d| d.fill_selection_or_layer(fg));
        }
    }

    fn info_panel(&mut self, ui: &mut egui::Ui) {
        if let Some((x, y)) = self.cursor {
            ui.label(format!("X {x:.0}    Y {y:.0}"));
            if let Some(doc) = &self.doc {
                if let Ok(img) = doc.composite() {
                    let px = img.get(x as i32, y as i32);
                    ui.label(format!("R {}  G {}  B {}  A {}", px.r, px.g, px.b, px.a));
                    ui.label(format!("#{:02X}{:02X}{:02X}", px.r, px.g, px.b));
                    let (h, s, l) = crate::engine::color::rgb_to_hsl(px.r as f32 / 255.0, px.g as f32 / 255.0, px.b as f32 / 255.0);
                    ui.label(format!("H {:.0}  S {:.0}%  L {:.0}%", h * 360.0, s * 100.0, l * 100.0));
                }
            }
        } else {
            ui.label("Move the pointer over the canvas.");
        }
        if let Some(doc) = &self.doc {
            ui.label(format!("{} × {} px", doc.width, doc.height));
            ui.label(format!("{:.0} DPI   RGB/8", doc.dpi));
            if let Some(sel) = &doc.selection {
                if let Some((x0, y0, x1, y1)) = sel.bounds() {
                    ui.label(format!("Selection {} × {}", x1 - x0 + 1, y1 - y0 + 1));
                }
            }
        }
    }

    fn layers_panel(&mut self, ui: &mut egui::Ui) {
        self.refresh_thumbs(ui.ctx());
        let thumbs = self.thumbs.clone();
        let icons = self.icons.clone();
        let Some(doc) = self.doc.as_mut() else {
            ui.label("No document open.");
            return;
        };
        let mut blend = doc.active_layer().blend;
        let mut opacity = (doc.active_layer().opacity * 100.0).round();
        let mut fill = (doc.active_layer().fill * 100.0).round();
        let mut locked = doc.active_layer().locked;
        let mut lock_transparent = doc.active_layer().lock_transparent;
        let mut lock_pixels = doc.active_layer().lock_pixels;
        let mut lock_position = doc.active_layer().lock_position;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("layer-blend")
                .selected_text(blend.label())
                .width(126.0)
                .show_ui(ui, |ui| {
                    for mode in BlendMode::ALL {
                        ui.selectable_value(&mut blend, mode, mode.label());
                    }
                });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::DragValue::new(&mut opacity).range(0.0..=100.0).suffix("%").speed(1.0));
                ui.label("Opacity:");
            });
        });
        ui.horizontal(|ui| {
            ui.label("Lock:");
            if rail_icon(ui, &icons, Icon::LockTransparent, lock_transparent, "Lock transparent pixels").clicked() {
                lock_transparent = !lock_transparent;
            }
            if rail_icon(ui, &icons, Icon::LockPixels, lock_pixels, "Lock image pixels").clicked() {
                lock_pixels = !lock_pixels;
            }
            if rail_icon(ui, &icons, Icon::LockPosition, lock_position, "Lock position").clicked() {
                lock_position = !lock_position;
            }
            if rail_icon(ui, &icons, Icon::LockAll, locked, "Lock all").clicked() {
                locked = !locked;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::DragValue::new(&mut fill).range(0.0..=100.0).suffix("%").speed(1.0));
                ui.label("Fill:");
            });
        });
        if blend != doc.active_layer().blend {
            doc.set_active_blend(blend);
            self.painted_gen = self.painted_gen.wrapping_add(1);
        }
        if (opacity / 100.0 - doc.active_layer().opacity).abs() > 0.001 {
            doc.set_active_opacity(opacity / 100.0);
            self.painted_gen = self.painted_gen.wrapping_add(1);
        }
        if (fill / 100.0 - doc.active_layer().fill).abs() > 0.001 {
            doc.active_layer_mut().fill = fill / 100.0;
            doc.dirty = true;
            self.painted_gen = self.painted_gen.wrapping_add(1);
        }
        if locked != doc.active_layer().locked {
            doc.active_layer_mut().locked = locked;
        }
        doc.active_layer_mut().lock_transparent = lock_transparent;
        doc.active_layer_mut().lock_pixels = lock_pixels;
        doc.active_layer_mut().lock_position = lock_position;

        let mut select = None;
        let mut toggle = None;
        let mut lock = None;
        let mut open_style = false;
        // Keep the 28px action buttons fully above the status bar.
        let list_h = (ui.available_height() - 46.0).max(120.0);
        egui::ScrollArea::vertical().id_salt("layer-list").max_height(list_h).show(ui, |ui| {
            for (i, layer) in doc.layers.iter().enumerate().rev() {
                let show = match self.kind_filter {
                    1 => matches!(layer.kind, LayerKind::Raster),
                    2 => matches!(layer.kind, LayerKind::Text(_)),
                    3 => matches!(layer.kind, LayerKind::Shape(_)),
                    4 => matches!(layer.kind, LayerKind::Adjustment(_)),
                    _ => true,
                };
                if !show {
                    continue;
                }
                let selected = doc.active == i;
                let row_h = 32.0;
                let (row_rect, row_resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
                if selected {
                    ui.painter().rect_filled(row_rect, 0.0, crate::ui::theme::ROW_ON);
                } else if row_resp.hovered() {
                    ui.painter().rect_filled(row_rect, 2.0, Color32::from_rgb(46, 46, 46));
                }
                if row_resp.clicked() {
                    select = Some(i);
                }
                row_resp.context_menu(|ui| {
                    if ui.button("Duplicate").clicked() {
                        select = Some(i);
                        ui.close_menu();
                    }
                    if ui.button("Delete").clicked() {
                        select = Some(i);
                        ui.close_menu();
                    }
                    if ui.button("Layer Style").clicked() {
                        select = Some(i);
                        open_style = true;
                        ui.close_menu();
                    }
                });
                ui.allocate_ui_at_rect(row_rect, |ui| {
                    ui.horizontal_centered(|ui| {
                        let (eye, eye_resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                        let eye_icon = if layer.visible { Icon::Eye } else { Icon::EyeOff };
                        if let Some(tex) = icons.texture(eye_icon) {
                            ui.painter().image(
                                tex.id(),
                                eye,
                                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                                Color32::from_rgb(220, 220, 220),
                            );
                        }
                        if eye_resp.clicked() {
                            toggle = Some(i);
                        }
                        if matches!(layer.kind, LayerKind::Text(_)) {
                            let (badge, _) = ui.allocate_exact_size(Vec2::new(28.0, 24.0), Sense::hover());
                            ui.painter().rect_filled(badge, 1.0, Color32::from_rgb(228, 228, 228));
                            icons.paint(ui.painter(), Icon::Type, badge.shrink(4.0), Color32::from_rgb(43, 43, 43));
                        } else if matches!(layer.kind, LayerKind::Adjustment(_)) {
                            let (badge, _) = ui.allocate_exact_size(Vec2::new(28.0, 24.0), Sense::hover());
                            ui.painter().rect_filled(badge, 1.0, Color32::from_rgb(228, 228, 228));
                            let icon = match &layer.kind {
                                LayerKind::Adjustment(Adjustment::Levels { .. }) => Icon::Levels,
                                LayerKind::Adjustment(Adjustment::HueSaturation { .. }) => Icon::HueSat,
                                _ => Icon::Curves,
                            };
                            icons.paint(ui.painter(), icon, badge.shrink(4.0), Color32::from_rgb(43, 43, 43));
                        } else if let Some((_, thumb, mask)) = thumbs.iter().find(|(id, _, _)| *id == layer.id) {
                            ui.image((thumb.id(), Vec2::new(40.0, 24.0)));
                            if layer.linked {
                                let (lk, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                                icons.paint(ui.painter(), Icon::Link, lk, crate::ui::theme::ICON);
                            }
                            if let Some(mask) = mask {
                                ui.image((mask.id(), Vec2::new(28.0, 24.0)));
                            }
                        } else {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(40.0, 24.0), Sense::hover());
                            ui.painter().rect_filled(r, 1.0, Color32::from_rgb(28, 28, 28));
                        }
                        let name = if layer.locked && layer.name == "Background" {
                            egui::RichText::new(&layer.name).italics()
                        } else {
                            egui::RichText::new(&layer.name)
                        };
                        ui.label(name);
                        if !layer.styles.is_empty() {
                            let (fx, fx_resp) = ui.allocate_exact_size(Vec2::new(28.0, 18.0), Sense::click());
                            icons.paint(ui.painter(), Icon::Fx, Rect::from_min_size(fx.min, Vec2::splat(14.0)), crate::ui::theme::ICON);
                            icons.paint(ui.painter(), Icon::ChevronDown, Rect::from_min_size(fx.min + Vec2::new(14.0, 3.0), Vec2::splat(10.0)), crate::ui::theme::ICON);
                            if fx_resp.clicked() {
                                open_style = true;
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (lk, lk_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                            if layer.locked {
                                if let Some(tex) = icons.texture(Icon::Lock) {
                                    ui.painter().image(
                                        tex.id(),
                                        lk,
                                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                                        Color32::from_rgb(230, 200, 120),
                                    );
                                }
                            }
                            if lk_resp.clicked() {
                                lock = Some(i);
                            }
                        });
                    });
                });
                if !layer.styles.is_empty() {
                    let open = selected || self.effects_open.contains(&layer.id);
                    ui.horizontal(|ui| {
                        let (eye, eye_resp) = ui.allocate_exact_size(Vec2::new(30.0, 19.0), Sense::click());
                        icons.paint(ui.painter(), Icon::EyeOpen, Rect::from_center_size(eye.center(), Vec2::splat(12.0)), crate::ui::theme::ICON);
                        ui.label("Effects");
                        if eye_resp.clicked() {
                            if self.effects_open.contains(&layer.id) {
                                self.effects_open.retain(|id| *id != layer.id);
                            } else {
                                self.effects_open.push(layer.id);
                            }
                        }
                    });
                    if open {
                        for fx in layer.styles.labels() {
                            ui.horizontal(|ui| {
                                let (eye, _) = ui.allocate_exact_size(Vec2::new(30.0, 19.0), Sense::hover());
                                icons.paint(ui.painter(), Icon::EyeOpen, Rect::from_center_size(eye.center(), Vec2::splat(12.0)), crate::ui::theme::ICON);
                                ui.add_space(28.0);
                                ui.small(fx);
                            });
                        }
                    }
                }
            }
        });
        if let Some(i) = select {
            doc.active = i;
        }
        if let Some(i) = toggle {
            doc.layers[i].visible = !doc.layers[i].visible;
            doc.dirty = true;
            self.painted_gen = self.painted_gen.wrapping_add(1);
        }
        if let Some(i) = lock {
            doc.layers[i].locked = !doc.layers[i].locked;
        }
        if open_style {
            self.style_draft = doc.active_layer().styles.clone();
            self.style_open = true;
        }

        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_button(ui, &icons, Icon::Trash, "Delete layer").clicked() {
                let _ = doc.delete_active();
                self.painted_gen = self.painted_gen.wrapping_add(1);
            }
            if icon_button(ui, &icons, Icon::NewLayer, "Create a new layer").clicked() {
                let _ = doc.add_raster_layer("Layer");
                self.painted_gen = self.painted_gen.wrapping_add(1);
            }
            if icon_button(ui, &icons, Icon::NewGroup, "Create a new group").clicked() {
                doc.add_group();
            }
            if icon_button(ui, &icons, Icon::AdjustmentLayer, "Create new adjustment layer").clicked() {
                doc.add_adjustment(Adjustment::default_curves());
                self.painted_gen = self.painted_gen.wrapping_add(1);
            }
            if icon_button(ui, &icons, Icon::LayerMask, "Add layer mask").clicked() {
                doc.add_reveal_mask();
                self.painted_gen = self.painted_gen.wrapping_add(1);
            }
            if icon_button(ui, &icons, Icon::Fx, "Add a layer style").clicked() {
                open_style = true;
            }
            if icon_button(ui, &icons, Icon::Link, "Link layers").clicked() {
                let linked = !doc.active_layer().linked;
                doc.active_layer_mut().linked = linked;
            }
        });
        ui.add_space(4.0);
        if let LayerKind::Adjustment(adj) = doc.active_layer().kind.clone() {
            if !matches!(adj, Adjustment::Curves { .. } | Adjustment::Levels { .. }) {
                ui.separator();
                ui.strong(adj.label());
                let mut edited = adj.clone();
                adjustment_editor(ui, &mut edited);
                if format!("{edited:?}") != format!("{adj:?}") {
                    if let LayerKind::Adjustment(slot) = &mut doc.active_layer_mut().kind {
                        *slot = edited;
                        doc.dirty = true;
                        self.painted_gen = self.painted_gen.wrapping_add(1);
                    }
                }
            }
        }
        let _ = DropShadow::default();
    }

    fn adjust_panel(&mut self, ui: &mut egui::Ui) {
        self.refresh_histogram();
        let hist = self.hist_cache.unwrap_or(([0; 256], [0; 256], [0; 256], [0; 256]));
        ui.horizontal_wrapped(|ui| {
            for (label, adj) in [
                ("Curves", Adjustment::default_curves()),
                ("Levels", Adjustment::default_levels()),
                ("Vibrance", Adjustment::Vibrance { amount: 20.0 }),
                ("Hue/Sat", Adjustment::default_hue()),
                ("B/C", Adjustment::default_brightness()),
                ("Exposure", Adjustment::Exposure { exposure: 0.0, offset: 0.0, gamma: 1.0 }),
                ("Balance", Adjustment::ColorBalance { cyan_red: 0.0, magenta_green: 0.0, yellow_blue: 0.0, shadow_cyan_red: 0.0, highlight_cyan_red: 0.0 }),
                ("B&W", Adjustment::BlackWhite { r: 0.3, g: 0.59, b: 0.11 }),
            ] {
                if ui.small_button(label).clicked() {
                    self.with_doc(label, |d| {
                        d.add_adjustment(adj.clone());
                        Ok(())
                    });
                }
            }
        });
        let mut edited = None;
        let mut channel = self.curve_channel;
        if let Some(doc) = self.doc.as_mut() {
            if let LayerKind::Adjustment(adj) = &mut doc.active_layer_mut().kind {
                match adj {
                    Adjustment::Curves { .. } => {
                        if studio::histogram_curves(ui, &hist, adj, &mut channel) {
                            edited = Some(());
                        }
                    }
                    Adjustment::Levels { .. } => {
                        if studio::histogram_levels(ui, &hist, adj) {
                            edited = Some(());
                        }
                    }
                    other => {
                        ui.label("Live histogram");
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.0), Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, 3.0, Color32::from_rgb(32, 32, 32));
                        let max = (*hist.3.iter().max().unwrap_or(&1)).max(1) as f32;
                        for i in 0..256 {
                            let h = hist.3[i] as f32 / max * rect.height();
                            let x = rect.left() + rect.width() * i as f32 / 255.0;
                            painter.line_segment(
                                [Pos2::new(x, rect.bottom()), Pos2::new(x, rect.bottom() - h)],
                                egui::Stroke::new(1.0_f32, Color32::from_rgb(210, 210, 210)),
                            );
                        }
                        adjustment_editor(ui, other);
                        edited = Some(());
                    }
                }
            } else {
                ui.label("Select a Curves or Levels layer to edit it over the histogram.");
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.0), Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 3.0, Color32::from_rgb(32, 32, 32));
                let max = (*hist.3.iter().max().unwrap_or(&1)).max(1) as f32;
                for i in 0..256 {
                    let h = hist.3[i] as f32 / max * rect.height();
                    let x = rect.left() + rect.width() * i as f32 / 255.0;
                    painter.line_segment(
                        [Pos2::new(x, rect.bottom()), Pos2::new(x, rect.bottom() - h)],
                        egui::Stroke::new(1.0_f32, Color32::from_rgb(200, 208, 220)),
                    );
                }
            }
        }
        self.curve_channel = channel;
        if edited.is_some() {
            if let Some(doc) = self.doc.as_mut() {
                doc.dirty = true;
            }
            self.painted_gen = self.painted_gen.wrapping_add(1);
        }
    }

    fn history_panel(&mut self, ui: &mut egui::Ui) {
        let Some(history) = self.history.as_ref() else {
            ui.label("History appears after a document is opened.");
            return;
        };
        let mut jump = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (i, entry) in history.entries.iter().enumerate() {
                if ui.selectable_label(history.index == i, &entry.label).clicked() {
                    jump = Some(i);
                }
            }
        });
        if let Some(i) = jump {
            if let Some(doc) = self.history.as_mut().and_then(|h| h.jump(i)) {
                self.doc = Some(doc);
                self.mark_dirty_view();
            }
        }
        ui.horizontal(|ui| {
            if ui.button("Undo").clicked() { self.undo(); }
            if ui.button("Redo").clicked() { self.redo(); }
        });
    }

    fn color_panel(&mut self, ui: &mut egui::Ui) {
        let nav = self.nav_tex.clone();
        let view = Rect::from_min_max(Pos2::new(0.15, 0.15), Pos2::new(0.85, 0.85));
        let (dw, dh) = self.doc.as_ref().map(|d| (d.width as f32, d.height as f32)).unwrap_or((1.0, 1.0));
        studio::navigator(ui, nav.as_ref(), view, dw, dh);
        let Some(doc) = self.doc.as_mut() else {
            ui.label("Open a document to pick colors.");
            return;
        };
        let mut fg = doc.fg;
        if studio::color_square(ui, &mut fg) {
            doc.fg = fg;
        }
        ui.horizontal_wrapped(|ui| {
            for sw in self.swatches.clone() {
                let c = Color32::from_rgb(sw.r, sw.g, sw.b);
                if ui.add(egui::Button::new("").fill(c).min_size(Vec2::splat(16.0))).clicked() {
                    doc.fg = sw;
                }
            }
        });
    }

    fn properties_panel(&mut self, ui: &mut egui::Ui) {
        self.refresh_histogram();
        let hist = self.hist_cache.unwrap_or(([0; 256], [0; 256], [0; 256], [0; 256]));
        let mut channel = self.curve_channel;
        let mut clip = self.doc.as_ref().map(|d| d.active_layer().clip).unwrap_or(self.clip_below);
        let mut changed = false;
        let mut reset = false;
        {
            let Some(doc) = self.doc.as_mut() else {
                ui.label("No layer selected.");
                return;
            };
            let name = doc.active_layer().name.clone();
            let kind = doc.active_layer().subtype_label();
            ui.label(format!("{name}"));
            ui.small(kind);
            if let LayerKind::Text(text) = doc.active_layer().kind.clone() {
                let mut edited = text.clone();
                let mut opacity = (doc.active_layer().opacity * 100.0).round();
                let mut fill = (doc.active_layer().fill * 100.0).round();
                let bounds = doc.active_layer().pixels.as_ref().map(|px| text_bounds(px)).unwrap_or((edited.size * 4.0, edited.size));
                ui.horizontal(|ui| {
                    ui.label("X");
                    ui.add(egui::DragValue::new(&mut edited.x).suffix(" px"));
                    ui.label("Y");
                    ui.add(egui::DragValue::new(&mut edited.y).suffix(" px"));
                });
                ui.horizontal(|ui| {
                    ui.label("W");
                    ui.label(format!("{:.0} px", bounds.0));
                    ui.label("H");
                    ui.label(format!("{:.0} px", bounds.1));
                });
                ui.horizontal(|ui| {
                    ui.label("Opacity");
                    ui.add(egui::Slider::new(&mut opacity, 0.0..=100.0).show_value(true).suffix("%"));
                });
                ui.horizontal(|ui| {
                    ui.label("Fill");
                    ui.add(egui::Slider::new(&mut fill, 0.0..=100.0).show_value(true).suffix("%"));
                });
                ui.label("Character");
                ui.horizontal(|ui| {
                    ui.label(if edited.bold { "Sans Bold" } else { "Sans" });
                    ui.checkbox(&mut edited.bold, "Bold");
                });
                ui.horizontal(|ui| {
                    ui.label("Size");
                    ui.add(egui::DragValue::new(&mut edited.size).range(6.0..=240.0).suffix(" pt"));
                    ui.label("Tracking");
                    ui.add(egui::DragValue::new(&mut edited.tracking).range(-4.0..=20.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Color");
                    let mut color = Color32::from_rgb(edited.color[0], edited.color[1], edited.color[2]);
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        edited.color = [color.r(), color.g(), color.b(), edited.color[3]];
                    }
                });
                ui.label("Paragraph");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut edited.align, TextAlign::Left, "Left");
                    ui.selectable_value(&mut edited.align, TextAlign::Center, "Center");
                    ui.selectable_value(&mut edited.align, TextAlign::Right, "Right");
                });
                if (opacity / 100.0 - doc.active_layer().opacity).abs() > 0.001 {
                    doc.set_active_opacity(opacity / 100.0);
                    changed = true;
                }
                if (fill / 100.0 - doc.active_layer().fill).abs() > 0.001 {
                    doc.active_layer_mut().fill = fill / 100.0;
                    changed = true;
                }
                if format!("{edited:?}") != format!("{text:?}") {
                    let _ = doc.update_text_active(edited);
                    changed = true;
                }
            }
            if let LayerKind::Adjustment(adj) = &mut doc.active_layer_mut().kind {
                match adj {
                    Adjustment::Curves { .. } => {
                        changed |= studio::histogram_curves(ui, &hist, adj, &mut channel);
                    }
                    Adjustment::Levels { .. } => {
                        changed |= studio::histogram_levels(ui, &hist, adj);
                    }
                    Adjustment::HueSaturation { .. } => {
                        changed |= studio::hue_panel(ui, adj);
                    }
                    other => adjustment_editor(ui, other),
                }
            }
            if matches!(doc.active_layer().kind, LayerKind::Adjustment(_)) {
                let mut visible = doc.active_layer().visible;
                if ui.checkbox(&mut visible, "Adjustment visible").changed() {
                    doc.active_layer_mut().visible = visible;
                    changed = true;
                }
                ui.checkbox(&mut clip, "Clip to layer below");
                if ui.add(
                    egui::Button::new("Reset to defaults")
                        .rounding(11.0)
                        .min_size(Vec2::new(ui.available_width(), 24.0)),
                ).clicked() {
                    reset = true;
                }
            }
        }
        self.curve_channel = channel;
        self.clip_below = clip;
        if let Some(doc) = self.doc.as_mut() {
            if doc.active_layer().clip != clip {
                doc.active_layer_mut().clip = clip;
                doc.dirty = true;
                self.painted_gen = self.painted_gen.wrapping_add(1);
            }
        }
        if reset {
            if let Some(doc) = self.doc.as_mut() {
                if let LayerKind::Adjustment(slot) = &mut doc.active_layer_mut().kind {
                    *slot = match &*slot {
                        Adjustment::Curves { .. } => Adjustment::default_curves(),
                        Adjustment::Levels { .. } => Adjustment::default_levels(),
                        Adjustment::HueSaturation { .. } => Adjustment::default_hue(),
                        other => other.clone(),
                    };
                    changed = true;
                }
            }
        }
        if changed {
            if let Some(doc) = self.doc.as_mut() {
                doc.dirty = true;
            }
            self.painted_gen = self.painted_gen.wrapping_add(1);
        }
    }

    fn layer_style_dialog(&mut self, ctx: &egui::Context) {
        if !self.style_open {
            return;
        }
        let mut apply = false;
        let mut cancel = false;
        let layer_name = self.doc.as_ref().map(|d| d.active_layer().name.clone()).unwrap_or_default();
        egui::Window::new(format!("Layer Style · {layer_name}"))
            .collapsible(false)
            .resizable(false)
            .default_width(760.0)
            .min_width(760.0)
            .min_height(500.0)
            .default_pos(Pos2::new(280.0, 80.0))
            .show(ctx, |ui| {
                ui.set_min_size(Vec2::new(740.0, 470.0));
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(190.0);
                        ui.set_min_width(190.0);
                        ui.label(egui::RichText::new("Styles").color(crate::ui::theme::MUTED));
                        let pages = [
                            "Bevel & Emboss", "Stroke", "Inner Shadow", "Inner Glow",
                            "Color Overlay", "Gradient Overlay", "Outer Glow", "Drop Shadow",
                        ];
                        let page_ids = [0u8, 1, 2, 3, 5, 6, 7, 8];
                        for (name, id) in pages.iter().zip(page_ids) {
                            let mut on = self.style_enabled(id);
                            let selected = self.style_page == id;
                            ui.horizontal(|ui| {
                                if selected {
                                    ui.painter().rect_filled(ui.max_rect(), 0.0, crate::ui::theme::ROW_ON);
                                }
                                if ui.checkbox(&mut on, "").changed() {
                                    self.set_style_enabled(id, on);
                                    self.painted_gen = self.painted_gen.wrapping_add(1);
                                }
                                if ui.selectable_label(selected, *name).clicked() {
                                    self.style_page = id;
                                    if !self.style_enabled(id) {
                                        self.set_style_enabled(id, true);
                                    }
                                }
                            });
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_width(380.0);
                        ui.set_min_width(380.0);
                        ui.strong(match self.style_page {
                            0 => "Bevel & Emboss",
                            1 => "Stroke",
                            2 => "Inner Shadow",
                            3 => "Inner Glow",
                            5 => "Color Overlay",
                            6 => "Gradient Overlay",
                            7 => "Outer Glow",
                            _ => "Drop Shadow",
                        });
                        ui.separator();
                        self.style_controls(ui);
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_width(126.0);
                        ui.set_min_width(126.0);
                        if ui.add(egui::Button::new("OK").fill(crate::ui::theme::ACCENT_DEEP).min_size(Vec2::new(102.0, 28.0))).clicked() {
                            apply = true;
                        }
                        if ui.add(egui::Button::new("Cancel").min_size(Vec2::new(102.0, 28.0))).clicked() {
                            cancel = true;
                        }
                        if ui.add(egui::Button::new("Reset to Default").min_size(Vec2::new(102.0, 28.0))).clicked() {
                            self.style_draft = crate::engine::styles::LayerStyles::default();
                            self.painted_gen = self.painted_gen.wrapping_add(1);
                        }
                        ui.checkbox(&mut self.style_preview, "Preview");
                        let (sw, _) = ui.allocate_exact_size(Vec2::splat(100.0), Sense::hover());
                        ui.painter().rect_filled(sw, 0.0, Color32::from_rgb(86, 86, 86));
                        if let Some(tex) = self.thumbs.iter().find(|(id, _, _)| {
                            self.doc.as_ref().map(|d| d.active_layer().id == *id).unwrap_or(false)
                        }) {
                            ui.painter().image(tex.1.id(), sw.shrink(8.0), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                        }
                    });
                });
            });
        if self.style_preview && self.style_open {
            // Keep the canvas on the draft styles while Preview is checked.
            self.canvas_gen = 0;
        }
        if cancel {
            self.style_open = false;
            self.painted_gen = self.painted_gen.wrapping_add(1);
        }
        if apply {
            if let Some(doc) = self.doc.as_mut() {
                doc.active_layer_mut().styles = self.style_draft.clone();
                doc.dirty = true;
            }
            self.painted_gen = self.painted_gen.wrapping_add(1);
            self.style_open = false;
        }
    }

    fn style_enabled(&self, page: u8) -> bool {
        match page {
            0 => self.style_draft.bevel.is_some(),
            1 => self.style_draft.stroke.is_some(),
            2 => self.style_draft.inner_shadow.is_some(),
            3 => self.style_draft.inner_glow.is_some(),
            4 => self.style_draft.satin.is_some(),
            5 => self.style_draft.color_overlay.is_some(),
            6 => self.style_draft.gradient_overlay.is_some(),
            7 => self.style_draft.outer_glow.is_some(),
            _ => self.style_draft.drop_shadow.is_some(),
        }
    }

    fn set_style_enabled(&mut self, page: u8, on: bool) {
        use crate::engine::styles::*;
        match page {
            0 => self.style_draft.bevel = on.then_some(BevelEmboss { depth: 100.0, size: 8.0, angle: 120.0, highlight: [255,255,255,255], shadow: [0,0,0,255] }),
            1 => self.style_draft.stroke = on.then_some(StrokeStyle { color: [255,255,255,255], size: 3.0, opacity: 1.0 }),
            2 => self.style_draft.inner_shadow = on.then_some(InnerShadow { color: [0,0,0,255], opacity: 0.45, angle: 120.0, distance: 6.0, size: 8.0 }),
            3 => self.style_draft.inner_glow = on.then_some(InnerGlow { color: [255, 244, 196, 255], opacity: 0.7, size: 10.0 }),
            4 => self.style_draft.satin = on.then_some(Satin { color: [0, 0, 0, 255], opacity: 0.4, angle: 120.0, distance: 8.0, size: 10.0 }),
            5 => self.style_draft.color_overlay = on.then_some(ColorOverlay { color: [38,128,235,255], opacity: 0.6 }),
            6 => self.style_draft.gradient_overlay = on.then_some(GradientOverlay { start: [38, 128, 235, 255], end: [255, 255, 255, 255], opacity: 0.55, angle: 90.0 }),
            7 => self.style_draft.outer_glow = on.then_some(OuterGlow { color: [38, 128, 235, 255], opacity: 0.85, size: 18.0, spread: 6.0, range: 50.0, blend: "Screen".into() }),
            8 => self.style_draft.drop_shadow = on.then_some(DropShadow::default()),
            _ => {}
        }
    }

    fn style_controls(&mut self, ui: &mut egui::Ui) {
        match self.style_page {
            0 => {
                if let Some(bevel) = self.style_draft.bevel.as_mut() {
                    ui.add(egui::Slider::new(&mut bevel.depth, 1.0..=200.0).text("Depth"));
                    ui.add(egui::Slider::new(&mut bevel.size, 1.0..=40.0).text("Size"));
                    ui.add(egui::Slider::new(&mut bevel.angle, 0.0..=360.0).text("Angle"));
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            1 => {
                if let Some(stroke) = self.style_draft.stroke.as_mut() {
                    style_opacity(ui, &mut stroke.opacity);
                    style_color(ui, &mut stroke.color);
                    ui.add(egui::Slider::new(&mut stroke.size, 1.0..=40.0).text("Size"));
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            2 => {
                if let Some(shadow) = self.style_draft.inner_shadow.as_mut() {
                    style_opacity(ui, &mut shadow.opacity);
                    style_color(ui, &mut shadow.color);
                    ui.add(egui::Slider::new(&mut shadow.distance, 0.0..=40.0).text("Distance"));
                    ui.add(egui::Slider::new(&mut shadow.size, 0.0..=60.0).text("Size"));
                    ui.add(egui::Slider::new(&mut shadow.angle, 0.0..=360.0).text("Angle"));
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            3 => {
                if let Some(glow) = self.style_draft.inner_glow.as_mut() {
                    style_opacity(ui, &mut glow.opacity);
                    style_color(ui, &mut glow.color);
                    ui.add(egui::Slider::new(&mut glow.size, 1.0..=80.0).text("Size"));
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            4 => {
                if let Some(satin) = self.style_draft.satin.as_mut() {
                    style_opacity(ui, &mut satin.opacity);
                    style_color(ui, &mut satin.color);
                    ui.add(egui::Slider::new(&mut satin.distance, 0.0..=40.0).text("Distance"));
                    ui.add(egui::Slider::new(&mut satin.size, 1.0..=60.0).text("Size"));
                    ui.add(egui::Slider::new(&mut satin.angle, 0.0..=360.0).text("Angle"));
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            5 => {
                if let Some(overlay) = self.style_draft.color_overlay.as_mut() {
                    style_opacity(ui, &mut overlay.opacity);
                    style_color(ui, &mut overlay.color);
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            6 => {
                if let Some(gradient) = self.style_draft.gradient_overlay.as_mut() {
                    style_opacity(ui, &mut gradient.opacity);
                    ui.horizontal(|ui| {
                        ui.label("Start");
                        style_color(ui, &mut gradient.start);
                        ui.label("End");
                        style_color(ui, &mut gradient.end);
                    });
                    ui.add(egui::Slider::new(&mut gradient.angle, 0.0..=360.0).text("Angle"));
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            7 => {
                if let Some(glow) = self.style_draft.outer_glow.as_mut() {
                    ui.horizontal(|ui| {
                        ui.label("Blend Mode");
                        egui::ComboBox::from_id_salt("glow-blend")
                            .selected_text(&glow.blend)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut glow.blend, "Screen".into(), "Screen");
                                ui.selectable_value(&mut glow.blend, "Normal".into(), "Normal");
                            });
                    });
                    style_opacity(ui, &mut glow.opacity);
                    style_color(ui, &mut glow.color);
                    style_slider(ui, "Spread", &mut glow.spread, 0.0..=100.0, "");
                    style_slider(ui, "Size", &mut glow.size, 1.0..=80.0, " px");
                    style_slider(ui, "Range", &mut glow.range, 1.0..=100.0, "");
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
            _ => {
                if let Some(shadow) = self.style_draft.drop_shadow.as_mut() {
                    ui.horizontal(|ui| {
                        ui.label("Blend Mode");
                        egui::ComboBox::from_id_salt("shadow-blend")
                            .selected_text(&shadow.blend)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut shadow.blend, "Multiply".into(), "Multiply");
                                ui.selectable_value(&mut shadow.blend, "Normal".into(), "Normal");
                            });
                    });
                    style_opacity(ui, &mut shadow.opacity);
                    ui.horizontal(|ui| {
                        ui.label("Angle");
                        angle_dial(ui, &mut shadow.angle);
                        ui.add(egui::DragValue::new(&mut shadow.angle).range(0.0..=360.0).suffix("°"));
                    });
                    style_slider(ui, "Distance", &mut shadow.distance, 0.0..=80.0, " px");
                    style_slider(ui, "Spread", &mut shadow.spread, 0.0..=100.0, " %");
                    style_slider(ui, "Size", &mut shadow.size, 0.0..=80.0, " px");
                    ui.horizontal(|ui| {
                        ui.label("Contour");
                        egui::ComboBox::from_id_salt("shadow-contour")
                            .selected_text(&shadow.contour)
                            .show_ui(ui, |ui| {
                                for name in ["Linear", "Cone", "Gaussian", "Half Round"] {
                                    ui.selectable_value(&mut shadow.contour, name.into(), name);
                                }
                            });
                    });
                    style_color(ui, &mut shadow.color);
                } else {
                    ui.label("Enable the effect to edit its controls.");
                }
            }
        }
    }

    fn refresh_histogram(&mut self) {
        if self.hist_gen == self.painted_gen {
            return;
        }
        let Some(doc) = self.doc.as_ref() else {
            self.hist_cache = None;
            return;
        };
        if let Ok(img) = doc.composite() {
            self.hist_cache = Some(img.histogram());
            self.hist_gen = self.painted_gen;
        }
    }

    fn refresh_thumbs(&mut self, ctx: &egui::Context) {
        let layer_count = self.doc.as_ref().map(|d| d.layers.len()).unwrap_or(0);
        if self.thumb_gen == self.painted_gen && self.thumbs.len() == layer_count {
            return;
        }
        self.thumbs.clear();
        let Some(doc) = self.doc.as_ref() else { return };
        for layer in &doc.layers {
            let thumb = if let Some(px) = &layer.pixels {
                studio::raster_thumb(ctx, format!("thumb-{}", layer.id), px)
            } else {
                studio::adjustment_thumb(ctx, format!("thumb-{}", layer.id), &layer.name)
            };
            let mask = layer.mask.as_ref().map(|m| {
                let mut rgba = vec![0u8; m.data.len() * 4];
                for (i, v) in m.data.iter().enumerate() {
                    rgba[i * 4] = *v;
                    rgba[i * 4 + 1] = *v;
                    rgba[i * 4 + 2] = *v;
                    rgba[i * 4 + 3] = 255;
                }
                let image = studio::thumb_image(&rgba, m.width, m.height, 28, 32);
                ctx.load_texture(format!("mask-{}", layer.id), image, TextureOptions::NEAREST)
            });
            self.thumbs.push((layer.id, thumb, mask));
        }
        if let Some(tex) = &self.canvas_tex {
            self.nav_tex = Some(tex.clone());
        }
        self.thumb_gen = self.painted_gen;
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_size();
        let (rect, response) = ui.allocate_exact_size(avail, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, crate::ui::theme::CANVAS);

        let Some(doc) = self.doc.as_ref() else {
            painter.text(
                rect.center() - Vec2::new(0.0, 36.0),
                egui::Align2::CENTER_CENTER,
                "LibrePix\nCreate a document or open an image to start editing",
                egui::FontId::proportional(22.0),
                crate::ui::theme::MUTED,
            );
            let button_rect = Rect::from_center_size(rect.center() + Vec2::new(0.0, 48.0), Vec2::new(280.0, 40.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(button_rect), |ui| {
                ui.horizontal(|ui| {
                    if ui.button("New document").clicked() {
                        self.request_new();
                    }
                    if ui.button("Open image").clicked() {
                        self.request_open();
                    }
                });
            });
            return;
        };
        let doc_w = doc.width as f32;
        let doc_h = doc.height as f32;
        if self.zoom <= 0.0 {
            let zx = (rect.width() - 40.0) / doc_w;
            let zy = (rect.height() - 40.0) / doc_h;
            self.zoom = zx.min(zy).clamp(0.05, 8.0);
            self.pan = Vec2::ZERO;
        }
        let img_size = Vec2::new(doc_w * self.zoom, doc_h * self.zoom);
        let origin = rect.center() - img_size * 0.5 + self.pan;
        let image_rect = Rect::from_min_size(origin, img_size);

        if self.prefs.checkerboard {
            draw_checker(&painter, image_rect, self.zoom);
        } else {
            painter.rect_filled(image_rect, 0.0, Color32::WHITE);
        }
        if let Some(tex) = &self.canvas_tex {
            painter.image(tex.id(), image_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        painter.rect_stroke(image_rect, 0.0, egui::Stroke::new(1.0, crate::ui::theme::LINE));

        if self.prefs.show_rulers {
            draw_rulers(&painter, rect, image_rect, self.zoom, doc.width, doc.height);
        }

        if let Some(sel) = &doc.selection {
            if let Some((x0, y0, x1, y1)) = sel.bounds() {
                let a = origin + Vec2::new(x0 as f32 * self.zoom, y0 as f32 * self.zoom);
                let b = origin + Vec2::new((x1 + 1) as f32 * self.zoom, (y1 + 1) as f32 * self.zoom);
                draw_marching_ants(&painter, Rect::from_two_pos(a, b), self.ants);
            }
        }
        if self.transform_on {
            painter.rect_stroke(image_rect, 0.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(120, 170, 255)));
            for p in [
                image_rect.left_top(),
                image_rect.center_top(),
                image_rect.right_top(),
                image_rect.left_center(),
                image_rect.right_center(),
                image_rect.left_bottom(),
                image_rect.center_bottom(),
                image_rect.right_bottom(),
            ] {
                let h = Rect::from_center_size(p, Vec2::splat(7.0));
                painter.rect_filled(h, 1.0, Color32::WHITE);
                painter.rect_stroke(h, 1.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(40, 80, 180)));
            }
        }
        if let Some(pos) = response.hover_pos() {
            let (ix, iy) = ((pos.x - origin.x) / self.zoom.max(0.01), (pos.y - origin.y) / self.zoom.max(0.01));
            self.cursor = Some((ix, iy));
            if matches!(self.tool, Tool::Brush | Tool::Pencil | Tool::Eraser | Tool::Clone) {
                let r = self.brush.size * self.zoom * 0.5;
                painter.circle_stroke(pos, r.max(2.0), egui::Stroke::new(1.0_f32, Color32::from_rgb(240, 240, 240)));
                painter.circle_stroke(pos, (r - 1.0).max(1.0), egui::Stroke::new(1.0_f32, Color32::from_rgb(20, 20, 20)));
            }
        }
        if let Some((x0, y0, x1, y1)) = self.crop_rect {
            let a = origin + Vec2::new(x0.min(x1) as f32 * self.zoom, y0.min(y1) as f32 * self.zoom);
            let b = origin + Vec2::new((x0.max(x1) + 1) as f32 * self.zoom, (y0.max(y1) + 1) as f32 * self.zoom);
            painter.rect_stroke(Rect::from_two_pos(a, b), 0.0, egui::Stroke::new(1.5, crate::ui::theme::COPPER));
        }

        if self.prefs.zoom_with_wheel {
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if response.hovered() && scroll.abs() > 0.0 {
                let factor = if scroll > 0.0 { 1.1 } else { 1.0 / 1.1 };
                self.zoom = (self.zoom * factor).clamp(0.05, 32.0);
            }
        }

        let zoom = self.zoom;
        let to_image = |pos: Pos2| -> (f32, f32) {
            ((pos.x - origin.x) / zoom, (pos.y - origin.y) / zoom)
        };

        let pan_mode = self.tool == Tool::Hand || self.space_pan || response.dragged_by(PointerButton::Middle);
        if pan_mode && (response.dragged() || response.dragged_by(PointerButton::Middle)) {
            self.pan += response.drag_delta();
            return;
        }

        if self.tool == Tool::Zoom && response.clicked() {
            if ui.input(|i| i.modifiers.alt) || self.zoom_out {
                self.zoom = (self.zoom / 1.25).max(0.05);
            } else {
                self.zoom = (self.zoom * 1.25).min(32.0);
            }
            return;
        }

        if let Some(pos) = response.interact_pointer_pos() {
            let (ix, iy) = to_image(pos);
            if response.drag_started() || response.clicked() {
                self.pointer_down(ix, iy, response.clicked() && !response.dragged());
            }
            if response.dragged() {
                self.pointer_drag(ix, iy);
            }
        }
        if response.drag_stopped() || (response.clicked() && self.drag_start.is_some()) {
            if let Some(pos) = response.interact_pointer_pos() {
                let (ix, iy) = to_image(pos);
                self.pointer_up(ix, iy);
            } else {
                self.pointer_up_cancel();
            }
        }
    }

    fn pointer_down(&mut self, x: f32, y: f32, click_only: bool) {
        self.drag_start = Some((x, y));
        self.last_paint = Some((x, y));
        match self.tool {
            Tool::SpotHeal => {
                if let Some(doc) = self.doc.as_mut() {
                    if let Err(e) = doc.heal_stamp(x, y, self.brush.size) {
                        self.status = e.to_string();
                    } else {
                        self.mark_dirty_view();
                    }
                }
            }
            Tool::Brush | Tool::Pencil | Tool::Eraser => {
                if self.paint_mask {
                    if let Some(doc) = self.doc.as_mut() {
                        let _ = doc.paint_mask_stamp(x, y, self.brush.size, self.tool != Tool::Eraser);
                        self.mark_dirty_view();
                    }
                    return;
                }
                let mut settings = self.brush;
                if self.tool == Tool::Pencil {
                    settings.hardness = 1.0;
                    settings.size = settings.size.min(8.0).max(1.0);
                }
                let erase = self.tool == Tool::Eraser;
                if let Some(doc) = self.doc.as_mut() {
                    if let Err(e) = doc.paint_stamp(x, y, settings, erase) {
                        self.status = e.to_string();
                    } else {
                        self.mark_dirty_view();
                    }
                }
            }
            Tool::Pen => {
                self.pen_pts.push((x, y));
                if self.pen_pts.len() >= 2 {
                    let a = self.pen_pts[self.pen_pts.len() - 2];
                    let b = (x, y);
                    let fg = self.doc.as_ref().map(|d| d.fg).unwrap_or(Rgba::BLACK);
                    self.with_doc("Pen", |d| {
                        d.add_shape_layer(ShapeLayer {
                            kind: ShapeKind::Line,
                            x0: a.0,
                            y0: a.1,
                            x1: b.0,
                            y1: b.1,
                            fill: fg.to_array(),
                            stroke: fg.to_array(),
                            stroke_width: 2.0,
                            filled: false,
                            radius: 0.0,
                            sides: 6,
                        })
                    });
                }
            }
            Tool::Clone => {
                if self.clone_source.is_none() {
                    self.clone_source = Some((x, y));
                    self.status = "Clone source set. Drag to paint from that point.".into();
                } else if let (Some(src), Some(doc)) = (self.clone_source, self.doc.as_mut()) {
                    if self.clone_snapshot.is_none() {
                        self.clone_snapshot = doc.composite().ok();
                    }
                    if let Some(snap) = self.clone_snapshot.clone() {
                        let _ = doc.clone_stamp_at((x, y), src, self.brush, &snap);
                        self.mark_dirty_view();
                    }
                }
            }
            Tool::Eyedropper => {
                if let Some(doc) = self.doc.as_mut() {
                    let sampled = if self.sample_radius > 0 {
                        doc.eyedrop_average(x as i32, y as i32, self.sample_radius)
                    } else {
                        doc.eyedrop(x as i32, y as i32)
                    };
                    match sampled {
                        Ok(c) => {
                            doc.fg = c;
                            self.status = format!("Sampled #{:02X}{:02X}{:02X}", c.r, c.g, c.b);
                        }
                        Err(e) => self.status = e.to_string(),
                    }
                }
            }
            Tool::Fill => {
                let tol = self.fill_tolerance;
                self.with_doc("Fill", |d| d.fill_at(x as i32, y as i32, tol));
            }
            Tool::Wand => {
                let tol = self.wand_tolerance;
                if let Some(doc) = self.doc.as_mut() {
                    if let Ok(img) = doc.composite() {
                        let sel = Selection::magic_wand(&img, x as i32, y as i32, tol, self.wand_contiguous);
                        let mode = self.sel_mode;
                        apply_selection_mode(doc, sel, mode);
                        self.status = "Magic wand selection".into();
                        self.mark_dirty_view();
                    }
                }
            }
            Tool::Lasso => {
                self.lasso_pts.clear();
                self.lasso_pts.push((x as i32, y as i32));
            }
            Tool::Text if click_only => {
                self.text_draft.x = x;
                self.text_draft.y = y;
                self.dialog = Dialog::Text;
            }
            Tool::Move => {}
            _ => {}
        }
    }

    fn pointer_drag(&mut self, x: f32, y: f32) {
        match self.tool {
            Tool::SpotHeal => {
                if let Some(doc) = self.doc.as_mut() {
                    let _ = doc.heal_stamp(x, y, self.brush.size);
                    self.mark_dirty_view();
                }
            }
            Tool::Brush | Tool::Pencil | Tool::Eraser => {
                if let Some(prev) = self.last_paint {
                    let mut settings = self.brush;
                    if self.tool == Tool::Pencil {
                        settings.hardness = 1.0;
                        settings.size = settings.size.min(8.0).max(1.0);
                    }
                    let erase = self.tool == Tool::Eraser;
                    if let Some(doc) = self.doc.as_mut() {
                        let _ = doc.paint_stroke(prev, (x, y), settings, erase);
                        self.mark_dirty_view();
                    }
                }
                self.last_paint = Some((x, y));
            }
            Tool::Clone => {
                if let (Some(src0), Some(start), Some(doc)) = (self.clone_source, self.drag_start, self.doc.as_mut()) {
                    if let Some(snap) = self.clone_snapshot.clone() {
                        let src = (src0.0 + (x - start.0), src0.1 + (y - start.1));
                        let _ = doc.clone_stamp_at((x, y), src, self.brush, &snap);
                        self.mark_dirty_view();
                    }
                }
            }
            Tool::Move => {
                if let Some(prev) = self.last_paint {
                    let dx = (x - prev.0).round() as i32;
                    let dy = (y - prev.1).round() as i32;
                    if dx != 0 || dy != 0 {
                        if let Some(doc) = self.doc.as_mut() {
                            doc.move_active_by(dx, dy);
                            self.mark_dirty_view();
                        }
                        self.last_paint = Some((x, y));
                    }
                }
            }
            Tool::Lasso => {
                self.lasso_pts.push((x as i32, y as i32));
            }
            Tool::RectSelect | Tool::EllipseSelect | Tool::Crop | Tool::RectShape | Tool::EllipseShape | Tool::LineShape | Tool::Gradient => {
                self.last_paint = Some((x, y));
            }
            _ => {}
        }
    }

    fn pointer_up(&mut self, x: f32, y: f32) {
        let start = self.drag_start;
        match self.tool {
            Tool::Brush | Tool::Pencil | Tool::Eraser | Tool::Clone | Tool::Move | Tool::SpotHeal => {
                let label = match self.tool {
                    Tool::Eraser => "Eraser",
                    Tool::Clone => "Clone",
                    Tool::Move => "Move",
                    Tool::Pencil => "Pencil",
                    Tool::SpotHeal => "Spot Healing",
                    _ => "Brush",
                };
                self.commit(label);
            }
            Tool::RectSelect | Tool::EllipseSelect => {
                if let (Some((x0, y0)), Some(doc)) = (start, self.doc.as_mut()) {
                    let sel = if self.tool == Tool::RectSelect {
                        Selection::rect(doc.width, doc.height, x0 as i32, y0 as i32, x as i32, y as i32)
                    } else {
                        Selection::ellipse(doc.width, doc.height, x0 as i32, y0 as i32, x as i32, y as i32)
                    };
                    apply_selection_mode(doc, sel, self.sel_mode);
                    self.status = "Selection updated".into();
                    self.commit("Select");
                }
            }
            Tool::Lasso => {
                if let Some(doc) = self.doc.as_mut() {
                    let sel = Selection::polygon(doc.width, doc.height, &self.lasso_pts);
                    apply_selection_mode(doc, sel, self.sel_mode);
                    self.commit("Lasso");
                }
                self.lasso_pts.clear();
            }
            Tool::Crop => {
                if let Some((x0, y0)) = start {
                    self.crop_rect = Some((x0 as i32, y0 as i32, x as i32, y as i32));
                    let xa = x0.min(x) as i32;
                    let ya = y0.min(y) as i32;
                    let w = (x0 - x).abs().round() as u32;
                    let h = (y0 - y).abs().round() as u32;
                    if w > 1 && h > 1 {
                        self.crop_rect = Some((xa, ya, xa + w as i32, ya + h as i32));
                        self.status = "Crop ready. Apply or Cancel from the options bar.".into();
                    }
                }
            }
            Tool::Gradient => {
                if let Some(from) = start {
                    let kind = self.gradient_kind;
                    let transparent = self.gradient_transparent;
                    self.with_doc("Gradient", |d| d.gradient_shaped(from, (x, y), kind, transparent));
                }
            }
            Tool::PolyLasso => {
                self.poly_pts.push((x as i32, y as i32));
                self.status = format!("Polygonal lasso: {} points. Press Enter to close.", self.poly_pts.len());
            }
            Tool::RectShape | Tool::EllipseShape | Tool::LineShape => {
                if let Some((x0, y0)) = start {
                    let kind = match self.tool {
                        Tool::EllipseShape => ShapeKind::Ellipse,
                        Tool::LineShape => ShapeKind::Line,
                        _ => ShapeKind::Rectangle,
                    };
                    let fg = self.doc.as_ref().map(|d| d.fg).unwrap_or(Rgba::BLACK);
                    let bg = self.doc.as_ref().map(|d| d.bg).unwrap_or(Rgba::WHITE);
                    let shape = ShapeLayer {
                        kind,
                        x0, y0, x1: x, y1: y,
                        fill: fg.to_array(),
                        stroke: bg.to_array(),
                        stroke_width: if kind == ShapeKind::Line { self.brush.size.max(1.0) } else { self.shape_stroke },
                        filled: kind != ShapeKind::Line,
                        radius: self.shape_radius,
                        sides: 6,
                    };
                    let shape = if self.shape_radius > 1.0 && kind == ShapeKind::Rectangle {
                        ShapeLayer { kind: ShapeKind::RoundedRect, ..shape }
                    } else {
                        shape
                    };
                    self.with_doc("Shape", |d| d.add_shape_layer(shape.clone()));
                }
            }
            _ => {}
        }
        self.drag_start = None;
        self.last_paint = None;
        self.clone_snapshot = None;
    }

    fn pointer_up_cancel(&mut self) {
        self.drag_start = None;
        self.last_paint = None;
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        match &self.dialog {
            Dialog::None => {}
            Dialog::Error(_) | Dialog::New | Dialog::About | Dialog::Prefs | Dialog::ImageSize
            | Dialog::CanvasSize | Dialog::Export | Dialog::Filter | Dialog::AdjustDirect
            | Dialog::Text | Dialog::Shortcuts | Dialog::Unsaved { .. } => {}
        }
        // Render dialogs by matching owned state carefully.
        if matches!(self.dialog, Dialog::None) {
            return;
        }
        let mut close = false;
        match &mut self.dialog {
            Dialog::None => {}
            Dialog::Error(msg) => {
                let text = msg.clone();
                egui::Window::new("LibrePix").collapsible(false).resizable(false).show(ctx, |ui| {
                    ui.label(text);
                    if ui.button("OK").clicked() { close = true; }
                });
            }
            Dialog::New => {
                egui::Window::new("New document").collapsible(false).show(ctx, |ui| {
                    ui.add(egui::DragValue::new(&mut self.new_w).prefix("Width ").range(1..=16384));
                    ui.add(egui::DragValue::new(&mut self.new_h).prefix("Height ").range(1..=16384));
                    ui.horizontal(|ui| {
                        ui.label("Background");
                        ui.color_edit_button_srgba(&mut self.new_bg);
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Create").clicked() {
                            self.create_document();
                        }
                        if ui.button("Cancel").clicked() { close = true; }
                    });
                });
            }
            Dialog::About => {
                egui::Window::new("About LibrePix")
                    .collapsible(false)
                    .resizable(false)
                    .default_width(640.0)
                    .default_pos(Pos2::new(400.0, 36.0))
                    .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(tex) = &self.icon_tex {
                            ui.image((tex.id(), egui::vec2(84.0, 84.0)));
                        }
                        ui.heading("LibrePix  v1.0.0");
                        ui.label(egui::RichText::new("Native photo and image editor").color(crate::ui::theme::MUTED));
                        ui.add_space(8.0);
                        ui.label("Developed by Yeasin Arafat Sadiq — Software developer");
                        ui.horizontal(|ui| {
                            ui.hyperlink_to("librepix.sadiqtbh.app", "https://librepix.sadiqtbh.app");
                            ui.hyperlink_to("sadiqtbh.dev", "https://sadiqtbh.dev");
                            ui.hyperlink_to("github.com/sadiqtbh", "https://github.com/sadiqtbh");
                            ui.hyperlink_to("mail@sadiqtbh.dev", "mailto:mail@sadiqtbh.dev");
                        });
                        ui.label(egui::RichText::new("MIT OR Apache-2.0  ·  © 2026 Yeasin Arafat Sadiq").small().color(crate::ui::theme::MUTED));
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(egui::RichText::new("More apps by Yeasin Arafat Sadiq").color(crate::ui::theme::MUTED));
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        egui::Grid::new("about-apps").num_columns(3).spacing([10.0, 8.0]).min_col_width(190.0).show(ui, |ui| {
                            for (i, (name, url, blurb)) in MORE_APPS.iter().enumerate() {
                                ui.allocate_ui(Vec2::new(190.0, 36.0), |ui| {
                                    ui.hyperlink_to(*name, *url);
                                    ui.small(egui::RichText::new(*blurb).color(crate::ui::theme::MUTED));
                                });
                                if i % 3 == 2 {
                                    ui.end_row();
                                }
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new("OK").fill(crate::ui::theme::ACCENT_DEEP).min_size(Vec2::new(86.0, 28.0))).clicked() {
                            close = true;
                        }
                    });
                });
            }
            Dialog::Prefs => {
                egui::Window::new("Preferences").collapsible(false).show(ctx, |ui| {
                    ui.checkbox(&mut self.prefs.dark_theme, "Dark studio theme");
                    ui.checkbox(&mut self.prefs.checkerboard, "Transparency checkerboard");
                    ui.checkbox(&mut self.prefs.zoom_with_wheel, "Zoom with mouse wheel");
                    ui.checkbox(&mut self.prefs.show_rulers, "Show rulers");
                    ui.add(egui::DragValue::new(&mut self.prefs.default_width).prefix("Default width "));
                    ui.add(egui::DragValue::new(&mut self.prefs.default_height).prefix("Default height "));
                    ui.add(egui::Slider::new(&mut self.prefs.history_limit, 8..=80).text("History steps"));
                    ui.add(egui::Slider::new(&mut self.jpeg_quality, 40..=100).text("JPEG quality"));
                    ui.separator();
                    ui.label("Developed by Yeasin Arafat Sadiq");
                    ui.label("Software developer");
                    ui.hyperlink_to("https://sadiqtbh.dev", "https://sadiqtbh.dev");
                    ui.label("Contact: mail@sadiqtbh.dev");
                    if ui.button("Save preferences").clicked() {
                        let _ = self.prefs.save();
                        self.status = "Preferences saved.".into();
                        close = true;
                    }
                });
            }
            Dialog::ImageSize => {
                egui::Window::new("Image size").collapsible(false).show(ctx, |ui| {
                    ui.add(egui::DragValue::new(&mut self.size_w).prefix("Width ").range(1..=16384));
                    ui.add(egui::DragValue::new(&mut self.size_h).prefix("Height ").range(1..=16384));
                    if ui.button("Apply").clicked() {
                        let (w, h) = (self.size_w, self.size_h);
                        self.with_doc("Image size", |d| d.resize_image(w, h));
                        close = true;
                    }
                });
            }
            Dialog::CanvasSize => {
                egui::Window::new("Canvas size").collapsible(false).show(ctx, |ui| {
                    ui.add(egui::DragValue::new(&mut self.size_w).prefix("Width ").range(1..=16384));
                    ui.add(egui::DragValue::new(&mut self.size_h).prefix("Height ").range(1..=16384));
                    if ui.button("Apply").clicked() {
                        let (w, h) = (self.size_w, self.size_h);
                        self.with_doc("Canvas size", |d| d.resize_canvas(w, h));
                        close = true;
                    }
                });
            }
            Dialog::Export => {
                egui::Window::new("Export As").collapsible(false).default_width(320.0).show(ctx, |ui| {
                    egui::ComboBox::from_id_salt("export-format")
                        .selected_text(self.export_format.to_uppercase())
                        .show_ui(ui, |ui| {
                            for fmt in ["png", "jpg", "webp", "bmp", "tif"] {
                                ui.selectable_value(&mut self.export_format, fmt.into(), fmt.to_uppercase());
                            }
                        });
                    ui.add(egui::Slider::new(&mut self.export_quality, 40..=100).text("Quality"));
                    ui.add(egui::Slider::new(&mut self.export_scale, 0.1..=2.0).text("Resize"));
                    if let Some(doc) = &self.doc {
                        if let Ok(img) = doc.composite() {
                            let w = ((img.width as f32 * self.export_scale).round() as u32).max(1);
                            let h = ((img.height as f32 * self.export_scale).round() as u32).max(1);
                            let raw = w as u64 * h as u64 * 4;
                            let estimate = match self.export_format.as_str() {
                                "jpg" => raw * self.export_quality as u64 / 400,
                                "png" => raw / 3,
                                "webp" => raw / 4,
                                _ => raw,
                            };
                            ui.label(format!("Output size: {w}×{h}"));
                            ui.label(format!("Estimated file size: {:.1} KB", estimate as f32 / 1024.0));
                        }
                    }
                    if ui.button("Export…").clicked() {
                        if let Some(doc) = self.doc.clone() {
                            let ext = self.export_format.clone();
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter(ext.to_uppercase(), &[ext.as_str()])
                                .set_file_name(format!("export.{ext}"))
                                .save_file()
                            {
                                match export_flat(&doc, &path, self.export_quality, self.export_scale) {
                                    Ok(()) => self.status = format!("Exported {}", path.display()),
                                    Err(err) => self.status = err.to_string(),
                                }
                            }
                        } else {
                            self.status = "There is no document to export.".into();
                        }
                        close = true;
                    }
                });
            }
            Dialog::Filter => {
                egui::Window::new(self.filter.label()).collapsible(false).show(ctx, |ui| {
                    filter_editor(ui, &mut self.filter);
                    ui.horizontal(|ui| {
                        if ui.button("Apply").clicked() {
                            let f = self.filter.clone();
                            self.with_doc(f.label(), |d| d.apply_filter_active(&f));
                            close = true;
                        }
                        if ui.button("Cancel").clicked() { close = true; }
                    });
                });
            }
            Dialog::AdjustDirect => {
                egui::Window::new(self.direct_adj.label()).collapsible(false).show(ctx, |ui| {
                    adjustment_editor(ui, &mut self.direct_adj);
                    if ui.button("Apply to pixels").clicked() {
                        let adj = self.direct_adj.clone();
                        self.with_doc(adj.label(), |d| d.apply_adjustment_direct(&adj));
                        close = true;
                    }
                });
            }
            Dialog::Text => {
                egui::Window::new("Type").collapsible(false).show(ctx, |ui| {
                    ui.text_edit_multiline(&mut self.text_draft.content);
                    ui.add(egui::Slider::new(&mut self.text_draft.size, 8.0..=160.0).text("Size"));
                    ui.checkbox(&mut self.text_draft.bold, "Bold");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.text_draft.align, TextAlign::Left, "Left");
                        ui.selectable_value(&mut self.text_draft.align, TextAlign::Center, "Center");
                        ui.selectable_value(&mut self.text_draft.align, TextAlign::Right, "Right");
                    });
                    let mut col = Color32::from_rgba_unmultiplied(
                        self.text_draft.color[0], self.text_draft.color[1], self.text_draft.color[2], self.text_draft.color[3],
                    );
                    if ui.color_edit_button_srgba(&mut col).changed() {
                        self.text_draft.color = [col.r(), col.g(), col.b(), col.a()];
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Place type").clicked() {
                            let text = self.text_draft.clone();
                            let editing = self.doc.as_ref().map(|d| matches!(d.active_layer().kind, LayerKind::Text(_))).unwrap_or(false);
                            if editing {
                                self.with_doc("Edit type", |d| d.update_text_active(text.clone()));
                            } else {
                                self.with_doc("Type", |d| d.add_text_layer(text.clone()));
                            }
                            close = true;
                        }
                        if ui.button("Cancel").clicked() { close = true; }
                    });
                });
            }
            Dialog::Shortcuts => {
                egui::Window::new("Keyboard shortcuts").collapsible(false).show(ctx, |ui| {
                    ui.label("Ctrl+N New    Ctrl+O Open    Ctrl+S Save    Ctrl+Shift+S Save As");
                    ui.label("Ctrl+Z Undo    Ctrl+Shift+Z Redo    Ctrl+A Select all    Ctrl+D Deselect");
                    ui.label("Ctrl+J Duplicate layer    Ctrl+E Merge down    Ctrl+Shift+E Flatten");
                    ui.label("B Brush  E Eraser  V Move  M Marquee  L Lasso  W Wand  C Crop");
                    ui.label("I Eyedropper  G Gradient  T Type  U Shape  H Hand  Z Zoom");
                    ui.label("[ ] Brush size    X Swap colors    D Default colors    Space Pan");
                    if ui.button("Close").clicked() { close = true; }
                });
            }
            Dialog::Unsaved { action } => {
                let action = *action;
                egui::Window::new("Unsaved changes").collapsible(false).show(ctx, |ui| {
                    ui.label("This document has unsaved changes.");
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            self.save(false);
                            if !self.doc.as_ref().map(|d| d.dirty).unwrap_or(false) {
                                self.finish_pending(action, ctx);
                            }
                            close = true;
                        }
                        if ui.button("Don't save").clicked() {
                            self.finish_pending(action, ctx);
                            close = true;
                        }
                        if ui.button("Cancel").clicked() { close = true; }
                    });
                });
            }
        }
        if close {
            self.dialog = Dialog::None;
        }
    }

    fn finish_pending(&mut self, action: PendingAction, ctx: &egui::Context) {
        match action {
            PendingAction::New => self.dialog = Dialog::New,
            PendingAction::Open => self.pick_open(),
            PendingAction::CloseDoc => {
                self.doc = None;
                self.history = None;
            }
            PendingAction::Quit => {
                self.pending_quit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn apply_selection_mode(doc: &mut Document, sel: Selection, mode: u8) {
    match (mode, doc.selection.as_mut()) {
        (1, Some(current)) => current.combine_add(&sel),
        (2, Some(current)) => current.combine_subtract(&sel),
        (3, Some(current)) => current.combine_intersect(&sel),
        _ => doc.set_selection(sel),
    }
    if doc.selection.as_ref().map(|s| s.is_empty()).unwrap_or(false) {
        doc.selection = None;
    }
}

fn rail_icon(ui: &mut egui::Ui, icons: &IconSet, icon: Icon, active: bool, tip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    if active || response.hovered() {
        ui.painter().rect_filled(rect, 3.0, if active { crate::ui::theme::ACCENT } else { Color32::from_rgb(58, 58, 58) });
    }
    if let Some(tex) = icons.texture(icon) {
        let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(16.0));
        ui.painter().image(
            tex.id(),
            icon_rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
            Color32::from_rgb(230, 230, 230),
        );
    }
    response.on_hover_text(tip)
}

fn angle_dial(ui: &mut egui::Ui, angle: &mut f32) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::click_and_drag());
    let c = rect.center();
    ui.painter().circle_stroke(c, 18.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(180, 180, 180)));
    let rad = angle.to_radians();
    let tip = Pos2::new(c.x + rad.cos() * 16.0, c.y - rad.sin() * 16.0);
    ui.painter().line_segment([c, tip], egui::Stroke::new(1.5_f32, Color32::WHITE));
    ui.painter().circle_filled(c, 2.0, Color32::WHITE);
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            *angle = (-(pos.y - c.y)).atan2(pos.x - c.x).to_degrees().rem_euclid(360.0);
        }
    }
}

fn style_slider(ui: &mut egui::Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, suffix: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::Slider::new(value, range).show_value(false));
        ui.label(format!("{value:.0}{suffix}"));
    });
}

fn style_opacity(ui: &mut egui::Ui, opacity: &mut f32) {
    let mut pct = (*opacity * 100.0).round();
    ui.horizontal(|ui| {
        ui.label("Opacity");
        ui.add(egui::Slider::new(&mut pct, 0.0..=100.0).show_value(false));
        ui.label(format!("{pct:.0} %"));
    });
    *opacity = pct / 100.0;
}

fn style_color(ui: &mut egui::Ui, color: &mut [u8; 4]) {
    ui.horizontal(|ui| {
        ui.label("Color");
        let mut c = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]);
        if ui.color_edit_button_srgba(&mut c).changed() {
            *color = [c.r(), c.g(), c.b(), c.a()];
        }
    });
}

fn text_bounds(raster: &crate::engine::raster::Raster) -> (f32, f32) {
    let mut x0 = raster.width;
    let mut y0 = raster.height;
    let mut x1 = 0;
    let mut y1 = 0;
    let mut any = false;
    for y in 0..raster.height {
        for x in 0..raster.width {
            if raster.get(x as i32, y as i32).a > 8 {
                any = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if any {
        ((x1 - x0) as f32, (y1 - y0) as f32)
    } else {
        (0.0, 0.0)
    }
}

fn icon_button(ui: &mut egui::Ui, icons: &IconSet, icon: Icon, tip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    let fill = if response.hovered() { Color32::from_rgb(68, 68, 68) } else { Color32::from_rgb(48, 48, 48) };
    ui.painter().rect_filled(rect, 5.0, fill);
    if let Some(tex) = icons.texture(icon) {
        let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(18.0));
        ui.painter().image(
            tex.id(),
            icon_rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
            if response.hovered() { Color32::WHITE } else { Color32::from_rgb(230, 230, 230) },
        );
    }
    response.on_hover_text(tip)
}

fn draw_rulers(painter: &egui::Painter, view: Rect, image: Rect, zoom: f32, width: u32, height: u32) {
    let band = Color32::from_rgb(38, 38, 38);
    painter.rect_filled(Rect::from_min_max(Pos2::new(view.left(), view.top()), Pos2::new(view.right(), view.top() + 16.0)), 0.0, band);
    painter.rect_filled(Rect::from_min_max(Pos2::new(view.left(), view.top()), Pos2::new(view.left() + 16.0, view.bottom())), 0.0, band);
    let step = if zoom >= 1.5 { 50 } else if zoom >= 0.6 { 100 } else { 200 };
    let mut x = 0;
    while x <= width {
        let sx = image.left() + x as f32 * zoom;
        if sx >= view.left() + 16.0 && sx <= view.right() {
            painter.line_segment([Pos2::new(sx, view.top()), Pos2::new(sx, view.top() + 16.0)], egui::Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128)));
            painter.text(Pos2::new(sx + 2.0, view.top() + 1.0), egui::Align2::LEFT_TOP, format!("{x}"), egui::FontId::monospace(9.0), Color32::from_rgb(176, 176, 176));
        }
        x += step;
    }
    let mut y = 0;
    while y <= height {
        let sy = image.top() + y as f32 * zoom;
        if sy >= view.top() + 16.0 && sy <= view.bottom() {
            painter.line_segment([Pos2::new(view.left(), sy), Pos2::new(view.left() + 16.0, sy)], egui::Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128)));
        }
        y += step;
    }
}

fn draw_marching_ants(painter: &egui::Painter, rect: Rect, phase: f32) {
    let pts = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom(), rect.left_top()];
    for w in pts.windows(2) {
        let a = w[0];
        let b = w[1];
        let delta = b - a;
        let len = delta.length().max(1.0);
        let dir = delta / len;
        let mut t = -phase;
        while t < len {
            let t0 = t.max(0.0);
            let t1 = (t + 6.0).min(len);
            if t1 > t0 {
                let color = if ((t / 6.0) as i32) % 2 == 0 { Color32::WHITE } else { Color32::BLACK };
                painter.line_segment([a + dir * t0, a + dir * t1], egui::Stroke::new(1.0_f32, color));
            }
            t += 6.0;
        }
    }
}

fn draw_checker(painter: &egui::Painter, rect: Rect, zoom: f32) {
    let cell = (8.0 * zoom).clamp(4.0, 24.0);
    let cols = (rect.width() / cell).ceil() as i32;
    let rows = (rect.height() / cell).ceil() as i32;
    for y in 0..rows {
        for x in 0..cols {
            let c = if (x + y) % 2 == 0 {
                Color32::from_rgb(58, 62, 70)
            } else {
                Color32::from_rgb(42, 46, 54)
            };
            let min = rect.min + Vec2::new(x as f32 * cell, y as f32 * cell);
            let max = Pos2::new((min.x + cell).min(rect.max.x), (min.y + cell).min(rect.max.y));
            painter.rect_filled(Rect::from_min_max(min, max), 0.0, c);
        }
    }
}

fn adjustment_editor(ui: &mut egui::Ui, adj: &mut Adjustment) {
    match adj {
        Adjustment::BrightnessContrast { brightness, contrast } => {
            ui.add(egui::Slider::new(brightness, -100.0..=100.0).text("Brightness"));
            ui.add(egui::Slider::new(contrast, -100.0..=100.0).text("Contrast"));
        }
        Adjustment::Levels { in_black, in_white, gamma, out_black, out_white } => {
            ui.add(egui::Slider::new(in_black, 0.0..=254.0).text("Input black"));
            ui.add(egui::Slider::new(in_white, 1.0..=255.0).text("Input white"));
            ui.add(egui::Slider::new(gamma, 0.1..=3.0).text("Gamma"));
            ui.add(egui::Slider::new(out_black, 0.0..=254.0).text("Output black"));
            ui.add(egui::Slider::new(out_white, 1.0..=255.0).text("Output white"));
        }
        Adjustment::Curves { points, .. } => {
            if points.len() < 3 {
                points.insert(1, (128.0, 150.0));
            }
            ui.add(egui::Slider::new(&mut points[1].1, 0.0..=255.0).text("Mid output"));
        }
        Adjustment::HueSaturation { hue, saturation, lightness, colorize } => {
            ui.add(egui::Slider::new(hue, -180.0..=180.0).text("Hue"));
            ui.add(egui::Slider::new(saturation, -100.0..=100.0).text("Saturation"));
            ui.add(egui::Slider::new(lightness, -100.0..=100.0).text("Lightness"));
            ui.checkbox(colorize, "Colorize");
        }
        Adjustment::ColorBalance { cyan_red, magenta_green, yellow_blue, shadow_cyan_red, highlight_cyan_red } => {
            ui.add(egui::Slider::new(cyan_red, -80.0..=80.0).text("Midtones Cyan / Red"));
            ui.add(egui::Slider::new(magenta_green, -80.0..=80.0).text("Magenta / Green"));
            ui.add(egui::Slider::new(yellow_blue, -80.0..=80.0).text("Yellow / Blue"));
            ui.add(egui::Slider::new(shadow_cyan_red, -80.0..=80.0).text("Shadows Cyan / Red"));
            ui.add(egui::Slider::new(highlight_cyan_red, -80.0..=80.0).text("Highlights Cyan / Red"));
        }
        Adjustment::Vibrance { amount } => {
            ui.add(egui::Slider::new(amount, -100.0..=100.0).text("Vibrance"));
        }
        Adjustment::Exposure { exposure, offset, gamma } => {
            ui.add(egui::Slider::new(exposure, -3.0..=3.0).text("Exposure"));
            ui.add(egui::Slider::new(offset, -0.5..=0.5).text("Offset"));
            ui.add(egui::Slider::new(gamma, 0.2..=3.0).text("Gamma"));
        }
        Adjustment::BlackWhite { r, g, b } => {
            ui.add(egui::Slider::new(r, 0.0..=1.0).text("Red"));
            ui.add(egui::Slider::new(g, 0.0..=1.0).text("Green"));
            ui.add(egui::Slider::new(b, 0.0..=1.0).text("Blue"));
        }
        Adjustment::Posterize { levels } => {
            ui.add(egui::Slider::new(levels, 2..=16).text("Levels"));
        }
        Adjustment::Threshold { level } => {
            ui.add(egui::Slider::new(level, 0..=255).text("Threshold"));
        }
        Adjustment::PhotoFilter { density, .. } => {
            ui.add(egui::Slider::new(density, 0.0..=100.0).text("Density"));
        }
        Adjustment::Invert | Adjustment::Desaturate | Adjustment::GradientMap { .. } | Adjustment::ChannelMixer { .. } => {
            ui.label("This adjustment has no extra controls.");
        }
    }
}

fn filter_editor(ui: &mut egui::Ui, filter: &mut Filter) {
    match filter {
        Filter::GaussianBlur { radius } => { ui.add(egui::Slider::new(radius, 0.5..=40.0).text("Radius")); }
        Filter::BoxBlur { radius } => { ui.add(egui::Slider::new(radius, 1..=30).text("Radius")); }
        Filter::MotionBlur { radius, angle } => {
            ui.add(egui::Slider::new(radius, 1..=40).text("Distance"));
            ui.add(egui::Slider::new(angle, 0.0..=180.0).text("Angle"));
        }
        Filter::Sharpen { amount } => { ui.add(egui::Slider::new(amount, 0.1..=3.0).text("Amount")); }
        Filter::UnsharpMask { radius, amount, threshold } => {
            ui.add(egui::Slider::new(radius, 0.5..=20.0).text("Radius"));
            ui.add(egui::Slider::new(amount, 0.1..=3.0).text("Amount"));
            ui.add(egui::Slider::new(threshold, 0.0..=40.0).text("Threshold"));
        }
        Filter::Median { radius } => { ui.add(egui::Slider::new(radius, 1..=6).text("Radius")); }
        Filter::Pixelate { size } => { ui.add(egui::Slider::new(size, 2..=64).text("Cell")); }
        Filter::AddNoise { amount, .. } => { ui.add(egui::Slider::new(amount, 1.0..=60.0).text("Amount")); }
        Filter::Vignette { strength } => { ui.add(egui::Slider::new(strength, 0.0..=1.0).text("Strength")); }
        Filter::Twirl { angle } => { ui.add(egui::Slider::new(angle, -180.0..=180.0).text("Angle")); }
        Filter::Wave { amplitude, wavelength } => {
            ui.add(egui::Slider::new(amplitude, 1.0..=30.0).text("Amplitude"));
            ui.add(egui::Slider::new(wavelength, 4.0..=80.0).text("Wavelength"));
        }
        Filter::Emboss | Filter::FindEdges => { ui.label("No extra controls."); }
        Filter::RadialBlur { amount } => { ui.add(egui::Slider::new(amount, 1.0..=40.0).text("Amount")); }
        Filter::HighPass { radius } => { ui.add(egui::Slider::new(radius, 0.5..=20.0).text("Radius")); }
        Filter::ReduceNoise { radius } => { ui.add(egui::Slider::new(radius, 1..=6).text("Radius")); }
    }
}

fn channel_thumb(ctx: &egui::Context, img: &crate::engine::raster::Raster, channel: usize) -> TextureHandle {
    let tw = 36u32;
    let th = 22u32;
    let mut pixels = vec![0u8; (tw * th * 4) as usize];
    for y in 0..th {
        for x in 0..tw {
            let sx = x * img.width / tw;
            let sy = y * img.height / th;
            let p = img.get_array(sx, sy);
            let i = ((y * tw + x) * 4) as usize;
            let v = match channel {
                1 => p[0],
                2 => p[1],
                3 => p[2],
                4 => p[3],
                _ => ((p[0] as u16 + p[1] as u16 + p[2] as u16) / 3) as u8,
            };
            if channel == 0 {
                pixels[i] = p[0];
                pixels[i + 1] = p[1];
                pixels[i + 2] = p[2];
            } else {
                pixels[i] = v;
                pixels[i + 1] = v;
                pixels[i + 2] = v;
            }
            pixels[i + 3] = 255;
        }
    }
    let image = ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], &pixels);
    ctx.load_texture(format!("channel-{channel}-{}x{}", img.width, img.height), image, TextureOptions::NEAREST)
}

fn load_brand_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?;
    // Display a GPU-safe copy. The brand files on disk stay untouched.
    let max_side = 2048u32;
    let img = if img.width() > max_side || img.height() > max_side {
        img.thumbnail(max_side, max_side)
    } else {
        img
    };
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    Some(ctx.load_texture(name, color, TextureOptions::LINEAR))
}

fn open_url(url: &str) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn()?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd").args(["/C", "start", url]).spawn()?;
    }
    Ok(())
}
