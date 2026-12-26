# FileForge Desktop — triage of findings F-01…F-87

**Basis:** the supplied `FileForge_Desktop_COMPLETE_AUDITED_CANDIDATE.zip` and matching source handoff. This file distinguishes source-level corrections from Windows/runtime proof. A source edit is not labelled runtime-verified.

## Corrected in the current candidate source

| Finding | Disposition | Change |
|---|---|---|
| F-04 | Corrected | Central NTSTATUS → `io::ErrorKind` mapping; opening a directory where a file was requested returns `InvalidInput`. |
| F-08 | Corrected | `list_input_directory` is now async and moves SQLite page work to `spawn_blocking`; it no longer runs the manifest query on the command executor thread. Runtime responsiveness still needs measurement. |
| F-07 | Corrected in design | Transient scan manifest uses WAL/NORMAL during discovery; before sealing it checkpoints, switches to DELETE/FULL, runs `quick_check`, then seals. Performance still needs Windows stress measurement. |
| F-09 | Partially corrected; remains OPEN | The earlier review correctly identified the absence of user-add ordering. The current delta now assigns a persisted BigInt decimal sequence at each web-profile add event for images, archive files, explicit folders and merge inputs; whole batches reserve before asynchronous work, and Web Locks serialize persistent cursor mutations; persistent operations fail closed when Web Locks are unavailable, and synchronous persistent mutation is rejected. The web archive profile also supports one directory-tree selection per picker action with validated nested paths, unsafe sanitized-folder collision rejection and shared folder/file sequencing. Native multi-root selection and durable selected-item restoration remain absent, so Requirement 6 remains PARTIAL. |
| F-14 | Partially corrected | Picker results are discarded if the window closes; grant issuance is serialized against window destruction. The OS-native dialog itself is still not interruptible while open. |
| F-13 | Corrected in source | SHA-256 now uses an operation ID and cancellation token checked between read chunks; a cancelled digest is discarded. Cancellation cannot interrupt a currently blocked OS read. |
| F-12 | Corrected in source | Directory handles now permit read/write/delete sharing; file handles remain read-only shared to protect hash consistency. Runtime sharing behavior must be tested. |
| F-25 | Corrected | Desktop HTML policy uses exact-once replacements and postconditions; a no-op or duplicate match fails the build. |
| F-26 | Corrected | Desktop Vite dev server binds `127.0.0.1:5173` with `strictPort`. |
| F-27 | Corrected | Desktop config resolves object or function/async-function base Vite configs before `mergeConfig`. Type-check/build remains NOT RUN. |
| F-28 | Corrected | Manifest generator excludes `.git`, dependency, build, coverage and target directories. |
| F-29 | Corrected | Source bundle generator uses a fence longer than any backtick run in the source and includes extensionless text files and manifests. |
| F-37 | Corrected in source | Removed the raw pointer retained across `Vec::fill`; directory records now pass through a bounds-checked safe slice parser. Added malformed-record tests. Rust/Miri/fuzz are NOT RUN. |
| F-39 | Partially corrected | Directory discovery no longer opens each leaf file, so a sharing-locked file cannot abort the scan. The later output-operation policy to skip/report a file that cannot be opened is still pending with Output Broker. |
| F-38 | Corrected | Manifest enforces `parent_seq < seq`, non-empty non-root components and unique sibling names; recursive ancestry has a 4096-depth fail-closed bound. |
| F-40 | Corrected | Removed `VerifiedFile::into_file`; pinned ancestor handles cannot be discarded through that method. |
| F-41 | Corrected | Scan progress uses `AppHandle::emit_to` for the owner window. |
| F-43 / F-80 | Corrected in source | Enumeration accepts both documented end-of-enumeration error codes and no longer labels `ERROR_INVALID_PARAMETER` as filesystem non-support. Windows matrix still NOT RUN. |
| F-45 | Corrected in source | Cache bootstrap opens ancestors with traversal/read rights and escalates `FILE_ADD_SUBDIRECTORY` only on the immediate parent when a child must be created; parent identity is rechecked. Ordinary-user ACL runtime test still required. |
| F-41 / F-42 security regression coverage | Expanded in source | Added Windows tests for junction roots/ancestors, alternate data streams, parent traversal and UNC namespace rejection; these are not counted as passed until the Windows test suite executes. |
| F-46 / F-69 | Corrected | Removed sort-key heap sorting; staging rows are read in reverse rowid order to preserve discovery order without a sort temp table. The remaining bounded-depth CTE temp work uses in-memory temp storage. Stress test still NOT RUN. |
| F-47 / F-70 | Partially corrected | Added a free-space reserve, periodic manifest-space estimate checks, and `PRAGMA quick_check(1)` before sealing. Estimate is intentionally conservative/heuristic; disk-full tests still required. |
| F-51 | Corrected | Staging children are transferred with one ordered `INSERT…SELECT` plus a single staging delete inside one transaction; the per-row query/insert/allocation loop is gone. Runtime performance still needs measurement. |
| F-49 | Partially corrected | Directory discovery now keeps a DFS stack of pinned parent handles and opens each directory relative to its current parent, eliminating root-to-leaf reopen for every directory. `open_file_entry` still reconstructs a chain per file until a future bulk operation planner reuses it. |
| F-48 | Corrected | Grant expiry is now an absolute Unix-millisecond decimal string (`expiresAtEpochMs`), not a TTL value that becomes stale. |
| F-52 | Corrected | Desktop Vite writes `dist-desktop`; Tauri `frontendDist` points there, separate from web `dist`. |
| F-53 | Partially corrected | Added release hardening profile and Rust/Clippy lint policy. Actual Clippy gate is NOT RUN. |
| F-54 | Corrected | Added MIT `LICENSE`, root `.gitignore`, `.editorconfig`. |
| F-56 | Corrected in config | Removed `data:` from Tauri CSP; `blob:` remains for generated local media/worker content. |
| F-57 | Corrected | Active DTOs and TypeScript adapter represent `u64`/SQLite `i64` values as decimal strings; IPC reference contract updated. |
| F-59 | Corrected | Rewrote Phase 01 scope as historical/superseded; no longer claims alphabetical order or disabled legacy operations are implemented. |
| F-63 / F-82 | Corrected in source | Removed `unwrap_or([0; 8])` and the non-test `expect` from directory-chain leaf access; errors are propagated. |
| F-64 / F-83 | Partially corrected | Added crate-private `GrantResource` kind/type binding and `#[must_use]` to `GatePermit`. It is not a full external sealed-trait design because the grant API is crate-internal. |
| F-65 | Partially resolved at source level; original scope/runtime remain unverified | The active hash path compares identity, size, last-write time, change time, attributes and exact processed byte count on the same verified handle. Operation-ID cancellation is also present in `picker.rs` and registered in Tauri/TypeScript (also described by F-13), contradicting the old sentence that cancellation is absent. Because the original full F-65 wording is not in this handoff and Windows runtime tests were not run, do not mark F-65 fully closed. |
| F-66 | Corrected | Windows validation now builds `desktop:vite-build` before Cargo context generation/check. |
| F-19 / F-84 | Corrected | App exit cancels active operations and calls `revoke_all`; Tauri's `App::run` exits the process after the `Exit` event, so the OS tears down the reaper thread. |
| F-67 | Corrected | Expired/revoked grant resources are removed under the registry lock but dropped after unlocking. |
| F-71 | Corrected | Non-root manifest entries require non-empty UTF-16 components. |
| F-72 | Corrected | Imports used only by Windows scan code are cfg-gated; `AtomicBool` remains available to the non-Windows fail-closed stub. |
| F-74 | Corrected | TypeScript progress subscription requires an operation ID and filters unrelated events. |
| F-87 | Corrected in delivery | Superseded Stage 01/02 source snapshots, stale full-source bundle and baseline snapshot were removed from the delivery. Historical design records remain. |

