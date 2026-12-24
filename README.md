# Relay Desktop

A personal todo app for Windows, built with **Rust 2024 + Iced 0.14**.

## Requirements

- Rust stable (2024 edition) with `rustfmt` and `clippy`
- Python 3.12+ (only needed for the helper scripts in `scripts/`; standard library only)

## Run

```powershell
cargo run --release

# Optional extras
cargo run --features gallery -- --gallery      # design-system Gallery
cargo build --release
python -B scripts/capture_screenshots.py --release --out target/screenshots
```

## Data

Tasks, lists, settings, and panel layout are stored at `%APPDATA%\Relay\state.json`. Writes are atomic and keep the previous valid file as `state.json.bak`. If the file cannot be read, parsed, or comes from a newer version, the app opens a recovery screen (retry, restore backup, reset, or export a copy) instead of overwriting it.

## Checks

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
python -B scripts/check_file_lines.py
python -B scripts/verify_vendor_patches.py --check
python -B -m unittest discover -s scripts -p "test_*.py"
cargo build --release
```

Add `--features gallery` to clippy and test to include the Gallery. Screenshot regression:

```powershell
python -B scripts/capture_screenshots.py --release --out target/screenshots
python -B scripts/compare_screenshots.py --baseline docs/baseline/iced --actual target/screenshots --out target/screenshot-diff --max-changed-ratio 0
```

## License

MIT — see [`LICENSE`](LICENSE).
