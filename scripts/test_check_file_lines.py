"""Unit tests for scripts/check_file_lines.py."""

from __future__ import annotations

import contextlib
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPTS_DIR = Path(__file__).resolve().parent
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import check_file_lines  # noqa: E402


def write_lines(path: Path, count: int, newline: str = "\n") -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    content = newline.join(f"// line {i}" for i in range(count))
    if count > 0:
        content += newline
    path.write_text(content, encoding="utf-8", newline="")


class CheckFileLinesTests(unittest.TestCase):
    def test_exact_limit_passes_and_over_limit_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_lines(root / "src/a.rs", 300)
            write_lines(root / "src/nested/b.rs", 301)
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                rc = check_file_lines.main(["--root", str(root)])
            self.assertEqual(rc, 1)
            msg = err.getvalue()
            self.assertIn("src/nested/b.rs: 301 lines (limit 300)", msg)
            self.assertNotIn("src/a.rs:", msg)

    def test_only_scans_rust_files_under_src(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_lines(root / "src/lib.rs", 10)
            write_lines(root / "scripts/big.rs", 500)
            write_lines(root / "src/big.txt", 500)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                rc = check_file_lines.main(["--root", str(root)])
            self.assertEqual(rc, 0)
            self.assertIn("1 Rust files", out.getvalue())

    def test_custom_max_lines_and_crlf(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_lines(root / "src/crlf.rs", 25, newline="\r\n")
            self.assertEqual(check_file_lines.file_line_count(root / "src/crlf.rs"), 25)
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(check_file_lines.main(["--root", str(root), "--max-lines", "25"]), 0)
                self.assertEqual(check_file_lines.main(["--root", str(root), "--max-lines", "24"]), 1)

    def test_empty_src_passes_and_invalid_limit_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(check_file_lines.main(["--root", str(root)]), 0)
                self.assertEqual(check_file_lines.main(["--root", str(root), "--max-lines", "0"]), 2)

    def test_cli_subprocess_contract(self) -> None:
        script = SCRIPTS_DIR / "check_file_lines.py"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_lines(root / "src/sub/mod.rs", 4)
            ok = subprocess.run(
                [sys.executable, str(script), "--root", str(root), "--max-lines", "4"],
                capture_output=True,
                text=True,
                encoding="utf-8",
            )
            self.assertEqual(ok.returncode, 0, ok.stderr)
            write_lines(root / "src/sub/mod.rs", 5)
            bad = subprocess.run(
                [sys.executable, str(script), "--root", str(root), "--max-lines", "4"],
                capture_output=True,
                text=True,
                encoding="utf-8",
            )
            self.assertEqual(bad.returncode, 1)
            self.assertIn("src/sub/mod.rs: 5 lines", bad.stderr)


if __name__ == "__main__":
    unittest.main()
