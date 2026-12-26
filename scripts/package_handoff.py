#!/usr/bin/env python3
"""Build the three canonical FileForge handoff artifacts reproducibly.

The full-source Markdown is a separate artifact and is never copied into the
project ZIP. The project archive contains only managed repository files plus
MANIFEST.sha256. All ZIP entries are sorted and use a fixed timestamp.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import stat
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BACKLOG_ROOT = ROOT / "docs/desktop/complex-backlog"
BACKLOG_PREFIX = "FileForge_Complex_Backlog/"
FIXED_TIMESTAMP = (2026, 12, 23, 0, 0, 0)

# The script is executed from the scripts directory, so reuse the exact
# inventory definition used by the independent handoff verifier.
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts"))
from verify_handoff import managed_paths  # noqa: E402


def digest(path: Path) -> str:
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def write_backlog_sums() -> int:
    files = sorted(
        path for path in BACKLOG_ROOT.rglob("*")
        if path.is_file() and path.name != "SHA256SUMS.txt"
    )
    rows = []
    for path in files:
        relative = path.relative_to(BACKLOG_ROOT).as_posix()
        rows.append(f"{digest(path)}  {relative}  ({path.stat().st_size} bytes)")
    (BACKLOG_ROOT / "SHA256SUMS.txt").write_text("\n".join(rows) + "\n", encoding="utf-8", newline="")
    return len(files)


def zip_info(name: str, source: Path) -> zipfile.ZipInfo:
    info = zipfile.ZipInfo(name, date_time=FIXED_TIMESTAMP)
    info.compress_type = zipfile.ZIP_DEFLATED
    info.create_system = 3
    mode = stat.S_IMODE(source.stat().st_mode)
    info.external_attr = (stat.S_IFREG | mode) << 16
    return info


def write_zip(target: Path, entries: list[tuple[str, Path]]) -> None:
    temporary = target.with_name(target.name + ".tmp")
    try:
        with zipfile.ZipFile(temporary, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
            for archive_name, source in sorted(entries, key=lambda item: item[0]):
                archive.writestr(zip_info(archive_name, source), source.read_bytes(), compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
        os.replace(temporary, target)
    finally:
        if temporary.exists():
            temporary.unlink()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=ROOT.parent,
                        help="Output directory outside the canonical source tree (default: parent directory).")
    args = parser.parse_args()
    output = args.out_dir.resolve()
    if output == ROOT or ROOT in output.parents:
        parser.error("--out-dir must be outside the canonical project tree")
    output.mkdir(parents=True, exist_ok=True)

    project_zip = output / "FileForge_Desktop_CURRENT.zip"
    source_bundle = output / "FileForge_Desktop_FULL_SOURCE.md"
    backlog_zip = output / "FileForge_Complex_Backlog.zip"
    source_temp = output / "FileForge_Desktop_FULL_SOURCE.md.tmp"

    try:
        backlog_count = write_backlog_sums()
        subprocess.run(["node", str(ROOT / "scripts/generate-manifest.mjs")], cwd=ROOT, check=True)
        subprocess.run([sys.executable, str(ROOT / "scripts/verify_visual_assets.py")], cwd=ROOT, check=True)

        project_entries = [(relative, ROOT / relative) for relative in managed_paths()]
        manifest = ROOT / "MANIFEST.sha256"
        project_entries.append(("MANIFEST.sha256", manifest))
        write_zip(project_zip, project_entries)

        environment = os.environ.copy()
        environment["FILEFORGE_SOURCE_OUTPUT"] = str(source_temp)
        subprocess.run([sys.executable, str(ROOT / "scripts/generate_full_source.py")],
                       cwd=ROOT, env=environment, check=True)
        os.replace(source_temp, source_bundle)

        backlog_entries = [
            (BACKLOG_PREFIX + path.relative_to(BACKLOG_ROOT).as_posix(), path)
            for path in BACKLOG_ROOT.rglob("*") if path.is_file()
        ]
        write_zip(backlog_zip, backlog_entries)

        subprocess.run([
            sys.executable, str(ROOT / "scripts/verify_handoff.py"),
            "--project-zip", str(project_zip),
            "--source-bundle", str(source_bundle),
            "--backlog-zip", str(backlog_zip),
        ], cwd=ROOT, check=True)
        print("\nHANDOFF PACKAGING: PASS")
        print(f"  Project entries: {len(project_entries):,}")
        print(f"  Backlog entries: {len(backlog_entries):,} ({backlog_count:,} checksum-protected source files)")
        print(f"  Output directory: {output}")
        return 0
    except (OSError, subprocess.CalledProcessError, ValueError, zipfile.BadZipFile) as error:
        print(f"HANDOFF PACKAGING: FAIL — {error}", file=sys.stderr)
        return 1
    finally:
        if source_temp.exists():
            source_temp.unlink()


if __name__ == "__main__":
    raise SystemExit(main())
