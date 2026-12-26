"""Unit tests for the security-sensitive preflight policy."""
from __future__ import annotations

import importlib.util
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("check-project.py")
SPEC = importlib.util.spec_from_file_location("check_project", SCRIPT)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

BASE_CSP = (
    "default-src 'self'; script-src 'self' 'sha256-abc'; style-src 'self' 'unsafe-inline'; "
    "img-src 'self' data: blob:; connect-src 'self' ipc: http://ipc.localhost; "
    "object-src 'none'; base-uri 'self'; frame-ancestors 'none'"
)
APP = (
    "ReadSessions::default() SaveSessions::default() MAX_SAVE_SESSIONS open_granted_read "
    "fn save_begin fn save_chunk fn save_finish fn save_abort fn recovery_reconcile "
    "confirm: bool target.exists() Broker::open_existing valid_stage_id "
    "native_begin_read native_read_next native_end_read "
    "generate_handler![save_begin, save_chunk, save_finish, save_abort, recovery_reconcile]"
)
FS = "native_begin_read native_read_next native_end_read compare_exchange"
BRIDGE = "native_begin_read native_read_next native_end_read save_begin save_chunk save_finish save_abort"
CORE = "pub fn open_existing pub fn create_stage pub struct StreamHash"


class CspTests(unittest.TestCase):
    def test_strict_policy_with_tauri_ipc_accepted(self):
        self.assertEqual(MODULE.csp_policy_errors(BASE_CSP), [])

    def test_null_rejected(self):
        self.assertTrue(MODULE.csp_policy_errors(None))

    def test_unsafe_inline_script_rejected(self):
        self.assertTrue(any("unsafe-inline" in e for e in
                            MODULE.csp_policy_errors(BASE_CSP.replace("'sha256-abc'", "'unsafe-inline'"))))

    def test_unsafe_eval_rejected(self):
        self.assertTrue(any("unsafe-eval" in e for e in
                            MODULE.csp_policy_errors(BASE_CSP.replace("'sha256-abc'", "'unsafe-eval'"))))

    def test_arbitrary_http_rejected(self):
        policy = BASE_CSP.replace("connect-src 'self' ipc: http://ipc.localhost",
                                  "connect-src 'self' http://evil.invalid")
        self.assertTrue(any("insecure HTTP" in e for e in MODULE.csp_policy_errors(policy)))

    def test_wildcard_rejected(self):
        policy = BASE_CSP.replace("default-src 'self'", "default-src *")
        self.assertTrue(any("wildcard" in e for e in MODULE.csp_policy_errors(policy)))

    def test_required_directives(self):
        errors = MODULE.csp_policy_errors("default-src 'self'; script-src 'self'")
        self.assertTrue(any("object-src" in e for e in errors))
        self.assertTrue(any("connect-src" in e for e in errors))

    def test_self_only_script_accepted(self):
        self.assertEqual(MODULE.csp_policy_errors(BASE_CSP.replace(" 'sha256-abc'", "")), [])


class StreamingTests(unittest.TestCase):
    def test_streaming_contract_accepted(self):
        self.assertEqual(MODULE.streaming_contract_errors(APP, BRIDGE), [])

    def test_missing_command_rejected(self):
        self.assertTrue(any("save_chunk" in e for e in
                            MODULE.streaming_contract_errors(APP.replace("fn save_chunk ", ""), BRIDGE)))

    def test_unregistered_reconcile_rejected(self):
        self.assertTrue(any("recovery_reconcile" in e for e in
                            MODULE.streaming_contract_errors(APP.replace(", recovery_reconcile]", "]"), BRIDGE)))

    def test_legacy_base64_save_rejected(self):
        self.assertTrue(any("32 MiB" in e for e in
                            MODULE.streaming_contract_errors(APP + " fn native_save", BRIDGE)))

    def test_unbounded_sessions_rejected(self):
        self.assertTrue(any("bounded" in e for e in
                            MODULE.streaming_contract_errors(APP.replace("MAX_SAVE_SESSIONS ", ""), BRIDGE)))


class ReadTests(unittest.TestCase):
    def test_persistent_read_accepted(self):
        self.assertEqual(MODULE.read_contract_errors(APP, FS, BRIDGE), [])

    def test_legacy_chunk_api_rejected(self):
        self.assertTrue(any("path-per-chunk" in e for e in
                            MODULE.read_contract_errors(APP + " native_read_chunk", FS, BRIDGE)))

    def test_destructive_shred_rejected(self):
        self.assertTrue(any("destructive" in e for e in
                            MODULE.read_contract_errors(APP + " fn native_shred", FS, BRIDGE)))

    def test_deprecated_fetch_update_rejected(self):
        self.assertTrue(any("fetch_update" in e for e in
                            MODULE.read_contract_errors(APP, FS + " fetch_update", BRIDGE)))


class ReconcileTests(unittest.TestCase):
    def test_safe_reconcile_accepted(self):
        self.assertEqual(MODULE.reconcile_contract_errors(APP, CORE), [])

    def test_missing_confirm_rejected(self):
        self.assertTrue(any("dry-run" in e for e in
                            MODULE.reconcile_contract_errors(APP.replace("confirm: bool", "force: bool"), CORE)))

    def test_ignoring_target_rejected(self):
        self.assertTrue(any("target exists" in e for e in
                            MODULE.reconcile_contract_errors(APP.replace("target.exists()", "false"), CORE)))

    def test_creating_broker_rejected(self):
        self.assertTrue(any("read-only" in e for e in
                            MODULE.reconcile_contract_errors(APP.replace("Broker::open_existing", "Broker::new"), CORE)))

    def test_missing_core_primitive_rejected(self):
        self.assertTrue(any("StreamHash" in e for e in
                            MODULE.reconcile_contract_errors(APP, CORE.replace("pub struct StreamHash", ""))))


if __name__ == "__main__":
    unittest.main(verbosity=2)