//! Opaque, window-bound native resource grants.
//!
//! SECURITY CONTRACT:
//! - `resource` must be an already-opened native handle wrapper, never `PathBuf`,
//!   a path string, or a lazy object that re-opens a path later.
//! - The command must obtain `window.label()` from Tauri itself; never accept
//!   the owner window label from frontend JSON.
//! - This registry is one layer. OS handle semantics and Tauri ACL are separate.

use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use uuid::Uuid;

const MAX_TTL: Duration = Duration::from_secs(60 * 60);
const MAX_DISPLAY_NAME_CHARS: usize = 128;
const TOKEN_LENGTH: usize = 32;
const MIN_TTL: Duration = Duration::from_secs(1);
// These bound capability-control-plane memory, not selected files or bytes.
// A multi-file selection must be represented by one disk-backed selection resource.
const MAX_ACTIVE_GRANTS_GLOBAL: usize = 4_096;
const MAX_ACTIVE_GRANTS_PER_WINDOW: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GrantKind {
    InputFile,
    InputDirectory,
    InputSelection,
    OutputDirectory,
    ArchiveOutput,
}

/// Compile-time association between a native resource type and the grant kind
/// it is allowed to represent. Only crate-owned broker types implement this.
pub(crate) trait GrantResource: Any + Send + Sync + 'static {
    const KIND: GrantKind;
}

impl GrantResource for crate::security::secure_file::VerifiedFile {
    const KIND: GrantKind = GrantKind::InputFile;
}

impl GrantResource for crate::security::directory_broker::DirectoryBroker {
    const KIND: GrantKind = GrantKind::InputDirectory;
}

impl GrantResource for crate::security::secure_path::VerifiedOutputDirectory {
    const KIND: GrantKind = GrantKind::OutputDirectory;
}

/// An authorization scope is an intended operation, not a filesystem path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GrantUse {
    HashInput,
    CopySource,
    ArchiveSource,
    EnumerateDirectory,
    CopyDestination,
    CreateArchive,
}

/// Metadata is produced by the native picker/handle layer, never trusted from JS.
/// `size_bytes` is display/preflight information only; operations must re-read
/// authoritative metadata from the retained native handle before processing.
#[derive(Debug, Clone)]
pub struct GrantMetadata {
    pub display_name: String,
    pub kind: GrantKind,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
/// Safe UI descriptor only. Render `display_name` as text, never as HTML, and
/// never use `size_bytes` or this token as a substitute for OS-side validation.
pub struct GrantDescriptor {
    pub grant_id: String,
    pub display_name: String,
    pub kind: GrantKind,
    #[serde(serialize_with = "crate::security::serialization::option_u64_as_decimal")]
    pub size_bytes: Option<u64>,
    /// Absolute Unix expiry in milliseconds, serialized as decimal text.
    pub expires_at_epoch_ms: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantError {
    InvalidRequest,
    InvalidOrExpired,
    NotAuthorized,
    ResourceTypeMismatch,
    RegistryPoisoned,
    CapacityExceeded,
}

impl std::fmt::Display for GrantError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidRequest => "Invalid grant request",
            Self::InvalidOrExpired => "Grant is invalid or expired",
            Self::NotAuthorized => "Grant is not authorized for this window or action",
            Self::ResourceTypeMismatch => "Grant resource type mismatch",
            Self::RegistryPoisoned => "Grant registry is unavailable",
            Self::CapacityExceeded => "Too many active resource grants",
        };
        f.write_str(message)
    }
}

impl std::error::Error for GrantError {}

struct GrantEntry {
    owner_window: String,
    kind: GrantKind,
    allowed_uses: HashSet<GrantUse>,
    expires_at: Instant,
    resource: Arc<dyn Any + Send + Sync>,
}

#[derive(Clone, Default)]
pub struct GrantRegistry {
    entries: Arc<Mutex<HashMap<String, GrantEntry>>>,
    // Serializes grant issuance with window destruction. Once a label is closed,
    // no in-flight native picker can issue a late grant to that dead WebView.
    closed_windows: Arc<Mutex<HashSet<String>>>,
    shutting_down: Arc<AtomicBool>,
}

