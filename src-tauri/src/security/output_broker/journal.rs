//! Crash-consistent operation journal, separate from the disposable directory scan manifest.
//!
//! The database records object identities and relative UTF-16 component sequences only.
//! It never stores absolute paths, live grant tokens, credentials or WebView-supplied paths.
//! The caller must flush the staging file and read back/hash each checkpoint BEFORE calling
//! `record_checkpoint`; this type cannot itself prove the OS file operation happened.

use super::super::secure_path::FileIdentity;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use sha2::{Digest, Sha256};
use std::fs::OpenOptions;
use std::io;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::Uuid;
use unicode_normalization::UnicodeNormalization;

const APPLICATION_ID: i64 = 0x46464F4A; // 'FFOJ'
const SCHEMA_VERSION: i64 = 1;
const JOURNAL_SCHEMA: &str = include_str!("journal_schema.sql");
const MAX_RELATIVE_COMPONENTS: usize = 4096;
const MAX_RELATIVE_COMPONENT_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JournalOperationKind {
    Copy,
    Move,
    ArchiveCreate,
    ArchiveExtract,
    TextExport,
    TextMerge,
    ImageExport,
}

impl JournalOperationKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Move => "move",
            Self::ArchiveCreate => "archive_create",
            Self::ArchiveExtract => "archive_extract",
            Self::TextExport => "text_export",
            Self::TextMerge => "text_merge",
            Self::ImageExport => "image_export",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JournalOperationState {
    Planned,
    TempCreated,
    Writing,
    Flushed,
    Verified,
    Publishing,
    Published,
    Completed,
    Cancelled,
    Failed,
    RecoveryRequired,
}

