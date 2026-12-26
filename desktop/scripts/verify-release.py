"""Верификатор релиза: точный inventory, SHA-256, SBOM, версии, отсутствие updater.

Не проверяет Authenticode (подпись не реализована) и не запускает установщик.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

CHUNK = 1024 * 1024
SEMVER = re.compile(r"^v(\d+\.\d+\.\d+)$")
UUID_URN = re.compile(r"^urn:uuid:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
REPARSE = 0x400


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        while True:
            block = handle.read(CHUNK)
            if not block:
                break
            digest.update(block)
    return digest.hexdigest()


def is_reparse_or_link(path: Path) -> bool:
    try:
        stat = path.lstat()
    except OSError:
        return False
    if path.is_symlink():
        return True
    return bool(getattr(stat, "st_file_attributes", 0) & REPARSE)


def link_check_chain(absolute: Path, anchor: Path | None) -> list[Path]:
    """Объект и родители СТРОГО НИЖЕ доверенного anchor.

    Обход до корня диска давал ложные отказы на профилях Windows, где
    Documents/OneDrive являются junction выше каталога проекта.
    """
    chain = [absolute]
    if anchor is None:
        return chain
    anchor_abs = Path(os.path.abspath(anchor))
    current = absolute
    while current.parent != current:
        parent = current.parent
        if parent == anchor_abs:
            break
        if parent != anchor_abs and anchor_abs not in parent.parents:
            break
        chain.append(parent)
        current = parent
    return chain


def ensure_no_link_path(path: Path, label: str, *, must_exist: bool = True,
                        anchor: Path | None = None) -> list[str]:
    errors = []
    absolute = Path(os.path.abspath(path))
    for item in link_check_chain(absolute, anchor):
        if is_reparse_or_link(item):
            errors.append(f"{label}: путь содержит symlink/reparse point: {item}")
    if must_exist and not absolute.exists():
        errors.append(f"{label}: не существует: {absolute}")
    return errors


def parse_sums(text: str) -> tuple[list[tuple[str, str]], list[str]]:
    entries: list[tuple[str, str]] = []
    errors: list[str] = []
    seen: set[str] = set()
    for number, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            errors.append(f"SHA256SUMS:{number}: ожидается '<hex>  <relative path>'")
            continue
        digest, relative = parts[0].strip(), parts[1].strip().replace("\\", "/")
        if not re.fullmatch(r"[0-9a-fA-F]{64}", digest):
            errors.append(f"SHA256SUMS:{number}: неверный SHA-256")
            continue
        if not relative or relative.startswith("/") or re.match(r"^[A-Za-z]:", relative):
            errors.append(f"SHA256SUMS:{number}: путь должен быть относительным: {relative}")
            continue
        if ".." in Path(relative).parts:
            errors.append(f"SHA256SUMS:{number}: обход каталога запрещён: {relative}")
            continue
        if relative in seen:
            errors.append(f"SHA256SUMS:{number}: дубликат пути: {relative}")
            continue
        seen.add(relative)
        entries.append((digest.lower(), relative))
    if not entries and not errors:
        errors.append("SHA256SUMS: манифест пуст")
    return entries, errors


def verify_inventory(artifacts: Path, entries: list[tuple[str, str]],
                     anchor: Path | None = None) -> list[str]:
    errors: list[str] = []
    listed = {relative for _, relative in entries}
    actual: set[str] = set()
    for path in artifacts.rglob("*"):
        if path.is_dir():
            continue
        actual.add(path.relative_to(artifacts).as_posix())
    for extra in sorted(actual - listed):
        errors.append(f"артефакт не указан в манифесте: {extra}")
    for missing in sorted(listed - actual):
        errors.append(f"запись манифеста без файла: {missing}")
    for digest, relative in entries:
        candidate = artifacts / relative
        if not candidate.is_file():
            continue
        errors.extend(ensure_no_link_path(candidate, f"артефакт {relative}", anchor=anchor))
        if candidate.suffix == ".sig":
            errors.append(f"updater-подпись в релизе запрещена: {relative}")
        if candidate.stat().st_size <= 0:
            errors.append(f"пустой артефакт: {relative}")
            continue
        actual_digest = sha256_file(candidate)
        if actual_digest != digest:
            errors.append(f"SHA-256 не совпал: {relative}")
    return errors


def verify_sbom(path: Path, expected_version: str, anchor: Path | None = None) -> list[str]:
    errors = ensure_no_link_path(path, "SBOM", anchor=anchor)
    if errors:
        return errors
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:
        return [f"SBOM не разобран: {exc}"]
    if not isinstance(document, dict):
        return ["SBOM: корень должен быть объектом"]
    if document.get("bomFormat") != "CycloneDX":
        errors.append("SBOM: bomFormat должен быть CycloneDX")
    if document.get("specVersion") != "1.5":
        errors.append("SBOM: specVersion должен быть 1.5")
    if not UUID_URN.match(str(document.get("serialNumber", ""))):
        errors.append("SBOM: serialNumber должен быть urn:uuid:<uuid4>")
    components = document.get("components")
    if not isinstance(components, list) or not components:
        errors.append("SBOM: components пуст или не список")
        return errors
    seen: set[str] = set()
    has_cargo = has_npm = False
    for index, component in enumerate(components):
        if not isinstance(component, dict):
            errors.append(f"SBOM: компонент {index} не объект")
            continue
        purl = component.get("purl")
        if not purl or component.get("bom-ref") != purl:
            errors.append(f"SBOM: компонент {index} bom-ref != purl")
        if not component.get("name") or not component.get("version"):
            errors.append(f"SBOM: компонент {index} без name/version")
        if purl in seen:
            errors.append(f"SBOM: дубликат purl {purl}")
        if isinstance(purl, str):
            seen.add(purl)
            has_cargo = has_cargo or purl.startswith("pkg:cargo/")
            has_npm = has_npm or purl.startswith("pkg:npm/")
    if not has_cargo:
        errors.append("SBOM: нет ни одного cargo-компонента")
    if not has_npm:
        errors.append("SBOM: нет ни одного npm-компонента")
    metadata = document.get("metadata") or {}
    root_component = metadata.get("component") or {}
    if str(root_component.get("version", "")) != expected_version:
        errors.append("SBOM: версия продукта не совпадает с тегом")
    return errors


def verify_versions(project_root: Path, tag: str) -> tuple[list[str], str]:
    errors: list[str] = []
    match = SEMVER.match(tag)
    if not match:
        return [f"тег должен быть vX.Y.Z: {tag}"], ""
    expected = match.group(1)
    desktop = project_root / "desktop"
    try:
        config = json.loads((desktop / "app/tauri.conf.json").read_text(encoding="utf-8"))
        package = json.loads((desktop / "package.json").read_text(encoding="utf-8"))
        cargo = (desktop / "app/Cargo.toml").read_text(encoding="utf-8")
    except Exception as exc:
        return [f"не прочитаны манифесты версий: {exc}"], expected
    cargo_match = re.search(r'(?ms)^\[package\]\s+.*?^version\s*=\s*"([^"]+)"', cargo)
    versions = {
        "tauri.conf.json": str(config.get("version", "")),
        "package.json": str(package.get("version", "")),
        "app/Cargo.toml": cargo_match.group(1) if cargo_match else "",
    }
    for label, value in versions.items():
        if value != expected:
            errors.append(f"версия {label}={value!r} не совпадает с тегом {expected}")
    return errors, expected


def verify_release(project_root: Path, artifacts: Path, sums: Path, sbom: Path, tag: str) -> list[str]:
    errors, expected = verify_versions(project_root, tag)
    if not expected:
        return errors
    errors.extend(ensure_no_link_path(artifacts, "каталог артефактов", anchor=project_root))
    errors.extend(ensure_no_link_path(sums, "манифест", anchor=project_root))
    if errors:
        return errors
    entries, parse_errors = parse_sums(sums.read_text(encoding="utf-8"))
    errors.extend(parse_errors)
    if parse_errors:
        return errors
    errors.extend(verify_inventory(artifacts, entries, anchor=project_root))
    errors.extend(verify_sbom(sbom, expected, anchor=project_root))
    return errors


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--project-root", type=Path, required=True)
    parser.add_argument("--artifacts", type=Path, required=True)
    parser.add_argument("--sums", type=Path, required=True)
    parser.add_argument("--sbom", type=Path, required=True)
    parser.add_argument("--tag", required=True)
    args = parser.parse_args()
    errors = verify_release(args.project_root, args.artifacts, args.sums, args.sbom, args.tag)
    if errors:
        print("RELEASE VERIFY: FAIL")
        for item in errors:
            print("- " + item)
        return 1
    print("RELEASE VERIFY: OK")
    print("NOTE: Authenticode не проверяется (подпись не реализована); установщик не запускался.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())