# FileForge Desktop — consolidated four-stage delivery plan

**Baseline:** FileForge 5.5.2, restored upstream frontend plus the supplied Tauri v2 candidate.
**Delivery rule:** one canonical workspace and one complete ZIP checkpoint per consolidated stage. Every checkpoint contains the full source tree, original supplied visual assets, manifests, tests, current 38-requirement matrix, evidence, and next-step record.
**Quality rule:** reducing the stage count changes sequencing and packaging only. It does not relax feature scope, security gates, or acceptance evidence. A requirement is not `VERIFIED` merely because code exists.


## Revised execution policy (user decision, 2026-12-23)

The original four stages and all their scope/acceptance criteria remain authoritative. The execution order is now deliberately split into a **simple-work stream** and one **final complex-work stream**:

- Continue through Stages 1 → 2 → 3 → 4, doing only safe, isolated, locally verifiable tasks in each stage. Do not let a platform-dependent or architecture-heavy task block progression through the simple stream.
- Do not claim that a stage is fully accepted merely because its simple scope is done. Its original gates remain open until all required proof exists.
- Collect every deferred complex task from all four stages in `FINAL_COMPLEX_STAGE_HANDOFF.md`. After the simple stream is complete, handle that consolidated backlog as one final, comprehensive engineering request rather than splitting it into repeated small checkpoints.
- Keep Desktop output mutation disabled until Output Broker, durable journal/recovery and Windows acceptance gates pass.
- One user request should result in one substantial working attempt for the current stage and one complete verified ZIP; avoid intermediate archives for tiny edits.

The exact user workflow, deferred blockers, 38-requirement map, test requirements and final execution order are recorded in [`FINAL_COMPLEX_STAGE_HANDOFF.md`](FINAL_COMPLEX_STAGE_HANDOFF.md). This policy changes sequencing only; it does not lower scope or quality gates.

## Current simple-work checkpoint — 2026-12-23

The simple-work stream has now reached Stage 4. Stage 1–4 local slices are advanced, but **all four original acceptance gates remain OPEN** pending the complex/platform-dependent work. Stage 4's local contribution: `scripts/check-theme-contrast.mjs` checks 102 pairs across Orbital, Warm Sand and Obsidian at WCAG AA 4.5:1; the SHA-256 progressbar ARIA range and forced-colors focus were corrected; the Playwright axe/keyboard suite now covers all five panels and additional keyboard/theme/reduced-motion/forced-colors checks; responsive coverage includes 320/360/375/440 px. The standalone checker passes 102 pairs, and its committed negative-path test confirms a deliberately bad token is rejected; both gates run in verify and all four CI/release workflows. Playwright and physical assistive-technology qualification remain NOT RUN. The complete deferred dependency graph remains in `FINAL_COMPLEX_STAGE_HANDOFF.md` and `docs/desktop/complex-backlog/`.


## Stage 1 — Foundation + native security substrate

Combines the former source restoration/stabilization stage with the former Windows security-backend stage.

Scope:
- Preserve and validate the recovered upstream 5.5.2 source, all original supplied images, Tauri integration, provenance, and source manifests.
- Stabilize the build baseline and dependency lockfiles; run supported frontend checks.
- Complete opaque, window-bound input and destination grants; pin directory/file identities and enforce handle-relative Windows traversal.
- Reject reparse-point substitution, path traversal, alternate streams, volume/identity changes, and unsupported filesystem behavior.
- Resolve the F-09 ordering contract: one monotonic decimal-string sequence assigned at user acceptance time across files, folders, archive entries, and merge inputs; define native multi-select and persistence behavior.

