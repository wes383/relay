"""Capture deterministic Iced screenshots via the built-in `--screenshot` harness.

Usage (from desktop/):
    python scripts/capture_screenshots.py --out docs/baseline/iced --release
    python scripts/capture_screenshots.py --out target/screenshots --scene desktop,board

Only Python's standard library is required. Never writes into docs/baseline/ root
(Web baselines) unless explicitly pointed there by the caller.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

DESKTOP_ROOT = Path(__file__).resolve().parents[1]


def find_exe(release: bool) -> Path:
    profile = "release" if release else "debug"
    exe = DESKTOP_ROOT / "target" / profile / "relay-desktop.exe"
    if not exe.exists():
        # Non-Windows fallback (harness itself is cross-platform).
        alt = DESKTOP_ROOT / "target" / profile / "relay-desktop"
        if alt.exists():
            return alt
    return exe


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True, help="Output directory for PNGs + manifest.json")
    parser.add_argument("--release", action="store_true", help="Use release binary (default: debug)")
    parser.add_argument("--build", action="store_true", help="Run cargo build before capturing")
    parser.add_argument("--scene", action="append", default=[], help="Scene id or comma-separated ids (repeatable)")
    parser.add_argument("--today", default=None, help="Pinned today date YYYY-MM-DD (default 2026-12-23)")
    parser.add_argument("--size", default=None, help="Override window size WxH")
    parser.add_argument("--locale", default=None, choices=["zh-CN", "en-US", "zh", "en"])
    parser.add_argument("--theme", default=None, choices=["light", "dark"])
    parser.add_argument("--timeout", type=float, default=180.0, help="Process timeout in seconds")
    parser.add_argument("--exe", type=Path, default=None, help="Explicit path to relay-desktop binary")
    args = parser.parse_args(argv)

    if args.build:
        cmd = ["cargo", "build"] + (["--release"] if args.release else [])
        print(f"[capture] running: {' '.join(cmd)}", flush=True)
        subprocess.run(cmd, cwd=DESKTOP_ROOT, check=True)

    exe = args.exe or find_exe(args.release)
    if not exe.exists():
        print(f"[capture] binary not found: {exe} (pass --build to compile it)", file=sys.stderr)
        return 2

    out_dir = args.out if args.out.is_absolute() else (DESKTOP_ROOT / args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    cmd = [str(exe), "--screenshot", str(out_dir)]
    for scene in args.scene:
        cmd += ["--scene", scene]
    if args.today:
        cmd += ["--today", args.today]
    if args.size:
        cmd += ["--size", args.size]
    if args.locale:
        cmd += ["--locale", args.locale]
    if args.theme:
        cmd += ["--theme", args.theme]

    print(f"[capture] running: {' '.join(cmd)}", flush=True)
    proc = subprocess.run(cmd, cwd=DESKTOP_ROOT, capture_output=True, text=True, timeout=args.timeout)
    if proc.stdout:
        print(proc.stdout, end="")
    if proc.stderr:
        print(proc.stderr, end="", file=sys.stderr)

    manifest_path = out_dir / "manifest.json"
    if not manifest_path.exists():
        print(f"[capture] manifest.json missing (exit code {proc.returncode})", file=sys.stderr)
        return proc.returncode or 1

    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    errors = manifest.get("errors", [])
    captures = manifest.get("captures", [])
    for item in captures:
        png = out_dir / item["file"]
        if not png.exists():
            errors.append(f"missing output file {item['file']}")
            continue
        scale = item.get("scale_factor", 1.0)
        logical_w = round(item["physical_width"] / scale)
        logical_h = round(item["physical_height"] / scale)
        if logical_w != item["logical_width"] or logical_h != item["logical_height"]:
            errors.append(f"{item['file']}: physical/logical size mismatch in manifest")

    if proc.returncode != 0 or errors:
        for error in errors:
            print(f"[capture] ERROR: {error}", file=sys.stderr)
        print(f"[capture] FAILED (exit {proc.returncode})", file=sys.stderr)
        return proc.returncode or 1

    print(f"[capture] OK: {len(captures)} screenshot(s) written to {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
