## 2026-12-23 — Desktop profile separation and reference-led workspace

- Separated the Tauri Desktop layout into `src/style.desktop.css`; it is loaded only after Tauri runtime detection. The Web profile returns to its centered single-column shell and keeps browser resource quotas.
- Rebuilt the Desktop shell around the reference structure: persistent left tool rail and native read-only folder list, central active tool, right inspector containing existing settings controls, and a truthful bottom status strip.
- Translated the selectable theme names to **Орбитальная**, **Тёплый песок**, **Обсидиан** while retaining persisted theme IDs.
- Added accessible per-tool `?` help dialogs with purpose, plain-language usage steps, examples and Desktop capability notes.
- Generated an icon family from the central artwork of user-supplied `1000116285.png`; provenance records that this is a crop-derived candidate, not byte-identical recovery of the absent original binary.
- Hid the current Desktop ZIP browser because it materializes the full archive in WebView memory and enforces a browser quota. This prevents a false claim of unlimited Desktop operation until a native streaming reader is integrated.
- Kept the actual option groups visible in the right inspector as read-only controls until their native engines are ready; SHA-256 remains in the central workspace.
- Closed the Desktop drag-and-drop bypass as well as file-input paths, so files cannot accidentally enter the WebView Blob pipeline while native streaming is unavailable.
- Added independent contrast checks for all three Web and all three Desktop palettes: 204 foreground/background pairs, including negative tests that reject intentionally broken Desktop or Web tokens.
- Rebuilt the Desktop drop area with vector upload artwork and theme-specific orbital framing; no preview files, LocalSend devices, throughput, ETA or success indicators are fabricated.
- Desktop write operations remain fail-closed. No LocalSend, SFX, fake queue metrics, or unavailable archive controls were fabricated. Native streaming processing, Output Broker, journal/recovery, and Windows runtime acceptance remain open.

## 2026-12-23 — Orbital workspace and application icon polish

- Replaced the narrow desktop shell and horizontal desktop tabs with a full-width workspace, left tool rail, responsive mobile navigation and a Desktop-only read-only directory manifest in the sidebar. The header folder action invokes the same native picker.
- Added orientation-aware ARIA keyboard navigation, deterministic folder/file SVG marks and a visual asset verifier. The brand image now uses a 128px derivative instead of the 1024px master.
- Added matching browser ICO/PNG favicon and Apple touch icon variants from the Tauri app icon family; corrected the initial Orbital browser theme color.
- Removed ten byte-identical quick-reference document copies and replaced them with a link index. Historical audit and source evidence remains preserved.
- Rebuilt all three handoff artifacts and independently verified manifest hashes, original references, ZIP CRC/ordering, source-bundle regeneration and backlog byte parity. Current static verification: 412 PASS / 0 FAIL / 2 NOT RUN.
- Explicit caveat: this is not pixel parity with reference 03. The right archive inspector, media preview workspace, real operation queue metrics, LocalSend, full folder tree and Windows runtime icon display remain unverified/incomplete.

- Replaced the narrow centered single-column shell with a full-width desktop workspace, a persistent left navigation rail for the five real tools, and a compact scrollable tab strip on small screens.
- Added responsive ARIA tab orientation and orientation-specific arrow-key behavior, plus E2E cases for keyboard navigation and browser icon resources.
- Refined Orbital workspace spacing, header, active navigation state and dark-navy/cyan/gold palette treatment without faking unimplemented LocalSend/archive/queue features.
- Optimized the header mark from 1024×1024 to the matching 128×128 Tauri derivative; added browser ICO, 32px favicon and 180px touch icon. The 1024px master and the original four visual references remain preserved.
- Added a dependency-free visual asset lineage/structure verifier and integrated it into the verification scripts and CI. It also checks unique template IDs, tab/panel ARIA links and real native-picker wiring.
- Removed ten byte-identical duplicate audit snapshots from `05_QUICK_REFERENCE/`, replacing them with a link index to `02_AUDITS/`; no unique audit evidence was deleted.
- Corrected the full-source generator default output filename and removed stale filename exclusions from manifest/handoff checks.
- Corrected README delivery instructions: the full Markdown source bundle is a separate handoff artifact, not a duplicate inside the project ZIP.
- Visual parity remains incomplete: image-03 folder tree, right archive inspector, media-preview workspace, real throughput/ETA queue, LocalSend and bottom status strip still require real functionality and screenshot acceptance. Browser Playwright and Windows native icon/rendering tests were not run in this environment.

## 2026-12-23 — Stage 2 simple-work hardening

