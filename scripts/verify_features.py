#!/usr/bin/env python3
"""Focused source-level audit for the 2026-12-23 FileForge integration."""
from __future__ import annotations

import csv
import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
checks: list[str] = []
errors: list[str] = []


def check(condition: bool, label: str) -> None:
    (checks if condition else errors).append(label)


def read(rel: str) -> str:
    return (ROOT / rel).read_text(encoding='utf-8')


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()

# Stable ordering: one allocator, shared state and per-accepted-item allocation.
selection = read('src/core/selection-order.ts')
state = read('src/ui/state.ts')
archive_ui = read('src/ui/archive-tab.ts')
images_ui = read('src/ui/images-tab.ts')
merge_ui = read('src/ui/merge-tab.ts')
archive_engine = read('src/engines/archive.ts')
check('class SelectionSequencer' in selection and 'MAX_SELECTION_SEQUENCE' in selection and 'BigInt(value)' in selection, 'selection allocator is BigInt-backed and bounded')
check('selectionSequence: SelectionSequencer' in state and 'new SelectionSequencer()' in state, 'one sequencer is shared by app state')
check(all('state.selectionSequence.next()' not in source for source in [archive_ui, images_ui, merge_ui]), 'production UI does not bypass async sequence reservations with the synchronous allocator')
check('state.selectionSequence.nextManyAsync(files.length)' in archive_ui and 'state.selectionSequence.nextAsync()' in archive_ui and 'state.selectionSequence.nextManyAsync(files.length)' in images_ui and 'state.selectionSequence.nextManyAsync(files.length)' in merge_ui, 'files and explicit folders reserve sequence values at the original add event')
check('navigator.locks.request' in selection and 'isAtomicAcrossContexts' in selection and 'SELECTION_SEQUENCE_LOCK_NAME' in selection, 'same-origin sequence reservations use the Web Locks exclusive critical section when available')
check('MAX_SELECTION_BATCH_SIZE = 300' in selection and 'count > MAX_SELECTION_BATCH_SIZE' in selection, 'sequence reservations cover the bounded maximum of 150 files plus 150 directory nodes')
check('Persistent selection ordering must use nextManyAsync' in selection and 'observeAsync' in selection and 'Safe multi-context selection ordering' in selection, 'persistent cursor mutations cannot bypass the Web Locks protected async API')
check('selectionSequences' in read('src/engines/images.ts') and 'selectionSequenceBases' in read('src/engines/merge.ts') and 'seqPart' in read('src/engines/merge.ts'), 'asynchronous image/merge import preserves add-event reservations through worker preparation')
check('assertUniqueSelectionSequences(eventSequences)' in archive_engine and 'compareSelectionSequence(a.seq, b.seq)' in archive_engine, 'archive writer validates and emits all file/folder events in add order')
check('state.imagePreparing || state.mergePreparing' in archive_ui and 'state.mergePreparing || state.imagePreparing' in merge_ui and 'state.imagePreparing || state.mergePreparing' in images_ui, 'asynchronous add preparation is serialized across tabs')
check('state.mergePreparing' in archive_ui and 'state.imagePreparing' in merge_ui, 'cross-tab order lock also guards explicit folder/file adds')
check("!files.length && !folders.length" in archive_engine and "state.archiveFolders.length > 0" in archive_ui, 'folder-only ZIP request is supported at engine/UI level')
check("$('archiveTools').hidden = isFileForgeDesktop()" in archive_ui, 'empty-folder input remains available in web profile and is hidden in Desktop read-only mode')
directory_ui = read('src/core/directory-selection.ts')
template = read('src/ui/template.ts')
check('webkitdirectory' in template and 'addArchiveDirectoryFiles' in archive_ui, 'archive UI supports selecting a complete directory tree')
check('webkitRelativePath' in directory_ui and "segment === '..'" in directory_ui and 'MAX_RELATIVE_PATH_SEGMENTS' in directory_ui, 'directory selection rejects traversal, malformed paths and excessive depth')
check('safeFolderOrigins' in directory_ui and 'previousSource !== sourceKey' in directory_ui, 'distinct source folders cannot collapse into one sanitized ZIP directory')
check('nextManyAsync(plan.events.length)' in archive_ui and 'folderPath' in directory_ui, 'directory folders and files reserve one shared add-event order')
check('sanitizeArchiveFolderPath' in archive_engine and 'normalizedFolders.size > LIMITS.archive.maxFolders' in archive_engine, 'nested archive paths are sanitized and counted against the ZIP folder limit')
check("'archiveDirectoryFiles'" in read('src/main.ts') and "'archiveDirectoryFiles'" in archive_ui, 'Desktop startup gate and archive rerender both disable directory input')
check('isFileForgeDesktop()' in archive_ui and 'isFileForgeDesktop()' in read('src/ui/images-tab.ts') and 'isFileForgeDesktop()' in merge_ui and 'isFileForgeDesktop()' in read('src/ui/text-tab.ts'), 'all output-capable component rerenders preserve the Desktop read-only gate')
check(all('if (isFileForgeDesktop())' in read(path) for path in ['src/ui/archive-tab.ts','src/ui/images-tab.ts','src/ui/merge-tab.ts','src/ui/text-tab.ts','src/ui/zip-browser.ts']), 'output entrypoints fail fast in Desktop before worker processing or browser extraction')
check('if (isFileForgeDesktop())' in read('src/core/download.ts'), 'shared browser download boundary rejects Desktop output independently of UI controls')
check('toHaveLength(300)' in read('tests/directory-selection.test.ts') and 'planDirectoryArchiveSelection' in read('scripts/verify_core_smoke.py'), 'directory-tree maximum event range has independent unit and runtime smoke coverage')


