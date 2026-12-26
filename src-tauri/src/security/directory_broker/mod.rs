//! Safe recursive directory discovery backed by a bounded-memory SQLite manifest.

mod manifest;
pub mod order;
pub mod operation_registry;
#[cfg(windows)]
mod windows;

use crate::security::secure_path::{FileIdentity, VerifiedDirectory, VerifiedFile};
use std::io;
use std::path::Path;
use std::sync::atomic::AtomicBool;
#[cfg(windows)]
use std::sync::atomic::Ordering;
use std::sync::Mutex;
#[cfg(windows)]
use std::time::{Duration, Instant};
use tempfile::TempDir;

pub use manifest::{DirectoryEntryDto, DirectoryPage};

#[derive(Debug, Clone, Default)]
pub struct DirectoryScanSummary {
    pub directories_scanned: u64,
    pub files_discovered: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryScanProgress {
    pub operation_id: String,
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub directories_scanned: u64,
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub files_discovered: u64,
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub bytes_discovered: u64,
}

const MANIFEST_SPACE_RESERVE_BYTES: u64 = 64 * 1024 * 1024;
const ESTIMATED_MANIFEST_BYTES_PER_ENTRY: u64 = 2048;
const SPACE_CHECK_INTERVAL_ENTRIES: u64 = 256;

pub struct DirectoryBroker {
    // Field order is intentional: `manifest` is dropped before `_scratch`, so
    // SQLite closes before TempDir attempts to remove its private DB directory.
    manifest: Mutex<manifest::DiskManifest>,
    root: Mutex<VerifiedDirectory>,
    // Fields drop in declaration order: close SQLite, release scratch handles,
    // then let TempDir remove the directory.
    _scratch_handle: VerifiedDirectory,
    _scratch: ScratchDirectory,
    summary: DirectoryScanSummary,
    root_identity: FileIdentity,
    display_name: String,
}

/// TempDir's implicit Drop ignores cleanup failures. This wrapper makes the
/// normal-path failure observable while preserving the field drop order above.
struct ScratchDirectory(Option<TempDir>);

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        if let Some(directory) = self.0.take() {
            if directory.close().is_err() {
                // Do not log the cache path or user-selected directory names.
                eprintln!("FileForge: failed to remove a temporary directory manifest; stale scratch data may remain.");
            }
        }
    }
}

