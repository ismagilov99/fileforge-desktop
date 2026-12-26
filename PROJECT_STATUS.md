# FileForge Desktop — current project status

**Version baseline:** FileForge 5.5.2 source restored and integrated with a Tauri v2 / Rust Windows security candidate.  
**Execution stage:** **Stage 5/5 — consolidated final complex stage (IN PROGRESS).**  
**Delivery rule:** exactly three artifacts per substantial checkpoint: full project ZIP, complete Markdown source bundle, and a standalone ZIP of the detailed remaining-complex-work backlog.  
**Release state:** not production-ready; no original requirement is fully VERIFIED for Windows Desktop.

## Current execution state

The simple, locally verifiable slices of Stages 1–4 have been advanced. Their original acceptance gates were not closed. Stage 5 consolidates the deferred architecture-heavy and target-platform-dependent work from all four stages. Work must proceed in dependency order: native security substrate → safe Output Broker and durable recovery → processing writers → UI/integrations/release.

### Stage 5 checkpoint implemented in source

- Added a SQLite-backed operation-journal foundation with a strict state machine, append-only events, schema identity/fingerprint, live sqlite_master definition comparison, full integrity/durability PRAGMAs, identity-bound staging records, cancellation/cleanup states and a pure recovery planner. The journal is **not wired to a production Tauri command** and its path-based SQLite open remains scaffolding only.
- Tightened durable checkpoint semantics. `record_checkpoint` requires a strictly advancing byte offset. The SQL mutation trigger rejects digest replacement at a fixed offset **and** rejects advancing the offset while retaining the previous digest. Offset and prefix SHA-256 now move as one protocol fact.
- Added Rust regression coverage for repeated offsets, stale digest on offset advance and rejection of altered sqlite_master definitions with an unchanged stored fingerprint. These Rust tests are authored but NOT RUN because Rust/Cargo is unavailable.
- Added the independent SQLite regression suite with real SQLite schema/trigger execution, transaction/crash tests, foreign-key orphan detection, schema-object tampering detection and checkpoint immutability. **23 tests PASS** locally.
- Hardened recovery decision logic: missing staging/final artifacts after persisted creation or verification evidence are quarantined; `TempCreated`/`Writing` disappearance and `RecoveryRequired` zero-byte staging loss are covered by authored Rust tests (NOT RUN).
- Wired the independent suite into `npm run verify`, the desktop static verification aliases and Linux, lock-preparation and Windows CI workflows.
- Extended the integrated source auditor to check the Rust API, SQL checkpoint constraints, regression test presence, package script and CI wiring.
- No production writer, Output Broker Tauri command or output UI has been enabled. Desktop remains read-only.

## Original stages and acceptance state

1. **Foundation + native security substrate:** simple source/automation hardening advanced; original acceptance OPEN. Native multi-root selection and durable restoration, cache privacy/crash scavenging, navigation trust boundary, complete Windows filesystem/ACL/security matrix and runtime proof remain unresolved.
2. **Transactional output + core operations:** simple browser filename/progress/read-only contract work advanced; original acceptance OPEN. Output Broker, handle-relative writer, durable journal integration, Copy/Move, archive creation/extraction, atomic publication, disk-full and crash recovery remain unresolved.
3. **Processing engines + formats:** simple text/CRC and ZIP parser/extractor regression slice advanced; original acceptance OPEN. ZIP64 writing, encryption, multi-volume, 7z/TAR, archive rewrite/merge, EXIF/lossless media, audio/video remux, independent interoperability and fuzz acceptance remain unresolved.
4. **UI + integrations + release:** simple accessibility/theme/contrast/responsive safeguards advanced; original acceptance OPEN. Full native UI wiring, LocalSend, Windows COM Virtual Files, Android SAF, device/assistive-technology tests, installer/signing and release qualification remain unresolved.
5. **Consolidated final complex stage:** IN PROGRESS. Only implement and claim what is supported by code and reproducible evidence. Platform-dependent work without its actual toolchain/device remains NOT RUN, not PASS.

## Previous reproduced local verification — one-pass closeout before visual polish

