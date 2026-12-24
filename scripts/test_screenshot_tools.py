"""Unit tests for scripts/compare_screenshots.py and capture_screenshots.py."""

from __future__ import annotations

from pathlib import Path
import struct
import sys
import tempfile
import unittest
import zlib

SCRIPTS_DIR = Path(__file__).resolve().parent
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

from compare_screenshots import (  # noqa: E402
    PNG_SIGNATURE,
    RgbaImage,
    _chunk,
    compare_images,
    decode_png,
    downsample_nearest,
    encode_png,
    main as compare_main,
    normalize_to_reference,
)
import capture_screenshots  # noqa: E402

DESKTOP_ROOT = SCRIPTS_DIR.parent


def make_filtered_png(width: int, height: int, rgba: bytes, filter_type: int) -> bytes:
    stride = width * 4
    raw = bytearray()
    prev = bytearray(stride)
    for y in range(height):
        row = bytearray(rgba[y * stride : (y + 1) * stride])
        raw.append(filter_type)
        for i in range(stride):
            a = row[i - 4] if i >= 4 else 0
            b = prev[i]
            c = prev[i - 4] if i >= 4 else 0
            if filter_type == 0:
                val = row[i]
            elif filter_type == 1:
                val = (row[i] - a) & 0xFF
            elif filter_type == 2:
                val = (row[i] - b) & 0xFF
            elif filter_type == 3:
                val = (row[i] - ((a + b) >> 1)) & 0xFF
            else:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                val = (row[i] - pred) & 0xFF
            raw.append(val)
        prev = row
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    compressed = zlib.compress(bytes(raw))
    # Split into two IDAT chunks to verify multi-IDAT concatenation.
    mid = len(compressed) // 2
    chunks = [_chunk(b"IHDR", ihdr), _chunk(b"IDAT", compressed[:mid]), _chunk(b"IDAT", compressed[mid:]), _chunk(b"IEND", b"")]
    return PNG_SIGNATURE + b"".join(chunks)


class PngCodecTests(unittest.TestCase):
    def setUp(self) -> None:
        # Build deterministic 7x5 gradient with varying channels.
        buf = bytearray()
        for y in range(5):
            for x in range(7):
                buf.extend([(x * 31 + y * 7) % 256, (x * 17 + y * 41) % 256, (x * 53 + y * 3) % 256, (x * 29 + y * 11) % 256])
        self.rgba = bytes(buf)

    def test_roundtrip_encode_decode(self) -> None:
        original = RgbaImage(7, 5, self.rgba)
        encoded = encode_png(original)
        decoded = decode_png(encoded)
        self.assertEqual((decoded.width, decoded.height), (7, 5))
        self.assertEqual(decoded.rgba, self.rgba)

    def test_all_five_filters_decode(self) -> None:
        for ft in range(5):
            png = make_filtered_png(7, 5, self.rgba, ft)
            decoded = decode_png(png)
            self.assertEqual(decoded.rgba, self.rgba, f"filter {ft} mismatch")

    def test_crc_mismatch_rejected(self) -> None:
        encoded = bytearray(encode_png(RgbaImage(7, 5, self.rgba)))
        # Flip one byte inside IDAT payload (first chunk is IHDR of length 25 bytes total).
        encoded[33 + 8 + 3] ^= 0xFF
        with self.assertRaises(ValueError):
            decode_png(bytes(encoded))

    def test_real_baseline_png_decodes(self) -> None:
        baseline = DESKTOP_ROOT / "docs" / "baseline" / "preview-mobile.png"
        if not baseline.exists():
            self.skipTest("baseline PNG missing")
        img = decode_png(baseline.read_bytes())
        self.assertEqual((img.width, img.height), (430, 932))
        self.assertEqual(len(img.rgba), 430 * 932 * 4)

    def test_unsupported_format_rejected(self) -> None:
        ihdr = struct.pack(">IIBBBBB", 4, 4, 16, 6, 0, 0, 0)
        fake = PNG_SIGNATURE + _chunk(b"IHDR", ihdr) + _chunk(b"IEND", b"")
        with self.assertRaises(ValueError):
            decode_png(fake)


class DiffMetricsTests(unittest.TestCase):
    def test_identical_images_zero_diff(self) -> None:
        img = RgbaImage(4, 3, bytes([10, 20, 30, 255] * 12))
        metrics, heat = compare_images(img, img)
        self.assertEqual(metrics["mae"], 0.0)
        self.assertEqual(metrics["changed_ratio"], 0.0)
        self.assertIsNone(heat)

    def test_threshold_and_mae(self) -> None:
        a = RgbaImage(2, 1, bytes([0, 0, 0, 255, 0, 0, 0, 255]))
        b = RgbaImage(2, 1, bytes([10, 10, 10, 255, 0, 0, 0, 255]))
        metrics, heat = compare_images(a, b, threshold=16)
        self.assertEqual(metrics["changed_ratio"], 0.0)
        # One pixel with 30 total abs channel diff over 6 RGB channels -> MAE 5.0.
        self.assertAlmostEqual(metrics["mae"], 5.0, places=3)
        self.assertIsNotNone(heat)

        metrics2, _ = compare_images(a, b, threshold=5)
        self.assertEqual(metrics2["changed_ratio"], 0.5)
        self.assertEqual(len(heat), 8)  # 2x1 RGBA heatmap pixels

    def test_nearest_downsample_and_scale_normalization(self) -> None:
        # 4x2 physical image at scale 2.0 -> 2x1 logical pixels; xs = [0, 2] picks columns 0 and 2.
        row = bytes([10, 0, 0, 255, 11, 0, 0, 255, 20, 0, 0, 255, 21, 0, 0, 255])
        img = RgbaImage(4, 2, row + row)
        small = downsample_nearest(img, 2, 1)
        self.assertEqual((small.width, small.height), (2, 1))
        self.assertEqual(small.rgba, bytes([10, 0, 0, 255, 20, 0, 0, 255]))

        normalized = normalize_to_reference(img, 2, 1, scale_factor=2.0)
        self.assertEqual(normalized.rgba, small.rgba)
        with self.assertRaises(ValueError):
            normalize_to_reference(img, 3, 3, scale_factor=2.0)

    def test_compare_main_gate_exit_codes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base_dir, act_dir, out_dir = root / "base", root / "act", root / "out"
            base_dir.mkdir()
            act_dir.mkdir()
            ref = RgbaImage(2, 2, bytes([0, 0, 0, 255] * 4))
            diff = RgbaImage(2, 2, bytes([255, 255, 255, 255] * 4))
            (base_dir / "preview-test.png").write_bytes(encode_png(ref))
            (act_dir / "preview-test.png").write_bytes(encode_png(diff))

            self.assertEqual(compare_main(["--baseline", str(base_dir), "--actual", str(act_dir)]), 0)
            code = compare_main([
                "--baseline", str(base_dir),
                "--actual", str(act_dir),
                "--out", str(out_dir),
                "--max-changed-ratio", "0.1",
            ])
            self.assertEqual(code, 1)
            self.assertTrue((out_dir / "diff_preview-test.png").exists())
            self.assertTrue((out_dir / "report.json").exists())

    def test_capture_helper_exe_resolution(self) -> None:
        exe = capture_screenshots.find_exe(release=False)
        self.assertIn("target", str(exe))


if __name__ == "__main__":
    unittest.main()