# Destination grant substrate must preserve the native handle for a future broker.
secure_path_api = read('src-tauri/src/security/secure_path/mod.rs')
output_command = read('src-tauri/src/commands/output.rs')
check('pub(crate) fn raw_handle(&self)' in secure_path_api and 'self.inner.raw_handle()' in secure_path_api, 'typed output-directory wrapper exposes its retained handle only inside the native crate')
check('FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY' in read('src-tauri/src/security/secure_path/windows.rs') and 'open_selected_output_directory' in output_command, 'destination grant retains directory handle with child-create rights and no writer command')
check('pub async fn pick_output_directory' in output_command and 'revoke_output_directory' in output_command and 'GrantUse::CopyDestination' in output_command, 'destination picker issues only owner-window CopyDestination grants')

# ZIP parsing, path policy, codecs and CRC verification.
zip = read('src/core/zip-security.ts')
zip_ui = read('src/ui/zip-browser.ts')
zip_worker = read('src/workers/zip-verify.worker.ts')
check("export type ZipLegacyNameEncoding = 'cp437' | 'ibm866'" in zip and "= 'cp437'" in zip, 'ZIP legacy encoding defaults to CP437')
check("new TextDecoder('ibm866', { fatal: true })" in zip, 'explicit CP866 decoding is strict')
check("new TextDecoder('utf-8', { fatal: true })" in zip and 'ZIP_FILENAME_ENCODING' in zip, 'UTF-8-flagged malformed ZIP names fail closed')
check('sanitizeArchivePath' in zip and 'ZIP_OVERLAPPING_ENTRIES' in zip and 'ZIP64_UNSUPPORTED' in zip, 'ZIP parser has traversal/path and structural guards')
check('extractZipEntryBounded' in zip and 'calculateCrc32(output)' in zip and 'ZIP_CRC_MISMATCH' in zip, 'single-entry extraction is bounded and CRC checked')
check('verifyZipArchiveIntegrity' in zip and 'maxTotalUncompressedBytes' in zip and 'onProgress?.' in zip, 'whole-archive verifier enforces per-entry/aggregate bounds and progress')
check('verifyZipArchiveIntegrity' in zip_worker and "type: aborted ? 'cancelled' : 'failure'" in zip_worker and 'arrayBuffer()' in zip_worker, 'ZIP verification executes in a cancellable dedicated worker')
check('zipBrowseTest' in zip_ui and 'verifyZipFileInWorker' in zip_ui, 'ZIP browser exposes whole-archive integrity action')
check('isFileForgeDesktop()' in zip_ui and 'extraction is' not in zip_ui and 'button.disabled = activeController !== null || isFileForgeDesktop()' in zip_ui, 'Desktop single-entry extraction is gated')
check('value="cp437"' in read('src/ui/template.ts') and 'value="ibm866"' in read('src/ui/template.ts'), 'ZIP browser UI exposes CP437 and CP866')

