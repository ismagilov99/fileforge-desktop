# FileForge — current state of 38 requirements

Review date: 2026-12-23. This is the current integrated source assessment, not a claim of release readiness. The original source matrix is retained unchanged at `REQUIREMENTS_38.csv`; the detailed earlier review is preserved under `original-review/REQUIREMENTS_38_FINAL.md`.

**Distribution:** 21 PARTIAL · 16 NOT IMPLEMENTED · 1 NOT VERIFIED.

A requirement is not marked fully complete merely because the web profile has a feature: the Windows Desktop candidate remains read-only for output until Output Broker is implemented and target-Windows tests pass.

## 1. PNG/JPEG/WebP/GIF/BMP/SVG conversions + ZIP
**Status:** PARTIAL
**Web profile:** Existing web worker conversion handles PNG/JPEG/WebP outputs and PNG/JPEG/WebP/GIF/BMP/SVG inputs; results are packaged as ZIP.
**Desktop candidate:** Desktop output is disabled until Output Broker; no live Tauri validation.
**Evidence:** src/engines/images.ts; src/workers/image.worker.ts; src/ui/images-tab.ts; src/core/download.ts
**Remaining:** Desktop writer, metadata/EXIF contract, reproducible codec validation.

## 2. Text export TXT/MD/HTML/JSON/CSV/XML
**Status:** PARTIAL
**Web profile:** Existing web-profile exporters support the listed text formats.
**Desktop candidate:** Desktop output is gated; no native output writer.
**Evidence:** src/engines/text.ts; src/workers/export.worker.ts; src/ui/text-tab.ts
**Remaining:** Secure Desktop output writer and Windows validation.

## 3. Create ZIP
**Status:** PARTIAL
**Web profile:** Web-profile ZIP creation supports STORE/DEFLATE and folder entries. Empty-folder-only archive creation is now supported in source.
**Desktop candidate:** Desktop archive creation remains blocked by output gate.
**Evidence:** src/engines/archive.ts; src/workers/archive.worker.ts; src/ui/archive-tab.ts
**Remaining:** Output Broker, staging, atomic publish, recovery.

## 4. Merge UTF-8 text including ZIP entries
**Status:** PARTIAL
**Web profile:** Web merge imports text and supported ZIP entries; explicit source encoding and newline selection added.
**Desktop candidate:** Desktop save is blocked; unsupported ZIP features remain fail-closed.
**Evidence:** src/engines/merge.ts; src/workers/merge-import.worker.ts; src/core/text-decoding.ts
**Remaining:** Secure output writer and format/runtime tests.

## 5. LAN transfer / LocalSend
**Status:** NOT IMPLEMENTED
**Web profile:** No LocalSend protocol/discovery/TLS transfer implementation in the active source tree.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Protocol implementation, device trust UI, pairing, bounded transfer and LAN integration tests.

## 6. Order equals user add order
**Status:** PARTIAL
**Web profile:** Image, archive-file, explicit-folder and merge add events reserve a shared decimal-string BigInt sequence before asynchronous validation/preparation. Web Locks serialize all persistent cursor mutations (both reservations and historical-value observation) across same-origin contexts. If persistent storage exists but Web Locks is unavailable, the allocator fails closed; synchronous persistent mutation APIs are rejected. Add-batch reservations are capped at 300 directory events: at most 150 files plus 150 folder nodes. The archive web profile can now add one whole directory tree per picker action using its relative-path metadata; nested paths are validated and preserved, distinct source directories that collide after name sanitization are rejected, and empty directories remain manual-only. ZIP emission sorts files and explicit folders by the immutable add-event sequence; multiple text entries extracted from one ZIP retain their archive order under a root sequence plus stable sub-index.
**Desktop candidate:** The cursor persists in localStorage. Persistent batch allocation and historical-value observation use the asynchronous Web Locks-protected API; synchronous allocation is permitted only for an explicitly in-memory sequencer. Storage errors, malformed/rolled-back cursor state and signed-i64 exhaustion fail closed. This improves the browser/Tauri WebView add-order path but is not a native multi-root grant/session implementation. Browser and Tauri WebView runtime behavior has not been verified here.
**Evidence:** src/core/selection-order.ts; src/core/directory-selection.ts; src/ui/images-tab.ts; src/ui/archive-tab.ts; src/ui/merge-tab.ts; src/engines/images.ts; src/engines/merge.ts; src/engines/archive.ts; tests/selection-order.test.ts; tests/directory-selection.test.ts; tests/images.test.ts; tests/merge.test.ts; tests/archive.test.ts.
**Remaining:** Native multi-file/multi-root selection, durable selected-item restoration semantics, and Windows/Tauri runtime verification.

