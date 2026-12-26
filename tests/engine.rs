// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use librepix::engine::adjust::{apply_pixel, Adjustment};
use librepix::engine::blend::{composite_pixel, BlendMode};
use librepix::engine::brush::BrushSettings;
use librepix::engine::color::Rgba;
use librepix::engine::composite::composite_document;
use librepix::engine::document::Document;
use librepix::engine::filters::{apply_filter, Filter};
use librepix::engine::history::History;
use librepix::engine::layer::{Layer, Mask};
use librepix::engine::raster::Raster;
use librepix::engine::selection::Selection;

fn solid(w: u32, h: u32, c: Rgba) -> Raster {
    Raster::filled(w, h, c).unwrap()
}

#[test]
fn blend_normal_opaque_replaces_destination() {
    let out = composite_pixel([10, 20, 30, 255], [200, 10, 10, 255], BlendMode::Normal, 1.0);
    assert_eq!(out, [200, 10, 10, 255]);
}

#[test]
fn blend_multiply_darkens() {
    let out = composite_pixel([200, 200, 200, 255], [128, 128, 128, 255], BlendMode::Multiply, 1.0);
    assert!(out[0] < 128);
    assert_eq!(out[3], 255);
}

#[test]
fn blend_screen_lightens() {
    let out = composite_pixel([40, 40, 40, 255], [40, 40, 40, 255], BlendMode::Screen, 1.0);
    assert!(out[0] > 40);
}

#[test]
fn every_blend_mode_returns_opaque_when_both_opaque() {
    for mode in BlendMode::ALL {
        let out = composite_pixel([80, 90, 100, 255], [20, 40, 60, 255], mode, 1.0);
        assert_eq!(out[3], 255, "{}", mode.label());
    }
}

#[test]
fn compositor_stacks_layers_bottom_to_top() {
    let mut bottom = Layer::raster(1, "Bottom", solid(4, 4, Rgba::new(255, 0, 0, 255)));
    let mut top = Layer::raster(2, "Top", solid(4, 4, Rgba::new(0, 0, 255, 255)));
    top.opacity = 1.0;
    bottom.opacity = 1.0;
    let img = composite_document(4, 4, &[bottom, top]).unwrap();
    assert_eq!(img.get(1, 1), Rgba::new(0, 0, 255, 255));
}

#[test]
fn hidden_layer_is_skipped() {
    let bottom = Layer::raster(1, "Bottom", solid(2, 2, Rgba::new(255, 0, 0, 255)));
    let mut top = Layer::raster(2, "Top", solid(2, 2, Rgba::new(0, 255, 0, 255)));
    top.visible = false;
    let img = composite_document(2, 2, &[bottom, top]).unwrap();
    assert_eq!(img.get(0, 0), Rgba::new(255, 0, 0, 255));
}

#[test]
fn layer_opacity_blends_toward_background() {
    let bottom = Layer::raster(1, "Bottom", solid(2, 2, Rgba::BLACK));
    let mut top = Layer::raster(2, "Top", solid(2, 2, Rgba::WHITE));
    top.opacity = 0.5;
    let img = composite_document(2, 2, &[bottom, top]).unwrap();
    let px = img.get(0, 0);
    assert!(px.r > 100 && px.r < 160);
}

#[test]
fn mask_hides_masked_pixels() {
    let bottom = Layer::raster(1, "Bottom", solid(4, 4, Rgba::new(255, 0, 0, 255)));
    let mut top = Layer::raster(2, "Top", solid(4, 4, Rgba::new(0, 255, 0, 255)));
    let mut mask = Mask::full(4, 4);
    mask.data[0] = 0;
    top.mask = Some(mask);
    let img = composite_document(4, 4, &[bottom, top]).unwrap();
    assert_eq!(img.get(0, 0), Rgba::new(255, 0, 0, 255));
    assert_eq!(img.get(1, 0), Rgba::new(0, 255, 0, 255));
}

#[test]
fn adjustment_layer_inverts_below() {
    let mut doc = Document::new(3, 3, Rgba::new(10, 20, 30, 255)).unwrap();
    doc.add_adjustment(Adjustment::Invert);
    let img = doc.composite().unwrap();
    assert_eq!(img.get(1, 1), Rgba::new(245, 235, 225, 255));
}

#[test]
fn brightness_adjustment_raises_channels() {
    let px = apply_pixel(
        &Adjustment::BrightnessContrast { brightness: 40.0, contrast: 0.0 },
        Rgba::new(10, 10, 10, 255),
    );
    assert!(px.r > 10);
}

