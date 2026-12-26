# Stage 5 current implementation and remaining acceptance

**Status:** Stage 5/5 IN PROGRESS. This document is a checkpoint index, not a claim that the final complex stage is complete.

## Implemented and locally tested now

- SQLite operation journal and state-machine schema exist as source scaffolding; events are append-only and transitions are guarded by SQL triggers.
- Durable checkpoint updates require an advancing offset. The SQL layer enforces that offset and prefix SHA-256 move together in one mutation; it rejects digest-only edits and offset-only advances.
- The independent Python/SQLite suite currently reports 23 passing tests, covering transaction/crash behavior, foreign-key orphan checks, schema identity, checkpoint integrity and publication cleanup preconditions.
- The Python suite is wired to `npm run verify`, desktop static aliases, Linux CI, lock-preparation CI and Windows CI.

## Not implemented or not accepted

- Secure journal database and rollback-journal opening under a verified app-data directory. Current Rust constructors accept paths; `SQLITE_OPEN_NOFOLLOW` is insufficient for parent ancestors and sidecars.
- Native handle-relative output file creation, bounded writes, durable flush, read-back/hash, no-clobber publication and identity-checked cleanup.
- Filesystem recovery executor; existing recovery code only chooses a conservative action from supplied observations.
- Production Tauri command/writer wiring. Desktop stays read-only.
- Rust compilation and Windows runtime validation: Rust/Cargo absent in the current authoring environment.
- NTFS/ReFS power-loss, process crash, disk-full, ACL/non-admin, TOCTOU, reparse-point, share/AV and permission-revocation matrix.

## Current evidence boundary

The Python tests execute the SQL schema/triggers with the host SQLite library; they do not prove the Rust rusqlite wrapper or Windows filesystem semantics. The Rust regressions are authored/NOT RUN. Current locally executable related suites: processing core 22 assertions; ZIP 78 assertions + 1,024 deterministic mutations; contrast 102 pairs + negative-path test; project records 67 PASS; features 79 PASS. Latest integrated audit: 412 PASS / 0 FAIL / 2 NOT RUN; the 286-file manifest is current and verified.

## Remaining dependency order

1. Pin exact Node/npm/Rust toolchains and review generated lockfiles.
2. Implement private app-data directory and owner/DACL/ancestor verification; choose/test safe SQLite DB + rollback journal VFS/open strategy.
3. Implement and test Windows handle-relative create/write/flush/read-back/publish/cleanup.
4. Implement idempotent filesystem recovery and crash/failure injection matrix.
5. Integrate a single Output Broker before enabling Copy/Move or any processing writer.
6. Add advanced archive/image/media engines, then UI/integrations/release qualification.

Preserve all original requirement and finding IDs. Current 38-row matrix remains 21 PARTIAL / 16 NOT IMPLEMENTED / 1 NOT VERIFIED. Unknown source wording for F-15/F-75/F-76/F-77/F-79 is not to be invented.
