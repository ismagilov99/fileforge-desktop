# FileForge durable operation journal — Stage 5 implementation record

**Status:** implementation foundation authored; SQLite schema independently exercised; Rust wrapper and Windows executor NOT COMPILED / NOT RUNTIME-VERIFIED.  
**Scope:** durable operation metadata, transaction state machine, checkpoint/recovery decisions and cleanup evidence.  
**Critical boundary:** this module is not a file writer. It is not registered as a Tauri command and does not create, copy, rename, delete, extract or publish user files. Desktop output remains read-only.

## 1. Why this exists

The existing directory-scan manifest is disposable scan state. It is not suitable for recording an output transaction whose temporary object may survive application crashes. The new `security::output_broker` foundation separates durable operation history from the directory scanner and provides a fail-closed protocol for a future native Output Broker.

The journal stores enough information for a trusted native executor to decide whether it can resume, verify, publish, clean up or quarantine an operation after restart. It does **not** make a filesystem observation true merely because the caller claims it: every identity, size and digest still has to be collected through a verified native handle and passed to the journal API.

## 2. Source files

- `src-tauri/src/security/output_broker/journal_schema.sql` — schema v1, constraints, indexes and triggers.
- `src-tauri/src/security/output_broker/journal.rs` — SQLite connection profile, record model, validated state transitions and checkpoint APIs.
- `src-tauri/src/security/output_broker/recovery.rs` — pure recovery planner. It does not perform I/O.
- `src-tauri/src/security/output_broker/mod.rs` — internal module boundary and safety warning.
- `src-tauri/src/security/mod.rs` — registers the internal module only; no Tauri command is exposed.
- `scripts/test_operation_journal.py` — independent file-backed SQLite crash/constraint regression harness.

## 3. Persistent database identity and opening

The database uses:

- `application_id = 0x46464F4A` (`FFOJ`);
- `user_version = 1`;
- `journal_metadata.schema_sha256 = SHA-256(canonical-LF form of the exact embedded SQL schema)`;
- an immutable metadata table and required-table/index/trigger presence checks;
- Full `PRAGMA integrity_check(1)` plus `PRAGMA foreign_key_check` before accepting an existing journal.

The schema fingerprint is a compatibility guard, not an authentication mechanism or keyed MAC. It detects accidental schema drift and a build opening a journal produced from different SQL bytes. Because a stored fingerprint can be left untouched while `sqlite_master` is rewritten, open verification additionally compares all application-owned table/index/trigger definitions with a fresh in-memory database built from this binary’s embedded schema. Neither check authenticates journal row contents against a process that can replace the whole database; the private-directory ACL/owner boundary is still mandatory. The application version must be incremented and an explicit migration written before changing the schema; startup does not migrate unknown versions.

### Connection profile

The Rust wrapper currently configures and verifies these per-connection settings. On every open it compares application-owned `sqlite_master` definitions against the embedded schema, then runs full `PRAGMA integrity_check(1)` and `PRAGMA foreign_key_check`: foreign-key enforcement is connection-local, and enabling it does not retroactively reject orphan rows written by an earlier connection with enforcement disabled. `integrity_check` detects malformed records, missing/surplus index entries and UNIQUE/CHECK/NOT NULL violations, but it does not validate foreign-key relationships; the explicit `foreign_key_check` rejects any returned violation. The full pass is more expensive than `quick_check` and must be profiled once journal size/retention limits are defined.

| Setting | Required value | Reason |
|---|---:|---|
| `journal_mode` | `DELETE` | Rollback-journal transaction model. |
| `synchronous` | `EXTRA` (`3`) | Strongest SQLite rollback-journal durability profile; SQLite documents the extra directory sync after journal unlink in DELETE mode. |
| `foreign_keys` | `ON` (`1`) | Enforce input/event relations. |
| `trusted_schema` | `OFF` (`0`) | Do not permit unaudited SQL functions/virtual tables in schema expressions and triggers. |
| `secure_delete` | `ON` (`1`) | Overwrite deleted ordinary-table content. This does not erase every possible forensic trace or replace encryption. |
| `temp_store` | `MEMORY` (`2`) | Keep SQLite temporary tables/indexes in memory. |
| `cache_size` | `-4096` | Target a bounded ~4 MiB page cache. |
| `mmap_size` | `0` | Disable SQLite memory-mapped database I/O. |