impl JournalOperationState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::TempCreated => "temp_created",
            Self::Writing => "writing",
            Self::Flushed => "flushed",
            Self::Verified => "verified",
            Self::Publishing => "publishing",
            Self::Published => "published",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::RecoveryRequired => "recovery_required",
        }
    }

    fn parse(value: &str) -> io::Result<Self> {
        match value {
            "planned" => Ok(Self::Planned),
            "temp_created" => Ok(Self::TempCreated),
            "writing" => Ok(Self::Writing),
            "flushed" => Ok(Self::Flushed),
            "verified" => Ok(Self::Verified),
            "publishing" => Ok(Self::Publishing),
            "published" => Ok(Self::Published),
            "completed" => Ok(Self::Completed),
            "cancelled" => Ok(Self::Cancelled),
            "failed" => Ok(Self::Failed),
            "recovery_required" => Ok(Self::RecoveryRequired),
            _ => Err(invalid_data("Unknown journal operation state")),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct JournalInput {
    pub input_sequence: u64,
    pub source_root_identity: FileIdentity,
    /// Original path components, relative to the user-selected root. Each UTF-16
    /// component is kept losslessly; this is never an absolute path or a grant token.
    pub relative_components: Vec<Vec<u16>>,
    pub source_identity: FileIdentity,
    pub size_bytes: u64,
    pub creation_time_100ns: i64,
    pub last_write_time_100ns: i64,
    pub change_time_100ns: i64,
    pub attributes: u32,
    pub source_sha256: Option<[u8; 32]>,
}

#[derive(Debug, Clone)]
pub(crate) struct JournalPlan {
    pub owner_window: String,
    pub kind: JournalOperationKind,
    pub destination_identity: FileIdentity,
    pub destination_name_utf16: Vec<u16>,
    pub expected_bytes: Option<u64>,
    pub inputs: Vec<JournalInput>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JournalCleanupState {
    NotRequired,
    Pending,
    Complete,
    Quarantined,
}

impl JournalCleanupState {
    fn parse(value: &str) -> io::Result<Self> {
        match value {
            "not_required" => Ok(Self::NotRequired),
            "pending" => Ok(Self::Pending),
            "complete" => Ok(Self::Complete),
            "quarantined" => Ok(Self::Quarantined),
            _ => Err(invalid_data("Unknown journal cleanup state")),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct JournalSnapshot {
    pub operation_id: String,
    pub owner_window: String,
    pub kind: JournalOperationKind,
    pub state: JournalOperationState,
    pub destination_identity: FileIdentity,
    pub destination_name_utf16: Vec<u16>,
    pub staging_name_utf16: Vec<u16>,
    pub temp_identity: Option<FileIdentity>,
    pub final_identity: Option<FileIdentity>,
    pub expected_bytes: Option<u64>,
    pub bytes_written: u64,
    pub checkpoint_bytes: u64,
    pub checkpoint_sha256: Option<[u8; 32]>,
    pub bytes_verified: u64,
    pub output_sha256: Option<[u8; 32]>,
    pub terminal_error_code: Option<String>,
    pub staging_cleanup_state: JournalCleanupState,
    pub revision: u64,
}

/// The connection is serialized because rusqlite::Connection is not Sync.
/// `SQLITE_OPEN_NO_MUTEX` is therefore safe only while every access goes through this mutex.
pub(crate) struct OperationJournal {
    connection: Mutex<Connection>,
}

impl OperationJournal {
    /// Create a new journal file without replacing an existing filesystem object.
    ///
    /// SECURITY: caller must pass a path in a verified, private app-data directory.
    /// This path-based constructor is scaffolding only and must not be wired to the
    /// production broker until the Windows directory-handle/ACL-backed open is done.
    pub(crate) fn create_new(path: &Path) -> io::Result<Self> {
        OpenOptions::new().write(true).create_new(true).open(path)?;
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        let connection = Connection::open_with_flags(path, flags).map_err(sql_error)?;
        configure_connection(&connection)?;
        connection.execute_batch("BEGIN IMMEDIATE;").map_err(sql_error)?;
        if let Err(error) = connection.execute_batch(JOURNAL_SCHEMA) {
            let _ = connection.execute_batch("ROLLBACK;");
            return Err(sql_error(error));
        }
        let schema_fingerprint: [u8; 32] = journal_schema_fingerprint();
        if let Err(error) = connection.execute(
            "INSERT INTO journal_metadata(metadata_key,metadata_value) VALUES('schema_sha256',?1)",
            params![schema_fingerprint.as_slice()],
        ) {
            let _ = connection.execute_batch("ROLLBACK;");
            return Err(sql_error(error));
        }
        connection.execute_batch("COMMIT;").map_err(sql_error)?;
        verify_connection(&connection)?;
        Ok(Self { connection: Mutex::new(connection) })
    }

    /// Open an existing journal and reject unknown versions or corruption.
    /// Identity/version are checked before changing any connection PRAGMA, so an
    /// unrelated SQLite database is never silently switched to DELETE journaling.
    /// No implicit migration is performed during recovery.
    pub(crate) fn open_existing(path: &Path) -> io::Result<Self> {
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        let connection = Connection::open_with_flags(path, flags).map_err(sql_error)?;
        verify_schema_identity(&connection)?;
        configure_connection(&connection)?;
        verify_connection(&connection)?;
        Ok(Self { connection: Mutex::new(connection) })
    }

    pub(crate) fn create_operation(&self, plan: &JournalPlan) -> io::Result<JournalSnapshot> {
        validate_plan(plan)?;
        let now = now_ms()?;
        // The opaque operation identifier and staging basename are generated in
        // the native process. The WebView never chooses either value.
        let operation_id = Uuid::new_v4().simple().to_string();
        let stage_name = format!(".fileforge-stage-{operation_id}");
        let staging_name_utf16: Vec<u16> = stage_name.encode_utf16().collect();
        let destination_name = encode_utf16(&plan.destination_name_utf16);
        let staging_name = encode_utf16(&staging_name_utf16);
        let destination_volume = plan.destination_identity.volume_serial_number.to_le_bytes();
        let expected = plan.expected_bytes.map(to_sql_i64).transpose()?;

        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql_error)?;
        transaction.execute(
            "INSERT INTO operations(
                operation_id,owner_window,operation_kind,state,destination_volume,destination_file_id,
                destination_name_utf16,staging_name_utf16,expected_bytes,created_at_ms,updated_at_ms
             ) VALUES(?1,?2,?3,'planned',?4,?5,?6,?7,?8,?9,?9)",
            params![
                operation_id,
                plan.owner_window,
                plan.kind.as_str(),
                destination_volume.as_slice(),
                plan.destination_identity.file_id.as_slice(),
                destination_name,
                staging_name,
                expected,
                now,
            ],
        ).map_err(sql_error)?;

        for input in &plan.inputs {
            let components = encode_relative_components(&input.relative_components)?;
            transaction.execute(
                "INSERT INTO operation_inputs(
                    operation_id,input_sequence,source_root_volume,source_root_file_id,relative_components,
                    source_volume,source_file_id,source_size_bytes,source_creation_time,source_last_write_time,
                    source_change_time,source_attributes,source_sha256
                 ) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![
                    operation_id,
                    to_sql_i64(input.input_sequence)?,
                    input.source_root_identity.volume_serial_number.to_le_bytes().as_slice(),
                    input.source_root_identity.file_id.as_slice(),
                    components,
                    input.source_identity.volume_serial_number.to_le_bytes().as_slice(),
                    input.source_identity.file_id.as_slice(),
                    to_sql_i64(input.size_bytes)?,
                    input.creation_time_100ns,
                    input.last_write_time_100ns,
                    input.change_time_100ns,
                    i64::from(input.attributes),
                    input.source_sha256.as_ref().map(|hash| hash.as_slice()),
                ],
            ).map_err(sql_error)?;
        }
        transaction.commit().map_err(sql_error)?;
        drop(connection);
        self.snapshot(&operation_id)
    }

    /// Call only after a same-volume, exclusive, handle-relative temporary file
    /// has been created and its file ID queried from the returned handle.
    pub(crate) fn record_temp_created(&self, operation_id: &str, identity: FileIdentity) -> io::Result<()> {
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='temp_created',temp_volume=?1,temp_file_id=?2,staging_cleanup_state='pending',updated_at_ms=?3,revision=revision+1
             WHERE operation_id=?4 AND state='planned' AND destination_volume=?1",
            params![identity.volume_serial_number.to_le_bytes().as_slice(), identity.file_id.as_slice(), now, operation_id],
        )
    }

    pub(crate) fn begin_writing(&self, operation_id: &str) -> io::Result<()> {
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='writing',updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND state='temp_created' AND temp_file_id IS NOT NULL",
            params![now, operation_id],
        )
    }

    /// Resume only with evidence gathered from a freshly reopened, handle-relative
    /// staging object AFTER truncating any uncheckpointed suffix. The observed ID,
    /// exact resulting length and prefix SHA-256 must match the immutable identity
    /// and durable checkpoint in the same SQL UPDATE that changes the state.
    pub(crate) fn resume_writing_from_checkpoint(
        &self,
        operation_id: &str,
        observed_identity: FileIdentity,
        observed_size_bytes: u64,
        observed_prefix_sha256: [u8; 32],
    ) -> io::Result<()> {
        let observed_size = to_sql_i64(observed_size_bytes)?;
        if observed_size_bytes == 0 {
            if observed_prefix_sha256 != super::recovery::EMPTY_SHA256 {
                return Err(invalid_input("Empty staging checkpoint has an invalid SHA-256 read-back"));
            }
        }
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='writing',terminal_error_code=NULL,updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND state='recovery_required' AND staging_cleanup_state='pending'
               AND temp_volume=?3 AND temp_file_id=?4
               AND bytes_written=?5 AND checkpoint_bytes=?5
               AND ((?5=0 AND checkpoint_sha256 IS NULL) OR (?5>0 AND checkpoint_sha256=?6))",
            params![
                now,
                operation_id,
                observed_identity.volume_serial_number.to_le_bytes().as_slice(),
                observed_identity.file_id.as_slice(),
                observed_size,
                (observed_size_bytes > 0).then_some(observed_prefix_sha256.as_slice()),
            ],
        )
    }

    /// Persist only a completed checkpoint: the caller must have flushed the file,
    /// re-opened/read it through the verified handle and computed this prefix hash.
    /// A later crash can resume only after the actual staging file identity, length
    /// and prefix hash have been revalidated against this record.
    pub(crate) fn record_checkpoint(
        &self,
        operation_id: &str,
        durable_bytes: u64,
        prefix_sha256: [u8; 32],
    ) -> io::Result<()> {
        if durable_bytes == 0 {
            return Err(invalid_input("A zero-byte output uses the initial zero checkpoint and must not append a zero-length checkpoint"));
        }
        let durable = to_sql_i64(durable_bytes)?;
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET bytes_written=?1,checkpoint_bytes=?1,checkpoint_sha256=?2,
                 updated_at_ms=?3,revision=revision+1
             WHERE operation_id=?4 AND state='writing' AND checkpoint_bytes<?1
               AND (expected_bytes IS NULL OR expected_bytes>=?1)",
            params![durable, prefix_sha256.as_slice(), now, operation_id],
        )
    }

    pub(crate) fn mark_flushed(&self, operation_id: &str) -> io::Result<()> {
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='flushed',updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND state='writing'",
            params![now, operation_id],
        )
    }

    /// `output_sha256` is the hash of a complete read-back from the staging handle,
    /// not the incremental writer's in-memory hash state.
    pub(crate) fn mark_verified(
        &self,
        operation_id: &str,
        verified_bytes: u64,
        output_sha256: [u8; 32],
    ) -> io::Result<()> {
        let verified = to_sql_i64(verified_bytes)?;
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='verified',bytes_verified=?1,output_sha256=?2,
                 updated_at_ms=?3,revision=revision+1
             WHERE operation_id=?4 AND state='flushed' AND bytes_written=?1
               AND (expected_bytes IS NULL OR expected_bytes=?1)",
            params![verified, output_sha256.as_slice(), now, operation_id],
        )
    }

    /// Persist publication intent only after a fresh read-back through the verified
    /// staging handle. The observed object identity, exact size and SHA-256 must all
    /// match the durable `verified` record (including after a recovery-required state).
    pub(crate) fn begin_publish(
        &self,
        operation_id: &str,
        verified_temp_identity: FileIdentity,
        verified_size_bytes: u64,
        verified_sha256: [u8; 32],
    ) -> io::Result<()> {
        let verified_size = to_sql_i64(verified_size_bytes)?;
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='publishing',terminal_error_code=CASE WHEN state='recovery_required' THEN NULL ELSE terminal_error_code END,updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND state IN ('verified','recovery_required') AND staging_cleanup_state='pending'
               AND temp_volume=?3 AND temp_file_id=?4
               AND bytes_written=?5 AND bytes_verified=?5 AND output_sha256=?6
               AND (expected_bytes IS NULL OR expected_bytes=?5)",
            params![
                now,
                operation_id,
                verified_temp_identity.volume_serial_number.to_le_bytes().as_slice(),
                verified_temp_identity.file_id.as_slice(),
                verified_size,
                verified_sha256.as_slice(),
            ],
        )
    }

    /// Acknowledge publication only after the final-name handle reports the exact
    /// same file ID, full length and read-back hash as the verified staging object.
    pub(crate) fn record_published(
        &self,
        operation_id: &str,
        identity: FileIdentity,
        observed_size_bytes: u64,
        observed_sha256: [u8; 32],
    ) -> io::Result<()> {
        let observed_size = to_sql_i64(observed_size_bytes)?;
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='published',final_volume=?1,final_file_id=?2,staging_cleanup_state='complete',
                 updated_at_ms=?3,revision=revision+1
             WHERE operation_id=?4 AND state='publishing'
               AND temp_volume=?1 AND temp_file_id=?2
               AND bytes_written=?5 AND bytes_verified=?5 AND output_sha256=?6
               AND (expected_bytes IS NULL OR expected_bytes=?5)",
            params![
                identity.volume_serial_number.to_le_bytes().as_slice(),
                identity.file_id.as_slice(),
                now,
                operation_id,
                observed_size,
                observed_sha256.as_slice(),
            ],
        )
    }

    /// Complete only after a fresh final-name handle still reports the journaled
    /// file identity, length and SHA-256. This closes the gap between publication
    /// acknowledgement and terminal completion.
    pub(crate) fn complete(
        &self,
        operation_id: &str,
        observed_final_identity: FileIdentity,
        observed_size_bytes: u64,
        observed_sha256: [u8; 32],
    ) -> io::Result<()> {
        let observed_size = to_sql_i64(observed_size_bytes)?;
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='completed',updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND state='published'
               AND final_volume=?3 AND final_file_id=?4
               AND bytes_written=?5 AND bytes_verified=?5 AND output_sha256=?6
               AND (expected_bytes IS NULL OR expected_bytes=?5)",
            params![
                now,
                operation_id,
                observed_final_identity.volume_serial_number.to_le_bytes().as_slice(),
                observed_final_identity.file_id.as_slice(),
                observed_size,
                observed_sha256.as_slice(),
            ],
        )
    }

    pub(crate) fn cancel_before_publish(&self, operation_id: &str) -> io::Result<()> {
        self.set_terminal(operation_id, "cancelled", "OUTPUT_CANCELLED", "'planned','temp_created','writing','flushed','verified'")
    }

    pub(crate) fn fail_before_publish(&self, operation_id: &str, code: &'static str) -> io::Result<()> {
        validate_error_code(code)?;
        self.set_terminal(operation_id, "failed", code, "'planned','temp_created','writing','flushed','verified'")
    }

    pub(crate) fn require_recovery(&self, operation_id: &str, code: &'static str) -> io::Result<()> {
        validate_error_code(code)?;
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='recovery_required',terminal_error_code=?1,
                 updated_at_ms=?2,revision=revision+1
             WHERE operation_id=?3 AND state NOT IN ('completed','cancelled','failed')",
            params![code, now, operation_id],
        )
    }

    /// Record cleanup only after the executor revalidated the destination-parent
    /// identity and either (a) opened the staging leaf handle-relatively, matched
    /// its recorded file ID, deleted through that verified handle, and confirmed
    /// the name is absent, or (b) confirmed the staging name was already absent.
    /// A different or ambiguous object must be quarantined, never acknowledged.
    /// This method never deletes anything itself.
    pub(crate) fn complete_verified_staging_cleanup(&self, operation_id: &str) -> io::Result<()> {
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET staging_cleanup_state='complete',updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND (state IN ('cancelled','failed') OR (state='recovery_required' AND staging_cleanup_state='pending'))
               AND staging_cleanup_state='pending' AND final_file_id IS NULL",
            params![now, operation_id],
        )
    }

    /// Preserve an ambiguous artifact for manual recovery; never guess that it is
    /// safe to delete based on a name alone.
    pub(crate) fn quarantine_staging_artifact(&self, operation_id: &str) -> io::Result<()> {
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET staging_cleanup_state='quarantined',updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND state IN ('cancelled','failed','recovery_required')
               AND staging_cleanup_state='pending'",
            params![now, operation_id],
        )
    }

    /// Resolve a recovery-required operation as failed only after identity-checked
    /// cleanup has completed and no final object was published.
    pub(crate) fn finalize_recovery_without_output(&self, operation_id: &str) -> io::Result<()> {
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='failed',updated_at_ms=?1,revision=revision+1
             WHERE operation_id=?2 AND state='recovery_required'
               AND staging_cleanup_state IN ('not_required','complete') AND final_file_id IS NULL",
            params![now, operation_id],
        )
    }

    /// Accept a recovered rename only after a fresh final-name handle confirms the
    /// exact staging file ID, full length and read-back SHA-256 recorded before crash.
    pub(crate) fn record_recovered_published(
        &self,
        operation_id: &str,
        identity: FileIdentity,
        observed_size_bytes: u64,
        observed_sha256: [u8; 32],
    ) -> io::Result<()> {
        let observed_size = to_sql_i64(observed_size_bytes)?;
        let now = now_ms()?;
        self.update(
            "UPDATE operations SET state='published',final_volume=?1,final_file_id=?2,
                 staging_cleanup_state='complete',terminal_error_code=CASE WHEN state='recovery_required' THEN NULL ELSE terminal_error_code END,updated_at_ms=?3,revision=revision+1
             WHERE operation_id=?4 AND state IN ('publishing','recovery_required')
               AND temp_volume=?1 AND temp_file_id=?2
               AND bytes_written=?5 AND bytes_verified=?5 AND output_sha256=?6
               AND (expected_bytes IS NULL OR expected_bytes=?5)",
            params![
                identity.volume_serial_number.to_le_bytes().as_slice(),
                identity.file_id.as_slice(),
                now,
                operation_id,
                observed_size,
                observed_sha256.as_slice(),
            ],
        )
    }

    pub(crate) fn snapshot(&self, operation_id: &str) -> io::Result<JournalSnapshot> {
        let connection = self.lock()?;
        let snapshot = connection.query_row(
            "SELECT operation_id,owner_window,operation_kind,state,destination_volume,destination_file_id,
                    destination_name_utf16,staging_name_utf16,temp_volume,temp_file_id,final_volume,final_file_id,
                    expected_bytes,bytes_written,checkpoint_bytes,checkpoint_sha256,bytes_verified,output_sha256,
                    terminal_error_code,staging_cleanup_state,revision
             FROM operations WHERE operation_id=?1",
            [operation_id], row_to_snapshot,
        ).optional().map_err(sql_error)?;
        snapshot.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Operation journal entry was not found"))
    }

    pub(crate) fn incomplete(&self) -> io::Result<Vec<JournalSnapshot>> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT operation_id,owner_window,operation_kind,state,destination_volume,destination_file_id,
                    destination_name_utf16,staging_name_utf16,temp_volume,temp_file_id,final_volume,final_file_id,
                    expected_bytes,bytes_written,checkpoint_bytes,checkpoint_sha256,bytes_verified,output_sha256,
                    terminal_error_code,staging_cleanup_state,revision
             FROM operations WHERE state NOT IN ('completed','cancelled','failed') OR staging_cleanup_state IN ('pending','quarantined') ORDER BY created_at_ms,operation_id"
        ).map_err(sql_error)?;
        let rows = statement.query_map([], row_to_snapshot).map_err(sql_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql_error)
    }

    fn set_terminal(&self, operation_id: &str, state: &'static str, code: &'static str, from: &'static str) -> io::Result<()> {
        let now = now_ms()?;
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql_error)?;
        let sql = format!(
            "UPDATE operations SET state=?1,terminal_error_code=?2,staging_cleanup_state=CASE WHEN temp_file_id IS NOT NULL THEN 'pending' ELSE 'not_required' END,updated_at_ms=?3,revision=revision+1
             WHERE operation_id=?4 AND state IN ({from})"
        );
        let changed = transaction.execute(&sql, params![state, code, now, operation_id]).map_err(sql_error)?;
        if changed != 1 { return Err(invalid_transition("Operation is not in a cancellable/failable state")); }
        transaction.commit().map_err(sql_error)
    }

    fn update(&self, sql: &str, values: impl rusqlite::Params) -> io::Result<()> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql_error)?;
        let changed = transaction.execute(sql, values).map_err(sql_error)?;
        if changed != 1 { return Err(invalid_transition("Operation journal state or identity precondition failed")); }
        transaction.commit().map_err(sql_error)
    }

    fn lock(&self) -> io::Result<std::sync::MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|_| io::Error::other("Operation journal connection is poisoned"))
    }
}

