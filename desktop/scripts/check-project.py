"""Project preflight. --release adds reproducibility/supply-chain gates."""
from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
IPC_SOURCES = {"ipc:", "http://ipc.localhost"}
SAVE_COMMANDS = ("save_begin", "save_chunk", "save_finish", "save_abort")
READ_COMMANDS = ("native_begin_read", "native_read_next", "native_end_read")


def csp_policy_errors(csp: object) -> list[str]:
    if not isinstance(csp, str) or not csp.strip():
        return ["CSP is null/empty; run scripts/make-csp.py against the real UI and apply it"]
    directives: dict[str, list[str]] = {}
    errors: list[str] = []
    for raw in csp.split(";"):
        tokens = raw.strip().split()
        if not tokens:
            continue
        name = tokens[0].lower()
        if name in directives:
            errors.append(f"CSP contains duplicate directive: {name}")
            continue
        directives[name] = [v.lower() for v in tokens[1:]]
    for required in ("default-src", "script-src", "object-src", "base-uri", "connect-src"):
        if required not in directives:
            errors.append(f"CSP missing required directive: {required}")
    for name, values in directives.items():
        if "*" in values:
            errors.append(f"CSP directive {name} contains wildcard source")
        for value in values:
            if value.startswith("http:") or value.startswith("http://"):
                if not (name == "connect-src" and value in IPC_SOURCES):
                    errors.append(f"CSP directive {name} contains insecure HTTP source: {value}")
    script = directives.get("script-src", directives.get("default-src", []))
    if "'unsafe-eval'" in script:
        errors.append("CSP script-src contains unsafe-eval")
    if "'unsafe-inline'" in script:
        errors.append("CSP script-src contains unsafe-inline; use sha256 hashes of real inline blocks")
    if "data:" in script or "blob:" in script:
        errors.append("CSP script-src must not allow data: or blob: scripts")
    if script != ["'self'"] and not any(v.startswith(("'sha256-", "'nonce-")) for v in script):
        errors.append("CSP script-src must be exactly 'self' or carry explicit hashes/nonces")
    if directives.get("object-src") != ["'none'"]:
        errors.append("CSP object-src must be exactly 'none'")
    if "'self'" not in directives.get("base-uri", []):
        errors.append("CSP base-uri must include 'self'")
    if "'self'" not in directives.get("connect-src", []):
        errors.append("CSP connect-src must include 'self'")
    return errors


def streaming_contract_errors(app_lib: str, bridge: str) -> list[str]:
    errors: list[str] = []
    handler = app_lib.split("generate_handler!", 1)[-1]
    for command in SAVE_COMMANDS + ("recovery_reconcile",):
        if f"fn {command}" not in app_lib:
            errors.append(f"streaming/reconcile command missing: {command}")
        if command not in handler:
            errors.append(f"invoke_handler does not register: {command}")
    for command in SAVE_COMMANDS:
        if command not in bridge:
            errors.append(f"desktop bridge does not use streaming save API: {command}")
    if "SaveSessions::default()" not in app_lib:
        errors.append("Tauri app does not manage SaveSessions")
    if "MAX_SAVE_SESSIONS" not in app_lib:
        errors.append("streaming save sessions must be bounded")
    if "fn native_save" in app_lib or "MAX_NATIVE_SAVE" in bridge:
        errors.append("legacy 32 MiB base64 native_save must be replaced by streaming save")
    return errors


def read_contract_errors(app_lib: str, fs_commands: str, bridge: str) -> list[str]:
    errors: list[str] = []
    for command in READ_COMMANDS:
        if command not in fs_commands:
            errors.append(f"filesystem command implementation missing: {command}")
        if command not in app_lib:
            errors.append(f"Tauri invoke_handler missing: {command}")
        if command not in bridge:
            errors.append(f"desktop bridge does not use persistent read API: {command}")
    if "ReadSessions::default()" not in app_lib:
        errors.append("Tauri app does not manage ReadSessions")
    for source, label in ((app_lib, "app"), (fs_commands, "fs_commands"), (bridge, "bridge")):
        if "native_read_chunk" in source:
            errors.append(f"legacy path-per-chunk API must not be used ({label})")
        if "fn native_shred" in source:
            errors.append(f"destructive path-based shred must stay disabled ({label})")
    if "open_granted_read" not in app_lib:
        errors.append("native_hash must open one picker-granted handle")
    if "fetch_update" in fs_commands:
        errors.append("deprecated fetch_update must be replaced by compare_exchange loop")
    return errors


def reconcile_contract_errors(app_lib: str, core: str) -> list[str]:
    errors: list[str] = []
    start = app_lib.find("fn recovery_reconcile")
    if start < 0:
        return ["recovery_reconcile command missing"]
    body = app_lib[start:]
    if "confirm: bool" not in body:
        errors.append("reconcile must take an explicit confirm flag (dry-run by default)")
    if "target.exists()" not in body:
        errors.append("reconcile must refuse deletion when the target exists")
    if "Broker::open_existing" not in body:
        errors.append("reconcile must open staging read-only, never create directories")
    if "valid_stage_id" not in body:
        errors.append("reconcile must validate staging identity against the operation id")
    for marker in ("pub fn open_existing", "pub fn create_stage", "pub struct StreamHash"):
        if marker not in core:
            errors.append(f"ff-core missing streaming primitive: {marker}")
    return errors


