#!/usr/bin/env python3
"""Independent SQLite regression harness for the shared native journal schema.

This exercises real SQLite constraints, triggers, transaction rollback, and the
state machine. It does NOT prove the Rust wrapper compiles or native filesystem
recovery works; those require the pinned Windows toolchain and handle-level tests.
"""
from __future__ import annotations

import hashlib
import pathlib
import sqlite3
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "src-tauri/src/security/output_broker/journal_schema.sql"
APPLICATION_ID = 0x46464F4A


def identity(volume: int, marker: int) -> tuple[bytes, bytes]:
    return volume.to_bytes(8, "little"), bytes([marker]) * 16


def insert_operation(db: sqlite3.Connection, *, operation_id: str, name: bytes = "result.bin".encode("utf-16le"), expected: int | None = 4) -> None:
    dest_volume, dest_file_id = identity(1, 1)
    stage = f".fileforge-stage-{operation_id}".encode("utf-16le")
    db.execute(
        """INSERT INTO operations(
            operation_id,owner_window,operation_kind,state,destination_volume,destination_file_id,
            destination_name_utf16,staging_name_utf16,expected_bytes,created_at_ms,updated_at_ms
        ) VALUES(?,?,?,'planned',?,?,?,?,?,1000,1000)""",
        (operation_id, "main", "copy", dest_volume, dest_file_id, name, stage, expected),
    )


def insert_input(db: sqlite3.Connection, operation_id: str) -> None:
    root_volume, root_id = identity(2, 2)
    source_volume, source_id = identity(2, 3)
    # count=1; component length=4 UTF-16 code units; UTF-16LE "test"
    relative_components = (1).to_bytes(4, "little") + (4).to_bytes(4, "little") + "test".encode("utf-16le")
    db.execute(
        """INSERT INTO operation_inputs(
            operation_id,input_sequence,source_root_volume,source_root_file_id,relative_components,
            source_volume,source_file_id,source_size_bytes,source_creation_time,source_last_write_time,
            source_change_time,source_attributes,source_sha256
        ) VALUES(?,0,?,?, ?,?,?,4,0,0,0,32,NULL)""",
        (operation_id, root_volume, root_id, relative_components, source_volume, source_id),
    )


class OperationJournalSqliteTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tempdir = tempfile.TemporaryDirectory(prefix="fileforge-journal-test-")
        database_path = pathlib.Path(self._tempdir.name) / "operations.sqlite3"
        self.database_path = database_path
        self.db = sqlite3.connect(database_path)
        self.db.execute("PRAGMA foreign_keys=ON")
        self.db.execute("PRAGMA trusted_schema=OFF")
        self.db.execute("PRAGMA secure_delete=ON")
        self.db.execute("PRAGMA temp_store=MEMORY")
        self.db.execute("PRAGMA cache_size=-4096")
        self.db.execute("PRAGMA mmap_size=0")
        self.db.execute("PRAGMA journal_mode=DELETE")
        self.db.execute("PRAGMA synchronous=EXTRA")
        schema_text = SCHEMA.read_text(encoding="utf-8")
        fingerprint = hashlib.sha256(schema_text.replace("\r\n", "\n").encode("utf-8")).digest()
        self.db.executescript(
            "BEGIN IMMEDIATE;\n" + schema_text
            + f"\nINSERT INTO journal_metadata(metadata_key,metadata_value) VALUES('schema_sha256',x'{fingerprint.hex()}');\nCOMMIT;"
        )

    def tearDown(self) -> None:
        self.db.close()
        self._tempdir.cleanup()

    def test_schema_identity_and_durability_profile(self) -> None:
        self.assertEqual(self.db.execute("PRAGMA application_id").fetchone()[0], APPLICATION_ID)
        self.assertEqual(self.db.execute("PRAGMA user_version").fetchone()[0], 1)
        self.db.execute("PRAGMA journal_mode=DELETE")
        self.db.execute("PRAGMA synchronous=EXTRA")
        self.assertEqual(self.db.execute("PRAGMA journal_mode").fetchone()[0].lower(), "delete")
        self.assertEqual(self.db.execute("PRAGMA synchronous").fetchone()[0], 3)
        self.assertEqual(self.db.execute("PRAGMA foreign_keys").fetchone()[0], 1)
        self.assertEqual(self.db.execute("PRAGMA trusted_schema").fetchone()[0], 0)
        self.assertEqual(self.db.execute("PRAGMA secure_delete").fetchone()[0], 1)
        self.assertEqual(self.db.execute("PRAGMA temp_store").fetchone()[0], 2)
        self.assertEqual(self.db.execute("PRAGMA cache_size").fetchone()[0], -4096)
        self.assertEqual(self.db.execute("PRAGMA mmap_size").fetchone()[0], 0)
        self.assertEqual(self.db.execute("PRAGMA integrity_check(1)").fetchone()[0], "ok")
        fingerprint = self.db.execute("SELECT metadata_value FROM journal_metadata WHERE metadata_key='schema_sha256'").fetchone()[0]
        self.assertEqual(fingerprint, hashlib.sha256(SCHEMA.read_text(encoding="utf-8").replace("\r\n", "\n").encode("utf-8")).digest())

    def test_schema_object_definitions_detect_trigger_tampering_with_same_fingerprint(self) -> None:
        schema_text = SCHEMA.read_text(encoding="utf-8")
        expected = sqlite3.connect(":memory:")
        try:
            expected.executescript(schema_text)
            query = "SELECT type,name,tbl_name,sql FROM sqlite_master WHERE name NOT LIKE 'sqlite_%' ORDER BY type,name"
            expected_objects = expected.execute(query).fetchall()
            self.assertEqual(self.db.execute(query).fetchall(), expected_objects)

            # The stored source fingerprint is deliberately left unchanged. Comparing
            # sqlite_master against a fresh database built from the embedded schema
            # must still detect a weakened/dropped trigger definition.
            self.db.execute("DROP TRIGGER operation_plan_immutable")
            self.db.execute(
                "CREATE TRIGGER operation_plan_immutable BEFORE UPDATE OF owner_window ON operations "
                "BEGIN SELECT RAISE(ABORT, 'weakened plan guard'); END"
            )
            self.assertNotEqual(self.db.execute(query).fetchall(), expected_objects)
            recorded_fingerprint = self.db.execute(
                "SELECT metadata_value FROM journal_metadata WHERE metadata_key='schema_sha256'"
            ).fetchone()[0]
            self.assertEqual(
                recorded_fingerprint,
                hashlib.sha256(schema_text.replace("\r\n", "\n").encode("utf-8")).digest(),
            )
        finally:
            expected.close()

    def test_foreign_key_check_detects_orphans_that_quick_check_misses(self) -> None:
        # Foreign-key enforcement is per connection. Simulate a previous writer
        # that disabled it and persisted an orphan event into the journal.
        self.db.execute("PRAGMA foreign_keys=OFF")
        orphan_id = "abababababab4bab8bababababababab"
        self.db.execute(
            "INSERT INTO operation_events(operation_id,from_state,to_state,event_kind,occurred_at_ms) "
            "VALUES(?,NULL,'planned','created',1000)",
            (orphan_id,),
        )
        self.db.commit()
        self.db.execute("PRAGMA foreign_keys=ON")
        self.assertEqual(self.db.execute("PRAGMA foreign_keys").fetchone()[0], 1)

        # SQLite's quick structural check does not include FK validation.
        self.assertEqual(self.db.execute("PRAGMA quick_check(1)").fetchone()[0], "ok")
        violations = self.db.execute("PRAGMA foreign_key_check").fetchall()
        self.assertEqual(len(violations), 1)
        self.assertEqual(violations[0][0], "operation_events")
        self.assertEqual(violations[0][2], "operations")

    def test_schema_installation_is_transactional_across_process_crash(self) -> None:
        partial_database = pathlib.Path(self._tempdir.name) / "schema-crash.sqlite3"
        child = r"""
import os, sqlite3, sys
connection = sqlite3.connect(sys.argv[1])
connection.executescript("BEGIN IMMEDIATE;\n" + open(sys.argv[2], encoding="utf-8").read())
os._exit(93)  # Crash after DDL, before the schema transaction commits.
"""
        result = subprocess.run(
            [sys.executable, "-c", child, str(partial_database), str(SCHEMA)],
            check=False,
        )
        self.assertEqual(result.returncode, 93)
        reopened = sqlite3.connect(partial_database)
        try:
            self.assertEqual(reopened.execute("PRAGMA application_id").fetchone()[0], 0)
            tables = reopened.execute("SELECT name FROM sqlite_master WHERE type='table'").fetchall()
            self.assertEqual(tables, [])
            self.assertEqual(reopened.execute("PRAGMA integrity_check").fetchone()[0], "ok")
        finally:
            reopened.close()

    def test_full_lifecycle_is_atomic_and_append_only(self) -> None:
        operation_id = "0123456789abcdef0123456789abcdef"
        insert_operation(self.db, operation_id=operation_id)
        insert_input(self.db, operation_id)
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM operation_events WHERE operation_id=?", (operation_id,)).fetchone()[0], 1)

        temp_volume, temp_id = identity(1, 4)
        self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',updated_at_ms=1001,revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='writing',updated_at_ms=1002,revision=revision+1 WHERE operation_id=?", (operation_id,))
        digest = hashlib.sha256(b"test").digest()
        self.db.execute("UPDATE operations SET bytes_written=4,checkpoint_bytes=4,checkpoint_sha256=?,updated_at_ms=1003,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        self.db.execute("UPDATE operations SET state='flushed',updated_at_ms=1004,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='verified',bytes_verified=4,output_sha256=?,updated_at_ms=1005,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        self.db.execute("UPDATE operations SET state='publishing',updated_at_ms=1006,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='published',final_volume=?,final_file_id=?,staging_cleanup_state='complete',updated_at_ms=1007,revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='completed',updated_at_ms=1008,revision=revision+1 WHERE operation_id=?", (operation_id,))
        row = self.db.execute("SELECT state,bytes_written,checkpoint_bytes,bytes_verified,output_sha256 FROM operations WHERE operation_id=?", (operation_id,)).fetchone()
        self.assertEqual(row, ("completed", 4, 4, 4, digest))
        events = self.db.execute("SELECT from_state,to_state,event_kind FROM operation_events WHERE operation_id=? ORDER BY event_sequence", (operation_id,)).fetchall()
        transitions = [event for event in events if event[2] in ("created", "state_transition")]
        self.assertEqual([e[1] for e in transitions], ["planned", "temp_created", "writing", "flushed", "verified", "publishing", "published", "completed"])
        self.assertEqual([event[2] for event in events].count("checkpoint"), 1)
        self.assertEqual(self.db.execute("PRAGMA integrity_check").fetchone()[0], "ok")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operation_events SET to_state='failed' WHERE operation_id=?", (operation_id,))

    def test_published_state_requires_staging_cleanup_to_be_complete(self) -> None:
        operation_id = "12121212121242128212121212121212"
        insert_operation(self.db, operation_id=operation_id)
        temp_volume, temp_id = identity(1, 18)
        digest = hashlib.sha256(b"test").digest()
        self.db.execute(
            "UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',updated_at_ms=1001,revision=revision+1 WHERE operation_id=?",
            (temp_volume, temp_id, operation_id),
        )
        self.db.execute(
            "UPDATE operations SET state='writing',updated_at_ms=1002,revision=revision+1 WHERE operation_id=?",
            (operation_id,),
        )
        self.db.execute(
            "UPDATE operations SET bytes_written=4,checkpoint_bytes=4,checkpoint_sha256=?,updated_at_ms=1003,revision=revision+1 WHERE operation_id=?",
            (digest, operation_id),
        )
        self.db.execute(
            "UPDATE operations SET state='flushed',updated_at_ms=1004,revision=revision+1 WHERE operation_id=?",
            (operation_id,),
        )
        self.db.execute(
            "UPDATE operations SET state='verified',bytes_verified=4,output_sha256=?,updated_at_ms=1005,revision=revision+1 WHERE operation_id=?",
            (digest, operation_id),
        )
        self.db.execute(
            "UPDATE operations SET state='publishing',updated_at_ms=1006,revision=revision+1 WHERE operation_id=?",
            (operation_id,),
        )
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute(
                "UPDATE operations SET state='published',final_volume=?,final_file_id=?,updated_at_ms=1007,revision=revision+1 WHERE operation_id=?",
                (temp_volume, temp_id, operation_id),
            )
        self.assertEqual(
            self.db.execute("SELECT state,staging_cleanup_state FROM operations WHERE operation_id=?", (operation_id,)).fetchone(),
            ('publishing', 'pending'),
        )
        self.assertEqual(
            self.db.execute("SELECT COUNT(*) FROM operation_events WHERE operation_id=? AND to_state='published'", (operation_id,)).fetchone()[0],
            0,
        )

    def test_illegal_skip_and_post_publish_cancel_are_rejected(self) -> None:
        operation_id = "11111111111141118111111111111111"
        insert_operation(self.db, operation_id=operation_id)
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET state='published',revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.assertTrue(self.db.execute("SELECT 1 FROM operations WHERE operation_id=? AND state='planned'", (operation_id,)).fetchone())

        temp_volume, temp_id = identity(1, 21)
        digest = hashlib.sha256(b"test").digest()
        self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',updated_at_ms=1001,revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='writing',updated_at_ms=1002,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET bytes_written=4,checkpoint_bytes=4,checkpoint_sha256=?,updated_at_ms=1003,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        self.db.execute("UPDATE operations SET state='flushed',updated_at_ms=1004,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='verified',bytes_verified=4,output_sha256=?,updated_at_ms=1005,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        self.db.execute("UPDATE operations SET state='publishing',updated_at_ms=1006,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='published',final_volume=?,final_file_id=?,staging_cleanup_state='complete',updated_at_ms=1007,revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        for state in ("cancelled", "failed"):
            with self.subTest(state=state):
                with self.assertRaises(sqlite3.IntegrityError):
                    self.db.execute("UPDATE operations SET state=?,updated_at_ms=1008,revision=revision+1 WHERE operation_id=?", (state, operation_id))

    def test_temp_must_be_on_destination_volume(self) -> None:
        operation_id = "22222222222242228222222222222222"
        insert_operation(self.db, operation_id=operation_id)
        wrong_volume, temp_id = identity(99, 5)
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',revision=revision+1 WHERE operation_id=?", (wrong_volume, temp_id, operation_id))

    def test_checkpoint_and_progress_are_monotonic_and_bounded(self) -> None:
        operation_id = "33333333333343338333333333333333"
        insert_operation(self.db, operation_id=operation_id)
        temp_volume, temp_id = identity(1, 6)
        self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='writing',revision=revision+1 WHERE operation_id=?", (operation_id,))
        digest = hashlib.sha256(b"test").digest()
        self.db.execute("UPDATE operations SET bytes_written=4,checkpoint_bytes=4,checkpoint_sha256=?,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute(
                "UPDATE operations SET checkpoint_sha256=?,revision=revision+1 WHERE operation_id=?",
                (hashlib.sha256(b"evil").digest(), operation_id),
            )
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET bytes_written=3,checkpoint_bytes=3,checkpoint_sha256=?,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET bytes_written=5,checkpoint_bytes=5,checkpoint_sha256=?,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET checkpoint_bytes=5,revision=revision+1 WHERE operation_id=?", (operation_id,))


    def test_checkpoint_digest_cannot_be_replaced_without_advancing_durable_bytes(self) -> None:
        operation_id = "cdcdcdcdcdcd4dcd8dcdcdcdcdcdcdcd"
        insert_operation(self.db, operation_id=operation_id, expected=8)
        temp_volume, temp_id = identity(1, 61)
        self.db.execute(
            "UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',revision=revision+1 WHERE operation_id=?",
            (temp_volume, temp_id, operation_id),
        )
        self.db.execute("UPDATE operations SET state='writing',revision=revision+1 WHERE operation_id=?", (operation_id,))
        first_digest = hashlib.sha256(b"safe").digest()
        self.db.execute(
            "UPDATE operations SET bytes_written=4,checkpoint_bytes=4,checkpoint_sha256=?,revision=revision+1 WHERE operation_id=?",
            (first_digest, operation_id),
        )
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute(
                "UPDATE operations SET checkpoint_sha256=?,revision=revision+1 WHERE operation_id=?",
                (hashlib.sha256(b"evil").digest(), operation_id),
            )
        row = self.db.execute(
            "SELECT bytes_written,checkpoint_bytes,checkpoint_sha256 FROM operations WHERE operation_id=?",
            (operation_id,),
        ).fetchone()
        self.assertEqual(row, (4, 4, first_digest))

        # Progress and its digest are one atomic checkpoint fact. Advancing the
        # durable offset while retaining the old prefix hash must also fail.
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute(
                "UPDATE operations SET bytes_written=8,checkpoint_bytes=8,revision=revision+1 WHERE operation_id=?",
                (operation_id,),
            )
        self.assertEqual(
            self.db.execute(
                "SELECT bytes_written,checkpoint_bytes,checkpoint_sha256 FROM operations WHERE operation_id=?",
                (operation_id,),
            ).fetchone(),
            (4, 4, first_digest),
        )

    def test_plan_and_input_records_are_immutable(self) -> None:
        operation_id = "44444444444444448444444444444444"
        insert_operation(self.db, operation_id=operation_id)
        insert_input(self.db, operation_id)
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET destination_name_utf16=?,revision=revision+1 WHERE operation_id=?", ("other".encode("utf-16le"), operation_id))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET staging_name_utf16=?,revision=revision+1 WHERE operation_id=?", (".replacement-stage".encode("utf-16le"), operation_id))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operation_inputs SET source_size_bytes=100 WHERE operation_id=?", (operation_id,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("DELETE FROM operation_inputs WHERE operation_id=?", (operation_id,))

    def test_inputs_cannot_be_added_after_work_starts(self) -> None:
        operation_id = "55555555555545558555555555555555"
        insert_operation(self.db, operation_id=operation_id)
        temp_volume, temp_id = identity(1, 7)
        self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        with self.assertRaises(sqlite3.IntegrityError):
            insert_input(self.db, operation_id)

    def test_active_destination_name_is_exclusive_but_terminal_reuse_is_allowed(self) -> None:
        first = "66666666666646668666666666666666"
        second = "77777777777747778777777777777777"
        insert_operation(self.db, operation_id=first)
        with self.assertRaises(sqlite3.IntegrityError):
            insert_operation(self.db, operation_id=second)
        self.db.execute("UPDATE operations SET state='cancelled',terminal_error_code='OUTPUT_CANCELLED',revision=revision+1 WHERE operation_id=?", (first,))
        insert_operation(self.db, operation_id=second)

    def test_create_operation_input_insert_rolls_back_as_one_transaction(self) -> None:
        operation_id = "88888888888848888888888888888888"
        self.db.execute("BEGIN IMMEDIATE")
        insert_operation(self.db, operation_id=operation_id)
        try:
            self.db.execute("INSERT INTO operation_inputs(operation_id,input_sequence,source_root_volume,source_root_file_id,relative_components,source_volume,source_file_id,source_size_bytes,source_creation_time,source_last_write_time,source_change_time,source_attributes) VALUES(?,0,?,?,x'01',?,?,0,0,0,0,0)", (operation_id, b"1"*8, b"2"*16, b"1"*8, b"3"*16))
        except sqlite3.IntegrityError:
            self.db.rollback()
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM operations WHERE operation_id=?", (operation_id,)).fetchone()[0], 0)
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM operation_events WHERE operation_id=?", (operation_id,)).fetchone()[0], 0)

    def test_progress_and_identities_are_immutable_after_their_protocol_boundary(self) -> None:
        operation_id = "99999999999949998999999999999999"
        insert_operation(self.db, operation_id=operation_id)
        temp_volume, temp_id = identity(1, 30)
        self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',updated_at_ms=1001,revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='writing',updated_at_ms=1002,revision=revision+1 WHERE operation_id=?", (operation_id,))
        digest = hashlib.sha256(b"test").digest()
        self.db.execute("UPDATE operations SET bytes_written=4,checkpoint_bytes=4,checkpoint_sha256=?,updated_at_ms=1003,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        self.db.execute("UPDATE operations SET state='flushed',updated_at_ms=1004,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='verified',bytes_verified=4,output_sha256=?,updated_at_ms=1005,revision=revision+1 WHERE operation_id=?", (digest, operation_id))
        self.db.execute("UPDATE operations SET state='publishing',updated_at_ms=1006,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='published',final_volume=?,final_file_id=?,staging_cleanup_state='complete',updated_at_ms=1007,revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='completed',updated_at_ms=1008,revision=revision+1 WHERE operation_id=?", (operation_id,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET bytes_written=5,revision=revision+1 WHERE operation_id=?", (operation_id,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET output_sha256=?,revision=revision+1 WHERE operation_id=?", (b"x" * 32, operation_id))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET revision=revision+2 WHERE operation_id=?", (operation_id,))

    def test_cancelled_operation_with_staging_file_remains_in_recovery_queue_until_cleanup(self) -> None:
        operation_id = "abababababab4bab8bababababababab"
        insert_operation(self.db, operation_id=operation_id)
        temp_volume, temp_id = identity(1, 41)
        self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',updated_at_ms=1001,revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='writing',updated_at_ms=1002,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='cancelled',terminal_error_code='OUTPUT_CANCELLED',updated_at_ms=1003,revision=revision+1 WHERE operation_id=?", (operation_id,))
        queued = self.db.execute("SELECT operation_id,staging_cleanup_state FROM operations WHERE (state NOT IN ('completed','cancelled','failed') OR staging_cleanup_state IN ('pending','quarantined'))").fetchall()
        self.assertIn((operation_id, 'pending'), queued)
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET staging_cleanup_state='complete' WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET staging_cleanup_state='complete',updated_at_ms=1004,revision=revision+1 WHERE operation_id=?", (operation_id,))
        queued = self.db.execute("SELECT operation_id FROM operations WHERE (state NOT IN ('completed','cancelled','failed') OR staging_cleanup_state IN ('pending','quarantined'))").fetchall()
        self.assertNotIn((operation_id,), queued)
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM operation_events WHERE operation_id=? AND event_kind='cleanup'", (operation_id,)).fetchone()[0], 2)

    def test_verified_staging_can_be_cancelled_before_publish_and_requires_cleanup(self) -> None:
        operation_id = "abababababab4bab8bababababababaa"
        insert_operation(self.db, operation_id=operation_id)
        temp_volume, temp_id = identity(1, 51)
        digest = hashlib.sha256(b"test").digest()
        self.db.execute(
            "UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',updated_at_ms=1001,revision=revision+1 WHERE operation_id=?",
            (temp_volume, temp_id, operation_id),
        )
        self.db.execute("UPDATE operations SET state='writing',updated_at_ms=1002,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute(
            "UPDATE operations SET bytes_written=4,checkpoint_bytes=4,checkpoint_sha256=?,updated_at_ms=1003,revision=revision+1 WHERE operation_id=?",
            (digest, operation_id),
        )
        self.db.execute("UPDATE operations SET state='flushed',updated_at_ms=1004,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute(
            "UPDATE operations SET state='verified',bytes_verified=4,output_sha256=?,updated_at_ms=1005,revision=revision+1 WHERE operation_id=?",
            (digest, operation_id),
        )
        self.db.execute(
            "UPDATE operations SET state='cancelled',terminal_error_code='OUTPUT_CANCELLED',updated_at_ms=1006,revision=revision+1 WHERE operation_id=?",
            (operation_id,),
        )
        self.assertEqual(
            self.db.execute("SELECT state,staging_cleanup_state FROM operations WHERE operation_id=?", (operation_id,)).fetchone(),
            ('cancelled', 'pending'),
        )
        self.assertIn((operation_id,), self.db.execute(
            "SELECT operation_id FROM operations WHERE state NOT IN ('completed','cancelled','failed') OR staging_cleanup_state IN ('pending','quarantined')"
        ).fetchall())

    def test_quarantined_staging_is_sticky_and_cannot_be_acknowledged_or_resumed(self) -> None:
        operation_id = "abababababab4bab8bababababababac"
        insert_operation(self.db, operation_id=operation_id)
        temp_volume, temp_id = identity(1, 52)
        self.db.execute(
            "UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',updated_at_ms=1001,revision=revision+1 WHERE operation_id=?",
            (temp_volume, temp_id, operation_id),
        )
        self.db.execute("UPDATE operations SET state='recovery_required',terminal_error_code='OUTPUT_RECOVERY_REQUIRED',updated_at_ms=1002,revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET staging_cleanup_state='quarantined',updated_at_ms=1003,revision=revision+1 WHERE operation_id=?", (operation_id,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET staging_cleanup_state='complete',updated_at_ms=1004,revision=revision+1 WHERE operation_id=?", (operation_id,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE operations SET state='writing',terminal_error_code=NULL,updated_at_ms=1004,revision=revision+1 WHERE operation_id=?", (operation_id,))
        queued = self.db.execute(
            "SELECT operation_id,staging_cleanup_state FROM operations WHERE state NOT IN ('completed','cancelled','failed') OR staging_cleanup_state IN ('pending','quarantined')"
        ).fetchall()
        self.assertIn((operation_id, 'quarantined'), queued)

    def test_recovery_required_cannot_be_cancelled_or_failed_before_resolution(self) -> None:
        operation_id = "cdcdcdcdcdcd4dcd8dcdcdcdcdcdcdcd"
        insert_operation(self.db, operation_id=operation_id, expected=8)
        temp_volume, temp_id = identity(1, 42)
        self.db.execute("UPDATE operations SET state='temp_created',temp_volume=?,temp_file_id=?,staging_cleanup_state='pending',revision=revision+1 WHERE operation_id=?", (temp_volume, temp_id, operation_id))
        self.db.execute("UPDATE operations SET state='recovery_required',terminal_error_code='OUTPUT_RECOVERY_REQUIRED',revision=revision+1 WHERE operation_id=?", (operation_id,))
        for state in ('cancelled', 'failed'):
            with self.subTest(state=state):
                with self.assertRaises(sqlite3.IntegrityError):
                    self.db.execute("UPDATE operations SET state=?,revision=revision+1 WHERE operation_id=?", (state, operation_id))
        self.db.execute("UPDATE operations SET staging_cleanup_state='complete',revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.db.execute("UPDATE operations SET state='failed',revision=revision+1 WHERE operation_id=?", (operation_id,))
        self.assertEqual(self.db.execute("SELECT state FROM operations WHERE operation_id=?", (operation_id,)).fetchone()[0], 'failed')

    def test_process_crash_before_commit_rolls_back_state_and_event_together(self) -> None:
        operation_id = "dededededededede8ededededededede"
        insert_operation(self.db, operation_id=operation_id)
        self.db.commit()
        self.db.close()

        child = r"""
import os, sqlite3, sys
connection = sqlite3.connect(sys.argv[1], timeout=5)
connection.execute("PRAGMA journal_mode=DELETE")
connection.execute("PRAGMA synchronous=EXTRA")
connection.execute("BEGIN IMMEDIATE")
connection.execute("UPDATE operations SET state='cancelled', terminal_error_code='OUTPUT_CANCELLED', updated_at_ms=2000, revision=revision+1 WHERE operation_id=?", (sys.argv[2],))
os._exit(91)  # Simulate abrupt process termination with an open, uncommitted transaction.
"""
        result = subprocess.run([sys.executable, "-c", child, str(self.database_path), operation_id], check=False)
        self.assertEqual(result.returncode, 91)
        self.db = sqlite3.connect(self.database_path)
        self.db.execute("PRAGMA foreign_keys=ON")
        state = self.db.execute("SELECT state,terminal_error_code,revision FROM operations WHERE operation_id=?", (operation_id,)).fetchone()
        self.assertEqual(state, ('planned', None, 0))
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM operation_events WHERE operation_id=?", (operation_id,)).fetchone()[0], 1)
        self.assertEqual(self.db.execute("PRAGMA integrity_check").fetchone()[0], 'ok')

    def test_committed_transition_and_event_survive_immediate_process_exit(self) -> None:
        operation_id = "efefefefefef4fef8fefefefefefefef"
        insert_operation(self.db, operation_id=operation_id)
        self.db.commit()
        self.db.close()
        child = r"""
import os, sqlite3, sys
connection = sqlite3.connect(sys.argv[1], timeout=5)
connection.execute("PRAGMA journal_mode=DELETE")
connection.execute("PRAGMA synchronous=EXTRA")
connection.execute("BEGIN IMMEDIATE")
connection.execute("UPDATE operations SET state='cancelled', terminal_error_code='OUTPUT_CANCELLED', updated_at_ms=2000, revision=revision+1 WHERE operation_id=?", (sys.argv[2],))
connection.commit()
os._exit(92)  # Terminate immediately after SQLite reports a durable commit.
"""
        result = subprocess.run([sys.executable, "-c", child, str(self.database_path), operation_id], check=False)
        self.assertEqual(result.returncode, 92)
        self.db = sqlite3.connect(self.database_path)
        row = self.db.execute("SELECT state,terminal_error_code,revision FROM operations WHERE operation_id=?", (operation_id,)).fetchone()
        self.assertEqual(row, ('cancelled', 'OUTPUT_CANCELLED', 1))
        events = self.db.execute("SELECT from_state,to_state,event_kind FROM operation_events WHERE operation_id=? ORDER BY event_sequence", (operation_id,)).fetchall()
        self.assertEqual(events, [(None, 'planned', 'created'), ('planned', 'cancelled', 'state_transition')])
        self.assertEqual(self.db.execute("PRAGMA integrity_check").fetchone()[0], 'ok')

    def test_schema_fingerprint_is_append_only_and_required_schema_objects_exist(self) -> None:
        fingerprint = self.db.execute("SELECT metadata_value FROM journal_metadata WHERE metadata_key='schema_sha256'").fetchone()[0]
        self.assertEqual(len(fingerprint), 32)
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE journal_metadata SET metadata_value=? WHERE metadata_key='schema_sha256'", (b"x" * 32,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("DELETE FROM journal_metadata WHERE metadata_key='schema_sha256'")
        required_triggers = {
            "operation_state_transition_guard", "operation_transition_preconditions",
            "operation_mutation_state_guard", "operation_state_event", "operation_cleanup_event",
        }
        present = {row[0] for row in self.db.execute("SELECT name FROM sqlite_master WHERE type='trigger'")}
        self.assertTrue(required_triggers.issubset(present))

    def test_schema_file_has_no_absolute_path_or_frontend_token_columns(self) -> None:
        columns = {row[1] for row in self.db.execute("PRAGMA table_info(operations)")}
        self.assertFalse({"absolute_path", "grant_id", "password", "webview_token"} & columns)
        input_columns = {row[1] for row in self.db.execute("PRAGMA table_info(operation_inputs)")}
        self.assertIn("relative_components", input_columns)
        self.assertNotIn("absolute_path", input_columns)


if __name__ == "__main__":
    unittest.main(verbosity=2)