impl DirectoryBroker {
    #[cfg(windows)]
    pub fn scan_selected_directory<F>(
        selected_path: &Path,
        scratch_parent: &Path,
        cancellation: &AtomicBool,
        operation_id: String,
        mut on_progress: F,
    ) -> io::Result<Self>
    where F: FnMut(DirectoryScanProgress) {
        check_cancelled(cancellation)?;
        let root = crate::security::secure_path::open_selected_directory(selected_path)?;
        let root_identity = root.identity();
        let display_name = root.display_name().to_owned();
        let _scratch_parent_handle = crate::security::secure_path::open_internal_writable_directory(scratch_parent)?;
        let available = crate::security::secure_path::available_space_bytes(scratch_parent)?;
        if available < MANIFEST_SPACE_RESERVE_BYTES {
            return Err(io::Error::new(io::ErrorKind::Other, "Insufficient free space for a safe directory scan; reserve 64 MiB for the operating system"));
        }
        let scratch = tempfile::Builder::new().prefix("fileforge-manifest-").tempdir_in(scratch_parent)?;
        let scratch_path = scratch.path().to_path_buf();
        let scratch_handle = crate::security::secure_path::open_internal_writable_directory(&scratch_path)?;
        let manifest_path = scratch_path.join("selection.sqlite");
        let mut manifest = manifest::DiskManifest::create_new(&manifest_path, root_identity)?;
        let mut summary = DirectoryScanSummary::default();
        let mut manifest_entries_estimate = 1u64; // root record
        let mut next_space_check = SPACE_CHECK_INTERVAL_ENTRIES;
        let mut last_progress = Instant::now();
        // DFS pending order lets us retain only the current directory ancestry.
        // Each directory handle is opened once and popped when traversal returns
        // to its parent; this avoids reopening the full root-to-leaf chain per dir.
        use std::os::windows::io::{AsRawHandle, OwnedHandle};
        let mut directory_stack: Vec<(i64, OwnedHandle)> = Vec::new();

        while let Some(entry) = manifest.pop_pending()? {
            check_cancelled(cancellation)?;
            if entry.is_directory {
                // Root's OS handle remains pinned in `root` for the whole grant.
                // For descendants, move the DFS handle stack back to the recorded
                // parent and open exactly one component relative to that handle.
                let (raw, before, child_handle): (*mut std::ffi::c_void, crate::security::secure_path::OpenObjectMetadata, Option<OwnedHandle>) =
                    if entry.sequence == 1 {
                        directory_stack.clear();
                        let raw = root.raw_handle();
                        (raw, windows::query_metadata(raw)?, None)
                    } else {
                        let parent_sequence = entry.parent_sequence.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Directory entry has no parent sequence"))?;
                        while directory_stack.last().map(|(sequence, _)| *sequence != parent_sequence).unwrap_or(false) {
                            directory_stack.pop();
                        }
                        let parent_raw = if parent_sequence == 1 {
                            root.raw_handle()
                        } else {
                            let (sequence, parent_handle) = directory_stack.last().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "DFS directory handle stack lost the required parent"))?;
                            if *sequence != parent_sequence {
                                return Err(io::Error::new(io::ErrorKind::InvalidData, "DFS directory handle stack is inconsistent"));
                            }
                            parent_handle.as_raw_handle() as *mut std::ffi::c_void
                        };
                        let opened = windows::open_relative_component(
                            parent_raw,
                            &entry.component_utf16,
                            true,
                            root_identity.volume_serial_number,
                        )?;
                        let raw = opened.handle.as_raw_handle() as *mut std::ffi::c_void;
                        (raw, opened.metadata, Some(opened.handle))
                    };
                if before.identity != entry.identity || !before.is_directory
                    || (entry.sequence != 1 && (
                        before.creation_time_100ns != entry.creation_time_100ns
                        || before.last_write_time_100ns != entry.last_write_time_100ns
                        || before.change_time_100ns != entry.change_time_100ns
                        || before.attributes != entry.attributes
                    ))
                {
                    return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Directory identity or metadata changed before enumeration"));
                }
                if entry.sequence != 1 {
                    manifest.register_directory(entry.identity)?;
                }
                {
                    // Directory handles permit concurrent write/delete sharing so the
                    // scanner does not lock the user's folder for the grant lifetime.
                    // Identity and metadata are checked before/after enumeration.
                    let mut staging = manifest.begin_staging_batch()?;
                    windows::enumerate_directory(raw, |enumerated| {
                        check_cancelled(cancellation)?;
                        if enumerated.is_reparse_point {
                            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "A reparse point was found in the selected tree"));
                        }
                        // Do not open every leaf file during discovery. This keeps a
                        // sharing-locked file from aborting the whole tree scan. The
                        // enumerated identity/metadata is only a listing snapshot; a
                        // file becomes usable only after open_file_entry reopens it
                        // relative to pinned parents and verifies the full identity.
                        if !enumerated.is_directory && enumerated.size_bytes < 0 {
                            return Err(io::Error::new(io::ErrorKind::InvalidData, "Directory enumeration returned a negative file size"));
                        }
                        let identity = FileIdentity {
                            volume_serial_number: root_identity.volume_serial_number,
                            file_id: enumerated.file_id,
                        };
                        staging.stage_child(&manifest::EntryDraft {
                            parent_sequence: entry.sequence,
                            component_utf16: enumerated.name_utf16,
                            is_directory: enumerated.is_directory,
                            size_bytes: if enumerated.is_directory { 0 } else { enumerated.size_bytes as u64 },
                            identity,
                            creation_time_100ns: enumerated.creation_time_100ns,
                            last_write_time_100ns: enumerated.last_write_time_100ns,
                            change_time_100ns: enumerated.change_time_100ns,
                            attributes: enumerated.attributes,
                        })?;
                        manifest_entries_estimate = manifest_entries_estimate.checked_add(1)
                            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Manifest entry estimate overflow"))?;
                        if manifest_entries_estimate >= next_space_check {
                            let estimated_bytes = manifest_entries_estimate
                                .checked_mul(ESTIMATED_MANIFEST_BYTES_PER_ENTRY)
                                .and_then(|bytes| bytes.checked_add(MANIFEST_SPACE_RESERVE_BYTES))
                                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Manifest space estimate overflow"))?;
                            let free_bytes = crate::security::secure_path::available_space_bytes(scratch_parent)?;
                            if free_bytes < estimated_bytes {
                                return Err(io::Error::new(io::ErrorKind::Other, "Directory scan stopped before exhausting free space; the incomplete manifest was discarded"));
                            }
                            next_space_check = next_space_check.saturating_add(SPACE_CHECK_INTERVAL_ENTRIES);
                        }
                        Ok(())
                    })?;
                    let after = windows::query_metadata(raw)?;
                    if before.identity != after.identity
                        || before.is_directory != after.is_directory
                        || before.attributes != after.attributes
                        || before.creation_time_100ns != after.creation_time_100ns
                        || before.last_write_time_100ns != after.last_write_time_100ns
                        || before.change_time_100ns != after.change_time_100ns
                    {
                        return Err(io::Error::new(io::ErrorKind::WouldBlock, "Directory changed while it was enumerated; retry the selection"));
                    }
                    staging.commit()?;
                    manifest.push_staging_children()?;
                    if let Some(handle) = child_handle {
                        directory_stack.push((entry.sequence, handle));
                    }
                }
                summary.directories_scanned = summary.directories_scanned.checked_add(1)
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Directory counter overflow"))?;
            } else {
                summary.files_discovered = summary.files_discovered.checked_add(1)
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "File counter overflow"))?;
                summary.total_bytes = summary.total_bytes.checked_add(entry.size_bytes)
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Total byte counter overflow"))?;
            }

            if last_progress.elapsed() >= Duration::from_millis(200) {
                on_progress(DirectoryScanProgress {
                    operation_id: operation_id.clone(),
                    directories_scanned: summary.directories_scanned,
                    files_discovered: summary.files_discovered,
                    bytes_discovered: summary.total_bytes,
                });
                last_progress = Instant::now();
            }
        }
        check_cancelled(cancellation)?;
        manifest.seal()?;
        on_progress(DirectoryScanProgress {
            operation_id,
            directories_scanned: summary.directories_scanned,
            files_discovered: summary.files_discovered,
            bytes_discovered: summary.total_bytes,
        });

        Ok(Self {
            manifest: Mutex::new(manifest),
            root: Mutex::new(root),
            _scratch_handle: scratch_handle,
            _scratch: ScratchDirectory(Some(scratch)),
            summary,
            root_identity,
            display_name,
        })
    }

    #[cfg(not(windows))]
    pub fn scan_selected_directory<F>(
        _selected_path: &Path,
        _scratch_parent: &Path,
        _cancellation: &AtomicBool,
        _operation_id: String,
        _on_progress: F,
    ) -> io::Result<Self>
    where F: FnMut(DirectoryScanProgress) {
        Err(io::Error::new(io::ErrorKind::Unsupported, "Secure directory broker is Windows-only"))
    }

    pub fn summary(&self) -> DirectoryScanSummary { self.summary.clone() }
    pub fn root_identity(&self) -> FileIdentity { self.root_identity }
    pub fn display_name(&self) -> &str { &self.display_name }

    pub fn page(&self, after_sequence: i64, page_size: u32) -> io::Result<DirectoryPage> {
        let manifest = self.manifest.lock().map_err(|_| io::Error::new(io::ErrorKind::Other, "Directory manifest is unavailable"))?;
        manifest.page(after_sequence, page_size)
    }

    /// Reopen a file entry by parent handles; reject if any component identity
    /// or the leaf size/write/change time no longer matches the sealed manifest.
    #[cfg(windows)]
    pub fn open_file_entry(&self, sequence: i64) -> io::Result<VerifiedFile> {
        let root = self.root.lock().map_err(|_| io::Error::new(io::ErrorKind::Other, "Directory root handle is unavailable"))?;
        let manifest = self.manifest.lock().map_err(|_| io::Error::new(io::ErrorKind::Other, "Directory manifest is unavailable"))?;
        let target = manifest.entry(sequence)?;
        if target.is_directory || sequence == 1 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Requested manifest entry is not a file"));
        }
        let mut pinned_chain: Vec<OwnedEntryHandle> = Vec::new();
        let mut parent = root.raw_handle();
        manifest.visit_chain(sequence, |record| {
            use std::os::windows::io::AsRawHandle;
            let opened = windows::open_relative_component(
                parent,
                &record.component_utf16,
                record.is_directory,
                self.root_identity.volume_serial_number,
            )?;
            if opened.metadata.identity != record.identity
                || opened.metadata.creation_time_100ns != record.creation_time_100ns
                || (!record.is_directory && opened.metadata.size_bytes != record.size_bytes)
                || opened.metadata.last_write_time_100ns != record.last_write_time_100ns
                || opened.metadata.change_time_100ns != record.change_time_100ns
                || opened.metadata.attributes != record.attributes
            {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Source object changed since directory selection"));
            }
            parent = opened.handle.as_raw_handle() as *mut std::ffi::c_void;
            pinned_chain.push(OwnedEntryHandle { handle: opened.handle, metadata: opened.metadata });
            Ok(())
        })?;
        let opened = pinned_chain.pop().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Manifest entry has no path components"))?;
        let ancestors = pinned_chain.into_iter().map(|item| item.handle).collect();
        let verified = crate::security::secure_path::windows::VerifiedFile::from_opened_with_ancestors(
            windows::OpenedObject { handle: opened.handle, metadata: opened.metadata },
            String::from_utf16_lossy(&target.component_utf16),
            ancestors,
        )?;
        Ok(verified)
    }
    #[cfg(not(windows))]
    pub fn open_file_entry(&self, _sequence: i64) -> io::Result<VerifiedFile> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "Secure directory broker is Windows-only"))
    }
}

#[cfg(windows)]
struct OwnedEntryHandle {
    handle: std::os::windows::io::OwnedHandle,
    metadata: super::secure_path::OpenObjectMetadata,
}

fn check_cancelled(flag: &AtomicBool) -> io::Result<()> {
    if flag.load(Ordering::Acquire) {
        Err(io::Error::new(io::ErrorKind::Interrupted, "Directory scan cancelled"))
    } else { Ok(()) }
}
