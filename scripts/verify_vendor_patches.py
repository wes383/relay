#!/usr/bin/env python3
"""Verify and regenerate unified patches for crates patched via [patch.crates-io].

Usage (from desktop/ or anywhere):
    python scripts/verify_vendor_patches.py --check    # CI gate (also the default)
    python scripts/verify_vendor_patches.py --update   # regenerate vendor/patches/*.patch

Upstream source resolution (never mutates Cargo's registry or vendor/):
Because `[patch.crates-io]` replaces registry packages with path entries in
`Cargo.lock`, a clean `cargo fetch` does NOT download the patched crates'
upstream packages. This script locates pristine upstream sources by:
1. Official `<crate>-<version>.crate` archive in `<cargo-home>/registry/cache/` —
   extracted fresh (safe member filtering) into `target/vendor-upstream/`.
2. Unpacked `<cargo-home>/registry/src/*/<crate>-<version>/` directory, if present.
3. Downloading `https://static.crates.io/crates/<crate>/<version>/download`
   (official crates.io CDN) and extracting into `target/vendor-upstream/`.
Pass `--no-download` to forbid network access (offline CI gate after pre-caching).

Checks performed in --check mode:
1. Version consistency: Cargo.lock active version == vendor Cargo.toml version
   (and == resolved upstream package version).
2. Build-critical file-set parity: every upstream `src/**` file, `Cargo.toml`, and
   `build.rs` (when upstream ships one) exists in vendor, and vendor has no
   untracked extra `src/**` files or files absent from upstream. Non-build
   upstream assets (tests, benches, fonts, CI configs, assets/) may be omitted.
3. Every text diff is rendered as LF unified diffs into
   `vendor/patches/<crate>.patch` (`git apply -p1` paths relative to `desktop/`).
   The committed patch must match the generated diff after LF normalization
   (Windows CRLF checkouts never cause false drift).
4. `vendor/README.md` two-way sync: backticked `src/**/*.rs` paths inside each
   crate's `## \\`<crate>\\`` section must equal the set of modified `.rs` files.
"""

from __future__ import annotations

import argparse
import dataclasses
import difflib
import io
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import sys
import tarfile
import tomllib
from typing import Callable
import urllib.request

PATCHED_CRATES: tuple[str, ...] = ("cosmic-text", "iced_widget")
CRATES_IO_CDN_TEMPLATE = "https://static.crates.io/crates/{crate}/{version}/download"


@dataclasses.dataclass(frozen=True)
class FileDiff:
    rel: str
    upstream: str
    vendor: str


@dataclasses.dataclass
class CrateAudit:
    crate: str
    version: str
    diffs: list[FileDiff]
    issues: list[str]


def read_normalized(path: Path) -> str:
    return path.read_bytes().decode("utf-8").replace("\r\n", "\n")


def package_version(cargo_toml_text: str) -> str:
    data = tomllib.loads(cargo_toml_text)
    return str(data["package"]["version"])


def locked_patch_version(lock_text: str, crate: str) -> str:
    """Return the version Cargo.lock resolves for `crate`.

    `[patch.crates-io]` path overrides appear as `[[package]]` entries without a
    `source` key. If only registry entries exist, fall back to those.
    """
    data = tomllib.loads(lock_text)
    entries = [pkg for pkg in data.get("package", []) if pkg.get("name") == crate]
    local = [pkg for pkg in entries if "source" not in pkg]
    registry = [
        pkg
        for pkg in entries
        if str(pkg.get("source", "")).startswith(("registry+", "sparse+"))
    ]
    candidates = local if local else registry
    versions = sorted({str(pkg["version"]) for pkg in candidates})
    if len(versions) != 1:
        raise ValueError(
            f"Cargo.lock: expected a single {crate} version (local patch or registry), "
            f"found entries: {[(p.get('version'), p.get('source')) for p in entries]}"
        )
    return versions[0]


def is_cargo_meta(rel: str) -> bool:
    name = rel.rsplit("/", 1)[-1]
    return name.startswith(".cargo-") or name == "Cargo.toml.orig"


def extract_crate_archive(data: bytes, crate: str, version: str, dest_dir: Path) -> Path:
    """Safely extract a `.crate` tarball's inner `<crate>-<version>/` into dest_dir."""
    dest_dir = dest_dir.resolve()
    if dest_dir.exists():
        shutil.rmtree(dest_dir)
    dest_dir.mkdir(parents=True, exist_ok=True)
    dest_root = dest_dir.resolve()

    prefix = f"{crate}-{version}/"
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tf:
        for member in tf.getmembers():
            raw_name = member.name.replace("\\", "/")
            while raw_name.startswith("./"):
                raw_name = raw_name[2:]
            if not raw_name.startswith(prefix):
                continue
            rel = raw_name[len(prefix):]
            if not rel or is_cargo_meta(rel):
                continue
            parts = PurePosixPath(rel).parts
            if rel.startswith("/") or ".." in parts:
                raise ValueError(f"Unsafe path in .crate archive: {member.name!r}")
            target = (dest_root / Path(*parts)).resolve()
            if not target.is_relative_to(dest_root):
                raise ValueError(f"Path traversal blocked in .crate archive: {member.name!r}")
            if member.isdir():
                target.mkdir(parents=True, exist_ok=True)
            elif member.isfile():
                target.parent.mkdir(parents=True, exist_ok=True)
                fobj = tf.extractfile(member)
                if fobj is None:
                    raise ValueError(f"Cannot read archive member: {member.name!r}")
                target.write_bytes(fobj.read())
            # Ignore symlinks/hardlinks/devices in crate tarballs.
    return dest_dir