# Explicit text decoding options.
text_codec = read('src/core/text-decoding.ts')
merge_engine = read('src/engines/merge.ts')
check(all(codec in text_codec for codec in ['utf-8', 'windows-1251', 'koi8-r', 'ibm866']), 'text decoder explicitly lists UTF-8/CP1251/KOI8-R/CP866')
check("new TextDecoder(validated.encoding, { fatal: true, ignoreBOM: true })" in text_codec, 'text decoder is fatal and preserves BOM by explicit policy')
check(all(mode in text_codec for mode in ["'preserve'", "'lf'", "'crlf'"]), 'newline modes preserve/LF/CRLF are explicit')
check('validateTextDecodeOptions' in merge_engine and 'zipLegacyNameEncoding' in merge_engine, 'merge importer validates text options and threads ZIP legacy encoding')
processing_core_test = read('scripts/test-processing-core.mjs')
check("if (!isNewlineMode(mode)) throw new TypeError('Unsupported newline normalization mode.')" in text_codec
      and "if (typeof text !== 'string') throw new TypeError('Text content must be a string.')" in text_codec,
      'newline normalization rejects malformed runtime data and unsupported policy instead of silently coercing')
check(all(token in processing_core_test for token in ['windows-1251', 'koi8-r', 'ibm866', '0xcbf43926', '0x414fa339', '0x76caf9d3']),
      'standalone codec/CRC regression harness covers all configured legacy text encodings and fixed CRC-32 vectors')
check('npm run test:processing-core' in read('.github/workflows/ci.yml')
      and 'npm run test:processing-core' in read('.github/workflows/prepare-lockfile.yml')
      and 'npm run test:processing-core' in read('.github/workflows/windows-desktop.yml'),
      'dependency-free processing regression harness is executed in Linux and Windows CI workflows')
zip_unit_tests = read('tests/zip-security.test.ts')
check('new Uint8Array([0x82, 0x2e, 0x74, 0x78, 0x74])' in zip_unit_tests
      and "toBe('é.txt')" in zip_unit_tests,
      'CP437 unit-test fixture agrees with its expected decoded filename')
check("import JSZip from 'jszip'" in zip_unit_tests
      and 'independent JSZip writer' in zip_unit_tests
      and 'writer.generateAsync' in zip_unit_tests
      and 'verifyZipArchiveIntegrity(archive)' in zip_unit_tests,
      'ZIP unit tests retain independent JSZip-writer DEFLATE interoperability fixture')
check("code: 'ZIP_UNSAFE_NAME'" in zip_unit_tests,
      'ZIP unit tests assert the typed error contract for unsafe archive paths')
zip_processing_harness = read('scripts/test-zip-processing.mjs')
package_data = json.loads(read('package.json'))
check(package_data['scripts'].get('test:zip-processing') == 'node scripts/test-zip-processing.mjs'
      and 'npm run test:zip-processing' in package_data['scripts'].get('verify', ''),
      'standalone ZIP regression harness is part of the main verify command')