Every PRAGMA is read back. SQLite explicitly documents that unknown PRAGMAs may be silently ignored, so setting a value without verifying it is insufficient.

All access to `rusqlite::Connection` is serialized through one Rust `Mutex`; the connection is opened with `SQLITE_OPEN_NO_MUTEX`. This is an intentional paired design, not an assertion that the connection is safe for simultaneous use without the mutex.

### Important path-opening limitation

`SQLITE_OPEN_NOFOLLOW` is used on both creation and open-existing paths. In rusqlite 0.44.0, its documented contract is that the **database filename** cannot be a symbolic link. It does not prove that parent directories are race-free or that the file is beneath the verified private application-data directory. `create_new()` currently has a create-then-SQLite-open path gap as well. Therefore these path-based constructors are scaffolding only and must not be used by a production broker until the app-data directory, every ancestor and the database/journal files are protected by a Windows-verified, handle-relative open strategy (or a reviewed SQLite VFS that provides the equivalent guarantee).

The SQLite schema-install DDL and metadata fingerprint are written in one `BEGIN IMMEDIATE` transaction. A process crash before `COMMIT` must leave no partially installed schema. The Python harness exercises this rollback behavior in a child process.

## 4. Data model

### `operations`

One row per native operation, with:

- native-generated UUIDv4 hex operation ID (32 lowercase hex chars);
- owner-window token limited to a short native identifier;
- operation kind (copy/move/archive create/extract/text export/merge/image export);
- destination volume serial and 128-bit file ID;
- output basename as UTF-16LE bytes;
- native-generated staging basename `.fileforge-stage-<operation-id>` as UTF-16LE bytes;
- optional expected size, monotonic byte/checkpoint counters, checkpoint SHA-256, full read-back SHA-256;
- temporary and final file identities (volume + 128-bit ID);
- error category, timestamp and monotonically incremented revision;
- independent `staging_cleanup_state`.

Names are stored as UTF-16 code units rather than assuming UTF-8 round-trips every Windows filename. New **output** basenames use a stricter policy: exactly one component; valid UTF-16; NFC; no path/ADS/control/bidi syntax, trailing dot/space or DOS device names including superscript COM/LPT aliases. Source names remain lossless in the input component blob. NFC is provided by the pinned `unicode-normalization` crate and follows Unicode normalization rules; this output-name policy is not a universal filename equivalence algorithm.

The partial unique index prevents two active or cleanup-pending operations from claiming the same binary UTF-16 destination name under the same destination directory identity. **It does not yet implement Windows ordinal case-insensitive collision semantics or all filesystem-specific Unicode equivalence rules.** The future executor must check the final destination using the actual target filesystem/Windows API and fail closed on ambiguity. Do not treat SQLite BLOB equality as proof of Windows name uniqueness.

### `operation_inputs`

Input references store source root identity, child identity, size, timestamps, attributes, optional source hash and a length-delimited relative path. The path encoding is:

1. 32-bit little-endian component count;
2. for each component, 32-bit little-endian UTF-16 code-unit count;
3. the original UTF-16 code units in little-endian order.

Absolute paths, WebView grant IDs, credentials and bearer tokens are not persisted. Source input records are immutable after the plan is created. Resume must reacquire fresh native source grants and revalidate root and child identities/metadata; a previous UI selection token is not durable authorization.

### `operation_events`

Append-only history for creation, state transitions, checkpoints and cleanup changes. Events are inserted by SQL triggers in the same SQLite transaction as the state mutation. UPDATE and DELETE are rejected by triggers. The journal retains error categories, not raw filesystem paths or arbitrary diagnostics.

## 5. State machine and invariants

Normal path:

`planned → temp_created → writing → flushed → verified → publishing → published → completed`

Pre-publication cancellation/failure can occur from `planned`, `temp_created`, `writing`, `flushed` or `verified`. A staging object means cleanup remains pending and the terminal row stays in the recovery queue until cleanup is confirmed. `publishing` is the durable intent written **before** the physical no-replace rename.

`recovery_required` is an explicit ambiguous/interrupted state. It is not equivalent to failure and cannot be cancelled or finalized while a staging artifact may still exist. It can return to `writing` only through checkpoint resume after exact identity/length/prefix-hash validation; it can return to `publishing` only after a fresh full staging read-back matches the journal; it can become `published` only after the final-name object is shown to be the same file ID, size and full SHA-256.

