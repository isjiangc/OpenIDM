#!/usr/bin/env python3
"""Generate the full OpenIDM icon set from a single vector-like drawing.

Design: a blue gradient rounded square with a white download arrow landing on a
U-shaped tray. Rendered at 4x supersampling, so 32px taskbar icons stay crisp.

Usage: python3 scripts/generate-icons.py
Requires: Pillow
"""
from pathlib import Path
from PIL import Image, ImageDraw
import struct

OUT = Path(__file__).resolve().parent.parent / "src-tauri" / "icons"
S = 1024  # working canvas (4x of 256)


def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def gradient(size, top, bottom):
    """Diagonal-ish vertical gradient."""
    im = Image.new("RGB", (size, size))
    d = ImageDraw.Draw(im)
    for y in range(size):
        d.line([(0, y), (size, y)], fill=lerp(top, bottom, y / (size - 1)))
    return im


def render():
    top = (0x3E, 0x9B, 0xFF)
    bottom = (0x0B, 0x47, 0xC4)
    im = gradient(S, top, bottom).convert("RGBA")

    # rounded-square mask with a subtle inner highlight along the top edge
    mask = Image.new("L", (S, S), 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle([0, 0, S - 1, S - 1], radius=int(S * 0.225), fill=255)
    im.putalpha(mask)

    hi = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    hd = ImageDraw.Draw(hi)
    fade = int(S * 0.7)
    for y in range(fade):
        hd.line([(0, y), (S, y)], fill=(255, 255, 255, round(30 * (1 - y / fade))))
    hi.putalpha(Image.composite(hi.getchannel("A"), Image.new("L", (S, S), 0), mask))
    im = Image.alpha_composite(im, hi)

    fg = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(fg)
    white = (255, 255, 255, 255)

    # arrow shaft (rounded cap) + triangular head as one clean silhouette
    shaft_w = int(S * 0.155)
    cx = S // 2
    shaft_top = int(S * 0.215)
    head_top = int(S * 0.505)
    head_bottom = int(S * 0.655)
    head_half = int(S * 0.245)
    d.rounded_rectangle(
        [cx - shaft_w // 2, shaft_top, cx + shaft_w // 2, head_top + shaft_w // 2],
        radius=shaft_w // 2,
        fill=white,
    )
    d.polygon(
        [
            (cx - head_half, head_top),
            (cx + head_half, head_top),
            (cx, head_bottom),
        ],
        fill=white,
    )

    # U-shaped tray: left/right arms and base, drawn as one rounded outline
    tray_left = int(S * 0.265)
    tray_right = int(S * 0.735)
    tray_top = int(S * 0.700)
    tray_bottom = int(S * 0.820)
    arm = int(S * 0.075)
    d.rounded_rectangle(
        [tray_left, tray_top, tray_right, tray_bottom],
        radius=arm // 2,
        fill=white,
    )
    # punch out the middle to turn the bar into a U
    punch = ImageDraw.Draw(fg)
    punch.rectangle(
        [tray_left + arm, tray_top, tray_right - arm, tray_top + int(S * 0.075)],
        fill=(0, 0, 0, 0),
    )

    return Image.alpha_composite(im, fg)


def icon_png(size):
    return MASTER.resize((size, size), Image.LANCZOS)


def write_ico(pngs, path):
    sizes = [16, 24, 32, 48, 64, 128, 256]
    data = b""
    entries = b""
    offset = 6 + 16 * len(sizes)
    for size in sizes:
        blob = pngs[size]
        entries += struct.pack(
            "<BBBBHHII",
            0 if size >= 256 else size,
            0 if size >= 256 else size,
            0,
            0,
            1,
            32,
            len(blob),
            offset,
        )
        data += blob
        offset += len(blob)
    path.write_bytes(struct.pack("<HHH", 0, 1, len(sizes)) + entries + data)


def write_icns(pngs, path):
    # PNG-backed icon types used by modern macOS
    types = [
        (b"ic11", 32),
        (b"ic12", 64),
        (b"ic07", 128),
        (b"ic13", 256),
        (b"ic08", 256),
        (b"ic14", 512),
        (b"ic09", 512),
        (b"ic10", 1024),
    ]
    body = b"".join(t + struct.pack(">I", len(pngs[s]) + 8) + pngs[s] for t, s in types)
    path.write_bytes(b"icns" + struct.pack(">I", len(body) + 8) + body)


def png_bytes(size):
    from io import BytesIO

    buf = BytesIO()
    icon_png(size).save(buf, format="PNG", optimize=True)
    return buf.getvalue()


if __name__ == "__main__":
    MASTER = render()
    OUT.mkdir(parents=True, exist_ok=True)
    sizes = [16, 24, 30, 32, 44, 48, 50, 64, 71, 89, 107, 128, 142, 150, 256, 284, 310, 512, 1024]
    pngs = {s: png_bytes(s) for s in sizes}
    named = {
        "icon.png": 512,
        "32x32.png": 32,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "Square30x30Logo.png": 30,
        "Square44x44Logo.png": 44,
        "Square71x71Logo.png": 71,
        "Square89x89Logo.png": 89,
        "Square107x107Logo.png": 107,
        "Square142x142Logo.png": 142,
        "Square150x150Logo.png": 150,
        "Square284x284Logo.png": 284,
        "Square310x310Logo.png": 310,
        "StoreLogo.png": 50,
    }
    for name, size in named.items():
        (OUT / name).write_bytes(pngs[size])
    write_ico(pngs, OUT / "icon.ico")
    write_icns(pngs, OUT / "icon.icns")
    print(f"generated {len(named) + 2} icons in {OUT}")
