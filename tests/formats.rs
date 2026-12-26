// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use librepix::engine::adjust::Adjustment;
use librepix::engine::blend::BlendMode;
use librepix::engine::color::Rgba;
use librepix::engine::document::Document;
use librepix::io::{open_document, save_document};
use std::path::Path;

fn sample_doc() -> Document {
    let mut doc = Document::new(24, 16, Rgba::new(30, 80, 140, 255)).unwrap();
    doc.add_raster_layer("Paint").unwrap();
    doc.fg = Rgba::new(240, 90, 40, 255);
    doc.paint_stamp(
        12.0,
        8.0,
        librepix::engine::brush::BrushSettings { size: 8.0, hardness: 1.0, opacity: 1.0, spacing: 0.2 },
        false,
    )
    .unwrap();
    doc.active_layer_mut().blend = BlendMode::Multiply;
    doc.active_layer_mut().opacity = 0.8;
    doc.add_adjustment(Adjustment::Invert);
    doc.title = "sample".into();
    doc
}

fn roundtrip(ext: &str) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("sample.{ext}"));
    let doc = sample_doc();
    save_document(&doc, &path, 90).unwrap();
    let loaded = open_document(&path).unwrap();
    assert_eq!(loaded.width, 24);
    assert_eq!(loaded.height, 16);
    let a = doc.composite().unwrap();
    let b = loaded.composite().unwrap();
    assert_eq!(a.width, b.width);
    // Flat formats keep the composite; layered formats keep layer count.
    if matches!(ext, "lpx" | "psd") {
        assert!(loaded.layers.len() >= 2);
    } else {
        let pa = a.get(2, 2);
        let pb = b.get(2, 2);
        let close = |x: u8, y: u8| (x as i16 - y as i16).abs() <= 8;
        assert!(close(pa.r, pb.r) && close(pa.g, pb.g) && close(pa.b, pb.b), "{ext}: {pa:?} vs {pb:?}");
    }
}

#[test]
fn png_roundtrip() { roundtrip("png"); }
#[test]
fn jpeg_roundtrip() { roundtrip("jpg"); }
#[test]
fn webp_roundtrip() { roundtrip("webp"); }
#[test]
fn bmp_roundtrip() { roundtrip("bmp"); }
#[test]
fn tiff_roundtrip() { roundtrip("tiff"); }
#[test]
fn lpx_roundtrip_keeps_layers_and_adjustment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.lpx");
    let doc = sample_doc();
    save_document(&doc, &path, 90).unwrap();
    let loaded = open_document(&path).unwrap();
    assert_eq!(loaded.layers.len(), doc.layers.len());
    assert!(matches!(
        loaded.layers.last().unwrap().kind,
        librepix::engine::layer::LayerKind::Adjustment(_)
    ));
    let a = doc.composite().unwrap();
    let b = loaded.composite().unwrap();
    assert_eq!(a.get(3, 3), b.get(3, 3));
}

#[test]
fn psd_roundtrip_keeps_layer_stack() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.psd");
    let doc = sample_doc();
    save_document(&doc, &path, 90).unwrap();
    let loaded = open_document(&path).unwrap();
    assert_eq!(loaded.layers.len(), doc.layers.len());
    assert_eq!(loaded.width, doc.width);
    assert_eq!(loaded.height, doc.height);
}

#[test]
fn psd_roundtrip_keeps_mask_dpi_and_composite() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("masked.psd");
    let mut doc = sample_doc();
    doc.dpi = 144.0;
    doc.layers[1].mask = Some(librepix::engine::layer::Mask::full(doc.width, doc.height));
    doc.layers[1].mask.as_mut().unwrap().data[0] = 0;
    save_document(&doc, &path, 90).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.windows(4).any(|w| w == b"8BIM"));
    let loaded = open_document(&path).unwrap();
    assert!((loaded.dpi - 144.0).abs() < 1.0, "dpi {}", loaded.dpi);
    let mask = loaded.layers[1].mask.as_ref().expect("mask");
    assert_eq!(mask.data[0], 0);
    assert_eq!(mask.data[1], 255);
    let preview = loaded.composite().unwrap();
    assert_eq!(preview.get(2, 2).a, 255);
}

#[test]
fn missing_file_is_an_error() {
    let err = open_document(Path::new("/tmp/librepix-does-not-exist-xyz.png")).unwrap_err();
    assert!(err.to_string().to_lowercase().contains("not found") || err.to_string().contains("Could not read"));
}

#[test]
fn unsupported_extension_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("note.txt");
    std::fs::write(&path, b"hello").unwrap();
    let err = open_document(&path).unwrap_err();
    assert!(err.to_string().contains("Unsupported") || err.to_string().contains("unrecognized"));
}

#[test]
fn corrupt_png_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad.png");
    std::fs::write(&path, b"not a png").unwrap();
    assert!(open_document(&path).is_err());
}