- Hardened the Web-profile download filename boundary to reject Windows Alternate Data Stream syntax, reserved DOS device names (including COM/LPT superscript aliases), invalid path characters, control/bidi characters, malformed UTF-16, non-NFC names and trailing dot/space before `URL.createObjectURL`.
- Added regression cases for unsafe download names and invalid non-Blob payloads. Vitest tests are authored but not executed in this environment because project dependencies are absent.
- Extracted the worker's progress percentage normalization into a pure function. It accepts only finite numeric values and clamps to 0–100. The DTO documents that this is not byte throughput or ETA; no copy progress estimate is invented without totals.
- Strengthened the integrated source audit to require that active native output commands remain destination-grant selection/revocation only and contain no file creation/write/publish/rename/delete/copy implementation.
- Added a design-only stable error vocabulary for future broker failures, including grant, identity-change, collision, disk-full, verification and recovery cases; raw filesystem paths/OS strings are excluded from the planned WebView envelope.
- Kept Desktop output mutations disabled and deferred Output Broker/journal/recovery work to the consolidated final complex stage.

## 2026-12-23 — Revised work sequence and consolidated complex-stage handoff

- Updated the execution plan per user decision: proceed through simple, safe work in Stages 1–4, then address the deferred complex backlog from all four stages in one final comprehensive request. Original requirements and acceptance gates are unchanged.
- Added `docs/desktop/architecture/FINAL_COMPLEX_STAGE_HANDOFF.md` with the full cross-stage deferred task register, the 38 requirement residuals, security/runtime dependencies, test evidence requirements, explicit no-shortcut rules and next-chat instructions.
- Reframed `PROJECT_STATUS.md`, `NEXT_STEPS.md` and the four-stage roadmap so simple-scope progress is not confused with full stage acceptance.
- Added regression tests for native operation registry capacity, window-scoped cancellation, owner-bound cleanup and operation-ID reuse after completion. These Rust tests are authored but NOT RUN until the pinned Rust toolchain is available.
- Added a Vitest regression test proving Desktop rejects browser-download fallback before creating an object URL; the test is authored but NOT RUN because Vitest is unavailable in this environment.
- No native output writer was added or enabled. Desktop remains read-only until the full Output Broker/journal and Windows acceptance gates pass.

## 2026-12-23 — Stage 1 acceptance accuracy and safer lock bootstrap

- Corrected the Windows lock bootstrap to use `npm install --package-lock-only --ignore-scripts --no-audit --no-fund`, followed by `npm ci --no-audit --no-fund`; generating a lockfile no longer executes package lifecycle scripts or installs a transient dependency tree before the locked install.
- Expanded the NTFS cache DACL assertion to include Delete in addition to write, modify, permission-change and ownership rights. Unresolvable historical/domain SIDs are ignored because they cannot match the audited well-known broad principals.
- Added an explicit administrator/elevation warning to the PowerShell gate. GitHub-hosted Windows runners use administrator privileges with UAC disabled, so their DACL inspection is not accepted as proof of standard-user cache creation; a separate non-administrator run remains required.
- Renamed the cache bootstrap test so it no longer claims to run as a standard user. Corrected the stage acceptance checklist to leave F-09/F-10 native multi-root selection and durable restoration open until implemented and tested.
- Expanded the Stage 1 next-step register to include all outstanding security, metadata, WebView, naming, filesystem, performance, fuzzing and target-matrix findings. No Stage 1 closeout is claimed.

## 2026-12-23 — Consolidated Stage 1: Windows filesystem and dependency-security gates

- Extended the canonical Windows validation script to verify actual C: NTFS and D: ReFS volume types, redirect `TEMP`/`TMP`, and execute the full Cargo test suite on each filesystem.
- Added a runner-controlled cache bootstrap test path and an ACL assertion that rejects write-capable inherited ACEs for Everyone, BUILTIN\Users and Authenticated Users in the NTFS LocalAppData test lane.
- Added a root `deny.toml` policy scoped to the Windows MSVC target. It denies yanked packages, wildcard dependency requirements and unapproved registry/Git sources; duplicate package versions remain warnings pending lockfile review.
- Added pinned `cargo-audit 0.23.0` and `cargo-deny 0.22.3` installation to the Windows workflow, with locked RustSec advisory, duplicate-version and source checks. The legal license allow-list is deliberately not fabricated and remains a separate review gate.
- Added static regression assertions for the new workflow, filesystem matrix, ACL assertions and Cargo security policy. No Windows workflow or actual Cargo security scan has executed in this authoring environment.

## 2026-12-23 — Windows Desktop gate repair and CI integration

