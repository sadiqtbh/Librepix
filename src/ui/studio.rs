// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use crate::engine::adjust::{eval_curve, Adjustment};
use crate::engine::color::{hsl_to_rgb, rgb_to_hsl, Rgba};
use crate::engine::raster::Raster;
use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveChannel {
    Rgb,
    Red,
    Green,
    Blue,
}

impl CurveChannel {
    pub fn label(self) -> &'static str {
        match self {
            CurveChannel::Rgb => "RGB",
            CurveChannel::Red => "Red",
            CurveChannel::Green => "Green",
            CurveChannel::Blue => "Blue",
        }
    }
}

pub fn histogram_curves(
    ui: &mut egui::Ui,
    hist: &([u32; 256], [u32; 256], [u32; 256], [u32; 256]),
    adj: &mut Adjustment,
    channel: &mut CurveChannel,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label("Channel");
        egui::ComboBox::from_id_salt("curve-channel")
            .selected_text(channel.label())
            .show_ui(ui, |ui| {
                for ch in [CurveChannel::Rgb, CurveChannel::Red, CurveChannel::Green, CurveChannel::Blue] {
                    ui.selectable_value(channel, ch, ch.label());
                }
            });
    });
    let full = ui.available_width().clamp(180.0, 280.0);
    let (outer, response) = ui.allocate_exact_size(Vec2::new(full, 108.0), Sense::click_and_drag());
    let rect = Rect::from_min_max(
        Pos2::new(outer.left() + 14.0, outer.top()),
        Pos2::new(outer.right(), outer.bottom() - 14.0),
    );
    let painter = ui.painter_at(outer);
    for i in 0..32 {
        let t = i as f32 / 31.0;
        let g = (t * 255.0) as u8;
        let y0 = rect.top() + rect.height() * i as f32 / 32.0;
        let y1 = rect.top() + rect.height() * (i + 1) as f32 / 32.0;
        painter.rect_filled(Rect::from_min_max(Pos2::new(outer.left(), y0), Pos2::new(rect.left() - 3.0, y1)), 0.0, Color32::from_gray(255 - g));
        let x0 = rect.left() + rect.width() * i as f32 / 32.0;
        let x1 = rect.left() + rect.width() * (i + 1) as f32 / 32.0;
        painter.rect_filled(Rect::from_min_max(Pos2::new(x0, rect.bottom() + 3.0), Pos2::new(x1, outer.bottom())), 0.0, Color32::from_gray(g));
    }
    painter.rect_filled(rect, 2.0, Color32::from_rgb(32, 32, 32));
    painter.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, Color32::from_rgb(24, 24, 24)));
    draw_hist_fill(&painter, rect, hist, *channel);
    for i in 1..4 {
        let x = rect.left() + rect.width() * i as f32 / 4.0;
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        painter.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(1.0_f32, Color32::from_rgb(52, 52, 52)));
        painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0_f32, Color32::from_rgb(52, 52, 52)));
    }
    let Adjustment::Curves { points, red, green, blue } = adj else {
        return changed;
    };
    let curve = match channel {
        CurveChannel::Rgb => points,
        CurveChannel::Red => {
            if red.is_empty() {
                *red = vec![(0.0, 0.0), (255.0, 255.0)];
            }
            red
        }
        CurveChannel::Green => {
            if green.is_empty() {
                *green = vec![(0.0, 0.0), (255.0, 255.0)];
            }
            green
        }
        CurveChannel::Blue => {
            if blue.is_empty() {
                *blue = vec![(0.0, 0.0), (255.0, 255.0)];
            }
            blue
        }
    };
    let color = match channel {
        CurveChannel::Rgb => Color32::from_rgb(236, 240, 246),
        CurveChannel::Red => Color32::from_rgb(232, 96, 96),
        CurveChannel::Green => Color32::from_rgb(96, 196, 120),
        CurveChannel::Blue => Color32::from_rgb(96, 148, 232),
    };
    let mut prev = None;
    for i in 0..=64 {
        let x = i as f32 / 64.0 * 255.0;
        let y = eval_curve(curve, x).clamp(0.0, 255.0);
        let p = Pos2::new(
            rect.left() + rect.width() * (x / 255.0),
            rect.bottom() - rect.height() * (y / 255.0),
        );
        if let Some(q) = prev {
            painter.line_segment([q, p], Stroke::new(1.6_f32, color));
        }
        prev = Some(p);
    }
    let mut drag_ix = ui.memory(|m| m.data.get_temp::<usize>(response.id)).unwrap_or(usize::MAX);
    if response.drag_started() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            drag_ix = nearest_point(curve, rect, pos);
            if drag_ix == usize::MAX {
                let (x, y) = from_screen(rect, pos);
                curve.push((x, y));
                curve.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                drag_ix = nearest_point(curve, rect, pos);
                changed = true;
            }
            ui.memory_mut(|m| m.data.insert_temp(response.id, drag_ix));
        }
    }
    if response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            if drag_ix < curve.len() {
                let (x, y) = from_screen(rect, pos);
                if drag_ix == 0 {
                    curve[0].1 = y;
                } else if drag_ix + 1 == curve.len() {
                    curve[drag_ix].1 = y;
                } else {
                    curve[drag_ix] = (x, y);
                }
                changed = true;
            }
        }
    }
    if response.drag_stopped() {
        ui.memory_mut(|m| m.data.remove::<usize>(response.id));
    }
    for (i, pt) in curve.iter().enumerate() {
        let p = to_screen(rect, *pt);
        let fill = if i == drag_ix { Color32::WHITE } else { color };
        let handle = Rect::from_center_size(p, Vec2::splat(8.0));
        painter.rect_filled(handle, 0.0, if i == drag_ix { fill } else { Color32::from_rgb(38, 38, 38) });
        painter.rect_stroke(handle, 0.0, Stroke::new(1.5_f32, color));
    }
    if curve.len() < 3 {
        curve.insert(1, (128.0, 128.0));
    }
    let mut input = curve[1].0;
    let mut output = curve[1].1;
    ui.horizontal(|ui| {
        ui.label("Input");
        if ui.add(egui::DragValue::new(&mut input).range(0.0..=255.0)).changed() {
            curve[1].0 = input;
            changed = true;
        }
        ui.label("Output");
        if ui.add(egui::DragValue::new(&mut output).range(0.0..=255.0)).changed() {
            curve[1].1 = output;
            changed = true;
        }
    });
    changed
}

