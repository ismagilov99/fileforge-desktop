#!/usr/bin/env python3
"""Build a complete Markdown source inventory for FileForge.

Every UTF-8 text file is embedded verbatim as a fenced block. Binary files are
listed with SHA-256 and size; the ZIP handoff carries their exact bytes.
"""
from __future__ import annotations

import hashlib
import os
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUTPUT = ROOT.parent / 'FileForge_Desktop_FULL_SOURCE.md'
OUTPUT = Path(os.environ.get('FILEFORGE_SOURCE_OUTPUT', DEFAULT_OUTPUT)).resolve()
EXCLUDED_DIRS = {
    '.git', 'node_modules', 'dist', 'dist-desktop', 'target', 'coverage',
    'playwright-report', 'test-results', '.cache', '.pytest_cache', '__pycache__', '.vite',
}
EXCLUDED_NAMES = {'.DS_Store'}
MAX_EMBED_BYTES = 16 * 1024 * 1024
LANGUAGES = {
    '.ts': 'typescript', '.tsx': 'tsx', '.js': 'javascript', '.mjs': 'javascript',
    '.cjs': 'javascript', '.json': 'json', '.toml': 'toml', '.rs': 'rust',
    '.py': 'python', '.ps1': 'powershell', '.css': 'css', '.html': 'html',
    '.yml': 'yaml', '.yaml': 'yaml', '.csv': 'csv', '.md': 'markdown',
    '.sh': 'bash', '.sql': 'sql', '.xml': 'xml', '.svg': 'xml',
}


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def walk_files() -> list[Path]:
    result: list[Path] = []
    for current, dirs, names in os.walk(ROOT):
        dirs[:] = sorted(d for d in dirs if d not in EXCLUDED_DIRS)
        base = Path(current)
        for name in sorted(names):
            if name in EXCLUDED_NAMES or name.endswith('.pyc'):
                continue
            path = base / name
            if path.is_symlink():
                raise RuntimeError(f'source bundle does not allow symlinks: {path.relative_to(ROOT)}')
            if path.is_file() and path.resolve() != OUTPUT:
                result.append(path)
    return sorted(result, key=lambda p: p.relative_to(ROOT).as_posix())


def choose_fence(content: str) -> str:
    runs = [len(m.group(0)) for m in re.finditer(r'`+', content)]
    return '`' * max(4, (max(runs) + 1) if runs else 4)


def main() -> None:
    files = walk_files()
    text_files: list[tuple[str, bytes, str]] = []
    binary_files: list[tuple[str, int, str]] = []
    for path in files:
        raw = path.read_bytes()
        relative = path.relative_to(ROOT).as_posix()
        try:
            if len(raw) > MAX_EMBED_BYTES or b'\x00' in raw:
                raise UnicodeDecodeError('utf-8', raw[:1], 0, 1, 'binary/oversized')
            decoded = raw.decode('utf-8')
            text_files.append((relative, raw, decoded))
        except UnicodeDecodeError:
            binary_files.append((relative, len(raw), sha256(raw)))

    lines: list[str] = [
        '# FileForge 5.5.2 — complete integrated source bundle',
        '',
        'Generated from the integrated repository. Every included UTF-8 text file is embedded in full. Binary assets are enumerated with exact size and SHA-256 and are carried byte-for-byte in the companion ZIP package.',
        '',
        f'- Repository files scanned: **{len(files)}**',
        f'- Full text files embedded: **{len(text_files)}**',
        f'- Binary/oversized files listed: **{len(binary_files)}**',
        f'- Repository root: `{ROOT.name}/`',
        '',
        '## Contents',
        '',
    ]
    for relative, _raw, _decoded in text_files:
        lines.append(f'- `{relative}`')
    lines.extend(['', '---', '', '## Full text sources', ''])

    for relative, _raw, decoded in text_files:
        suffix = Path(relative).suffix.lower()
        language = LANGUAGES.get(suffix, 'text')
        fence = choose_fence(decoded)
        has_final_newline = decoded.endswith('\n')
        # The Markdown fence must begin on its own line. Joining below supplies
        # exactly one separator LF. Remove one source terminal LF first so the
        # generated code block does not gain an extra trailing blank line.
        embedded = decoded[:-1] if has_final_newline else decoded
        lines.extend([
            f'### `{relative}`',
            '',
            f'- Original EOF newline: `{"yes" if has_final_newline else "no"}`',
            '',
            f'{fence}{language}',
            embedded,
            fence,
            '',
        ])

    lines.extend([
        '---', '',
        '## Binary and non-embedded files', '',
        '| Path | Bytes | SHA-256 |', '|---|---:|---|',
    ])
    for relative, size, digest in binary_files:
        lines.append(f'| `{relative}` | {size} | `{digest}` |')
    lines.extend([
        '',
        'The companion ZIP is the authoritative byte-for-byte carrier for these binary assets. This Markdown file is the complete text-source/documentation view; it is not a substitute for preserving the ZIP contents.',
        '',
    ])
    OUTPUT.write_text('\n'.join(lines), encoding='utf-8', newline='')
    print(f'Wrote {OUTPUT}: {len(text_files)} text files, {len(binary_files)} binary/oversized files, {len(files)} repository files scanned.')


if __name__ == '__main__':
    main()
