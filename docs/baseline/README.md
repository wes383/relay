# Visual Baseline

Screenshots of the **current** Next.js app (production build), captured on 2026-12-23 with headless Chrome at device scale factor 1.
They replace the outdated `docs/preview-desktop.png` / `docs/preview-mobile.png` from the initial commit, which showed an older UI (different navigation and task fields).

| File | Viewport | State |
|---|---|---|
| `preview-desktop.png` | 1440×900 | Default view (今天 / list, first task selected with subtasks), zh-CN, light |
| `preview-desktop-dark.png` | 1440×900 | Same view, dark theme (`prefers-color-scheme: dark`) |
| `preview-desktop-en.png` | 1440×900 | Same view, en-US, light |
| `preview-board.png` | 1440×900 | 全部 → board view |
| `preview-calendar.png` | 1440×900 | 全部 → calendar view (month) |
| `preview-settings.png` | 1440×900 | Settings page |
| `preview-tablet.png` | 1100×800 | Two-column layout (1024–1279 tier) |
| `preview-mobile.png` | 430×932 | Mobile layout (<1024 tier), mobile emulation |

Conditions:

- Seed data uses the real current date, so the baseline was captured with `today = 2026-12-23` (today items on Dec 23, tomorrow on Dec 24, upcoming on Dec 25 / Dec 29). A rewrite build should support injecting `today = 2026-12-23` for a 1:1 comparison.
- Fresh browser profile: locale and preferences derived from the browser (`zh-CN` / `en-US`), theme from `prefers-color-scheme`, no `localStorage` overrides.
- Regenerate from the original app with `npm run build && npm run start` in the repo root, then capture with headless Chrome (CDP) at the same viewports, locales, and color schemes.

## Rust/Iced baselines and comparison tooling

- The files in this directory root remain the **Web** baseline from the Next.js production build. Do not overwrite them with Rust/Iced captures.
- Current Rust/Iced release-build baselines live in [`iced/`](iced/README.md) (same 8 scene filenames, same `today = 2026-12-23` and logical viewports, physical-pixel PNGs with `scale_factor` recorded in `manifest.json`).
- Capture deterministic Iced screenshots: `python scripts/capture_screenshots.py --release --build --out target/screenshots` (uses `--screenshot <dir>` in `relay-desktop`; see `src/app/screenshot/` and `src/logic/screenshot.rs`).
- Compare two capture directories: `python scripts/compare_screenshots.py --baseline docs/baseline/iced --actual target/screenshots --out target/screenshot-diff` (pure Python stdlib; add `--max-changed-ratio <ratio>` to gate on drift).
- Python script unit tests: `python -m unittest scripts/test_screenshot_tools.py`.