def resolve_upstream_dir(
    root: Path,
    cargo_home: Path,
    crate: str,
    version: str,
    allow_download: bool = True,
    urlopen: Callable = urllib.request.urlopen,
) -> Path:
    cache_dir = cargo_home / "registry" / "cache"
    archives = sorted(cache_dir.glob(f"*/{crate}-{version}.crate")) if cache_dir.is_dir() else []
    if archives:
        data = archives[0].read_bytes()
        return extract_crate_archive(
            data, crate, version, root / "target" / "vendor-upstream" / f"{crate}-{version}"
        )

    reg_src = cargo_home / "registry" / "src"
    candidates: list[tuple[int, Path]] = []
    if reg_src.is_dir():
        for index_dir in sorted(reg_src.iterdir()):
            cand = index_dir / f"{crate}-{version}"
            if cand.is_dir() and (cand / "Cargo.toml").is_file():
                priority = 0 if index_dir.name.startswith("index.crates.io-") else 1
                candidates.append((priority, cand))
    if candidates:
        candidates.sort(key=lambda item: (item[0], str(item[1])))
        return candidates[0][1]

    if not allow_download:
        raise FileNotFoundError(
            f"No cached upstream package for {crate}-{version} and --no-download set."
        )
    url = CRATES_IO_CDN_TEMPLATE.format(crate=crate, version=version)
    req = urllib.request.Request(url, headers={"User-Agent": "relay-desktop-vendor-governance"})
    with urlopen(req, timeout=60) as resp:
        data = resp.read()
    return extract_crate_archive(
        data, crate, version, root / "target" / "vendor-upstream" / f"{crate}-{version}"
    )


def tree_files(root: Path) -> set[str]:
    result: set[str] = set()
    for path in root.rglob("*"):
        if path.is_file():
            rel = path.relative_to(root).as_posix()
            if not is_cargo_meta(rel):
                result.add(rel)
    return result


def audit_crate(
    root: Path,
    crate: str,
    cargo_home: Path,
    lock_version: str | None,
    allow_download: bool = True,
) -> CrateAudit:
    vendor_dir = root / "vendor" / crate
    issues: list[str] = []
    if not (vendor_dir / "Cargo.toml").is_file():
        return CrateAudit(
            crate, "", [], [f"missing vendor manifest {vendor_dir / 'Cargo.toml'}"]
        )

    version = package_version(read_normalized(vendor_dir / "Cargo.toml"))
    if lock_version is not None and lock_version != version:
        issues.append(
            f"{crate}: vendor Cargo.toml version {version} != Cargo.lock version {lock_version}"
        )

    upstream_dir = resolve_upstream_dir(
        root, cargo_home, crate, version, allow_download=allow_download
    )
    upstream_version = package_version(read_normalized(upstream_dir / "Cargo.toml"))
    if upstream_version != version:
        issues.append(
            f"{crate}: upstream package version {upstream_version} != vendor {version}"
        )

    vendor_files = tree_files(vendor_dir)
    upstream_files = tree_files(upstream_dir)

    upstream_src = {rel for rel in upstream_files if rel.startswith("src/")}
    vendor_src = {rel for rel in vendor_files if rel.startswith("src/")}

    required = set(upstream_src) | {"Cargo.toml"}
    if "build.rs" in upstream_files:
        required.add("build.rs")

    for rel in sorted(required - vendor_files):
        issues.append(f"{crate}: missing required file in vendor: {rel}")
    for rel in sorted(vendor_src - upstream_src):
        issues.append(f"{crate}: extra untracked src file in vendor: {rel}")
    for rel in sorted(vendor_files - upstream_files):
        issues.append(f"{crate}: vendor file absent from upstream package: {rel}")

    diffs: list[FileDiff] = []
    for rel in sorted(vendor_files & upstream_files):
        vendor_text = read_normalized(vendor_dir / rel)
        upstream_text = read_normalized(upstream_dir / rel)
        if vendor_text != upstream_text:
            diffs.append(FileDiff(rel=rel, upstream=upstream_text, vendor=vendor_text))

    return CrateAudit(crate=crate, version=version, diffs=diffs, issues=issues)


def render_crate_patch(crate: str, diffs: list[FileDiff]) -> str:
    chunks: list[str] = []
    for item in sorted(diffs, key=lambda d: d.rel):
        git_rel = f"vendor/{crate}/{item.rel}"
        body = "".join(
            difflib.unified_diff(
                item.upstream.splitlines(keepends=True),
                item.vendor.splitlines(keepends=True),
                fromfile=f"a/{git_rel}",
                tofile=f"b/{git_rel}",
                n=3,
                lineterm="\n",
            )
        )
        chunks.append(f"diff --git a/{git_rel} b/{git_rel}\n{body}")
    return "".join(chunks)


