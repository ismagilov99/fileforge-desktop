# Next checkpoint — continue Stage 5/5 consolidated final complex work

**Current stage:** Stage 5/5, final complex stage IN PROGRESS.  
**User execution policy:** maximize useful implementation and verification in each request; keep the hard work from Stages 1–4 consolidated here. Do not spend later chats repeating a plan or producing tiny isolated status-only updates. Do not claim completion where the target toolchain or device is unavailable.

## Stage 5 work already implemented in this checkpoint

1. Added SQLite operation-journal scaffolding and recovery state-machine metadata, with append-only event records and a pure recovery planner. It is not wired to production Tauri commands and is not a complete Output Broker.
2. Hardened the durable checkpoint invariant: checkpoint offset must strictly advance; digest cannot be replaced without offset movement; offset cannot advance while retaining the old digest. Rust API and SQL trigger both enforce these boundaries.
3. Added Rust unit coverage for strict offset advance and stale digest on offset advance (AUTHORED / NOT RUN because Cargo is absent).
4. Added an independent Python/SQLite suite. Current execution: **23 PASS / 0 FAIL**. It covers schema identity, live `sqlite_master` definition comparison, full integrity checks, append-only constraints, crash before/after commit, foreign-key orphan checks, durable digest immutability, transaction atomicity, state transitions and cleanup/recovery records.
5. Added `npm run test:operation-journal`, wired it into `npm run verify` and the desktop static verification aliases, and added dedicated steps to Linux CI, lock-preparation CI and Windows CI.
6. Extended `scripts/verify_integrated.py` to require the Rust API guard, both SQL digest/offset invariants, the regression tests and CI wiring.

## Preserved Stage 1 F-09 limitation

The current native file picker is single-file; native multi-file/multi-folder root session selection and durable selected-item restoration are not implemented or tested. The browser directory-tree picker handles one root per picker action. This remains an explicit Stage 1 blocker and must not be reported as complete.

## Critical work still required in the consolidated final stage

### Stage 1 — Windows security substrate

- Recover original evidence for F-15/F-75/F-76/F-77/F-79; their contents are unknown and must not be guessed.
- Pin toolchains and produce/review `package-lock.json` and `src-tauri/Cargo.lock` from the exact declared versions.
- Implement native multi-root file/folder selection with stable ordering and durable selected-root restoration (F-09/F-10).
- Finish cache privacy, manifest protection and crash scavenger (F-16/F-73); complete WebView origin/navigation guard (F-17/F-78); lossless UTF-16 names and DTO identity mapping (F-20/F-62).
- Close handle-relative no-follow path traversal, TOCTOU/race safety, reparse/junction policy, identity-based cleanup, ACL/owner/sharing semantics, partial inaccessible-tree behavior, Windows path/normalization/collision policy and metadata fidelity.
- Execute the real Windows x64 MSVC matrix on NTFS and ReFS, plus non-admin cache ACL, rename/delete, permission revocation, source replacement, antivirus/share violation, removable/network-volume, disk-full and crash scenarios. CI runner administrator checks do not replace the non-admin lane.
- Run cargo fmt/check/test/Clippy, Miri/property/fuzz as appropriate, cargo audit/deny and independent security review.

### Stage 2 — Safe Output Broker and durable recovery

- Replace the path-based journal scaffolding constructor with a verified private app-data location, ACL/owner/ancestor validation and safe DB + SQLite rollback-journal open strategy. `SQLITE_OPEN_NOFOLLOW` alone is not enough.
- Build the actual handle-relative output executor: exclusive same-volume staging create, safe bounded writes, FlushFileBuffers, read-back/hash, no-clobber handle-relative publication, identity-checked cleanup and durable directory metadata as required by the target filesystem.
- Add idempotent crash recovery executor; test every journal state, cancellation race, disk-full point, permission revocation, target/source mutation, existing-name collision, >4 GiB/sparse files and process/power loss.
- Implement Copy/Move, ZIP create/extract/selected-entry extract, text/merge/image output, free-space preflight, streaming/backpressure, bounded RAM, accurate byte progress/speed/ETA, cancellation and open/reveal output. All outputs go through one broker; never reactivate old path-based writers.
- Keep Desktop writes disabled until the security substrate and Output Broker gates pass on Windows.

### Stage 3 — Processing engines and formats

- Qualify ZIP64, encryption and AES-256/KDF/key lifecycle, split/join volumes, SFX policy, 7z/TAR variants, archive browse/search/edit/merge/repack, EXIF/privacy, orientation/lossless image, audio/video remux and encoding conversion.
- Add independent archiver/codec interoperability, malformed corpus, coverage-guided fuzzing, resource exhaustion, cancellation and bounded-parallelism tests. Current 78 ZIP assertions and 1,024 deterministic mutations are not format-complete/fuzz acceptance.

### Stage 4 — UI, integrations and release

- Wire UI to accepted native operations only; operation queue, accurate progress/speed/ETA, cancel/error/recovery, large-tree/archive virtualization and capability-state UX.
- Complete LocalSend trust/pairing/protected transport with two-device tests.
- Implement Windows COM Virtual Files (STA, delayed rendering, cleanup, target app interoperability).
- Implement Android SAF URI grants/provider lifecycle and real-device tests.
- Execute full Playwright/axe/accessibility/assistive-tech matrix, performance tests, clean install/upgrade/uninstall, signing, SBOM, dependency/security/license audits and final release evidence.

## Visual workspace checkpoint — 2026-12-23