- Project records: **67 PASS / 0 FAIL** (`python scripts/verify_project_records.py`).
- Integrated static audit: **412 PASS / 0 FAIL / 2 NOT RUN** (`python scripts/verify_integrated.py`). The two NOT RUN items are built Desktop CSP output (no `dist-desktop/`) and Cargo metadata/lockfile (no Cargo toolchain/`Cargo.lock`).
- Feature source audit: **79 PASS / 0 FAIL** (`python scripts/verify_features.py`).
- SQLite schema audit: PASS; pure-module runtime smoke: PASS.
- Independent SQLite operation journal: **23 PASS / 0 FAIL** (`python scripts/test_operation_journal.py -v`). This is host SQLite SQL/trigger/transaction coverage, not rusqlite or Windows filesystem execution.
- Processing core: **22 assertions PASS**; ZIP parser/extractor: **78 assertions PASS + 1,024 deterministic mutations** (not coverage-guided fuzzing).
- Theme contrast: **102 pairs PASS**; contrast negative-path regression: PASS; SBOM path regression: PASS.
- The final source manifest contains **286 managed files** and was regenerated and rechecked after all closeout edits.
- `scripts/verify_handoff.py` was added. It independently checks exact manifest inventory/hashes, original image fingerprints, project ZIP CRC and byte parity, full-source bundle reproducibility, embedded backlog checksums, and standalone backlog ZIP parity.
- `npm run verify` remains incomplete: its dependency-free stages passed through manifest verification, then `format:check` stopped because Biome is missing (`exit 127`). Biome lint/format, TypeScript semantic typecheck, Vitest, Vite builds, built CSP, Playwright, npm audit and SBOM dependency resolution are not claimed as run.
- The detailed one-pass result and remaining work are in `docs/desktop/AUDIT/FINAL_ONE_PASS_CLOSEOUT_2026-12-23.md`.



## Latest visual and handoff checkpoint — 2026-12-23

- Current result: Orbital-inspired desktop shell, left five-tool rail, responsive horizontal mobile navigation, a Desktop-only read-only folder manifest with depth indentation/pagination, and a header folder command that uses the same native picker. It is not a full expandable tree or breadcrumb system.
- Original reference 03 was checked against the actual template/CSS. The UI is **not pixel-identical**. The functional right archive inspector, media preview strip, full task queue/throughput/ETA, LocalSend and complete folder navigation remain open. No nonfunctional decorative controls were added.
- The app identity follows the dedicated image-04 refractive F logo. Master icon, Tauri multi-resolution PNG/ICO, browser favicon, Apple touch icon and 128px UI derivative pass static lineage/dimension checks. Windows taskbar/titlebar/installer icon rendering remains NOT VERIFIED.
- `scripts/verify_visual_assets.py`: **30 PASS**. Five modified TypeScript files pass syntax parsing; `src/ui/tabs.ts` passes isolated strict TypeScript checking with DOM.Iterable; `src/style.css` parses with PostCSS. Browser render, full typecheck and Playwright are not run.
- Latest regenerated static audits: project records **67 PASS / 0 FAIL**; feature source audit **79 PASS / 0 FAIL**; integrated audit **412 PASS / 0 FAIL / 2 NOT RUN**. The two NOT RUN gates are built Desktop CSP output (no `dist-desktop/`) and Cargo metadata/lockfile (no Cargo toolchain/`Cargo.lock`).
- Latest handoff: **286 managed manifest files**, **287 project ZIP entries**, four original references pass SHA-256/size checks, **66** embedded backlog files protected by `SHA256SUMS.txt`, **67** standalone backlog ZIP entries, and full-source Markdown has 272 text files plus 15 binary/oversized entries. All three artifacts pass CRC and byte-parity verification.
- `05_QUICK_REFERENCE/` is now an index to canonical documents rather than a second copy of ten byte-identical audit files. Historical records, original references and disabled legacy code remain preserved.
- `scripts/package_handoff.py` and `scripts/verify_handoff.py` generate and independently verify the three artifacts with lexical ZIP order, fixed timestamps, preserved file modes, manifest/SHA checks and source regeneration parity.
## Environment and honest verification limits

The current Linux authoring environment has Node.js `22.16.0`, npm `10.9.2`, Python `3.13.5` and SQLite `3.46.1`. The project pins Node `24.22.3`, npm `11.19.1` and Rust `1.92.0`. There is no `node_modules/`, `package-lock.json`, `Cargo.lock`, Rust/Cargo/rustfmt, PowerShell, MSVC/Windows SDK, Windows/WebView2 runtime, Android SDK or physical Android device. npm registry access failed with DNS `EAI_AGAIN`, so dependency and toolchain downloads were not available during this pass.