/// Normalize source line endings before hashing so the schema fingerprint is
/// stable when the repository is checked out with CRLF on Windows.
fn journal_schema_fingerprint() -> [u8; 32] {
    let normalized = JOURNAL_SCHEMA.replace("\r\n", "\n");
    Sha256::digest(normalized.as_bytes()).into()
}

fn configure_connection(connection: &Connection) -> io::Result<()> {
    connection.busy_timeout(Duration::from_secs(5)).map_err(sql_error)?;
    connection.execute_batch(
        "PRAGMA foreign_keys=ON;
         PRAGMA trusted_schema=OFF;
         PRAGMA secure_delete=ON;
         PRAGMA temp_store=MEMORY;
         PRAGMA cache_size=-4096;
         PRAGMA mmap_size=0;
         PRAGMA journal_mode=DELETE;
         PRAGMA synchronous=EXTRA;"
    ).map_err(sql_error)
}

fn verify_schema_identity(connection: &Connection) -> io::Result<()> {
    let application_id: i64 = connection.query_row("PRAGMA application_id", [], |row| row.get(0)).map_err(sql_error)?;
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0)).map_err(sql_error)?;
    if application_id != APPLICATION_ID || version != SCHEMA_VERSION {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Operation journal identity or schema version is unsupported"));
    }
    let recorded_fingerprint: Vec<u8> = connection.query_row(
        "SELECT metadata_value FROM journal_metadata WHERE metadata_key='schema_sha256'",
        [],
        |row| row.get(0),
    ).map_err(sql_error)?;
    let expected_fingerprint: [u8; 32] = journal_schema_fingerprint();
    if recorded_fingerprint.as_slice() != expected_fingerprint.as_slice() {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Operation journal schema fingerprint does not match this application build"));
    }
    for (object_type, object_name) in REQUIRED_SCHEMA_OBJECTS {
        let present: i64 = connection.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type=?1 AND name=?2",
            params![object_type, object_name],
            |row| row.get(0),
        ).map_err(sql_error)?;
        if present != 1 {
            return Err(invalid_data("Operation journal is missing a required schema object"));
        }
    }
    verify_schema_objects_match_compiled_schema(connection)?;
    Ok(())
}

