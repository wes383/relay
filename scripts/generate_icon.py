#!/usr/bin/env python3
"""Generate Relay desktop app icons with only the Python standard library.

Outputs:
  assets/icon.ico     Multi-size Windows icon (PNG-compressed 16/32/48/64/128/256 entries)
  assets/icon_64.rgba Raw 64x64 RGBA pixels used for the runtime window icon

The mark is a rounded square in light-mode brand primary (#18181b) holding two
right-pointing chevrons (">>"): the leading chevron is white and the trailing
one is a lighter neutral gray (#a1a1aa). Signed-distance fields plus 4x4
supersampling give clean edges at every icon size.
"""

from __future__ import annotations

import math
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
BG = (0x18, 0x18, 0x1B)
PRIMARY = (0xFF, 0xFF, 0xFF)
SECONDARY = (0xA1, 0xA1, 0xAA)
RADIUS_RATIO = 0.22
# Chevron polylines in inner-square [0, 1] coordinates. The pair is centered
# horizontally and vertically; both share the same size and stroke weight.
CHEVRONS = (
    ((0.2125, 0.255), (0.4475, 0.500), (0.2125, 0.745)),
    ((0.5525, 0.255), (0.7875, 0.500), (0.5525, 0.745)),
)
CHEVRON_HALF_WIDTH = 0.062
SS = 4  # supersampling factor per axis


def clamp01(value: float) -> float:
    return max(0.0, min(1.0, value))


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
    t = clamp01((wx * vx + wy * vy) / length_sq) if length_sq else 0.0
    return math.hypot(wx - t * vx, wy - t * vy)


def chevron_distance(px: float, py: float, points: tuple[tuple[float, float], ...]) -> float:
    return min(
        segment_distance(px, py, *points[i], *points[i + 1])
        for i in range(len(points) - 1)
    )


def render_rgba(size: int) -> bytes:
    out = bytearray(size * size * 4)
    half = 0.5 - 0.04  # small transparent margin so taskbar rounding never clips
    box_radius = RADIUS_RATIO / (2.0 * half)
    scale = size * 2.0 * half
    samples = SS * SS
    for y in range(size):
        for x in range(size):
            premul_r = 0.0
            premul_g = 0.0
            premul_b = 0.0
            alpha_acc = 0.0
            for sy in range(SS):
                py = (y + (sy + 0.5) / SS) / size
                for sx in range(SS):
                    px = (x + (sx + 0.5) / SS) / size
                    # Map into the padded inner square centered at 0.5.
                    u = 0.5 + (px - 0.5) / (2.0 * half)
                    v = 0.5 + (py - 0.5) / (2.0 * half)
                    box_cov = clamp01(0.5 - rounded_box_sdf(u, v, 0.5, box_radius) * scale)
                    first_cov = clamp01(
                        0.5
                        + (CHEVRON_HALF_WIDTH - chevron_distance(u, v, CHEVRONS[0]))
                        * scale
                    )
                    second_cov = clamp01(
                        0.5
                        + (CHEVRON_HALF_WIDTH - chevron_distance(u, v, CHEVRONS[1]))
                        * scale
                    )
                    first_alpha = first_cov * box_cov
                    second_alpha = second_cov * box_cov
                    # Composite premultiplied color: tile, first chevron, second chevron.
                    r = BG[0] * (box_cov - first_alpha) + PRIMARY[0] * first_alpha
                    g = BG[1] * (box_cov - first_alpha) + PRIMARY[1] * first_alpha
                    b = BG[2] * (box_cov - first_alpha) + PRIMARY[2] * first_alpha
                    r = r * (1.0 - second_alpha) + SECONDARY[0] * second_alpha
                    g = g * (1.0 - second_alpha) + SECONDARY[1] * second_alpha
                    b = b * (1.0 - second_alpha) + SECONDARY[2] * second_alpha
                    premul_r += r
                    premul_g += g
                    premul_b += b
                    alpha_acc += box_cov
            alpha = alpha_acc / samples
            if alpha_acc > 1e-9:
                r = round(premul_r / alpha_acc)
                g = round(premul_g / alpha_acc)
                b = round(premul_b / alpha_acc)
            else:
                r = g = b = 0
            idx = (y * size + x) * 4
            out[idx : idx + 4] = bytes((r, g, b, round(alpha * 255)))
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