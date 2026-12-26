"""Негативные и позитивные тесты релиз-инструментов. Не собирают установщик."""
from __future__ import annotations

import hashlib
import importlib.util
import json
import os
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


def load(name: str, filename: str):
    spec = importlib.util.spec_from_file_location(name, HERE / filename)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


VERIFY = load("verify_release", "verify-release.py")
SBOM = load("sbom", "sbom.py")
PREFLIGHT = load("check_project", "check-project.py")


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


class SumsParsingTests(unittest.TestCase):
    def test_valid_entry(self):
        entries, errors = VERIFY.parse_sums(f"{digest(b'x')}  nsis/app.exe\n")
        self.assertEqual(errors, [])
        self.assertEqual(entries[0][1], "nsis/app.exe")

    def test_empty_manifest_rejected(self):
        self.assertTrue(VERIFY.parse_sums("\n \n")[1])

    def test_bad_hash_rejected(self):
        self.assertTrue(VERIFY.parse_sums("zz  a.exe\n")[1])

    def test_duplicate_rejected(self):
        line = f"{digest(b'x')}  a.exe\n"
        self.assertTrue(any("дубликат" in e for e in VERIFY.parse_sums(line + line)[1]))

    def test_traversal_rejected(self):
        self.assertTrue(any("обход" in e for e in VERIFY.parse_sums(f"{digest(b'x')}  ../a.exe\n")[1]))

    def test_absolute_rejected(self):
        self.assertTrue(any("относительным" in e for e in VERIFY.parse_sums(f"{digest(b'x')}  C:/a.exe\n")[1]))

    def test_backslash_normalized(self):
        entries, errors = VERIFY.parse_sums(f"{digest(b'x')}  nsis\\app.exe\n")
        self.assertEqual(errors, [])
        self.assertEqual(entries[0][1], "nsis/app.exe")


class InventoryTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.artifacts = self.root / "release"
        (self.artifacts / "nsis").mkdir(parents=True)
        self.payload = b"installer-bytes"
        (self.artifacts / "nsis/app.exe").write_bytes(self.payload)

    def tearDown(self):
        self.tmp.cleanup()

    def entries(self):
        return [(digest(self.payload), "nsis/app.exe")]

    def test_exact_inventory_passes(self):
        self.assertEqual(VERIFY.verify_inventory(self.artifacts, self.entries(), anchor=self.root), [])

    def test_tampered_artifact_fails(self):
        (self.artifacts / "nsis/app.exe").write_bytes(b"tampered")
        self.assertTrue(any("SHA-256" in e for e in VERIFY.verify_inventory(self.artifacts, self.entries(), anchor=self.root)))

    def test_unlisted_artifact_fails(self):
        (self.artifacts / "msi").mkdir()
        (self.artifacts / "msi/extra.msi").write_bytes(b"extra")
        self.assertTrue(any("не указан" in e for e in VERIFY.verify_inventory(self.artifacts, self.entries(), anchor=self.root)))

    def test_missing_artifact_fails(self):
        (self.artifacts / "nsis/app.exe").unlink()
        self.assertTrue(any("без файла" in e for e in VERIFY.verify_inventory(self.artifacts, self.entries(), anchor=self.root)))

    def test_signature_artifact_fails(self):
        (self.artifacts / "nsis/app.exe.sig").write_bytes(b"sig")
        entries = self.entries() + [(digest(b"sig"), "nsis/app.exe.sig")]
        self.assertTrue(any("updater-подпись" in e for e in VERIFY.verify_inventory(self.artifacts, entries, anchor=self.root)))

    def test_empty_artifact_fails(self):
        (self.artifacts / "nsis/app.exe").write_bytes(b"")
        self.assertTrue(any("пустой артефакт" in e for e in VERIFY.verify_inventory(self.artifacts, [(digest(b""), "nsis/app.exe")], anchor=self.root)))


class LinkScopeTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.base = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_without_anchor_only_object_checked(self):
        target = self.base / "a" / "b.txt"
        target.parent.mkdir(parents=True)
        target.write_text("x", encoding="utf-8")
        self.assertEqual(VERIFY.link_check_chain(target, None), [target])

    def test_anchor_stops_before_trusted_root(self):
        root = self.base / "project"
        target = root / "dist" / "release" / "nsis" / "app.exe"
        target.parent.mkdir(parents=True)
        target.write_text("x", encoding="utf-8")
        chain = VERIFY.link_check_chain(target, root)
        self.assertIn(target, chain)
        self.assertNotIn(root, chain)
        self.assertNotIn(self.base, chain)

    def test_link_inside_anchor_rejected(self):
        project = self.base / "project"
        outside = self.base / "outside"
        project.mkdir()
        outside.mkdir()
        (outside / "sums.txt").write_text("x", encoding="utf-8")
        linked = project / "linked"
        try:
            os.symlink(outside, linked, target_is_directory=True)
        except (OSError, NotImplementedError):
            self.skipTest("symlink creation not permitted on this host")
        errors = VERIFY.ensure_no_link_path(linked / "sums.txt", "манифест", must_exist=False, anchor=project)
        self.assertTrue(any("reparse" in e for e in errors))