- The desktop candidate now has a full-width Orbital-inspired shell, fixed left tool rail, responsive horizontal mobile rail, native read-only folder manifest in the Desktop sidebar, and a header folder action wired to the same system picker. The manifest is paginated with depth indentation; it is not an expandable tree or a breadcrumb navigator.
- Application artwork uses the dedicated refractive F logo from reference 04. Tauri PNG/ICO, browser favicon ICO/PNG, Apple touch icon and the 128px UI derivative are statically checked for dimensions and byte lineage. Windows taskbar/titlebar/installer rendering is NOT VERIFIED because no Windows runtime is available.
- The interface is not pixel-identical to reference 03. The functional right-side archive inspector, media preview gallery, real operation queue/throughput/ETA, LocalSend pane, bottom status strip and complete folder navigation remain open. No decorative mock controls were added.
- Visual asset verifier: 30 checks PASS. Five modified TypeScript files parse; the tab module passes isolated strict TypeScript checking; CSS passes PostCSS parsing. These are source checks, not a browser-rendering or Playwright PASS.

## Current verification boundary

- Integrated static audit: **412 PASS / 0 FAIL / 2 NOT RUN**. The two NOT RUN gates are built Desktop CSP output (no `dist-desktop/`) and Cargo metadata/lockfile (no Cargo toolchain/`Cargo.lock`).
- Handoff verification: **286 managed manifest files**, four original reference images with size/SHA-256 parity, 287 project ZIP entries, **66** embedded backlog files protected by SHA256SUMS, and **67** standalone backlog ZIP entries. Full-source Markdown: 272 text files + 15 binary/oversized entries.
- Python SQLite operation journal: **23 PASS / 0 FAIL**. The Rust open path additionally compares all app-owned `sqlite_master` table/index/trigger definitions with the embedded schema and uses `PRAGMA integrity_check(1)` plus `foreign_key_check`; those Rust calls remain source-authored / not compiled here.
- Text/CRC: **22 assertions PASS**. ZIP: **78 assertions + 1,024 deterministic mutations PASS**.
- Theme contrast: **102 pairs PASS**, negative-path regression PASS. SBOM path regression PASS.
- Project records: **67 PASS / 0 FAIL**; feature source audit: **79 PASS / 0 FAIL**; integrated audit figures above are the latest regenerated state.
- `npm run verify` was executed: all processing/ZIP/SQLite/contrast/manifest gates passed, then it stopped at `format:check` because Biome is missing (`exit 127`). Subsequent lint/typecheck/Vitest/build/E2E/audit steps were not reached. Biome/Vitest/Vite/Playwright dependencies are unavailable. Cargo/Rust/rustfmt, PowerShell, MSVC, Windows/WebView2 and Android SDK/device are also unavailable.

## Requirement and finding integrity

The 38-row matrix remains at its last evidence-confirmed **21 PARTIAL / 16 NOT IMPLEMENTED / 1 NOT VERIFIED**; do not promote requirement 15 or any output requirement because journal scaffolding exists. Findings F-15/F-75/F-76/F-77/F-79 remain unknown until original wording is recovered. Preserve every requirement/finding ID and historical audit.

## Delivery contract

Each substantial checkpoint produces exactly three files:
1. `FileForge_Desktop_CURRENT.zip` — full project, all sources, tests, docs, original binaries/provenance, manifest and embedded `docs/desktop/complex-backlog/`.
2. `FileForge_Desktop_FULL_SOURCE.md` — separate generated artifact with all UTF-8 text sources embedded and binary files indexed by byte size/SHA-256.
3. `FileForge_Complex_Backlog.zip` — separate archive of the complete complex task/evidence folder, generated from the embedded backlog directory.

The full-source Markdown bundle is deliberately not duplicated inside the project ZIP. The canonical project contains its generator (`scripts/generate_full_source.py`), not an obsolete generated copy.

The next request must first reopen the newest ZIP and both companion files, inspect this status and rerun checks. Do not infer file paths or previous test results from earlier chats.


## Visual polish checkpoint — 2026-12-23

The Orbital reference was reopened and compared against the actual template/CSS, not inferred from palette names. The old implementation was not layout-equivalent: it used a narrow single-column shell with horizontal tabs. The UI shell now adopts a desktop left navigation rail, full-width top header, responsive compact tab strip, ARIA orientation-aware arrow-key navigation, and closer Orbital color/space treatment. The Desktop left rail also presents the existing paginated, depth-indented native read-only directory manifest; the header “Открыть папку” control calls the same native picker. The Web profile hides these native-only elements. The real tools remain the original five implemented modules; unsupported screenshot features are not faked.

The header mark is now loaded at 128×128 rather than 1024×1024. Browser ICO, 32px favicon and 180px touch icon are added from the same Tauri artwork. `scripts/verify_visual_assets.py` checks the image lineage, dimensions, ICO variants, configured Tauri assets, favicon links and workspace markers. It is included in `npm run verify`, desktop static aliases, Linux and Windows CI, and the final handoff verifier.

The UI is closer to reference 03 but still not pixel-identical. Full expandable folder tree/breadcrumb navigation, the right-side advanced archive inspector, previews, operation queue/speed/ETA and LocalSend capabilities are still absent or incomplete. The current folder list is real, read-only and paginated, but is not a full interactive tree. Playwright/browser screenshot and Windows icon acceptance remain unrun until their target toolchains are available. Ten byte-identical copies were removed from `05_QUICK_REFERENCE/` and replaced by a link index to their canonical documents in `02_AUDITS/`; no unique audit content was removed.
