# Phase 01 — Verification record

Date: 2026-12-21
Status: corrective static audit completed; native compilation and runtime checks pending on Windows.

## Checks performed in the generation environment

The corrective audit additionally checked portable case-collision handling, ZIP Extended Timestamp usage, cancellation checks before publication, symlink rejection for hashing, and rollback behavior in the apply script by source inspection. These source-level checks are not a substitute for Rust execution.

| Check | Result | Evidence / limitation |
|---|---|---|
| `src-tauri/tauri.conf.json` JSON parse | PASS | Parsed with Python `json` |
| `src-tauri/capabilities/main.json` JSON parse | PASS | Parsed with Python `json` |
| `package.desktop-addon.json` JSON parse | PASS | Parsed with Python `json` |
| `src-tauri/Cargo.toml` TOML parse | PASS | Parsed with Python `tomllib` |
| Required source and icon files present | PASS | Rechecked by `scripts/verify_package.py` |
| Static handoff package audit | PASS | `python scripts/verify_package.py`; excludes compile/runtime semantics |
| PNG/ICO assets readable | PASS | Binary format checks and SHA-256 inventory |
| Rust format/check/test | NOT RUN | `rustc` and `cargo` are not installed in the generation environment |
| Node/npm project checks | NOT RUN | Available Node is v22.16.0 and npm is 10.9.2; existing project requires Node >=24 and npm >=11 |
| PowerShell script execution | NOT RUN | PowerShell is not installed in the generation environment |
| Tauri WebView launch / Windows installers | NOT RUN | Requires Windows + MSVC build tools + WebView2 runtime |

## Important interpretation

A successful JSON/TOML parse proves only that these configuration files are syntactically valid. It does not prove that the Rust crate compiles, that Tauri can launch the WebView, or that the Windows installer works. The current source code is an implementation candidate until the local acceptance gates pass.

## Required Windows acceptance commands

Before the first compile, generate and commit `Cargo.lock` on the target toolchain. Do not hand-author a lockfile.

Run in the existing FileForge repository after applying the package:

```powershell
node --version
npm --version
rustc --version
cargo --version
npm install
npm run format
npm run manifest:write
npm run check
npm run build
cargo fmt --manifest-path .\src-tauri\Cargo.toml -- --check
cargo check --manifest-path .\src-tauri\Cargo.toml
cargo test --manifest-path .\src-tauri\Cargo.toml
npm run desktop:dev
```

Then manually verify native file/folder dialogs, cancellation, progress reporting, ZIP extraction through 7-Zip and Windows Explorer, no-overwrite behavior, SHA-256 equality, timestamp preservation, disk-full handling, and Windows installer generation (`npm run desktop:build`). Do not mark the desktop phase as production-ready until these gates pass.