### Database-enforced invariants

- Operation plan/input records are immutable after creation.
- Every UPDATE increments `revision` exactly by one.
- Progress and checkpoint counters never decrease or exceed expected bounds.
- Checkpoint/full hashes must have correct length and may be changed only at their matching protocol boundary.
- Temp identity can be recorded only on `planned → temp_created`, and must be on the destination volume.
- Final identity can be recorded only at publication and must equal the recorded staging identity (same volume and file ID).
- `flushed` requires written bytes to equal checkpoint bytes and the known expected size, if present.
- `verified` requires a complete read-back byte count and full SHA-256.
- `publishing` requires a full verified output.
- `published` requires the final identity to equal the staging identity and staging cleanup to be `complete` in the same journal transition.
- `completed` requires final identity, full hash, exact byte verification and cleanup complete.
- State, cleanup and metadata events are appended atomically.
- Quarantine is sticky: it cannot be cleared to `complete`, resumed, or transitioned through the ordinary state machine.
- A `recovery_required` zero-byte record that already contains a full output hash or final identity but has neither staging nor final object is quarantined; it is not misclassified as an operation that never created output.

## 6. Staging cleanup semantics

`staging_cleanup_state` is separate from operation state:

- `not_required` — no staging object was ever recorded;
- `pending` — the executor must verify whether the exact staging object exists and clean it or acknowledge absence;
- `complete` — handle-relative cleanup/absence has been proven;
- `quarantined` — identity or filesystem evidence was ambiguous; automatic cleanup/recovery is forbidden.

This separation prevents cancelled/failed terminal operations from disappearing from the recovery queue while a temp file remains. The recovery index includes terminal rows with pending/quarantined cleanup.

The journal never deletes a file. `complete_verified_staging_cleanup()` may be called only after the executor has revalidated the destination-parent identity and either opened the staging leaf handle-relatively, matched its recorded file ID, deleted through that verified handle and confirmed the name absent, or confirmed the name was already absent. A different/replaced object must be quarantined. A quarantined artifact cannot be automatically re-acknowledged as cleaned.

## 7. Checkpoint, verification and publication protocol

1. Create operation plan + immutable input rows + creation event in one `BEGIN IMMEDIATE` transaction.
2. Create a same-volume staging file through a private, handle-relative, exclusive Windows create operation. Record volume/file ID in `temp_created` only after querying it from the returned handle.
3. Write bounded chunks. Before each checkpoint: flush staging data, re-read through a verified handle, compute prefix SHA-256 and exact durable byte count; then commit `record_checkpoint`.
4. A zero-byte output uses the initial zero checkpoint; `record_checkpoint(0, ...)` is rejected.
5. After all expected bytes are written, flush and do a complete read-back. `mark_flushed` and `mark_verified` cannot be inferred from the writer's incremental hash alone.
6. Re-open/read the staging file and pass observed file identity, exact size and full hash into `begin_publish`; the SQL update must match the already durable verified row.
7. Publish with a true same-volume, handle-relative, no-replace rename. `exists()` followed by rename is not an acceptable no-clobber primitive.
8. Re-open the final name handle-relatively; verify final identity equals the original temp identity and verify exact size/hash. Only then call `record_published`.
9. Re-open/read the final object again before `complete`; pass observed final identity, size and full hash.
10. On cancellation/failure before publish, cleanup the exact recorded staging object by handle, or acknowledge its absence. Any mismatch is quarantined.

The current Rust API now requires the relevant identity/size/hash observations for resume, begin-publish, recovered-publish and terminal completion. These parameters are contracts for a future internal executor, not proof by themselves; the caller must produce them from freshly reopened handles.

## 8. Recovery planner

`recovery.rs` is a pure decision function over a journal snapshot and a `RecoveryObservation` supplied by the future Windows executor. It performs no filesystem operation.