zip_security_source = read('src/core/zip-security.ts')
check(all(token in zip_processing_harness for token in (
    'STORE/DEFLATE', 'CP437', 'CP866', 'descriptor', '1024', 'EOCD-like signature', 'CRC equals descriptor signature', 'RangeError',
    "throwsCode(() => inspectZipCentralDirectory(unsafe.buffer), 'ZIP_UNSAFE_NAME'",
    "!String(error?.code ?? '').startsWith('ZIP_')", 'too-large.bin', 'empty-folder/', 'bad-local-extra.txt', 'bad-extra.txt',
    "require.resolve('typescript/bin/tsc')", 'process.execPath', "process.platform === 'win32'",
)) and all(token in zip_security_source for token in (
    'ZIP_HEADER_MISMATCH', 'ZIP64_UNSUPPORTED', 'ZIP_ENCRYPTED', 'ZIP_MULTIDISK',
    'ZIP_CRC_MISMATCH', 'ZIP_UNSAFE_NAME', 'ZIP_TOO_MANY_FILES', 'ZIP_TOO_MANY_DIRECTORIES',
    'ZIP comments are arbitrary bytes', 'candidateCentralOffset + candidateCentralSize !== offset',
    'ZIP_SYMLINK', 'ZIP_REPARSE_POINT', 'ZIP_SPECIAL_FILE',
)), 'ZIP regression harness covers compression, codepages, descriptors, path policy, limits, and deterministic mutations')
check(all('npm run test:zip-processing' in read(path) for path in (
    '.github/workflows/ci.yml', '.github/workflows/prepare-lockfile.yml', '.github/workflows/windows-desktop.yml')),
    'ZIP parser/extractor regression harness is wired into Linux and Windows CI')

# Themes, logo and reference provenance.
theme = read('src/ui/theme.ts')
template = read('src/ui/template.ts')
css = read('src/style.css')
check(all(v in theme for v in ['orbital', 'warm-sand', 'obsidian']), 'three named themes are wired in theme controller')
check(all(f':root[data-theme="{v}"]' in css for v in ['warm-sand', 'obsidian']) and ':root {' in css, 'three theme token sets exist in stylesheet')
check("import logoUrl from '../assets/fileforge-icon.png'" in template and 'src="${logoUrl}"' in template, 'brand icon is used by the app shell')
check((ROOT / 'src/assets/fileforge-icon.png').is_file(), 'actual candidate app icon is present as a UI asset')
expected_refs = {
    '01_Warm_Sand.webp': 'ccfc3ed7b4c69af06cb1f0f1db8a921c6b2a8faf65730a9dd3e62f8c5b0fa0df',
    '02_Obsidian.webp': '8d99c2dd096d1d95e0f17ccf56c0b4c0880c1ff466b8a0b670c01ab5a3b7e9cc',
    '03_Orbital.webp': '0f603fd8de04a5f6e94b6d3faee621fb9fc158436a7a16dc404ae2601450bac9',
    '04_FileForge_Orbital_Refractive_Catalyst_Logo.webp': '59f2b8315f169e85a70c1e89e89e9cce9910d5c2c15182f8780f69e5c44224fa',
}
for name, wanted in expected_refs.items():
    path = ROOT / 'public/visual-references' / name
    check(path.is_file() and digest(path) == wanted, f'original visual reference byte-identical: {name}')

# Tauri icon dimensions, image signatures and config references.
icons = ROOT / 'src-tauri/icons'
expected_png = {'32x32.png': (32, 32), '128x128.png': (128, 128), '128x128@2x.png': (256, 256), 'icon.png': (1024, 1024)}
for name, dims in expected_png.items():
    path = icons / name
    valid = path.is_file()
    if valid:
        raw = path.read_bytes()
        valid = len(raw) >= 24 and raw[:8] == b'\x89PNG\r\n\x1a\n' and struct.unpack('>II', raw[16:24]) == dims
    check(valid, f'Tauri PNG icon validates: {name}')
ico = icons / 'icon.ico'
ico_valid = False
if ico.is_file():
    raw = ico.read_bytes()
    ico_valid = len(raw) >= 6 and struct.unpack('<HHH', raw[:6])[:2] == (0, 1) and struct.unpack('<H', raw[4:6])[0] >= 1
check(ico_valid, 'Tauri ICO header validates')
conf = json.loads(read('src-tauri/tauri.conf.json'))
check(set(conf['bundle']['icon']) == {'icons/32x32.png','icons/128x128.png','icons/128x128@2x.png','icons/icon.ico'}, 'Tauri config references reviewed icon set')