- Fixed a blocker in `WINDOWS_VALIDATION.ps1`: the SBOM generator requires an explicit output file, and the previous command omitted it. The script now writes CycloneDX output outside the source tree and passes its path to `npm run sbom`.
- Tightened the validation script to the exact Node `24.22.3` / npm `11.19.1` pins and checks `cl.exe`, `link.exe` and `rc.exe` before compiling.
- Added `cargo metadata --locked`; Rust formatting is now a non-mutating check rather than silently formatting source during validation.
- The script now creates `package-lock.json` only when missing, then verifies installation with `npm ci`; existing package and Cargo lockfiles are not refreshed as a side effect.
- Added `.github/workflows/windows-desktop.yml` on `windows-2025`. It activates the x64 MSVC/Windows SDK developer environment with a pinned action, installs the pinned Rust MSVC toolchain, executes the full PowerShell gate, and uploads lockfiles, manifest, SBOM and installer bundles.
- Hardened the SBOM generator to reject output paths inside the repository, preventing a generated report from silently becoming a source-manifest input. Added `npm run test:sbom-path` and wired its executable regression test into Linux CI, dependency-lock preparation and Windows `npm run verify`.
- Added static regression checks for the validation script, workflow and SBOM path-safety boundary. The new Windows workflow was not run in this authoring environment; its build/runtime gates remain unverified until GitHub Actions executes it.

## 2026-12-23 — Desktop fail-closed output gates and archive path collision safety

- Added direct Desktop fail-fast guards to image/text/merge export, ZIP creation and ZIP single-entry extraction, before starting workers or producing browser downloads.
- Kept the shared `downloadBlob()` boundary as an independent final rejection path for Tauri Desktop.
- Reapplied the read-only gate on each output-capable component render so reactive UI updates cannot re-enable controls after startup.
- Rejected different source directory names that collapse into the same sanitized ZIP directory name, avoiding silent folder-content merging.
- Expanded source audits to verify render-time gates, direct entrypoint guards, shared download rejection and path-collision policy.

## 2026-12-23 — Directory-tree archive selection and ordering hardening

- Added a browser directory picker for ZIP creation; one selected tree retains nested relative paths and first-encounter folder/file order.
- Validates relative paths before mutation: rejects absolute paths, drive prefixes, backslashes, empty/dot/traversal segments, inconsistent basenames, excessive depth and over-limit trees.
- Folder nodes and files reserve one monotonic sequence range (up to 300 events: 150 files + 150 folders).
- Empty directories remain manually addable; native multi-root selection and durable selected-item restoration remain open.
- Added pure-runtime and source tests for nested folder planning, traversal rejection, file/folder ceilings and archive output structure.

# Changelog

## 5.5.2 — Stage 3 processing-core regression hardening (2026-12-23)

- Hardened `normalizeNewlines` as an exported runtime boundary: non-string content and unsupported policy values now throw typed JavaScript `TypeError` instead of silently coercing unknown modes to LF.
- Added `scripts/test-processing-core.mjs`, a dependency-free Node harness that imports the actual TypeScript modules and executes 22 assertions for fixed CP1251/KOI8-R/CP866 vectors, UTF-8 BOM preservation, LF/CRLF/preserve behavior, malformed UTF-8, option validation, subarray byte offsets and CRC-32 known-answer/incremental vectors.
- Added CRC-32 test vectors for the empty message, `123456789`, the standard quick-brown-fox string and a fixed payload checked independently against Python `zlib.crc32` (`76caf9d3`).
- Added Vitest regression cases for BOM/view boundaries and newline policy validation. These Vitest cases are authored but remain unrun here because project dependencies are unavailable.
- Wired the standalone processing-core harness into `npm run verify`, Linux CI, lockfile preparation and Windows Desktop CI. The harness ran locally on Node 22.16.0; pinned Node 24.22.3 CI execution remains pending.
- Kept advanced formats and codec claims unchanged: no ZIP64/AES, multi-volume, 7z/TAR, archive rewrite/merge, EXIF preservation, lossless transforms, media remux, or parser fuzzing is claimed as implemented.
- Added `scripts/test-zip-processing.mjs`, a standalone harness that compiles the production ZIP parser/extractor source and runs 78 assertions over binary fixtures: STORE/DEFLATE, CP437/CP866, signed/unsigned data descriptors, CRC and declared-size mismatch, malformed/truncated local and central ranges, extra fields, path collisions, ZIP64/encryption/multi-volume rejection, count/size/ratio limits, unsupported special-file types, cancellation, progress and typed ZIP errors.
- Added a deterministic 1,024-mutation smoke. It asserts malformed inputs fail through the typed ZIP error surface without leaking `RangeError` or generic path-sanitizer exceptions.
- Changed the ZIP trust boundary to map unsafe archive-path sanitizer exceptions to `ZIP_UNSAFE_NAME`.
- Fixed EOCD candidate selection so a false EOCD signature embedded in a valid ZIP comment does not hide the actual end record when its central-directory fields are inconsistent. Added a regression fixture with a trailing 22-byte EOCD-shaped comment.
- Added descriptor ambiguity regressions for the legal case where the CRC value equals the optional data-descriptor signature, plus NFC normalization/collision, unknown extra-field and Windows unsafe-name fixtures.
- Expanded deterministic mutation coverage from 256 to 1,024 reproducible byte mutations; no generic parser exception or `RangeError` leaked.
- The ZIP harness uses the project-local TypeScript JS entrypoint through `process.execPath` (Windows-safe); global `tsc` is allowed only as an offline, non-Windows authoring fallback. Added a Node-version-aware processing-core launcher so pinned Node 24 does not receive the obsolete experimental type-stripping flag.
- Both standalone harnesses are wired to the main verification command and Linux, lockfile-preparation and Windows workflows. The local harness runs passed; pinned Node/npm/TypeScript CI, Vitest and full interoperability remain unverified.

