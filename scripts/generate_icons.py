#!/usr/bin/env python3
"""Regenerate all Rudderset desktop, tray, documentation and NSIS branding.

Sources are the user-approved ribbon-R brand kit stored in docs/brand/.
Usage: python3 scripts/generate_icons.py
"""
from pathlib import Path
import shutil
import struct
import io

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
BRAND = ROOT / "docs" / "brand"
ICONS = ROOT / "src-tauri" / "icons"
ASSETS = ROOT / "apps" / "desktop" / "src" / "assets"
PUBLIC = ROOT / "apps" / "desktop" / "public"
DOCS = ROOT / "docs" / "images"
PW = ROOT / "portable-win"


def main():
    master = Image.open(BRAND / "Rudderset-App-Icon-1024.png").convert("RGBA")
    assert master.size == (1024, 1024)

    def scaled(size):
        return master.resize((size, size), Image.Resampling.LANCZOS)

    def save(path, size):
        path.parent.mkdir(parents=True, exist_ok=True)
        scaled(size).save(path, format="PNG", optimize=True)

    ico = (BRAND / "Rudderset.ico").read_bytes()
    reserved, kind, count = struct.unpack_from("<HHH", ico)
    assert (reserved, kind) == (0, 1)
    sizes = []
    for i in range(count):
        w, h, _, _, _, bits, length, offset = struct.unpack_from("<BBBBHHII", ico, 6 + 16 * i)
        size = w or 256
        frame = Image.open(io.BytesIO(ico[offset:offset + length])).convert("RGBA")
        assert frame.size == (size, h or 256) and bits == 32
        assert frame.tobytes() == scaled(size).tobytes(), f"ICO and master differ at {size}px"
        sizes.append(size)
    assert sizes == [16, 24, 32, 48, 64, 128, 256]
    shutil.copyfile(BRAND / "Rudderset.ico", ICONS / "icon.ico")

    for name, size in {
        "32x32.png": 32,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "icon.png": 256,
    }.items():
        save(ICONS / name, size)
    master.save(ICONS / "icon.icns", format="ICNS")

    save(ASSETS / "app-icon.png", 128)
    for size in [16, 24, 32, 36, 64, 128]:
        save(ASSETS / f"app-icon-{size}.png", size)
    save(DOCS / "icon.png", 512)

    PUBLIC.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(BRAND / "favicon.ico", PUBLIC / "favicon.ico")
    shutil.copyfile(BRAND / "favicon.svg", PUBLIC / "favicon.svg")

    # The tray uses the same ribbon-R silhouette, cropped to remain legible.
    mark = Image.open(BRAND / "Rudderset-Mark-Transparent-1200x900.png").convert("RGBA")
    alpha = mark.getchannel("A")
    alpha = alpha.crop(alpha.getbbox())
    width = 30
    height = round(alpha.height * width / alpha.width)
    alpha = alpha.resize((width, height), Image.Resampling.LANCZOS)
    canvas = Image.new("L", (32, 32), 0)
    canvas.paste(alpha, ((32 - width) // 2, (32 - height) // 2))
    # tray-dark.png is used on a light taskbar; tray-light.png on a dark one.
    for name, color in [("tray-dark.png", (32, 32, 32)), ("tray-light.png", (245, 245, 245))]:
        tray = Image.new("RGBA", (32, 32), color + (0,))
        tray.putalpha(canvas)
        tray.save(ASSETS / name, optimize=True)

    def panel(w, h):
        top = (250, 252, 255)
        bottom = (222, 238, 255)
        img = Image.new("RGB", (w, h))
        for y in range(h):
            t = y / max(1, h - 1)
            rgb = tuple(round(a + (b - a) * t) for a, b in zip(top, bottom))
            img.paste(rgb, (0, y, w, y + 1))
        return img.convert("RGBA")

    def paste_center(bg, fg, y, x=None):
        if x is None:
            x = (bg.width - fg.width) // 2
        bg.alpha_composite(fg, (x, y))

    wordmark = Image.open(BRAND / "Rudderset-Wordmark.png").convert("RGBA")
    wordmark = wordmark.crop(wordmark.getchannel("A").getbbox())

    def word(width):
        height = max(1, round(wordmark.height * width / wordmark.width))
        return wordmark.resize((width, height), Image.Resampling.LANCZOS)

    welcome = panel(164, 314)
    paste_center(welcome, scaled(108), 72)
    paste_center(welcome, word(104), 198)
    welcome.convert("RGB").save(PW / "nsis-welcome.bmp", format="BMP")

    # NSIS Modern UI headers are white by default.
    header = Image.new("RGBA", (150, 57), (255, 255, 255, 255))
    icon = scaled(42)
    text = word(92)
    gap = 6
    x = (header.width - icon.width - gap - text.width) // 2
    paste_center(header, icon, (57 - icon.height) // 2, x)
    paste_center(header, text, (57 - text.height) // 2, x + icon.width + gap)
    header.convert("RGB").save(PW / "nsis-header.bmp", format="BMP")


if __name__ == "__main__":
    main()
