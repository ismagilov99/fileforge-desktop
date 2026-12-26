use super::order::{decode_utf16_le, encode_utf16_le};
use crate::security::secure_path::FileIdentity;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use std::io;
use std::path::Path;
use std::time::Duration;

const APPLICATION_ID: i64 = 0x46464D32; // "FFM2"
const MANIFEST_VERSION: i64 = 3;
const MAX_PAGE_SIZE: u32 = 200;

#[derive(Debug, Clone)]
pub struct EntryRecord {
    pub sequence: i64,
    pub parent_sequence: Option<i64>,
    pub component_utf16: Vec<u16>,
    pub is_directory: bool,
    pub size_bytes: u64,
    pub identity: FileIdentity,
    pub creation_time_100ns: i64,
    pub last_write_time_100ns: i64,
    pub change_time_100ns: i64,
    pub attributes: u32,
}

#[derive(Debug, Clone)]
pub struct EntryDraft {
    pub parent_sequence: i64,
    pub component_utf16: Vec<u16>,
    pub is_directory: bool,
    pub size_bytes: u64,
    pub identity: FileIdentity,
    pub creation_time_100ns: i64,
    pub last_write_time_100ns: i64,
    pub change_time_100ns: i64,
    pub attributes: u32,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryEntryDto {
    /// Decimal text prevents JavaScript number rounding for large manifests.
    pub sequence: String,
    pub parent_sequence: String,
    pub display_name: String,
    pub kind: &'static str,
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub size_bytes: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryPage {
    pub entries: Vec<DirectoryEntryDto>,
    /// Decimal text cursor; the command boundary validates the SQLite i64 range.
    pub next_after_sequence: String,
    pub has_more: bool,
}

pub struct DiskManifest {
    connection: Connection,
}

/// One directory's entries are staged in a single transaction. If enumeration
/// aborts, dropping this guard rolls back every staged child for that directory.
pub struct StagingBatch<'a> {
    transaction: rusqlite::Transaction<'a>,
}

impl StagingBatch<'_> {
    pub fn stage_child(&mut self, draft: &EntryDraft) -> io::Result<()> {
        let size = i64::try_from(draft.size_bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "File size exceeds SQLite signed integer range"))?;
        let component = encode_utf16_le(&draft.component_utf16);
        self.transaction.execute(
            "INSERT INTO staging(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                draft.parent_sequence,
                component,
                if draft.is_directory { 1i64 } else { 0i64 },
                size,
                draft.identity.volume_serial_number.to_le_bytes().to_vec(),
                draft.identity.file_id.to_vec(),
                draft.creation_time_100ns,
                draft.last_write_time_100ns,
                draft.change_time_100ns,
                draft.attributes as i64,
            ],
        ).map_err(sql_error)?;
        Ok(())
    }

    pub fn commit(self) -> io::Result<()> {
        self.transaction.commit().map_err(sql_error)
    }
}

