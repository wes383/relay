# Relay Desktop (Rust + Iced) — Agent Rules

This directory is a **standalone Rust + Iced desktop rewrite** living inside the `relay` repository.
The Next.js rules in the repo-root `AGENTS.md` apply only to the original web app and **do NOT apply to this directory**.

## Reference and read-only constraints

- The original Next.js project lives in the parent directory (`../src`, `../README.md`, `../docs`). It is **read-only** and serves as the behavioral and visual reference. Never modify or delete anything there.
- Rewrite handbook: `../docs/rewrite-with-ai.md` (rules, staged task list, acceptance checklist, known pitfalls).
- Web visual baseline (captured 2026-12-23 from the production build): `docs/baseline/preview-*.png` (see `docs/baseline/README.md`).
- Iced release visual baseline: `docs/baseline/iced/` (8 release PNGs + `manifest.json` + README). Baselines must always be captured from the **current** code (`scripts/capture_screenshots.py`), never from git history; freeze `today = 2026-12-23`, fixed viewports, locales, and themes.

## Tech stack

- Rust 2024 + `iced = "0.14.0"` with features `svg`, `canvas`, `sysinfo`, `advanced`, and `smol` (futures backend required by `iced::time::every` midnight timer; `thread-pool` remains for `Task::perform` — do not remove `smol` without replacing the timer). See `Cargo.toml` and `Cargo.lock`.
- `vendor/cosmic-text` and `vendor/iced_widget` are patched via `[patch.crates-io]` (CJK fallback weights, IME placeholder/pre-edit handling, menu padding, eased wheel scrolling, tooltip click dismissal, scrollbar track insets, SVG stroke/inherit handling). Iced is pre-1.0 — a 0.15 bump is breaking; check docs/source and re-run tests + Iced screenshot regression before upgrading.
- Current state: stages 0–4c are implemented in code (stage 0 verified by owner 2026-12-23, stage 1 accepted 2026-12-23, stage 2 owner approved moving to stage 3). Owner manual acceptance of stages 3, 4a, 4b, date/time pickers, and 4c is **still pending**, as are product-direction decisions in `docs/DEVIATIONS.md`. Hardening slices 1–9 are implemented (persistence recovery, release packaging, borrowed view, screenshot harness, drag/Esc/overlay unification, keyboard/focus, strings/shadow/vendor governance, ≤300-line module split + CI, doc alignment).
- `src/main.rs` launches `RelayApp` (`src/app.rs` + `src/app/`). `--screenshot <dir>` runs the isolated screenshot harness (`src/app/screenshot/`) before normal boot and never touches user data. The Gallery lives in `src/ui/gallery/` behind the off-by-default `gallery` feature: run `cargo run --features gallery -- --gallery`.
- Packaging: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `src/main.rs`, `assets/icon.ico` (`1 ICON` in `assets/icon.rc`) embedded by `build.rs` (`embed-resource`), runtime icon via `theme::window_icon()`. Regenerate icons with `python scripts/generate_icon.py` (stdlib). `[profile.release]` uses `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`.
- Docs: `https://docs.rs/iced/0.14.0`, `https://book.iced.rs/`, `iced-rs/iced` `0.14` branch `examples/`. If unsure about an Iced type, method, or module, check docs/source first — **never guess**, never mix pre-0.14 APIs (`Application` trait, `Command`, `Length::Units`).

## Hard rules

- Strict Elm architecture: State / Message / view / update.
  - All business derivation (filtering, sorting, grouping, recurrence math, date formatting, undo/restore, drag thresholds, overlay order) is a pure Rust function with `#[test]` under `src/logic/` — no Iced widget types or disk IO there.
  - `view()` only reads state and returns `Element` — no business logic, no state mutation. `update()` is the only place that mutates state; persistence, timers, and window events go through `Task` and `Subscription`. Never block the UI thread with disk IO or heavy computation.
  - Test `update()` and boot paths via `BootConfig` (`src/app/config.rs`: injectable `storage_path`, `Clock`/`fixed_today`, `initial_state`, `persist: false`, `system_mode`) rather than touching the real `%APPDATA%` profile.
