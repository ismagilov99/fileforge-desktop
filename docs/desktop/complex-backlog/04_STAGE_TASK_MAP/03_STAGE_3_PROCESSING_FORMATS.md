## 6. Отложенные сложные задачи исходного этапа 3 — Processing Engines + Formats

### 6.0 Current simple-work implementation snapshot (2026-12-23)

The following narrow Stage 3 items are now present in source and locally exercised; they are not a substitute for the full parser/codec acceptance gate:

- `src/core/text-decoding.ts` explicitly supports UTF-8, Windows-1251, KOI8-R and IBM866/CP866 without heuristic detection. UTF-8 BOM is intentionally preserved (`ignoreBOM: true`). Newline modes remain `preserve`, `lf` and `crlf`.
- `normalizeNewlines` now rejects non-string runtime input and unknown policy values instead of silently mapping an invalid mode to LF.
- `scripts/test-processing-core.mjs` directly imports the actual TypeScript code and runs 22 assertions for code-page golden vectors, UTF-8 BOM/newline behavior, malformed UTF-8, view offsets, strict options and CRC-32 known-answer/incremental vectors. It is launched through `scripts/run-processing-core.mjs`, which adds `--experimental-strip-types` only to Node versions older than 22.18; Node 24 type-strips by default. It is wired to `npm run verify` and the Linux, lockfile-preparation and Windows workflows.
- `scripts/test-zip-processing.mjs` compiles the real ZIP parser/extractor TypeScript source and runs 78 assertions against generated binary fixtures, including STORE/DEFLATE, CP437/CP866, signed/unsigned descriptors including CRC/signature ambiguity, EOCD-like signatures inside valid comments, NFC normalization/collision handling, valid unknown and malformed extra fields, CRC and size mismatch, malformed/truncated ranges, local/central mismatch, Windows unsafe-name and special-file policy, ZIP64/encryption/multi-volume rejection, decompression bounds, cancellation, progress, typed error codes and empty archives.
- The production EOCD search now rejects structurally inconsistent EOCD-like signatures embedded at the end of legal ZIP comments and continues to the real end record. Regression fixtures also cover descriptor CRC/signature ambiguity, NFC name collisions, unknown valid extras and Windows device/ADS names.
- The ZIP harness invokes the project-local TypeScript JavaScript entrypoint via `process.execPath` so Windows does not depend on launching `tsc.cmd`; only offline non-Windows authoring may fall back to a globally installed compiler.
- A deterministic 1,024-mutation ZIP smoke produced no leaked `RangeError` or non-ZIP exception. This is bounded regression coverage, not external-library interoperability or long-running fuzz qualification. Vitest golden-vector tests are authored but not run because project dependencies are absent.
- A separate local runtime harness using JSZip 3.10.1 generated a DEFLATE ZIP containing a UTF-8 Cyrillic file, implicit/explicit directories and an empty folder; the production parser extracted the file and verified archive integrity. A Vitest fixture targets project-pinned JSZip 3.10.2 but remains NOT RUN because project dependencies are absent.
- Both standalone harnesses passed locally on Node 22.16.0 using the compatibility path. The exact pinned Node 24.22.3/npm 11.19.1 CI path, TypeScript 7.0.2 and full browser/WebView suite remain NOT RUN.

The remaining advanced Stage 3 requirements below remain DEFERRED: parser fuzzing/interoperability, ZIP64/advanced extras/timestamps, AES-256, split volumes, 7z/TAR, archive rewrite/merge/repack, EXIF/metadata, lossless image operations, audio/video remux, and bounded high-throughput parallel pipelines. Do not mark requirement rows VERIFIED based on the simple-work harness.

### 6.1 ZIP advanced behavior

