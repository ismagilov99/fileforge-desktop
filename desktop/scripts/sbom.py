"""CycloneDX 1.5 SBOM из Cargo.lock и package-lock.json.

Честная область покрытия: только cargo + npm. Android Gradle не собирается,
поэтому его зависимости не выдумываются. Граф зависимостей не разрешается —
плоский перечень компонентов, что явно записано в metadata.properties.
"""
from __future__ import annotations

import argparse
import json
import tomllib
import uuid
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def cargo_components(lock: dict) -> list[dict]:
    components = []
    for package in lock.get("package", []):
        name = package.get("name")
        version = package.get("version")
        if not name or not version:
            continue
        purl = f"pkg:cargo/{name}@{version}"
        component = {
            "type": "library",
            "bom-ref": purl,
            "name": name,
            "version": version,
            "purl": purl,
            "scope": "required",
        }
        if "source" not in package:
            component["properties"] = [{"name": "ff:local", "value": "true"}]
        components.append(component)
    return components


def npm_components(lock: dict) -> list[dict]:
    components = []
    for key, meta in lock.get("packages", {}).items():
        if not key.startswith("node_modules/"):
            continue
        version = meta.get("version")
        if not version:
            continue
        name = key.split("node_modules/")[-1]
        if not name:
            continue
        # purl требует %40 для ведущего @ скоупа; разделитель / сохраняется.
        encoded = name.replace("@", "%40", 1) if name.startswith("@") else name
        purl = f"pkg:npm/{encoded}@{version}"
        components.append({
            "type": "library",
            "bom-ref": purl,
            "name": name,
            "version": version,
            "purl": purl,
            "scope": "optional" if meta.get("dev") else "required",
        })
    return components


def merge(components: list[dict]) -> list[dict]:
    by_purl: dict[str, dict] = {}
    for component in components:
        existing = by_purl.get(component["purl"])
        if existing is None:
            by_purl[component["purl"]] = component
        elif existing.get("scope") == "optional" and component.get("scope") == "required":
            by_purl[component["purl"]] = component
    return [by_purl[key] for key in sorted(by_purl)]


def build(product_name: str, product_version: str, components: list[dict]) -> dict:
    root_purl = f"pkg:generic/{product_name.lower()}@{product_version}"
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{uuid.uuid4()}",
        "version": 1,
        "metadata": {
            "timestamp": datetime.now(timezone.utc).isoformat(timespec="seconds").replace("+00:00", "Z"),
            "tools": [{"vendor": "FileForge", "name": "sbom.py", "version": "1.0"}],
            "component": {
                "type": "application",
                "bom-ref": root_purl,
                "name": product_name,
                "version": product_version,
                "purl": root_purl,
            },
            "properties": [
                {"name": "ff:sbom:scope", "value": "cargo+npm lockfiles only"},
                {"name": "ff:sbom:excluded", "value": "Android Gradle dependencies (module not built)"},
                {"name": "ff:sbom:graph", "value": "dependency graph not resolved; flat component inventory"},
            ],
        },
        "components": components,
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    cargo_lock = ROOT / "Cargo.lock"
    npm_lock = ROOT / "package-lock.json"
    config_path = ROOT / "app/tauri.conf.json"
    for path in (cargo_lock, npm_lock, config_path):
        if not path.is_file():
            raise SystemExit(f"required input missing: {path}")

    config = json.loads(config_path.read_text(encoding="utf-8"))
    version = str(config.get("version", ""))
    name = str(config.get("productName", ""))
    if not version or not name:
        raise SystemExit("tauri.conf.json must define productName and version")

    cargo = cargo_components(tomllib.loads(cargo_lock.read_text(encoding="utf-8")))
    npm = npm_components(json.loads(npm_lock.read_text(encoding="utf-8")))
    if not cargo:
        raise SystemExit("Cargo.lock produced zero components")
    if not npm:
        raise SystemExit("package-lock.json produced zero components")

    document = build(name, version, merge(cargo + npm))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"SBOM OK: {args.out} | cargo={len(cargo)} npm={len(npm)} total={len(document['components'])}")
    print("SCOPE: Android Gradle excluded; dependency graph not resolved.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())