- Layout and styling: describe layout constraints first (`row!`, `column!`, `grid!`, `stack!`, `float!`, `container`), do not translate Tailwind class names mechanically.
  - Colors, font sizes, radii, and spacing come from `src/theme/` (`Palette` / `Metrics` / style functions). **Elevation shadows come from `theme::shadow`** — no `0xXXXXXX` color literals or ad-hoc `Shadow { color: ... }` in `src/ui/`.
  - Custom window chrome: the main window is undecorated (`window::Settings` in `src/main.rs`: `decorations: false`, `undecorated_shadow: true`, `min_size` `CARD_MIN_WIDTH × 480`; gallery keeps native decorations). `window_shell_view` (`src/ui/workspace/titlebar.rs`, wrapped in `RelayApp::view` around both `boot_gate_layer` and `workspace::view`) renders the 38 px title bar above in-app overlays so window controls stay reachable over modals and on recovery/close-failure screens. The window close button must emit `Message::CloseRequested` (never `window::close` or `process::exit`) so `ClosePhase` save flush runs; window chrome messages stay whitelisted by `window_chrome::gate_allowed` in `src/app/gate.rs`. Pure drag/double-click disambiguation lives in `src/logic/titlebar.rs`. The title bar hosts no general app command buttons except the session workspace-history back/forward pair (owner-requested 2026-12-26): its left side holds the sidebar/menu toggle, `Relay` wordmark, 28 px back/forward history buttons (`ArrowLeft`/`ArrowRight`, disabled `ink.c300` when unavailable or blocked, tooltips with platform shortcut pills), separator, and context title + count (separator and context are omitted on Narrow; history buttons stay), and the right side holds only the Windows-style 46 px caption buttons (10×10 Segoe Fluent glyph outlines at 1px stroke). New Task, Search, and Settings live in the sidebar: the sidebar's first row pairs the New Task button with 28 px Search/Settings icon buttons (`new_task_row` in `sidebar_header.rs`); collapsing the desktop sidebar hides it entirely (0 px wide, no icon rail), leaving a left-edge resize handle on the card's left border that expands it when dragged right past 64 px; the title bar's left `PanelLeft` toggle also expands it. The title bar has no bottom divider line; its background matches the canvas. Window-level actions and edge/corner resize go through `window::drag` / `window::drag_resize` / `window::toggle_maximize` / `window::minimize` / `window::show_system_menu` — no `unsafe` Win32 hooks.
  - UI component copy comes from `src/strings/` (`messages(locale)`, keys mirroring `../src/components/relay/messages.ts`) in both zh and en. Domain option labels (`priority`/`group_by`/`sort` options, recurrence descriptions) stay in `src/logic/` **only** because Web keeps those tables in `workspace-data.ts`/`recurrence.ts`; they must take `Locale` (never hardcode `Locale::Zh` in non-default paths).
- File size limit: **every `src/**/*.rs` file must stay ≤ 300 lines** (one module per view/widget, split into sibling submodules). Enforced by `python scripts/check_file_lines.py` and CI. Large `impl RelayApp` blocks split across `src/app/<mod>/*.rs` files; `impl` trait methods stay in one block with long helpers delegated to inherent methods.
- Overlays:
  - Go through the shared wrappers in `src/ui/overlay/`. Visual z-order and Esc dismissal order have a **single source of truth**: `OverlayLayer::BOTTOM_TO_TOP` / `escape_order()` in `src/logic/overlay.rs` — never hand-maintain separate Esc chains.
  - Esc handling is widget-status aware (post-widget `event::Status` two-stage blur-then-dismiss) and IME-composition guarded (`src/logic/ime.rs`, 120 ms guard window); active drag sessions cancel on Esc first.
