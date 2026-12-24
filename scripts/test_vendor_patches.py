#!/usr/bin/env python3
"""Unit tests for scripts/verify_vendor_patches.py (pure stdlib, isolated temp dirs)."""

from __future__ import annotations

import io
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import verify_vendor_patches as vvp  # noqa: E402


def make_crate_tarball(crate: str, version: str, files: dict[str, str]) -> bytes:
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w:gz") as tf:
        for rel, text in sorted(files.items()):
            raw = text.encode("utf-8")
            info = tarfile.TarInfo(name=f"{crate}-{version}/{rel}")
            info.size = len(raw)
            tf.addfile(info, io.BytesIO(raw))
    return buf.getvalue()


class VendorPatchGovernanceTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name) / "desktop"
        self.cargo_home = Path(self.tmp.name) / "cargo"
        self.v_dir = self.root / "vendor" / "foo"
        self.v_dir.mkdir(parents=True)

        # Serve upstream via an official .crate archive in registry/cache.
        self.upstream_files = {
            "Cargo.toml": '[package]\nname = "foo"\nversion = "1.2.3"\n',
            "src/lib.rs": "pub fn a() -> u32 {\n    1\n}\n",
            "src/keep.rs": "pub const K: u32 = 2;\n",
            "tests/not_vendored.rs": "#[test]\nfn t() {}\n",
        }
        archive = self.cargo_home / "registry/cache/index.crates.io-test/foo-1.2.3.crate"
        archive.parent.mkdir(parents=True, exist_ok=True)
        archive.write_bytes(
            make_crate_tarball("foo", "1.2.3", self.upstream_files)
        )

        self.write(
            self.root / "Cargo.lock",
            '[[package]]\nname = "foo"\nversion = "1.2.3"\n\n',
        )
        self.write(self.v_dir / "Cargo.toml", '[package]\nname = "foo"\nversion = "1.2.3"\n')
        self.write(self.v_dir / "src/lib.rs", "pub fn a() -> u32 {\n    99\n}\n")
        self.write(self.v_dir / "src/keep.rs", "pub const K: u32 = 2;\n")
        self.write_readme(["src/lib.rs"])

        self.orig_crates = vvp.PATCHED_CRATES
        vvp.PATCHED_CRATES = ("foo",)
        self.addCleanup(self._restore_crates)

    def _restore_crates(self) -> None:
        vvp.PATCHED_CRATES = self.orig_crates

    def write(self, path: Path, text: str) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode("utf-8"))

    def write_readme(self, listed_paths: list[str]) -> None:
        lines = ["# Vendored crate patches", "", "## `foo` 1.2.3", ""]
        for rel in listed_paths:
            lines.append(f"- Patch: `{rel}` — changed behavior.")
        lines.append("")
        self.write(self.root / "vendor" / "README.md", "\n".join(lines))

    def cli(self, *extra: str) -> int:
        return vvp.main(
            [
                "--root",
                str(self.root),
                "--cargo-home",
                str(self.cargo_home),
                "--no-download",
                *extra,
            ]
        )

    def test_update_then_check_roundtrip_and_git_paths(self) -> None:
        self.assertEqual(self.cli("--check"), 1)
        self.assertEqual(self.cli("--update"), 0)
        patch_path = self.root / "vendor/patches/foo.patch"
        self.assertTrue(patch_path.is_file())
        raw = patch_path.read_bytes().decode("utf-8")
        self.assertIn("diff --git a/vendor/foo/src/lib.rs b/vendor/foo/src/lib.rs\n", raw)
        self.assertIn("--- a/vendor/foo/src/lib.rs\n", raw)
        self.assertIn("+++ b/vendor/foo/src/lib.rs\n", raw)
        self.assertIn("-    1\n", raw)
        self.assertIn("+    99\n", raw)
        self.assertNotIn("\r", raw)
        self.assertEqual(self.cli("--check"), 0)
        self.assertEqual(self.cli("--update"), 0)
        self.assertEqual(patch_path.read_bytes().decode("utf-8"), raw)

    def test_crlf_normalization_avoids_false_drift(self) -> None:
        self.assertEqual(self.cli("--update"), 0)
        patch_path = self.root / "vendor/patches/foo.patch"
        patch_path.write_bytes(patch_path.read_bytes().replace(b"\n", b"\r\n"))
        self.write(self.v_dir / "src/keep.rs", "pub const K: u32 = 2;\r\n")
        self.assertEqual(self.cli("--check"), 0)

    def test_uncommitted_vendor_edit_is_detected(self) -> None:
        self.assertEqual(self.cli("--update"), 0)
        self.write(self.v_dir / "src/lib.rs", "pub fn a() -> u32 {\n    100\n}\n")
        self.assertEqual(self.cli("--check"), 1)
        self.assertEqual(self.cli("--update"), 0)
        self.assertEqual(self.cli("--check"), 0)

    def test_missing_or_extra_src_files_are_flagged(self) -> None:
        (self.v_dir / "src/keep.rs").unlink()
        audit = vvp.audit_crate(self.root, "foo", self.cargo_home, "1.2.3", False)
        self.assertTrue(any("missing required file" in e for e in audit.issues))

        self.write(self.v_dir / "src/keep.rs", "pub const K: u32 = 2;\n")
        self.write(self.v_dir / "src/untracked.rs", "pub const X: u32 = 3;\n")
        audit = vvp.audit_crate(self.root, "foo", self.cargo_home, "1.2.3", False)
        self.assertTrue(any("extra untracked src file" in e for e in audit.issues))

    def test_readme_two_way_sync(self) -> None:
        self.assertEqual(self.cli("--update"), 0)
        self.write_readme([])
        self.assertEqual(self.cli("--check"), 1)
        self.write_readme(["src/lib.rs", "src/keep.rs"])
        self.assertEqual(self.cli("--check"), 1)
        self.write_readme(["src/lib.rs"])
        self.assertEqual(self.cli("--check"), 0)

    def test_lock_version_mismatch_is_rejected(self) -> None:
        self.assertEqual(self.cli("--update"), 0)
        self.write(self.root / "Cargo.lock", '[[package]]\nname = "foo"\nversion = "1.2.4"\n')
        self.assertEqual(self.cli("--check"), 1)

    def test_locked_patch_version_prefers_path_override_over_registry(self) -> None:
        lock = (
            '[[package]]\nname = "foo"\nversion = "1.2.0"\n'
            'source = "registry+https://github.com/rust-lang/crates.io-index"\n\n'
            '[[package]]\nname = "foo"\nversion = "1.2.3"\n'
        )
        self.assertEqual(vvp.locked_patch_version(lock, "foo"), "1.2.3")

    def test_download_fallback_fetches_official_crate_when_cache_missing(self) -> None:
        # Remove cached archive and registry/src so resolver must download.
        (self.cargo_home / "registry/cache/index.crates.io-test/foo-1.2.3.crate").unlink()
        payload = make_crate_tarball("foo", "1.2.3", self.upstream_files)
        seen_urls: list[str] = []

        class FakeResponse:
            def __enter__(self_inner):
                return self_inner

            def __exit__(self_inner, *args):
                return False

            def read(self_inner) -> bytes:
                return payload

        def fake_urlopen(req, timeout=0):
            seen_urls.append(req.full_url)
            return FakeResponse()

        resolved = vvp.resolve_upstream_dir(
            self.root, self.cargo_home, "foo", "1.2.3", allow_download=True, urlopen=fake_urlopen
        )
        self.assertEqual(seen_urls, ["https://static.crates.io/crates/foo/1.2.3/download"])
        self.assertEqual(vvp.read_normalized(resolved / "src/lib.rs"), "pub fn a() -> u32 {\n    1\n}\n")

    def test_extract_rejects_path_traversal(self) -> None:
        data = make_crate_tarball("foo", "1.2.3", {"../evil.rs": "bad"})
        with self.assertRaises(ValueError):
            vvp.extract_crate_archive(
                data, "foo", "1.2.3", self.root / "target/vendor-upstream/foo-1.2.3"
            )


if __name__ == "__main__":
    unittest.main()