#[test]
fn levels_and_curves_keep_alpha() {
    let src = Rgba::new(40, 80, 120, 200);
    let levels = apply_pixel(&Adjustment::default_levels(), src);
    let curves = apply_pixel(&Adjustment::default_curves(), src);
    assert_eq!(levels.a, 200);
    assert_eq!(curves.a, 200);
}

#[test]
fn gaussian_blur_changes_a_hard_edge() {
    let mut src = solid(16, 16, Rgba::BLACK);
    for y in 0..16 {
        for x in 8..16 {
            src.set(x, y, Rgba::WHITE);
        }
    }
    let out = apply_filter(&src, &Filter::GaussianBlur { radius: 3.0 });
    let edge = out.get(8, 8);
    assert!(edge.r > 0 && edge.r < 255);
}

#[test]
fn invert_filter_via_adjustment_roundtrip_on_raster() {
    let mut doc = Document::new(4, 4, Rgba::new(0, 0, 0, 255)).unwrap();
    doc.apply_adjustment_direct(&Adjustment::Invert).unwrap();
    assert_eq!(doc.active_layer().pixels.as_ref().unwrap().get(0, 0), Rgba::WHITE);
}

#[test]
fn brush_paints_foreground_color() {
    let mut doc = Document::new(32, 32, Rgba::WHITE).unwrap();
    doc.fg = Rgba::new(255, 0, 0, 255);
    doc.paint_stamp(16.0, 16.0, BrushSettings { size: 10.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false)
        .unwrap();
    let px = doc.active_layer().pixels.as_ref().unwrap().get(16, 16);
    assert!(px.r > 200 && px.g < 40);
}

#[test]
fn eraser_clears_alpha() {
    let mut doc = Document::new(16, 16, Rgba::new(0, 128, 255, 255)).unwrap();
    doc.paint_stamp(8.0, 8.0, BrushSettings { size: 8.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, true)
        .unwrap();
    assert!(doc.active_layer().pixels.as_ref().unwrap().get(8, 8).a < 40);
}

#[test]
fn selection_limits_brush() {
    let mut doc = Document::new(20, 20, Rgba::WHITE).unwrap();
    doc.fg = Rgba::BLACK;
    doc.set_selection(Selection::rect(20, 20, 0, 0, 4, 4));
    doc.paint_stamp(15.0, 15.0, BrushSettings { size: 6.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false)
        .unwrap();
    assert_eq!(doc.active_layer().pixels.as_ref().unwrap().get(15, 15), Rgba::WHITE);
}

#[test]
fn magic_wand_selects_connected_region() {
    let mut img = solid(8, 8, Rgba::WHITE);
    img.set(1, 1, Rgba::BLACK);
    img.set(2, 1, Rgba::BLACK);
    let sel = Selection::magic_wand(&img, 1, 1, 8.0, true);
    assert_eq!(sel.coverage(1, 1), 255);
    assert_eq!(sel.coverage(2, 1), 255);
    assert_eq!(sel.coverage(6, 6), 0);
}

#[test]
fn undo_redo_restores_pixels() {
    let mut doc = Document::new(8, 8, Rgba::WHITE).unwrap();
    let mut history = History::new(doc.clone(), 16);
    doc.fg = Rgba::BLACK;
    doc.paint_stamp(4.0, 4.0, BrushSettings::default(), false).unwrap();
    history.push("Brush", doc.clone());
    assert_ne!(history.current().active_layer().pixels.as_ref().unwrap().get(4, 4), Rgba::WHITE);
    let undone = history.undo().unwrap();
    assert_eq!(undone.active_layer().pixels.as_ref().unwrap().get(4, 4), Rgba::WHITE);
    let redone = history.redo().unwrap();
    assert_ne!(redone.active_layer().pixels.as_ref().unwrap().get(4, 4), Rgba::WHITE);
}

#[test]
fn crop_changes_canvas_size() {
    let mut doc = Document::new(20, 10, Rgba::WHITE).unwrap();
    doc.crop_rect(2, 2, 6, 4).unwrap();
    assert_eq!((doc.width, doc.height), (6, 4));
}

#[test]
fn locked_layer_rejects_paint() {
    let mut doc = Document::new(8, 8, Rgba::WHITE).unwrap();
    doc.active_layer_mut().locked = true;
    let err = doc.paint_stamp(2.0, 2.0, BrushSettings::default(), false).unwrap_err();
    assert!(err.to_string().contains("locked"));
}

#[test]
fn text_layer_rasterizes_visible_pixels() {
    let mut doc = Document::new(160, 80, Rgba::WHITE).unwrap();
    let mut text = librepix::engine::text::TextLayer::default();
    text.content = "LibrePix".into();
    text.color = [0, 0, 0, 255];
    doc.add_text_layer(text).unwrap();
    let pixels = doc.active_layer().pixels.as_ref().unwrap();
    let inked = pixels.pixels.chunks_exact(4).any(|p| p[3] > 0 && p[0] < 250);
    assert!(inked);
}

#[test]
fn shape_layer_draws_filled_rectangle() {
    let mut doc = Document::new(40, 40, Rgba::TRANSPARENT).unwrap();
    doc.add_shape_layer(librepix::engine::shapes::ShapeLayer {
        kind: librepix::engine::shapes::ShapeKind::Rectangle,
        x0: 5.0,
        y0: 5.0,
        x1: 20.0,
        y1: 20.0,
        fill: [255, 0, 0, 255],
        stroke: [0, 0, 0, 255],
        stroke_width: 1.0,
        filled: true,
        radius: 0.0,
        sides: 6,
    })
    .unwrap();
    assert_eq!(doc.active_layer().pixels.as_ref().unwrap().get(10, 10).r, 255);
}

#[test]
fn curves_raise_midtones() {
    let src = Rgba::new(128, 128, 128, 255);
    let out = apply_pixel(
        &Adjustment::Curves {
            points: vec![(0.0, 0.0), (128.0, 180.0), (255.0, 255.0)],
            red: Vec::new(),
            green: Vec::new(),
            blue: Vec::new(),
        },
        src,
    );
    assert!(out.r > 150);
    assert_eq!(out.a, 255);
}

#[test]
fn levels_clip_shadows_and_highlights() {
    let dark = apply_pixel(
        &Adjustment::Levels { in_black: 40.0, in_white: 200.0, gamma: 1.0, out_black: 0.0, out_white: 255.0 },
        Rgba::new(20, 20, 20, 255),
    );
    let bright = apply_pixel(
        &Adjustment::Levels { in_black: 40.0, in_white: 200.0, gamma: 1.0, out_black: 0.0, out_white: 255.0 },
        Rgba::new(240, 240, 240, 255),
    );
    assert_eq!(dark.r, 0);
    assert_eq!(bright.r, 255);
}

#[test]
fn drop_shadow_darkens_pixels_beside_the_layer() {
    let mut doc = Document::new(48, 48, Rgba::WHITE).unwrap();
    doc.add_shape_layer(librepix::engine::shapes::ShapeLayer {
        kind: librepix::engine::shapes::ShapeKind::Rectangle,
        x0: 16.0,
        y0: 16.0,
        x1: 30.0,
        y1: 30.0,
        fill: [20, 20, 20, 255],
        stroke: [0, 0, 0, 0],
        stroke_width: 0.0,
        filled: true,
        radius: 0.0,
        sides: 6,
    })
    .unwrap();
    doc.set_drop_shadow(true);
    let img = doc.composite().unwrap();
    let mut darkened = false;
    for y in 0..48 {
        for x in 0..48 {
            if (16..=30).contains(&x) && (16..=30).contains(&y) {
                continue;
            }
            if img.get(x, y).r < 245 {
                darkened = true;
            }
        }
    }
    assert!(darkened, "drop shadow should darken pixels outside the shape");
}

#[test]
fn mask_paint_hides_layer_pixels() {
    let mut doc = Document::new(24, 24, Rgba::new(255, 0, 0, 255)).unwrap();
    doc.add_raster_layer("Paint").unwrap();
    doc.fg = Rgba::new(0, 255, 0, 255);
    doc.fill_selection_or_layer(Rgba::new(0, 255, 0, 255)).unwrap();
    doc.add_reveal_mask();
    doc.paint_mask_stamp(12.0, 12.0, 10.0, false).unwrap();
    let img = doc.composite().unwrap();
    assert_eq!(img.get(12, 12).g, 0);
    assert_eq!(img.get(1, 1).g, 255);
}

#[test]
fn showcase_composition_has_live_layers() {
    let doc = librepix::engine::showcase::build_showcase().unwrap();
    assert!(doc.layers.len() >= 6);
    assert!(doc.layers.iter().any(|l| l.name == "Caption Card" && l.styles.drop_shadow.is_some()));
    assert!(doc.layers.iter().any(|l| l.name == "Title"));
    assert!(doc.layers.iter().any(|l| l.name == "Curves 1"));
    assert!(doc.layers.iter().any(|l| l.name == "Harbor Plate" && l.mask.is_some()));
    let img = doc.composite().unwrap();
    assert_eq!((img.width, img.height), (1440, 900));
}

#[test]
fn showcase_headland_meets_the_water_without_a_vertical_cut() {
    let doc = librepix::engine::showcase::build_showcase().unwrap();
    let plate = doc.layers[0].pixels.as_ref().expect("Harbor Plate pixels");
    // A row through the headland used to jump from rock to open sky at x = 0.48 * width.
    let y = 500u32;
    let mut max_jump = 0i32;
    for x in 640..820 {
        let a = plate.get(x as i32, y as i32);
        let b = plate.get(x as i32 + 1, y as i32);
        let jump = (a.r as i32 - b.r as i32).abs()
            + (a.g as i32 - b.g as i32).abs()
            + (a.b as i32 - b.b as i32).abs();
        max_jump = max_jump.max(jump);
    }
    assert!(
        max_jump < 80,
        "headland still ends in a hard vertical cut, max neighbour jump {max_jump}"
    );

    // The foreground rock shelf used to stop at x = 0.42 * width.
    let y = 870u32;
    let mut rock_jump = 0i32;
    for x in 560..760 {
        let a = plate.get(x as i32, y as i32);
        let b = plate.get(x as i32 + 1, y as i32);
        let jump = (a.r as i32 - b.r as i32).abs()
            + (a.g as i32 - b.g as i32).abs()
            + (a.b as i32 - b.b as i32).abs();
        rock_jump = rock_jump.max(jump);
    }
    assert!(
        rock_jump < 80,
        "foreground rock still ends in a hard vertical cut, max neighbour jump {rock_jump}"
    );

    // The headland base used to sit below the open-water horizon and end in a step.
    fn first_water_row(plate: &librepix::engine::raster::Raster, x: u32) -> u32 {
        for y in 430..620 {
            let p = plate.get(x as i32, y as i32);
            if p.b as i32 > p.r as i32 + 24 && p.g as i32 > p.r as i32 + 8 {
                return y;
            }
        }
        panic!("no waterline at x={x}");
    }
    let left_water = first_water_row(plate, 120);
    let right_water = first_water_row(plate, 1200);
    let delta = (left_water as i32 - right_water as i32).abs();
    assert!(
        delta <= 4,
        "headland base sits off the water horizon, left {left_water} right {right_water}"
    );
}

#[test]
fn new_blend_modes_change_pixels() {
    let vivid = composite_pixel([40, 40, 40, 255], [200, 30, 30, 255], BlendMode::VividLight, 1.0);
    let pin = composite_pixel([40, 40, 40, 255], [200, 30, 30, 255], BlendMode::PinLight, 1.0);
    let hard = composite_pixel([40, 40, 40, 255], [200, 30, 30, 255], BlendMode::HardMix, 1.0);
    assert_ne!(vivid, pin);
    assert!(hard[0] == 0 || hard[0] == 255);
    let dissolved = composite_pixel([10, 10, 10, 255], [250, 250, 250, 40], BlendMode::Dissolve, 1.0);
    assert_eq!(dissolved[3], 255);
}

#[test]
fn high_pass_and_radial_blur_and_reduce_noise_run() {
    let mut doc = Document::new(32, 24, Rgba::new(80, 40, 20, 255)).unwrap();
    doc.paint_stamp(16.0, 12.0, BrushSettings { size: 10.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false).unwrap();
    let before = doc.composite().unwrap();
    doc.apply_filter_active(&Filter::HighPass { radius: 2.0 }).unwrap();
    let high = doc.composite().unwrap();
    assert_ne!(before.pixels, high.pixels);
    doc.apply_filter_active(&Filter::RadialBlur { amount: 8.0 }).unwrap();
    doc.apply_filter_active(&Filter::ReduceNoise { radius: 1 }).unwrap();
    assert_eq!(doc.composite().unwrap().width, 32);
}

#[test]
fn clipping_mask_limits_the_layer_above() {
    let mut doc = Document::new(16, 16, Rgba::TRANSPARENT).unwrap();
    let mut base = Raster::new(16, 16).unwrap();
    for y in 0..16 {
        for x in 0..8 {
            base.set(x, y, Rgba::new(255, 0, 0, 255));
        }
    }
    doc.layers[0].pixels = Some(base);
    doc.add_raster_layer("Clip").unwrap();
    doc.fg = Rgba::new(0, 0, 255, 255);
    doc.paint_stamp(8.0, 8.0, BrushSettings { size: 24.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false).unwrap();
    doc.active_layer_mut().clip = true;
    let img = doc.composite().unwrap();
    assert_eq!(img.get(2, 8).b, 255);
    assert_eq!(img.get(14, 8).a, 0);
}

#[test]
fn apply_mask_bakes_alpha_and_trim_crops_transparency() {
    let mut doc = Document::new(20, 12, Rgba::TRANSPARENT).unwrap();
    doc.fg = Rgba::new(10, 200, 40, 255);
    doc.paint_stamp(10.0, 6.0, BrushSettings { size: 6.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false).unwrap();
    doc.add_reveal_mask();
    doc.invert_mask().unwrap();
    doc.apply_mask().unwrap();
    assert!(doc.active_layer().mask.is_none());
    doc.fg = Rgba::new(10, 200, 40, 255);
    doc.paint_stamp(4.0, 4.0, BrushSettings { size: 4.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false).unwrap();
    doc.trim_transparent().unwrap();
    assert!(doc.width < 20 || doc.height < 12);
}

#[test]
fn lock_transparent_keeps_empty_pixels_empty() {
    let mut doc = Document::new(12, 12, Rgba::TRANSPARENT).unwrap();
    doc.active_layer_mut().lock_transparent = true;
    doc.fg = Rgba::new(255, 0, 0, 255);
    doc.paint_stamp(6.0, 6.0, BrushSettings { size: 8.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false).unwrap();
    assert_eq!(doc.active_layer().pixels.as_ref().unwrap().get(6, 6).a, 0);
}

#[test]
fn selection_expand_and_history_jump() {
    let mut sel = Selection::rect(16, 16, 4, 4, 8, 8);
    let before = sel.bounds().unwrap();
    sel.expand(2);
    let after = sel.bounds().unwrap();
    assert!(after.2 - after.0 > before.2 - before.0);
    let doc = Document::new(8, 8, Rgba::WHITE).unwrap();
    let mut history = History::new(doc.clone(), 8);
    let mut edited = doc.clone();
    edited.layers[0].name = "Edited".into();
    history.push("Rename", edited);
    let jumped = history.jump(0).unwrap();
    assert_eq!(jumped.layers[0].name, "Background");
}

#[test]
fn transform_scale_changes_active_pixels() {
    let mut doc = Document::new(24, 24, Rgba::TRANSPARENT).unwrap();
    doc.fg = Rgba::new(255, 255, 0, 255);
    doc.paint_stamp(12.0, 12.0, BrushSettings { size: 8.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 }, false).unwrap();
    doc.transform_active(0.5, 0.0).unwrap();
    let px = doc.active_layer().pixels.as_ref().unwrap();
    assert!(px.width != 24 || px.get(12, 12).a < 255);
}

#[test]
fn alpine_dusk_studio_document_composites() {
    let doc = librepix::engine::alpine::build_alpine_dusk().unwrap();
    assert_eq!((doc.width, doc.height), (1600, 900));
    assert!(doc.layers.iter().any(|l| l.name == "ALPINE DUSK" && l.styles.drop_shadow.is_some()));
    assert!(doc.layers.iter().any(|layer| {
        matches!(&layer.kind, librepix::engine::layer::LayerKind::Text(text) if text.content == "WRITTEN IN RUST BY YEASIN ARAFAT SADIQ")
    }));
    assert!(doc.layers.iter().any(|l| l.name == "Curves 1"));
    assert!(doc.layers.iter().any(|l| l.name == "Hiker" && l.mask.is_some()));
    let img = doc.composite().unwrap();
    assert_eq!((img.width, img.height), (1600, 900));
    let sky = img.get(40, 40);
    assert!(sky.b > sky.r, "night sky should stay cool");
}

#[test]
fn showcase_layer_ids_are_unique() {
    let doc = librepix::engine::showcase::build_showcase().unwrap();
    let mut ids: Vec<u64> = doc.layers.iter().map(|l| l.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), doc.layers.len());
}