type JournalSchemaObject = (String, String, String, Option<String>);

fn read_journal_schema_objects(connection: &Connection) -> io::Result<Vec<JournalSchemaObject>> {
    let mut statement = connection.prepare(
        "SELECT type,name,tbl_name,sql FROM sqlite_master
         WHERE name NOT LIKE 'sqlite_%' ORDER BY type,name"
    ).map_err(sql_error)?;
    let rows = statement.query_map([], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    }).map_err(sql_error)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(sql_error)
}

/// The stored fingerprint proves which schema source version the file claims to
/// use; it does not prove that sqlite_master still contains those definitions.
/// Compare every application-owned table/index/trigger against a fresh in-memory
/// database built from this binary's embedded schema. This detects a dropped or
/// rewritten trigger even when an attacker leaves the metadata fingerprint intact.
fn verify_schema_objects_match_compiled_schema(connection: &Connection) -> io::Result<()> {
    let expected = Connection::open_in_memory().map_err(sql_error)?;
    expected.execute_batch(JOURNAL_SCHEMA).map_err(sql_error)?;
    if read_journal_schema_objects(connection)? != read_journal_schema_objects(&expected)? {
        return Err(invalid_data("Operation journal schema object definitions differ from the compiled schema"));
    }
    Ok(())
}

