# FileForge Desktop — current candidate audit

Audit date: 2026-12-22

## 1. Scope and evidence

The audited inputs were the user-supplied `FileForge_Desktop_COMPLETE_AUDITED_CANDIDATE.zip` and `FileForge_Desktop_COMPLETE_SOURCE(3).md`. The ZIP contained a native backend candidate plus historical Stage 01/02 reference packages, but **did not contain the full web frontend source or the root `package.json`/`vite.config.ts`**. The matching Markdown handoff was treated as a source bundle, not as proof that every listed operation compiles or runs.

This revision modifies the active tree under `PROJECT/`, removes superseded reference source snapshots from the delivery, and records the disposition of F-01…F-87 in `FINDINGS_TRIAGE.md`.

## 2. Current active native slice

The active Rust command surface registers only:

- `pick_input_file`
- `hash_granted_file`
- `cancel_native_hash`
- `revoke_file_grant`
- `pick_input_directory`
- `list_input_directory`
- `cancel_directory_scan`
- `revoke_input_directory`

Frontend IPC receives opaque, window-bound grant IDs and decimal string counters/cursors. It does not send source or destination paths. The old arbitrary-path copy/archive commands are outside the active module tree under `src-tauri/legacy_disabled/`.

The active Windows-oriented backend contains:

- a native file picker and a verified file grant;
- SHA-256 streaming from the granted handle, with operation-ID cancellation between read chunks, identity/size/time/attribute checks before and after the read and an exact byte-count check;
- a native directory picker, handle-relative child traversal, 128-bit file identity, reparse-point rejection, a disk-backed SQLite manifest, paginated listing, cancellation and revocation;
- a safe slice-based directory record parser with bounds checks and negative tests;
- a grant registry bound to resource type, grant kind, window and operation scope;
- owner-targeted directory progress events filtered by operation ID in TypeScript.

This is a backend foundation, not a finished desktop application. The native adapter is not wired to the full UI in the supplied package.

## 3. Source corrections made after the consolidated review

The most consequential corrections are:

1. **F-37 unsafe parser:** removed the pointer retained across `Vec::fill`. The OS buffer pointer is now acquired after mutation; raw OS bytes are converted once to a bounded slice, and directory records are parsed using safe indexing/conversions. Rust/Miri/fuzz are still not run.
2. **Manifest invariants:** parent sequence must be less than child sequence; non-root names cannot be empty; sibling component names are unique; recursive ancestry has a 4096-depth fail-closed bound.
3. **Ordering:** lexical UTF-16 sort keys were removed. The LIFO work stack preserves the order returned by native directory enumeration. This is not yet a user-ordered multi-selection system.
4. **Manifest performance/durability:** transient scan metadata uses WAL/NORMAL during discovery. Before a grant can be issued, the code checkpoints/truncates WAL, returns to DELETE/FULL, runs `quick_check(1)`, and seals. The scan uses in-memory SQLite temp storage for its bounded 4096-depth ancestry work, checks a 64 MiB free-space reserve and periodically estimates manifest growth. These choices need stress and disk-full tests.
5. **Hash integrity:** the same verified file handle is queried before and after reading; the digest is discarded if identity, size, timestamps, attributes or processed byte count differ.
6. **Grant cleanup:** expired/revoked resources are dropped after releasing the registry mutex. Grant resources are associated with a compile-time grant kind; gate permits are `must_use`.
7. **Cache directory creation:** traversal opens ancestors with minimum rights and obtains create-child rights only for the immediate parent when a new component is actually needed. The parent identity is rechecked.
8. **Locked leaf files:** directory discovery no longer opens every file leaf just to record it. It stores the enumerated identity snapshot; a file becomes usable only after `open_file_entry` reopens it relative to pinned parents and revalidates it. A sharing-locked file therefore no longer aborts discovery. Output-time skip/report behavior remains pending.
9. **DFS handle reuse:** directory scanning keeps a stack of pinned parent handles and opens each directory relative to the current parent, avoiding a full root-to-leaf reopen for every directory. `open_file_entry` still rebuilds a chain per file until a future bulk operation planner reuses it.
10. **Directory sharing:** directory handles allow concurrent write/delete sharing; file handles remain read-shared to protect the hash read from concurrent mutation. Runtime behavior must be confirmed on Windows.
11. **Progress/lifecycle isolation:** `emit_to` targets the owning window; TypeScript ignores progress events for other operation IDs. Grant issuance is serialized with window destruction, and app exit cancels scans and revokes all grants. OS dialogs themselves are still not interruptible while open.
12. **Desktop build config:** desktop Vite resolves object/function base configs, uses a strict loopback port, emits to `dist-desktop`, uses fail-closed exact replacements, permits HMR WebSocket only on loopback in dev, and excludes WebSocket sources in production. Tauri `frontendDist` points to `../dist-desktop`; `data:` was removed from CSP.
13. **Packaging/audit hygiene:** source bundle fencing and manifest exclusions were corrected; `LICENSE`, `.gitignore`, `.editorconfig`, release profile and lint policy were added; stale reference source snapshots were removed from the delivery.