pub fn histogram_levels(
    ui: &mut egui::Ui,
    hist: &([u32; 256], [u32; 256], [u32; 256], [u32; 256]),
    adj: &mut Adjustment,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label("Channel");
        ui.label("RGB");
        if ui.add(egui::Button::new("Auto").rounding(10.0).min_size(Vec2::new(48.0, 20.0))).clicked() {
            if let Adjustment::Levels { in_black, in_white, gamma, .. } = adj {
                let bins = &hist.3;
                let total: u32 = bins.iter().sum::<u32>().max(1);
                let mut acc = 0u32;
                let mut lo = 0u8;
                let mut hi = 255u8;
                for (i, v) in bins.iter().enumerate() {
                    acc += *v;
                    if acc * 100 / total >= 1 { lo = i as u8; break; }
                }
                acc = 0;
                for (i, v) in bins.iter().enumerate().rev() {
                    acc += *v;
                    if acc * 100 / total >= 1 { hi = i as u8; break; }
                }
                *in_black = lo as f32;
                *in_white = hi.max(lo + 1) as f32;
                *gamma = 1.0;
                changed = true;
            }
        }
    });
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 92.0), Sense::click_and_drag());
    let hist_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - 14.0));
    let painter = ui.painter_at(rect);
    painter.rect_filled(hist_rect, 2.0, Color32::from_rgb(32, 32, 32));
    draw_hist_fill(&painter, hist_rect, hist, CurveChannel::Rgb);
    if let Adjustment::Levels { in_black, in_white, gamma, out_black, out_white } = adj {
        let x_of = |v: f32| rect.left() + rect.width() * (v / 255.0);
        let mid = *in_black + (*in_white - *in_black) * (0.5f32).powf(*gamma);
        for (value, shade) in [(*in_black, 20u8), (mid, 128u8), (*in_white, 240u8)] {
            let x = x_of(value);
            let tip = Pos2::new(x, hist_rect.bottom());
            painter.add(egui::Shape::convex_polygon(
                vec![tip, Pos2::new(x - 5.0, rect.bottom()), Pos2::new(x + 5.0, rect.bottom())],
                Color32::from_gray(shade),
                Stroke::new(1.0_f32, Color32::from_rgb(20, 20, 20)),
            ));
        }
        if response.dragged() || response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                let v = ((pos.x - rect.left()) / rect.width() * 255.0).clamp(0.0, 255.0);
                let d0 = (v - *in_black).abs();
                let d1 = (v - mid).abs();
                let d2 = (v - *in_white).abs();
                if d0 <= d1 && d0 <= d2 {
                    *in_black = v.min(*in_white - 1.0);
                } else if d2 <= d1 {
                    *in_white = v.max(*in_black + 1.0);
                } else {
                    let t = ((v - *in_black) / (*in_white - *in_black).max(1.0)).clamp(0.05, 0.95);
                    *gamma = (0.5f32.ln() / t.ln()).clamp(0.1, 3.0);
                }
                changed = true;
            }
        }
        ui.horizontal(|ui| {
            changed |= ui.add(egui::DragValue::new(in_black).range(0.0..=254.0)).changed();
            changed |= ui.add(egui::DragValue::new(gamma).range(0.1..=3.0).speed(0.01)).changed();
            changed |= ui.add(egui::DragValue::new(in_white).range(1.0..=255.0)).changed();
        });
        ui.label("Output Levels");
        let (bar, bar_resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::click_and_drag());
        let bp = ui.painter_at(bar);
        for i in 0..32 {
            let g = (i as f32 / 31.0 * 255.0) as u8;
            let x0 = bar.left() + bar.width() * i as f32 / 32.0;
            let x1 = bar.left() + bar.width() * (i + 1) as f32 / 32.0;
            bp.rect_filled(Rect::from_min_max(Pos2::new(x0, bar.top() + 6.0), Pos2::new(x1, bar.bottom())), 0.0, Color32::from_gray(g));
        }
        if bar_resp.dragged() {
            if let Some(pos) = bar_resp.interact_pointer_pos() {
                let v = ((pos.x - bar.left()) / bar.width() * 255.0).clamp(0.0, 255.0);
                if (v - *out_black).abs() < (v - *out_white).abs() {
                    *out_black = v.min(*out_white - 1.0);
                } else {
                    *out_white = v.max(*out_black + 1.0);
                }
                changed = true;
            }
        }
    }
    changed
}