- Finish ZIP capability policy: STORE/DEFLATE, levels 1–9, ZIP64, data descriptors, unsupported methods, Unicode extra fields and timestamps.
- Validate archive-without-extracting against malformed local headers, central directory, CRC, size mismatch, overlap, duplicate entries and decompression bombs.
- Add parser fuzzing, corpus minimization and interoperability fixtures.
- Implement archive search at scale with virtualized results and measurable complexity.
- Implement archive edit/rewrite and archive-to-archive merge only through transactional broker rewrite, preserving supported metadata and making unsupported metadata loss explicit.
- Implement repack/format conversion only after secure streaming adapters exist.

### 6.2 Encryption, split volumes and SFX — requirements 20, 21, 28

- Select a supported ZIP AES-256 profile only after security/interoperability review. Specify AES mode/profile, PBKDF2/KDF parameters, salt/verifier handling, password lifetime, key zeroization limits, wrong-password errors and compatibility.
- Do not claim AES support from generic ZIP crypto or weak legacy ZipCrypto.
- Define split-volume naming, numbering, index/manifest, checksums, missing/duplicate/out-of-order parts and interrupted joins.
- Treat SFX EXE as a separate signed-executable product feature: executable generation, code signing, trust/reputation/AV, installer provenance, malware scanning and user confirmation. Do not generate unsigned executables as a casual archive option.

### 6.3 7z / TAR families — requirement 22

- Select maintained/audited libraries for 7z, TAR, TAR.GZ, TAR.BZ2, TAR.XZ; review API safety, licenses, supply chain and native dependencies.
- Define format capabilities, compression profiles, links/special entries, long names, sparse files, ownership/permissions, timestamps and unsupported metadata.
- Apply same path/name policy, limits, streaming and Output Broker publication.
- Add per-format golden fixtures, malformed corpus, independent interoperability, >4 GiB and high-compression-ratio resource tests.

### 6.4 Image metadata / EXIF / lossless operations — requirements 1, 12, 31, 32, 33

- Define a metadata privacy contract for EXIF, GPS, XMP, IPTC, ICC/color profile, orientation, timestamps and application tags.
- Implement correct orientation from explicit metadata, not unspecified browser defaults.
- Implement metadata-preserving conversion only when codec supports it and round-trip tests prove behavior.
- Implement lossless JPEG transforms/rotation or document exact unsupported transforms; no Canvas round-trip may be labelled lossless.
- Separate pixel-lossless and bitstream-lossless claims; test pixel equality, color profile and encoded bytes as appropriate.
- Use safe, maintained image parsing/writing libraries; fuzz metadata and malformed image structures; stress pixel dimensions/memory/animation.

### 6.5 Audio/video remux — requirement 34

- Define remux as container repacking without codec transcoding; enumerate supported containers and codec combinations.
- Select demuxer/muxer dependencies and review licenses, security history, native builds and supply chain.
- Preserve streams, timestamps, chapters, subtitles, attachments and metadata only where supported.
- Reject incompatible codecs without silent transcoding. Test large files, malformed containers, timestamp edge cases, cancellation, memory and independent playback.

### 6.6 Encoding and text output — requirement 35

- Preserve explicit CP1251, KOI8-R and CP866 decoding, no heuristic guessing.
- Run the new standalone 22-assertion Node harness on pinned Node 24.22.3 and add full Vitest/browser/WebView fixtures for malformed byte sequences, fatal/replace policy, BOMs, newline preservation and CRLF/LF normalization.
- Ensure text output routes through broker on Desktop and CSV formula-injection behavior remains clear and byte-faithful.

### 6.7 Bounded concurrency — requirement 26

- Design native bounded pipeline/Rayon only after memory model and cancellation contract. Bound workers, in-flight bytes, handles and result queue.
- Preserve deterministic user-add order across concurrent preparation/compression/verification.
- Add backpressure, early cancellation, failure propagation and no unbounded task spawning.
- Benchmark throughput and resource ceilings on representative Windows systems; parallelism must not break handle identity or shared file cursor semantics.

---