impl DiskManifest {
    pub fn create_new(path: &Path, root_identity: FileIdentity) -> io::Result<Self> {
        // The caller supplies a path generated inside a per-user app-cache TempDir.
        // create_new prevents replacing an existing entry; SQLITE_OPEN_NOFOLLOW
        // refuses a symlink database target. The cache directory ACL is a Windows
        // deployment prerequisite and is audited separately.
        std::fs::OpenOptions::new().write(true).create_new(true).open(path)?;
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        let connection = Connection::open_with_flags(path, flags)
            .map_err(sql_error)?;
        connection.busy_timeout(Duration::from_secs(5)).map_err(sql_error)?;
        // This database is transient scan metadata, not an operation journal.
        // WAL/NORMAL avoids a durable rollback-journal fsync for every pending
        // row. Before publishing a sealed manifest we checkpoint, return to
        // DELETE mode, restore FULL sync, run quick_check, then seal.
        let schema = format!(
             "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA foreign_keys=ON;
             PRAGMA trusted_schema=OFF;
             PRAGMA secure_delete=ON;
             PRAGMA temp_store=MEMORY;
             PRAGMA cache_size=-8192;
             PRAGMA mmap_size=0;
             PRAGMA application_id={APPLICATION_ID};
             PRAGMA user_version={MANIFEST_VERSION};
             CREATE TABLE metadata(key TEXT PRIMARY KEY, value BLOB NOT NULL) WITHOUT ROWID;
             CREATE TABLE entries(
               seq INTEGER PRIMARY KEY AUTOINCREMENT,
               parent_seq INTEGER REFERENCES entries(seq),
               component_utf16 BLOB NOT NULL CHECK(length(component_utf16)%2=0),
               entry_kind INTEGER NOT NULL CHECK(entry_kind IN (0,1)),
               size_bytes INTEGER NOT NULL CHECK(size_bytes >= 0),
               volume_serial BLOB NOT NULL CHECK(length(volume_serial)=8),
               file_id BLOB NOT NULL CHECK(length(file_id)=16),
               creation_time INTEGER NOT NULL,
               last_write_time INTEGER NOT NULL,
               change_time INTEGER NOT NULL,
               attributes INTEGER NOT NULL CHECK(attributes BETWEEN 0 AND 4294967295),
               CHECK(parent_seq IS NULL OR parent_seq < seq),
               CHECK(parent_seq IS NULL OR length(component_utf16) > 0)
             );
             CREATE UNIQUE INDEX entries_sibling_name_idx ON entries(parent_seq, component_utf16);
             CREATE INDEX entries_parent_idx ON entries(parent_seq, seq);
             CREATE TABLE pending(
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               existing_seq INTEGER REFERENCES entries(seq),
               parent_seq INTEGER REFERENCES entries(seq),
               component_utf16 BLOB,
               entry_kind INTEGER,
               size_bytes INTEGER,
               volume_serial BLOB,
               file_id BLOB,
               creation_time INTEGER,
               last_write_time INTEGER,
               change_time INTEGER,
               attributes INTEGER,
             CHECK(
               (existing_seq IS NOT NULL AND parent_seq IS NULL AND component_utf16 IS NULL AND entry_kind IS NULL AND size_bytes IS NULL AND volume_serial IS NULL AND file_id IS NULL AND creation_time IS NULL AND last_write_time IS NULL AND change_time IS NULL AND attributes IS NULL)
               OR
               (existing_seq IS NULL AND parent_seq IS NOT NULL AND component_utf16 IS NOT NULL AND length(component_utf16)>0 AND length(component_utf16)%2=0 AND entry_kind IS NOT NULL AND entry_kind IN (0,1) AND size_bytes IS NOT NULL AND size_bytes>=0 AND volume_serial IS NOT NULL AND length(volume_serial)=8 AND file_id IS NOT NULL AND length(file_id)=16 AND creation_time IS NOT NULL AND last_write_time IS NOT NULL AND change_time IS NOT NULL AND attributes IS NOT NULL AND attributes BETWEEN 0 AND 4294967295)
             )
             );
             CREATE TABLE staging(
               parent_seq INTEGER NOT NULL REFERENCES entries(seq) ON DELETE CASCADE,
               component_utf16 BLOB NOT NULL CHECK(length(component_utf16)>0 AND length(component_utf16)%2=0),
               entry_kind INTEGER NOT NULL CHECK(entry_kind IN (0,1)),
               size_bytes INTEGER NOT NULL CHECK(size_bytes >= 0),
               volume_serial BLOB NOT NULL CHECK(length(volume_serial)=8),
               file_id BLOB NOT NULL CHECK(length(file_id)=16),
               creation_time INTEGER NOT NULL,
               last_write_time INTEGER NOT NULL,
               change_time INTEGER NOT NULL,
               attributes INTEGER NOT NULL CHECK(attributes BETWEEN 0 AND 4294967295)
             );
             CREATE TABLE visited_dirs(
               volume_serial BLOB NOT NULL CHECK(length(volume_serial)=8),
               file_id BLOB NOT NULL CHECK(length(file_id)=16),
               PRIMARY KEY(volume_serial,file_id)
             ) WITHOUT ROWID;
             INSERT INTO metadata(key,value) VALUES('state',x'6275696C64696E67');
             INSERT INTO metadata(key,value) VALUES('manifest_version',x'03');"
        );
        connection.execute_batch(&schema).map_err(sql_error)?;
        let journal_mode: String = connection.query_row("PRAGMA journal_mode", [], |row| row.get(0)).map_err(sql_error)?;
        let synchronous: i64 = connection.query_row("PRAGMA synchronous", [], |row| row.get(0)).map_err(sql_error)?;
        if !journal_mode.eq_ignore_ascii_case("wal") || synchronous != 1 {
            return Err(io::Error::new(io::ErrorKind::Unsupported, "SQLite could not enable the transient WAL/NORMAL manifest profile"));
        }

        let manifest = Self { connection };
        manifest.insert_root(root_identity)?;
        Ok(manifest)
    }