pub fn hue_panel(ui: &mut egui::Ui, adj: &mut Adjustment) -> bool {
    let mut changed = false;
    let Adjustment::HueSaturation { hue, saturation, lightness, colorize } = adj else { return false };
    ui.horizontal(|ui| {
        ui.label("Hue");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(format!("{:.0}", *hue));
        });
    });
    let (bar, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::click_and_drag());
    let painter = ui.painter_at(bar);
    for i in 0..48 {
        let (r, g, b) = hsv_to_rgb(i as f32 / 47.0, 1.0, 1.0);
        let x0 = bar.left() + bar.width() * i as f32 / 48.0;
        let x1 = bar.left() + bar.width() * (i + 1) as f32 / 48.0;
        painter.rect_filled(Rect::from_min_max(Pos2::new(x0, bar.top()), Pos2::new(x1, bar.bottom())), 0.0, Color32::from_rgb(r, g, b));
    }
    let hx = bar.left() + bar.width() * ((*hue + 180.0) / 360.0).clamp(0.0, 1.0);
    painter.line_segment([Pos2::new(hx, bar.top()), Pos2::new(hx, bar.bottom())], Stroke::new(2.0_f32, Color32::WHITE));
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            *hue = ((pos.x - bar.left()) / bar.width()).clamp(0.0, 1.0) * 360.0 - 180.0;
            changed = true;
        }
    }
    changed |= ui.add(egui::Slider::new(saturation, -100.0..=100.0).text("Saturation")).changed();
    changed |= ui.add(egui::Slider::new(lightness, -100.0..=100.0).text("Lightness")).changed();
    changed |= ui.checkbox(colorize, "Colorize").changed();
    changed
}