## Desktop candidate — destination-directory grant substrate (2026-12-23)

- Added a native OS destination-folder picker that returns only a window-bound opaque grant; the selected absolute path never crosses the WebView IPC boundary.
- Added a distinct `VerifiedOutputDirectory` resource type and `GrantKind::OutputDirectory`. It authorizes exactly `CopyDestination`, is bound to the creating window, expires, can be revoked, and can only be consumed through the atomic one-shot grant API.
- Added a dedicated Tauri permission containing only `pick_output_directory` and `revoke_output_directory`; synchronized the capability and AppManifest command allowlists. No create/write/publish command was added.
- Synchronized the TypeScript `GrantDescriptor.kind` union with the native serialized `outputDirectory` kind and added a static regression assertion for the Rust/TypeScript contract.
- Added a Windows handle-relative destination opener. The selected leaf receives `FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY`; the selected directory and ancestor chain remain held through native handles while normal rename sharing stays enabled. Future writes must use the retained handle so rename cannot redirect the grant to a replacement path. Volume roots and unsupported path types fail closed.
- Added grant-registry regression coverage and Windows tests for stable destination identity across rename, shared-folder access and volume-root rejection. These tests are present but NOT RUN here because Rust/Cargo and Windows are unavailable.
- Kept the entire output mutation surface disabled: the grant is only the security substrate for the next-stage Output Broker, not an output writer.

## 5.5.2 — ZIP import folder-limit consistency and input-validation hardening

- Fixed the ZIP import folder-count bug: the parser now uses `LIMITS.merge.maxFolders` (150) for both the comparison and the user-facing error text instead of a stale hardcoded 100.
- Kept ZIP creation and ZIP import folder limits tied to one `MAX_ZIP_FOLDERS` constant; added configuration and boundary regression tests for exactly 150 accepted and 151 rejected explicit directory entries.
- Rejected malformed ZIP directory records with non-zero compressed/uncompressed sizes, non-zero CRC32 or a non-STORE method. The direct bounded extractor repeats this integrity check for directory metadata it receives outside the normal parser path.
- Corrected merge preflight counting: unsupported non-text files inside a ZIP are skipped and no longer consume the 100-file merged-text allowance. Supported text entries remain subject to the same hard limit before extraction.
- Centralized basename-based extension detection. Dots in parent folders no longer corrupt extension detection for ZIP entries; extensionless `Dockerfile`/`Makefile` and dotfiles such as `.gitignore` are recognized consistently by validation, merge and archive sorting.
- Hardened the text export Worker boundary against invalid runtime payload types and unsupported format values; merge export validates content/metadata sizes rather than trusting structured-clone input types.
- Added regression coverage for the reported ZIP folder-limit mismatch, the exact folder boundary, malformed directory CRC, invalid Worker payloads, dotted parent paths, extensionless text files and mixed text/non-text ZIP imports.
- Updated the active threat model and implementation status. Runtime checks listed in the delivery report were executed independently under Node; the pinned npm toolchain, Vitest, Biome, Vite build, Playwright and device checks remain unverified in this authoring environment.

## 5.5.1 — restore original capacity values and remove remaining undersized caps