const REQUIRED_SCHEMA_OBJECTS: &[(&str, &str)] = &[
    ("table", "journal_metadata"),
    ("table", "operations"),
    ("table", "operation_inputs"),
    ("table", "operation_events"),
    ("index", "one_active_name_per_destination"),
    ("index", "operations_recovery_queue"),
    ("index", "operation_events_by_operation"),
    ("trigger", "operation_plan_immutable"),
    ("trigger", "operation_updated_time_monotonic"),
    ("trigger", "operation_created_event"),
    ("trigger", "operation_state_transition_guard"),
    ("trigger", "operation_transition_preconditions"),
    ("trigger", "operation_mutation_state_guard"),
    ("trigger", "operation_progress_monotonic"),
    ("trigger", "operation_state_event"),
    ("trigger", "operation_cleanup_event"),
    ("trigger", "operation_checkpoint_event"),
    ("trigger", "operation_inputs_only_while_planned"),
    ("trigger", "operation_inputs_no_update"),
    ("trigger", "operation_inputs_no_delete"),
    ("trigger", "operation_events_no_update"),
    ("trigger", "operation_events_no_delete"),
    ("trigger", "journal_metadata_no_update"),
    ("trigger", "journal_metadata_no_delete"),
    ("trigger", "operations_no_delete"),
];

