#!/usr/bin/env python3
"""Generate Rudderset HyperOS "soft glass" icon assets from the approved artwork.

The source has a pure WHITE background around the rounded-square squircle.
This script crops tightly around the squircle, applies an anti-aliased
superellipse alpha mask fitted to the squircle contour, and removes the white
backdrop from anti-aliased edge pixels (un-compositing over white) so there is
no white fringe on dark taskbars or dark UI.

Exports every PNG referenced by Tauri, a multi-resolution icon.ico, icon.icns
and the in-app brand PNG (apps/desktop/src/assets/app-icon.png).

Usage: python3 scripts/generate_icons.py [source.jpg]
"""
import io
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(
    "/cursor/stores/user/grok-bot/agents/96c204df-245f-4182-9e65-b8bafdc1be07/assets/"
    "d1c74526b6e583ddafe00844d535d36ebd73fd9ff175d0d0ecbb7bfcc50a1117.jpg")
ICONS = ROOT / "src-tauri" / "icons"
ASSETS = ROOT / "apps" / "desktop" / "src" / "assets"

# Superellipse fitted (least squares) to the squircle contour of the 1024px source.
CX, CY, A, B, N = 513.75, 500.25, 411.75, 417.0, 4.8
SS = 4  # supersampling factor for the mask
PAD = 0.015  # small transparent margin so the edge is never clipped
INSET = 0.8  # pull mask slightly inward to drop the outermost white-blended fringe


def _unpremultiply(o: np.ndarray) -> np.ndarray:
    al = o[..., 3:4]
    o[..., :3] = np.where(al > 0, o[..., :3] * 255.0 / np.maximum(al, 1), 0)
    return o


def master() -> Image.Image:
    src = np.asarray(Image.open(SRC).convert("RGB")).astype(np.float64)
    h, w = src.shape[:2]
    yy, xx = np.mgrid[0 : h * SS, 0 : w * SS]
    x = (xx + 0.5) / SS - 0.5
    y = (yy + 0.5) / SS - 0.5
    inside = (np.abs((x - CX) / (A - INSET)) ** N + np.abs((y - CY) / (B - INSET)) ** N) <= 1.0
    alpha = inside.reshape(h, SS, w, SS).mean(axis=(1, 3))

    # Source is composited over pure white: C = a*F + (1-a)*255  =>  F = (C - (1-a)*255) / a
    safe = np.clip(alpha, 1e-3, 1.0)[..., None]
    rgb = (src - (1.0 - safe) * 255.0) / safe
    rgb = np.clip(rgb, 0, 255)
    rgb[alpha <= 0.002] = 0
    rgba = np.dstack([rgb, alpha * 255.0])

    side = max(2 * A, 2 * B) * (1 + 2 * PAD)
    half = side / 2
    x0, y0 = int(np.floor(CX - half)), int(np.floor(CY - half))
    x1, y1 = int(np.ceil(CX + half)), int(np.ceil(CY + half))
    pad = 4
    canvas = np.zeros((y1 - y0 + 2 * pad, x1 - x0 + 2 * pad, 4), dtype=np.float64)
    sy0, sx0 = max(y0, 0), max(x0, 0)
    sy1, sx1 = min(y1, h), min(x1, w)
    canvas[sy0 - y0 + pad : sy1 - y0 + pad, sx0 - x0 + pad : sx1 - x0 + pad] = rgba[sy0:sy1, sx0:sx1]
    canvas[..., :3] *= canvas[..., 3:4] / 255.0
    pmimg = Image.fromarray(canvas.round().astype(np.uint8), "RGBA")
    fx, fy = (CX - half) - x0 + pad, (CY - half) - y0 + pad
    fw, fh = x1 - x0, y1 - y0
    size = 1024
    out = pmimg.transform((size, size), Image.EXTENT, (fx, fy, fx + fw, fy + fh), resample=Image.BICUBIC)
    o = _unpremultiply(np.asarray(out).astype(np.float64))
    return Image.fromarray(np.clip(o, 0, 255).round().astype(np.uint8), "RGBA")


def scaled(m: Image.Image, size: int) -> Image.Image:
    a = np.asarray(m).astype(np.float64)
    a[..., :3] *= a[..., 3:4] / 255.0
    pm = Image.fromarray(a.round().astype(np.uint8), "RGBA").resize(
        (size, size), Image.BOX if size < m.size[0] else Image.BICUBIC)
    o = _unpremultiply(np.asarray(pm).astype(np.float64))
    return Image.fromarray(np.clip(o, 0, 255).round().astype(np.uint8), "RGBA")


def write_ico(m: Image.Image, path: Path, sizes):
    blobs = []
    for s in sizes:
        buf = io.BytesIO()
        scaled(m, s).save(buf, format="PNG", optimize=True)
        blobs.append(buf.getvalue())
    header = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    entries = b""
    for s, b in zip(sizes, blobs):
        entries += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(b), offset)
        offset += len(b)
    path.write_bytes(header + entries + b"".join(blobs))


def main():
    m = master()
    ICONS.mkdir(parents=True, exist_ok=True)
    ASSETS.mkdir(parents=True, exist_ok=True)
    for name, size in {
        "32x32.png": 32,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "icon.png": 512,
    }.items():
        scaled(m, size).save(ICONS / name, optimize=True)
    scaled(m, 128).save(ASSETS / "app-icon.png", optimize=True)
    write_ico(m, ICONS / "icon.ico", [16, 24, 32, 48, 64, 128, 256])
    icns_types = {b"icp4": 16, b"icp5": 32, b"icp6": 64, b"ic07": 128, b"ic08": 256,
                  b"ic09": 512, b"ic10": 1024, b"ic11": 32, b"ic12": 64, b"ic13": 256, b"ic14": 512}
    chunks = b""
    for t, s in icns_types.items():
        buf = io.BytesIO()
        scaled(m, s).save(buf, format="PNG", optimize=True)
        data = buf.getvalue()
        chunks += t + struct.pack(">I", len(data) + 8) + data
    (ICONS / "icon.icns").write_bytes(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)
    print("icons written")


if __name__ == "__main__":
    main()
