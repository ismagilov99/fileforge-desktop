# Upstream web repository — recovery and integration state

Review date: 2026-12-23.

## Identity and provenance

- Public upstream reference: https://github.com/ismagilov99/fileforge
- Recovered project version: FileForge 5.5.2.
- The complete text-source snapshot was recovered from the user's FileForge Library artifact `FileForge_5_5_2_full_source_code.md`.
- The exact original snapshot is retained in `docs/upstream/ORIGINAL_WEB_SOURCE_SNAPSHOT_5_5_2.md`.
- Its original 80-entry SHA-256 manifest is retained as `docs/upstream/MANIFEST.original.sha256`.
- The recovered upstream tree contained 81 files including its manifest. All 80 manifest entries verified against the recovered tree.
- The restored root tree contains every file named by that manifest. At the point of comparison, 58 files were byte-identical and 22 were intentionally changed for this integration; no upstream manifest entry was missing.

This restoration uses the user's exact source snapshot and does not rewrite the frontend from scratch. The integrated app keeps the upstream layout and test locations (`src/`, `tests/`, `e2e/`, `docs/`). The 20 changes are documented in the current change log and manifest; historical original source remains in the immutable snapshot above.

## Lockfile and toolchain

The 81-file source snapshot does not contain `package-lock.json`. It is not safe to synthesize a lockfile from guessed registry state. The repository declares Node `24.22.3` and npm `11.19.1` (engine constraints: **Node >=24, npm >=11**); this environment had Node `22.16.0` and npm `10.9.2`. Dependency installation was attempted but did not complete because package acquisition was unavailable. The full upstream npm build and tests were **not executed in this session**. Consequently, `npm ci`, Vite production build, Vitest, Playwright, npm audit and SBOM are not claimed as executed.

The Desktop addon pins Rust `1.92.0`, Tauri `2.13.1`, and the Windows MSVC target. No `cargo`, `rustc`, PowerShell, MSVC or Windows runtime was available. `Cargo.lock` must be generated and reviewed on the pinned target toolchain; it is deliberately not fabricated.

## Upstream README claims vs this review

The upstream README describes its own unit/integration and Playwright coverage. Those counts are upstream statements, not test results from this environment. This review only claims the exact local static checks and pure-module runtime smoke tests recorded in `docs/desktop/AUDIT/FINAL_AUDIT.md`.

## Capacity policy

The upstream browser profile has explicit limits for file count, input/output bytes and decoding dimensions. They are retained because browser pipelines may retain large decoded/output buffers and cannot promise unlimited memory. This does not satisfy the Desktop requirement for avoiding arbitrary per-file quotas. The intended Desktop path is bounded-memory streaming, disk-backed staging, real free-space checks and narrowly scoped hostile-input limits; limits must not be removed from the browser app blindly.
