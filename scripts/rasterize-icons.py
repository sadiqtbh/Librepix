#!/usr/bin/env python3
# Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
"""Rasterize the original LibrePix SVG icons to 64×64 RGBA PNGs with resvg."""
from pathlib import Path
import resvg_py

ROOT = Path(__file__).resolve().parents[1] / "assets" / "icons"
SVG = ROOT / "svg"
PNG = ROOT / "png"
PNG.mkdir(parents=True, exist_ok=True)

for svg in sorted(SVG.glob("*.svg")):
    data = resvg_py.svg_to_bytes(svg_path=str(svg), width=64, height=64)
    (PNG / f"{svg.stem}.png").write_bytes(bytes(data))
    print(svg.stem)
