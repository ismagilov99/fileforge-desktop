#!/usr/bin/env python3
"""Reproducible static checks available without Rust/Android toolchains.

Does NOT compile Rust/Tauri/Kotlin and does NOT produce an installer.
"""
from __future__ import annotations

import ast
import json
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

DESKTOP = Path(__file__).resolve().parents[1]
PROJECT = DESKTOP.parent
EXCLUDED = {"node_modules", "target", "gen", ".git", "__pycache__", "dist"}


def excluded(path: Path) -> bool:
    return any(part in EXCLUDED for part in path.parts)


def run(command: list[str], cwd: Path = DESKTOP) -> None:
    print("\n$", " ".join(command), flush=True)
    completed = subprocess.run(command, cwd=cwd, check=False)
    if completed.returncode != 0:
        raise SystemExit(completed.returncode)


def main() -> int:
    if sys.version_info < (3, 11):
        raise SystemExit("Python 3.11+ is required (tomllib)")
    run([sys.executable, "-m", "unittest", "-v",
         "scripts.test_project_preflight", "scripts.test_streaming_contracts",
         "scripts.test_release_tools"])
    node = shutil.which("node")
    if not node:
        raise SystemExit("Node.js is required for bridge contract and JS syntax checks")
    run([node, "tests/bridge-contract.mjs"])

    counts = {"json": 0, "toml": 0, "python": 0, "javascript": 0, "yaml": 0}
    for path in sorted(PROJECT.rglob("*.json")):
        if excluded(path):
            continue
        json.loads(path.read_text(encoding="utf-8-sig"))
        counts["json"] += 1
    for path in sorted(PROJECT.rglob("*.toml")):
        if excluded(path):
            continue
        tomllib.loads(path.read_text(encoding="utf-8"))
        counts["toml"] += 1
    for path in sorted(PROJECT.rglob("*.py")):
        if excluded(path):
            continue
        ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
        counts["python"] += 1
    for path in sorted([*PROJECT.rglob("*.js"), *PROJECT.rglob("*.mjs")]):
        if excluded(path):
            continue
        run([node, "--check", str(path)])
        counts["javascript"] += 1
    try:
        import yaml  # type: ignore[import-not-found]
    except ImportError:
        print("YAML parser unavailable: YAML validation SKIPPED")
    else:
        for path in sorted([*PROJECT.rglob("*.yml"), *PROJECT.rglob("*.yaml")]):
            if excluded(path):
                continue
            yaml.safe_load(path.read_text(encoding="utf-8"))
            counts["yaml"] += 1

    print("\nSTATIC AUDIT PASS:", json.dumps(counts, ensure_ascii=False, sort_keys=True))
    print("LIMITATION: Rust/Tauri/Kotlin compilation and device runtime are NOT RUN here.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())