## 7. No artificial file-size/file-count quotas
**Status:** PARTIAL
**Web profile:** Native input grants impose no per-file byte cap; web UI keeps explicit safety/resource caps.
**Desktop candidate:** Grant concurrency caps and transient manifest limits remain; not an unlimited-resource guarantee.
**Evidence:** src/core/config.ts; src-tauri/src/security/grants.rs; src-tauri/src/security/directory_broker/
**Remaining:** Decide acceptable product limits; resource-safe streaming and user-visible capacity policy.

## 8. Free-space check and graceful stop
**Status:** PARTIAL
**Web profile:** Native directory scan checks a reserve and scratch manifest capacity.
**Desktop candidate:** No output free-space preflight or disk-full output transaction because writers are disabled.
**Evidence:** src-tauri/src/security/directory_broker/mod.rs; docs/desktop/architecture/OUTPUT_BROKER_DESIGN.md
**Remaining:** Output-space estimation, graceful disk-full recovery, Windows test.

## 9. Recursive folder traversal/copy
**Status:** PARTIAL
**Web profile:** Native backend recursively discovers directory contents via pinned handles; UI browses paginated read-only manifest.
**Desktop candidate:** Copy/move is intentionally disabled; security backend not Windows-runtime verified.
**Evidence:** src-tauri/src/security/directory_broker/; src/ui/directory-inspector.ts
**Remaining:** Output Broker, copy/move transaction and Windows reparse/ACL/share-mode tests.

## 10. Progress MB/s + ETA
**Status:** PARTIAL
**Web profile:** Directory UI computes smoothed discovery throughput from bytes/progress events.
**Desktop candidate:** No reliable ETA because total scan bytes are not known in advance; no copy/output ETA.
**Evidence:** src/ui/directory-inspector.ts; src-tauri/src/commands/directory.rs
**Remaining:** Output total/remaining metrics and benchmarked progress for actual copy operations.

## 11. Streaming data processing
**Status:** PARTIAL
**Web profile:** Native SHA-256 reads a granted handle in 1 MiB chunks; directory scan stores a temporary SQLite manifest; web tasks use Workers.
**Desktop candidate:** No safe streaming copy/archive output pipeline yet.
**Evidence:** src-tauri/src/commands/picker.rs; src-tauri/src/security/directory_broker/; src/workers/
**Remaining:** Streaming bounded Output Broker pipeline with backpressure.

## 12. No service signatures/extra metadata in outputs
**Status:** NOT VERIFIED
**Web profile:** Web text exporters avoid branding/footer metadata; archive uses fixed 1980 timestamps in its writer.
**Desktop candidate:** No active Desktop output writer exists to certify byte-for-byte output policy.
**Evidence:** src/engines/text.ts; src/engines/archive.ts
**Remaining:** Formal output metadata policy and independent byte-level fixtures after broker implementation.

## 13. Cancellation cleans temporary data
**Status:** PARTIAL
**Web profile:** Web Workers support abort; native hash and directory scan have operation-ID cancellation; grants revoke on teardown.
**Desktop candidate:** TempDir normal drop is best-effort; hard-crash orphan scavenging is not implemented; system dialogs cannot be forcibly interrupted.
**Evidence:** src/core/worker-client.ts; src/ui/hash-tab.ts; src/ui/directory-inspector.ts; src-tauri/src/
**Remaining:** Startup orphan scavenger and process-kill/disk-full Windows tests.

## 14. Integrity verification after operation
**Status:** PARTIAL
**Web profile:** Native single-file SHA-256; ZIP browser now tests every entry with bounded extraction and CRC32 in a worker.
**Desktop candidate:** No post-copy destination hash comparison because copying is not enabled.
**Evidence:** src/ui/hash-tab.ts; src/core/zip-security.ts; src/workers/zip-verify.worker.ts
**Remaining:** Output read-back verification and Windows I/O fault tests.

## 15. Resume after interruption
**Status:** NOT IMPLEMENTED
**Web profile:** No durable operation checkpoint or recoverable job state machine.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Durable journal, chunk identity, restart reconciliation and recovery tests.