## Confirmed but still open

| Finding(s) | Why it remains open |
|---|---|
| F-05, F-30 | `Cargo.lock` must be generated/resolved on the pinned Windows toolchain. This environment has no `cargo`/`rustc`; the verifier now reports this as **NOT RUN**, not PASS. |
| F-10 | Multiple-file picker/session manifest is not implemented. Current file picker is single-file; directory selection is separate. The 128 grant/session cap is a control-plane bound, not a byte/file-size quota. |


| F-16, F-73 | Manifest metadata is stored in the private app-cache scratch directory without application-level encryption; crash leftovers do not yet have a verified startup scavenger. Normal-path TempDir cleanup errors are logged. |
| F-17 / F-78 | A dedicated WebView navigation guard has not been added or runtime-proven. |
| F-20, F-62 | Display names are sanitized/truncated, but collision disambiguators/full raw UTF-16 names are not yet represented in the DTO. |
| F-21 | Source-level concurrency mitigation added; Windows execution remains open | `VerifiedFile::read_at` serializes `FileExt::seek_read` through an internal mutex because `seek_read` updates the shared handle cursor. The raw `File` accessor is not exposed; SHA-256 and directory-broker tests use the narrowed API. A 12-worker Windows regression test checks repeated explicit-offset reads under concurrency. It is authored but not compiled or executed here. |
| F-22, F-23, F-24 | These concern legacy ZIP/copy output paths. Those paths are disabled; re-audit them only when replacing them with Output Broker writers. |
| F-32, F-55 | SBOM and npm audit remain unexecuted here. The Windows lane now installs pinned `cargo-audit`/`cargo-deny`, runs the RustSec and dependency-source checks against the generated lockfile, and uses the new root `deny.toml`; no successful CI scan is claimed until that workflow runs. The cargo-deny license check is intentionally excluded until a reviewed allow-list exists. |
| F-33 | Windows validation intentionally refreshes lockfiles/manifests as explicit build steps. Confirm the full upstream scripts leave a clean, committed tree. |
| F-34 / F-81 | No matching stale test name exists in the active source tree; historical reference code was removed. |
| F-35 | Remaining historical ADR/STATUS records need a complete documentation pass; they are not build inputs. |
| F-36, F-44, F-11 | Filesystem/API behavior (attribute-tag queries, SUBST roots, FAT32/exFAT/ReFS/removable media/MTP) is runtime-dependent and must be measured, not inferred. |
| F-39 | A locked leaf no longer aborts discovery because leaf files are not opened during the scan. Locked/unreadable directory nodes can still abort; operation-time skip/report requires an explicit result state in the future output engine. |
| F-42 | Portable-name classification (reserved DOS names, trailing dot/space and case-fold collisions) is not yet a complete output policy. No output writer is enabled. |
| F-50 | Multiple metadata information-class queries remain necessary for the current identity/time snapshot; measure them on wide/deep trees. |
| F-58 | Two README files serve different purposes but should be reconciled in a later documentation cleanup. |
| F-60 | Static checks are source/config checks, not semantic Rust compilation. The verifier now reports NOT RUN separately, but static check counts must never be treated as runtime proof. |
| F-61 | No cargo-fuzz, proptest or Miri run. The parser tests are present but NOT RUN. |
| F-66 | Script order was corrected; full PowerShell script itself is NOT RUN here. |
| F-86 | `staticlib` was not removed: whether it is redundant must be confirmed against the actual Tauri desktop/mobile target matrix before changing crate types. |
| F-18 / F-85 | Constant-time token lookup is not justified for 122-bit random grant IDs; a hash-map lookup is not treated as a security blocker. |