pub fn histogram_stats(ui: &mut egui::Ui, hist: &([u32; 256], [u32; 256], [u32; 256], [u32; 256])) {
    let bins = &hist.3;
    let pixels: u32 = bins.iter().sum();
    let mut sum = 0f64;
    for (i, v) in bins.iter().enumerate() {
        sum += i as f64 * *v as f64;
    }
    let mean = if pixels == 0 { 0.0 } else { sum / pixels as f64 };
    let mut var = 0f64;
    for (i, v) in bins.iter().enumerate() {
        let d = i as f64 - mean;
        var += d * d * *v as f64;
    }
    let std = if pixels == 0 { 0.0 } else { (var / pixels as f64).sqrt() };
    let mut acc = 0u32;
    let mut median = 0u32;
    for (i, v) in bins.iter().enumerate() {
        acc += *v;
        if acc * 2 >= pixels { median = i as u32; break; }
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(300.0), 36.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2.0, Color32::from_rgb(32, 32, 32));
    draw_hist_fill(&painter, rect, hist, CurveChannel::Rgb);
    ui.columns(2, |cols| {
        cols[0].label(format!("Mean: {mean:.2}"));
        cols[0].label(format!("Median: {median}"));
        cols[1].label(format!("Std Dev: {std:.2}"));
        cols[1].label(format!("Pixels: {pixels}"));
    });
}

pub fn color_square(ui: &mut egui::Ui, fg: &mut Rgba) -> bool {
    let mut changed = false;
    let (h, s, v) = rgb_to_hsv(fg.r, fg.g, fg.b);
    let mut hue = h;
    let size = ui.available_width().min(168.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(size, size * 0.72), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let steps = 24;
    for iy in 0..steps {
        for ix in 0..steps {
            let ss = ix as f32 / (steps - 1) as f32;
            let vv = 1.0 - iy as f32 / (steps - 1) as f32;
            let (r, g, b) = hsv_to_rgb(hue, ss, vv);
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + rect.width() * ix as f32 / steps as f32, rect.top() + rect.height() * iy as f32 / steps as f32),
                Vec2::new(rect.width() / steps as f32 + 0.5, rect.height() / steps as f32 + 0.5),
            );
            painter.rect_filled(cell, 0.0, Color32::from_rgb(r, g, b));
        }
    }
    let marker = Pos2::new(rect.left() + rect.width() * s, rect.top() + rect.height() * (1.0 - v));
    painter.circle_stroke(marker, 5.0, Stroke::new(1.5_f32, Color32::WHITE));
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let ns = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            let nv = 1.0 - ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
            let (r, g, b) = hsv_to_rgb(hue, ns, nv);
            *fg = Rgba::new(r, g, b, 255);
            changed = true;
        }
    }
    let (hue_rect, hue_resp) = ui.allocate_exact_size(Vec2::new(size, 14.0), Sense::click_and_drag());
    let hp = ui.painter_at(hue_rect);
    for i in 0..48 {
        let t = i as f32 / 47.0;
        let (r, g, b) = hsv_to_rgb(t, 1.0, 1.0);
        let cell = Rect::from_min_max(
            Pos2::new(hue_rect.left() + hue_rect.width() * i as f32 / 48.0, hue_rect.top()),
            Pos2::new(hue_rect.left() + hue_rect.width() * (i + 1) as f32 / 48.0, hue_rect.bottom()),
        );
        hp.rect_filled(cell, 0.0, Color32::from_rgb(r, g, b));
    }
    let hx = hue_rect.left() + hue_rect.width() * hue;
    hp.line_segment([Pos2::new(hx, hue_rect.top()), Pos2::new(hx, hue_rect.bottom())], Stroke::new(2.0_f32, Color32::WHITE));
    if hue_resp.dragged() || hue_resp.clicked() {
        if let Some(pos) = hue_resp.interact_pointer_pos() {
            hue = ((pos.x - hue_rect.left()) / hue_rect.width()).clamp(0.0, 1.0);
            let (r, g, b) = hsv_to_rgb(hue, s, v.max(0.05));
            *fg = Rgba::new(r, g, b, 255);
            changed = true;
        }
    }
    ui.horizontal(|ui| {
        let mut r = fg.r;
        let mut g = fg.g;
        let mut b = fg.b;
        changed |= ui.add(egui::DragValue::new(&mut r).prefix("R ").range(0..=255)).changed();
        changed |= ui.add(egui::DragValue::new(&mut g).prefix("G ").range(0..=255)).changed();
        changed |= ui.add(egui::DragValue::new(&mut b).prefix("B ").range(0..=255)).changed();
        if changed {
            *fg = Rgba::new(r, g, b, 255);
        }
    });
    let mut hex = format!("{:02X}{:02X}{:02X}", fg.r, fg.g, fg.b);
    ui.label("#");
    if ui.add(egui::TextEdit::singleline(&mut hex).desired_width(90.0)).lost_focus() {
        if let Some(c) = parse_hex(&hex) {
            *fg = c;
            changed = true;
        }
    }
    changed
}