- Restored original input limits: 150 images/archive files, 50 MiB per file, 400 MiB aggregate image/archive input, 10 MiB text input, 100 MiB ZIP input, 100 merge files, 50 MiB per merge text file/entry and 30 MiB merged output; retained the original 8,192 px canvas and 92% default quality.
- Raised image preflight to 67,108,864 pixels and 65,535 px input side so a full 8,192 × 8,192 output canvas is no longer blocked. Restored SVG input to the original 50 MiB per-image allowance (the interim 5 MiB internal cap is removed).
- Increased archive folder capacity to 150 and synchronized archive UI, ZIP parser and tests.
- Retained bounded output sizes, CRC32 validation, decompression-ratio guard, path validation, fail-closed checks, workers and cancellation.
- Added regression tests for the restored configuration profile and changed the UI hints to read directly from the central configuration.
- Documented the restored profile and the distinction between server load and client-side memory in `docs/LIMITS.md`.

## 5.4.2 — production E2E and pinned toolchain

- Changed Playwright's web server from the Vite development server to `vite preview`, so browser tests exercise the production bundle and production CSP.
- Reordered lockfile preparation and deployment workflows so production build completes before browser E2E tests.
- Explicitly install and verify npm 11.19.1 in all GitHub workflows; Node 24.22.3 and npm 11.19.1 are now checked, not merely assumed from `setup-node`.
- Moved the missing-lock check before npm cache setup in CI and deployment, producing a clear intentional failure instead of a cache-key error.
- Removed a non-enforceable `Permissions-Policy` meta tag; documented that the policy requires a response header and added a regression test to prevent a false security signal.
- Added a runtime iframe guard and a Playwright case because meta CSP cannot set `frame-ancestors` on GitHub Pages.
- Added a fifth audit follow-up and updated implementation evidence to reflect 29 independent runtime checks and the 95 unit/integration plus 16 browser test cases prepared.


## 5.4.1 — production CSP and reproducible source integrity

- Removed the local-development WebSocket exception from the production Content Security Policy; Vite adds the loopback-only HMR permission in serve mode only.
- Removed unnecessary `data:` image/font and blob Worker sources; retained Blob images for local previews/downloads and same-origin module Workers.
- Restricted HTML forms with `form-action 'none'`; FileForge does not submit user files or data to a form endpoint.
- Added a post-build CSP verifier so production builds fail if the generated HTML broadens network, script or worker sources.
- Tightened dependency audit severity gate from high to low; any published advisory severity blocks the release pending review.
- Made source-manifest ordering bytewise deterministic instead of locale-sensitive.
- Added source-level regression tests for the production CSP and dev-only HMR exception.
- Tightened BMP pixel offset/DIB version checks, WebP chunk-length checks and JPEG SOF component-table validation before native decoding.

## 5.4.0 — third audit, conservative resource budgets and runtime hardening

- Reduced default resource budgets for image conversion, archive creation, text export and ZIP/text merge to lower peak-memory risk on mobile devices. These are application limits, not a guarantee against browser/OS out-of-memory termination.
- Added a bounded history-storage parser and runtime validation for callers and stored metadata; malformed or oversized localStorage content is ignored without blocking file operations.
- Replaced per-keystroke Blob allocation and `Array.from()` character allocation with a single-pass UTF-8/code-point counter; malformed UTF-16 is reported and export is blocked rather than silently rewritten.
- Added per-batch compressed input limits before reading merge files, capped skipped-entry detail memory while retaining an exact skip count, and removed an unnecessary Blob allocation when measuring decoded UTF-8 source bytes.
- Tightened image header preflight for PNG IHDR CRC, GIF signature, BMP header size and WebP RIFF declared length; retained a second pixel/dimension check after native decode in the Worker.
- Release image bitmap and OffscreenCanvas backing storage promptly after each conversion.
- Validate download basenames at the final download boundary; invalid path-like/control names cannot be passed to the browser download attribute.
- Added `.npmrc` `engine-strict=true` and removed npm-cache lookup from the lockfile-bootstrap workflow so it can run before a lockfile exists.
- Corrected documentation to match the actual 5.4 resource limits and the Node/npm runtime pinned by CI.
- Added regression tests for history tampering, impossible File-like sizes and large ZIP batches with capped skip details.
- Added an explicit `Prepare dependency lock` GitHub Actions workflow. It generates a real lockfile with npm on a compatible runner, runs release checks and uploads lockfile, manifest and SBOM for review; no lockfile is fabricated in the authoring environment.
- Added a third-audit report and updated implementation status. Actual pinned npm install, Vitest, Biome, Vite build, Playwright, npm audit, SBOM and physical-device tests remain release gates until they are executed in the runner/device environment.


## 5.3.0 — second deep-audit hardening