Acceptance gate:
- Reproducible Node dependency install, typecheck, lint, unit tests, browser build, and desktop frontend build.
- Rust formatting, compile, unit tests, Clippy, reviewed `Cargo.lock`, and Windows MSVC build.
- Windows tests demonstrate handle identity, ACL/share behavior, reparse/junction swap rejection, parent replacement rejection, cancellation, and fail-closed behavior on unsupported filesystems.
- F-09 tests prove sequence stability across asynchronous preparation and multi-file/folder addition. The web-profile add-event path now reserves each batch before asynchronous work and uses Web Locks for persistent shared-origin mutations and fails closed if the API is absent; native multi-root selection, durable selected-item restoration and target-runtime verification remain stage-1 exit items.

**Current state:** upstream/source restoration and Linux static checkpoint are complete. The native destination-folder picker, typed one-shot `OutputDirectory` grant, handle-relative local-drive traversal, child-create access on the destination leaf, and retained handle identity across path renames are now implemented in source. The grant exposes no writer; all output mutations remain disabled. The Windows destination-security runtime and full toolchain gates remain open, so consolidated Stage 1 is not yet closed.

## Stage 2 — Transactional output + core file operations

Combines the former Output Broker stage with the former core file-operations stage.

Scope:
- Implement the Output Broker as the only native write path. Frontend IPC accepts opaque grants and validated relative components, never arbitrary absolute paths.
- Add same-directory exclusive staging, bounded streaming, space preflight, flush, read-back size/SHA-256 verification, no-clobber publication, identity-checked cleanup, and typed errors.
- Add a durable operation journal with explicit state transitions, idempotent restart recovery, cancellation, resumability where safe, and quarantine for ambiguous states. Keep it separate from the transient directory manifest.
- Implement Copy/Move, destination-folder opening, text export, merge output, and ZIP create/extract/selected-entry extraction through the broker.
- Preserve source data; never reactivate legacy path-based writers or add path-based fallback.

Acceptance gate:
- NTFS Windows integration tests for concurrent name collisions, disk-full, process kill at each journal state, cancellation races, cleanup identity mismatch, >4 GiB streams, and read-back digest verification.
- Recovery is idempotent and only touches journal-owned operation IDs and matching file identities.
- No UI success state before durable completion and verified final output.

**Simple-work checkpoint (2026-12-23):** Stage 2's locally safe slice now includes a stricter browser download filename boundary (Windows ADS/device-name/path/control/Unicode rejection), a tested worker-progress percentage normalizer, and a static no-writer assertion for the active native output command module. These changes do not implement transactional output or close Stage 2 acceptance. The Output Broker, durable journal/recovery, copy/move and archive writers remain in the consolidated final complex stage.

## Stage 3 — Processing engines + advanced formats

Combines the former archive-engine and conversion-engine stages.

Scope:
- Complete and validate ZIP STORE/DEFLATE, levels 1–9, test-without-extracting, search, archive edit/merge, and supported metadata behavior.
- Implement format capabilities only with audited, maintained parsers/codecs and explicit licensing review: AES-256 ZIP, split volumes, 7z/TAR families, and archive conversion.
- Complete image and text conversion contracts, including EXIF policy, auto-orientation, metadata preservation, newline normalization, and CP1251/KOI8-R/CP866 handling.
- Evaluate lossless image operations and audio/video remux as separate codec/container capabilities; unsupported combinations must fail clearly rather than silently transcode.
- Add bounded parallel pipelines with deterministic ordering, backpressure, cancellation, integrity checks, and resource-aware progress.
- Treat SFX as a separate signed-executable/security feature; do not generate executable output without signing, trust, and malware-scanning gates.

Acceptance gate:
- Golden fixtures and independent interoperability tests for every claimed format/codec; malformed-input corpus and fuzzing for parsers.
- Verify exact output bytes/metadata policies, CRC, hashes, large files, Unicode names, and deterministic order.
- Explicitly mark unsupported features and formats; no capability is advertised in UI before its engine is tested.

