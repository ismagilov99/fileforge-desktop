# FileForge Stage 5/5 — local evidence checkpoint

**Checkpoint date:** 2026-12-23  
**Scope:** hardening the existing durable operation-journal foundation.  
**Status:** partial implementation evidence; NOT production acceptance.

## Changes implemented

### 1. Recovery of missing zero-byte outputs

`src-tauri/src/security/output_broker/recovery.rs` now distinguishes a genuinely never-created zero-byte operation from a zero-byte artifact that had already been verified or published.

- If both staging and final names are absent and `bytes_written == 0`, any previously persisted proof (`output_sha256`, `temp_identity` or `final_identity`) causes `RecoveryAction::Quarantine`.
- `FinalizeWithoutOutput` is reserved for an operation with no persisted proof that an output artifact existed.
- Rust unit tests added:
  - `missing_verified_zero_byte_output_is_quarantined_not_finalized_as_empty` (isolates the full-hash proof)
  - `missing_zero_byte_output_with_persisted_final_identity_is_quarantined` (isolates the final-identity proof)
  - `recovery_required_missing_zero_byte_staging_is_quarantined_if_identity_was_recorded` (isolates the staging-identity proof)
  - `missing_uncreated_zero_byte_operation_can_be_finalized_without_output` (negative control: no persisted proof)

**Execution status:** tests authored, NOT RUN; Rust/Cargo is not installed in this environment.

### 2. Publication requires staging cleanup completion

`src-tauri/src/security/output_broker/journal_schema.sql` now rejects a transition to `published` unless `staging_cleanup_state='complete'` is part of the same state mutation. The existing Rust `record_published` and `record_recovered_published` methods set the final identity and cleanup state together.

Regression: `test_published_state_requires_staging_cleanup_to_be_complete` creates a valid operation through `publishing`, attempts to transition to `published` while cleanup remains `pending`, and confirms SQLite rejects it without appending a `published` event.

**Execution status:** Python SQLite test PASS.

### 3. Foreign-key integrity on journal open

`journal.rs::verify_connection` now runs `PRAGMA foreign_key_check` after `PRAGMA integrity_check(1)`. This is necessary because foreign-key enforcement is configured per connection: enabling it now does not retroactively find violations inserted by a prior connection with enforcement disabled. SQLite documents `foreign_key_check` as the dedicated check for foreign-key violations; `integrity_check` does not cover them. The independent Python test uses `quick_check(1)` to demonstrate the same distinction; the Rust code uses the stronger full `integrity_check(1)` before the FK-specific check.

Regression: `test_foreign_key_check_detects_orphans_that_quick_check_misses` deliberately disables foreign-key enforcement, inserts an orphan `operation_events` row, re-enables it, confirms `quick_check(1)` still returns `ok`, and confirms `foreign_key_check` reports the orphan.

**Execution status:** Python SQLite test PASS. Rust wrapper integration remains NOT COMPILED / NOT RUN.

## Executed local tests

Command:

```bash
python scripts/test_operation_journal.py
```

Result:

```text
Ran 23 tests
OK
```

The 23 tests use temporary file-backed SQLite databases. They exercise actual SQL schema objects, constraints, triggers, transaction rollback, process termination before/after commit, foreign-key detection, cleanup semantics and journal state transitions.

## What this evidence does not prove

- It does not compile or execute `journal.rs` against the pinned `rusqlite`/bundled SQLite build.
- It does not run the authored `recovery.rs` Rust unit tests (including the independently isolated staging-identity, full-hash and final-identity cases).
- It does not prove Windows ACL/owner security or a safe path/handle-relative database open.
- It does not provide a Windows filesystem executor, safe staging creation, handle-relative no-replace rename or delete-through-handle cleanup.
- It does not test crash/power loss, NTFS/ReFS, disk-full, antivirus/indexer contention, sharing violations, concurrent processes or permission revocation on Windows.
- It does not enable Tauri output IPC or any Desktop write feature.

## Additional attempted verification and syntax checks

- `npm run verify` re-ran processing core, ZIP, the full 23-test operation-journal suite, both theme-contrast gates and the 286-file manifest check successfully, then stopped at `npm run check` → `format:check` because Biome is missing (`exit 127`). Later lint/typecheck/Vitest/build/E2E stages were therefore not reached by that command.
- `npm run typecheck` was attempted separately and is blocked by missing `@types/node`, `vite/client` and `vitest/globals` type definitions.
- `cargo test --manifest-path src-tauri/Cargo.toml` was attempted separately and could not start because Cargo is not installed (`exit 127`).
- Parser-only checks: Python AST **7 files PASS**; TypeScript **63 files / 0 parse diagnostics**; JavaScript **9 files PASS**; JSON **6**, TOML **6** and YAML **5** files parsed successfully. These checks do not prove type correctness, Rust compilation or workflow execution.

## Latest integrated source audit