    fn insert_root(&self, identity: FileIdentity) -> io::Result<()> {
        self.connection.execute(
            "INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes)
             VALUES(NULL,x'',1,0,?1,?2,0,0,0,16)",
            params![identity.volume_serial_number.to_le_bytes().to_vec(), identity.file_id.to_vec()],
        ).map_err(sql_error)?;
        let root_sequence = self.connection.last_insert_rowid();
        if root_sequence != 1 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Manifest root sequence is not one"));
        }
        self.connection.execute(
            "INSERT INTO visited_dirs(volume_serial,file_id) VALUES(?1,?2)",
            params![identity.volume_serial_number.to_le_bytes().to_vec(), identity.file_id.to_vec()],
        ).map_err(sql_error)?;
        self.connection.execute("INSERT INTO pending(existing_seq) VALUES(?1)", [root_sequence]).map_err(sql_error)?;
        Ok(())
    }

    pub fn begin_staging_batch(&mut self) -> io::Result<StagingBatch<'_>> {
        let transaction = self.connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql_error)?;
        Ok(StagingBatch { transaction })
    }

    /// Transfer staged rows to the LIFO work stack without sorting names.
    /// Reverse rowid insertion makes the stack pop in the exact order returned
    /// by the native directory enumerator (and therefore preserves discovery order).
    pub fn push_staging_children(&mut self) -> io::Result<()> {
        let tx = self.connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql_error)?;
        // One ordered INSERT…SELECT replaces a per-row Rust query/insert loop.
        // rowid DESC preserves the LIFO discovery order without a sort key.
        tx.execute(
            "INSERT INTO pending(existing_seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes)
             SELECT NULL,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes
             FROM staging ORDER BY rowid DESC",
            [],
        ).map_err(sql_error)?;
        tx.execute("DELETE FROM staging", []).map_err(sql_error)?;
        tx.commit().map_err(sql_error)?;
        Ok(())
    }

    /// Pop one pending entry, append it to the final DFS sequence and return its row.
    pub fn pop_pending(&mut self) -> io::Result<Option<EntryRecord>> {
        let tx = self.connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql_error)?;
        let pending: Option<PendingRow> = tx.query_row(
            "SELECT id,existing_seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes
             FROM pending ORDER BY id DESC LIMIT 1",
            [],
            |row| Ok(PendingRow {
                id: row.get(0)?, existing_sequence: row.get(1)?, parent_sequence: row.get(2)?,
                component: row.get(3)?, kind: row.get(4)?, size: row.get(5)?, volume: row.get(6)?,
                file_id: row.get(7)?, creation_time: row.get(8)?, last_write: row.get(9)?, change_time: row.get(10)?, attributes: row.get(11)?,
            }),
        ).optional().map_err(sql_error)?;
        let Some(pending) = pending else {
            tx.commit().map_err(sql_error)?;
            return Ok(None);
        };
        tx.execute("DELETE FROM pending WHERE id=?1", [pending.id]).map_err(sql_error)?;

        let sequence = if let Some(existing) = pending.existing_sequence {
            existing
        } else {
            let parent = pending.parent_sequence.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no parent"))?;
            let component = pending.component.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no name"))?;
            let kind = pending.kind.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no type"))?;
            let size = pending.size.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no size"))?;
            let volume = pending.volume.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no volume ID"))?;
            let file_id = pending.file_id.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no file ID"))?;
            let creation_time = pending.creation_time.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no creation time"))?;
            let last_write = pending.last_write.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no write time"))?;
            let change_time = pending.change_time.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no change time"))?;
            let attributes = pending.attributes.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Pending child has no attributes"))?;
            tx.execute(
                "INSERT INTO entries(parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                params![parent,component,kind,size,volume,file_id,creation_time,last_write,change_time,attributes],
            ).map_err(sql_error)?;
            tx.last_insert_rowid()
        };

        let record = tx.query_row(
            "SELECT seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes
             FROM entries WHERE seq=?1",
            [sequence],
            row_to_entry,
        ).map_err(sql_error)?;
        tx.commit().map_err(sql_error)?;
        Ok(Some(record))
    }

    pub fn register_directory(&self, identity: FileIdentity) -> io::Result<()> {
        let inserted = self.connection.execute(
            "INSERT OR IGNORE INTO visited_dirs(volume_serial,file_id) VALUES(?1,?2)",
            params![identity.volume_serial_number.to_le_bytes().to_vec(), identity.file_id.to_vec()],
        ).map_err(sql_error)?;
        if inserted == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "The same directory identity was encountered twice; refusing a potential loop or alias"));
        }
        Ok(())
    }

    pub fn entry(&self, sequence: i64) -> io::Result<EntryRecord> {
        self.ensure_sealed()?;
        self.connection.query_row(
            "SELECT seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes
             FROM entries WHERE seq=?1",
            [sequence], row_to_entry,
        ).map_err(sql_error)
    }

    /// Visit the target's stored components from root to leaf, one row at a time.
    /// SQLite performs recursion/sort; Rust does not materialize an O(depth) Vec.
    pub fn visit_chain<F>(&self, sequence: i64, mut visit: F) -> io::Result<()>
    where F: FnMut(EntryRecord) -> io::Result<()> {
        self.ensure_sealed()?;
        const MAX_CHAIN_DEPTH: i64 = 4096;
        let mut statement = self.connection.prepare(
            "WITH RECURSIVE chain(seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes,depth) AS (
               SELECT seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes,0
               FROM entries WHERE seq=?1
               UNION
               SELECT p.seq,p.parent_seq,p.component_utf16,p.entry_kind,p.size_bytes,p.volume_serial,p.file_id,p.creation_time,p.last_write_time,p.change_time,p.attributes,c.depth+1
               FROM entries p JOIN chain c ON p.seq=c.parent_seq
               WHERE c.depth < 4096
             )
             SELECT seq,parent_seq,component_utf16,entry_kind,size_bytes,volume_serial,file_id,creation_time,last_write_time,change_time,attributes,depth
             FROM chain WHERE parent_seq IS NOT NULL ORDER BY depth DESC"
        ).map_err(sql_error)?;
        let mut rows = statement.query([sequence]).map_err(sql_error)?;
        while let Some(row) = rows.next().map_err(sql_error)? {
            let depth: i64 = row.get(11).map_err(sql_error)?;
            if depth >= MAX_CHAIN_DEPTH {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "Directory ancestry exceeds the supported depth"));
            }
            visit(row_to_entry(row).map_err(sql_error)?)?;
        }
        Ok(())
    }

    pub fn page(&self, after_sequence: i64, page_size: u32) -> io::Result<DirectoryPage> {
        self.ensure_sealed()?;
        let limit = page_size.clamp(1, MAX_PAGE_SIZE) as i64;
        let mut statement = self.connection.prepare(
            "SELECT seq,parent_seq,component_utf16,entry_kind,size_bytes
             FROM entries WHERE seq>1 AND seq>?1 ORDER BY seq LIMIT ?2"
        ).map_err(sql_error)?;
        let mut rows = statement.query(params![after_sequence.max(1), limit + 1]).map_err(sql_error)?;
        let mut entries = Vec::with_capacity(limit as usize);
        let mut has_more = false;
        let mut last_sequence = after_sequence.max(1);
        while let Some(row) = rows.next().map_err(sql_error)? {
            if entries.len() == limit as usize { has_more = true; break; }
            let sequence: i64 = row.get(0).map_err(sql_error)?;
            let parent_sequence: i64 = row.get(1).map_err(sql_error)?;
            let component: Vec<u8> = row.get(2).map_err(sql_error)?;
            let kind: i64 = row.get(3).map_err(sql_error)?;
            let size: i64 = row.get(4).map_err(sql_error)?;
            let units = decode_utf16_le(&component).map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))?;
            last_sequence = sequence;
            entries.push(DirectoryEntryDto {
                sequence: sequence.to_string(),
                parent_sequence: parent_sequence.to_string(),
                display_name: sanitize_display_name(&String::from_utf16_lossy(&units)),
                kind: if kind == 1 { "directory" } else { "file" },
                size_bytes: u64::try_from(size).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Negative size in manifest"))?,
            });
        }
        Ok(DirectoryPage { entries, next_after_sequence: last_sequence.to_string(), has_more })
    }

    pub fn seal(&self) -> io::Result<()> {
        let pending: i64 = self.connection.query_row("SELECT COUNT(*) FROM pending", [], |row| row.get(0)).map_err(sql_error)?;
        let staged: i64 = self.connection.query_row("SELECT COUNT(*) FROM staging", [], |row| row.get(0)).map_err(sql_error)?;
        if pending != 0 || staged != 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Cannot seal a manifest with pending or staged entries"));
        }
        let (busy, log_frames, checkpointed_frames): (i64, i64, i64) = self.connection
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .map_err(sql_error)?;
        if busy != 0 || log_frames != checkpointed_frames {
            return Err(io::Error::new(io::ErrorKind::WouldBlock, "SQLite manifest WAL could not be fully checkpointed"));
        }
        let journal_mode: String = self.connection
            .query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))
            .map_err(sql_error)?;
        if !journal_mode.eq_ignore_ascii_case("delete") {
            return Err(io::Error::new(io::ErrorKind::Unsupported, "SQLite could not return the manifest to DELETE journal mode"));
        }
        self.connection.execute_batch("PRAGMA synchronous=FULL;").map_err(sql_error)?;
        self.connection.execute_batch("PRAGMA optimize;").map_err(sql_error)?;
        let integrity: String = self.connection.query_row("PRAGMA quick_check(1)", [], |row| row.get(0)).map_err(sql_error)?;
        if integrity != "ok" {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "SQLite manifest integrity check failed; refusing to seal"));
        }
        let changed = self.connection.execute("UPDATE metadata SET value=x'7365616C6564' WHERE key='state' AND value=x'6275696C64696E67'", []).map_err(sql_error)?;
        if changed != 1 { return Err(io::Error::new(io::ErrorKind::InvalidData, "Manifest state record is missing")); }
        Ok(())
    }

    pub fn ensure_sealed(&self) -> io::Result<()> {
        let application_id: i64 = self.connection.query_row("PRAGMA application_id", [], |row| row.get(0)).map_err(sql_error)?;
        let schema_version: i64 = self.connection.query_row("PRAGMA user_version", [], |row| row.get(0)).map_err(sql_error)?;
        if application_id != APPLICATION_ID || schema_version != MANIFEST_VERSION {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Manifest identity or schema version is invalid"));
        }
        let stored_version: Vec<u8> = self.connection.query_row("SELECT value FROM metadata WHERE key='manifest_version'", [], |row| row.get(0)).map_err(sql_error)?;
        if stored_version.as_slice() != &[MANIFEST_VERSION as u8] {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Manifest metadata version is invalid"));
        }
        let state: Vec<u8> = self.connection.query_row("SELECT value FROM metadata WHERE key='state'", [], |row| row.get(0)).map_err(sql_error)?;
        if state != b"sealed" { return Err(io::Error::new(io::ErrorKind::InvalidData, "Manifest is not sealed")); }
        Ok(())
    }

    pub fn entry_count(&self) -> io::Result<u64> {
        let count: i64 = self.connection.query_row("SELECT COUNT(*) FROM entries", [], |row| row.get(0)).map_err(sql_error)?;
        u64::try_from(count.saturating_sub(1)).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid manifest entry count"))
    }
}

