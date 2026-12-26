# Mandatory Windows release gates

These gates are not optional and cannot be substituted with source assertions or Linux/Python tests. Run them on a clean Windows 11 x64 machine with both standard-user and elevated accounts. The hosted GitHub Windows runner executes as an administrator with UAC disabled; its ACL inspection is useful evidence but does not replace the standard-user account tests.

## Toolchain

- Node.js `24.22.3`
- npm `11.19.1`
- Rust `1.92.0` and `x86_64-pc-windows-msvc`
- Visual Studio Build Tools/MSVC linker and Windows SDK resource compiler
- WebView2 runtime
- A reviewed `package-lock.json` for the exact upstream revision and a generated `src-tauri/Cargo.lock`

## Automated gates

1. `npm ci --no-audit --no-fund`
2. `npm run manifest:check`
3. `npm run format:check`
4. `npm run lint`
5. `npm run typecheck`
6. `npm test`
7. `npm run build`
8. browser Playwright E2E (Chromium, Firefox, WebKit and the project-defined mobile profiles)
9. `npm audit --audit-level=low`
10. `npm run sbom -- <path outside repository>`
11. `cargo fmt --check`
12. `cargo metadata --locked`
13. `cargo check --locked --target x86_64-pc-windows-msvc`
14. `cargo test --locked --target x86_64-pc-windows-msvc`
15. Clippy with warnings denied
16. `cargo audit` and `cargo deny`
17. Tauri dev launch and production packaging
18. Built Desktop HTML CSP validation and clean-tree/manifest validation
19. Windows regression tests for directory-junction rejection, ADS/path-component rejection, parent traversal and UNC namespace rejection

The repository-provided `docs/desktop/AUDIT/WINDOWS_VALIDATION.ps1` is the canonical orchestrator. Run it from a clean checkout after the lockfiles are approved. Preserve complete command logs, exit codes, toolchain versions, test reports, SBOM and package hashes.

## Manual/native matrix

- Automated hosted-runner matrix: C: must report NTFS and D: must report ReFS; the Rust test suite runs with `TEMP`/`TMP` redirected to each filesystem. The Windows 2025 runner image changed D: to ReFS from November 30, 2026, so both filesystems can be covered in this lane when the image contract holds. See the [runner-image filesystem change](https://github.com/actions/runner-images/issues/15315).
- Separately qualify exFAT, FAT32, MTP and removable media when hardware/volumes are provisioned; absence of these volumes is not treated as a pass.
- Standard-user LocalAppData/cache creation, ACL inheritance, redirected/profile paths and cache-root reparse attempts.
- Symlinks, junctions, mount points, reparse tags, hard links and namespace-root edge cases including SUBST. The automated Windows test suite now includes directory-junction rejection plus ADS, parent-traversal and UNC rejection cases, as well as deterministic concurrent reads through the serialized `VerifiedFile::read_at` API. The cache-bootstrap code path is exercised on both filesystems, and the NTFS lane additionally checks that the directory owner is not Everyone, BUILTIN\Users or Authenticated Users and rejects write/delete/permission-change/ownership ACEs for those broad principals. Because the hosted runner is administrative, standard-user LocalAppData/cache creation remains a separate manual gate and must be run under a non-administrator account. These checks still require execution on Windows.
- Locked files, concurrent write/delete sharing, access-denied descendants and root-scan failure handling.
- Zero-byte, sparse, multi-gigabyte and >4 GiB files; maximum-width and maximum-depth directories; very wide fan-out.
- Disk-full and low-space behavior during manifest scan, staging, data flush, journal update and atomic publish.
- Hash correctness against an independent tool; source mutation while hashing; cancellation before/during/after reads; window close and app shutdown races.
- Process termination at every Output Broker transaction boundary; restart recovery, orphan cleanup and no partial final files.
- Reparse-point swap and parent-handle identity race tests under concurrent filesystem mutation.
- Long-running stress tests with memory, handle, disk and thread counts measured.

## Release rule

Do not enable any copy, move, extract-to-folder, archive creation-to-disk or other Desktop output mutation until Output Broker, durable journal/recovery and the full Windows gates above pass. `cargo check` alone is not sufficient. A passing static script alone is not sufficient.