fn verify_connection(connection: &Connection) -> io::Result<()> {
    verify_schema_identity(connection)?;
    let journal_mode: String = connection.query_row("PRAGMA journal_mode", [], |row| row.get(0)).map_err(sql_error)?;
    let synchronous: i64 = connection.query_row("PRAGMA synchronous", [], |row| row.get(0)).map_err(sql_error)?;
    let foreign_keys: i64 = connection.query_row("PRAGMA foreign_keys", [], |row| row.get(0)).map_err(sql_error)?;
    let trusted_schema: i64 = connection.query_row("PRAGMA trusted_schema", [], |row| row.get(0)).map_err(sql_error)?;
    let secure_delete: i64 = connection.query_row("PRAGMA secure_delete", [], |row| row.get(0)).map_err(sql_error)?;
    let temp_store: i64 = connection.query_row("PRAGMA temp_store", [], |row| row.get(0)).map_err(sql_error)?;
    let cache_size: i64 = connection.query_row("PRAGMA cache_size", [], |row| row.get(0)).map_err(sql_error)?;
    let mmap_size: i64 = connection.query_row("PRAGMA mmap_size", [], |row| row.get(0)).map_err(sql_error)?;
    if !journal_mode.eq_ignore_ascii_case("delete") || synchronous != 3
        || foreign_keys != 1 || trusted_schema != 0 || secure_delete != 1
        || temp_store != 2 || cache_size != -4096 || mmap_size != 0
    {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Operation journal identity, schema or SQLite hardening profile is unsupported"));
    }
    let integrity: String = connection.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0)).map_err(sql_error)?;
    if integrity != "ok" {
        return Err(invalid_data("Operation journal full integrity check failed"));
    }

    // Neither quick_check nor integrity_check validates foreign-key relationships.
    // A previous connection with foreign_keys=OFF could have persisted orphan rows;
    // enabling the pragma on this connection does not repair or retroactively check them.
    let mut statement = connection.prepare("PRAGMA foreign_key_check").map_err(sql_error)?;
    let mut rows = statement.query([]).map_err(sql_error)?;
    if rows.next().map_err(sql_error)?.is_some() {
        return Err(invalid_data("Operation journal foreign-key integrity check failed"));
    }
    Ok(())
}

fn validate_plan(plan: &JournalPlan) -> io::Result<()> {
    if plan.owner_window.is_empty() || plan.owner_window.len() > 64
        || !plan.owner_window.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(invalid_input("Invalid operation owner window"));
    }
    validate_output_basename(&plan.destination_name_utf16)?;
    if plan.expected_bytes.is_some_and(|bytes| bytes > i64::MAX as u64) {
        return Err(invalid_input("Expected output size exceeds SQLite's signed integer range"));
    }
    let mut seen_sequences = std::collections::HashSet::with_capacity(plan.inputs.len());
    for input in &plan.inputs {
        if !seen_sequences.insert(input.input_sequence) {
            return Err(invalid_input("Duplicate source sequence in operation plan"));
        }
        if input.source_root_identity.volume_serial_number != input.source_identity.volume_serial_number {
            return Err(invalid_input("Source identity volume does not match its selected root"));
        }
        if input.size_bytes > i64::MAX as u64 {
            return Err(invalid_input("Source size exceeds SQLite's signed integer range"));
        }
        encode_relative_components(&input.relative_components)?;
    }
    Ok(())
}

fn validate_output_basename(units: &[u16]) -> io::Result<()> {
    if units.is_empty() || units.len() > 255 || units == [b'.' as u16] || units == [b'.' as u16, b'.' as u16] {
        return Err(invalid_input("Output name must be one non-empty Windows filename component"));
    }
    if units.last().is_some_and(|unit| *unit == b'.' as u16 || *unit == b' ' as u16) {
        return Err(invalid_input("Output names cannot end in a dot or space"));
    }
    if units.iter().any(|unit| *unit == 0 || *unit < 32 || (0x7f..=0x9f).contains(unit)
        || matches!(*unit, 0x3c | 0x3e | 0x22 | 0x7c | 0x3f | 0x2a | 0x2f | 0x5c | 0x3a
            | 0x061c | 0x200e | 0x200f | 0x202a..=0x202e | 0x2066..=0x2069))
    {
        return Err(invalid_input("Output name contains a reserved Windows character or bidi control"));
    }
    // Reject malformed UTF-16 and non-NFC output names. Source names remain
    // stored losslessly; only newly published names use this canonical policy.
    let text = String::from_utf16(units).map_err(|_| invalid_input("Output name contains malformed UTF-16"))?;
    if text.nfc().ne(text.chars()) {
        return Err(invalid_input("Output name must be Unicode NFC-normalized"));
    }
    // Windows device names remain reserved even when spaces appear before the
    // extension (for example `CON .txt`). Win32 path parsing may trim them.
    let stem = text.split('.').next().unwrap_or_default()
        .trim_end_matches(|character| character == ' ' || character == '.')
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(suffix, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
            })
        });
    if reserved { return Err(invalid_input("Output name is a reserved DOS device name")); }
    Ok(())
}