pub fn navigator(ui: &mut egui::Ui, tex: Option<&TextureHandle>, view: Rect, doc_w: f32, doc_h: f32) {
    let width = ui.available_width();
    let height = (width * doc_h / doc_w.max(1.0)).clamp(48.0, 92.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2.0, Color32::from_rgb(30, 30, 30));
    if let Some(tex) = tex {
        painter.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }
    let vr = Rect::from_min_max(
        Pos2::new(rect.left() + rect.width() * view.min.x, rect.top() + rect.height() * view.min.y),
        Pos2::new(rect.left() + rect.width() * view.max.x, rect.top() + rect.height() * view.max.y),
    );
    painter.rect_stroke(vr.intersect(rect), 0.0, Stroke::new(1.5_f32, Color32::from_rgb(255, 59, 48)));
}

pub fn thumb_image(pixels: &[u8], width: u32, height: u32, tw: u32, th: u32) -> ColorImage {
    let (x0, y0, x1, y1) = opaque_bounds(pixels, width, height);
    let cw = (x1 - x0).max(1);
    let ch = (y1 - y0).max(1);
    let mut out = vec![0u8; (tw * th * 4) as usize];
    for y in 0..th {
        for x in 0..tw {
            let sx = x0 + x * cw / tw.max(1);
            let sy = y0 + y * ch / th.max(1);
            let si = ((sy * width + sx) * 4) as usize;
            let di = ((y * tw + x) * 4) as usize;
            let (sr, sg, sb, sa) = if si + 3 < pixels.len() {
                (pixels[si], pixels[si + 1], pixels[si + 2], pixels[si + 3])
            } else {
                (0, 0, 0, 0)
            };
            // Composite onto a checker so dark or translucent layers stay readable
            // against the charcoal Layers panel.
            let (br, bg, bb) = thumb_checker(x, y);
            let a = sa as u16;
            let ia = 255 - a;
            out[di] = ((sr as u16 * a + br as u16 * ia) / 255) as u8;
            out[di + 1] = ((sg as u16 * a + bg as u16 * ia) / 255) as u8;
            out[di + 2] = ((sb as u16 * a + bb as u16 * ia) / 255) as u8;
            out[di + 3] = 255;
        }
    }
    ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], &out)
}

fn thumb_checker(x: u32, y: u32) -> (u8, u8, u8) {
    if ((x / 4) + (y / 4)) % 2 == 0 {
        (86, 86, 86)
    } else {
        (54, 54, 54)
    }
}