class SbomTests(unittest.TestCase):
    def test_scoped_npm_purl_and_dev_scope(self):
        lock = {"packages": {
            "": {"name": "root", "version": "1.0.0"},
            "node_modules/@tauri-apps/cli": {"version": "2.0.0", "dev": True},
            "node_modules/plain": {"version": "1.2.3"},
        }}
        components = SBOM.npm_components(lock)
        by_name = {c["name"]: c for c in components}
        self.assertEqual(by_name["@tauri-apps/cli"]["purl"], "pkg:npm/%40tauri-apps/cli@2.0.0")
        self.assertEqual(by_name["@tauri-apps/cli"]["scope"], "optional")
        self.assertEqual(by_name["plain"]["scope"], "required")
        self.assertNotIn("root", by_name)

    def test_scope_promotion_on_merge(self):
        optional = {"purl": "pkg:npm/a@1", "name": "a", "version": "1", "scope": "optional", "bom-ref": "pkg:npm/a@1", "type": "library"}
        required = dict(optional, scope="required")
        merged = SBOM.merge([optional, required])
        self.assertEqual(len(merged), 1)
        self.assertEqual(merged[0]["scope"], "required")

    def test_cargo_local_marked(self):
        components = SBOM.cargo_components({"package": [
            {"name": "ff-core", "version": "0.2.0"},
            {"name": "serde", "version": "1.0.0", "source": "registry+https://github.com/rust-lang/crates.io-index"},
        ]})
        by_name = {c["name"]: c for c in components}
        self.assertEqual(by_name["ff-core"]["properties"][0]["value"], "true")
        self.assertNotIn("properties", by_name["serde"])

    def document(self, version="0.6.0"):
        components = SBOM.merge(
            SBOM.cargo_components({"package": [{"name": "serde", "version": "1.0.0", "source": "registry"}]})
            + SBOM.npm_components({"packages": {"node_modules/plain": {"version": "1.0.0"}}})
        )
        return SBOM.build("FileForge", version, components)

    def test_valid_sbom_accepted(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "sbom.json"
            path.write_text(json.dumps(self.document()), encoding="utf-8")
            self.assertEqual(VERIFY.verify_sbom(path, "0.6.0"), [])

    def test_version_mismatch_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "sbom.json"
            path.write_text(json.dumps(self.document("0.5.0")), encoding="utf-8")
            self.assertTrue(any("версия продукта" in e for e in VERIFY.verify_sbom(path, "0.6.0")))

    def test_empty_components_rejected(self):
        document = self.document()
        document["components"] = []
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "sbom.json"
            path.write_text(json.dumps(document), encoding="utf-8")
            self.assertTrue(any("components" in e for e in VERIFY.verify_sbom(path, "0.6.0")))

    def test_bom_ref_mismatch_rejected(self):
        document = self.document()
        document["components"][0]["bom-ref"] = "wrong"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "sbom.json"
            path.write_text(json.dumps(document), encoding="utf-8")
            self.assertTrue(any("bom-ref" in e for e in VERIFY.verify_sbom(path, "0.6.0")))

    def test_missing_npm_rejected(self):
        document = self.document()
        document["components"] = [c for c in document["components"] if c["purl"].startswith("pkg:cargo/")]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "sbom.json"
            path.write_text(json.dumps(document), encoding="utf-8")
            self.assertTrue(any("npm" in e for e in VERIFY.verify_sbom(path, "0.6.0")))


class VersionTagTests(unittest.TestCase):
    def test_non_semver_tag_rejected(self):
        errors, expected = VERIFY.verify_versions(Path("."), "release-1")
        self.assertTrue(errors)
        self.assertEqual(expected, "")

    def test_semver_tag_parsed(self):
        errors, expected = VERIFY.verify_versions(Path("."), "v0.6.0")
        self.assertEqual(expected, "0.6.0")


class ReleaseBundleGateTests(unittest.TestCase):
    def good_config(self):
        return {"bundle": {
            "active": True,
            "targets": ["nsis", "msi"],
            "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.ico"],
            "windows": {"webviewInstallMode": {"type": "downloadBootstrapper"}},
        }}

    def test_good_bundle_accepted(self):
        self.assertEqual(PREFLIGHT.release_bundle_errors(self.good_config()), [])

    def test_inactive_bundle_rejected(self):
        config = self.good_config()
        config["bundle"]["active"] = False
        self.assertTrue(PREFLIGHT.release_bundle_errors(config))

    def test_missing_target_rejected(self):
        config = self.good_config()
        config["bundle"]["targets"] = ["nsis"]
        self.assertTrue(any("msi" in e for e in PREFLIGHT.release_bundle_errors(config)))

    def test_updater_artifacts_rejected(self):
        config = self.good_config()
        config["bundle"]["createUpdaterArtifacts"] = True
        self.assertTrue(any("updater" in e.lower() for e in PREFLIGHT.release_bundle_errors(config)))

    def test_updater_plugin_rejected(self):
        config = self.good_config()
        config["plugins"] = {"updater": {}}
        self.assertTrue(any("updater" in e.lower() for e in PREFLIGHT.release_bundle_errors(config)))


if __name__ == "__main__":
    unittest.main(verbosity=2)