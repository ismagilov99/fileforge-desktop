#!/usr/bin/env python3
"""Verify that all three FileForge handoff artifacts match the canonical tree.

This is a release-packaging integrity check, not an application build or a
Windows security/runtime acceptance test. It uses only the Python standard
library so it can run in restricted/offline environments.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import re
import subprocess
import sys
import stat
import tempfile
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / 'MANIFEST.sha256'
BACKLOG_ROOT = ROOT / 'docs/desktop/complex-backlog'
BACKLOG_PREFIX = 'FileForge_Complex_Backlog/'
EXCLUDED_DIRS = {
    '.git', 'node_modules', 'dist', 'dist-desktop', 'target', 'coverage',
    'playwright-report', 'test-results', '.cache', '.pytest_cache', '__pycache__', '.vite',
}
EXCLUDED_FILES = {'MANIFEST.sha256', '.DS_Store'}
EXPECTED_ASSETS = {
    'public/visual-references/01_Warm_Sand.webp': (
        83038, 'ccfc3ed7b4c69af06cb1f0f1db8a921c6b2a8faf65730a9dd3e62f8c5b0fa0df'),
    'public/visual-references/02_Obsidian.webp': (
        90398, '8d99c2dd096d1d95e0f17ccf56c0b4c0880c1ff466b8a0b670c01ab5a3b7e9cc'),
    'public/visual-references/03_Orbital.webp': (
        107032, '0f603fd8de04a5f6e94b6d3faee621fb9fc158436a7a16dc404ae2601450bac9'),
    'public/visual-references/04_FileForge_Orbital_Refractive_Catalyst_Logo.webp': (
        82468, '59f2b8315f169e85a70c1e89e89e9cce9910d5c2c15182f8780f69e5c44224fa'),
}


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def file_digest(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def managed_paths() -> list[str]:
    result: list[str] = []
    for current, dirs, names in os.walk(ROOT, followlinks=False):
        base = Path(current)
        kept_dirs: list[str] = []
        for name in sorted(dirs):
            if name in EXCLUDED_DIRS:
                continue
            path = base / name
            if path.is_symlink():
                raise ValueError(f'project package does not allow symlink directories: {path.relative_to(ROOT)}')
            kept_dirs.append(name)
        dirs[:] = kept_dirs
        for name in sorted(names):
            if name in EXCLUDED_FILES or name.endswith('.pyc'):
                continue
            path = base / name
            if path.is_symlink():
                raise ValueError(f'project package does not allow symlink files: {path.relative_to(ROOT)}')
            if path.is_file():
                result.append(path.relative_to(ROOT).as_posix())
    return sorted(result)


def parse_manifest() -> dict[str, str]:
    rows: dict[str, str] = {}
    lines = MANIFEST.read_text(encoding='utf-8').splitlines()
    for number, line in enumerate(lines, start=1):
        match = re.fullmatch(r'([0-9a-f]{64})  (.+)', line)
        if not match:
            raise ValueError(f'MANIFEST.sha256 line {number} is malformed')
        digest, raw_path = match.groups()
        path = PurePosixPath(raw_path)
        if path.is_absolute() or '..' in path.parts or '\\' in raw_path or raw_path in rows:
            raise ValueError(f'MANIFEST.sha256 line {number} has an unsafe/duplicate path')
        rows[raw_path] = digest
    if list(rows) != sorted(rows):
        raise ValueError('MANIFEST.sha256 entries are not in canonical lexical order')
    return rows


def verify_manifest() -> int:
    expected = parse_manifest()
    actual_paths = managed_paths()
    if set(expected) != set(actual_paths):
        missing = sorted(set(actual_paths) - set(expected))
        stale = sorted(set(expected) - set(actual_paths))
        raise ValueError(f'manifest inventory mismatch; unlisted={missing[:8]}, stale={stale[:8]}')
    for relative in actual_paths:
        path = ROOT / relative
        actual = file_digest(path)
        if actual != expected[relative]:
            raise ValueError(f'manifest SHA-256 mismatch: {relative}')
    return len(actual_paths)


def verify_visual_assets() -> int:
    for relative, (expected_size, expected_hash) in EXPECTED_ASSETS.items():
        path = ROOT / relative
        if not path.is_file():
            raise ValueError(f'original visual asset is missing: {relative}')
        size = path.stat().st_size
        digest = file_digest(path)
        if size != expected_size or digest != expected_hash:
            raise ValueError(f'original visual asset fingerprint mismatch: {relative}')
    subprocess.run(
        [sys.executable, str(ROOT / 'scripts/verify_visual_assets.py')],
        cwd=ROOT, check=True,
    )
    return len(EXPECTED_ASSETS)


def verify_project_zip(archive_path: Path) -> tuple[int, int]:
    with zipfile.ZipFile(archive_path) as archive:
        bad = archive.testzip()
        if bad is not None:
            raise ValueError(f'project ZIP CRC failure: {bad}')
        infos = [info for info in archive.infolist() if not info.is_dir()]
        names = [info.filename for info in infos]
        if len(names) != len(set(names)):
            raise ValueError('project ZIP contains duplicate file entries')
        if names != sorted(names):
            raise ValueError('project ZIP entries are not in canonical lexical order')
        for info in infos:
            path = PurePosixPath(info.filename)
            if path.is_absolute() or '..' in path.parts or '\\' in info.filename or not path.parts:
                raise ValueError(f'project ZIP contains an unsafe path: {info.filename}')
            if info.date_time != (2026, 12, 23, 0, 0, 0) or info.compress_type != zipfile.ZIP_DEFLATED or info.create_system != 3:
                raise ValueError(f'project ZIP metadata is not canonical: {info.filename}')
        actual = set(names)
        expected = set(managed_paths()) | {'MANIFEST.sha256'}
        if actual != expected:
            raise ValueError(
                f'project ZIP inventory mismatch; missing={sorted(expected-actual)[:8]}, '
                f'extra={sorted(actual-expected)[:8]}')
        for relative in sorted(expected):
            source = ROOT / relative
            archived = archive.read(relative)
            if archived != source.read_bytes():
                raise ValueError(f'project ZIP file differs from canonical tree: {relative}')
            info = archive.getinfo(relative)
            archived_mode = (info.external_attr >> 16) & 0o7777
            if archived_mode != stat.S_IMODE(source.stat().st_mode):
                raise ValueError(f'project ZIP file mode differs from canonical tree: {relative}')
        return len(names), archive_path.stat().st_size


def verify_source_bundle(bundle_path: Path) -> int:
    # Re-run the canonical generator to a temporary path and compare byte-for-byte.
    # This proves the delivered Markdown bundle is current, not merely parseable.
    with tempfile.TemporaryDirectory(prefix='fileforge-source-check-') as temporary:
        generated = Path(temporary) / 'FileForge_Desktop_FULL_SOURCE.generated.md'
        environment = os.environ.copy()
        environment['FILEFORGE_SOURCE_OUTPUT'] = str(generated)
        subprocess.run(
            [sys.executable, str(ROOT / 'scripts/generate_full_source.py')],
            cwd=ROOT, env=environment, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            text=True,
        )
        if not generated.is_file():
            raise ValueError('source bundle generator did not create its output')
        if generated.read_bytes() != bundle_path.read_bytes():
            raise ValueError('delivered full source Markdown differs from a fresh canonical generation')
        content = generated.read_bytes()
    return len(content)


def verify_backlog_sums() -> int:
    sums_path = BACKLOG_ROOT / 'SHA256SUMS.txt'
    rows = sums_path.read_text(encoding='utf-8').splitlines()
    seen: set[str] = set()
    ordered_paths: list[str] = []
    for number, line in enumerate(rows, start=1):
        match = re.fullmatch(r'([0-9a-f]{64})  (.+)  \((\d+) bytes\)', line)
        if not match:
            raise ValueError(f'backlog SHA256SUMS line {number} is malformed')
        digest, relative, size_text = match.groups()
        path = PurePosixPath(relative)
        if path.is_absolute() or '..' in path.parts or '\\' in relative or relative in seen:
            raise ValueError(f'backlog SHA256SUMS line {number} has an unsafe/duplicate path')
        seen.add(relative)
        ordered_paths.append(relative)
        source = BACKLOG_ROOT / Path(*path.parts)
        if not source.is_file():
            raise ValueError(f'backlog checksum references a missing file: {relative}')
        if source.stat().st_size != int(size_text) or file_digest(source) != digest:
            raise ValueError(f'backlog SHA-256/size mismatch: {relative}')
    if ordered_paths != sorted(ordered_paths):
        raise ValueError('backlog SHA256SUMS entries are not in canonical lexical order')
    actual = {
        path.relative_to(BACKLOG_ROOT).as_posix()
        for path in BACKLOG_ROOT.rglob('*')
        if path.is_file() and path != sums_path
    }
    if seen != actual:
        raise ValueError(
            f'backlog checksum inventory mismatch; unlisted={sorted(actual-seen)[:8]}, '
            f'stale={sorted(seen-actual)[:8]}')
    return len(seen)


def verify_backlog_zip(archive_path: Path) -> tuple[int, int]:
    with zipfile.ZipFile(archive_path) as archive:
        bad = archive.testzip()
        if bad is not None:
            raise ValueError(f'backlog ZIP CRC failure: {bad}')
        infos = [info for info in archive.infolist() if not info.is_dir()]
        entries = [info.filename for info in infos]
        if entries != sorted(entries):
            raise ValueError('backlog ZIP entries are not in canonical lexical order')
        for info in infos:
            if info.date_time != (2026, 12, 23, 0, 0, 0) or info.compress_type != zipfile.ZIP_DEFLATED or info.create_system != 3:
                raise ValueError(f'backlog ZIP metadata is not canonical: {info.filename}')
        mapped: dict[str, str] = {}
        for name in entries:
            if not name.startswith(BACKLOG_PREFIX):
                raise ValueError(f'backlog ZIP has an unexpected root entry: {name}')
            relative = name[len(BACKLOG_PREFIX):]
            if not relative or relative in mapped:
                raise ValueError(f'backlog ZIP contains an empty/duplicate path: {name}')
            if '..' in PurePosixPath(relative).parts or '\\' in relative:
                raise ValueError(f'backlog ZIP contains an unsafe path: {name}')
            mapped[relative] = name
        expected = {
            path.relative_to(BACKLOG_ROOT).as_posix()
            for path in BACKLOG_ROOT.rglob('*') if path.is_file()
        }
        if set(mapped) != expected:
            raise ValueError(
                f'backlog ZIP inventory mismatch; missing={sorted(expected-set(mapped))[:8]}, '
                f'extra={sorted(set(mapped)-expected)[:8]}')
        for relative, archive_name in mapped.items():
            if archive.read(archive_name) != (BACKLOG_ROOT / Path(*PurePosixPath(relative).parts)).read_bytes():
                raise ValueError(f'backlog ZIP differs from embedded backlog: {relative}')
        return len(entries), archive_path.stat().st_size


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--project-zip', type=Path, required=True)
    parser.add_argument('--source-bundle', type=Path, required=True)
    parser.add_argument('--backlog-zip', type=Path, required=True)
    args = parser.parse_args()
    for label, path in (
        ('project ZIP', args.project_zip),
        ('full source Markdown', args.source_bundle),
        ('complex backlog ZIP', args.backlog_zip),
    ):
        if not path.is_file():
            parser.error(f'{label} does not exist: {path}')

    try:
        manifest_count = verify_manifest()
        asset_count = verify_visual_assets()
        project_count, project_size = verify_project_zip(args.project_zip)
        source_size = verify_source_bundle(args.source_bundle)
        backlog_sum_count = verify_backlog_sums()
        backlog_count, backlog_size = verify_backlog_zip(args.backlog_zip)
    except (OSError, ValueError, zipfile.BadZipFile, subprocess.CalledProcessError) as error:
        print(f'HANDOFF VERIFY: FAIL — {error}', file=sys.stderr)
        return 1

    print(f'HANDOFF VERIFY: PASS')
    print(f'  Manifest: {manifest_count} managed files, all SHA-256 verified')
    print(f'  Original visual assets: {asset_count}/4 size+SHA-256 verified')
    print(f'  Project ZIP: {project_count} files, {project_size:,} bytes, CRC+byte parity PASS')
    print(f'  Full source Markdown: fresh-generator parity PASS, {source_size:,} bytes')
    print(f'  Embedded backlog: {backlog_sum_count} files SHA256SUMS verified')
    print(f'  Standalone backlog ZIP: {backlog_count} files, {backlog_size:,} bytes, CRC+byte parity PASS')
    print('  Note: packaging integrity does not imply Rust compilation, Windows runtime, or release acceptance.')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