def readme_modified_rs(readme_text: str, crate: str) -> set[str] | None:
    marker = f"## `{crate}`"
    idx = readme_text.find(marker)
    if idx == -1:
        return None
    rest = readme_text[idx + len(marker) :]
    next_h2 = rest.find("\n## ")
    section = rest if next_h2 == -1 else rest[:next_h2]
    return set(re.findall(r"`(src/[A-Za-z0-9_./-]+\.rs)`", section))


def check_readme_sync(root: Path, audits: list[CrateAudit]) -> list[str]:
    readme_path = root / "vendor" / "README.md"
    if not readme_path.is_file():
        return ["missing vendor/README.md"]
    readme_text = read_normalized(readme_path)
    issues: list[str] = []
    for audit in audits:
        listed = readme_modified_rs(readme_text, audit.crate)
        expected = {
            d.rel
            for d in audit.diffs
            if d.rel.startswith("src/") and d.rel.endswith(".rs")
        }
        if listed is None:
            issues.append(f"vendor/README.md has no `## `{audit.crate}`` section")
        elif listed != expected:
            missing = sorted(expected - listed)
            stale = sorted(listed - expected)
            if missing:
                issues.append(
                    f"vendor/README.md ({audit.crate}) missing patched files: {missing}"
                )
            if stale:
                issues.append(
                    f"vendor/README.md ({audit.crate}) lists non-patched src files: {stale}"
                )
    return issues


def run(root: Path, cargo_home: Path, update: bool, allow_download: bool = True) -> int:
    root = root.resolve()
    cargo_home = cargo_home.resolve()
    lock_path = root / "Cargo.lock"
    lock_text = read_normalized(lock_path) if lock_path.is_file() else None

    audits: list[CrateAudit] = []
    errors: list[str] = []
    for crate in PATCHED_CRATES:
        try:
            lock_version = (
                locked_patch_version(lock_text, crate) if lock_text is not None else None
            )
            audit = audit_crate(
                root, crate, cargo_home, lock_version, allow_download=allow_download
            )
        except (FileNotFoundError, ValueError, KeyError, urllib.error.URLError) as exc:
            errors.append(str(exc))
            continue
        audits.append(audit)
        errors.extend(audit.issues)

    if errors:
        for line in errors:
            print(f"ERROR: {line}", file=sys.stderr)
        return 1

    patches_dir = root / "vendor" / "patches"
    if update:
        patches_dir.mkdir(parents=True, exist_ok=True)
        for audit in audits:
            out_path = patches_dir / f"{audit.crate}.patch"
            out_path.write_text(
                render_crate_patch(audit.crate, audit.diffs),
                encoding="utf-8",
                newline="\n",
            )
            print(
                f"Wrote {out_path.relative_to(root).as_posix()} "
                f"({audit.crate} {audit.version}, {len(audit.diffs)} files)"
            )

    readme_issues = check_readme_sync(root, audits)
    for issue in readme_issues:
        print(f"ERROR: {issue}", file=sys.stderr)
    if readme_issues:
        return 1

    if not update:
        patch_errors: list[str] = []
        for audit in audits:
            patch_path = patches_dir / f"{audit.crate}.patch"
            expected = render_crate_patch(audit.crate, audit.diffs)
            if not patch_path.is_file():
                patch_errors.append(
                    f"missing {patch_path.relative_to(root).as_posix()} "
                    "(run `python scripts/verify_vendor_patches.py --update`)"
                )
                continue
            actual = read_normalized(patch_path)
            if actual != expected:
                patch_errors.append(
                    f"{patch_path.relative_to(root).as_posix()} is out of sync with "
                    f"vendor/{audit.crate} (run `--update` if the vendor edit was intentional)"
                )
        if patch_errors:
            for line in patch_errors:
                print(f"ERROR: {line}", file=sys.stderr)
            return 1

    for audit in audits:
        print(
            f"OK: {audit.crate} {audit.version} -> {len(audit.diffs)} patched files "
            f"({', '.join(d.rel for d in audit.diffs)})"
        )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="verify committed patches (default)")
    mode.add_argument("--update", action="store_true", help="regenerate patch files")
    parser.add_argument(
        "--no-download",
        action="store_true",
        help="never download from crates.io; require cached .crate or registry/src",
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="desktop/ directory (default: parent of scripts/)",
    )
    parser.add_argument(
        "--cargo-home",
        type=Path,
        default=Path(os.environ.get("CARGO_HOME", str(Path.home() / ".cargo"))),
        help="Cargo home containing registry/ (default: CARGO_HOME or ~/.cargo)",
    )
    args = parser.parse_args(argv)
    return run(
        args.root,
        args.cargo_home,
        update=args.update,
        allow_download=not args.no_download,
    )


if __name__ == "__main__":
    raise SystemExit(main())
