// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/brand/librepix-icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = manifest.join("assets/brand/librepix-icon.ico");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc = out.join("librepix.rc");
    let obj = out.join("librepix-icon.o");

    let icon_path = icon.display().to_string().replace('\\', "/");
    fs::write(&rc, format!("1 ICON \"{icon_path}\"\n")).expect("write Windows icon resource");

    let windres = env::var("WINDRES").unwrap_or_else(|_| {
        if cfg!(windows) {
            "windres".into()
        } else {
            "x86_64-w64-mingw32-windres".into()
        }
    });

    let status = Command::new(&windres)
        .args(["-O", "coff", "-i"])
        .arg(&rc)
        .arg("-o")
        .arg(&obj)
        .status()
        .unwrap_or_else(|err| panic!("failed to run {windres}: {err}"));
    if !status.success() {
        panic!("{windres} failed to compile the LibrePix icon resource");
    }

    println!("cargo:rustc-link-arg-bins={}", obj.display());
}