- Corrected the SBOM script to use npm 10's stdout output instead of the unsupported `--output-file` option.
- Changed Vite dev/preview defaults to loopback (`127.0.0.1`) so the development server is not exposed to the local network by default.
- Reviewed the current Vite GHSA-p4f5-76q4-ffq7 advisory: pinned Vite 8.3.8 is above the patched 8.3.7 version; network exposure is still avoided by default.
- Extended independent runtime checks for the text/merge engine and synchronized filename previews with the selected output format.
- Added explicit PNG IHDR chunk validation and a hard count for explicit ZIP directory entries.
- Added accessible progressbar semantics for indeterminate operations.
- Enforced the 100-unique-folder limit across both explicitly created folders and folders assigned to files; added a regression test for the combined limit.

- Centralized operation exclusion now includes image and merge preparation, not only final processing; overlapping heavy workflows are rejected consistently.
- Added cancellation for image-batch preparation and SHA-256 duplicate checks. Cancelling is atomic: the incoming batch is not partially committed and previously selected images remain intact.
- Corrected the CSV formula-injection warning. CSV bytes remain faithful to the source; the interface explicitly warns that spreadsheet applications may interpret leading `=`, `+`, `-` or `@` as formulas.
- Hardened drag-and-drop `dragleave` handling for non-Node `relatedTarget` values.
- Avoided an unnecessary copy of compressed ZIP entry bytes before streaming decompression.
- Added a documented non-cryptographic identifier fallback for environments without `crypto.randomUUID()`; these identifiers are not security tokens.
- Expanded tests for operation-state exclusion, cancellation, CSV formula-like values, fallback IDs and 320 px mobile layout.
- Strengthened the deploy workflow so production publication also requires browser E2E tests.
- Added a second-audit report listing verified fixes and remaining release blockers.

## 5.2.0 — deep-audit hardening

- Split all major UI responsibilities into focused modules; kept `main.ts` as a composition root.
- Added dedicated Workers for image conversion, text export/merge output, ZIP creation and ZIP/text input preparation.
- Added worker timeout, cancellation and cleanup handling for image conversion.
- Fixed archive file/directory path conflicts so an output ZIP cannot contain an entry that is both a file and a parent directory.
- Added regression tests for archive path collisions and additional real-browser image conversion flow.
- Made output-name preview deterministic: the filename shown before download is the filename actually used; a new automatic suggestion is prepared for the next run.
- Added a browser E2E case for automatic output naming and narrow-viewport overflow.
- Updated release, architecture, threat-model, browser, accessibility and performance documentation.
- Tightened CI release gate: no lockfile means CI/deploy intentionally stop.

## 5.1.0 — engineering hardening

- Added UI module separation and centralized operation state.
- Moved ZIP/text export, archive creation and merge-input preparation into dedicated Web Workers.
- Removed fabricated progress percentages from text export.
- Added ZIP DEFLATE, data-descriptor, archive-creation and history test coverage.
- Added SHA-256 duplicate detection for small images and stricter image signature/extension validation.
- Added visible manual download fallbacks, Playwright/axe configuration, Biome and SHA-256 manifest tooling.

## 5.0.0 — modular TypeScript rebuild

- First rebuild of the original single-file application using TypeScript and Vite.
- Preserved local-first file processing and four initial workflows.

## 2026-12-23 — Four-stage consolidation

- Consolidated the previous detailed work sequence into four larger milestones without reducing the 38-requirement scope or acceptance gates.
- Grouped source restoration with the native security substrate; Output Broker with journal/recovery and core file operations; archive engines with conversions; and UI/device integrations with final release qualification.
- Added `docs/desktop/architecture/FOUR_STAGE_ROADMAP.md` and aligned project status and next checkpoint.
- Current source-restoration checkpoint remains valid; consolidated Stage 1 is open pending Windows destination-security build and runtime evidence.

## 2026-12-23 — Consolidated Stage 1 progress: persistent selection cursor

- Added persistent `localStorage` backing for the shared BigInt selection cursor in Browser/Tauri WebView contexts.
- Selection numbers are reserved by persisting the next cursor before a value is returned; failed writes reject allocation instead of silently falling back to an in-memory value.
- Added fail-closed validation for malformed persisted cursor values and explicit exhaustion handling at the signed SQLite i64 ceiling.
- Extended selection-order tests for reload recovery, shared-storage refresh, write failure, malformed persisted state and overflow.
- F-09 remains PARTIAL: native multi-file/multi-root selection and restoring selected items across restarts are still open; Vitest and Tauri runtime could not be run in this environment.
- Standalone module typecheck and deterministic Node runtime harness passed. Full project static audits are recorded in the current verification evidence after this change.


## 2026-12-23 — F-09 add-event ordering and audit-matrix integrity

