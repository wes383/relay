#!/usr/bin/env python3
"""Enforce the project rule that every `src/**/*.rs` file has at most 300 lines."""

from __future__ import annotations

import argparse
from pathlib import Path
import sys

DEFAULT_MAX_LINES = 300


def default_root() -> Path:
    return Path(__file__).resolve().parents[1]


def rust_source_files(root: Path) -> list[Path]:
    src_dir = Path(root) / "src"
    if not src_dir.is_dir():
        return []
    return sorted(p for p in src_dir.rglob("*.rs") if p.is_file())


def file_line_count(path: Path) -> int:
    # `splitlines()` counts logical lines for LF and CRLF files without inventing a
    # phantom extra line for a single trailing newline.
    return len(path.read_text(encoding="utf-8").splitlines())


def find_over_limit(root: Path, max_lines: int = DEFAULT_MAX_LINES) -> list[tuple[str, int]]:
    root = Path(root)
    violations: list[tuple[str, int]] = []
    for path in rust_source_files(root):
        count = file_line_count(path)
        if count > max_lines:
            rel = path.relative_to(root).as_posix()
            violations.append((rel, count))
    return violations


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Fail when any src/**/*.rs file exceeds the maximum line limit."
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=default_root(),
        help="Desktop project root containing src/ (default: repository's desktop dir)",
    )
    parser.add_argument(
        "--max-lines",
        type=int,
        default=DEFAULT_MAX_LINES,
        help=f"Maximum allowed lines per Rust file (default: {DEFAULT_MAX_LINES})",
    )
    args = parser.parse_args(argv)

    if args.max_lines < 1:
        print("--max-lines must be >= 1", file=sys.stderr)
        return 2

    root = args.root.resolve()
    files = rust_source_files(root)
    violations = find_over_limit(root, args.max_lines)

    if violations:
        for rel, count in violations:
            print(f"{rel}: {count} lines (limit {args.max_lines})", file=sys.stderr)
        print(
            f"FAIL: {len(violations)} of {len(files)} Rust files exceed {args.max_lines} lines. "
            "Split them into focused submodules.",
            file=sys.stderr,
        )
        return 1

    if files:
        max_entry = max(files, key=lambda p: (file_line_count(p), p.as_posix()))
        print(
            f"OK: {len(files)} Rust files under src/ are all <= {args.max_lines} lines "
            f"(largest: {file_line_count(max_entry)} lines in {max_entry.relative_to(root).as_posix()})"
        )
    else:
        print(f"OK: no Rust files found under {root / 'src'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