The complete per-finding mapping and the unresolved items are in `FINDINGS_TRIAGE.md`.

## 4. Product requirement status

The 38-feature product scope is not complete. The current matrix remains mostly `NOT IMPLEMENTED`, `PARTIAL` or `BLOCKED / DISABLED`. In particular, no Output Broker exists, so all output mutations remain disabled. No copy, merge, ZIP creation, extraction, archive conversion, AES, multi-volume/SFX, text/media pipeline, EXIF/lossless transforms, remux, LAN/LocalSend, Resume, Android SAF, Windows virtual-file drag-out or complete UI/theme wiring is claimed.

Requirement 6 (user add/send order) remains `NOT IMPLEMENTED`: lexical sorting is removed and folder discovery preserves native enumeration order, but multi-selection and explicit user-sequence persistence are absent. Requirement 8 is `PARTIAL`: scan manifest space is checked, but output preflight and output writers do not exist.

## 5. Static checks executed

The active candidate verifier currently reports **182 PASS / 0 FAIL / 2 NOT RUN**. The NOT RUN items are:

- `dist-desktop` is absent, so post-build HTML CSP output verification is not run;
- `Cargo.lock` is absent, so `cargo generate-lockfile` and `cargo metadata --locked` must be run on the actual Windows toolchain.

The SQLite schema exercise using Python SQLite 3.46.1 accepted a valid row and rejected six invalid cases (negative size, odd UTF-16 byte length, invalid parent foreign key, empty non-root component, non-monotonic ancestry and duplicate sibling name). This is SQL schema-level validation, not a rusqlite 0.44 runtime test.

The TypeScript adapter passed strict `tsc` with temporary minimal declarations for Tauri APIs. This checks adapter syntax/types but not the actual installed Tauri package types or full frontend. JSON/TOML parsing reported zero errors. Aggregate static verification passed and verified that the manifest did not change during verification.

## 6. Not run — release blockers

The environment had no `cargo` or `rustc`, no Windows runtime, and no full upstream frontend. Therefore the following have **not** been run:

- `cargo fmt --check`, `cargo check --locked`, `cargo test --locked`, Clippy;
- Miri, cargo-fuzz or property-based parser tests;
- Tauri dev launch, Windows MSVC build, NSIS/MSI packaging or installer tests;
- Windows ACL and ordinary-user cache bootstrap tests;
- reparse-point, symlink/junction, parent rename, concurrent writer and TOCTOU tests;
- NTFS/ReFS/exFAT/FAT32/removable-volume support matrix;
- 100k+ entry stress, deep/wide tree, sharing violation, disk-full and crash cleanup tests;
- full web unit/E2E regression or UI wiring tests.

Available JS tools here were Node 22.16/npm 10.9; the supplied validation script expects Node 24/npm 11. No dependency install or Vite build was run.

## 7. Remaining high-priority work

1. Resolve and commit `Cargo.lock` on Windows with Rust 1.92.0/MSVC; run fmt/check/test/Clippy and fix every compile issue.
2. Test the FFI parser and handle walker on Windows; run privileged reparse tests and supported-filesystem matrix.
3. Implement output-time skip/report for a file that cannot be reopened; directory discovery now stores leaf metadata without opening every file, but directory-node access failures can still abort the scan. Never treat an unverified entry as a usable source grant.
4. Complete native picker lifecycle handling (dialogs remain uninterruptible) and verify closed-window races on Windows.
5. Add display-name disambiguators for collisions and a startup cleanup policy for crash-orphaned manifests; document that local cache metadata is not encrypted by this candidate.
6. Implement Output Broker: secure destination directory grants, handle-relative no-follow creation, exclusive temporary files, no-clobber publication, read-back/hash, flush semantics, identity-checked cleanup, durable operation journal and recovery. Do not reactivate legacy writers.
7. Implement multi-file selection and explicit user-sequence persistence.
8. Integrate the native adapter into the actual UI; only display features whose backend and tests exist.
9. Implement remaining engines and Android SAF as separate reviewed platform work.

## 8. Release decision

**Not production-ready.** The current candidate is a more coherent and hardened input-side backend source tree, but it has not passed a Rust build or Windows runtime tests and it does not implement most of the requested FileForge product. No zero-vulnerability or 100%-complete claim is made.