## 16. Atomic output writes
**Status:** NOT IMPLEMENTED
**Web profile:** This requirement concerns Desktop filesystem output; the native destination-folder picker now provides an opaque one-shot directory grant, but no staging or publish command exists.
**Desktop candidate:** All Desktop output remains gated. The grant is authorization substrate only; legacy path writers remain quarantined.
**Evidence:** docs/desktop/architecture/OUTPUT_BROKER_DESIGN.md; src-tauri/legacy_disabled/
**Remaining:** Implement and review the Output Broker plus filesystem atomicity/durability tests; do not treat the destination grant as a writer.

## 17. Preserve source dates/metadata
**Status:** PARTIAL
**Web profile:** Input manifest captures selected source metadata; browser exports do not implement a general filesystem metadata preservation contract.
**Desktop candidate:** No output writer to apply metadata.
**Evidence:** src-tauri/src/security/directory_broker/manifest.rs
**Remaining:** Define supported metadata contract and set metadata safely after data publication.

## 18. ZIP extraction, CP866/zip-slip protection
**Status:** PARTIAL
**Web profile:** ZIP central-directory preflight rejects traversal/special entries and uses bounded extraction with CRC; CP437 default and explicit CP866 supported.
**Desktop candidate:** Extraction downloads are gated in Tauri; ZIP64, encryption and multi-volume are explicitly unsupported.
**Evidence:** src/core/zip-security.ts; src/core/file-names.ts; tests/zip-security.test.ts
**Remaining:** Output Broker extraction path, ZIP64/encryption decisions, fuzzing and browser/runtime tests.

## 19. Browse ZIP and extract selected entry
**Status:** PARTIAL
**Web profile:** ZIP catalog, filename search and CRC-checked single-entry extraction exist in web profile.
**Desktop candidate:** Tauri catalogue/search/test works in source; selected-entry extraction is disabled pending Output Broker.
**Evidence:** src/ui/zip-browser.ts; src/core/zip-security.ts
**Remaining:** Desktop destination grant and safe extraction publication.

## 20. Optional AES-256
**Status:** NOT IMPLEMENTED
**Web profile:** No AES encryption, authenticated encryption or password/key-derivation flow.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Choose ZIP AES profile, KDF parameters, key-handling UX, interoperability/security tests.

## 21. Split volumes and join
**Status:** NOT IMPLEMENTED
**Web profile:** No multi-volume archive writer/reader.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Format design, volume index/integrity and incomplete-set handling.

## 22. 7z/TAR/TAR.GZ/TAR.BZ2/TAR.XZ
**Status:** NOT IMPLEMENTED
**Web profile:** No 7z or TAR family adapter in active source.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Audited parsers/codecs, limits, path policy and per-format test corpus.

## 23. Edit existing archive
**Status:** NOT IMPLEMENTED
**Web profile:** No transactional archive rewrite/editor.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Conflict policy, atomic rewrite and preserving unsupported metadata.

## 24. Merge archives
**Status:** NOT IMPLEMENTED
**Web profile:** Text merge can read supported ZIP entries but does not merge archive containers.
**Desktop candidate:** Not available.
**Evidence:** src/engines/merge.ts
**Remaining:** Archive-to-archive import, collision/metadata policy and Output Broker.

## 25. ZIP STORE and DEFLATE levels 1–9
**Status:** PARTIAL
**Web profile:** Web ZIP writer exposes AUTO/STORE/DEFLATE and validates levels 1–9.
**Desktop candidate:** Desktop creation is gated.
**Evidence:** src/engines/archive.ts; src/ui/archive-tab.ts; tests/archive.test.ts
**Remaining:** Output Broker integration and actual build/CRC/interoperability tests.

## 26. Parallel processing (Rayon / bounded pipeline)
**Status:** NOT IMPLEMENTED
**Web profile:** Web app uses independent Workers for CPU-heavy jobs; no verified bounded ordered native Rayon pipeline exists.
**Desktop candidate:** No Rust parallel copy/archive pipeline.
**Evidence:** src/workers/; src-tauri/Cargo.toml
**Remaining:** Design backpressure, bounded concurrency, deterministic order and cancellation.

