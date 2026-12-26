// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use egui::{Color32, FontFamily, FontId, Rounding, Stroke, Style, TextStyle, Visuals};

pub const CANVAS: Color32 = Color32::from_rgb(30, 30, 30);
pub const PANEL: Color32 = Color32::from_rgb(50, 50, 50);
pub const PANEL_RAISED: Color32 = Color32::from_rgb(43, 43, 43);
pub const MENU: Color32 = Color32::from_rgb(38, 38, 38);
pub const BAR: Color32 = Color32::from_rgb(50, 50, 50);
pub const BAR2: Color32 = Color32::from_rgb(43, 43, 43);
pub const HEAD: Color32 = Color32::from_rgb(56, 56, 56);
pub const CONTROL: Color32 = Color32::from_rgb(38, 38, 38);
pub const HAIRLINE: Color32 = Color32::from_rgb(26, 26, 26);
pub const LINE2: Color32 = Color32::from_rgb(66, 66, 66);
pub const ACCENT: Color32 = Color32::from_rgb(38, 128, 235);
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(20, 115, 230);
pub const TEXT: Color32 = Color32::from_rgb(230, 230, 230);
pub const MUTED: Color32 = Color32::from_rgb(158, 158, 158);
pub const ICON: Color32 = Color32::from_rgb(212, 212, 212);
pub const ON: Color32 = Color32::from_rgb(31, 31, 31);
pub const ON_BORDER: Color32 = Color32::from_rgb(75, 75, 75);
pub const ROW_ON: Color32 = Color32::from_rgb(75, 75, 75);
pub const LINE: Color32 = HAIRLINE;
pub const COPPER: Color32 = Color32::from_rgb(232, 168, 74);
pub const INDIGO: Color32 = ACCENT;
pub const CYAN: Color32 = ACCENT;
pub const LINK: Color32 = Color32::from_rgb(90, 167, 255);

pub fn apply(ctx: &egui::Context, dark: bool) {
    let mut style = Style::default();
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 3.0);
    style.spacing.window_margin = egui::Margin::same(0.0);
    style.spacing.indent = 12.0;
    style.spacing.slider_width = 120.0;
    style.spacing.interact_size = egui::vec2(22.0, 22.0);
    style.text_styles = [
        (TextStyle::Heading, FontId::new(16.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(11.0, FontFamily::Monospace)),
    ]
    .into();

    if dark {
        let mut v = Visuals::dark();
        v.override_text_color = Some(TEXT);
        v.panel_fill = PANEL;
        v.window_fill = Color32::from_rgb(50, 50, 50);
        v.extreme_bg_color = Color32::from_rgb(38, 38, 38);
        v.faint_bg_color = HEAD;
        v.widgets.noninteractive.bg_fill = PANEL;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE);
        v.widgets.inactive.bg_fill = CONTROL;
        v.widgets.inactive.weak_bg_fill = CONTROL;
        v.widgets.hovered.bg_fill = Color32::from_rgb(63, 63, 63);
        v.widgets.active.bg_fill = ACCENT;
        v.widgets.open.bg_fill = Color32::from_rgb(48, 48, 48);
        v.selection.bg_fill = ACCENT;
        v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        v.hyperlink_color = LINK;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(17, 17, 17));
        v.window_rounding = Rounding::same(6.0);
        v.menu_rounding = Rounding::same(4.0);
        v.widgets.inactive.rounding = Rounding::same(3.0);
        v.widgets.hovered.rounding = Rounding::same(3.0);
        v.widgets.active.rounding = Rounding::same(3.0);
        style.visuals = v;
    } else {
        let mut v = Visuals::light();
        v.selection.bg_fill = ACCENT;
        v.hyperlink_color = Color32::from_rgb(24, 90, 180);
        style.visuals = v;
    }
    ctx.set_style(style);
}
