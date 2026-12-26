# Implementation changelog — 2026-12-23

## Recovery and integration

- Restored the original FileForge 5.5.2 web frontend from the user's complete source snapshot; preserved upstream layout and test locations.
- Integrated the Desktop Tauri backend candidate at repository root without enabling quarantined path-based handlers.
- Preserved the original 81-file upstream snapshot and original 80-entry SHA-256 manifest for provenance.
- Retained the original desktop handoff ZIP and previous review material under `docs/provenance/` and `docs/desktop/AUDIT/original-review/`.

## User-order sequencing (F-09 partial)

- Added a monotonic `BigInt` sequence allocator with canonical decimal-string serialization and signed SQLite i64 ceiling.
- Shared the sequencer across image items, archive files, explicit archive folders and merge files.
- Archive output validates unique sequences and emits file/folder events in add order rather than relying on JavaScript array arrival order or alphabetical sorting.
- Serialized asynchronous image/merge import preparation across tabs. Other add handlers reject while a prepare batch is pending so slower workers cannot invert accepted add order.
- Added sequence unit tests and an archive order test.
- Added empty-folder-only ZIP creation. Native multi-root sequencing and persisted selection sessions remain open; F-09 remains PARTIAL.

## ZIP security and inspection

- Preserved strict central-directory validation, path traversal checks, special-file rejection, bounded decompression and CRC verification.
- Added explicit legacy filename decoding: CP437 by default (ZIP legacy convention) and user-selected CP866 for DOS/Russian archives. UTF-8-flagged invalid sequences remain rejected.
- Added a read-only ZIP browser with name search, single-entry bounded extraction for Web profile, and full-archive CRC test in a dedicated Worker.
- Tauri extraction remains disabled; read-only catalogue and integrity verification are available in the source UI.
- Added tests for CP437, CP866 and whole-archive integrity.

## Text merge

- Added explicit `utf-8`, `windows-1251`, `koi8-r` and `ibm866` decoding.
- Added `preserve`, `lf` and `crlf` newline behavior.
- No charset guessing is used; decoders run in fatal mode and invalid source bytes are rejected.

## Desktop UI

- Added one-file SHA-256 UI over opaque native grant IDs, with one-shot grant cleanup and cancellation.
- Added a paginated, read-only directory inspector over the native SQLite manifest, with strict IPC page validation, owner-targeted progress filtering and best-effort grant revocation on teardown.
- Added three actual theme choices (Orbital/Warm Sand/Obsidian), theme token sets and the supplied logo asset in the existing UI shell.
- Added a Desktop output gate: text/image/ZIP creation/merge and browser-download fallback are disabled in Tauri until Output Broker exists.
- Desktop status text now accurately describes the stage as read-only rather than implying browser download functionality.

## Still deliberately not implemented

No Output Broker, atomic publication, write journal/recovery, copy/move, resume, LocalSend, AES-256, multi-volume, 7z/TAR, archive editing/merge, SFX, EXIF preservation, lossless transforms, audio/video remux, output folder opener or Windows virtual-file COM data object was activated in this revision. The destination-folder picker/grant was added separately below; it does not perform output mutations.

## 2026-12-23 — destination-directory grant substrate

Added the native destination-folder picker and typed one-shot `OutputDirectory` grant. The frontend receives only an opaque grant descriptor. Windows destination handles have child-create rights on the selected leaf and retain the selected directory/ancestor handles while allowing normal rename sharing; volume roots and unsupported local path types fail closed. Tauri permission/AppManifest/capability allowlists are synchronized. Grant-registry and Windows integration tests were added. No write/publish command was added; all output remains gated. Rust/Windows runtime validation is still required.


## F-09 add-event order hardening (2026-12-23)

- UI handlers now reserve the full selected input batch before asynchronous image decoding, ZIP inspection, text decoding or archive validation begins.
- Persistent cursor updates are serialized using Web Locks across same-origin contexts when available; if persistent shared storage exists but Web Locks is unavailable, the async allocator fails closed instead of risking duplicate values.
- Web ZIP output orders file and explicit-folder events by the same sequence. Merge ZIP entries inherit the selected ZIP root sequence and use a stable archive sub-index.
- F-09 remains PARTIAL: native multi-root input grants, durable selected-item restoration, and actual Browser/Tauri runtime verification remain open.

## Persistent sequence mutation guard and bounded batch hardening (2026-12-23)

- Restricted synchronous `next()` and `observe()` to non-persistent in-memory use; persistent mutations must go through the Web Locks-protected async reservation/observation APIs.
- Persistent storage without Web Locks now fails closed for every mutation rather than allowing a racy single-context fallback.
- Bounded each root selection batch to 150 items before storage mutation, matching the largest current workflow batch limit; result arrays are allocated before the durable cursor is advanced.
- Expanded independent smoke tests for guarded synchronous APIs, persistent historical-value observation, batch-bound rejection and cursor non-mutation on rejected batches.


## Consolidated Stage 1 deepening — directory safety and Desktop output gate (2026-12-23)

- Added browser archive directory-tree selection with validated nested relative paths; folder/file events reserve one contiguous add-order sequence range. Empty directory entries remain a separate manual action because the web picker does not expose them.
- Added collision detection for distinct source folder names that would normalize to the same sanitized archive path (for example punctuation variants), preventing silent directory merging.
- Expanded directory selection tests for exact batch limits, traversal, absolute paths, basename mismatch, depth limits, folder-count limits and sanitized-folder collisions.
- Corrected a Desktop read-only gate regression: component rerenders could re-enable output controls after the startup gate ran. Archive, image, merge and text renderers now reapply the Desktop gate; output/extraction functions fail fast before expensive processing, while the shared `downloadBlob()` function rejects Tauri Desktop downloads as a final boundary.
- Corrected the project status/verification record to match current outputs: 287 integrated static PASS, 70 feature PASS, 28 project-record PASS, 61 TypeScript syntax files, 6 Python AST files and 192 manifest entries. The two integrated NOT RUN checks and all unavailable toolchain/runtime gates remain explicit.
- These source/static improvements do not close F-09 or any Windows Desktop release gate. Native multi-root selection, durable selected-item restoration, pinned toolchain build, Windows runtime and Output Broker remain open.


## Windows acceptance gate repair and automation (2026-12-23)

- Fixed `WINDOWS_VALIDATION.ps1` to pass an explicit output path to `scripts/generate-sbom.mjs`; SBOM generation previously failed because the required path argument was omitted.
- Enforced exact Node/npm pins and explicit checks for `cl.exe`, `link.exe` and `rc.exe`. Added locked Cargo metadata validation and made `cargo fmt --check` non-mutating.
- Existing `package-lock.json` is now consumed through `npm ci` rather than refreshed; it is generated with `npm install` only when absent. Existing `Cargo.lock` is used as-is and validated with `--locked`.
- Added `.github/workflows/windows-desktop.yml` using a Windows 2025 runner, a pinned x64 MSVC/Windows SDK developer-environment action, and the pinned Rust MSVC toolchain. It runs the complete gate script and uploads lockfiles, manifest, SBOM and installer output.
- Hardened the SBOM generator to refuse destinations inside the source tree; added a Node regression test and wired it into both Linux CI workflows and the Windows verification path.
- Added project-record regression checks covering the validation script, workflow and SBOM path-safety boundary. The workflow has not run; no Windows build/runtime PASS is claimed.