The full `npm run verify` command was executed: its processing, ZIP, 23-test operation-journal, contrast-positive/negative and 286-file manifest steps passed, then `npm run format:check` stopped with `biome: not found` (exit 127). Therefore full Biome format/lint, canonical TypeScript typecheck, Vitest, Vite Web/Desktop build, built-CSP verification, Playwright rendering/E2E, Cargo fmt/check/test/Clippy/Miri, Windows NTFS/ReFS/ACL/TOCTOU/reparse/race/power-loss tests, COM Virtual Files, Android SAF and installer/signing tests are not claimed as executed. Latest parser-only checks: TypeScript **63 files**, JavaScript **9 files**, Python AST **7 files**, JSON **6 files**, TOML **6 files** and YAML **5 files**; all parsed without syntax errors. Separate attempts: full typecheck exited 2 on missing `@types/node`, `vite/client` and `vitest/globals`; `npm test -- --run` exited 127 (`vitest` not found); Web build exited 2 at typecheck; Desktop Vite build exited 127 (`vite` not found); Cargo tests exited 127 (`cargo` not found). SBOM path regression passed when run separately. These are not build/type/runtime acceptance. Any CI workflow added for those gates is a future executable gate, not evidence that the gate passed.

## Requirement/finding state

The last evidence-confirmed 38-row matrix remains **21 PARTIAL / 16 NOT IMPLEMENTED / 1 NOT VERIFIED**. The operation-journal metadata foundation does not complete requirement 15 or any output-writing requirement; no row is promoted on that basis. Recalculate the matrix from `docs/desktop/AUDIT/REQUIREMENTS_38_CURRENT.csv` at the next checkpoint. Preserve F-01…F-87 identities. Original detailed wording remains unavailable for **F-15, F-75, F-76, F-77 and F-79**; do not infer or invent their content.

## Mandatory safety boundary

- Desktop output mutations remain disabled.
- `OperationJournal::create_new/open_existing` are path-based scaffolding. `SQLITE_OPEN_NOFOLLOW` protects the DB filename but does not secure parent-directory ancestors or close create-then-open races; SQLite rollback-journal sidecars also need a safe location/open strategy. Do not wire these constructors into a production Output Broker until a private app-data directory, owner/DACL/ancestor verification and a safe handle-relative/custom-VFS strategy for DB and sidecars exist.
- The pure recovery planner is not a filesystem recovery executor.
- No `std::fs` or path-based fallback may be used for native writes after a handle-relative security failure.
- Do not use `exists()`-then-rename for no-clobber publication or delete temporary files by name/prefix without identity verification.
- No new native output authority until Stage 1 and Stage 2 target-Windows gates pass.

## Canonical workspace and handoff

The canonical source tree is this repository. `docs/desktop/complex-backlog/` is the authoritative embedded copy of the complete complex backlog. The standalone backlog ZIP must be generated from that directory. The full Markdown bundle embeds every UTF-8 text file and indexes binary assets by exact size/SHA-256; the main ZIP preserves all original binary bytes, provenance, tests, docs and manifest. Run `python scripts/verify_handoff.py --project-zip ... --source-bundle ... --backlog-zip ...` before delivery; it validates exact byte parity of all three artifacts.


## Visual shell and icon-polish supplement — 2026-12-23

The original `03_Orbital.webp` was reopened and compared against the actual template/CSS. The previous narrow single-column UI with horizontal tabs was not layout-equivalent. The desktop shell now has a full-width app header and left navigation rail for the five existing tools; compact screens use a horizontal scrollable tab strip. The ARIA orientation and keyboard arrows change with the layout. Orbital spacing, nav active state and dark-navy/cyan/gold treatment were refined. No unimplemented screenshot features were added as fake controls.

The 1024×1024 master icon is preserved byte-for-byte and remains the source for Tauri/browser identities. The header now loads the exact 128×128 Tauri derivative instead of the full 1024px master; browser ICO, 32px favicon and 180px Apple touch icon were added. `scripts/verify_visual_assets.py` validates PNG dimensions, ICO entries/ranges, master/derivative identity, HTML icon wiring and workspace structure. It is included in `npm run verify`, desktop static checks, Linux/Windows CI and the handoff verifier.

**Visual status:** materially closer to image 03, but not pixel-identical. The real folder-tree workspace, right archive inspector, media preview workbench, operation queue with real byte throughput/ETA, LocalSend and bottom status strip remain incomplete. The small emblem drawn inside image 03 also differs visually from the dedicated image-04 logo artwork; app/browser/Tauri identities intentionally follow image 04. See `docs/desktop/AUDIT/VISUAL_POLISH_CHECKPOINT_2026-12-23.md` and `VISUAL_ASSET_PROVENANCE.md`. The visual change does not close any Desktop requirement or alter the 21 PARTIAL / 16 NOT IMPLEMENTED / 1 NOT VERIFIED evidence state.
