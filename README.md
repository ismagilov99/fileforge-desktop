# FileForge 5.5.2

FileForge is a local-first file utility with a browser implementation and a Windows/Tauri desktop candidate. The project is currently in **Stage 5/5 — IN PROGRESS**. The browser profile has functional processing flows; the desktop candidate is intentionally read-only until its native write and recovery security gates pass.

## Product profiles

### Web profile

The browser profile processes selected data locally in the browser and uses browser downloads for output. It includes image conversion, text export, ZIP creation and ZIP inspection/verification, and text-file merging. Input limits, supported formats, cancellation behavior and export constraints are defined in `src/core/config.ts` and described in the UI.

### Windows Desktop candidate

The Tauri v2 candidate currently provides native input selection, protected directory discovery, native SHA-256, and read-only ZIP catalog/CRC inspection. Creating, extracting, copying, moving or publishing output files through native Desktop commands is **disabled**. Do not remove the read-only gate or restore handlers from `src-tauri/legacy_disabled/` until the Windows security substrate, Output Broker, durable recovery executor and target-platform acceptance tests are complete.

## Visual identity

The original, unmodified user-provided references are preserved in `public/visual-references/`:

- `01_Warm_Sand.webp` — Warm Sand theme.
- `02_Obsidian.webp` — Obsidian theme.
- `03_Orbital.webp` — Orbital desktop workspace reference.
- `04_FileForge_Orbital_Refractive_Catalyst_Logo.webp` — application logo concept.

The application offers Orbital, Warm Sand and Obsidian palettes. Its workspace shell now uses desktop-oriented navigation and a full-width application header inspired by the Orbital reference. This is **not yet pixel-identical** to that reference: folder-tree navigation, the right-hand archive inspector, media thumbnail workspace, operation queue/throughput display and LAN transfer UI are not fully implemented and are not represented by fake controls.

In Windows Desktop, the left rail also exposes the existing read-only native directory manifest with depth indentation and paginated loading; the top-bar “Открыть папку” action invokes the same native picker. This is not yet a full expandable tree with folder navigation/breadcrumb state. The Web profile hides these native-only controls.

The master 1024×1024 application icon is kept at `public/assets/fileforge-icon.png` and `src-tauri/icons/icon.png`. Tauri icon variants, browser favicon assets, the 180×180 touch icon and the optimized 128×128 UI mark are derived from that same artwork. `docs/desktop/AUDIT/VISUAL_ASSET_PROVENANCE.md` records their paths and validation rules.

## Desktop security boundary

The destination-folder picker and directory grants are not write authority. The SQLite operation journal and recovery planner are foundations only: the journal is not safely connected to a production Tauri command, and the planner is not a filesystem recovery executor. In particular, path-based SQLite construction, ancestor races, sidecar handling, handle-relative publication and identity-checked cleanup are not production accepted.

Never add a path-based fallback after a secure handle-relative operation fails. Never use `exists()` followed by rename as a no-clobber guarantee. Never delete staging artifacts by name or prefix without identity verification. Desktop output mutations remain disabled until the security and crash-recovery acceptance gates pass on Windows.

## Build prerequisites and lockfiles

The repository pins Node.js `24.22.3`, npm `11.19.1` and Rust `1.92.0` (`.nvmrc`, `.npmrc`, `src-tauri/rust-toolchain.toml`). Desktop release builds additionally require the Windows MSVC toolchain, Windows SDK and WebView2 runtime. The current source handoff does not contain `package-lock.json` or `Cargo.lock`; do not claim clean reproducible dependency installation or a locked Rust build until those lockfiles are generated/recovered, reviewed and committed in the pinned environment.

## Commands

- `npm run dev` — browser development server.
- `npm run check` — formatting, lint, typecheck and Vitest suite.
- `npm run build` — browser build and production CSP verification.
- `npm run test:visual-assets` — verify browser/Tauri icon lineage, image dimensions, favicon wiring and desktop workspace structure.
- `npm run package:handoff` — generate the three sorted, checksum-verified delivery artifacts in the parent directory.
- `npm run check:theme-contrast` — check text/token contrast across the three themes.
- `npm run test:theme-contrast` — verify low-contrast rejection.
- `npm run desktop:vite-dev` / `npm run desktop:vite-build` — Desktop frontend only.
- `npm run desktop:dev` / `npm run desktop:build` — Tauri commands; require the pinned toolchains and reviewed lockfiles.
- `npm run verify:desktop-static` — dependency-free source, architecture and SQLite static/regression checks.

A successful static audit is not a substitute for TypeScript/Vite compilation, Rust compilation, Windows runtime testing, filesystem race tests, installer validation or release signing.

## Repository map

- `src/` — TypeScript UI, browser processing engines, workers and native bridge.
- `src-tauri/` — Tauri v2 / Rust security candidate and native commands.
- `tests/`, `e2e/` — unit and browser end-to-end tests.
- `scripts/` — deterministic source, visual, security and handoff verification tools.
- `docs/desktop/AUDIT/` — current findings, evidence, package layout and acceptance gates.
- `docs/desktop/architecture/` — architecture decisions and design contracts.
- `docs/desktop/complex-backlog/` — authoritative consolidated backlog for the remaining work from all stages.
- `public/visual-references/` — original visual references, preserved byte-for-byte.

## Handoff artifacts

Each substantial checkpoint is delivered as exactly three separate files:

1. `FileForge_Desktop_CURRENT.zip` — canonical source tree, tests, docs, original binary assets, manifest and embedded complex backlog.
2. `FileForge_Desktop_FULL_SOURCE.md` — generated full text-source bundle; binary assets are listed by exact size and SHA-256.
3. `FileForge_Complex_Backlog.zip` — standalone copy of the complete complex backlog.

The source bundle is a separate handoff artifact; it is not duplicated inside the project ZIP. `docs/desktop/AUDIT/HANDOFF_PACKAGE_LAYOUT.md` documents the canonical layout, exclusions, deterministic ordering and verification procedure. Run `python scripts/verify_handoff.py --project-zip ... --source-bundle ... --backlog-zip ...` before delivery to verify manifest hashes, archive CRC, source regeneration parity, original asset fingerprints and backlog parity.