fn encode_relative_components(components: &[Vec<u16>]) -> io::Result<Vec<u8>> {
    if components.is_empty() || components.len() > MAX_RELATIVE_COMPONENTS {
        return Err(invalid_input("Source relative path has an unsupported component count"));
    }
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(components.len() as u32).to_le_bytes());
    for component in components {
        if component.is_empty() || component.len() > 32767
            || component == &[b'.' as u16] || component == &[b'.' as u16, b'.' as u16]
            || component.iter().any(|unit| *unit == 0 || matches!(*unit, 0x2f | 0x5c | 0x3a))
        {
            return Err(invalid_input("Source relative path contains an invalid component"));
        }
        let component_bytes = component.len().checked_mul(2)
            .ok_or_else(|| invalid_input("Source path component length overflow"))?;
        let component_len = u32::try_from(component.len())
            .map_err(|_| invalid_input("Source path component is too long"))?;
        let next_len = bytes.len().checked_add(4).and_then(|n| n.checked_add(component_bytes))
            .filter(|n| *n <= MAX_RELATIVE_COMPONENT_BYTES)
            .ok_or_else(|| invalid_input("Source relative path exceeds the journal limit"))?;
        bytes.extend_from_slice(&component_len.to_le_bytes());
        for unit in component { bytes.extend_from_slice(&unit.to_le_bytes()); }
        debug_assert_eq!(bytes.len(), next_len);
    }
    Ok(bytes)
}

fn encode_utf16(units: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(units.len() * 2);
    for unit in units { bytes.extend_from_slice(&unit.to_le_bytes()); }
    bytes
}

fn decode_utf16(bytes: &[u8]) -> io::Result<Vec<u16>> {
    if bytes.len() % 2 != 0 { return Err(invalid_data("Journal UTF-16 field has odd byte length")); }
    Ok(bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect())
}

fn row_to_snapshot(row: &rusqlite::Row<'_>) -> rusqlite::Result<JournalSnapshot> {
    let destination_volume: Vec<u8> = row.get(4)?;
    let destination_file_id: Vec<u8> = row.get(5)?;
    let destination_name: Vec<u8> = row.get(6)?;
    let staging_name: Vec<u8> = row.get(7)?;
    let temp_volume: Option<Vec<u8>> = row.get(8)?;
    let temp_file_id: Option<Vec<u8>> = row.get(9)?;
    let final_volume: Option<Vec<u8>> = row.get(10)?;
    let final_file_id: Option<Vec<u8>> = row.get(11)?;
    let expected_bytes: Option<i64> = row.get(12)?;
    let bytes_written: i64 = row.get(13)?;
    let checkpoint_bytes: i64 = row.get(14)?;
    let checkpoint_hash: Option<Vec<u8>> = row.get(15)?;
    let bytes_verified: i64 = row.get(16)?;
    let output_hash: Option<Vec<u8>> = row.get(17)?;
    let temp_identity = pair_identity(temp_volume, temp_file_id)?;
    let final_identity = pair_identity(final_volume, final_file_id)?;
    let checkpoint_sha256 = optional_hash(checkpoint_hash)?;
    let output_sha256 = optional_hash(output_hash)?;
    let destination_identity = FileIdentity {
        volume_serial_number: decode_u64_blob(&destination_volume)?,
        file_id: decode_id_blob(&destination_file_id)?,
    };
    Ok(JournalSnapshot {
        operation_id: row.get(0)?,
        owner_window: row.get(1)?,
        kind: parse_kind(&row.get::<_, String>(2)?).map_err(to_sql_conversion_error)?,
        state: JournalOperationState::parse(&row.get::<_, String>(3)?).map_err(to_sql_conversion_error)?,
        destination_identity,
        destination_name_utf16: decode_utf16(&destination_name).map_err(to_sql_conversion_error)?,
        staging_name_utf16: decode_utf16(&staging_name).map_err(to_sql_conversion_error)?,
        temp_identity,
        final_identity,
        expected_bytes: optional_u64(expected_bytes)?,
        bytes_written: to_u64(bytes_written)?,
        checkpoint_bytes: to_u64(checkpoint_bytes)?,
        checkpoint_sha256,
        bytes_verified: to_u64(bytes_verified)?,
        output_sha256,
        terminal_error_code: row.get(18)?,
        staging_cleanup_state: JournalCleanupState::parse(&row.get::<_, String>(19)?).map_err(to_sql_conversion_error)?,
        revision: to_u64(row.get(20)?)?,
    })
}

fn parse_kind(value: &str) -> io::Result<JournalOperationKind> {
    match value {
        "copy" => Ok(JournalOperationKind::Copy),
        "move" => Ok(JournalOperationKind::Move),
        "archive_create" => Ok(JournalOperationKind::ArchiveCreate),
        "archive_extract" => Ok(JournalOperationKind::ArchiveExtract),
        "text_export" => Ok(JournalOperationKind::TextExport),
        "text_merge" => Ok(JournalOperationKind::TextMerge),
        "image_export" => Ok(JournalOperationKind::ImageExport),
        _ => Err(invalid_data("Unknown journal operation kind")),
    }
}