impl GrantRegistry {
    /// Register a native resource. Default UI grant lifetime should be ~10 min.
    /// Running operations clone the resource handle and may outlive the UI grant.
    pub(crate) fn issue<T>(
        &self,
        owner_window: &str,
        metadata: GrantMetadata,
        allowed_uses: impl IntoIterator<Item = GrantUse>,
        ttl: Duration,
        resource: Arc<T>,
    ) -> Result<GrantDescriptor, GrantError>
    where
        T: GrantResource,
    {
        if metadata.kind != T::KIND {
            return Err(GrantError::InvalidRequest);
        }
        if owner_window.is_empty()
            || owner_window.len() > 64
            || !owner_window.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            || ttl < MIN_TTL
            || ttl > MAX_TTL
        {
            return Err(GrantError::InvalidRequest);
        }

        let uses: HashSet<GrantUse> = allowed_uses.into_iter().collect();
        if uses.is_empty() || uses.iter().any(|usage| !kind_allows_use(metadata.kind, *usage)) {
            return Err(GrantError::InvalidRequest);
        }

        let display_name = sanitize_display_name(&metadata.display_name);
        let expires_at = Instant::now()
            .checked_add(ttl)
            .ok_or(GrantError::InvalidRequest)?;
        let expires_at_epoch_ms = SystemTime::now()
            .checked_add(ttl)
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis().to_string())
            .ok_or(GrantError::InvalidRequest)?;
        let resource: Arc<dyn Any + Send + Sync> = resource;

        let closed_windows = self.closed_windows.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        if self.shutting_down.load(Ordering::Acquire) || closed_windows.contains(owner_window) {
            return Err(GrantError::NotAuthorized);
        }
        let mut entries = self.entries.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        let expired_resources = take_expired_locked(&mut entries, Instant::now());

        // Current commands issue one grant for one file or one selected directory.
        // A future multi-file selection must use one disk-backed selection manifest,
        // not one token per file. These limits bound concurrent control-plane
        // sessions only; they are not per-file, per-directory or byte quotas.
        let owned_count = entries.values().filter(|entry| entry.owner_window == owner_window).count();
        if entries.len() >= MAX_ACTIVE_GRANTS_GLOBAL
            || owned_count >= MAX_ACTIVE_GRANTS_PER_WINDOW
        {
            drop(entries);
            drop(closed_windows);
            drop(expired_resources);
            return Err(GrantError::CapacityExceeded);
        }

        // UUID v4 is generated in the native process. The token grants no rights
        // unless its owner window and exact GrantUse are also matched.
        let grant_id = loop {
            let candidate = Uuid::new_v4().simple().to_string();
            if !entries.contains_key(&candidate) {
                break candidate;
            }
        };

        entries.insert(
            grant_id.clone(),
            GrantEntry {
                owner_window: owner_window.to_owned(),
                kind: metadata.kind,
                allowed_uses: uses,
                expires_at,
                resource,
            },
        );

