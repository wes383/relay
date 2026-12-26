"""Unit tests for scripts/generate_icon.py."""

from __future__ import annotations

from pathlib import Path
import struct
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import generate_icon  # noqa: E402


class GenerateIconTests(unittest.TestCase):
    def test_render_rgba_has_rounded_tile_and_two_tone_chevrons(self) -> None:
        size = 16
        rgba = generate_icon.render_rgba(size)
        self.assertEqual(len(rgba), size * size * 4)
        pixels = [rgba[i : i + 4] for i in range(0, len(rgba), 4)]
        self.assertEqual(pixels[0][3], 0, "corner stays transparent")
        self.assertEqual(pixels[(size // 2) * size + size // 2][3], 255)
        opaque = [p for p in pixels if p[3] == 255]
        self.assertTrue(any(min(p[:3]) >= 245 for p in opaque), "white leading chevron")
        self.assertTrue(
            any(120 <= max(p[:3]) <= 200 for p in opaque),
            "lighter gray trailing chevron",
        )
        self.assertLess(generate_icon.SECONDARY[0], generate_icon.PRIMARY[0])

    def test_encode_ico_contains_all_requested_sizes(self) -> None:
        sizes = [16, 32, 48, 64]
        pngs = [(s, generate_icon.encode_png(generate_icon.render_rgba(s), s)) for s in sizes]
        ico = generate_icon.encode_ico(pngs)
        self.assertEqual(struct.unpack_from("<HHH", ico, 0), (0, 1, len(sizes)))
        for index, (size, png) in enumerate(pngs):
            dim, _, _, _, planes, bpp, length, offset = struct.unpack_from(
                "<BBBBHHII", ico, 6 + 16 * index
            )
            self.assertEqual(dim, size)
            self.assertEqual((planes, bpp), (1, 32))
            self.assertEqual(ico[offset : offset + length], png)


if __name__ == "__main__":
    unittest.main()