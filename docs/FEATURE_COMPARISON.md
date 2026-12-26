<!-- Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev -->
# LibrePix feature status

Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev

This document records the status of each LibrePix editing feature in the current build.

Status words:

- **Present** — already in LibrePix before this pass
- **Added** — implemented in this pass
- **Partial** — works, with a narrower control set
- **Out of scope** — not part of LibrePix

| Area | LibrePix |
|---|---|
| Move, auto-select, align | Present. Align edges and centers. Distribute centers the active layer. |
| Rectangular and elliptical marquee, selection modes, feather | Present |
| Lasso | Present |
| Polygonal lasso | Added. Click corners, Enter closes the selection. |
| Magic wand tolerance and contiguous | Present |
| Crop aspect, straighten, apply/cancel | Added. Drag stores the crop; Apply and Cancel are on the options bar. Straighten rotates the canvas before the crop. |
| Eyedropper sample size | Added. Point, 3×3, and 5×5 averages. |
| Spot healing | Added. Patch heal averages a ring of nearby pixels. |
| Brush size, hardness, opacity, flow, spacing | Present. Airbrush and pressure toggles are on the options bar. |
| Clone stamp | Present. Source is set on the first click. |
| Eraser | Present |
| Gradient linear, radial, angle, reflected, diamond, transparency | Added |
| Pen path, stroke, fill, convert to selection | Added stroke and fill on the Paths tab |
| Type size, weight, tracking, alignment | Partial. Live type layers, tracking, and alignment. Leading is the font line step. |
| Shapes: rectangle, rounded rectangle, ellipse, line, polygon | Partial. Rectangle, rounded rectangle, ellipse, and line are on the rail. Polygon exists in the engine. |
| Hand, space pan, zoom, fit, 100% | Present |
| Pixel, type, shape, adjustment, and group layers | Present |
| Blend modes | Added Dissolve, Vivid Light, Linear Light, Pin Light, and Hard Mix. The earlier set remains. |
| Layer masks: paint, invert, toggle, apply | Added apply and disable. Invert and paint were already present. |
| Clipping masks | Added. A clipped layer is limited by the alpha of the layer below. |
| Locks: transparent, pixels, position, all | Added enforcement of lock transparent pixels. The other locks were already stored and shown. |
| Layer styles | Present and rendered live: bevel, stroke, inner shadow, inner glow, satin, color overlay, gradient overlay, outer glow, drop shadow |
| Curves, Levels, Hue/Saturation | Present, including RGB channels on Curves |
| Brightness/Contrast, Vibrance, Exposure, Black & White, Photo Filter, Posterize, Threshold, Invert, Gradient Map | Present |
| Color Balance shadows, midtones, highlights | Added shadow and highlight cyan/red controls beside the midtone balance |
| Gaussian, Box, Motion blur, Sharpen, Unsharp Mask, Median, Pixelate, Emboss, Find Edges, Add Noise, Vignette | Present |
| Radial Blur, High Pass, Reduce Noise | Added |
| Marching ants, Select All, Deselect, Inverse, Feather, Expand, Contract | Present |
| Free Transform scale and rotate, flip, 90° rotate | Partial. Scale, rotate, and flips are menu commands. Ctrl+T toggles transform handles. |
| Image Size and Canvas Size | Present |
| Trim transparent pixels | Added |
| Rulers | Present |
| Guides, snap, pixel grid | Partial. Rulers are drawn. Guide storage exists; dragging guides from the ruler is not yet a finished gesture. |
| Channels tab with thumbnails and visibility | Added |
| Paths tab | Added stroke, fill, and selection |
| History list, jump, undo, redo | Present. Window › History opens the step list. |
| Info: cursor, RGBA, hex, HSL, selection size | Added |
| Navigator thumbnail and zoom slider | Present. The red viewport box is drawn. |
| PNG, JPEG, WebP, BMP, TIFF, `.lpx` | Present |
| PSD layers, PackBits, names, opacity, visibility, blend, masks, DPI, composite preview | Added masks, clipping, and DPI. Composite preview and PackBits were already written. |
| Export As format, quality, resize, estimated size | Added |
| Shortcuts listed in the brief | Present, plus Shift+L for polygonal lasso and Enter to close it |
| Layer context menu | Added Duplicate, Delete, and Layer Style entries |
| Drag and drop open | Added |
| Cloud services, 3D, video, Camera Raw, plugins, CMYK/Lab, 16/32-bit | Out of scope |
| Smart objects, pattern libraries, GPU compositor | Out of scope for this pass |

## What this pass changed

LibrePix gained the missing blend modes, three filters, tonal Color Balance controls, clipping, mask apply, lock-transparent painting, polygonal lasso, crop apply/cancel with straighten, eyedropper averages, patch healing, shaped gradients, path stroke and fill, channel thumbnails, a fuller Info panel, PSD masks and DPI, Export As estimates, layer context actions, and drag-and-drop opening.

## Honest limits

LibrePix is an 8-bit RGB editor. It does not implement cloud features, 3D, video, Camera Raw, or plugin hosting, and it reads and writes PNG, JPEG, WebP, BMP, TIFF, PSD, and `.lpx`. Free Transform is scale, rotate, and flip rather than skew and perspective. Guide dragging and a full character panel are still limited.
