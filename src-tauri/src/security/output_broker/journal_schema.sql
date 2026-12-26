-- FileForge durable operation journal, schema version 1.
-- This is deliberately separate from the disposable directory-scan manifest.
-- Do not store absolute paths, frontend grant IDs, passwords, or unredacted diagnostics.
PRAGMA application_id = 1179012938; -- 'FFOJ'
PRAGMA user_version = 1;


-- The Rust wrapper writes SHA-256(JOURNAL_SCHEMA) in the same schema-install transaction.
-- open_existing refuses a database whose schema bytes do not match this build.
CREATE TABLE journal_metadata (
    metadata_key TEXT PRIMARY KEY NOT NULL CHECK(metadata_key = 'schema_sha256'),
    metadata_value BLOB NOT NULL CHECK(length(metadata_value) = 32)
) WITHOUT ROWID;

CREATE TABLE operations (
    operation_id TEXT PRIMARY KEY NOT NULL
        CHECK(length(operation_id) = 32 AND operation_id NOT GLOB '*[^0-9a-f]*'),
    owner_window TEXT NOT NULL
        CHECK(length(owner_window) BETWEEN 1 AND 64),
    operation_kind TEXT NOT NULL
        CHECK(operation_kind IN ('copy', 'move', 'archive_create', 'archive_extract', 'text_export', 'text_merge', 'image_export')),
    state TEXT NOT NULL
        CHECK(state IN ('planned', 'temp_created', 'writing', 'flushed', 'verified', 'publishing', 'published', 'completed', 'cancelled', 'failed', 'recovery_required')),
    destination_volume BLOB NOT NULL CHECK(length(destination_volume) = 8),
    destination_file_id BLOB NOT NULL CHECK(length(destination_file_id) = 16),
    destination_name_utf16 BLOB NOT NULL
        CHECK(length(destination_name_utf16) BETWEEN 2 AND 65534 AND length(destination_name_utf16) % 2 = 0),
    staging_name_utf16 BLOB NOT NULL
        CHECK(length(staging_name_utf16) BETWEEN 2 AND 65534 AND length(staging_name_utf16) % 2 = 0),
    temp_volume BLOB,
    temp_file_id BLOB,
    final_volume BLOB,
    final_file_id BLOB,
    staging_cleanup_state TEXT NOT NULL DEFAULT 'not_required'
        CHECK(staging_cleanup_state IN ('not_required', 'pending', 'complete', 'quarantined')),
    expected_bytes INTEGER CHECK(expected_bytes IS NULL OR expected_bytes >= 0),
    bytes_written INTEGER NOT NULL DEFAULT 0 CHECK(bytes_written >= 0),
    checkpoint_bytes INTEGER NOT NULL DEFAULT 0 CHECK(checkpoint_bytes >= 0 AND checkpoint_bytes <= bytes_written),
    checkpoint_sha256 BLOB CHECK(checkpoint_sha256 IS NULL OR length(checkpoint_sha256) = 32),
    bytes_verified INTEGER NOT NULL DEFAULT 0 CHECK(bytes_verified >= 0 AND bytes_verified <= bytes_written),
    output_sha256 BLOB CHECK(output_sha256 IS NULL OR length(output_sha256) = 32),
    terminal_error_code TEXT
        CHECK(terminal_error_code IS NULL OR terminal_error_code IN (
            'OUTPUT_ACCESS_DENIED', 'OUTPUT_SOURCE_CHANGED', 'OUTPUT_DESTINATION_CHANGED',
            'OUTPUT_NAME_CONFLICT', 'OUTPUT_UNSUPPORTED_FILESYSTEM', 'OUTPUT_DISK_FULL',
            'OUTPUT_CANCELLED', 'OUTPUT_VERIFY_MISMATCH', 'OUTPUT_RECOVERY_REQUIRED', 'OUTPUT_IO_FAILURE'
        )),
    created_at_ms INTEGER NOT NULL CHECK(created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK(updated_at_ms >= created_at_ms),
    revision INTEGER NOT NULL DEFAULT 0 CHECK(revision >= 0),
    CHECK((temp_volume IS NULL AND temp_file_id IS NULL) OR
          (length(temp_volume) = 8 AND length(temp_file_id) = 16)),
    CHECK((final_volume IS NULL AND final_file_id IS NULL) OR
          (length(final_volume) = 8 AND length(final_file_id) = 16)),
    CHECK((checkpoint_bytes = 0 AND checkpoint_sha256 IS NULL) OR
          (checkpoint_bytes > 0 AND length(checkpoint_sha256) = 32)),
    CHECK((bytes_verified = 0 AND output_sha256 IS NULL) OR
          (bytes_verified > 0 AND length(output_sha256) = 32) OR
          (bytes_verified = 0 AND length(output_sha256) = 32))
);

CREATE UNIQUE INDEX one_active_name_per_destination
ON operations(destination_volume, destination_file_id, destination_name_utf16)
WHERE state NOT IN ('completed', 'cancelled', 'failed') OR staging_cleanup_state IN ('pending', 'quarantined');

CREATE INDEX operations_recovery_queue
ON operations(state, updated_at_ms)
WHERE state NOT IN ('completed', 'cancelled', 'failed') OR staging_cleanup_state IN ('pending', 'quarantined');

-- Input paths are relative component sequences encoded losslessly as UTF-16LE.
-- A resume always requires a fresh native source grant and identity revalidation;
-- no long-lived grant token or absolute path is persisted.
CREATE TABLE operation_inputs (
    operation_id TEXT NOT NULL REFERENCES operations(operation_id),
    input_sequence INTEGER NOT NULL CHECK(input_sequence >= 0),
    source_root_volume BLOB NOT NULL CHECK(length(source_root_volume) = 8),
    source_root_file_id BLOB NOT NULL CHECK(length(source_root_file_id) = 16),
    relative_components BLOB NOT NULL CHECK(length(relative_components) >= 4),
    source_volume BLOB NOT NULL CHECK(length(source_volume) = 8),
    source_file_id BLOB NOT NULL CHECK(length(source_file_id) = 16),
    source_size_bytes INTEGER NOT NULL CHECK(source_size_bytes >= 0),
    source_creation_time INTEGER NOT NULL,
    source_last_write_time INTEGER NOT NULL,
    source_change_time INTEGER NOT NULL,
    source_attributes INTEGER NOT NULL CHECK(source_attributes BETWEEN 0 AND 4294967295),
    source_sha256 BLOB CHECK(source_sha256 IS NULL OR length(source_sha256) = 32),
    PRIMARY KEY(operation_id, input_sequence)
) WITHOUT ROWID;

-- State events are appended in the same SQLite transaction as their state change.
CREATE TABLE operation_events (
    event_sequence INTEGER PRIMARY KEY AUTOINCREMENT,
    operation_id TEXT NOT NULL REFERENCES operations(operation_id),
    from_state TEXT,
    to_state TEXT NOT NULL,
    event_kind TEXT NOT NULL CHECK(event_kind IN ('created', 'state_transition', 'checkpoint', 'cleanup')),
    checkpoint_bytes INTEGER,
    diagnostic_code TEXT,
    occurred_at_ms INTEGER NOT NULL CHECK(occurred_at_ms >= 0),
    CHECK(checkpoint_bytes IS NULL OR checkpoint_bytes >= 0),
    CHECK(diagnostic_code IS NULL OR diagnostic_code IN (
        'OUTPUT_ACCESS_DENIED', 'OUTPUT_SOURCE_CHANGED', 'OUTPUT_DESTINATION_CHANGED',
        'OUTPUT_NAME_CONFLICT', 'OUTPUT_UNSUPPORTED_FILESYSTEM', 'OUTPUT_DISK_FULL',
        'OUTPUT_CANCELLED', 'OUTPUT_VERIFY_MISMATCH', 'OUTPUT_RECOVERY_REQUIRED', 'OUTPUT_IO_FAILURE'
    ))
);
CREATE INDEX operation_events_by_operation
ON operation_events(operation_id, event_sequence);


CREATE TRIGGER operation_plan_immutable
BEFORE UPDATE OF owner_window, operation_kind, destination_volume, destination_file_id,
                 destination_name_utf16, staging_name_utf16, expected_bytes, created_at_ms
ON operations
BEGIN
    SELECT RAISE(ABORT, 'operation plan fields are immutable');
END;

CREATE TRIGGER operation_updated_time_monotonic
BEFORE UPDATE OF updated_at_ms ON operations
WHEN NEW.updated_at_ms < OLD.updated_at_ms OR NEW.updated_at_ms < NEW.created_at_ms
BEGIN
    SELECT RAISE(ABORT, 'operation timestamps must be monotonic');
END;

CREATE TRIGGER operation_created_event
AFTER INSERT ON operations
BEGIN
    INSERT INTO operation_events(operation_id, from_state, to_state, event_kind, occurred_at_ms)
    VALUES(NEW.operation_id, NULL, NEW.state, 'created', NEW.created_at_ms);
END;

CREATE TRIGGER operation_state_transition_guard
BEFORE UPDATE OF state ON operations
WHEN NEW.state <> OLD.state AND (OLD.staging_cleanup_state = 'quarantined' OR NOT (
    (OLD.state = 'planned' AND NEW.state IN ('temp_created', 'cancelled', 'failed', 'recovery_required')) OR
    (OLD.state = 'temp_created' AND NEW.state IN ('writing', 'cancelled', 'failed', 'recovery_required')) OR
    (OLD.state = 'writing' AND NEW.state IN ('writing', 'flushed', 'cancelled', 'failed', 'recovery_required')) OR
    (OLD.state = 'flushed' AND NEW.state IN ('verified', 'cancelled', 'failed', 'recovery_required')) OR
    (OLD.state = 'verified' AND NEW.state IN ('publishing', 'cancelled', 'failed', 'recovery_required')) OR
    (OLD.state = 'publishing' AND NEW.state IN ('published', 'recovery_required')) OR
    (OLD.state = 'published' AND NEW.state IN ('completed', 'recovery_required')) OR
    (OLD.state = 'recovery_required' AND OLD.staging_cleanup_state <> 'quarantined' AND NEW.state IN ('writing', 'publishing', 'published', 'recovery_required')) OR
    (OLD.state = 'recovery_required' AND NEW.state = 'failed' AND OLD.staging_cleanup_state IN ('not_required', 'complete') AND OLD.final_file_id IS NULL)
))
BEGIN
    SELECT RAISE(ABORT, 'illegal operation state transition');
END;

CREATE TRIGGER operation_transition_preconditions
BEFORE UPDATE OF state ON operations
WHEN NEW.state <> OLD.state AND (
    (NEW.state = 'temp_created' AND (NEW.temp_volume IS NULL OR NEW.temp_file_id IS NULL OR NEW.temp_volume <> NEW.destination_volume OR NEW.staging_cleanup_state <> 'pending')) OR
    (NEW.state = 'flushed' AND (NEW.bytes_written <> NEW.checkpoint_bytes OR (NEW.expected_bytes IS NOT NULL AND NEW.bytes_written <> NEW.expected_bytes))) OR
    (NEW.state = 'verified' AND (NEW.bytes_verified <> NEW.bytes_written OR NEW.output_sha256 IS NULL OR (NEW.expected_bytes IS NOT NULL AND NEW.bytes_verified <> NEW.expected_bytes))) OR
    (NEW.state = 'publishing' AND (NEW.temp_file_id IS NULL OR NEW.output_sha256 IS NULL OR NEW.bytes_verified <> NEW.bytes_written)) OR
    (NEW.state = 'published' AND (NEW.final_volume IS NULL OR NEW.final_file_id IS NULL OR NEW.final_volume <> NEW.temp_volume OR NEW.final_file_id <> NEW.temp_file_id OR NEW.staging_cleanup_state <> 'complete')) OR
    (NEW.state = 'completed' AND (NEW.final_volume IS NULL OR NEW.final_file_id IS NULL OR NEW.output_sha256 IS NULL OR NEW.bytes_verified <> NEW.bytes_written OR NEW.staging_cleanup_state <> 'complete' OR (NEW.expected_bytes IS NOT NULL AND NEW.bytes_verified <> NEW.expected_bytes))) OR
    (NEW.state = 'failed' AND OLD.state = 'recovery_required' AND (NEW.staging_cleanup_state NOT IN ('not_required', 'complete') OR NEW.final_file_id IS NOT NULL))
)
BEGIN
    SELECT RAISE(ABORT, 'operation state precondition not satisfied');
END;

-- Progress and identity fields may change only at their matching protocol boundary.
-- This prevents an otherwise-valid SQL UPDATE from rewriting a terminal record or
-- advancing progress after publication.
CREATE TRIGGER operation_mutation_state_guard
BEFORE UPDATE ON operations
WHEN
    (NEW.revision <> OLD.revision + 1) OR
    (NEW.bytes_written <> OLD.bytes_written AND NOT (OLD.state = 'writing' AND NEW.state = 'writing')) OR
    (NEW.checkpoint_bytes <> OLD.checkpoint_bytes AND NOT (OLD.state = 'writing' AND NEW.state = 'writing')) OR
    (NEW.checkpoint_sha256 IS NOT OLD.checkpoint_sha256 AND NOT (OLD.state = 'writing' AND NEW.state = 'writing')) OR
    (NEW.checkpoint_bytes = OLD.checkpoint_bytes AND NEW.checkpoint_sha256 IS NOT OLD.checkpoint_sha256) OR
    (NEW.checkpoint_bytes <> OLD.checkpoint_bytes AND NEW.checkpoint_sha256 IS OLD.checkpoint_sha256) OR
    (NEW.bytes_verified <> OLD.bytes_verified AND NOT (OLD.state = 'flushed' AND NEW.state = 'verified')) OR
    (NEW.output_sha256 IS NOT OLD.output_sha256 AND NOT (OLD.state = 'flushed' AND NEW.state = 'verified')) OR
    ((NEW.temp_volume IS NOT OLD.temp_volume OR NEW.temp_file_id IS NOT OLD.temp_file_id)
        AND NOT (OLD.state = 'planned' AND NEW.state = 'temp_created')) OR
    ((NEW.final_volume IS NOT OLD.final_volume OR NEW.final_file_id IS NOT OLD.final_file_id)
        AND NOT (OLD.state IN ('publishing', 'recovery_required') AND NEW.state = 'published')) OR
    (NEW.staging_cleanup_state IS NOT OLD.staging_cleanup_state AND NOT (
        (OLD.state = 'planned' AND NEW.state = 'temp_created' AND OLD.staging_cleanup_state = 'not_required' AND NEW.staging_cleanup_state = 'pending') OR
        (OLD.state = 'publishing' AND NEW.state = 'published' AND OLD.staging_cleanup_state = 'pending' AND NEW.staging_cleanup_state = 'complete') OR
        (OLD.state IN ('cancelled', 'failed') AND OLD.staging_cleanup_state = 'pending' AND NEW.staging_cleanup_state IN ('complete', 'quarantined')) OR
        (OLD.state = 'recovery_required' AND OLD.staging_cleanup_state = 'pending' AND NEW.staging_cleanup_state IN ('complete', 'quarantined') AND OLD.final_file_id IS NULL) OR
        (OLD.state = 'recovery_required' AND NEW.state = 'published' AND OLD.staging_cleanup_state = 'pending' AND NEW.staging_cleanup_state = 'complete')
    )) OR
    (NEW.terminal_error_code IS NOT OLD.terminal_error_code AND NOT (
        (OLD.terminal_error_code IS NULL AND NEW.terminal_error_code IS NOT NULL
            AND OLD.state <> NEW.state AND NEW.state IN ('cancelled', 'failed', 'recovery_required')) OR
        (OLD.state = 'recovery_required' AND NEW.state <> OLD.state AND NEW.terminal_error_code IS NULL)
    )) OR
    (OLD.state IN ('completed', 'cancelled', 'failed') AND NEW.state = OLD.state AND NEW.terminal_error_code IS NOT OLD.terminal_error_code)
BEGIN
    SELECT RAISE(ABORT, 'operation field cannot be mutated in this state or revision is not monotonic');
END;

CREATE TRIGGER operation_progress_monotonic
BEFORE UPDATE OF bytes_written, checkpoint_bytes, bytes_verified ON operations
WHEN NEW.bytes_written < OLD.bytes_written
  OR NEW.checkpoint_bytes < OLD.checkpoint_bytes
  OR NEW.bytes_verified < OLD.bytes_verified
  OR NEW.checkpoint_bytes > NEW.bytes_written
  OR NEW.bytes_verified > NEW.bytes_written
  OR (NEW.expected_bytes IS NOT NULL AND NEW.bytes_written > NEW.expected_bytes)
BEGIN
    SELECT RAISE(ABORT, 'operation progress must be monotonic and within expected size');
END;

CREATE TRIGGER operation_state_event
AFTER UPDATE OF state ON operations
WHEN NEW.state <> OLD.state
BEGIN
    INSERT INTO operation_events(operation_id, from_state, to_state, event_kind, diagnostic_code, occurred_at_ms)
    VALUES(NEW.operation_id, OLD.state, NEW.state, 'state_transition', COALESCE(NEW.terminal_error_code, OLD.terminal_error_code), NEW.updated_at_ms);
END;

CREATE TRIGGER operation_cleanup_event
AFTER UPDATE OF staging_cleanup_state ON operations
WHEN NEW.staging_cleanup_state <> OLD.staging_cleanup_state
BEGIN
    INSERT INTO operation_events(operation_id, from_state, to_state, event_kind, diagnostic_code, occurred_at_ms)
    VALUES(NEW.operation_id, OLD.state, NEW.state, 'cleanup', NEW.terminal_error_code, NEW.updated_at_ms);
END;

CREATE TRIGGER operation_checkpoint_event
AFTER UPDATE OF checkpoint_bytes ON operations
WHEN NEW.checkpoint_bytes > OLD.checkpoint_bytes
BEGIN
    INSERT INTO operation_events(operation_id, from_state, to_state, event_kind, checkpoint_bytes, occurred_at_ms)
    VALUES(NEW.operation_id, OLD.state, NEW.state, 'checkpoint', NEW.checkpoint_bytes, NEW.updated_at_ms);
END;

CREATE TRIGGER operation_inputs_only_while_planned
BEFORE INSERT ON operation_inputs
WHEN (SELECT state FROM operations WHERE operation_id = NEW.operation_id) <> 'planned'
BEGIN
    SELECT RAISE(ABORT, 'input manifest is immutable after execution begins');
END;

CREATE TRIGGER operation_inputs_no_update
BEFORE UPDATE ON operation_inputs BEGIN SELECT RAISE(ABORT, 'operation input records are immutable'); END;
CREATE TRIGGER operation_inputs_no_delete
BEFORE DELETE ON operation_inputs BEGIN SELECT RAISE(ABORT, 'operation input records are immutable'); END;
CREATE TRIGGER operation_events_no_update
BEFORE UPDATE ON operation_events BEGIN SELECT RAISE(ABORT, 'operation events are append-only'); END;
CREATE TRIGGER operation_events_no_delete
BEFORE DELETE ON operation_events BEGIN SELECT RAISE(ABORT, 'operation events are append-only'); END;
CREATE TRIGGER journal_metadata_no_update
BEFORE UPDATE ON journal_metadata BEGIN SELECT RAISE(ABORT, 'journal metadata is immutable'); END;
CREATE TRIGGER journal_metadata_no_delete
BEFORE DELETE ON journal_metadata BEGIN SELECT RAISE(ABORT, 'journal metadata is immutable'); END;
CREATE TRIGGER operations_no_delete
BEFORE DELETE ON operations BEGIN SELECT RAISE(ABORT, 'operation journal records are retained'); END;

PRAGMA user_version = 1;
