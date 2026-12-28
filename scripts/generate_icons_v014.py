#!/usr/bin/env python3
"""Build Rudderset 0.1.4 icon set from the user's blue squircle artwork.

The source PNG has solid black corners outside the rounded squircle. Those
corners are removed with a supersampled superellipse mask and the edge is
un-premultiplied against black so the rim stays blue instead of a dark fringe.
"""
import io, struct
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path("/workspace/New-Settings")
SRC = Path("/home/box/agent-data/agents/96c204df-245f-4182-9e65-b8bafdc1be07/attachments/299b469a2d52c8f47c9976ddb5d80477cf8283f530329bc689c76a4771884622.png")
ICONS = ROOT / "src-tauri" / "icons"
ASSETS = ROOT / "apps" / "desktop" / "src" / "assets"
DOCS = ROOT / "docs" / "images"
PW = ROOT / "portable-win"

CX, CY, A, B, N = 626.5, 626.5, 626.5, 625.5, 4.9
SS = 4
INSET = 7.0
PAD = 0.03

def unpre(o):
    al = o[..., 3:4]
    o[..., :3] = np.where(al > 0, o[..., :3] * 255.0 / np.maximum(al, 1), 0)
    return o

def master():
    src = np.asarray(Image.open(SRC).convert("RGB")).astype(np.float64)
    h, w = src.shape[:2]
    yy, xx = np.mgrid[0:h * SS, 0:w * SS]
    x = (xx + 0.5) / SS - 0.5
    y = (yy + 0.5) / SS - 0.5
    inside = (np.abs((x - CX) / (A - INSET)) ** N + np.abs((y - CY) / (B - INSET)) ** N) <= 1.0
    alpha = inside.reshape(h, SS, w, SS).mean(axis=(1, 3))
    safe = np.clip(alpha, 1e-3, 1.0)[..., None]
    # Source corners are black, so edge pixels are premultiplied against black.
    rgb = np.clip(src / safe, 0, 255)
    rgb[alpha <= 0.002] = 0
    rgba = np.dstack([rgb, alpha * 255.0])
    side = max(2 * (A - INSET), 2 * (B - INSET)) * (1 + 2 * PAD)
    half = side / 2
    x0, y0 = CX - half, CY - half
    pm = rgba.copy()
    pm[..., :3] *= pm[..., 3:4] / 255.0
    img = Image.fromarray(pm.round().astype(np.uint8), "RGBA")
    size = 1024
    out = img.transform((size, size), Image.EXTENT, (x0, y0, x0 + side, y0 + side), resample=Image.BICUBIC, fillcolor=(0, 0, 0, 0))
    o = unpre(np.asarray(out).astype(np.float64))
    return Image.fromarray(np.clip(o, 0, 255).round().astype(np.uint8), "RGBA")

def scaled(m, size):
    a = np.asarray(m).astype(np.float64)
    a[..., :3] *= a[..., 3:4] / 255.0
    pm = Image.fromarray(a.round().astype(np.uint8), "RGBA").resize((size, size), Image.LANCZOS if size < m.size[0] else Image.BICUBIC)
    o = unpre(np.asarray(pm).astype(np.float64))
    return Image.fromarray(np.clip(o, 0, 255).round().astype(np.uint8), "RGBA")

def write_ico(m, path, sizes):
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

def write_icns(m, path):
    types = {b"icp4": 16, b"icp5": 32, b"icp6": 64, b"ic07": 128, b"ic08": 256,
             b"ic09": 512, b"ic10": 1024, b"ic11": 32, b"ic12": 64, b"ic13": 256, b"ic14": 512}
    chunks = b""
    for t, s in types.items():
        buf = io.BytesIO()
        scaled(m, s).save(buf, format="PNG", optimize=True)
        data = buf.getvalue()
        chunks += t + struct.pack(">I", len(data) + 8) + data
    path.write_bytes(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)

def soft_bg(w, h, top, bottom, glow):
    yy = np.linspace(0, 1, h)[:, None, None]
    base = np.array(top)[None, None, :] * (1 - yy) + np.array(bottom)[None, None, :] * yy
    base = np.repeat(base, w, axis=1)
    Y, X = np.mgrid[0:h, 0:w]
    for (gx, gy, r, col, strength) in glow:
        d = np.sqrt(((X - gx) / r) ** 2 + ((Y - gy) / r) ** 2)
        f = np.clip(1 - d, 0, 1) ** 1.6 * strength
        base = base * (1 - f[..., None]) + np.array(col)[None, None, :] * f[..., None]
    return Image.fromarray(np.clip(base, 0, 255).round().astype(np.uint8), "RGB")

def paste_icon(bg, icon, xy):
    shadow = Image.new("RGBA", bg.size, (0, 0, 0, 0))
    a = icon.split()[3]
    sh = Image.new("RGBA", icon.size, (20, 70, 140, 90))
    sh.putalpha(a.point(lambda v: int(v * 0.35)))
    shadow.paste(sh, (xy[0], xy[1] + max(2, icon.size[1] // 28)), sh)
    shadow = shadow.filter(ImageFilter.GaussianBlur(max(2, icon.size[1] // 22)))
    out = bg.convert("RGBA")
    out.alpha_composite(shadow)
    out.alpha_composite(icon, xy)
    return out.convert("RGB")

def main():
    m = master()
    Path("/workspace/rudderset-014/icon").mkdir(parents=True, exist_ok=True)
    m.save("/workspace/rudderset-014/icon/icon-master-1024.png")
    for name, size in {"32x32.png": 32, "128x128.png": 128, "128x128@2x.png": 256, "icon.png": 512}.items():
        scaled(m, size).save(ICONS / name, optimize=True)
    write_ico(m, ICONS / "icon.ico", [16, 24, 32, 48, 64, 128, 256])
    write_icns(m, ICONS / "icon.icns")
    scaled(m, 256).save(ASSETS / "app-icon.png", optimize=True)
    scaled(m, 512).save(DOCS / "icon.png", optimize=True)

    W, H, S = 164, 314, 4
    bg = soft_bg(W * S, H * S, (236, 245, 253), (206, 228, 248),
                 [(W * S * 0.15, H * S * 0.08, W * S * 0.9, (255, 255, 255), 0.75),
                  (W * S * 0.95, H * S * 0.95, W * S * 1.0, (150, 200, 245), 0.55)])
    icon = scaled(m, 104 * S)
    img = paste_icon(bg, icon, ((W * S - icon.size[0]) // 2, 58 * S))
    d = ImageDraw.Draw(img, "RGBA")
    for (bw, y) in ((84, 214), (56, 232)):
        x0 = (W - bw) / 2 * S
        d.rounded_rectangle([x0, y * S, x0 + bw * S, (y + 7) * S], radius=4 * S, fill=(255, 255, 255, 170), outline=(255, 255, 255, 230), width=S // 2)
    img.resize((W, H), Image.LANCZOS).save(PW / "nsis-welcome.bmp")

    W, H = 150, 57
    bg = soft_bg(W * S, H * S, (250, 252, 255), (236, 244, 252),
                 [(W * S * 0.85, H * S * 0.5, W * S * 0.45, (206, 230, 250), 0.6)])
    icon = scaled(m, 46 * S)
    img = paste_icon(bg, icon, (W * S - icon.size[0] - 8 * S, (H * S - icon.size[1]) // 2))
    img.resize((W, H), Image.LANCZOS).save(PW / "nsis-header.bmp")
    print("done")

if __name__ == "__main__":
    main()
