"""Pure-stdlib PNG decoder and visual regression comparison.

Decodes 8-bit non-interlaced PNG (grayscale, RGB, gray+alpha, RGBA, optional tRNS,
filters 0-4, multi-IDAT, CRC verification) and compares screenshot directories.

Usage (from desktop/):
    python scripts/compare_screenshots.py \
        --baseline docs/baseline/iced \
        --actual target/screenshots \
        --out target/screenshot-diff

By default this is report-only for cross-renderer comparisons (Web vs Iced);
pass --max-changed-ratio 0.02 to fail (exit 1) when any pair exceeds the ratio.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import struct
import sys
import zlib

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
CHANNELS = {0: 1, 2: 3, 4: 2, 6: 4}


@dataclass
class RgbaImage:
    width: int
    height: int
    rgba: bytes

    def __post_init__(self) -> None:
        if len(self.rgba) != self.width * self.height * 4:
            raise ValueError(f"RGBA buffer size {len(self.rgba)} != {self.width}x{self.height}x4")


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def _chunk(ctype: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(ctype + payload) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + ctype + payload + struct.pack(">I", crc)


def decode_png(data: bytes, verify_crc: bool = True) -> RgbaImage:
    if not data.startswith(PNG_SIGNATURE):
        raise ValueError("not a PNG file (bad signature)")

    pos = len(PNG_SIGNATURE)
    header: tuple[int, int, int, int, int, int, int] | None = None
    idat = bytearray()
    trns: bytes | None = None

    while pos + 12 <= len(data):
        length = struct.unpack_from(">I", data, pos)[0]
        ctype = data[pos + 4 : pos + 8]
        end = pos + 8 + length
        if end + 4 > len(data):
            raise ValueError(f"truncated PNG chunk {ctype!r}")
        payload = data[pos + 8 : end]
        crc_stored = struct.unpack_from(">I", data, end)[0]
        crc_calc = zlib.crc32(ctype + payload) & 0xFFFFFFFF
        if verify_crc and crc_stored != crc_calc:
            raise ValueError(f"CRC mismatch in chunk {ctype.decode('ascii', 'replace')}")
        pos = end + 4

        if ctype == b"IHDR":
            header = struct.unpack(">IIBBBBB", payload)
        elif ctype == b"IDAT":
            idat.extend(payload)
        elif ctype == b"tRNS":
            trns = payload
        elif ctype == b"IEND":
            break

    if header is None:
        raise ValueError("missing IHDR")
    width, height, depth, color_type, comp, filt, interlace = header
    if width <= 0 or height <= 0:
        raise ValueError(f"invalid PNG dimensions {width}x{height}")
    if depth != 8 or comp != 0 or filt != 0 or interlace != 0:
        raise ValueError(
            f"unsupported PNG format: bit_depth={depth}, interlace={interlace} "
            "(only 8-bit non-interlaced supported)"
        )
    if color_type not in CHANNELS:
        raise ValueError(f"unsupported PNG color type {color_type}")

    bpp = CHANNELS[color_type]
    stride = width * bpp
    raw = zlib.decompress(bytes(idat))
    expected_len = height * (stride + 1)
    if len(raw) != expected_len:
        raise ValueError(f"inflated PNG data has {len(raw)} bytes, expected {expected_len}")

    prev = bytearray(stride)
    cur = bytearray(stride)
    out = bytearray(height * stride)

    for y in range(height):
        base = y * (stride + 1)
        ft = raw[base]
        row_start = base + 1
        cur[:] = raw[row_start : row_start + stride]

        if ft == 1:  # Sub
            for i in range(bpp, stride):
                cur[i] = (cur[i] + cur[i - bpp]) & 0xFF
        elif ft == 2:  # Up
            for i in range(stride):
                cur[i] = (cur[i] + prev[i]) & 0xFF
        elif ft == 3:  # Average
            for i in range(bpp):
                cur[i] = (cur[i] + (prev[i] >> 1)) & 0xFF
            for i in range(bpp, stride):
                cur[i] = (cur[i] + ((cur[i - bpp] + prev[i]) >> 1)) & 0xFF
        elif ft == 4:  # Paeth
            for i in range(bpp):
                cur[i] = (cur[i] + prev[i]) & 0xFF
            for i in range(bpp, stride):
                cur[i] = (cur[i] + _paeth(cur[i - bpp], prev[i], prev[i - bpp])) & 0xFF
        elif ft != 0:
            raise ValueError(f"invalid PNG filter type {ft} on row {y}")

        out[y * stride : (y + 1) * stride] = cur
        prev, cur = cur, prev

    if color_type == 6:
        rgba = bytes(out)
    elif color_type == 2:
        rgba_buf = bytearray(width * height * 4)
        for p in range(width * height):
            src = p * 3
            dst = p * 4
            rgba_buf[dst : dst + 3] = out[src : src + 3]
            rgba_buf[dst + 3] = 255
        rgba = bytes(rgba_buf)
        if trns and len(trns) >= 6:
            tr, tg, tb = struct.unpack(">HHH", trns[:6])
            tr_key, tg_key, tb_key = tr & 0xFF, tg & 0xFF, tb & 0xFF
            rgba_buf = bytearray(rgba)
            for p in range(width * height):
                d = p * 4
                if rgba_buf[d] == tr_key and rgba_buf[d + 1] == tg_key and rgba_buf[d + 2] == tb_key:
                    rgba_buf[d + 3] = 0
            rgba = bytes(rgba_buf)
    else:  # grayscale (0) or gray+alpha (4)
        rgba_buf = bytearray(width * height * 4)
        tr_key = (struct.unpack(">H", trns[:2])[0] & 0xFF) if (trns and color_type == 0 and len(trns) >= 2) else -1
        for p in range(width * height):
            s = p * bpp
            d = p * 4
            gray = out[s]
            rgba_buf[d] = rgba_buf[d + 1] = rgba_buf[d + 2] = gray
            if color_type == 4:
                rgba_buf[d + 3] = out[s + 1]
            else:
                rgba_buf[d + 3] = 0 if gray == tr_key else 255
        rgba = bytes(rgba_buf)

    return RgbaImage(width, height, rgba)


def encode_png(image: RgbaImage) -> bytes:
    stride = image.width * 4
    raw = bytearray(image.height * (stride + 1))
    for y in range(image.height):
        base = y * (stride + 1)
        raw[base] = 0
        raw[base + 1 : base + 1 + stride] = image.rgba[y * stride : (y + 1) * stride]
    ihdr = struct.pack(">IIBBBBB", image.width, image.height, 8, 6, 0, 0, 0)
    return PNG_SIGNATURE + _chunk(b"IHDR", ihdr) + _chunk(b"IDAT", zlib.compress(bytes(raw), 6)) + _chunk(b"IEND", b"")


def load_png(path: Path) -> RgbaImage:
    return decode_png(path.read_bytes())


def downsample_nearest(image: RgbaImage, target_w: int, target_h: int) -> RgbaImage:
    if image.width == target_w and image.height == target_h:
        return image
    if target_w <= 0 or target_h <= 0:
        raise ValueError(f"invalid target dimensions {target_w}x{target_h}")
    xs = [(x * image.width) // target_w for x in range(target_w)]
    src = image.rgba
    out = bytearray(target_w * target_h * 4)
    row_w = image.width * 4
    for y in range(target_h):
        sy = (y * image.height) // target_h
        row_off = sy * row_w
        dst_off = y * target_w * 4
        for x, sx in enumerate(xs):
            s = row_off + sx * 4
            d = dst_off + x * 4
            out[d : d + 4] = src[s : s + 4]
    return RgbaImage(target_w, target_h, bytes(out))


def normalize_to_reference(
    actual: RgbaImage,
    ref_w: int,
    ref_h: int,
    scale_factor: float | None = None,
) -> RgbaImage:
    if actual.width == ref_w and actual.height == ref_h:
        return actual
    logical_w = round(actual.width / scale_factor) if scale_factor and scale_factor > 0 else actual.width
    logical_h = round(actual.height / scale_factor) if scale_factor and scale_factor > 0 else actual.height
    if logical_w == ref_w and logical_h == ref_h:
        # Take evenly spaced samples in logical pixel coordinates.
        return downsample_nearest(actual, ref_w, ref_h)
    raise ValueError(
        f"size mismatch after scale normalization: actual {actual.width}x{actual.height} "
        f"(scale {scale_factor}), reference {ref_w}x{ref_h}"
    )


def compare_images(a: RgbaImage, b: RgbaImage, threshold: int = 16) -> tuple[dict, bytes | None]:
    if (a.width, a.height) != (b.width, b.height):
        raise ValueError(f"cannot compare different sizes {a.width}x{a.height} vs {b.width}x{b.height}")
    pixel_count = a.width * a.height
    if a.rgba == b.rgba:
        return {"width": a.width, "height": a.height, "mae": 0.0, "changed_ratio": 0.0, "threshold": threshold}, None

    ar, br = a.rgba, b.rgba
    sum_abs = 0
    changed = 0
    heat = bytearray(pixel_count * 4)
    for p in range(pixel_count):
        i = p * 4
        dr = abs(ar[i] - br[i])
        dg = abs(ar[i + 1] - br[i + 1])
        db = abs(ar[i + 2] - br[i + 2])
        sum_abs += dr + dg + db
        mx = dr if dr > dg else dg
        if db > mx:
            mx = db
        if mx > threshold:
            changed += 1
            g = mx * 2 if mx < 128 else 255
            heat[i] = 255
            heat[i + 1] = g
            heat[i + 2] = 0
        else:
            luma = (ar[i] * 77 + ar[i + 1] * 150 + ar[i + 2] * 29) >> 8
            dim = (luma // 3) + 40
            heat[i] = heat[i + 1] = heat[i + 2] = dim
        heat[i + 3] = 255

    mae = sum_abs / (3 * pixel_count)
    changed_ratio = changed / pixel_count
    return (
        {
            "width": a.width,
            "height": a.height,
            "mae": round(mae, 4),
            "changed_ratio": round(changed_ratio, 6),
            "threshold": threshold,
        },
        bytes(heat),
    )


def _load_manifest_scales(actual_dir: Path) -> dict[str, float]:
    manifest = actual_dir / "manifest.json"
    if not manifest.exists():
        return {}
    data = json.loads(manifest.read_text(encoding="utf-8"))
    scales: dict[str, float] = {}
    for item in data.get("captures", []):
        if "file" in item and "scale_factor" in item:
            scales[item["file"]] = float(item["scale_factor"])
    return scales


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, required=True, help="Directory of reference PNGs")
    parser.add_argument("--actual", type=Path, required=True, help="Directory of candidate PNGs")
    parser.add_argument("--out", type=Path, default=None, help="Optional directory for diff heatmaps + report.json")
    parser.add_argument("--only", default="", help="Comma-separated filenames to compare (default: all baseline *.png)")
    parser.add_argument("--threshold", type=int, default=16, help="Per-pixel max-channel diff threshold (0-255)")
    parser.add_argument(
        "--max-changed-ratio",
        type=float,
        default=None,
        help="Fail with exit 1 if any pair exceeds this changed_pixel ratio (default: report-only)",
    )
    args = parser.parse_args(argv)

    baseline_dir = args.baseline.resolve()
    actual_dir = args.actual.resolve()
    if not baseline_dir.is_dir() or not actual_dir.is_dir():
        print("[compare] baseline or actual directory missing", file=sys.stderr)
        return 2

    if args.only:
        names = [name.strip() for name in args.only.split(",") if name.strip()]
    else:
        names = sorted(path.name for path in baseline_dir.glob("*.png") if path.name.startswith("preview-"))
        if not names:
            names = sorted(path.name for path in baseline_dir.glob("*.png"))

    scales = _load_manifest_scales(actual_dir)
    results: dict[str, dict] = {}
    failed = False
    out_dir = args.out.resolve() if args.out else None
    if out_dir:
        out_dir.mkdir(parents=True, exist_ok=True)

    print(f"{'file':28s} {'size':12s} {'MAE':>8s} {'changed%':>9s}  status")
    print("-" * 76)

    for name in names:
        ref_path = baseline_dir / name
        act_path = actual_dir / name
        if not ref_path.exists() or not act_path.exists():
            results[name] = {"error": "missing reference or actual PNG"}
            failed = True
            print(f"{name:28s} {'-':12s} {'-':>8s} {'-':>9s}  MISSING")
            continue
        try:
            ref_bytes = ref_path.read_bytes()
            act_bytes = act_path.read_bytes()
            ref = decode_png(ref_bytes)
            if ref_bytes == act_bytes:
                metrics = {"width": ref.width, "height": ref.height, "mae": 0.0, "changed_ratio": 0.0}
            else:
                act_raw = decode_png(act_bytes)
                resized = (act_raw.width, act_raw.height) != (ref.width, ref.height)
                act = normalize_to_reference(act_raw, ref.width, ref.height, scales.get(name))
                metrics, heat = compare_images(ref, act, threshold=max(0, min(255, args.threshold)))
                metrics["resized_to_reference"] = resized
                if heat is not None and out_dir:
                    (out_dir / f"diff_{name}").write_bytes(encode_png(RgbaImage(ref.width, ref.height, heat)))
            results[name] = metrics
            over = args.max_changed_ratio is not None and metrics["changed_ratio"] > args.max_changed_ratio
            if over:
                failed = True
            size_str = f"{metrics['width']}x{metrics['height']}"
            status = "FAIL" if over else "diff" if metrics["changed_ratio"] > 0 else "identical"
            print(f"{name:28s} {size_str:12s} {metrics['mae']:8.3f} {metrics['changed_ratio'] * 100:8.2f}%  {status}")
        except ValueError as exc:
            results[name] = {"error": str(exc)}
            failed = True
            print(f"{name:28s} ERROR: {exc}")

    report = {
        "baseline_dir": str(baseline_dir),
        "actual_dir": str(actual_dir),
        "max_changed_ratio_gate": args.max_changed_ratio,
        "pairs": results,
    }
    if out_dir:
        (out_dir / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