- Drag and drop:
  - Use the **unified pointer-drag session router** (`src/app/drag_session.rs`, `PointerDragMoved` / `PointerDragEnded` / `PointerDragCancelled`) with pure threshold/clamp math in `src/logic/drag.rs` (5 px threshold, viewport clamp, Esc/unfocus cancel, `Pointer` cursor). Only one drag session may run at a time — do not write per-screen `listen_with` drag loops.
  - Sidebar list drag previews in a working order (`src/app/list_drag.rs`) and only commits domain order + `mark_dirty()` on drop; Esc/blur cancels without dirtying storage.
- Keyboard and focus:
  - Menus, Selects, context menus (main + submenu), and command palette share app-driven roving highlight (`MenuScope` + canonical `MenuRows`) and 600 ms typeahead (`src/logic/keyboard.rs`, `src/app/menu_scope.rs`). `c` opens the quick-add overlay only when no menu, palette, or modal is open (the sidebar New task button opens the same overlay; other contextual add buttons still open the full create dialog).
  - Modal Tab trapping uses `RingFocusQuery` (`src/app/focus.rs`) over explicit text-widget `Id` rings. Sidebar `focus-visible` ring activates only in keyboard modality.
- Persistence (`src/storage.rs`, `src/storage/`, `src/logic/persistence.rs`, `src/app/persistence.rs`):
  - Versioned JSON at `BaseDirs::data_dir()/Relay/state.json` with `STORAGE_VERSION`, `#[serde(default)]` on persisted structs, v0→v1 migration, and load-time sanitization. Migrate Web's three `localStorage` UI keys semantics (sidebar collapsed/width, inspector width) as part of settings/layout.
  - Atomic writes (same-dir temp + `sync_all` + rename) with `.bak` rotation of previously valid payloads; single-writer `SaveCoordinator` (500 ms debounce, in-flight sequencing, exponential backoff 2 s→30 s). Close uses `exit_on_close_request(false)` + `ClosePhase` flush/retry prompt before exiting.
  - **Never auto-overwrite** a file on read, parse, or unsupported-version failure — show the non-destructive recovery screen (`src/ui/workspace/storage_recovery.rs`).
  - Export/import (`src/storage/transfer.rs`, `src/logic/transfer.rs`) writes pretty JSON snapshots and validates imports through the same decode/migrate/sanitize path; merge is id-based and replace applies the full snapshot via `apply_loaded_snapshot`.
- Desktop integration (`src/platform/`, `src/app/platform.rs`, `src/app/quick_capture.rs`): tray icon, global quick-capture hotkey, launch-at-login, and close-to-tray are Windows-only and created only when `BootConfig::system_integration` is true (production `RelayApp::boot`). Tests, the gallery, and the screenshot harness keep it `false` and must never touch the tray, global hotkeys, or the registry. Window hiding uses `window::set_mode(Windowed/Hidden)` — no `unsafe` Win32 hooks. Tray **Quit** bypasses close-to-tray and runs the normal save-flush/exit path. Production runs on `iced::daemon`: the main window is opened explicitly (`BootConfig::open_main_window`, `false` in tests/screenshots/gallery) with a tracked `window::Id`; `view_for_window`/`window_title_for`/`theme_for_window` route the dedicated always-on-top quick-capture window (`src/ui/workspace/quick_capture_window.rs`; transparent frameless 576×212 window with a 16 px shadow margin, `CornerPreference::DoNotRound`, transparent-background capture theme, and a 544×180 `RADIUS_2XL` no-border popover card with its own shadow, no native title bar/border) separately from the main workspace shell. `Ctrl+Alt+Space` and tray **Quick capture** open/focus that window without showing/unhiding the main window or using the `quick_add` overlay; closing it only closes that window (Esc respects the shared IME composition guard; after first focus, losing window focus closes only the capture window via `QuickCaptureFocusChanged`). Per-window resize/close/escape requests must be routed by `window::Id` so main-window close-to-tray/save-flush behavior is unchanged.

## Directory conventions