struct PendingRow {
    id: i64,
    existing_sequence: Option<i64>,
    parent_sequence: Option<i64>,
    component: Option<Vec<u8>>,
    kind: Option<i64>,
    size: Option<i64>,
    volume: Option<Vec<u8>>,
    file_id: Option<Vec<u8>>,
    creation_time: Option<i64>,
    last_write: Option<i64>,
    change_time: Option<i64>,
    attributes: Option<i64>,
}

fn row_to_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<EntryRecord> {
    let sequence: i64 = row.get(0)?;
    let parent_sequence: Option<i64> = row.get(1)?;
    let component: Vec<u8> = row.get(2)?;
    let kind: i64 = row.get(3)?;
    let size: i64 = row.get(4)?;
    let volume: Vec<u8> = row.get(5)?;
    let file_id: Vec<u8> = row.get(6)?;
    let creation_time: i64 = row.get(7)?;
    let last_write: i64 = row.get(8)?;
    let change_time: i64 = row.get(9)?;
    let attributes: i64 = row.get(10)?;
    if volume.len() != 8 {
        return Err(rusqlite::Error::InvalidColumnType(5, "volume_serial".to_owned(), rusqlite::types::Type::Blob));
    }
    if file_id.len() != 16 {
        return Err(rusqlite::Error::InvalidColumnType(6, "file_id".to_owned(), rusqlite::types::Type::Blob));
    }
    if size < 0 {
        return Err(rusqlite::Error::InvalidColumnType(4, "size_bytes".to_owned(), rusqlite::types::Type::Integer));
    }
    if !(0..=1).contains(&kind) {
        return Err(rusqlite::Error::InvalidColumnType(3, "entry_kind".to_owned(), rusqlite::types::Type::Integer));
    }
    if !(0..=u32::MAX as i64).contains(&attributes) {
        return Err(rusqlite::Error::InvalidColumnType(10, "attributes".to_owned(), rusqlite::types::Type::Integer));
    }
    let volume_serial_bytes: [u8; 8] = volume.as_slice().try_into()
        .map_err(|_| rusqlite::Error::InvalidColumnType(5, "volume_serial".to_owned(), rusqlite::types::Type::Blob))?;
    let volume_serial_number = u64::from_le_bytes(volume_serial_bytes);
    let mut id = [0u8; 16];
    id.copy_from_slice(&file_id);
    let component_utf16 = decode_utf16_le(&component)
        .map_err(|_| rusqlite::Error::InvalidColumnType(2, "component_utf16".to_owned(), rusqlite::types::Type::Blob))?;
    Ok(EntryRecord {
        sequence, parent_sequence, component_utf16,
        is_directory: kind == 1,
        size_bytes: size as u64,
        identity: FileIdentity { volume_serial_number, file_id: id },
        creation_time_100ns: creation_time,
        last_write_time_100ns: last_write,
        change_time_100ns: change_time,
        attributes: attributes as u32,
    })
}

