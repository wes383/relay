# Vendored crate patches

These directories carry upstream crate sources patched for Relay and wired in through `[patch.crates-io]` in `../Cargo.toml`. Every patched file is listed explicitly below and mirrored as unified diffs under `patches/`.

`vendor/` intentionally omits non-build upstream assets (integration tests, benches, bundled test fonts, CI configs, `Cargo.lock`). Build-critical paths (`src/**`, `Cargo.toml`, and `build.rs` where upstream ships one) must match the upstream file set exactly. Upstream sources are compared with LF-normalized text so Windows CRLF checkouts never create false diffs.

## Governance commands

Run from `desktop/` (or from anywhere via absolute script path):

```bash
# Verify versions, build-critical file sets, patch files, and README sync (CI gate):
python scripts/verify_vendor_patches.py --check

# Regenerate vendor/patches/*.patch after intentionally editing vendor/:
python scripts/verify_vendor_patches.py --update

# Unit tests for the governance script:
python -m unittest discover -s scripts -p "test_vendor_patches.py"
```

`verify_vendor_patches.py` cross-checks versions against `Cargo.lock` (the path-override entry without `source`) and each vendor `Cargo.toml`. Because `[patch.crates-io]` prevents `cargo fetch` from downloading patched crates' upstream packages, upstream sources are resolved from (in order): official `.crate` archives in `<cargo-home>/registry/cache/`, unpacked `<cargo-home>/registry/src/` directories, or a direct download from crates.io CDN (`https://static.crates.io/...`) — `.crate` archives are extracted fresh into gitignored `target/vendor-upstream/`. Pass `--no-download` to require cached sources only.

It also checks two-way README sync: backticked `src/**/*.rs` paths in each crate section below must equal the set of modified `.rs` files.

To replay a patch onto pristine upstream sources, copy the upstream `<crate>-<version>/` contents into `<temp>/vendor/<crate>/` and run from `<temp>` (initialized with `git init` or with the working tree you want to patch):

```bash
git apply -p1 /path/to/desktop/vendor/patches/<crate>.patch
```

`-p1` strips the `a/` / `b/` prefixes from the patch paths (`a/vendor/<crate>/...` -> `vendor/<crate>/...`), so any directory containing `vendor/<crate>/...` works regardless of OS.

## `cosmic-text` 0.15.0

- License: MIT / Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
- Patch files (4):
  - `src/font/fallback/macos.rs` — Simplified Chinese / default `han_unification` list prefers the Web CJK stack (`PingFang SC`, `Noto Sans SC`, etc.) before unrelated system fonts.
  - `src/font/fallback/windows.rs` — Simplified Chinese / default branch prefers `Microsoft YaHei UI` and `Microsoft YaHei` (with `SimHei` / `SimSun` later), matching the Web font stack (`"PingFang SC"`, `"Microsoft YaHei UI"`, `"Microsoft YaHei"`, `"Noto Sans SC"`) instead of DengXian / unrelated fonts.
  - `src/font/fallback/unix.rs` — Simplified Chinese / default branch prefers `Noto Sans SC` / `Noto Sans CJK SC` (plus common Linux CJK families) in the Web-stack order.
  - `src/font/fallback/mod.rs` — script/common fallback lookup considers all available font weights instead of only exact weight matches, choosing the nearest cut (e.g. Microsoft YaHei UI Bold for Semibold, Regular for Medium) rather than skipping the family.
- Why: upstream fallback lists omit several families from the Web stack, and exact-weight filtering made weights without an exact system face (Medium 500 / Semibold 600) skip Microsoft YaHei UI entirely and fall through to unrelated fonts (e.g. DengXian Bold). With these patches, plain Inter text — including `text_input` and `text_editor`, which only accept a single font family — falls back to the same platform CJK fonts as the Web app at every weight.

## `iced_widget` 0.14.2

- License: MIT.
- Patch files (6):
  - `src/tooltip.rs` — extends the tooltip state machine with click dismissal: a left-button press inside the tooltip content hides an open tooltip (`State::Suppressed`) and keeps it suppressed until the pointer leaves the content bounds, so it does not reopen while the pointer rests over a clicked button.
  - `src/text_editor.rs` — `draw()` hides the placeholder while `state.preedit` holds a non-empty IME pre-edit (`internal.editor.is_empty() && !has_preedit`), and `Ime::Commit` clears `state.preedit` so a stale pre-edit cannot keep the placeholder hidden after commit.
  - `src/pick_list.rs` — removes the unused `use std::f32;` import so `f32::INFINITY` resolves to the primitive associated constant instead of the deprecated `std::f32` module constant on rustc 1.100 (keeps the crate warning-free under `-D warnings`).
  - `src/scrollable.rs` — adds `Scrollable::track_inset` and `Scrollable::vertical_track_inset` builders (clamped to half the track span) and offsets/insets the scrollbar track and scroller bounds accordingly, clamps scroller length inside the track (`min(scrollbar_bounds.height / width)`), and eases line-based mouse wheel scrolling over frames (`WheelScroll` with exponential decay `WHEEL_SMOOTHING = 20.0`, `dt` clamped to 50 ms, 0.5 px stop threshold, cancelled on mouse button press, touch press, or pixel-precision wheel deltas). Pixel-precise touchpad deltas stay immediate.
  - `src/svg.rs` — `draw()` uses the renderer `style` (`text_color`) as a fallback SVG color when `theme_style.color` is `None` (`theme_style.color.or(Some(style.text_color))`), so bundled SVG icons inherit button/row text color (hover/active/disabled states) instead of rendering black.
  - `src/overlay/menu.rs` — adds a 4 px outer `MENU_PADDING` inside the built-in menu overlay (matching shadcn/Radix Select `p-1` content padding), includes `2 * MENU_PADDING` in menu panel height, and routes hover, press, release, and highlight painting through `option_bounds(...)` with index bounds-checking (`index < self.options.len()`). Hovering or clicking the 4 px outer margin clears hover and does not select an option or capture the click.
- Why:
  - `tooltip`: upstream keeps an open tooltip visible after a button click until the pointer leaves, and the app's shortcut tooltips opened instantly; Relay waits briefly before opening and dismisses/holds the tooltip closed after a click until re-hover so button actions are not obscured.
  - `text_editor`: during Chinese IME composition the pre-edit text is drawn before the buffer becomes non-empty, so upstream drew the placeholder on top of the pinyin until first commit. Single-line `text_input` already hides its placeholder during pre-edit; this aligns `text_editor`.
  - `scrollable` insets: keeps menu content padding and panel height while giving scrollbars consistent inset geometry (used for floating menus and horizontal tracks); smooth wheel easing removes the 60 px-per-notch instant jump on Windows mice.
  - `svg`: without renderer text-color inheritance, `Svg` theme overrides lose button hover/active text color inheritance.
  - `overlay/menu`: upstream draws options flush to the menu border and divides `cursor_position.y` by option height over the whole menu bounds, which makes the first/last row extend to the panel edge and mis-counts option indices when padding is present.

When upgrading Iced or cosmic-text, re-check every patch above against the new upstream version, run `python scripts/verify_vendor_patches.py --update`, update this README, and re-run the full visual screenshot regression (`docs/baseline/iced/README.md`).