# Desktop output safety gates and native read-only tools.
main = read('src/main.ts')
download = read('src/core/download.ts')
hash_ui = read('src/ui/hash-tab.ts')
dir_ui = read('src/ui/directory-inspector.ts')
native = read('src/platform/native.ts')
check(all(name in main for name in ['imageRun','textRun','archiveRun','mergeRun','desktopOutputGate']), 'all output-producing Desktop UI actions have a central gate')
check('if (isFileForgeDesktop())' in download and 'безопасного Output Broker' in download, 'browser download fallback refuses Tauri mode')
check('calculateNativeSha256' in hash_ui and 'cancelNativeHash' in hash_ui and 'revokeNativeFileGrant' in hash_ui, 'native SHA UI uses hash/cancel/revoke opaque-grant calls')
check('validateDirectoryPage' in dir_ui and 'listNativeDirectory' in dir_ui and 'revokeNativeDirectoryGrant' in dir_ui, 'directory inspector validates pages and revokes grants')
check('invoke<' in native and "'pick_input_file'" in native and "'pick_input_directory'" in native, 'native adapter uses reviewed Tauri command names')
check(all(phrase not in native for phrase in ['sourcePaths','destinationDirectory','outputPath']), 'native adapter does not accept arbitrary filesystem paths')

# Upstream source recovery and findings integrity.
upstream_manifest = ROOT / 'docs/upstream/MANIFEST.original.sha256'
upstream_rows = {}
for line in upstream_manifest.read_text(encoding='utf-8').splitlines():
    digest_value, rel = line.split('  ', 1)
    upstream_rows[rel] = digest_value
missing = [rel for rel in upstream_rows if not (ROOT / rel).is_file()]
unchanged = [rel for rel, d in upstream_rows.items() if (ROOT / rel).is_file() and digest(ROOT / rel) == d]
check(len(upstream_rows) == 80 and not missing, 'all 80 original upstream manifest paths exist')
check(0 < len(unchanged) < len(upstream_rows), 'upstream source comparison identifies unchanged and intentionally modified files')
check((ROOT / 'docs/upstream/ORIGINAL_WEB_SOURCE_SNAPSHOT_5_5_2.md').is_file(), 'immutable original web source snapshot retained')
check((ROOT / 'docs/provenance/ORIGINAL_DESKTOP_HANDOFF_2026-12-22.zip').is_file(), 'original desktop handoff archive retained')
with (ROOT / 'docs/desktop/AUDIT/REQUIREMENTS_38_CURRENT.csv').open(encoding='utf-8-sig', newline='') as f:
    reqs = list(csv.DictReader(f, delimiter=';'))
check(len(reqs) == 38, 'current requirements matrix has exactly 38 rows')
with (ROOT / 'docs/desktop/AUDIT/FINDINGS_F01_F87_CURRENT.csv').open(encoding='utf-8-sig', newline='') as f:
    findings = list(csv.DictReader(f))
check(len(findings) == 87, 'current findings matrix has exactly 87 IDs')
unknown = {r['ID'] for r in findings if r['Current_status_2026_12_23'] == 'UNKNOWN'}
check(unknown == {'F-15','F-75','F-76','F-77','F-79'}, 'five unknown findings are preserved without invented content')
check('It is not the original full F-01…F-87 report.' in read('docs/desktop/AUDIT/FINAL_AUDIT.md'), 'report explicitly distinguishes derived 87-row matrix from absent original report')

# Full-source generator and validation records.
source_builder = read('scripts/generate_full_source.py')
check('choose_fence' in source_builder and 'max(runs) + 1' in source_builder, 'full-source generator uses a fence longer than embedded backtick runs')
check('binary/oversized files' in source_builder and 'SHA-256' in source_builder, 'full-source generator catalogs non-text assets by digest')

print(f'FEATURE AUDIT: {len(checks)} PASS / {len(errors)} FAIL')
for error in errors:
    print('FAIL', error, file=sys.stderr)
if errors:
    raise SystemExit(1)
print('FEATURE SOURCE AUDIT: PASS (static source/inventory assertions; does not imply full build or platform runtime verification)')
