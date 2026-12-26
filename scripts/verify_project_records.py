#!/usr/bin/env python3
"""Validate requirement/finding records and preserved first-party visual assets."""
from __future__ import annotations

import csv
import json
import re
import sys
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PASS = 0
FAIL = 0


def check(condition: bool, message: str) -> None:
    global PASS, FAIL
    if condition:
        PASS += 1
    else:
        FAIL += 1
        print(f"FAIL: {message}")


def read_csv(path: Path, delimiter: str) -> list[list[str]]:
    with path.open('r', encoding='utf-8-sig', newline='') as stream:
        return list(csv.reader(stream, delimiter=delimiter, strict=True))


def main() -> int:
    current_path = ROOT / 'docs/desktop/AUDIT/REQUIREMENTS_38_CURRENT.csv'
    current = read_csv(current_path, ';')
    header = current[0]
    check(header == ['ID', 'Требование', 'Текущий статус', 'Web profile', 'Desktop candidate', 'Подтверждение', 'Остаток'],
          'current requirements CSV header must have the canonical 7 columns')
    check(len(current) == 39, 'current requirements CSV must contain exactly 38 requirements')
    check(all(len(row) == 7 for row in current), 'every current requirements row must have exactly 7 columns')
    ids = [row[0] for row in current[1:] if row]
    check(ids == [str(index) for index in range(1, 39)], 'current requirement IDs must be unique and ordered 1..38')
    if len(current) > 6 and len(current[6]) == 7:
        check('Web Locks' in current[6][3] and 'directory' in current[6][3].lower(), 'F-06 current evidence must describe add-event batch ordering and Web Locks limits')
    sequence_source = (ROOT / 'src/core/selection-order.ts').read_text(encoding='utf-8')
    check('MAX_SELECTION_BATCH_SIZE = 300' in sequence_source and 'observeAsync' in sequence_source, 'persistent sequence allocator must bound combined file/folder events and use lock-protected observation')
    directory_source = (ROOT / 'src/core/directory-selection.ts').read_text(encoding='utf-8')
    check('webkitRelativePath' in directory_source and 'MAX_RELATIVE_PATH_SEGMENTS' in directory_source and (ROOT / 'tests/directory-selection.test.ts').is_file(), 'directory tree selection must validate untrusted relative paths and retain regression tests')
    check('nextManyAsync(plan.events.length)' in (ROOT / 'src/ui/archive-tab.ts').read_text(encoding='utf-8'), 'directory folder/file events must reserve a single monotonic sequence range')

    valid_statuses = {'VERIFIED', 'PARTIAL', 'NOT IMPLEMENTED', 'NOT VERIFIED', 'BLOCKED / DISABLED'}
    statuses = Counter(row[2] for row in current[1:] if len(row) == 7)
    check(all(status in valid_statuses for status in statuses), 'current requirements contain an unknown status label')
    check(statuses == Counter({'PARTIAL': 21, 'NOT IMPLEMENTED': 16, 'NOT VERIFIED': 1}),
          f'current requirement status distribution changed unexpectedly: {dict(statuses)}')

    baseline = read_csv(ROOT / 'docs/desktop/AUDIT/REQUIREMENTS_38.csv', ';')
    check(len(baseline) == 39 and all(len(row) == 4 for row in baseline),
          'authoritative source requirements CSV must remain 38 rows × 4 columns')
    check([row[0] for row in baseline[1:]] == [str(index) for index in range(1, 39)],
          'authoritative requirement IDs must remain unique and ordered 1..38')

    findings = read_csv(ROOT / 'docs/desktop/AUDIT/FINDINGS_F01_F87_CURRENT.csv', ',')
    check(len(findings) == 88 and all(len(row) == 6 for row in findings),
          'current findings matrix must be 87 rows × 6 columns')
    finding_ids = [row[0] for row in findings[1:]]
    expected_findings = [f'F-{index:02d}' for index in range(1, 88)]
    check(finding_ids == expected_findings, 'current finding IDs must be unique and ordered F-01..F-87')
    f09 = next((row for row in findings[1:] if row and row[0] == 'F-09'), [])
    check(len(f09) == 6 and 'PARTIAL' in f09[2] and 'Web Locks' in f09[3], 'F-09 finding must reflect the current partial implementation without claiming completion')

    # Every explicitly referenced in-repository evidence path must exist.
    evidence_count = 0
    evidence_missing: list[str] = []
    for row in current[1:]:
        if len(row) != 7:
            continue
        for token in row[5].split(';'):
            candidate = token.strip().strip('`')
            if candidate.startswith(('src/', 'src-tauri/', 'docs/', 'tests/', 'scripts/')):
                evidence_count += 1
                if not (ROOT / candidate.rstrip('/')).exists():
                    evidence_missing.append(candidate)
    check(evidence_count > 0, 'requirements matrix must contain verifiable evidence references')
    check(not evidence_missing, f'missing evidence paths: {evidence_missing[:8]}')

    handoff = ROOT / 'docs/provenance/ORIGINAL_DESKTOP_HANDOFF_2026-12-22.zip'
    refs_dir = ROOT / 'public/visual-references'
    expected_images = [
        '01_Warm_Sand.webp',
        '02_Obsidian.webp',
        '03_Orbital.webp',
        '04_FileForge_Orbital_Refractive_Catalyst_Logo.webp',
    ]
    check(handoff.is_file(), 'preserved original handoff archive is missing')
    if handoff.is_file():
        with zipfile.ZipFile(handoff) as archive:
            names = set(archive.namelist())
            for name in expected_images:
                matches = [path for path in names if path.endswith('/' + name) or path == name]
                local = refs_dir / name
                check(local.is_file() and bool(matches), f'original visual reference missing: {name}')
                if local.is_file() and matches:
                    original_bytes = archive.read(matches[0])
                    check(local.read_bytes() == original_bytes, f'visual reference differs from preserved original: {name}')

    package = json.loads((ROOT / 'package.json').read_text(encoding='utf-8'))
    node_pin = (ROOT / '.nvmrc').read_text(encoding='utf-8').strip()
    node_engine = package.get('engines', {}).get('node', '')
    check(node_pin == '24.22.3' and node_engine == '>=24.22.3', 'Node pin and package engine must agree at 24.22.3')

    rust_toolchain = (ROOT / 'src-tauri/rust-toolchain.toml').read_text(encoding='utf-8')
    cargo_toml = (ROOT / 'src-tauri/Cargo.toml').read_text(encoding='utf-8')
    channel = re.search(r'^channel\s*=\s*"([^"]+)"', rust_toolchain, re.M)
    rust_version = re.search(r'^rust-version\s*=\s*"([^"]+)"', cargo_toml, re.M)
    def version_tuple(value: str) -> tuple[int, ...]:
        parts = [int(part) for part in value.split('.')]
        while len(parts) > 2 and parts[-1] == 0:
            parts.pop()
        return tuple(parts)

    check(bool(channel and rust_version
               and version_tuple(channel.group(1)) == version_tuple('1.92.0')
               and version_tuple(rust_version.group(1)) == version_tuple('1.92.0')),
          'Rust toolchain pin and Cargo rust-version must identify Rust 1.92')

    windows_validation = (ROOT / 'docs/desktop/AUDIT/WINDOWS_VALIDATION.ps1').read_text(encoding='utf-8')
    windows_workflow = (ROOT / '.github/workflows/windows-desktop.yml').read_text(encoding='utf-8')
    sbom_generator = (ROOT / 'scripts/generate-sbom.mjs').read_text(encoding='utf-8')
    sbom_path_test = (ROOT / 'scripts/test-sbom-path.mjs').read_text(encoding='utf-8')
    package_scripts = json.loads((ROOT / 'package.json').read_text(encoding='utf-8')).get('scripts', {})
    check("$node -ne 'v24.22.3'" in windows_validation and "$npm -ne '11.19.1'" in windows_validation,
          'Windows validation script enforces the exact pinned Node/npm releases')
    check(all(f"'{tool}'" in windows_validation for tool in ('cl.exe', 'link.exe', 'rc.exe')),
          'Windows validation script checks the MSVC compiler, linker and Windows resource compiler')
    check("@('run', 'sbom', '--', $sbomPath)" in windows_validation and '$env:RUNNER_TEMP' in windows_validation,
          'Windows validation passes an explicit SBOM output path outside the source tree')
    check("if (-not (Test-Path -LiteralPath 'package-lock.json'))" in windows_validation
          and "if (-not (Test-Path 'Cargo.lock'))" in windows_validation
          and "'--package-lock-only', '--ignore-scripts', '--no-audit', '--no-fund'" in windows_validation
          and "@('ci', '--no-audit', '--no-fund')" in windows_validation
          and "@('install')" not in windows_validation,
          'Windows validation safely prepares only a missing npm lockfile, then installs strictly from it without lifecycle scripts during generation')
    check(all(token in windows_validation for token in ("'metadata', '--locked'", "'fmt', '--all', '--', '--check'", "'check', '--locked', '--all-targets'", "'test', '--locked', '--all-targets'", "'clippy', '--locked', '--all-targets'")),
          'Windows validation performs locked Cargo metadata, format, compile, test and Clippy gates')
    check('runs-on: windows-2025' in windows_workflow and 'WINDOWS_VALIDATION.ps1' in windows_workflow
          and 'src-tauri/Cargo.lock' in windows_workflow and 'fileforge-sbom.cdx.json' in windows_workflow,
          'Windows MSVC workflow invokes the full validation script and publishes lockfile/SBOM evidence')
    check('ilammy/msvc-dev-cmd@0b201ec74fa43914dc39ae48a89fd1d8cb592756' in windows_workflow and 'arch: amd64' in windows_workflow,
          'Windows workflow activates the x64 Visual Studio developer environment before checking MSVC tools')
    check('relative(repositoryRoot, outputPath)' in sbom_generator and 'outputIsInsideRepository' in sbom_generator
          and 'output must be outside the repository' in sbom_generator,
          'SBOM generator rejects source-tree destinations so its artifact cannot contaminate the source manifest')
    check('test:sbom-path' in package_scripts and 'scripts/test-sbom-path.mjs' in package_scripts['test:sbom-path']
          and 'missing output path' in sbom_path_test and 'repository-local output' in sbom_path_test
          and 'npm run test:sbom-path' in package_scripts.get('verify', '')
          and 'npm run test:sbom-path' in package_scripts.get('verify', '')
          and 'npm run test:sbom-path' in (ROOT / '.github/workflows/ci.yml').read_text(encoding='utf-8')
          and 'npm run test:sbom-path' in (ROOT / '.github/workflows/prepare-lockfile.yml').read_text(encoding='utf-8'),
          'SBOM path guard has an executable regression test wired into both dependency/build CI workflows')

    deny_policy_path = ROOT / 'deny.toml'
    deny_policy = deny_policy_path.read_text(encoding='utf-8') if deny_policy_path.is_file() else ''
    check('x86_64-pc-windows-msvc' in deny_policy and 'yanked = "deny"' in deny_policy
          and 'wildcards = "deny"' in deny_policy and 'unknown-registry = "deny"' in deny_policy
          and 'unknown-git = "deny"' in deny_policy
          and 'https://github.com/rust-lang/crates.io-index' in deny_policy,
          'Cargo deny policy targets Windows MSVC, rejects yanked/wildcard crates and unknown dependency sources')
    check("@('audit', '--file', 'Cargo.lock')" in windows_validation
          and "@('deny', '--locked', 'check', 'advisories', 'bans', 'sources')" in windows_validation,
          'Windows validation audits the generated Cargo.lock and runs locked cargo-deny advisory, bans and source checks')
    check('cargo-audit --version 0.23.0 --locked' in windows_workflow
          and 'cargo-deny --version 0.22.3 --locked' in windows_workflow,
          'Windows workflow installs pinned RustSec scanners reproducibly')
    check(all(token in windows_validation for token in (
        "Get-Volume -DriveLetter $case.Drive", "Expected = 'NTFS'", "Expected = 'ReFS'",
        "$env:TEMP = $testRoot", "$env:TMP = $testRoot", "FILEFORGE_ACL_TEST_ROOT",
        'Get-Acl -LiteralPath', '[Security.AccessControl.FileSystemRights]::Delete', 'catch {', 'continue', 'S-1-1-0', 'S-1-5-32-545', 'S-1-5-11',
        'WindowsIdentity]::GetCurrent()', 'administrator. Cache ACL inspection below does not prove standard-user cache creation',
        'ownerAccount', 'ownerSid', 'owner is a broad principal',
    )), 'Windows validation runs Cargo tests on detected NTFS/ReFS volumes and checks cache owner plus ACLs on the NTFS lane')
    windows_security_tests = (ROOT / 'src-tauri/tests/windows_secure_file.rs').read_text(encoding='utf-8')
    check('FILEFORGE_ACL_TEST_ROOT' in windows_security_tests
          and 'ensure_local_directory(&target)' in windows_security_tests
          and 'cache_bootstrap_creates_nested_directories()' in windows_security_tests
          and 'cache_bootstrap_creates_nested_directories_as_standard_user' not in windows_security_tests,
          'Windows cache bootstrap test targets a runner-provided path without falsely claiming standard-user execution')
    verified_file_source = (ROOT / 'src-tauri/src/security/secure_path/windows.rs').read_text(encoding='utf-8')
    directory_broker_test = (ROOT / 'src-tauri/tests/directory_broker.rs').read_text(encoding='utf-8')
    f21_row = next((row for row in findings[1:] if row and row[0] == 'F-21'), [])
    check('read_lock: Mutex<()>' in verified_file_source
          and re.search(r'self\s*\.\s*read_lock\s*\.\s*lock\s*\(', verified_file_source) is not None
          and 'self.file.seek_read(buffer, offset)' in verified_file_source
          and 'pub fn file(&self)' not in verified_file_source,
          'VerifiedFile serializes seek_read and does not expose its raw File handle')
    check('fn concurrent_positional_reads_are_serialized()' in windows_security_tests
          and 'for worker in 0..12usize' in windows_security_tests
          and 'for iteration in 0..96usize' in windows_security_tests
          and 'verified.read_at(&mut bytes, 0)' in directory_broker_test
          and '.file()' not in directory_broker_test,
          'Windows F-21 regression coverage exercises concurrent reads and directory broker uses the guarded API')
    check(len(f21_row) == 6 and 'mutex' in f21_row[3].lower()
          and 'not run' in f21_row[2].lower(),
          'F-21 finding records the source mitigation without claiming Windows test execution')
    next_steps = (ROOT / 'NEXT_STEPS.md').read_text(encoding='utf-8').lower()
    check('native multi-file/multi-folder root session' in next_steps
          and 'durable selected-item restoration' in next_steps
          and 'current native file picker is single-file' in next_steps
          and 'native multi-root selection and durable selected-item restoration are implemented and tested' not in next_steps,
          'Stage 1 acceptance text keeps the outstanding native F-09 requirements explicitly open')
    operation_registry = (ROOT / 'src-tauri/src/security/directory_broker/operation_registry.rs').read_text(encoding='utf-8')
    check(all(test_name in operation_registry for test_name in (
        'active_operation_capacity_is_bounded_across_windows',
        'cancel_window_only_signals_operations_owned_by_that_window',
        'finish_is_owner_bound_and_releases_only_the_matching_operation',
        'completed_operation_id_can_be_reused_after_registry_removal',
    )), 'native operation registry has regression coverage for capacity, window isolation, owner-bound cleanup and ID reuse')
    desktop_download_test = (ROOT / 'tests/download.test.ts').read_text(encoding='utf-8')
    check('rejects browser downloads in Tauri Desktop' in desktop_download_test
          and 'createObjectURL).not.toHaveBeenCalled()' in desktop_download_test
          and 'toThrow(\'безопасного Output Broker\')' in desktop_download_test,
          'Desktop output boundary regression test rejects browser-download fallback before creating a URL')
    check('report.txt:secret' in desktop_download_test and 'CON.txt' in desktop_download_test
          and 'COM¹.txt' in desktop_download_test and 'malformed-' in desktop_download_test
          and 'not.toHaveBeenCalled()' in desktop_download_test,
          'browser download tests cover Windows ADS/device names and reject unsafe names before creating an object URL')
    download_source = (ROOT / 'src/core/download.ts').read_text(encoding='utf-8')
    filename_source = (ROOT / 'src/core/file-names.ts').read_text(encoding='utf-8')
    check("import { isSafeOutputBasename } from './file-names'" in download_source
          and 'if (!isSafeOutputBasename(filename))' in download_source
          and 'export function isSafeOutputBasename(value: unknown): value is string' in filename_source
          and "value.replace(INVALID_FILENAME_CHARS, '_') !== value" in filename_source
          and "value.replace(BIDI_CONTROLS, '') !== value" in filename_source
          and 'WINDOWS_RESERVED.test(value)' in filename_source,
          'browser download guard reuses the shared strict basename policy: ADS/path syntax, DOS devices, controls/bidi and malformed/non-NFC Unicode')
    worker_source = (ROOT / 'src/core/worker-client.ts').read_text(encoding='utf-8')
    worker_test = ROOT / 'tests/worker-progress.test.ts'
    check('normalizeWorkerProgress(value: unknown)' in worker_source
          and 'Number.isFinite(value)' in worker_source
          and 'Math.min(100, Math.max(0, numeric))' in worker_source
          and worker_test.is_file(),
          'worker progress DTO uses a tested finite 0–100 normalizer without fabricating bytes-per-second or ETA')
    handoff = (ROOT / 'docs/desktop/architecture/FINAL_COMPLEX_STAGE_HANDOFF.md').read_text(encoding='utf-8').lower()
    check(all(token in handoff for token in (
        'один запрос = одна рабочая попытка одного этапа',
        'f-09', 'f-16', 'f-73', 'output broker', 'durable journal',
        'localsend', 'windows virtual files', 'android saf',
        'f-15', 'f-75', 'f-76', 'f-77', 'f-79',
        'не включать desktop-запись',
    )), 'future consolidated complex-stage handoff preserves user workflow and cross-stage blockers')

    processing_harness = ROOT / 'scripts/test-processing-core.mjs'
    processing_runner = ROOT / 'scripts/run-processing-core.mjs'
    processing_harness_source = processing_harness.read_text(encoding='utf-8') if processing_harness.is_file() else ''
    processing_runner_text = processing_runner.read_text(encoding='utf-8') if processing_runner.is_file() else ''
    processing_tests = (ROOT / 'tests/merge.test.ts').read_text(encoding='utf-8')
    crc_tests = (ROOT / 'tests/crc32.test.ts').read_text(encoding='utf-8')
    processing_package_command = package_scripts.get('test:processing-core', '')
    check('test:processing-core' in package_scripts
          and 'node scripts/run-processing-core.mjs' == processing_package_command
          and all(token in processing_harness_source for token in (
              'windows-1251', 'koi8-r', 'ibm866', 'UTF-8 BOM', 'normalizeNewlines',
              '0xcbf43926', '0x414fa339', '0x76caf9d3',
          )), 'dependency-free processing harness contains fixed CP1251/KOI8-R/CP866, BOM/newline and CRC32 golden vectors')
    check('process.versions.node' in processing_runner_text and '--experimental-strip-types' in processing_runner_text and 'process.execPath' in processing_runner_text and 'supportsDefaultTypeStripping' in processing_runner_text and 'supportsExperimentalTypeStripping' in processing_runner_text, 'processing runner selects the Node type-stripping flag by supported runtime version')
    check(all('npm run test:processing-core' in (ROOT / path).read_text(encoding='utf-8')
              for path in ('.github/workflows/ci.yml', '.github/workflows/prepare-lockfile.yml', '.github/workflows/windows-desktop.yml')),
          'processing codec/CRC regression harness is wired into Linux, lock-preparation and Windows CI')
    text_decoder_source = (ROOT / 'src/core/text-decoding.ts').read_text(encoding='utf-8')
    check("if (typeof text !== 'string') throw new TypeError('Text content must be a string.')" in text_decoder_source
          and "if (!isNewlineMode(mode)) throw new TypeError('Unsupported newline normalization mode.')" in text_decoder_source
          and 'ignoreBOM: true' in text_decoder_source
          and 'UTF-8 BOM and original line endings are preserved' in processing_harness_source,
          'newline normalization validates runtime text and policy inputs and preserves the documented UTF-8 BOM contract')
    check('Uint8Array view byteOffset/byteLength are respected' in processing_harness_source
          and 'malformed UTF-8 is rejected in fatal mode' in processing_harness_source
          and 'digest is stable when requested more than once' in processing_harness_source
          and 'for (let offset = 0; offset < view.byteLength; offset += 997)' in processing_harness_source
          and 'UTF-8 BOM' in processing_tests
          and 'standard CRC-32 check values' in crc_tests,
          'processing regression coverage includes bounded views, malformed UTF-8, BOM, incremental CRC and post-finalization behavior')
    zip_unit_tests = (ROOT / 'tests/zip-security.test.ts').read_text(encoding='utf-8')
    check('new Uint8Array([0x82, 0x2e, 0x74, 0x78, 0x74])' in zip_unit_tests
          and "toBe('é.txt')" in zip_unit_tests,
          'CP437 Vitest fixture matches its expected single-character basename')
    check("import JSZip from 'jszip'" in zip_unit_tests
          and 'independent JSZip writer' in zip_unit_tests
          and 'writer.generateAsync' in zip_unit_tests
          and 'verifyZipArchiveIntegrity(archive)' in zip_unit_tests,
          'ZIP Vitest suite retains independent JSZip-writer DEFLATE interoperability fixture')
    check("code: 'ZIP_UNSAFE_NAME'" in zip_unit_tests and 'rejects path traversal and absolute paths through the typed ZIP error contract' in zip_unit_tests,
          'ZIP Vitest regression asserts unsafe archive paths use the typed error code')
    zip_harness = ROOT / 'scripts/test-zip-processing.mjs'
    zip_harness_source = zip_harness.read_text(encoding='utf-8') if zip_harness.is_file() else ''
    zip_harness_command = package_scripts.get('test:zip-processing', '')
    check(zip_harness.is_file() and zip_harness_command == 'node scripts/test-zip-processing.mjs'
          and 'npm run test:zip-processing' in package_scripts.get('verify', ''),
          'standalone ZIP regression harness is present and included in the main verify script')
    zip_security_source = (ROOT / 'src/core/zip-security.ts').read_text(encoding='utf-8')
    check(all(token in zip_harness_source for token in (
        'STORE/DEFLATE', 'CP437', 'CP866', 'descriptor', '1024', 'EOCD-like signature', 'CRC equals descriptor signature', 'RangeError',
        'too-large.bin', 'empty-folder/', 'bad-local-extra.txt', 'bad-extra.txt',
        "throwsCode(() => inspectZipCentralDirectory(unsafe.buffer), 'ZIP_UNSAFE_NAME'",
        "!String(error?.code ?? '').startsWith('ZIP_')",
        "require.resolve('typescript/bin/tsc')", 'process.execPath', "process.platform === 'win32'",
    )) and all(token in zip_security_source for token in (
        'ZIP_HEADER_MISMATCH', 'ZIP64_UNSUPPORTED', 'ZIP_ENCRYPTED', 'ZIP_MULTIDISK',
        'ZIP_CRC_MISMATCH', 'ZIP_UNSAFE_NAME', 'ZIP_TOO_MANY_FILES', 'ZIP_TOO_MANY_DIRECTORIES',
        'ZIP_SYMLINK', 'ZIP_REPARSE_POINT', 'ZIP_SPECIAL_FILE',
    )) and all(token in zip_security_source for token in (
        'ZIP_CENTRAL_RANGE', 'candidateCentralOffset + candidateCentralSize !== offset',
        'ZIP comments are arbitrary bytes',
    )), 'ZIP harness covers EOCD-comment disambiguation, descriptor ambiguity, extraction, integrity, unsafe structures, limits and mutation smoke')
    check(all('npm run test:zip-processing' in (ROOT / path).read_text(encoding='utf-8')
              for path in ('.github/workflows/ci.yml', '.github/workflows/prepare-lockfile.yml', '.github/workflows/windows-desktop.yml')),
          'standalone ZIP regression harness is wired into Linux, lock-preparation and Windows CI')

    contrast_script = ROOT / 'scripts/check-theme-contrast.mjs'
    contrast_source = contrast_script.read_text(encoding='utf-8') if contrast_script.is_file() else ''
    contrast_regression = ROOT / 'scripts/test-theme-contrast.mjs'
    contrast_regression_source = contrast_regression.read_text(encoding='utf-8') if contrast_regression.is_file() else ''
    workflows_with_contrast = all(
        'npm run check:theme-contrast && npm run test:theme-contrast' in (ROOT / workflow).read_text(encoding='utf-8')
        for workflow in ('.github/workflows/ci.yml', '.github/workflows/prepare-lockfile.yml', '.github/workflows/windows-desktop.yml', '.github/workflows/deploy.yml')
    )
    check(package_scripts.get('check:theme-contrast') == 'node scripts/check-theme-contrast.mjs'
          and package_scripts.get('test:theme-contrast') == 'node scripts/test-theme-contrast.mjs'
          and 'npm run check:theme-contrast' in package_scripts.get('verify', '')
          and 'npm run test:theme-contrast' in package_scripts.get('verify', '')
          and workflows_with_contrast
          and '4.5' in contrast_source and 'surface-2' in contrast_source
          and "new Set(['orbital', 'warm-sand', 'obsidian'])" in contrast_source
          and "'--muted: #6f6555;'" in contrast_regression_source
          and 'requires 4.5:1' in contrast_regression_source,
          'WCAG AA contrast checker and deliberately-bad-color negative regression are wired into verify and all CI/release workflows')
    accessibility_e2e = (ROOT / 'e2e/accessibility.spec.ts').read_text(encoding='utf-8')
    check(all(token in accessibility_e2e for token in (
        'Изображения', 'Текст в файл', 'Архиватор', 'Объединение', 'SHA-256',
        'ArrowLeft', 'ArrowRight', 'Home', 'End', 'forcedColors', 'reducedMotion',
        'theme preference persists', 'skip link', 'aria-valuemin', 'aria-valuemax',
    )), 'accessibility E2E source covers all five panels, keyboard, themes, forced-colors, reduced motion and skip link')
    template_source = (ROOT / 'src/ui/template.ts').read_text(encoding='utf-8')
    css_source = (ROOT / 'src/style.css').read_text(encoding='utf-8')
    check('aria-label=\"Вычисление SHA-256\" aria-valuemin=\"0\" aria-valuemax=\"100\"' in template_source,
          'indeterminate SHA-256 progressbar declares an accessible 0–100 range')
    check('@media (forced-colors: active)' in css_source and 'outline: 2px solid Highlight !important' in css_source
          and '@media (max-width: 360px)' in css_source and '.privacy-chip { display: none; }' in css_source,
          'forced-colors focus cannot be suppressed by component resets and the minimum-width header has a compact layout')

    print(f'PROJECT RECORDS: {PASS} PASS / {FAIL} FAIL')
    if FAIL:
        print('PROJECT RECORDS AUDIT: FAIL')
        return 1
    print('PROJECT RECORDS AUDIT: PASS — 38 requirement rows, 87 findings, evidence paths, source images, toolchain pins, Windows filesystem/ACL matrix, RustSec scanner policy and F-21 serialized-read guard.')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
