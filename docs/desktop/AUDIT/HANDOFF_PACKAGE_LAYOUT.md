# FileForge handoff package layout and hygiene

**Status:** Stage 5/5, in progress. This document describes the canonical delivery format; it is not release acceptance.

## Three canonical artifacts

1. `FileForge_Desktop_CURRENT.zip` is the complete canonical repository snapshot: source, configuration, CI, tests, documentation, original binary assets, `MANIFEST.sha256`, and the embedded `docs/desktop/complex-backlog/`.
2. `FileForge_Desktop_FULL_SOURCE.md` is a separate generated text-source view. Every included UTF-8 text source/document is embedded in full. Non-text/oversized files are listed with exact byte size and SHA-256; their exact bytes remain in the project ZIP.
3. `FileForge_Complex_Backlog.zip` is a separate copy of the complete embedded complex backlog under one top-level `FileForge_Complex_Backlog/` directory.

The full-source Markdown is deliberately not duplicated inside the project ZIP. This avoids distributing two generated project snapshots with different dates/hashes and makes the project ZIP the only canonical binary/source-tree package.

## Archive ordering and reproducibility

`scripts/package_handoff.py` sorts every ZIP entry by POSIX relative path, writes stable ZIP timestamps, preserves Unix file modes, regenerates the embedded backlog checksum list and project manifest, and invokes an independent byte-for-byte verifier. It writes the three artifacts outside the source tree and uses temporary files plus atomic replacement for completed ZIP/Markdown outputs.

The package excludes generated or environment-specific artifacts: `.git/`, `node_modules/`, `dist/`, `dist-desktop/`, `src-tauri/target/`, coverage, Playwright output, test output, tool caches and Python bytecode. These directories are recreated by their respective build/test tools; they are not source-of-truth assets.

`05_QUICK_REFERENCE/` contains only an index linking to full canonical documents in `02_AUDITS/`. Byte-identical duplicate audit copies were removed from the quick-reference directory. Historical reviews, provenance, source-disabled legacy code, the original four WebP references and all current audit source documents are preserved.

## Rebuild and verify

From the repository root:

```bash
python scripts/package_handoff.py
python scripts/verify_visual_assets.py
python scripts/verify_project_records.py
python scripts/verify_integrated.py
python scripts/verify_features.py
python scripts/verify_sqlite_schema.py
python scripts/verify_core_smoke.py
python scripts/test_operation_journal.py -v
node scripts/run-processing-core.mjs
node scripts/test-zip-processing.mjs
node scripts/check-theme-contrast.mjs
node scripts/test-theme-contrast.mjs
```

The handoff verifier checks manifest inventory/hashes, original reference fingerprints, project ZIP CRC and byte parity, full-source bundle reproducibility, backlog SHA-256 inventory, and standalone backlog ZIP parity. These are packaging/static checks, not TypeScript/Vite/Rust builds, Windows runtime proof, or security acceptance.