- Fixed the malformed F-06 row in `REQUIREMENTS_38_CURRENT.csv`; added `verify_project_records.py` to validate all 38 requirement rows, all 87 finding rows, evidence paths, pinned toolchains and byte-identical original visual references.
- Reworked the selection cursor to reserve contiguous ranges under the Web Locks exclusive lock when available, while persisting the next cursor before returning any sequence value. Storage failure, malformed/rolled-back state and signed-i64 exhaustion fail closed.
- Image, archive-file, explicit-folder and merge inputs reserve their sequence at the original add event before asynchronous preparation. Merge worker messages carry the reserved root sequence; entries imported from one ZIP retain a stable sub-index.
- Updated source-level feature checks and independent Node smoke coverage for concurrent reservation by two simulated contexts and continuation after reload.
- Added the record-integrity audit to the desktop static verification scripts and CI workflows.
- F-09 remains PARTIAL: native multi-file/multi-root picker sessions, durable selected-item restoration and actual Tauri WebView/Windows validation are not complete.

## 2026-12-23 — Selection cursor API hardening

- Restricted synchronous cursor mutation to in-memory single-instance mode. Persistent cursor reservation and historical-value observation now require the Web Locks-protected asynchronous APIs.
- Persistent mode fails closed when Web Locks is unavailable; no single-context fallback can silently permit duplicate numbers across windows.
- Capped a root add batch at 150 (the maximum existing workflow limit), and constructs the bounded reservation array before committing the next cursor.
- Added independent runtime smoke checks for persistent observation, unsafe synchronous API rejection, bounded batch rejection, and fail-closed storage/lock behavior.

### Stage 1 — serialize verified Windows file reads

- Serialized `VerifiedFile::read_at` around Windows `seek_read`, whose implementation updates the shared file cursor. The wrapper no longer exposes the underlying raw `File` accessor, preventing callers from bypassing the guard.
- Updated SHA-256 and directory-broker test usage to the explicit-offset API and added a 12-worker concurrent-read regression test. Rust compilation and Windows execution remain pending in the Windows acceptance workflow.

- Strengthened the Windows cache ACL acceptance gate to reject a broad principal as the directory owner in addition to write-capable inherited or explicit ACEs. The check remains DACL evidence on an elevated hosted runner, not proof of standard-user behavior.


## 2026-12-23 — Stage 4 simple-work: accessibility, theme contrast and responsive UI

- Added `scripts/check-theme-contrast.mjs` and wired it into `npm run verify` and all CI/release workflows. It checks 102 foreground/background pairs across all three themes and enforces a 4.5:1 WCAG AA normal-text threshold.
- Added `scripts/test-theme-contrast.mjs`, a negative-path regression that injects an intentionally under-threshold Warm Sand token into a temporary stylesheet and proves the production checker rejects it; wired into verify and every CI/release workflow.
- Corrected Warm Sand muted/accent/accent-strong/success/warning colors and improved Obsidian muted text contrast after the automated audit identified sub-AA combinations.
- Expanded accessibility E2E coverage to every panel including SHA-256, tab/tabpanel relationships, arrow wrapping, Home/End keyboard navigation, one-selected-tab semantics, theme persistence, skip-link operation and accessible progressbar ranges.
- Added explicit `aria-valuemin`/`aria-valuemax` to the SHA-256 indeterminate progressbar and strengthened forced-colors focus outlines.
- Added a compact header rule for 320–360 px viewports and expanded responsive E2E widths to 320/360/375/440 px.
- Playwright/browser and physical assistive-technology checks remain NOT RUN in this environment; Stage 4 original acceptance remains open and platform integrations remain deferred.


## 2026-12-23 — Final complex stage 5: Output Broker journal hardening

- Recovery now quarantines a missing zero-byte output if the journal had already persisted a full output digest or final file identity; only a genuinely never-created zero-byte operation can be finalized without output. Added two Rust unit tests (authored, NOT RUN without Rust/Cargo).
- The SQLite state-machine trigger now rejects `published` while staging cleanup is still pending. Final identity and cleanup completion must be committed together.
- Added `PRAGMA foreign_key_check` to Rust journal verification. The independent Python regression deliberately inserts an orphan with foreign-key enforcement disabled, demonstrates that `quick_check(1)` misses it, and confirms `foreign_key_check` detects it.
- `python scripts/test_operation_journal.py`: 22 PASS / 0 FAIL. This is independent SQL/schema evidence, not Rust/rusqlite or Windows filesystem qualification.
- Output Broker remains unregistered and no Desktop output writer is enabled. Secure journal placement/VFS, Windows handle-relative executor, no-replace publication, recovery I/O, and target-platform gates remain open.

