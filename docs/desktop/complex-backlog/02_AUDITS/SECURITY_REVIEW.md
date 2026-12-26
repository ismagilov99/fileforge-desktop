# Stage 5 review delta — durable journal metadata (2026-12-23)

The current journal schema/API checkpoint now requires paired monotonic movement of checkpoint byte offset and prefix SHA-256. The SQL trigger rejects changing only the digest at an unchanged offset and rejects advancing the offset with the previous digest. The independent SQLite regression suite has 23 passing tests and explicitly checks both cases plus foreign-key orphan detection.

Security boundary: this is **metadata/state-machine hardening only**. `OperationJournal::create_new/open_existing` still use ordinary paths; SQLite `NOFOLLOW` does not secure parent ancestors, the create/reopen interval or rollback-journal sidecars. The recovery planner is pure decision logic, not a filesystem executor. No native write command is registered and Desktop output remains disabled. Do not treat this delta as a completed security review or production approval.

# Threat model and security invariants

## Assets

User-selected source files/directories, source metadata, grant tokens, app cache manifest, and UI operation state.

## Trust boundaries

1. WebView JavaScript → Tauri IPC: JS is untrusted. It may send only opaque grant IDs, a strict operation ID, and bounded pagination values. It cannot provide a filesystem path or window owner label.
2. Native picker → secure path broker: picker path is still treated as untrusted namespace input; the broker opens one component at a time relative to pinned handles and fails closed on reparse points or unsupported path types.
3. Secure broker → SQLite manifest: only metadata captured from opened handles is persisted; manifest is private temporary state and must be sealed before listing.
4. Window lifecycle → grants/operations: tokens are bound to the creating window; window destruction revokes grants and signals cancellation.
5. Destination picker → output grant: a native folder picker returns only an opaque, one-shot `OutputDirectory` grant. The selected folder is opened through handle-relative Windows traversal with child-create rights only on the destination leaf; the selected directory and ancestor handle chain are retained while `FILE_SHARE_DELETE` remains enabled. Rename is therefore permitted; a future writer must operate relative to the retained native handle and must never re-resolve the original path.

## Invariants encoded in active code

- No command accepts source/output path strings from JS.
- No legacy path-taking command is in `generate_handler!` or `AppManifest::commands`.
- Every grant is opaque, expiring, owner-window bound, kind/use bound, capacity bounded, and native-resource backed (not a lazy path).
- `OutputDirectory` is a distinct `VerifiedOutputDirectory` resource, authorizes only `CopyDestination`, and can only be consumed with the atomic one-shot acquire API; reusable read-like acquire rejects all output grant kinds.
- Destination handles are opened with `FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY` only on the selected leaf. The full handle chain is retained while `FILE_SHARE_DELETE` remains enabled; therefore every future writer must use handle-relative creation so a renamed folder cannot redirect the grant to a replacement path. Volume roots are rejected as output destinations.
- Grant ID is 32 lower hex; directory operation ID is 32 lower hex.
- Directory enumeration is local drive letter only, handle-relative, component-validated, reparse-rejecting, and identity/metadata verified.
- Full ancestor handle chains stay alive while selected files/directories are used.
- Directory listing reads only a sealed SQLite manifest with fixed application/schema identity and bounded page size.
- Unsafe FFI is scoped to the Windows path broker; unsafe code elsewhere in the security module is denied.
- Tauri capability and custom command allowlist are explicit and synchronized with exact registered handlers.
- No output mutation is active until an Output Broker exists.

## Threats not yet closed / evidence required

- Unsupported or changed Windows native API semantics; race tests and fail-closed confirmation required.
- Unexpected DACL or cache-root redirection; ACL validation absent.
- Abandoned manifest directories after hard process crash; recovery/scavenging absent.
- Disk exhaustion from extremely wide/deep selected trees; stress and graceful degradation policy absent.
- Source file content mutation by existing process handles; future operations must verify after read and compare hashes.
- Any output publication, collision behavior, atomicity or resume; the destination grant substrate exists, but no active output writer or publish operation exists. The Windows handle/share semantics still require runtime tests.
- Malicious/corrupt archives, image/media parsers, LocalSend network handling; no such components exist in this candidate.


## Stage 5 follow-up — recovery evidence handling

The pure recovery planner now treats a missing staging file in `TempCreated`/`Writing` as ambiguous loss and quarantines it. It no longer conflates a previously created object with an operation that never created output. `RecoveryRequired` zero-byte records with a persisted temp identity are also quarantined if both names are absent. Tests are authored in Rust but NOT RUN; no Windows executor exists yet. The staging basename is already part of the immutable-plan trigger, and a new SQLite regression explicitly verifies this invariant.


## Stage 5 follow-up — full SQLite index/constraint integrity

The operation journal now calls `PRAGMA integrity_check(1)` rather than `quick_check(1)` when opening. The full check includes index/table consistency and UNIQUE/CHECK/NOT NULL constraints; a separate `foreign_key_check` is still required because SQLite documents that integrity checks do not validate foreign keys. This improves corruption detection for the unique active-destination index, with a performance tradeoff: SQLite documents O(N log N) for `integrity_check` versus O(N) for `quick_check`. A journal size/retention cap and startup profiling remain mandatory before production. See the [SQLite PRAGMA documentation](https://sqlite.org/pragma.html).
