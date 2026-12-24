#!/usr/bin/env python3
"""Generate Relay desktop app icons with only the Python standard library.

Outputs:
  assets/icon.ico     Multi-size Windows icon (PNG-compressed 16/32/48/64/128/256 entries)
  assets/icon_64.rgba Raw 64x64 RGBA pixels used for the runtime window icon

The mark is a rounded square in light-mode brand primary (#18181b) with a white
check stroke. Signed-distance fields plus 4x4 supersampling give clean edges.
"""

from __future__ import annotations

import math
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
BG = (0x18, 0x18, 0x1B)
FG = (0xFF, 0xFF, 0xFF)
RADIUS_RATIO = 0.22
# Polyline in normalized [0, 1] coordinates.
CHECK_POINTS = [(0.27, 0.515), (0.43, 0.675), (0.74, 0.345)]
CHECK_HALF_WIDTH = 0.056
SS = 4  # supersampling factor per axis


def rounded_box_sdf(x: float, y: float, half: float, radius: float) -> float:
    qx = abs(x - 0.5) - (half - radius)
    qy = abs(y - 0.5) - (half - radius)
    outside = math.hypot(max(qx, 0.0), max(qy, 0.0))
    inside = min(max(qx, qy), 0.0)
    return outside + inside - radius


def segment_distance(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    vx, vy = bx - ax, by - ay
    wx, wy = px - ax, py - ay
    length_sq = vx * vx + vy * vy
    t = max(0.0, min(1.0, (wx * vx + wy * vy) / length_sq)) if length_sq else 0.0
    return math.hypot(wx - t * vx, wy - t * vy)


def render_rgba(size: int) -> bytes:
    out = bytearray(size * size * 4)
    half = 0.5 - 0.04  # small transparent margin so taskbar rounding never clips
    radius = RADIUS_RATIO
    for y in range(size):
        for x in range(size):
            bg_acc = 0.0
            fg_acc = 0.0
            for sy in range(SS):
                py = (y + (sy + 0.5) / SS) / size
                for sx in range(SS):
                    px = (x + (sx + 0.5) / SS) / size
                    # Map into inner square [-half, half] centered at 0.5.
                    u = 0.5 + (px - 0.5) / (2.0 * half)
                    v = 0.5 + (py - 0.5) / (2.0 * half)
                    d_box = rounded_box_sdf(u, v, 0.5, radius / (2.0 * half))
                    box_cov = max(0.0, min(1.0, 0.5 - d_box * size * 2.0 * half))
                    bg_acc += box_cov
                    # Check stroke coordinates also scaled into inner square space.
                    pts = [
                        (0.5 + (ax - 0.5) / (2.0 * half), 0.5 + (ay - 0.5) / (2.0 * half))
                        for ax, ay in CHECK_POINTS
                    ]
                    d_line = min(
                        segment_distance(u, v, *pts[i], *pts[i + 1])
                        for i in range(len(pts) - 1)
                    )
                    hw = CHECK_HALF_WIDTH / (2.0 * half)
                    line_cov = max(0.0, min(1.0, (hw - d_line) * size * 2.0 * half))
                    fg_acc += line_cov * box_cov
            n = SS * SS
            alpha = bg_acc / n
            fg = (fg_acc / n) / alpha if alpha > 1e-6 else 0.0
            a_byte = round(alpha * 255)
            r = round(BG[0] * (1.0 - fg) + FG[0] * fg)
            g = round(BG[1] * (1.0 - fg) + FG[1] * fg)
            b = round(BG[2] * (1.0 - fg) + FG[2] * fg)
            idx = (y * size + x) * 4
            out[idx : idx + 4] = bytes((r, g, b, a_byte))
    return bytes(out)


def png_chunk(tag: bytes, payload: bytes) -> bytes:
    return (
        struct.pack(">I", len(payload))
        + tag
        + payload
        + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)
    )


def encode_png(rgba: bytes, size: int) -> bytes:
    stride = size * 4
    raw = b"".join(b"\x00" + rgba[y * stride : (y + 1) * stride] for y in range(size))
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"IDAT", zlib.compress(raw, 9))
        + png_chunk(b"IEND", b"")
    )


def encode_ico(pngs: list[tuple[int, bytes]]) -> bytes:
    count = len(pngs)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + 16 * count
    entries = bytearray()
    blobs = bytearray()
    for size, png in pngs:
        dim = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png), offset)
        blobs += png
        offset += len(png)
    return header + bytes(entries) + bytes(blobs)


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    sizes = [16, 32, 48, 64, 128, 256]
    pngs = [(s, encode_png(render_rgba(s), s)) for s in sizes]
    (ASSETS / "icon.ico").write_bytes(encode_ico(pngs))
    (ASSETS / "icon_64.rgba").write_bytes(render_rgba(64))
    print(f"Wrote {ASSETS / 'icon.ico'} and {ASSETS / 'icon_64.rgba'}")


if __name__ == "__main__":
    main()