## 27. Test archive without extraction
**Status:** PARTIAL
**Web profile:** ZIP integrity worker decompresses entries one at a time in memory, checks declared sizes and CRC32, and creates no filesystem outputs.
**Desktop candidate:** Code is present in Tauri WebView profile but has not been built or executed there.
**Evidence:** src/core/zip-security.ts; src/workers/zip-verify.worker.ts; tests/zip-security.test.ts
**Remaining:** Vitest, Browser/WebView integration and malformed-archive fuzzing.

## 28. SFX EXE
**Status:** NOT IMPLEMENTED
**Web profile:** No signed self-extracting executable pipeline.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** SFX format, signing, trust/AV testing and installer policy.

## 29. Convert archive formats
**Status:** NOT IMPLEMENTED
**Web profile:** No repack adapters across ZIP/7z/TAR families.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Format parsers/codecs and secure streaming repack pipeline.

## 30. Search filenames inside archives
**Status:** PARTIAL
**Web profile:** ZIP browser central catalog supports case-insensitive substring filtering of names.
**Desktop candidate:** Available in source UI; full WebView build and interaction not tested.
**Evidence:** src/ui/zip-browser.ts
**Remaining:** UI/runtime tests, scalable virtualized results for very large archives.

## 31. Preserve EXIF/metadata
**Status:** NOT IMPLEMENTED
**Web profile:** Canvas-based conversion does not preserve EXIF/XMP/IPTC metadata as a contract.
**Desktop candidate:** Not available.
**Evidence:** src/workers/image.worker.ts
**Remaining:** Metadata parser/writer, privacy policy and round-trip tests.

## 32. EXIF auto-orientation / lossless rotation
**Status:** PARTIAL
**Web profile:** Image decoding uses browser createImageBitmap defaults; orientation behavior is delegated to browser implementation and is not explicitly verified. Canvas conversion is not lossless rotation.
**Desktop candidate:** No deterministic EXIF orientation transform or lossless JPEG transform.
**Evidence:** src/workers/image.worker.ts
**Remaining:** Explicit orientation parser, lossless JPEG transform or documented unsupported profile and fixtures.

## 33. Lossless image conversion
**Status:** NOT IMPLEMENTED
**Web profile:** Canvas re-encoding is lossy or format-dependent and no lossless transform contract exists.
**Desktop candidate:** Not available.
**Evidence:** src/workers/image.worker.ts
**Remaining:** Codec-specific lossless transformations and proof via pixel/bitstream tests.

## 34. Audio/video remux without transcoding
**Status:** NOT IMPLEMENTED
**Web profile:** No demuxer/muxer/remux pipeline.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** Container parser/muxer adapters, codec compatibility matrix and large-file streaming tests.

## 35. CP1251/KOI8/CP866 to UTF-8 + newline normalization
**Status:** PARTIAL
**Web profile:** Explicit fatal UTF-8, Windows-1251, KOI8-R and IBM866 decoders; preserve/LF/CRLF normalization added for text merge.
**Desktop candidate:** Text output is gated in Tauri.
**Evidence:** src/core/text-decoding.ts; src/engines/merge.ts; src/workers/merge-import.worker.ts
**Remaining:** Vitest and encoding fixture tests in supported Node/browser targets.

## 36. SHA-256 hash tool
**Status:** PARTIAL
**Web profile:** Native UI selects one file, computes 1 MiB streaming SHA-256 via opaque grant, validates digest and byte count.
**Desktop candidate:** Not compiled or runtime-tested on Windows; no multi-file batch, progress rate or ETA.
**Evidence:** src/ui/hash-tab.ts; src/platform/native.ts; src-tauri/src/commands/picker.rs
**Remaining:** Windows runtime, >4 GiB, cancellation races, mutation and error cases.

## 37. Open output folder / open result app
**Status:** NOT IMPLEMENTED
**Web profile:** A destination-folder selection grant exists, but there is no allowlisted open/reveal output command.
**Desktop candidate:** Destination selection is available through an opaque one-shot grant; no result files can yet be revealed and no opener command is active.
**Evidence:** src-tauri/src/commands/output.rs
**Remaining:** Implement a strict allowlisted opener only after Output Broker creates and verifies a result.

## 38. Drag result into Telegram/browser/email via virtual files
**Status:** NOT IMPLEMENTED
**Web profile:** No Windows IDataObject/FILEDESCRIPTOR/FILECONTENTS implementation.
**Desktop candidate:** Not available.
**Evidence:** No active implementation found.
**Remaining:** STA COM data object, delayed rendering, lifetime/cleanup and target-app interoperability tests.
