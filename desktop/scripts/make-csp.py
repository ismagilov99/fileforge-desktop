"""Derive a strict CSP from the real UI by hashing its inline script blocks.

  python scripts/make-csp.py            # print policy
  python scripts/make-csp.py --apply    # write app.security.csp

Fail-closed: inline event handlers or javascript: URLs abort generation.
style-src keeps 'unsafe-inline' because the UI sets style attributes dynamically;
CSP hashes do not cover attributes.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT_RE = re.compile(r"<script\b([^>]*)>(.*?)</script>", re.S | re.I)


def inline_script_hashes(html: str) -> list[str]:
    hashes = []
    for attrs, body in SCRIPT_RE.findall(html):
        if re.search(r"\bsrc\s*=", attrs, re.I) or not body.strip():
            continue
        digest = hashlib.sha256(body.encode("utf-8")).digest()
        hashes.append("'sha256-" + base64.b64encode(digest).decode("ascii") + "'")
    return hashes


def html_violations(html: str) -> list[str]:
    stripped = SCRIPT_RE.sub("", html)
    problems = []
    if re.search(r"\son[a-z]+\s*=", stripped, re.I):
        problems.append("inline event handler attribute found; hashes cannot authorise it")
    if re.search(r"javascript\s*:", stripped, re.I):
        problems.append("javascript: URL found in markup")
    return problems


def build_policy(hashes: list[str]) -> str:
    script_src = "'self' " + " ".join(hashes) if hashes else "'self'"
    return "; ".join([
        "default-src 'self'",
        f"script-src {script_src}",
        "style-src 'self' 'unsafe-inline'",
        "img-src 'self' data: blob:",
        "font-src 'self' data:",
        "connect-src 'self' ipc: http://ipc.localhost",
        "object-src 'none'",
        "base-uri 'self'",
        "frame-ancestors 'none'",
        "form-action 'none'",
    ])


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--apply", action="store_true")
    ap.add_argument("--source", type=Path, default=None)
    args = ap.parse_args()
    source = args.source
    if source is None:
        served = ROOT / "ui/index.html"
        source = served if served.is_file() else ROOT.parent / "prototype/fileforge.html"
    if not source.is_file():
        raise SystemExit(f"UI source not found: {source}")
    html = source.read_text(encoding="utf-8")
    problems = html_violations(html)
    if problems:
        print("CSP: BLOCKED")
        for item in problems:
            print("- " + item)
        return 1
    hashes = inline_script_hashes(html)
    policy = build_policy(hashes)
    print(f"source: {source}")
    print(f"inline script blocks hashed: {len(hashes)}")
    print(policy)
    if args.apply:
        config_path = ROOT / "app/tauri.conf.json"
        config = json.loads(config_path.read_text(encoding="utf-8"))
        config.setdefault("app", {}).setdefault("security", {})["csp"] = policy
        config_path.write_text(json.dumps(config, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print("applied to app/tauri.conf.json")
    print("NOTE: Tauri injects its own initialisation scripts; a real WebView run must")
    print("      confirm no CSP violation. Any edit to an inline block invalidates its hash.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())