`python scripts/verify_integrated.py` reports **412 PASS / 0 FAIL / 2 NOT RUN** after manifest regeneration. `MANIFEST.sha256` contains **286 managed repository files** and passes `node scripts/generate-manifest.mjs --check`. The two NOT RUN items remain the built Desktop CSP gate and Cargo metadata/lockfile validation. This is a source audit, not a Rust or Windows runtime result.

## Remaining final-stage blockers

1. Install/use pinned Rust 1.92.0 and Windows x64 MSVC; run `cargo fmt --check`, `cargo check`, `cargo test`, Clippy and the Tauri build.
2. Implement and review secure journal directory creation, owner/DACL checks and handle-relative/custom-VFS SQLite opening, including rollback-journal handling.
3. Implement a Windows handle-relative Output Broker with no-follow semantics, file identity revalidation, same-volume exclusive staging, true no-replace publication and identity-checked cleanup.
4. Exercise recovery and publication across process-kill, power-loss, disk-full, rename/replacement races, sharing violations and NTFS/ReFS.
5. Define resource limits, retention/compaction, schema migration and typed error/diagnostic policy.
6. Only after the security and transaction gates pass, register native commands and integrate Copy/Move, archive, text and image writers.
7. Complete the cross-stage deferred formats and integrations in `FINAL_COMPLEX_STAGE_HANDOFF.md`, then re-evaluate all 38 requirements and findings.

**Release decision:** no production release and no Desktop output enablement based on this checkpoint.


## Latest consolidated journal hardening run — 2026-12-23

Command: `python -B scripts/test_operation_journal.py -v`

```text
Ran 23 tests
OK
```

This pass includes (a) a negative schema-object comparison test that constructs the expected `sqlite_master` definitions from the embedded SQL, weakens one existing trigger without changing the saved schema fingerprint, and proves the live definitions differ; (b) direct `staging_name_utf16` mutation rejection; and (c) `PRAGMA integrity_check(1)` returning `ok`. The equivalent comparison logic is also authored in the Rust `verify_schema_objects_match_compiled_schema()` path, with a Rust test that attempts to reopen a tampered journal. Rust test: **AUTHORED / NOT RUN**.

The recovery planner was also corrected so missing staging evidence after `TempCreated`/`Writing` is quarantined, and `RecoveryRequired` zero-byte operations are quarantined if a temp identity had already been recorded. The two Rust recovery tests are **AUTHORED / NOT RUN**. These changes do not create or enable an output writer.


## Final Stage 5 checkpoint — live schema and complete verification attempt

- `journal.rs::verify_schema_identity` now compares all app-owned `sqlite_master` table/index/trigger definitions against an in-memory schema instantiated from the binary's embedded SQL. This detects schema-object replacement even if `journal_metadata.schema_sha256` remains unchanged. The corresponding Rust tamper/reopen test is authored but NOT RUN. The independent Python suite tests the same detection concept.
- `verify_connection()` uses `PRAGMA integrity_check(1)` and then `PRAGMA foreign_key_check`. `integrity_check` is stronger than `quick_check` for UNIQUE/index-table consistency, but neither validates FK relationships. The full integrity scan must be performance-profiled once journal retention is bounded.
- `python -B scripts/test_operation_journal.py -v`: **23 tests PASS / 0 FAIL**.
- `npm run verify`: processing-core **22 assertions PASS**; ZIP **78 assertions + 1,024 mutations PASS**; operation journal **23 tests PASS**; contrast positive/negative gates PASS; manifest check **286 files PASS**; then blocked at `format:check` because `biome` was not found (`exit 127`). Later canonical lint/typecheck/Vitest/build/E2E/audit steps were not reached.
- `python -B scripts/verify_integrated.py`: **412 PASS / 0 FAIL / 2 NOT RUN**. Project records **67 PASS**; feature source audit **79 PASS**; SQLite schema and core smoke PASS.
- Latest parser-only checks: TypeScript 63 files, JavaScript 9 files, Python AST 7 files, JSON 6, TOML 6 and YAML 5 files PASS. No Rust compiler, Cargo, MSVC, PowerShell, Windows/WebView2 or Android SDK/device is available.
- The journal is still scaffolding and the recovery planner is still pure decision logic. No filesystem writer/recovery executor or Tauri write IPC is enabled; Desktop output remains read-only.


## Individually attempted commands in the final checkpoint

- `node scripts/test-sbom-path.mjs`: **PASS**.
- `npm run typecheck`: **BLOCKED / exit 2** because `@types/node`, `vite/client` and `vitest/globals` type libraries are absent.
- `npm test -- --run`: **BLOCKED / exit 127**, Vitest executable absent.
- `npm run build`: **BLOCKED / exit 2** at the initial full typecheck; Vite and CSP build were not reached.
- `npm run desktop:vite-build`: **BLOCKED / exit 127**, Vite executable absent.
- `cargo test --manifest-path src-tauri/Cargo.toml`: **BLOCKED / exit 127**, Cargo absent. `rustc`, `rustfmt`, PowerShell, MSVC `cl.exe`, Windows SDK resource compiler and Windows/WebView2 runtime are unavailable.
