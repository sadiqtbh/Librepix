<!-- Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev -->
<div align="center">

<img src="assets/brand/librepix-icon-256.png" alt="LibrePix app icon" width="130" height="130" />

# LibrePix

> [!IMPORTANT]
> **🌟 100% Open Source & Free** — the full source code is public in this repo under the [MIT or Apache-2.0 license](LICENSE). If it helps you, [⭐ star this repo](https://github.com/sadiqtbh/Librepix/stargazers) — it really helps other people find it.

<div align="center">

[![GitHub stars](https://img.shields.io/github/stars/sadiqtbh/Librepix?style=for-the-badge&logo=github)](https://github.com/sadiqtbh/Librepix/stargazers)

</div>

### A native photo editor, written in pure Rust.
**Layers, masks, adjustment layers, layer styles, type, shapes, and real layered files — in a fast desktop app for Windows and Linux that works offline, with no account.**

[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20(x64)-0078D6?style=for-the-badge&logo=rust&logoColor=white)](https://librepix.sadiqtbh.app)
[![Latest Release](https://img.shields.io/badge/Release-v1.0.0-059669?style=for-the-badge&logo=github)](https://github.com/sadiqtbh/Librepix/releases/tag/v1.0.0)
[![License](https://img.shields.io/badge/License-MIT%20%7C%20Apache--2.0-059669?style=for-the-badge)](LICENSE)
[![Official Website](https://img.shields.io/badge/Website-librepix.sadiqtbh.app-2563eb?style=for-the-badge&logo=googlechrome&logoColor=white)](https://librepix.sadiqtbh.app)

<br/>

[**Windows Setup (.exe)**](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-windows-x86_64-setup.exe) &nbsp;•&nbsp; [**Windows MSI (.msi)**](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-x86_64.msi) &nbsp;•&nbsp; [**Windows Portable (.zip)**](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-windows-x86_64.zip) &nbsp;•&nbsp; [**Windows Executable (.exe)**](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix.exe) &nbsp;•&nbsp; [**Debian / Ubuntu (.deb)**](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix_1.0.0_amd64.deb) &nbsp;•&nbsp; [**Linux Tarball (.tar.gz)**](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-linux-x86_64.tar.gz)

</div>

---

## 🌟 Overview

**LibrePix** opens a photograph, stacks pixel, type, shape, group, and adjustment layers, paints and retouches, and saves both flat images and layered projects. The editor is a single Rust crate with an `egui` desktop shell. There is no browser runtime and no account.

Save an editable `.lpx` project (`Ctrl+S`) to pick up right where you left off, open and export layered PSD files, or export a flat **PNG**, **JPEG**, **WebP**, **BMP**, or **TIFF** image.

> **Local & offline by design:** LibrePix requires no account and no network connection. Editing and exporting happen entirely on your computer.

<div align="center">

<img src="docs/screenshots/editor_main.png" alt="LibrePix studio workspace with the Alpine Dusk composition" width="850" />

*The LibrePix studio workspace with the Alpine Dusk showcase composition.*

</div>

---

## 📸 Visual Showcase

<div align="center">

### 1. Studio Workspace & Layers
*Pixel, type, shape, adjustment, and group layers with thumbnails, blend modes, opacity, fill, and locks — plus live layer effects.*

<img src="docs/screenshots/editor-desktop.png" alt="LibrePix studio workspace and Layers panel" width="850" />

<br/><br/>

### 2. Curves, Levels & Hue/Saturation
*Editable adjustment layers with draggable Curves points, Levels over the live histogram, and Hue/Saturation with lightness and colorize.*

<img src="docs/screenshots/studio-levels.png" alt="LibrePix Levels panel over the live histogram" width="850" />

<br/><br/>

<img src="docs/screenshots/studio-hue-saturation.png" alt="LibrePix Hue/Saturation panel" width="850" />

<br/><br/>

### 3. Live Layer Styles
*Bevel & Emboss, Stroke, Inner Shadow, Inner Glow, Satin, Color Overlay, Gradient Overlay, Outer Glow, and Drop Shadow, with a live preview.*

<img src="docs/screenshots/editor-adjust.png" alt="LibrePix Layer Style dialog with Drop Shadow controls" width="850" />

<br/><br/>

### 4. History
*The step list records every edit, so you can jump back to any step, undo, or redo.*

<img src="docs/screenshots/studio-history.png" alt="LibrePix History panel" width="850" />

<br/><br/>

### 5. Export As
*Choose the format, quality, and scale, and see the output size and an estimated file size before exporting.*

<img src="docs/screenshots/studio-export-as.png" alt="LibrePix Export As dialog" width="850" />

<br/><br/>

### 6. About LibrePix
*Version, license, developer links, and more apps by Yeasin Arafat Sadiq.*

<img src="docs/screenshots/editor-about.png" alt="LibrePix About dialog" width="850" />

</div>

---
## ✨ Features

### Tools and options bar

- **Move** — drag the active layer, auto-select, and align left, center, or right
- **Rectangular and elliptical marquee** — new, add, subtract, and intersect, with feather and marching ants
- **Lasso and polygonal lasso** — freehand outline, or click corners and press Enter to close
- **Magic wand** — tolerance and contiguous sampling
- **Crop** — aspect presets, straighten, then Apply or Cancel
- **Eyedropper** — point sample, 3×3 average, or 5×5 average, writing the foreground color
- **Spot healing** — paints a patch from a ring of nearby pixels
- **Brush, pencil, and eraser** — size, hardness, opacity, flow, and spacing, with `[` and `]`
- **Clone stamp** — set a source, then paint from that point
- **Gradient** — linear, radial, angle, reflected, and diamond, with optional transparency
- **Fill** — foreground fill of the selection or the layer
- **Pen** — place anchors, then stroke, fill, or convert the path to a selection
- **Type** — font size, bold, color, tracking, and left, center, or right alignment on a live type layer
- **Shapes** — rectangle, rounded rectangle, ellipse, and line, with fill and stroke
- **Hand and zoom** — Space pans, the wheel zooms, and Ctrl+0 / Ctrl+1 fit the canvas or show actual pixels

### Layers, masks, blend modes, and effects

- Pixel, type, shape, adjustment, and group layers
- Opacity, fill, visibility, duplicate, delete, raise, lower, merge down, flatten, and rasterize
- Locks for transparent pixels, painted pixels, position, and the whole layer
- Layer masks: reveal all, mask from the selection, paint the mask, invert, disable, apply, and delete
- Clipping masks that limit a layer to the alpha of the layer below
- Blend modes: Normal, Dissolve, Darken, Multiply, Color Burn, Linear Burn, Lighten, Screen, Color Dodge, Linear Dodge, Overlay, Soft Light, Hard Light, Vivid Light, Linear Light, Pin Light, Hard Mix, Difference, Exclusion, Subtract, Divide, Hue, Saturation, Color, and Luminosity
- Live layer styles: Bevel & Emboss, Stroke, Inner Shadow, Inner Glow, Satin, Color Overlay, Gradient Overlay, Outer Glow, and Drop Shadow

### Adjustments

Adjustment layers stay editable. The same adjustments can also be applied directly to pixels.

- Curves with RGB, red, green, and blue channels, presets, and draggable points
- Levels with black, gamma, white, and output levels
- Hue/Saturation, including lightness and colorize
- Brightness/Contrast, Vibrance, and Exposure with offset and gamma
- Color Balance for midtones, with shadow and highlight cyan/red controls
- Black & White channel mix, Photo Filter, Posterize, Threshold, Invert, Gradient Map, Channel Mixer, and Desaturate

### Filters

Gaussian Blur, Box Blur, Motion Blur, Radial Blur, Sharpen, Unsharp Mask, High Pass, Add Noise, Median, Reduce Noise, Vignette, Emboss, Find Edges, Pixelate, Twirl, and Wave. Filter dialogs apply to the active layer, and a selection limits the result.

### Selections, transforms, and canvas

- Marching ants, Select All, Deselect, Inverse, Feather, Expand, and Contract
- Free Transform scale and rotate, plus flip horizontal, flip vertical, and 90° rotation
- Image Size and Canvas Size
- Crop to the selection, and trim transparent pixels
- Rulers on the canvas

### Panels

- **Layers** — thumbnails, blend mode, opacity, fill, and locks
- **Channels** — RGB, red, green, blue, and alpha thumbnails, with a channel view on the canvas
- **Paths** — the current pen path, with stroke, fill, and convert to selection
- **History** — the step list, jump to a step, undo, and redo
- **Info** — cursor position, RGBA, hex, HSL, document size, and selection size
- **Navigator** — document thumbnail and zoom slider
- **Histogram** — live tonal distribution

### Files

- Open and save PNG, JPEG, WebP, BMP, and TIFF
- Native `.lpx` projects: a ZIP archive with `manifest.json`, PNG layer payloads, optional masks, an optional selection, and a preview
- Layered PSD import and export for 8-bit RGB documents, including layer names, opacity, visibility, blend modes, clipping, masks, DPI, PackBits channel data, and a composite preview
- **Export As** chooses the format, quality, and scale, and shows the output size and an estimated file size
- Drag an image onto the window to open it

---

## 📦 Downloads & Packages (v1.0.0)

All release files are attached to the [LibrePix v1.0.0 release](https://github.com/sadiqtbh/Librepix/releases/tag/v1.0.0) ([latest release](https://github.com/sadiqtbh/Librepix/releases/latest)).

| Package File | Platform | Architecture | Size | Description | Link |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **`librepix-1.0.0-windows-x86_64-setup.exe`** | Windows 10 / 11 | x64 | ~5.4 MB | **Windows Setup Installer** (NSIS wizard) | [Download](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-windows-x86_64-setup.exe) |
| **`librepix-1.0.0-x86_64.msi`** | Windows 10 / 11 | x64 | ~5.4 MB | **Windows Installer package** (`.msi`) | [Download](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-x86_64.msi) |
| **`librepix-1.0.0-windows-x86_64.zip`** | Windows 10 / 11 | x64 | ~5.1 MB | **Portable ZIP** with `librepix.exe`, the icon, README, and licenses | [Download](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-windows-x86_64.zip) |
| **`librepix.exe`** | Windows 10 / 11 | x64 | ~10.1 MB | **Portable Standalone Executable** (no installation needed) | [Download](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix.exe) |
| **`librepix_1.0.0_amd64.deb`** | Debian / Ubuntu | amd64 | ~9.7 MB | **Debian package** with desktop entry and icons | [Download](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix_1.0.0_amd64.deb) |
| **`librepix-1.0.0-linux-x86_64.tar.gz`** | Linux | x86_64 | ~11.8 MB | **Linux tarball** with the binary, brand assets, fonts, and icons | [Download](https://github.com/sadiqtbh/Librepix/releases/download/v1.0.0/librepix-1.0.0-linux-x86_64.tar.gz) |

### Windows

Run the setup installer, or install with the MSI:

```bat
msiexec /i librepix-1.0.0-x86_64.msi
```

Both installers place LibrePix under Program Files and add Start Menu and Desktop shortcuts that use the flagship icon.

Or unpack the portable zip and run the executable:

```bat
tar -xf librepix-1.0.0-windows-x86_64.zip
librepix-1.0.0-windows-x86_64\librepix.exe
```

`librepix.exe` is a Windows GUI build. It embeds `assets/brand/librepix-icon.ico` and does not open a console window.

### Linux

Debian / Ubuntu:

```sh
sudo apt install ./librepix_1.0.0_amd64.deb
librepix
```

Tarball:

```sh
tar -xzf librepix-1.0.0-linux-x86_64.tar.gz
./librepix-1.0.0-linux-x86_64/librepix
```

### SHA-256 Checksums

```text
e00fbd320f8a2a71f6080c8939705601d142642917ae23e5cb6d3336ea5816a0  librepix-1.0.0-windows-x86_64-setup.exe
e2cfc89fa920e125164c47ce8cc416965bc0e0575477ad0c2a81b539b4d76b56  librepix-1.0.0-x86_64.msi
cbd10734c0f66e1a0202eced861c6e1cff1c816d3cd16cdbff873b6566e61732  librepix-1.0.0-windows-x86_64.zip
df3bc5b9b056cfe3a833fb9b9138e696dede12792d01142c069997af8f261132  librepix.exe
6a9e28f6f32335f71096455f576e4839d4c99211818a893456f6804c1e776d15  librepix_1.0.0_amd64.deb
6f4cda3beceed7c62f3a28a6488dfb759e19e31bc490efa3823f43eb95bd124a  librepix-1.0.0-linux-x86_64.tar.gz
```

---

## ⌨️ Keyboard shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+N | New document |
| Ctrl+O | Open |
| Ctrl+S | Save |
| Ctrl+Shift+S | Save As |
| Ctrl+Z | Undo |
| Ctrl+Shift+Z / Ctrl+Y | Redo |
| Ctrl+A | Select all |
| Ctrl+D | Deselect |
| Ctrl+Shift+I | Invert selection |
| Ctrl+J | Duplicate layer |
| Ctrl+E | Merge down |
| Ctrl+Shift+E | Flatten |
| Ctrl+T | Toggle transform controls |
| Ctrl++ / Ctrl+- | Zoom in / out |
| Ctrl+0 | Fit on screen |
| Ctrl+1 | Actual pixels |
| V | Move |
| M / Shift+M | Rectangular / elliptical marquee |
| L / Shift+L | Lasso / polygonal lasso |
| W | Magic wand |
| C | Crop |
| I | Eyedropper |
| J | Spot healing |
| B | Brush |
| N | Pencil |
| S | Clone stamp |
| E | Eraser |
| G | Gradient |
| K | Fill |
| P | Pen |
| T | Type |
| U / Shift+U | Rectangle / ellipse |
| H | Hand |
| Z | Zoom |
| [ / ] | Smaller / larger brush |
| X | Swap foreground and background |
| D | Default colors |
| Q | Quick mask |
| F | Cycle screen mode |
| Space | Temporary pan |
| Enter | Close a polygonal lasso |
| Delete | Clear the selection |

---

## 🧱 Architecture

LibrePix is one Rust crate.

- `src/engine` — rasters, layers, blend modes, compositor, selections, brushes, filters, adjustments, type, shapes, transforms, and history
- `src/io` — PNG, JPEG, WebP, BMP, TIFF, PSD, and the native `.lpx` project
- `src/ui` — menus, tool rail, canvas, docks, dialogs, and preferences
- `src/main.rs` — desktop entry point and headless export
- `landing/` — static website
- `assets/brand/` — flagship app icon and mark
- `assets/icons/svg/` — editor icons rendered with resvg
- `build.rs` — embeds the flagship `.ico` into the Windows executable

The compositor walks layers from bottom to top, applies masks, fill, clipping, blend mode, and opacity, then evaluates adjustment layers against the pixels below. Layer styles are rendered from the layer alpha before the blend. History stores document snapshots, so undo restores the full layer stack.

Documents are 8-bit RGB.

---

## 🛠️ Build from source

Requirements: Rust 1.89 or newer (the dependency versions pinned in `Cargo.lock` need it), and a desktop environment with OpenGL.

```sh
git clone https://github.com/sadiqtbh/Librepix.git
cd Librepix
cargo build --release --locked
cargo test --locked
./target/release/librepix
./target/release/librepix photo.png
./target/release/librepix --studio-demo
./target/release/librepix photo.lpx --export out.png
```

Windows cross build from Linux, with the MinGW toolchain:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked --target x86_64-pc-windows-gnu
mkdir -p dist
cp target/x86_64-pc-windows-gnu/release/librepix.exe dist/librepix.exe
wixl -a x64 -o dist/librepix-1.0.0-x86_64.msi packaging/windows/librepix.wxs
makensis packaging/windows/librepix.nsi
```

`build.rs` runs `x86_64-w64-mingw32-windres` when the target OS is Windows and links the icon resource into the executable. Linux packages are built by [`scripts/package-linux.sh`](scripts/package-linux.sh). Build output goes to `dist/`, which is not committed; release binaries are published as GitHub Release assets.

---

## 📄 Native project format

A `.lpx` file is a ZIP archive with `manifest.json`, PNG layer payloads, optional masks, an optional selection, and a preview image.

---

## 🔗 Official links

- Official website: [https://librepix.sadiqtbh.app](https://librepix.sadiqtbh.app)
- Privacy policy: [https://librepix.sadiqtbh.app/privacy.html](https://librepix.sadiqtbh.app/privacy.html)
- Releases: [https://github.com/sadiqtbh/Librepix/releases](https://github.com/sadiqtbh/Librepix/releases)
- Developer: [https://sadiqtbh.dev](https://sadiqtbh.dev)

---

## 🔒 Privacy

No account. No subscription. LibrePix works offline and does not upload your photos. See the [privacy policy](https://librepix.sadiqtbh.app/privacy.html).

---

## 📜 License & Notices

LibrePix is dual-licensed under MIT or Apache-2.0, at your option. The short notice is in [LICENSE](LICENSE); the full texts are in [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). Third-party crate and font notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

---

## 🧩 More apps by Yeasin Arafat Sadiq

1. [TypeGrid](https://www.typegrid.site)
2. [Docklume](https://docklume.click)
3. [OneAppDock](https://oneappdock.com)
4. [DeskInbox](https://deskinbox.online)
5. [LayerCraft](https://www.layercraft.pics)
6. [NoTrace Files](https://notracefiles.app)
7. [OVPNix](https://ovpnix.xyz)
8. [LibrePDF](https://librepdf.sadiqtbh.app)
9. [GrizzlyProxy](https://grizzlyproxy.ovpnix.xyz)
10. [PlaceShift](https://sadiqtbh.dev/apps/placeshift)
11. [MailPulse](https://mailpulse.sadiqtbh.dev)
12. [OpenDeviceMirror](https://opendevicemirror.online)
13. [WipeVault](https://wipevault.pro)
14. [Winlume](https://sadiqtbh.dev)
15. [Tools by Sadiq](https://tools.sadiqtbh.dev)
16. [Sadiq UI](https://ui.sadiqtbh.dev)

---

## 👨‍💻 Developer & Attribution

Developed by **Yeasin Arafat Sadiq** — Software developer  
🌐 **Official Website**: [https://librepix.sadiqtbh.app](https://librepix.sadiqtbh.app)  
👨‍💻 **Developer Portfolio**: [https://sadiqtbh.dev](https://sadiqtbh.dev)  
🐙 **GitHub Profile**: [@sadiqtbh](https://github.com/sadiqtbh)  
✉️ **Contact**: [mail@sadiqtbh.dev](mailto:mail@sadiqtbh.dev)

More free apps by Yeasin Arafat Sadiq: TypeGrid, Docklume, OneAppDock, DeskInbox, LayerCraft, NoTrace Files, OVPNix, LibrePix, LibrePDF, GrizzlyProxy, PlaceShift, MailPulse, OpenDeviceMirror, WipeVault, Winlume, Tools by Sadiq, and Sadiq UI.