- Destination parent identity mismatch/missing → quarantine.
- Previously quarantined cleanup state → quarantine without automatic retry, even if a path currently appears absent.
- `temp_created`/`writing`: exact temp ID and valid checkpoint prefix → resume from last durable checkpoint, otherwise quarantine.
- `flushed`: exact temp ID, exact durable size and prefix hash → full read-back verification; otherwise quarantine.
- `verified`: exact temp ID, byte count and full output hash → retry no-replace publication; otherwise quarantine.
- `publishing`: either temp remains and final is absent, or temp name is absent and final name is the exact same file ID with full size/hash; both names present is ambiguous and quarantined.
- `recovery_required`: a final-name object is accepted only if the journal already records full output verification, temp name is absent and final ID/size/full hash match. A final object matching only a partial checkpoint is never accepted. Both temp and final names present is quarantine. A missing zero-byte output is quarantined when the journal has already recorded a full hash or final identity; only a genuinely uncreated zero-byte operation may be finalized without output.
- cancelled/failed: exact owned temp → identity-checked cleanup; missing temp/final → cleanup acknowledgement; replaced/unexpected object → quarantine.
- completed: the recorded final object is checked for identity/size/hash; a mismatch is surfaced as quarantine/audit evidence, never automatic deletion.

## 9. Current implementation boundary — what is not done

The following are still mandatory before production use:

1. **Secure journal file location/opening:** create/verify the private app-data directory, ACL/owner/DACL and all ancestors; use a handle-relative/custom-VFS strategy for the database and SQLite rollback journal; resolve the create-new/reopen race; flush directory metadata appropriately.
2. **Actual Windows filesystem executor:** handle-relative parent/leaf opens, no-reparse traversal, `FILE_ID_INFO` identity capture, same-volume exclusive staging create, sharing-mode policy, handle-relative no-replace rename, delete-through-handle cleanup, identity revalidation at every boundary.
3. **Real transaction durability:** Windows/NTFS and ReFS power-loss/process-kill/disk-full tests, journal file/journal directory durability, interrupted schema install, concurrent process contention, antivirus/indexer/share violations, permission revocation and removable-volume unplug.
4. **Schema/version lifecycle:** decide how schema upgrades preserve or quarantine old journals; v1 intentionally refuses unknown versions/fingerprints.
5. **Name collision model:** Windows ordinal case-insensitive semantics, normalization collisions, trailing-name edge cases and target filesystem-specific rules must be enforced by native executor, not the current SQL BLOB unique index.
6. **Resource policy:** maximum database size, number of operations/events/inputs, event retention/export policy, checkpoint cadence, WAL/rollback growth, disk-full behavior and pruning/compaction policy with audit integrity.
7. **Error and telemetry policy:** typed Win32/NTSTATUS mapping, redacted diagnostics, log retention and user-visible recoverability.
8. **Native integration:** Tauri command registration, window ownership, cancellation wiring and frontend typed contracts must be deferred until all gates pass. The module is not wired.
9. **Test execution:** `cargo fmt --check`, `cargo check`, `cargo test`, Clippy, Windows x64 MSVC build and real runtime tests have not run in this environment.

**No user output functionality is enabled by this implementation.** This is a durable metadata/state-machine foundation, not a finished Output Broker, writer or recovery service.

## 10. Local evidence from this checkpoint

`python scripts/test_operation_journal.py` currently reports **23 PASS / 0 FAIL** using temporary file-backed SQLite databases. Tests cover schema identity and hardening PRAGMAs, schema fingerprint and live `sqlite_master` definition tampering, atomic schema installation rollback after an abrupt child-process exit, create/input transaction atomicity, append-only events, state transitions, monotonic checkpoints, destination-name exclusivity, terminal staging cleanup queue, cancellation after verified-but-not-published output, sticky quarantine, pre-commit crash rollback, post-commit immediate process exit durability, path/token schema exclusions, same-volume staging constraints, published-state cleanup preconditions and foreign-key orphan detection. The foreign-key test deliberately inserts an orphan with enforcement disabled, demonstrates that `quick_check(1)` still returns `ok`, then proves `foreign_key_check` reports the violation.

This evidence is stronger than SQL-string parsing because SQLite actually executes the schema and triggers. It is still **not** a Rust binary test: Python's SQLite library is not the pinned rusqlite/SQLite build. The Rust unit tests in `journal.rs` and `recovery.rs` are authored but not executed because this environment has no `rustc`, Cargo or rustfmt. No Windows filesystem executor exists yet, so no NTFS/ReFS runtime result is claimed.

## 11. References used

