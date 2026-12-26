"""Source contracts for streaming save / reconcile (not a compiler test)."""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
APP = (ROOT / "app/src/lib.rs").read_text(encoding="utf-8")
FS = (ROOT / "app/src/fs_commands.rs").read_text(encoding="utf-8")
CORE = (ROOT / "crates/ff-core/src/lib.rs").read_text(encoding="utf-8")
BRIDGE = (ROOT / "ui/ff_bridge.js").read_text(encoding="utf-8")


class StreamingSaveContracts(unittest.TestCase):
    def test_begin_is_durable_before_stage_creation(self):
        begin = APP.split("fn save_begin", 1)[1].split("fn save_chunk", 1)[0]
        self.assertLess(begin.index("Record::Begin"), begin.index("create_stage"))

    def test_chunk_order_is_enforced(self):
        self.assertIn("чанк вне порядка", APP)
        self.assertIn("state.next_seq", APP)

    def test_chunk_size_is_bounded_before_and_after_decode(self):
        chunk = APP.split("fn save_chunk", 1)[1].split("fn save_finish", 1)[0]
        self.assertIn("CHUNK_B64_MAX", chunk)
        self.assertIn("CHUNK_MAX", chunk)
        self.assertLess(chunk.index("CHUNK_B64_MAX"), chunk.index("decode"))

    def test_sessions_are_bounded_and_have_ttl(self):
        self.assertIn("MAX_SAVE_SESSIONS", APP)
        self.assertIn("SAVE_SESSION_TTL", APP)
        self.assertIn("reap_expired", APP)

    def test_ambiguous_commit_keeps_begin(self):
        finish = APP.split("fn save_finish", 1)[1].split("fn save_abort", 1)[0]
        self.assertIn("AlreadyExists", finish)
        self.assertIn("commit неоднозначен", finish)

    def test_hash_is_incremental(self):
        self.assertIn("StreamHash", APP)
        self.assertIn("pub struct StreamHash", CORE)

    def test_legacy_save_and_shred_are_absent(self):
        self.assertNotIn("fn native_save", APP)
        self.assertNotIn("fn native_shred", APP)
        self.assertNotIn("native_shred", BRIDGE)
        self.assertNotIn("MAX_NATIVE_SAVE", BRIDGE)

    def test_bridge_save_is_single_flight_and_aborts_on_error(self):
        save = BRIDGE.split("save: async function", 1)[1].split("hash: function", 1)[0]
        self.assertIn("saveInProgress", save)
        self.assertIn("finally { saveInProgress = false; }", save)
        self.assertIn("save_abort", save)

    def test_bridge_has_no_browser_fallback(self):
        dl = BRIDGE.split("window.dl = function", 1)[1]
        self.assertNotIn("origDl", dl)
        self.assertNotIn("createObjectURL", dl)


class ReconcileContracts(unittest.TestCase):
    def test_dry_run_by_default(self):
        body = APP.split("fn recovery_reconcile", 1)[1]
        self.assertIn("confirm: bool", body)
        self.assertIn('"action": "skipped"', body)

    def test_refuses_when_target_exists(self):
        body = APP.split("fn recovery_reconcile", 1)[1]
        self.assertIn("target.exists()", body)

    def test_opens_staging_read_only(self):
        body = APP.split("fn recovery_reconcile", 1)[1]
        self.assertIn("Broker::open_existing", body)
        # Broker::new используется в native_selftest для создания тестового брокера, это нормально

    def test_core_open_existing_never_creates(self):
        section = CORE.split("pub fn open_existing", 1)[1].split("pub fn staging_dir", 1)[0]
        self.assertNotIn("create_dir", section)


class PlatformDebtContracts(unittest.TestCase):
    def test_deprecated_atomic_api_removed(self):
        self.assertNotIn("fetch_update", FS)
        self.assertNotIn("allow(deprecated)", FS)
        self.assertIn("compare_exchange", FS)

    def test_android_builder_binding_is_valid(self):
        run = APP.split("pub fn run()", 1)[1]
        self.assertIn('#[cfg(target_os = "android")]', run)
        self.assertIn("let builder = builder.plugin(mobile_saf::init());", run)


if __name__ == "__main__":
    unittest.main(verbosity=2)