## Incorrect, overstated or context-dependent findings

- **F-01 and F-02:** withdrawn by the auditor. Do not reintroduce them.
- **F-03:** not a demonstrated Clippy error; only compiler/lint output can settle it.
- **F-06:** the missing ZIP/copy dependencies are intentional while all output mutations are disabled. They become a blocker only when Output Broker and the corresponding engines are ready to be added together.
- **F-30:** absence of Cargo.lock is not itself proof of a verifier defect in this preparation environment. It is a release blocker; the verifier now labels lock generation/`cargo metadata --locked` as NOT RUN.
- **F-31/F-68/F-87:** the old reference bundle was stale and was removed from the delivery. The active integrated `PROJECT/` tree is the source of truth.
- **F-46:** a sort-key index is no longer needed after removing lexical sorting; rowid reverse traversal preserves discovery order. Benchmark the resulting scan before making stronger performance claims.
- **F-57:** the active DTO already used strings for lossless counters; the finding was a stale IPC contract. The contract is now corrected.
- **F-86:** not accepted without evidence from the intended platform matrix.

## Delivery boundary

The active candidate still has no Output Broker, durable output journal, copy/merge/archive engines, media/text pipeline, LAN, Resume, Android SAF bridge or complete UI integration. The 38-feature product matrix is not complete. Windows build, tests, ACL, reparse races, supported-FS matrix, disk-full and crash recovery remain release gates.

## ID coverage and source-report limitation

This triage contains 82 distinct IDs out of the stated F-01…F-87 range. The supplied package does **not** contain the original full finding-by-finding report. `PROJECT/docs/PHASE_01_DEEP_AUDIT.md` is a narrative Phase 01 audit of ten defect groups, not the missing F-01…F-87 source report. The following five IDs have no independent finding wording or disposition in the supplied material: F-15, F-75, F-76, F-77 and F-79. F-76 does not occur anywhere in the supplied text files. Do not infer or invent their meaning/status. The current matrix is a best-effort triage of only the descriptions and grouped aliases actually present here.

User clarification (2026-12-23): F-09 is not complete until a persistent global user-add sequence is allocated for every added item, including multiple files and folders, and preserved through downstream processing. The current delta implements the browser-profile sequence path and preserves it through image, archive and merge preparation; browser archive directory-tree selection is now implemented for one root per picker action; native multi-root selection, durable selected-item restoration and target-runtime verification remain open.