fn opaque_bounds(pixels: &[u8], width: u32, height: u32) -> (u32, u32, u32, u32) {
    let mut x0 = width;
    let mut y0 = height;
    let mut x1 = 0;
    let mut y1 = 0;
    let mut any = false;
    for y in 0..height {
        for x in 0..width {
            let i = ((y * width + x) * 4) as usize;
            if i + 3 < pixels.len() && pixels[i + 3] > 12 {
                any = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if !any {
        (0, 0, width, height)
    } else {
        let pad_x = ((x1 - x0) / 12).max(2);
        let pad_y = ((y1 - y0) / 12).max(2);
        (x0.saturating_sub(pad_x), y0.saturating_sub(pad_y), (x1 + pad_x).min(width), (y1 + pad_y).min(height))
    }
}

pub fn adjustment_thumb(ctx: &egui::Context, name: String, label: &str) -> TextureHandle {
    let tw = 44u32;
    let th = 32u32;
    let mut pixels = vec![0u8; (tw * th * 4) as usize];
    for y in 0..th {
        for x in 0..tw {
            let i = ((y * tw + x) * 4) as usize;
            let edge = x == 0 || y == 0 || x + 1 == tw || y + 1 == th;
            let (r, g, b) = if edge { (72, 72, 72) } else { (36, 36, 36) };
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
            pixels[i + 3] = 255;
        }
    }
    // Draw a small curve so adjustment rows read as live controls, not empty slots.
    for x in 4..40 {
        let t = (x - 4) as f32 / 36.0;
        let y = if label.starts_with("Curves") {
            24.0 - (t * t * 16.0 + t * 4.0)
        } else if label.starts_with("Vibrance") {
            16.0 + (t * 18.0).sin() * 6.0
        } else {
            22.0 - t * 12.0
        };
        let yi = y.round().clamp(2.0, 29.0) as u32;
        let i = ((yi * tw + x) * 4) as usize;
        pixels[i] = 236;
        pixels[i + 1] = 240;
        pixels[i + 2] = 246;
        pixels[i + 3] = 255;
    }
    let image = ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], &pixels);
    ctx.load_texture(name, image, TextureOptions::NEAREST)
}

pub fn raster_thumb(ctx: &egui::Context, name: String, raster: &Raster) -> TextureHandle {
    let image = thumb_image(&raster.pixels, raster.width, raster.height, 44, 32);
    ctx.load_texture(name, image, TextureOptions::NEAREST)
}

fn draw_hist_fill(painter: &egui::Painter, rect: Rect, hist: &([u32; 256], [u32; 256], [u32; 256], [u32; 256]), channel: CurveChannel) {
    let bins = match channel {
        CurveChannel::Rgb => &hist.3,
        CurveChannel::Red => &hist.0,
        CurveChannel::Green => &hist.1,
        CurveChannel::Blue => &hist.2,
    };
    let max = (*bins.iter().max().unwrap_or(&1)).max(1) as f32;
    let color = match channel {
        CurveChannel::Rgb => Color32::from_rgba_unmultiplied(210, 216, 226, 150),
        CurveChannel::Red => Color32::from_rgba_unmultiplied(220, 80, 80, 170),
        CurveChannel::Green => Color32::from_rgba_unmultiplied(80, 190, 110, 170),
        CurveChannel::Blue => Color32::from_rgba_unmultiplied(80, 130, 220, 170),
    };
    if channel == CurveChannel::Rgb {
        overlay_channel(painter, rect, &hist.0, Color32::from_rgba_unmultiplied(220, 70, 70, 70));
        overlay_channel(painter, rect, &hist.1, Color32::from_rgba_unmultiplied(70, 190, 100, 70));
        overlay_channel(painter, rect, &hist.2, Color32::from_rgba_unmultiplied(70, 120, 220, 70));
    }
    for i in 0..256 {
        let h = (bins[i] as f32 / max) * (rect.height() - 4.0);
        let x = rect.left() + rect.width() * (i as f32 / 255.0);
        painter.line_segment(
            [Pos2::new(x, rect.bottom() - 1.0), Pos2::new(x, rect.bottom() - 1.0 - h)],
            Stroke::new(1.0_f32, color),
        );
    }
}

fn overlay_channel(painter: &egui::Painter, rect: Rect, bins: &[u32; 256], color: Color32) {
    let max = (*bins.iter().max().unwrap_or(&1)).max(1) as f32;
    for i in 0..256 {
        let h = (bins[i] as f32 / max) * (rect.height() - 4.0);
        let x = rect.left() + rect.width() * (i as f32 / 255.0);
        painter.line_segment(
            [Pos2::new(x, rect.bottom() - 1.0), Pos2::new(x, rect.bottom() - 1.0 - h)],
            Stroke::new(1.0_f32, color),
        );
    }
}

fn to_screen(rect: Rect, pt: (f32, f32)) -> Pos2 {
    Pos2::new(
        rect.left() + rect.width() * (pt.0 / 255.0),
        rect.bottom() - rect.height() * (pt.1 / 255.0),
    )
}

fn from_screen(rect: Rect, pos: Pos2) -> (f32, f32) {
    let x = ((pos.x - rect.left()) / rect.width() * 255.0).clamp(0.0, 255.0);
    let y = ((rect.bottom() - pos.y) / rect.height() * 255.0).clamp(0.0, 255.0);
    (x, y)
}

fn nearest_point(curve: &[(f32, f32)], rect: Rect, pos: Pos2) -> usize {
    let mut best = usize::MAX;
    let mut dist = 12.0;
    for (i, pt) in curve.iter().enumerate() {
        let d = to_screen(rect, *pt).distance(pos);
        if d < dist {
            dist = d;
            best = i;
        }
    }
    best
}

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (h, s, l) = rgb_to_hsl(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let v = (l + s * l.min(1.0 - l)).clamp(0.0, 1.0);
    let sv = if v <= 0.0 { 0.0 } else { 2.0 * (1.0 - l / v) };
    (h, sv.clamp(0.0, 1.0), v)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let (r, g, b) = hsl_to_rgb(h, s, v * (1.0 - s / 2.0));
    // Convert via a direct HSV path for a cleaner square.
    let h6 = (h.rem_euclid(1.0)) * 6.0;
    let c = v * s;
    let x = c * (1.0 - (h6 % 2.0 - 1.0).abs());
    let m = v - c;
    let (rp, gp, bp) = match h6 as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let _ = (r, g, b);
    (
        ((rp + m) * 255.0).round() as u8,
        ((gp + m) * 255.0).round() as u8,
        ((bp + m) * 255.0).round() as u8,
    )
}

fn parse_hex(s: &str) -> Option<Rgba> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(t, 16).ok()?;
    Some(Rgba::new(((n >> 16) & 255) as u8, ((n >> 8) & 255) as u8, (n & 255) as u8, 255))
}

