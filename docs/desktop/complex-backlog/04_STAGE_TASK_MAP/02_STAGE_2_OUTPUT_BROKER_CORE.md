## 5. Отложенные сложные задачи исходного этапа 2 — Output Broker + Core Operations

Это крупнейший архитектурный блок. До его завершения Desktop output должен оставаться заблокированным.

### 5.1 Output Broker — единственная точка native write

1. Принимать только opaque output grant ID, operation ID и validated relative components/plan, подготовленные native planner-ом. Никаких абсолютных путей от WebView.
2. Разделить source grant и destination grant. Проверять window owner, expiry, kind/use, one-shot semantics и revoke race.
3. Все компоненты открывать относительно закреплённых родительских handles с no-follow semantics; сверять file/volume identity. Не переходить на `std::fs` path traversal при любой ошибке.
4. Открывать output leaf с минимальными правами; не выдавать raw handle frontend.
5. Генерировать temp name только native random source, создавать exclusive и только в нужном destination directory.
6. Не использовать `exists()` → `rename()` как no-clobber; исключить concurrent publisher race.
7. Не разрешать overwrite/replace по умолчанию. Отдельная replace policy требует review, UI confirmation и tested rollback.

### 5.2 Transactional publication protocol

1. **Plan:** validate destination identity, component names, collisions, expected output sizes, format parameters, source identities and free-space policy.
2. **Reserve:** create an operation-specific exclusive staging file in the final parent directory.
3. **Write:** stream bounded chunks from verified sources; propagate backpressure; check cancellation at every read/write boundary.
4. **Flush:** flush output handle and journal state; do not treat successful WriteFile as commit.
5. **Verify:** read back via verified handle; compare exact byte count and SHA-256; re-check parent/output identities and all required metadata.
6. **Publish:** same-directory handle-relative no-replace rename; collision is a typed error.
7. **Complete:** persist final file identity, size, hash and terminal journal state. UI success is allowed only after durable completion.
8. **Cleanup:** delete only the exact temporary file whose parent identity and file ID match the journal. If uncertain, preserve/quarantine, do not delete by name.

### 5.3 Durable operation journal / recovery / Resume — requirements 13, 15, 16

1. Create a journal separate from `directory_broker::manifest` and its transient scan lifecycle.
2. Use durable transaction settings and explicit states: `planned`, `temp_created`, `writing`, `flushed`, `verified`, `published`, `completed`, `cancelled`, `failed`, `recovery_required` (plus documented retry states if needed).
3. Define schema versioning, migration, operation ownership, destination identity, temporary file identity, source identities, expected/actual bytes, hash/chunk checkpoints, timestamps and terminal error.
4. Recovery must be idempotent. Inspect only operation IDs and files owned by that journal; compare parent and file IDs before acting.
5. If state is ambiguous, quarantine and report. Never guess whether publication succeeded.
6. Resume only when source identity/content and staging state can be verified; otherwise restart safely or fail with actionable reason.
7. Test process kill/power interruption at every transition, including between physical flush and journal commit, between rename and journal commit, and after journal completion.
8. Define retention/cleanup, corrupt journal, partial migration, concurrent app instance and locked journal behavior.

### 5.4 Copy / Move / directory outputs — requirement 9

1. Copy recursively from pinned input manifest to destination handle, respecting names/collisions and preserving source files.
2. Define Copy semantics for locked/unreadable files: typed skip/report only where allowed; structural/path identity issues abort. Do not silently report partial copy as complete.
3. Define Move safely. Same-volume rename and cross-volume copy+verify+delete are separate operations; source delete only after durable destination verification and explicit policy.
4. Preserve source timestamps/attributes according to explicit metadata contract, not accidental defaults.
5. Handle hard links, symlinks, junctions and reparse points by explicit policy. Do not follow unsafe entries.
6. Support cancel, progress, ETA, source mutation detection, disk full, destination changed/renamed, process exit and recovery.

### 5.5 ZIP create / extraction / selected-entry extraction — requirements 3, 18, 19, 25

