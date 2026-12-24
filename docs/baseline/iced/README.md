# Iced Visual Baseline (Rust Rewrite)

Screenshots of the **current Rust + Iced release build**, captured via the built-in `--screenshot` harness on Windows.

- Source: `cargo build --release` of this working tree, captured through `scripts/capture_screenshots.py`.
- Frozen conditions: `today = 2026-12-23` (clock wall time pinned to `2026-12-23T04:00:00Z`), fresh in-memory seed data (`persist: false`, `storage_path: None`, so the developer's real `state.json` is never read or written), locale `zh-CN` / `en-US`, theme `System` resolved via pinned `system_mode` (`Light` or `Dark`), default layout and fonts. Client area includes the custom 38 px undecorated window title bar at the top (`window::screenshot` captures client pixels only, not OS/DWM frame chrome).
- Viewports (logical pixels): `1440x900` (desktop/dark/en/board/calendar/settings), `1100x800` (tablet), `430x932` (mobile).
- Pixel format: physical-pixel PNG (`RGBA8`) recorded by `iced::window::screenshot`. On the machine that generated this baseline the Windows display scale factor was `2.0`, so PNG dimensions are `2880x1800` / `2200x1600` / `860x1864`; `manifest.json` records `logical_width`, `logical_height`, `physical_width`, `physical_height`, and `scale_factor` for every capture.
- Determinism verified: two independent release runs produced byte-identical PNGs for all 8 scenes (MAE 0.000, 0 changed pixels).

## Regenerate from the current build

Never treat an older commit's PNGs as the baseline. Rebuild and capture from the current code:

```powershell
python scripts/capture_screenshots.py --release --build --out docs/baseline/iced
```

Useful subsets and overrides (written to a scratch directory by default):

```powershell
python scripts/capture_screenshots.py --release --out target/screenshots --scene desktop,board,calendar
python scripts/capture_screenshots.py --release --out target/screenshots --scene desktop --today 2026-12-23 --theme dark
```

The underlying binary flags are also usable directly:

```text
relay-desktop.exe --screenshot <dir> [--scene id1,id2] [--today YYYY-MM-DD] [--size WxH] [--locale zh-CN|en-US] [--theme light|dark] [--settle-ms ms]
```

## Compare two captures

Both scripts use only the Python standard library (PNG decoder supports 8-bit non-interlaced color types 0/2/4/6, filters 0–4, multi-IDAT, tRNS, and CRC verification). When comparing two `manifest.json` directories, candidate images are first normalized from physical pixels to logical pixels via `scale_factor` (nearest-neighbor sampling at logical pixel centers) before pixel comparison.

```powershell
# Capture a fresh candidate run to a scratch directory, then compare against the Iced baseline.
python scripts/capture_screenshots.py --release --out target/screenshots
python scripts/compare_screenshots.py --baseline docs/baseline/iced --actual target/screenshots --out target/screenshot-diff --max-changed-ratio 0.02
```

- Reports MAE (mean absolute channel error over RGB, 0–255), `changed_ratio` (fraction of pixels whose max channel delta exceeds `--threshold`, default 16), `diff_<name>.png` heatmaps (dimmed baseline with changed pixels in red/yellow), and `report.json`.
- `--max-changed-ratio` is optional. Omit it for report-only comparison (recommended when comparing Iced output against the Web baselines in `../`, since browser and native glyph rasterization differ). Pass it to make CI/local regression checks fail with exit code 1 on drift.