## 2026-12-23 — Stage 5 consolidated complex work: durable journal checkpoint integrity

- Tightened `OperationJournal::record_checkpoint` so the durable byte offset must strictly advance; duplicate offsets cannot rewrite the recorded prefix digest.
- Strengthened the SQLite mutation trigger in both directions: changing the digest without advancing the offset is rejected, and advancing the offset without changing the digest is also rejected. The checkpoint offset and prefix SHA-256 are one atomic protocol fact.
- Added a Rust regression test for duplicate offsets and stale digest on a later offset. It is authored but NOT RUN because Rust/Cargo is unavailable.
- Expanded the actual SQLite regression suite to **22 passing tests**, including a direct test of the two-sided checkpoint invariant and a foreign-key orphan test (`PRAGMA foreign_key_check`; `quick_check` alone does not detect all referential violations).
- Wired the Python/SQLite journal suite into `npm run verify`, desktop static aliases, Linux CI, lock-preparation CI and Windows CI.
- Expanded the integrated source audit to assert the checkpoint API/SQL invariants and test/CI wiring.
- The operation journal remains scaffolding only: no secure Windows SQLite VFS/handle-relative database open, native filesystem recovery executor, production Tauri integration or Output Broker writer is enabled. Desktop output remains read-only.


## 2026-12-23 — Stage 5 recovery-proof isolation and audit refresh

- Expanded zero-byte recovery tests so persisted staging identity, full output SHA-256 and final identity are tested independently; only the never-created/no-proof case may finalize without an output object. Rust tests are authored and NOT RUN without Cargo.
- Re-ran the independent SQLite operation-journal suite: 23 PASS / 0 FAIL; processing core 22 assertions PASS; ZIP 78 assertions plus 1,024 deterministic mutations PASS; theme contrast 102 pairs plus negative-path PASS; SBOM-path regression PASS.
- Regenerated and verified the 282-file manifest. Integrated static source audit: 408 PASS / 0 FAIL / 2 NOT RUN.
- No production Output Broker writer is enabled. Rust, Windows, Android and full release runtime gates remain open.


## 2026-12-23 — Stage 5: recovery ambiguity and journal schema integrity

- Recovery planner now quarantines missing staging objects after `temp_created`/`writing` and a missing zero-byte staging object in `recovery_required` when a temp identity was already persisted. Added Rust unit tests; AUTHORED / NOT RUN without rustc/Cargo.
- Operation-journal verification now compares all application-owned `sqlite_master` tables, indexes and triggers against an in-memory database built from the embedded schema. This detects schema-object tampering even if the stored schema source fingerprint is unchanged. Rust unit test authored; NOT RUN without Cargo.
- Replaced journal-open `PRAGMA quick_check(1)` with full `PRAGMA integrity_check(1)` because quick_check skips UNIQUE and index/table consistency checks; kept `foreign_key_check` as a separate validation. Startup cost must be measured after a journal retention/size policy is defined.
- Extended the Python SQLite regression suite to 23 PASS / 0 FAIL, including schema-object tampering and explicit staging-name immutability coverage.
- Desktop output remains read-only. Path-based SQLite constructors, lack of handle-relative executor, and unrun Windows/Rust gates continue to block production integration.


## 2026-12-23 — Stage 5 final complex checkpoint: journal schema and recovery verification

- `OperationJournal` now compares every application-owned SQLite table/index/trigger definition in the live `sqlite_master` catalogue against a fresh in-memory database created from the embedded schema. The stored SHA-256 schema fingerprint alone is not treated as proof that triggers/indexes remain intact. A Rust negative test for modified-trigger reopen behavior is authored but NOT RUN without Cargo.
- Journal open verification now executes full `PRAGMA integrity_check(1)` to include UNIQUE and index/table consistency checks, then separately executes `PRAGMA foreign_key_check` because neither quick nor full integrity checks validate foreign-key relationships. Profile the full check after defining a journal-retention cap.
- The independent Python/SQLite suite reports **23 PASS / 0 FAIL**. It includes a schema-object tampering comparison test, explicit staging-name immutability coverage, checkpoint offset/digest pair invariants and crash/transaction tests.
- `npm run verify` was executed: processing core, ZIP (including 1,024 deterministic mutations), operation journal, positive/negative theme contrast and manifest checks passed; the command then stopped at `format:check` because Biome is missing (`exit 127`).
- Integrated audit: **408 PASS / 0 FAIL / 2 NOT RUN**; project records 67 PASS; feature source audit 79 PASS. Rust compile/tests, Windows/Android runtime and production filesystem recovery remain NOT RUN/BLOCKED. Desktop output remains read-only.