        drop(entries);
        drop(closed_windows);
        // DirectoryBroker destruction can close SQLite, flush metadata and
        // remove a TempDir. Never perform that work while holding the registry lock.
        drop(expired_resources);
        Ok(GrantDescriptor {
            grant_id,
            display_name,
            kind: metadata.kind,
            size_bytes: metadata.size_bytes,
            expires_at_epoch_ms,
        })
    }

    /// Retrieve a reusable typed resource after validating owner, kind and use.
    /// Use only for read-like grants whose reuse is explicitly part of the command contract.
    pub(crate) fn acquire<T>(
        &self,
        grant_id: &str,
        caller_window: &str,
        intended_use: GrantUse,
        expected_kind: GrantKind,
    ) -> Result<Arc<T>, GrantError>
    where
        T: GrantResource,
    {
        if expected_kind != T::KIND { return Err(GrantError::ResourceTypeMismatch); }
        // Destination/output resources authorize filesystem mutation. They can
        // never be acquired through the reusable read-like API; every side
        // effect must consume its exact grant through acquire_once().
        if matches!(expected_kind, GrantKind::OutputDirectory | GrantKind::ArchiveOutput) {
            return Err(GrantError::NotAuthorized);
        }
        self.acquire_inner(grant_id, caller_window, intended_use, expected_kind, false)
    }

    /// Atomically consume a grant before the caller performs a side effect.
    /// The returned Arc keeps the already-open native resource alive for that operation.
    /// The compile-time resource-kind binding rejects mismatches before grant lookup.
    pub(crate) fn acquire_once<T>(
        &self,
        grant_id: &str,
        caller_window: &str,
        intended_use: GrantUse,
        expected_kind: GrantKind,
    ) -> Result<Arc<T>, GrantError>
    where
        T: GrantResource,
    {
        if expected_kind != T::KIND { return Err(GrantError::ResourceTypeMismatch); }
        self.acquire_inner(grant_id, caller_window, intended_use, expected_kind, true)
    }

    fn acquire_inner<T>(
        &self,
        grant_id: &str,
        caller_window: &str,
        intended_use: GrantUse,
        expected_kind: GrantKind,
        consume: bool,
    ) -> Result<Arc<T>, GrantError>
    where
        T: GrantResource,
    {
        if expected_kind != T::KIND { return Err(GrantError::ResourceTypeMismatch); }
        if !is_valid_grant_id(grant_id)
        {
            return Err(GrantError::InvalidOrExpired);
        }
        if caller_window.is_empty() || caller_window.len() > 64 {
            return Err(GrantError::NotAuthorized);
        }

        let mut entries = self.entries.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        let now = Instant::now();
        let expired = entries
            .get(grant_id)
            .map(|entry| entry.expires_at <= now)
            .unwrap_or(false);
        if expired {
            let expired_resource = entries.remove(grant_id);
            drop(entries);
            drop(expired_resource);
            return Err(GrantError::InvalidOrExpired);
        }

        let entry = entries
            .get(grant_id)
            .ok_or(GrantError::InvalidOrExpired)?;
        if entry.owner_window != caller_window
            || entry.kind != expected_kind
            || !kind_allows_use(entry.kind, intended_use)
            || !entry.allowed_uses.contains(&intended_use)
        {
            // Deliberately do not reveal which authorization check failed.
            return Err(GrantError::NotAuthorized);
        }

        let resource = Arc::clone(&entry.resource);
        if consume {
            // Removal occurs under the same lock as authorization, preventing two
            // concurrent commands from consuming the same one-shot grant.
            entries.remove(grant_id);
        }
        drop(entries);
        resource
            .downcast::<T>()
            .map_err(|_| GrantError::ResourceTypeMismatch)
    }

    /// Revoke one grant. Returns false for unknown grants or a foreign window.
    pub(crate) fn revoke(&self, grant_id: &str, caller_window: &str) -> Result<bool, GrantError> {
        if !is_valid_grant_id(grant_id) {
            return Ok(false);
        }
        let mut entries = self.entries.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        let authorized = entries.get(grant_id)
            .map(|entry| entry.owner_window == caller_window)
            .unwrap_or(false);
        if !authorized { return Ok(false); }
        let removed = entries.remove(grant_id);
        drop(entries);
        let did_remove = removed.is_some();
        drop(removed);
        Ok(did_remove)
    }

    /// Revoke every grant owned by a WebView when it closes.
    pub(crate) fn revoke_window(&self, caller_window: &str) -> Result<usize, GrantError> {
        // Lock order is always closed_windows -> entries in issue/revoke_window.
        // Holding both makes the destroyed-window marker atomic with grant removal.
        let mut closed_windows = self.closed_windows.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        closed_windows.insert(caller_window.to_owned());
        let mut entries = self.entries.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        let keys: Vec<String> = entries.iter()
            .filter(|(_, entry)| entry.owner_window == caller_window)
            .map(|(key, _)| key.clone()).collect();
        let removed: Vec<GrantEntry> = keys.into_iter().filter_map(|key| entries.remove(&key)).collect();
        let count = removed.len();
        drop(entries);
        drop(closed_windows);
        drop(removed);
        Ok(count)
    }

    /// Revoke all outstanding grants during application shutdown.
    pub(crate) fn revoke_all(&self) -> Result<usize, GrantError> {
        // Serialize shutdown with issuance so no picker can insert a late grant
        // after the registry has been drained.
        let _closed_windows = self.closed_windows.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        self.shutting_down.store(true, Ordering::Release);
        let mut entries = self.entries.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        let removed: Vec<GrantEntry> = entries.drain().map(|(_, entry)| entry).collect();
        let count = removed.len();
        drop(entries);
        drop(_closed_windows);
        drop(removed);
        Ok(count)
    }

    /// Opportunistic cleanup; call on grant issue and on a periodic native tick.
    pub(crate) fn purge_expired(&self) -> Result<usize, GrantError> {
        let mut entries = self.entries.lock().map_err(|_| GrantError::RegistryPoisoned)?;
        let removed = take_expired_locked(&mut entries, Instant::now());
        let count = removed.len();
        drop(entries);
        drop(removed);
        Ok(count)
    }
}