#[cfg(test)]
mod tests {
    use super::thumb_image;

    #[test]
    fn dark_translucent_layer_thumb_keeps_checker_padding() {
        let width = 48u32;
        let height = 32u32;
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        for y in 8..24 {
            for x in 10..38 {
                let i = ((y * width + x) * 4) as usize;
                pixels[i] = 16;
                pixels[i + 1] = 22;
                pixels[i + 2] = 34;
                pixels[i + 3] = 230;
            }
        }
        let image = thumb_image(&pixels, width, height, 44, 32);
        assert_eq!(image.size, [44, 32]);
        let corner = image.pixels[0];
        let center = image.pixels[16 * 44 + 22];
        assert_eq!(corner.a(), 255);
        assert_eq!(center.a(), 255);
        // Transparent padding must read as checker, not as a black hole on the panel.
        assert!(corner.r() > 40, "corner checker was {}", corner.r());
        // The dark card stays darker than the checker so the shape remains visible.
        assert!(center.r() < corner.r(), "card {} vs checker {}", center.r(), corner.r());
    }

    #[test]
    fn opaque_mask_thumb_stays_opaque() {
        let pixels = vec![255u8, 255, 255, 255, 0, 0, 0, 255];
        let image = thumb_image(&pixels, 2, 1, 2, 1);
        assert_eq!(image.pixels[0].a(), 255);
        assert_eq!(image.pixels[1].a(), 255);
        assert!(image.pixels[0].r() > 200);
        assert!(image.pixels[1].r() < 20);
    }
}
