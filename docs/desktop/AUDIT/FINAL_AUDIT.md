# FileForge 5.5.2 — integrated source review

**Review date:** 2026-12-23  
**Scope:** recovered original web source (81-file snapshot), integrated Tauri v2/Rust Desktop input/security candidate, newly connected read-only Desktop UI, ordering and ZIP/text handling changes, all documentation and visual assets in this package.  
**Release state:** NOT A PRODUCTION RELEASE. The Desktop candidate is a read-only stage. All Desktop output-producing actions remain gated until Output Broker and target-Windows validation are complete.


## Stage 5 current checkpoint overlay (2026-12-23)

The consolidated final complex stage is now in progress. The operation-journal source enforces paired durable offset/prefix-digest advancement, compares live application-owned `sqlite_master` definitions against the embedded schema, and uses full `PRAGMA integrity_check(1)` plus a separate `foreign_key_check`. The independent Python SQLite suite reports **23 PASS / 0 FAIL** and is wired into `npm run verify` and CI. The current integrated audit is **412 PASS / 0 FAIL / 2 NOT RUN** after manifest regeneration. See `VERIFICATION_EVIDENCE.md`, `PROJECT_STATUS.md` and `docs/desktop/architecture/FINAL_COMPLEX_STAGE_HANDOFF.md` for current results.

`npm run verify` ran through processing, ZIP, the 23 journal tests, positive/negative contrast checks and the 286-file manifest check, then stopped at Biome format check because Biome is absent (`exit 127`). This does **not** close the Output Broker or enable any write path. The journal's path-based create/open methods are scaffolding; parent/sidecar secure open, Windows handle-relative writer, durable filesystem recovery executor, Cargo compilation and NTFS/ReFS runtime qualification remain outstanding. Historical evidence below is retained as historical, not current status.

## 1. What was restored and integrated

The complete original upstream web source was restored from the user's source snapshot, not rewritten. Its original 80-entry SHA-256 manifest verified. The integrated source tree contains every original manifest path; 58 remain byte-identical and 22 are intentionally changed for Desktop integration, security gating, the three themes, add-order sequencing, encoding and ZIP functionality. The exact upstream snapshot and original manifest are preserved in `docs/upstream/`.

The Tauri candidate is integrated into the root repository at `src-tauri/`, with the opaque-grant adapter at `src/platform/native.ts` and isolated Desktop Vite config at `vite.desktop.config.ts`. No legacy path-taking copy/archive command was registered.

## 2. Current user-visible code paths

- Web profile retains existing image conversion, text export, ZIP creation and merge tools.
- Add-order sequence is allocated from one `BigInt`-backed decimal-string sequencer for accepted image, archive-file, explicit-folder and merge elements. Batch ranges are persisted before asynchronous preparation; Web Locks serialize persistent mutations, while missing locks/storage integrity failures fail closed. Archive creation verifies uniqueness and emits file/folder events in sequence order. Asynchronous import preparation is serialized across add tabs so completion order cannot invert accepted add order.
- Web ZIP support has bounded central-directory inspection, path/special-entry rejection, CP437 legacy default, explicit CP866 selection, bounded single-entry extraction, and all-entry CRC verification in a worker. Archive creation can ingest one selected directory tree per picker action, preserves nested folders and first-encounter order, and rejects unsafe relative paths and distinct source folders that collapse to the same sanitized path.
- Text merge exposes explicit UTF-8, Windows-1251, KOI8-R and IBM866 decoding with preserve/LF/CRLF newline options; no heuristic encoding guessing is used.
- Three theme choices (Orbital, Warm Sand, Obsidian) are wired to CSS variables and preference state. The candidate icon is used as the UI brand image.
- Original four WebP references are preserved unmodified under `public/visual-references/`.
- Desktop UI now provides a one-file SHA-256 action using an opaque native grant, and a read-only paginated directory inspector using the native directory broker. ZIP catalogue/search/all-entry CRC test can run in the WebView source; filesystem extraction remains disabled.
- In Tauri mode, image/text/archive/merge outputs and browser-download fallback are explicitly disabled. The read-only gate is reapplied by each output-capable component on every render; export, creation and extraction entrypoints fail fast before processing, and the shared download boundary refuses Tauri Desktop downloads. No arbitrary path is sent over IPC.

## 3. Corrected status interpretation

F-09 is **PARTIAL / OPEN**, not closed. A stable sequence exists for accepted Web UI items and explicit archive folders, including multiple files in one add batch. The next-sequence cursor is persisted in Browser/Tauri WebView storage. UI add handlers reserve an entire input batch at the original add event before asynchronous preparation. The Web Locks exclusive lock serializes shared-storage range allocation across same-origin contexts when available; if persistent storage exists but Web Locks is absent, async allocation fails closed. The browser archive profile now supports one directory tree per picker action and preserves validated nested paths; unsafe post-sanitization folder-name collisions are rejected, and empty directory entries are manual-only. Native multi-root selection and durable selected-item restoration remain unimplemented. It is still not a native multi-root selection session, selected items are not restored across app restarts, and this does not replace the per-directory discovery sequence.