- [rusqlite 0.44.0 `OpenFlags`](https://docs.rs/rusqlite/0.44.0/rusqlite/struct.OpenFlags.html) — `NOFOLLOW` applies to the database filename; `NO_MUTEX` and connection thread-safety considerations.
- [SQLite PRAGMA documentation](https://sqlite.org/pragma.html) — `synchronous=EXTRA`, `secure_delete`, `trusted_schema`, `temp_store`, `mmap_size` and the need to verify pragma settings.
- [Microsoft `FILE_ID_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info) — volume serial plus 128-bit file ID identify the file on a single computer; both must be compared.
- [Microsoft `FILE_ID_EXTD_DIR_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_extd_dir_info) — directory enumeration can return a 128-bit file ID with entry metadata.
- [Microsoft `OBJECT_ATTRIBUTES`](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes) — `RootDirectory` allows names relative to a verified directory handle; the planned executor must still apply no-reparse flags and validate opened objects.
- [unicode-normalization 0.1.26](https://docs.rs/unicode-normalization/0.1.26/unicode_normalization/) — Unicode normalization utilities implementing the normalization forms described by UAX #15.

## Durable checkpoint digest immutability

A durable checkpoint must advance its byte offset. The Rust `record_checkpoint` update now requires `checkpoint_bytes < durable_bytes`; a repeated offset is rejected. The SQLite mutation guard rejects both directions of a partial update: changing `checkpoint_sha256` while `checkpoint_bytes` remains unchanged, and advancing `checkpoint_bytes` while retaining the previous digest. This makes the byte offset and prefix SHA-256 one atomic checkpoint fact and prevents either half of the integrity evidence from being rewritten or carried forward stale. The Python SQLite regression suite covers the invariant directly, but this remains schema/API-level evidence until the pinned rusqlite Windows tests execute.

The independent `scripts/test_operation_journal.py` suite (23 tests) is wired into `npm run verify`, desktop static verification aliases, Linux CI, dependency-lock preparation and Windows CI. It exercises actual SQLite schema constraints, triggers, transaction atomicity and crash-before/after-commit behavior; it does not exercise the Rust wrapper or Windows handle-relative filesystem executor.


## Stage 5 delta — recovery and integrity hardening

- `journal_schema.sql` now rejects the `published` transition unless `staging_cleanup_state='complete'` is committed with the final identity. A direct transition while cleanup remains pending is rejected by SQLite itself.
- `recovery.rs` now quarantines a missing zero-byte artifact if any proof of prior creation exists: persisted staging identity, full output SHA-256 or final identity. `FinalizeWithoutOutput` is reserved for a never-created operation with none of those proofs. Rust unit tests isolate each proof and include a no-proof negative control; they are authored but not executed without Cargo.
- `journal.rs::verify_connection` now runs `PRAGMA foreign_key_check` after connection hardening and full `integrity_check(1)`. This catches persisted orphan relationships even if an earlier connection had `foreign_keys=OFF`.
- The independent Python harness reports 23 passing SQLite tests, including the schema-object tampering, foreign-key and publication-cleanup regressions. This exercises the shared SQL schema with Python's SQLite, not the Rust `rusqlite` wrapper or Windows filesystem executor.


## Stage 5 delta — recovery ambiguity and immutable staging-name regression

- Recovery planning for `temp_created` and `writing` now quarantines the case where both the recorded staging name and final name are absent. Those states follow a persisted `temp_created` event and staging file identity; absence is not evidence that the operation never created an object. The planner is still pure logic and does not touch the filesystem.
- A `recovery_required` zero-byte operation is finalized without output only when neither a staging nor final identity was ever recorded and no observed object exists. If a temp identity was persisted and the object has disappeared from both names, it is quarantined.
- Rust unit tests `missing_staging_object_in_temp_created_or_writing_state_is_quarantined` and `recovery_required_missing_zero_byte_staging_is_quarantined_if_identity_was_recorded` are present but **AUTHORED / NOT RUN** because rustc/Cargo are unavailable.
- `operation_plan_immutable` already included `staging_name_utf16`; Stage 5 adds explicit negative test coverage to `test_plan_and_input_records_are_immutable` so a direct SQL UPDATE cannot replace the generated staging basename even when the revision is incremented. The independent SQLite suite remains **23 PASS / 0 FAIL**.
- This adds evidence coverage only; it does not close secure DB opening, handle-relative filesystem execution, production recovery or Windows runtime acceptance.