fn pair_identity(volume: Option<Vec<u8>>, file_id: Option<Vec<u8>>) -> rusqlite::Result<Option<FileIdentity>> {
    match (volume, file_id) {
        (None, None) => Ok(None),
        (Some(volume), Some(file_id)) => Ok(Some(FileIdentity {
            volume_serial_number: decode_u64_blob(&volume)?,
            file_id: decode_id_blob(&file_id)?,
        })),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

fn decode_u64_blob(bytes: &[u8]) -> rusqlite::Result<u64> {
    let array: [u8; 8] = bytes.try_into().map_err(|_| rusqlite::Error::InvalidQuery)?;
    Ok(u64::from_le_bytes(array))
}

fn decode_id_blob(bytes: &[u8]) -> rusqlite::Result<[u8; 16]> {
    bytes.try_into().map_err(|_| rusqlite::Error::InvalidQuery)
}

fn optional_hash(value: Option<Vec<u8>>) -> rusqlite::Result<Option<[u8; 32]>> {
    value.map(|bytes| bytes.try_into().map_err(|_| rusqlite::Error::InvalidQuery)).transpose()
}

fn optional_u64(value: Option<i64>) -> rusqlite::Result<Option<u64>> {
    value.map(to_u64).transpose()
}

fn to_u64(value: i64) -> rusqlite::Result<u64> {
    u64::try_from(value).map_err(|_| rusqlite::Error::InvalidQuery)
}

fn to_sql_i64(value: u64) -> io::Result<i64> {
    i64::try_from(value).map_err(|_| invalid_input("Value exceeds SQLite's signed 64-bit range"))
}

fn validate_error_code(code: &str) -> io::Result<()> {
    const ALLOWED: &[&str] = &[
        "OUTPUT_ACCESS_DENIED", "OUTPUT_SOURCE_CHANGED", "OUTPUT_DESTINATION_CHANGED",
        "OUTPUT_NAME_CONFLICT", "OUTPUT_UNSUPPORTED_FILESYSTEM", "OUTPUT_DISK_FULL",
        "OUTPUT_CANCELLED", "OUTPUT_VERIFY_MISMATCH", "OUTPUT_RECOVERY_REQUIRED", "OUTPUT_IO_FAILURE",
    ];
    if ALLOWED.contains(&code) { Ok(()) } else { Err(invalid_input("Unknown operation error code")) }
}

fn now_ms() -> io::Result<i64> {
    let millis = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|_| invalid_data("System clock is before Unix epoch"))?.as_millis();
    i64::try_from(millis).map_err(|_| invalid_data("System timestamp exceeds journal range"))
}

fn sql_error(error: rusqlite::Error) -> io::Error {
    io::Error::new(io::ErrorKind::Other, format!("SQLite operation journal error: {error}"))
}

fn to_sql_conversion_error(error: io::Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Blob, Box::new(error))
}

fn invalid_input(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidInput, message) }
fn invalid_data(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }
fn invalid_transition(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidInput, message) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_name_policy_rejects_reserved_and_path_like_components() {
        for value in [
            "CON.txt", "CON .txt", "PRN   .log", "nul", "COM1.log", "LPT³.txt",
            "bad:name", "trailing.", "trailing ", "../escape", "bidi-\u{202e}txt",
            "c1-\u{0085}name", "e\u{301}.txt",
        ] {
            assert!(validate_output_basename(&value.encode_utf16().collect::<Vec<_>>()).is_err(), "accepted {value:?}");
        }
        for value in ["report.txt", "архив.zip", "a b.txt", "résumé.txt"] {
            assert!(validate_output_basename(&value.encode_utf16().collect::<Vec<_>>()).is_ok(), "rejected {value:?}");
        }
    }

    #[test]
    fn open_existing_rejects_modified_schema_objects_with_unchanged_fingerprint() {
        let directory = tempfile::tempdir().expect("temporary journal directory");
        let journal_path = directory.path().join("operations.sqlite3");
        let journal = OperationJournal::create_new(&journal_path).expect("new operation journal");
        drop(journal);

        let connection = Connection::open(&journal_path).expect("open database for tampering fixture");
        connection.execute_batch(
            "DROP TRIGGER operation_plan_immutable;
             CREATE TRIGGER operation_plan_immutable BEFORE UPDATE OF owner_window ON operations
             BEGIN SELECT RAISE(ABORT, 'weakened plan guard'); END;"
        ).expect("replace immutable trigger while preserving schema fingerprint metadata");
        drop(connection);

        assert!(OperationJournal::open_existing(&journal_path).is_err(),
            "open must reject schema-object tampering even when the stored source fingerprint is unchanged");
    }

    #[test]
    fn record_checkpoint_requires_a_strictly_advancing_durable_offset() {
        let directory = tempfile::tempdir().expect("temporary journal directory");
        let journal_path = directory.path().join("operations.sqlite3");
        let journal = OperationJournal::create_new(&journal_path).expect("new operation journal");
        let plan = JournalPlan {
            owner_window: "main".to_owned(),
            kind: JournalOperationKind::Copy,
            destination_identity: FileIdentity { volume_serial_number: 1, file_id: [1; 16] },
            destination_name_utf16: "result.bin".encode_utf16().collect(),
            expected_bytes: Some(8),
            inputs: Vec::new(),
        };
        let created = journal.create_operation(&plan).expect("create operation plan");
        journal.record_temp_created(
            &created.operation_id,
            FileIdentity { volume_serial_number: 1, file_id: [2; 16] },
        ).expect("record staging handle identity");
        journal.begin_writing(&created.operation_id).expect("begin writing");
        let first = Sha256::digest(b"safe").into();
        journal.record_checkpoint(&created.operation_id, 4, first).expect("advance durable checkpoint");
        // A later offset must not be accepted unless its own prefix digest advances too.
        assert!(journal.record_checkpoint(&created.operation_id, 8, first).is_err());
        let replacement = Sha256::digest(b"evil").into();
        assert!(journal.record_checkpoint(&created.operation_id, 4, replacement).is_err());
        let snapshot = journal.snapshot(&created.operation_id).expect("read current operation");
        assert_eq!(snapshot.bytes_written, 4);
        assert_eq!(snapshot.checkpoint_bytes, 4);
        assert_eq!(snapshot.checkpoint_sha256, Some(first));
    }

    #[test]
    fn relative_path_encoding_is_component_delimited_and_lossless() {
        let source = vec!["папка".encode_utf16().collect(), "file.txt".encode_utf16().collect()];
        let encoded = encode_relative_components(&source).unwrap();
        assert_eq!(encoded.len(), 4 + 4 + 10 + 4 + 16);
        assert!(encode_relative_components(&[vec![b'.' as u16, b'.' as u16]]).is_err());
        assert!(encode_relative_components(&[vec![b'a' as u16, b':' as u16]]).is_err());
    }
}