fn sanitize_display_name(value: &str) -> String {
    let filtered: String = value.chars().filter(|ch| {
        !ch.is_control() && !matches!(*ch, '/' | '\\' | ':') && !matches!(*ch as u32,
            0x061C | 0x200E | 0x200F | 0x202A..=0x202E | 0x2066..=0x2069)
    }).take(128).collect();
    if filtered.trim().is_empty() { "(unnamed)".to_owned() } else { filtered.trim().to_owned() }
}

fn sql_error(error: rusqlite::Error) -> io::Error {
    io::Error::new(io::ErrorKind::Other, format!("Directory manifest error: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn identity(id: u8) -> FileIdentity {
        let mut file_id = [0u8; 16]; file_id[0] = id;
        FileIdentity { volume_serial_number: 1, file_id }
    }

    #[test]
    fn order_is_send_order_not_lexical() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("manifest.sqlite");
        let mut db = DiskManifest::create_new(&path, identity(1)).unwrap();
        let root = db.pop_pending().unwrap().unwrap();
        assert_eq!(root.sequence, 1);
        // Stage in deliberately non-lexical order; the LIFO work stack must
        // preserve the native enumeration/discovery order exactly.
        {
            let mut batch = db.begin_staging_batch().unwrap();
            batch.stage_child(&EntryDraft { parent_sequence:1, component_utf16:"b".encode_utf16().collect(), is_directory:false, size_bytes:2, identity:identity(2), creation_time_100ns:0, last_write_time_100ns:0, change_time_100ns:0, attributes:0 }).unwrap();
            batch.stage_child(&EntryDraft { parent_sequence:1, component_utf16:"a".encode_utf16().collect(), is_directory:false, size_bytes:1, identity:identity(3), creation_time_100ns:0, last_write_time_100ns:0, change_time_100ns:0, attributes:0 }).unwrap();
            batch.commit().unwrap();
        }
        db.push_staging_children().unwrap();
        let a = db.pop_pending().unwrap().unwrap();
        let b = db.pop_pending().unwrap().unwrap();
        assert_eq!(String::from_utf16(&a.component_utf16).unwrap(), "b");
        assert_eq!(String::from_utf16(&b.component_utf16).unwrap(), "a");
        assert!(db.pop_pending().unwrap().is_none());
        db.seal().unwrap();
        assert_eq!(db.entry_count().unwrap(), 2);
    }

    #[test]
    fn unsealed_manifest_cannot_be_paged() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("manifest.sqlite");
        let db = DiskManifest::create_new(&path, identity(1)).unwrap();
        assert!(db.page(1, 20).is_err());
    }

    #[test]
    fn page_size_is_clamped_and_has_more_is_reported() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("manifest.sqlite");
        let mut db = DiskManifest::create_new(&path, identity(1)).unwrap();
        let _ = db.pop_pending().unwrap().unwrap();
        {
            let mut batch = db.begin_staging_batch().unwrap();
            for n in 0..3u16 {
                batch.stage_child(&EntryDraft { parent_sequence:1, component_utf16:vec![0x0061+n], is_directory:false, size_bytes:1, identity:identity((n+2) as u8), creation_time_100ns:0, last_write_time_100ns:0, change_time_100ns:0, attributes:0 }).unwrap();
            }
            batch.commit().unwrap();
        }
        db.push_staging_children().unwrap();
        while db.pop_pending().unwrap().is_some() {}
        db.seal().unwrap();
        let page = db.page(1, 2).unwrap();
        assert_eq!(page.entries.len(), 2);
        assert!(page.has_more);
        let cursor = page.next_after_sequence.parse::<i64>().unwrap();
        let next = db.page(cursor, 5000).unwrap();
        assert_eq!(next.entries.len(), 1);
        assert!(!next.has_more);
    }
}