**Simple-work checkpoint (2026-12-23):** Stage 3 adds strict runtime validation to the existing newline normalizer and two standalone Node harnesses: 22 assertions for CP1251/KOI8-R/CP866, UTF-8 BOM/newlines and CRC-32; plus 78 ZIP parser/extractor/integrity assertions compiled from the production TypeScript source. ZIP fixtures exercise STORE/DEFLATE, CP437/CP866, descriptor-signature ambiguity, EOCD-like ZIP comment bytes, CRC, malformed headers/extras, NFC path collisions, size/count/ratio limits, ZIP64/encryption/multi-volume rejection, symlink/reparse/special-file rejection, cancellation and progress. The ZIP harness also normalizes untrusted path-sanitizer failures into the typed `ZIP_UNSAFE_NAME` contract. A 1,024-case deterministic mutation smoke produced no leaked `RangeError` or generic non-ZIP exception. This is bounded regression coverage, not executed external interoperability or full fuzz qualification. A separate local interoperability harness generated a DEFLATE archive with JSZip 3.10.1, including a UTF-8 Cyrillic file, implicit/explicit directory entries and an empty folder; the production parser extracted the file and verified archive integrity. A matching Vitest fixture targets pinned JSZip 3.10.2 but remains NOT RUN because project dependencies are unavailable. It does not add ZIP64/AES, 7z/TAR, archive rewrite/merge, EXIF/lossless image operations or media remux, and it does not close the original Stage 3 acceptance gate.

## Stage 4 — Product integration + release qualification

Combines the former UI stage, device/integration stage, and final audit/release stage.

Scope:
- Integrate the complete functionality into the restored UI, preserving the four original visual references and themes; ensure controls map only to implemented native capabilities.
- Finish LocalSend-compatible LAN transfer only after protocol, pairing, device trust, TLS/security model, and bounded transfer behavior are reviewed.
- Implement Windows virtual files for drag-out using STA COM `IDataObject`/`FILEDESCRIPTOR`/`FILECONTENTS`, with delayed rendering and deterministic lifetime/cleanup.
- Implement Android Storage Access Framework (SAF) as a distinct provider with URI grants and platform-specific tests; do not emulate Windows path grants.
- Complete accessibility, performance, UI/E2E, crash recovery, security regression, installer, upgrade, and clean-machine tests.
- Reconcile all 38 requirements and findings; publish release notes, SBOM, checksums, and a final evidence-backed status.

Acceptance gate:
- Windows release candidate passes clean-machine install/upgrade and complete E2E/security suites. Android capability is separately built and tested on Android; it is not inferred from desktop tests.
- Every requirement is either `VERIFIED` with reproducible evidence or clearly marked unsupported/not implemented with UI gates kept closed.
- Final ZIP is reproducible and includes source, original assets, tests, manifests, requirements matrix, and verification report.

## Requirement coverage index

The same 38 rows remain authoritative; they are not renumbered or merged. Work can cross stage boundaries, and a row may remain open until all of its platform-specific evidence exists.

| Stage | Primary requirement coverage |
|---|---|
| 1 | 6–7, 9–14, 36; shared security prerequisites for all native I/O |
| 2 | 1–4, 8–9, 11, 13–19, 25, 37; broker dependencies for output-producing features |
| 3 | 1–4, 12, 18–35; format and codec feature coverage |
| 4 | 5–6, 10, 26, 30, 37–38; UI, platform integration, and final evidence for all 38 |

## Working and delivery protocol

- Canonical working tree: `FileForge_Desktop_38Fixes/`.
- One full ZIP per completed consolidated stage; do not split source and assets into separate handoffs.
- At every checkpoint update `PROJECT_STATUS.md`, `NEXT_STEPS.md`, `CHANGELOG.md`, `docs/desktop/AUDIT/REQUIREMENTS_38_CURRENT.csv`, `MANIFEST.sha256`, the full-source Markdown sidecar, and verification evidence.
- A test is counted only when its command, environment, result, and limitation are recorded. Static checks do not substitute for Windows/Android runtime tests.
- Keep all unverified output mutation paths disabled.