```text
src/main.rs           Binary entry: --screenshot dispatch, feature-gated --gallery, RelayApp window/bootstrap
src/lib.rs            Crate exports: app, logic, storage, strings, theme, ui
src/app.rs            RelayApp state, Message, boot, subscription, view
src/app/              update.rs + update/ (domain message handlers), persistence.rs, recovery.rs, gate.rs,
                      config.rs (BootConfig/Clock), animation/ (types, state_sync, state_query, relay),
                      accessors/ (getters), drag_session.rs, list_drag.rs, board.rs, calendar.rs,
                      sidebar.rs + sidebar/ (navigation, list_dialog), inspector_props/ (due_completed, recurrence),
                      task_dialog.rs + task_dialog/ (open, handlers, actions, recurrence, submit),
                      focus.rs, keyboard.rs, shortcuts.rs, menu_scope.rs, menu_rows.rs, screenshot/
src/logic/            Pure functions + #[test] tests (workspace_data, workspace_view/, task_mutations/, recurrence/,
                      date_format/, calendar/, drag.rs, ime.rs, overlay.rs, persistence.rs, animation.rs, layout.rs)
src/storage.rs        Public storage API + state_file_path; submodules in src/storage/ (atomic, load, migrate, sanitize, transfer, types)
src/platform/         Windows-only desktop integration: autostart (HKCU Run key), hotkey (Ctrl+Alt+Space), tray icon/menu; created only when BootConfig::system_integration is true
src/theme/            Palette, Metrics, themes, system.rs (dark detection), shadow.rs (elevation tokens), icon
src/strings/          Bilingual product copy (types/, zh/, en/) + feature-gated gallery.rs
src/ui/controls/      Base custom widgets and styles (button, input, checkbox, select, progress, tooltip, resize_handle,
                      pointer_area, press_surface, ellipsis_text, reveal_height, reveal_width, translate, hover_area, etc.)
src/ui/overlay/       Shared overlays (dialog, alert, sheet, popover, dropdown, select, toast, anchored, context menu, layer)
src/ui/workspace/     Workspace shell, sidebar, content/toolbar, task list/rows, board, calendar/, inspector/,
                      task_dialogs, list_dialogs, date_picker/, settings, command_palette, context_menu/, storage_recovery
src/ui/gallery/       Design-system Gallery app (compiled only with --features gallery)
scripts/              Pure-stdlib Python scripts and unit tests (icon, capture/compare screenshots, vendor verify, line limit)
vendor/               Patched crates + vendor/patches/*.patch + vendor/README.md
assets/               Fonts, Lucide SVG icons, app icon assets
docs/                 PROGRESS.md, DEVIATIONS.md, baseline/ (Web) and baseline/iced/ (Rust release)
```

## Per-stage / per-slice acceptance

- All of the following must pass (run from `desktop/`):
  - `cargo fmt --all -- --check`
  - `cargo clippy --all-targets -- -D warnings` **and** `cargo clippy --features gallery --all-targets -- -D warnings`
  - `cargo test --all-targets` **and** `cargo test --features gallery --all-targets`
  - `python -B scripts/check_file_lines.py`
  - `python -B scripts/verify_vendor_patches.py --check` (if vendor patches changed, use `--update` and keep `vendor/README.md` in two-way sync; regenerate `.patch` with `git apply -p1`-compatible format)
  - `python -B -m unittest discover -s scripts -p "test_*.py"`
  - `cargo build --release` for release-affecting changes; for visual/rendering changes run `scripts/capture_screenshots.py --release` and `scripts/compare_screenshots.py` against `docs/baseline/iced/`.
- CI (`.github/workflows/desktop-ci.yml` at the git root, outside `desktop/`) runs these on `windows-latest` when `desktop/**` changes; keep workflow steps in sync with the gates above.
- Update `docs/PROGRESS.md` (Hardening entries newest-first under the Hardening heading; keep stage statuses and current blockers honest — distinguish code-complete from owner manual acceptance).
- Update `docs/DEVIATIONS.md`: list every behavior that differs from or cannot match the original (`| Area | Original behavior | Current behavior | Reason | Needs confirmation |`, 5 columns). **Never omit silently**, and never mark `Needs confirmation` resolved without owner approval.
- One slice per commit; commit messages in English; stage explicit paths (`git add -- <paths>`), never `git add -A`.
