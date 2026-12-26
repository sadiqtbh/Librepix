# Windows packaging

Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev

The Windows executable embeds `assets/brand/librepix-icon.ico` through `build.rs` and `windres`. The icon file is used verbatim. The release binary uses the Windows GUI subsystem, so launching it does not open a console window.

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
cp target/x86_64-pc-windows-gnu/release/librepix.exe dist/librepix.exe
wixl -a x64 -o dist/librepix-1.0.0-x86_64.msi packaging/windows/librepix.wxs
```

The zip package is `dist/librepix-1.0.0-windows-x86_64.zip`. It contains `librepix.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, and `librepix-icon.ico`.