def release_bundle_errors(config: dict) -> list[str]:
    """Гейты установщика. Проверяются только в режиме --release."""
    errors: list[str] = []
    bundle = config.get("bundle") or {}
    if bundle.get("active") is not True:
        errors.append("bundle.active must be true for a release build")
    targets = bundle.get("targets") or []
    if not isinstance(targets, list):
        errors.append("bundle.targets must be a list")
        targets = []
    for required in ("nsis", "msi"):
        if required not in targets:
            errors.append(f"bundle.targets must include {required}")
    icons = bundle.get("icon") or []
    if not isinstance(icons, list) or len(icons) < 4:
        errors.append("bundle.icon must list at least 4 verified icons")
    if bundle.get("createUpdaterArtifacts"):
        errors.append("createUpdaterArtifacts must stay disabled: updater is not implemented")
    if (config.get("plugins") or {}).get("updater") is not None:
        errors.append("plugins.updater must be absent: updater is not implemented")
    windows = bundle.get("windows") or {}
    if not (windows.get("webviewInstallMode") or {}).get("type"):
        errors.append("bundle.windows.webviewInstallMode.type must be explicit")
    return errors


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--release", action="store_true")
    ap.add_argument("--tag", default="")
    args = ap.parse_args()
    errors: list[str] = []

    for rel in ("Cargo.lock", "package-lock.json", "app/tauri.conf.json", "app/Cargo.toml",
                "package.json", "ui/ff_bridge.js", "ui/ff_android.js", "scripts/make-csp.py"):
        if not (ROOT / rel).is_file():
            errors.append(f"required file missing: {rel}")

    try:
        config = json.loads((ROOT / "app/tauri.conf.json").read_text(encoding="utf-8"))
        pkg = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))
        cargo = (ROOT / "app/Cargo.toml").read_text(encoding="utf-8")
        match = re.search(r'(?ms)^\[package\]\s+.*?^version\s*=\s*"([^"]+)"', cargo)
        versions = {"tauri.conf.json": str(config.get("version", "")),
                    "package.json": str(pkg.get("version", "")),
                    "app/Cargo.toml": match.group(1) if match else ""}
        if len(set(versions.values())) != 1 or not next(iter(versions.values()), ""):
            errors.append("product version mismatch: " + repr(versions))
        if args.tag and next(iter(versions.values()), "") != args.tag.removeprefix("v"):
            errors.append(f"product version does not match tag {args.tag}: {versions}")
        errors.extend(csp_policy_errors(config.get("app", {}).get("security", {}).get("csp")))
    except Exception as exc:
        errors.append(f"version/CSP evaluation failed: {exc}")

    if not (ROOT.parent / "prototype/fileforge.html").is_file():
        errors.append("prototype/fileforge.html is missing; UI build source cannot be reproduced")

    try:
        app_lib = (ROOT / "app/src/lib.rs").read_text(encoding="utf-8")
        fs_commands = (ROOT / "app/src/fs_commands.rs").read_text(encoding="utf-8")
        core = (ROOT / "crates/ff-core/src/lib.rs").read_text(encoding="utf-8")
        bridge = (ROOT / "ui/ff_bridge.js").read_text(encoding="utf-8")
        errors.extend(streaming_contract_errors(app_lib, bridge))
        errors.extend(read_contract_errors(app_lib, fs_commands, bridge))
        errors.extend(reconcile_contract_errors(app_lib, core))
    except Exception as exc:
        errors.append(f"cannot evaluate source contracts: {exc}")

    if args.release:
        try:
            release_config = json.loads((ROOT / "app/tauri.conf.json").read_text(encoding="utf-8"))
            errors.extend(release_bundle_errors(release_config))
        except Exception as exc:
            errors.append(f"cannot evaluate release bundle: {exc}")
        toolchain = (ROOT / "rust-toolchain.toml").read_text(encoding="utf-8") if (ROOT / "rust-toolchain.toml").exists() else ""
        if not re.search(r'(?m)^channel\s*=\s*"1\.\d+\.\d+"\s*$', toolchain):
            errors.append("rust-toolchain.toml must pin an exact tested Rust version before release")
        node_file = ROOT / ".node-version"
        node_version = node_file.read_text(encoding="utf-8").strip() if node_file.is_file() else ""
        if not re.fullmatch(r"\d+\.\d+\.\d+", node_version):
            errors.append("desktop/.node-version must contain an exact tested Node x.y.z version")
        for workflow in (ROOT.parent / ".github/workflows").glob("*.yml"):
            for number, line in enumerate(workflow.read_text(encoding="utf-8").splitlines(), 1):
                match = re.search(r"\buses:\s*[^\s]+@([^\s#]+)", line)
                if match and not re.fullmatch(r"[0-9a-fA-F]{40}", match.group(1)):
                    errors.append(f"un-pinned GitHub Action {workflow.name}:{number} ({match.group(1)})")
        if not args.tag:
            errors.append("--tag is mandatory in release mode")

    if errors:
        print("PREFLIGHT: BLOCKED")
        for item in errors:
            print("- " + item)
        return 1
    print("PREFLIGHT: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())