fn is_valid_grant_id(grant_id: &str) -> bool {
    grant_id.len() == TOKEN_LENGTH
        && grant_id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && Uuid::parse_str(grant_id).is_ok()
}

fn kind_allows_use(kind: GrantKind, usage: GrantUse) -> bool {
    matches!(
        (kind, usage),
        (GrantKind::InputFile, GrantUse::HashInput | GrantUse::CopySource | GrantUse::ArchiveSource)
            | (GrantKind::InputSelection, GrantUse::HashInput | GrantUse::CopySource | GrantUse::ArchiveSource | GrantUse::EnumerateDirectory)
            | (GrantKind::InputDirectory, GrantUse::CopySource | GrantUse::ArchiveSource | GrantUse::EnumerateDirectory)
            | (GrantKind::OutputDirectory, GrantUse::CopyDestination)
            | (GrantKind::ArchiveOutput, GrantUse::CreateArchive)
    )
}

fn take_expired_locked(
    entries: &mut HashMap<String, GrantEntry>,
    now: Instant,
) -> Vec<GrantEntry> {
    let expired_keys: Vec<String> = entries.iter()
        .filter(|(_, entry)| entry.expires_at <= now)
        .map(|(key, _)| key.clone())
        .collect();
    expired_keys.into_iter().filter_map(|key| entries.remove(&key)).collect()
}

fn sanitize_display_name(value: &str) -> String {
    let filtered: String = value
        .chars()
        .filter(|ch| {
            !ch.is_control()
                && !matches!(*ch, '/' | '\\' | ':')
                && !is_bidi_control(*ch)
        })
        .take(MAX_DISPLAY_NAME_CHARS)
        .collect();
    let trimmed = filtered.trim();
    if trimmed.is_empty() {
        "(unnamed)".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn is_bidi_control(ch: char) -> bool {
    matches!(
        ch as u32,
        0x061C | 0x200E | 0x200F | 0x202A..=0x202E | 0x2066..=0x2069
    )
}

/// Periodically removes expired grants so their native handles are released
/// even when no further IPC command arrives. Dropping this value stops and joins
/// the worker promptly; it does not leave a detached thread behind.
pub struct GrantReaper {
    stop: Arc<std::sync::atomic::AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl GrantReaper {
    pub fn start(registry: GrantRegistry, interval: Duration) -> std::io::Result<Self> {
        use std::sync::atomic::AtomicBool;
        use std::thread;

        if interval.is_zero() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Grant reaper interval must be non-zero",
            ));
        }

        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let worker = thread::Builder::new()
            .name("fileforge-grant-reaper".to_owned())
            .spawn(move || {
                while !worker_stop.load(std::sync::atomic::Ordering::Acquire) {
                    thread::park_timeout(interval);
                    if worker_stop.load(std::sync::atomic::Ordering::Acquire) {
                        break;
                    }
                    // A poisoned registry fails closed; the next command will
                    // report the registry as unavailable rather than bypass it.
                    let _ = registry.purge_expired();
                }
            })?;

        Ok(Self {
            stop,
            worker: Some(worker),
        })
    }
}