Windows security code is **SOURCE-REVIEWED / RUNTIME-UNVERIFIED**. F-21 `VerifiedFile::read_at` now serializes `seek_read` with an internal mutex, keeps the raw file accessor private, and has a 12-worker concurrent-read regression test in source. Static source checks do not prove compilation or execution, nor NTFS/ReFS/exFAT/FAT32 behavior, ACLs, reparse-point handling, sharing violations, standard-user cache creation, large files, cancellation races or cleanup.

The icon and three themes are **WIRED IN SOURCE / VISUAL RUNTIME UNVERIFIED**. No real WebView/browser screenshot or accessibility E2E run occurred in this environment.

## 4. Verification evidence

Latest reproduced results for this checkpoint are recorded in `VERIFICATION_EVIDENCE.md`; this section has been refreshed to match that evidence:

- Integrated static candidate audit: **296 PASS / 0 FAIL / 2 NOT RUN**.
- Feature/source audit: **70 PASS / 0 FAIL**.
- Project records audit: **46 PASS / 0 FAIL**; all 38 requirement rows, 87 findings, evidence paths, source-image integrity, toolchain pins, Windows workflow and F-21 serialized-read guard are checked.
- Pure-module runtime smoke: **PASS**, including persistent selection sequence, simulated concurrent Web Locks reservations, fail-closed storage cases, nested directory path validation, codecs, CRC and ZIP parser integrity.
- SQLite schema exercise: **PASS** using Python SQLite 3.46.1; this is not a rusqlite or Windows filesystem test.
- TypeScript syntax parse: **61 files / 0 parse diagnostics**; Python AST parse: **6 files / 0 diagnostics**. These are syntax checks, not a full project typecheck.
- Managed source manifest: **195 files / PASS**. Archive package validation is performed separately at ZIP creation.

Two integrated checks remain NOT RUN: post-build CSP verification because `dist-desktop/` is absent, and Cargo metadata/lockfile validation because Rust/Cargo and `Cargo.lock` are absent. `npm run typecheck` cannot resolve missing `node`, `vite/client` and `vitest/globals` type packages; `npm test -- --run` cannot find Vitest. The project pins Node 24.22.3/npm 11.19.1, while only Node 22.16.0/npm 10.9.2 are present.

A supplemental archive-engine compatibility harness used JSZip 3.10.1 from the environment to exercise nested directory entries, order, payload, CRC readback, long safe paths and traversal rejection. The project pins JSZip 3.10.2, so this is not a pinned-dependency/Vitest execution.

Not executed: pinned npm install/ci, full typecheck, Biome, Vitest suite, Playwright E2E, Vite Web/Desktop build, built CSP check, Cargo lock generation, `cargo check/test/clippy`, Miri/fuzz/audit, Tauri package, Windows runtime tests, Android build/SAF or LocalSend integration. Static/source PASS results do not prove build or platform runtime.

## 5. Findings source integrity

The package contains the 87-row findings matrix derived from the supplied triage and the earlier review. It is not the original full F-01…F-87 report. Five findings remain unknown because their original standalone text was not supplied: F-15, F-75, F-76, F-77 and F-79. Their content is not inferred. The original source matrix and derived current-delta matrix are both retained.

## 6. Requirements state

See `REQUIREMENTS_38_CURRENT.md` and `.csv`. Current integrated source assessment: 21 PARTIAL, 16 NOT IMPLEMENTED, 1 NOT VERIFIED. No requirement is marked fully VERIFIED for Desktop release. A Web-profile implementation does not automatically close a Desktop requirement while native output is gated and runtime proof is missing.

## 7. Release blockers

1. Implement and independently review Output Broker: consume the existing typed destination grants, handle-relative destination verification and creation, private staging, write-through/flush policy, atomic publication, collision behavior, cancellation, durable journal and recovery.
2. Restore/verify the exact upstream lockfile or generate it with Node 24.22.3/npm 11.19.1 and approved registry state; run the full web test/build gates.
3. Generate Cargo.lock and run Rust formatting/check/test/Clippy on the pinned Windows MSVC toolchain.
4. Execute the complete Windows security/filesystem/runtime matrix before enabling any output mutation.
5. Implement or formally defer the unimplemented 38-requirement features (LocalSend, encryption, multi-volume, 7z/TAR, archive editing/merge, EXIF/lossless media, remux, SFX, Resume, Virtual Files, etc.).

**Conclusion:** the original frontend has been restored; meaningful UI/security integration and several feature-level improvements are present in source. The project is materially more complete than the original backend-only candidate, but it is not 38/38 fixed, not built, and not verified on Windows. Do not remove the output gate.
