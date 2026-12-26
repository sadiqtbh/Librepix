// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use clap::Parser;
use eframe::egui;
use librepix::io::{export_flat, open_document};
use librepix::ui::app::LibrePixApp;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "librepix", version, about = "LibrePix — native photo and image editor")]
struct Args {
    /// Image or project to open on launch
    file: Option<PathBuf>,
    /// Composite a file to a flat image without opening the window
    #[arg(long)]
    export: Option<PathBuf>,
    /// JPEG quality used by --export
    #[arg(long, default_value_t = 90)]
    quality: u8,
    /// Open the studio showcase composition
    #[arg(long)]
    studio_demo: bool,
    /// Open the History panel on launch
    #[arg(long)]
    show_history: bool,
    /// Open the Export As dialog on launch
    #[arg(long)]
    show_export: bool,
    /// Open the About dialog on launch
    #[arg(long)]
    about: bool,
    /// Open the Layer Style dialog on the studio title layer
    #[arg(long)]
    layer_style: bool,
}

fn main() -> eframe::Result<()> {
    let args = Args::parse();
    if let Some(out) = args.export {
        let Some(input) = args.file else {
            eprintln!("LibrePix: --export needs an input file.");
            std::process::exit(2);
        };
        match open_document(&input).and_then(|doc| export_flat(&doc, &out, args.quality, 1.0)) {
            Ok(()) => {
                println!("Wrote {}", out.display());
                return Ok(());
            }
            Err(err) => {
                eprintln!("LibrePix: {err}");
                std::process::exit(1);
            }
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1100.0, 720.0])
        .with_title("LibrePix");
    if let Ok(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let open_path = args.file;
    let studio_demo = args.studio_demo;
    let about = args.about;
    let layer_style = args.layer_style;
    let show_history = args.show_history;
    let show_export = args.show_export;
    eframe::run_native(
        "LibrePix",
        options,
        Box::new(move |cc| {
            let mut app = LibrePixApp::new(cc, open_path.clone());
            if studio_demo {
                app.open_studio_demo();
            }
            if about {
                app.show_about_dialog();
            }
            if layer_style {
                app.show_layer_style_dialog();
            }
            if show_history {
                app.show_history_panel();
            }
            if show_export {
                app.show_export_dialog();
            }
            Ok(Box::new(app))
        }),
    )
}

fn load_icon() -> Result<egui::IconData, String> {
    let bytes = include_bytes!("../assets/brand/librepix-icon-256.png");
    let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let rgba = img.to_rgba8();
    Ok(egui::IconData {
        rgba: rgba.into_raw(),
        width: img.width(),
        height: img.height(),
    })
}