1. Integrate current ZIP engine behind Output Broker; no Blob download fallback in Desktop.
2. Create archive streaming without materializing the full ZIP output in RAM. Preserve validated order and folder structure; support empty folders.
3. Extract full archive and selected entry through same broker. Validate central/local header agreement, path traversal, absolute paths, drive prefixes, ADS, symlink/special file, file/directory conflicts, Unicode and collision behavior.
4. Decide ZIP64 support, data descriptors, unsupported compression methods and encryption policy. Reject unsupported input cleanly.
5. Apply CRC plus final size/hash read-back at output boundary; test malformed/corrupt archives and decompression bombs/resource limits.
6. Test cross-tool interoperability (e.g. Windows Explorer and at least one independent ZIP implementation) on pinned fixtures.

### 5.6 Text / merge / image outputs — requirements 1, 2, 4, 12, 17

1. Route TXT/MD/HTML/JSON/CSV/XML/text-merge output through broker, never generic browser download.
2. Route image conversions and image-to-ZIP through broker when Desktop mode is active.
3. Define byte-level metadata/signature policy: timestamps, comments, archive extras, application/service signatures, EXIF/XMP/IPTC, color profiles and output reproducibility.
4. Define source/destination metadata preservation policy, with explicit supported and unsupported attributes.
5. Add golden byte fixtures and independent readback tests. Compare output names, sizes, hashes, line endings and metadata exactly.

### 5.7 Space, streaming, backpressure, resources and progress — requirements 7, 8, 10, 11, 13

1. Estimate required space with known input sizes plus format overhead, journal/temp reserve and safety margin; explain estimate limitations.
2. Do not treat preflight as a reservation. Handle disk-full after preflight at every write/flush/journal/publish stage.
3. Design bounded pipeline: fixed-size chunks, bounded queues, backpressure and bounded worker concurrency; no whole-file/full-output materialization.
4. Track bytes read/written/verified, current file, total-known/unknown, retries/skipped inputs, throughput smoothing and ETA confidence.
5. Keep UI progress monotonic without fabricated percentages. ETA must be absent/unknown when denominator is unknown or rate unstable.
6. Define cancellation cleanup and process shutdown; do not delete a replacement temp file after identity change.
7. Stress memory, handles, threads, disk pressure and huge directories; document actual resource caps rather than claiming unlimited size/count.

### 5.8 Output opening and external result handling — requirement 37

- Implement open/reveal output only after operation journal records a verified published output identity. Use strict allowlist and validated result grants; reject arbitrary user-provided paths and untrusted URLs.

### 5.9.1 Stable typed error mapping

Before implementing UI error reporting, finalize the planned error vocabulary in `OUTPUT_BROKER_DESIGN.md`. It includes invalid/expired grant, access denied, source/destination identity change, name conflict, unsupported filesystem, disk full, cancellation, read-back verification mismatch, recovery-required and generic I/O failure. The wire envelope must use stable codes plus operation/stage/retryability metadata; it must not return raw absolute paths, arbitrary OS error strings or unfiltered Win32/NTSTATUS values to the WebView. Retryability is allowed only when it cannot duplicate or overwrite a committed result. The current list is design-only until mapped from actual Windows error cases and covered by tests.

### 5.9 Stage 2 mandatory test matrix

- no-clobber conflicts and simultaneous competing publishers;
- reparse/junction swap at every parent and final component;
- parent rename/delete while grant live; verify no path redirection;
- volume/mount substitution and unsupported FS;
- >4 GiB streams, sparse files, Unicode/long paths, file/directory path conflicts;
- disk full at plan/reserve/write/flush/journal/verify/rename/cleanup;
- cancellation and hard process kill at every journal transition;
- readback hash/size mismatch; source mutation and source deletion;
- cleanup refuses replacement file with mismatched file ID;
- crash restart and repeated recovery prove idempotency;
- standard-user permission denial, locked files and concurrent filesystem mutation;
- Windows NTFS first; ReFS/exFAT/FAT32/removable/network separately qualified.

---