impl Drop for GrantReaper {
    fn drop(&mut self) {
        self.stop
            .store(true, std::sync::atomic::Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct TestHandle(u64);
    impl GrantResource for TestHandle { const KIND: GrantKind = GrantKind::InputFile; }
    impl super::GrantResource for TestSelectionHandle { const KIND: GrantKind = GrantKind::InputSelection; }
    #[derive(Debug)]
    struct TestSelectionHandle(u64);
    #[derive(Debug)]
    struct TestArchiveOutputHandle(u64);
    impl GrantResource for TestArchiveOutputHandle { const KIND: GrantKind = GrantKind::ArchiveOutput; }
    #[derive(Debug)]
    struct TestOutputDirectoryHandle(u64);
    impl GrantResource for TestOutputDirectoryHandle { const KIND: GrantKind = GrantKind::OutputDirectory; }

    fn metadata() -> GrantMetadata {
        GrantMetadata {
            display_name: r"C:\Users\Alice\report.txt".to_owned(),
            kind: GrantKind::InputFile,
            size_bytes: Some(12),
        }
    }

    fn issue(registry: &GrantRegistry) -> GrantDescriptor {
        registry
            .issue(
                "main",
                metadata(),
                [GrantUse::HashInput, GrantUse::CopySource],
                Duration::from_secs(60),
                Arc::new(TestHandle(42)),
            )
            .expect("issue grant")
    }

    #[test]
    fn grant_token_is_strict_lowercase_hex() {
        assert!(is_valid_grant_id("0123456789abcdef0123456789abcdef"));
        assert!(!is_valid_grant_id("0123456789ABCDEF0123456789ABCDEF"));
        assert!(!is_valid_grant_id("0123456789abcdef0123456789abcdeg"));
        assert!(!is_valid_grant_id("short"));
    }

    #[test]
    fn grant_is_bound_to_owner_and_intended_use() {
        let registry = GrantRegistry::default();
        let grant = issue(&registry);
        let handle = registry
            .acquire::<TestHandle>(
                &grant.grant_id,
                "main",
                GrantUse::HashInput,
                GrantKind::InputFile,
            )
            .expect("authorized acquire");
        assert_eq!(handle.0, 42);

        assert_eq!(
            registry.acquire::<TestHandle>(
                &grant.grant_id,
                "settings-window",
                GrantUse::HashInput,
                GrantKind::InputFile,
            ).unwrap_err(),
            GrantError::NotAuthorized
        );
        assert_eq!(
            registry.acquire::<TestHandle>(
                &grant.grant_id,
                "main",
                GrantUse::CreateArchive,
                GrantKind::InputFile,
            ).unwrap_err(),
            GrantError::NotAuthorized
        );
    }

    #[test]
    fn grant_rejects_wrong_resource_kind_and_type() {
        let registry = GrantRegistry::default();
        let grant = issue(&registry);
        assert_eq!(
            registry.acquire::<TestHandle>(
                &grant.grant_id,
                "main",
                GrantUse::HashInput,
                GrantKind::OutputDirectory,
            ).unwrap_err(),
            GrantError::ResourceTypeMismatch
        );
        assert_eq!(
            registry.acquire::<TestSelectionHandle>(
                &grant.grant_id,
                "main",
                GrantUse::HashInput,
                GrantKind::InputFile,
            ).unwrap_err(),
            GrantError::ResourceTypeMismatch
        );
    }

    #[test]
    fn revoke_is_owner_scoped_and_invalidates_the_token() {
        let registry = GrantRegistry::default();
        let grant = issue(&registry);
        assert!(!registry.revoke(&grant.grant_id, "other-window").unwrap());
        assert!(registry.revoke(&grant.grant_id, "main").unwrap());
        assert_eq!(
            registry.acquire::<TestHandle>(
                &grant.grant_id,
                "main",
                GrantUse::HashInput,
                GrantKind::InputFile,
            ).unwrap_err(),
            GrantError::InvalidOrExpired
        );
    }

    #[test]
    fn active_grant_capacity_bounds_sessions_not_file_count() {
        let registry = GrantRegistry::default();
        for index in 0..MAX_ACTIVE_GRANTS_PER_WINDOW {
            registry.issue(
                "main",
                metadata(),
                [GrantUse::HashInput],
                Duration::from_secs(60),
                Arc::new(TestHandle(index as u64)),
            ).expect("grant session within control-plane budget");
        }
        assert_eq!(registry.issue(
            "main", metadata(), [GrantUse::HashInput], Duration::from_secs(60), Arc::new(TestHandle(999))
        ).unwrap_err(), GrantError::CapacityExceeded);
        // The resource may itself be a disk-backed batch manifest containing
        // arbitrarily many selected roots; the registry stores one session token.
        registry.revoke_window("main").expect("revoke window grants");
        let selection_registry = GrantRegistry::default();
        let batch = selection_registry.issue(
            "main",
            GrantMetadata { display_name: "selection (large batch)".into(), kind: GrantKind::InputSelection, size_bytes: None },
            [GrantUse::CopySource, GrantUse::ArchiveSource],
            Duration::from_secs(60),
            Arc::new(TestSelectionHandle(1000)),
        ).expect("one grant for a batch selection");
        let manifest = selection_registry.acquire::<TestSelectionHandle>(
            &batch.grant_id, "main", GrantUse::CopySource, GrantKind::InputSelection
        ).expect("read-only batch manifest resource");
        assert_eq!(manifest.0, 1000);
    }

    #[test]
    fn closing_window_revokes_its_grants_only() {
        let registry = GrantRegistry::default();
        let grant = issue(&registry);
        registry.issue(
            "other-window",
            metadata(),
            [GrantUse::HashInput],
            Duration::from_secs(60),
            Arc::new(TestHandle(7)),
        ).expect("second grant");
        assert_eq!(registry.revoke_window("main").unwrap(), 1);
        assert_eq!(registry.purge_expired().unwrap(), 0);
        assert_eq!(registry.acquire::<TestHandle>(
            &grant.grant_id, "main", GrantUse::HashInput, GrantKind::InputFile
        ).unwrap_err(), GrantError::InvalidOrExpired);
    }

    #[test]
    fn destroyed_window_cannot_receive_a_late_picker_grant() {
        let registry = GrantRegistry::default();
        let _grant = issue(&registry);
        registry.revoke_window("main").expect("close window");
        assert_eq!(registry.issue(
            "main", metadata(), [GrantUse::HashInput], Duration::from_secs(60), Arc::new(TestHandle(77))
        ).unwrap_err(), GrantError::NotAuthorized);
        assert!(registry.issue(
            "other-window", metadata(), [GrantUse::HashInput], Duration::from_secs(60), Arc::new(TestHandle(88))
        ).is_ok());
    }

    #[test]
    fn one_shot_grant_is_consumed_atomically() {
        let registry = GrantRegistry::default();
        let grant = registry.issue(
            "main",
            metadata(),
            [GrantUse::HashInput],
            Duration::from_secs(60),
            Arc::new(TestHandle(9)),
        ).expect("issue one-shot grant");

        let handle = registry.acquire_once::<TestHandle>(
            &grant.grant_id, "main", GrantUse::HashInput, GrantKind::InputFile
        ).expect("first acquire consumes grant");
        assert_eq!(handle.0, 9);
        assert_eq!(registry.acquire_once::<TestHandle>(
            &grant.grant_id, "main", GrantUse::HashInput, GrantKind::InputFile
        ).unwrap_err(), GrantError::InvalidOrExpired);
    }

    #[test]
    fn one_shot_type_mismatch_is_rejected_without_consuming_the_valid_typed_grant() {
        let registry = GrantRegistry::default();
        let grant = issue(&registry);
        assert_eq!(registry.acquire_once::<TestSelectionHandle>(
            &grant.grant_id, "main", GrantUse::HashInput, GrantKind::InputFile
        ).unwrap_err(), GrantError::ResourceTypeMismatch);
        assert!(registry.acquire_once::<TestHandle>(
            &grant.grant_id, "main", GrantUse::HashInput, GrantKind::InputFile
        ).is_ok());
    }

    #[test]
    fn display_name_strips_paths_controls_and_bidi_overrides() {
        let value = sanitize_display_name("..\\secret\u{202e}txt\n:report.txt");
        assert!(!value.contains('\\'));
        assert!(!value.contains('/'));
        assert!(!value.contains(':'));
        assert!(!value.contains('\u{202e}'));
        assert!(!value.contains('\n'));
    }

    #[test]
    fn incompatible_kind_and_use_are_rejected_at_issue_time() {
        let registry = GrantRegistry::default();
        assert_eq!(registry.issue(
            "main", metadata(), [GrantUse::CreateArchive], Duration::from_secs(60), Arc::new(TestHandle(1))
        ).unwrap_err(), GrantError::InvalidRequest);
    }

    #[test]
    fn output_directory_grants_are_typed_and_one_shot() {
        let registry = GrantRegistry::default();
        let grant = registry.issue(
            "main",
            GrantMetadata { display_name: "Exports".into(), kind: GrantKind::OutputDirectory, size_bytes: None },
            [GrantUse::CopyDestination],
            Duration::from_secs(60),
            Arc::new(TestOutputDirectoryHandle(77)),
        ).expect("issue output directory grant");

        assert_eq!(registry.acquire::<TestOutputDirectoryHandle>(
            &grant.grant_id, "main", GrantUse::CopyDestination, GrantKind::OutputDirectory
        ).unwrap_err(), GrantError::NotAuthorized, "destination grants must not be reusable");
        assert_eq!(registry.acquire_once::<TestOutputDirectoryHandle>(
            &grant.grant_id, "foreign-window", GrantUse::CopyDestination, GrantKind::OutputDirectory
        ).unwrap_err(), GrantError::NotAuthorized, "another window cannot consume the grant");
        assert_eq!(registry.acquire_once::<TestOutputDirectoryHandle>(
            &grant.grant_id, "main", GrantUse::CreateArchive, GrantKind::OutputDirectory
        ).unwrap_err(), GrantError::NotAuthorized, "a destination grant cannot authorize archive output");

        let destination = registry.acquire_once::<TestOutputDirectoryHandle>(
            &grant.grant_id, "main", GrantUse::CopyDestination, GrantKind::OutputDirectory
        ).expect("the intended operation consumes the grant exactly once");
        assert_eq!(destination.0, 77);
        assert_eq!(registry.acquire_once::<TestOutputDirectoryHandle>(
            &grant.grant_id, "main", GrantUse::CopyDestination, GrantKind::OutputDirectory
        ).unwrap_err(), GrantError::InvalidOrExpired);
    }

    #[test]
    fn archive_output_cannot_be_acquired_reusably() {
        let registry = GrantRegistry::default();
        let grant = registry.issue(
            "main",
            GrantMetadata { display_name: "archive.zip".into(), kind: GrantKind::ArchiveOutput, size_bytes: None },
            [GrantUse::CreateArchive],
            Duration::from_secs(60),
            Arc::new(TestArchiveOutputHandle(3)),
        ).expect("issue archive output");
        assert_eq!(registry.acquire::<TestArchiveOutputHandle>(
            &grant.grant_id, "main", GrantUse::CreateArchive, GrantKind::ArchiveOutput
        ).unwrap_err(), GrantError::NotAuthorized);
        let output = registry.acquire_once::<TestArchiveOutputHandle>(
            &grant.grant_id, "main", GrantUse::CreateArchive, GrantKind::ArchiveOutput
        ).expect("archive output resource");
        assert_eq!(output.0, 3);
    }

    #[test]
    fn concurrent_one_shot_acquisition_succeeds_exactly_once() {
        use std::sync::Barrier;
        use std::thread;

        let registry = GrantRegistry::default();
        let grant = issue(&registry);
        let barrier = Arc::new(Barrier::new(8));
        let mut workers = Vec::new();
        for _ in 0..8 {
            let registry = registry.clone();
            let grant_id = grant.grant_id.clone();
            let barrier = Arc::clone(&barrier);
            workers.push(thread::spawn(move || {
                barrier.wait();
                registry.acquire_once::<TestHandle>(
                    &grant_id, "main", GrantUse::HashInput, GrantKind::InputFile
                ).is_ok()
            }));
        }
        let successes = workers
            .into_iter()
            .map(|worker| worker.join().expect("worker"))
            .filter(|success| *success)
            .count();
        assert_eq!(successes, 1);
    }

    #[test]
    fn shutdown_revokes_every_grant() {
        let registry = GrantRegistry::default();
        let _main = issue(&registry);
        registry.issue(
            "other-window", metadata(), [GrantUse::HashInput], Duration::from_secs(60), Arc::new(TestHandle(5))
        ).expect("second grant");
        assert_eq!(registry.revoke_all().unwrap(), 2);
        assert_eq!(registry.purge_expired().unwrap(), 0);
        assert_eq!(registry.issue(
            "main", metadata(), [GrantUse::HashInput], Duration::from_secs(60), Arc::new(TestHandle(6))
        ).unwrap_err(), GrantError::NotAuthorized);
    }

    #[test]
    fn invalid_ttl_and_empty_use_set_are_rejected() {
        let registry = GrantRegistry::default();
        assert_eq!(registry.issue(
            "main", metadata(), [], Duration::from_secs(10), Arc::new(TestHandle(1))
        ).unwrap_err(), GrantError::InvalidRequest);
        assert_eq!(registry.issue(
            "main", metadata(), [GrantUse::HashInput], Duration::from_secs(3601), Arc::new(TestHandle(1))
        ).unwrap_err(), GrantError::InvalidRequest);
        assert_eq!(registry.issue(
            "main", metadata(), [GrantUse::HashInput], Duration::from_millis(200), Arc::new(TestHandle(1))
        ).unwrap_err(), GrantError::InvalidRequest);
    }

    #[test]
    fn display_name_cannot_smuggle_path_or_bidi_control() {
        let value = sanitize_display_name("../safe\u{202e}txt\\evil");
        assert_eq!(value, "..safetxtevil");
        assert!(!value.contains('/'));
        assert!(!value.contains('\\'));
    }
}
