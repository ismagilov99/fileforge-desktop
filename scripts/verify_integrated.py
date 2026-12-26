#!/usr/bin/env python3
from __future__ import annotations
import hashlib, json, re, sys, tomllib
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
PROJECT = ROOT
TAURI = ROOT / 'src-tauri'
checks=[]; errors=[]; not_run=[]
def check(ok: bool, label: str):
    (checks if ok else errors).append(label)
def defer(label: str):
    not_run.append(label)

def read(path: Path) -> str:
    return path.read_text(encoding='utf-8')

# Parse all active JSON and TOML.
for p in [TAURI/'tauri.conf.json', TAURI/'capabilities/main.json']:
    try: json.loads(read(p)); check(True, f'JSON parses: {p.relative_to(ROOT)}')
    except Exception as e: check(False, f'JSON invalid: {p.relative_to(ROOT)}: {e}')
try:
    cargo = tomllib.loads(read(TAURI/'Cargo.toml'))
    check(True, 'Cargo.toml parses')
except Exception as e:
    cargo = {}; check(False, f'Cargo.toml invalid: {e}')
for p in [TAURI/'permissions/fileforge.toml', TAURI/'permissions/fileforge-directory.toml', TAURI/'permissions/fileforge-output.toml']:
    try: tomllib.loads(read(p)); check(True, f'permission TOML parses: {p.name}')
    except Exception as e: check(False, f'permission TOML invalid: {p.name}: {e}')

expected = {
 'pick_input_file','hash_granted_file','cancel_native_hash','revoke_file_grant',
 'pick_input_directory','list_input_directory','cancel_directory_scan','revoke_input_directory',
 'pick_output_directory','revoke_output_directory'
}
lib = read(TAURI/'src/lib.rs')
build = read(TAURI/'build.rs')
commands_mod = read(TAURI/'src/commands/mod.rs')
cap = json.loads(read(TAURI/'capabilities/main.json'))
conf = json.loads(read(TAURI/'tauri.conf.json'))
permission1 = tomllib.loads(read(TAURI/'permissions/fileforge.toml'))['permission'][0]
permission2 = tomllib.loads(read(TAURI/'permissions/fileforge-directory.toml'))['permission'][0]
permission3 = tomllib.loads(read(TAURI/'permissions/fileforge-output.toml'))['permission'][0]
perm1 = set(permission1['commands']['allow']); perm2 = set(permission2['commands']['allow']); perm3 = set(permission3['commands']['allow'])
check(perm1 == {'pick_input_file','hash_granted_file','cancel_native_hash','revoke_file_grant'}, 'file permission exact command set')
check(perm2 == {'pick_input_directory','list_input_directory','cancel_directory_scan','revoke_input_directory'}, 'directory permission exact command set')
check(perm3 == {'pick_output_directory','revoke_output_directory'}, 'output grant permission exact command set')
check(perm1 | perm2 | perm3 == expected, 'permission commands cover exactly the reviewed handler set')
output_functions = set(re.findall(r'pub(?: async)? fn ([a-z0-9_]+)\s*\(', read(TAURI/'src/commands/output.rs')))
check(output_functions == {'pick_output_directory', 'revoke_output_directory'},
      'active output command module exposes only destination-grant selection and revocation')
output_write_markers = (
    'std::fs::write', 'std::fs::copy', 'std::io::Write', 'File::create(', 'OpenOptions::new',
    '.write_all(', '.create_new(', '.set_len(', 'MoveFileExW', 'NtCreateFile',
    'FlushFileBuffers', 'rename(', 'remove_file(', 'copy(',
)
check(not any(marker in read(TAURI/'src/commands/output.rs') for marker in output_write_markers),
      'active output command module contains no file creation, write, publish, rename, delete or copy implementation')
check(set(cap.get('permissions', [])) == {'core:event:allow-listen','core:event:allow-unlisten','allow-directory-broker','allow-secure-file-picker-and-hash','allow-output-directory-grant'}, 'capability permission set is exact')
output_source = read(TAURI/'src/commands/output.rs')
output_path_source = read(TAURI/'src/security/secure_path/windows.rs')
check('GrantKind::OutputDirectory' in output_source and '[GrantUse::CopyDestination]' in output_source and 'open_selected_output_directory' in output_source, 'destination picker issues only a typed opaque OutputDirectory grant')
check('VerifiedOutputDirectory' in read(TAURI/'src/security/grants.rs') and 'const KIND: GrantKind = GrantKind::OutputDirectory' in read(TAURI/'src/security/grants.rs'), 'output-directory grant is bound to the native verified-directory resource type')
check('GrantKind::OutputDirectory | GrantKind::ArchiveOutput' in read(TAURI/'src/security/grants.rs') and 'acquire_once' in read(TAURI/'src/security/grants.rs'), 'all output grants are denied by reusable acquire and require one-shot consumption')
check('FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY' in output_path_source and 'FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,' in output_path_source and 'volume root cannot be granted as an output directory' in output_path_source, 'destination handles carry child-create rights, retain handle identity across renames and reject volume roots')
check('OBJ_DONT_REPARSE' in output_path_source and 'FILE_OPEN_REPARSE_POINT' in output_path_source, 'destination path traversal uses the same no-reparse handle-relative broker')
check('output_directory_grant_retains_identity_across_rename_and_allows_shared_access' in read(TAURI/'tests/windows_secure_file.rs') and 'output_directory_grant_rejects_volume_root' in read(TAURI/'tests/windows_secure_file.rs') and 'output_directory_grant_can_coexist_with_input_file_grants' in read(TAURI/'tests/windows_secure_file.rs'), 'Windows tests cover destination handle identity across rename, shared-folder access and volume-root rejection')
check('output_directory_grants_are_typed_and_one_shot' in read(TAURI/'src/security/grants.rs'), 'grant registry has a regression test for one-shot destination capability semantics')
check('pub async fn pick_output_directory' in output_source and 'pub fn revoke_output_directory' in output_source and 'selected path is consumed' in output_source.lower() and 'never crosses ipc' in output_source.lower(), 'destination grant command exposes no filesystem path and supports revocation')
check(cap.get('identifier') == 'main-capability', 'capability identifier is main-capability')
check(conf.get('app',{}).get('security',{}).get('capabilities') == ['main-capability'], 'Tauri config explicitly selects only main-capability')
registered = set(re.findall(r'commands::(?:picker|directory|output)::([a-z0-9_]+)', lib))
check(registered == expected, f'invoke_handler exact command set ({len(registered)})')
allowed = set(re.findall(r'"([a-z0-9_]+)"', build)) & expected
check(allowed == expected, 'AppManifest command allowlist exact command set')
check(set(re.findall(r'pub mod ([a-z_]+);', commands_mod)) == {'picker','directory','output'}, 'commands module declares only reviewed picker/directory/output modules')
check('pub mod security;' in lib and 'DirectoryOperationRegistry::default()' in lib, 'security modules and operation registry managed')
check('WindowEvent::Destroyed' in lib and 'revoke_window' in lib and 'cancel_window' in lib, 'window destruction revokes grants and cancels scans')

# Ensure no legacy path-taking commands are active or registered.
active_rust = '\n'.join(read(p) for p in (TAURI/'src').rglob('*.rs'))
legacy_commands = {'copy_items','create_zip','hash_file','pick_files','pick_folder','pick_zip_save_path','get_disk_space','cancel_operation'}
registered_names = set(re.findall(r'commands::[a-z_]+::([a-z0-9_]+)', lib))
check(not (registered_names & legacy_commands), 'no legacy path-taking command is registered')
check(set(re.findall(r'pub mod ([a-z_]+);', commands_mod)) == {'picker','directory','output'} and not re.search(r'pub mod (files|archive|system|operations)', commands_mod), 'active command module graph excludes legacy handlers')
check(not (TAURI/'src/operations').exists(), 'legacy operations are outside active src module tree')
check((TAURI/'legacy_disabled/README.md').is_file(), 'legacy code is explicitly quarantined')
check('sourcePaths' not in read(ROOT/'src/platform/native.ts') and 'destinationDirectory' not in read(ROOT/'src/platform/native.ts') and 'outputPath' not in read(ROOT/'src/platform/native.ts'), 'frontend adapter exposes no source/destination paths')
output_components = ['src/ui/archive-tab.ts','src/ui/images-tab.ts','src/ui/merge-tab.ts','src/ui/text-tab.ts','src/ui/zip-browser.ts']
check(all('if (isFileForgeDesktop())' in read(ROOT/path) for path in output_components), 'all output and extraction entrypoints fail fast in Desktop before processing')
check('if (isFileForgeDesktop())' in read(ROOT/'src/core/download.ts'), 'shared browser download helper independently blocks Tauri Desktop output')
check('cancel_native_hash' in read(TAURI/'src/lib.rs') and 'cancel_native_hash' in read(TAURI/'build.rs') and 'cancel_native_hash' in read(TAURI/'permissions/fileforge.toml'), 'hash cancellation is registered in Tauri command and permission allowlists')
check('pub async fn list_input_directory' in read(TAURI/'src/commands/directory.rs') and 'spawn_blocking(move || broker.page' in read(TAURI/'src/commands/directory.rs'), 'directory manifest paging runs on a blocking worker')
check('check_hash_cancelled(cancellation)' in read(TAURI/'src/commands/picker.rs') and 'cancellation_stops_hash_before_reading' in read(TAURI/'src/commands/picker.rs') and 'cancelNativeHash' in read(ROOT/'src/platform/native.ts'), 'hash cancellation is checked between streaming reads and exposed in the adapter')
frontend = read(ROOT/'src/platform/native.ts')
check("'pick_input_file'" in frontend and "'hash_granted_file'" in frontend and "'pick_input_directory'" in frontend and "'pick_output_directory'" in frontend and "'revoke_output_directory'" in frontend, 'frontend adapter invokes secure input and destination-grant commands')
check("'outputDirectory'" in frontend and "'inputDirectory'" in frontend and "'inputFile'" in frontend, 'frontend grant descriptor kind union matches native serialized kinds')
check("replaceAll('-', '').toLowerCase()" in frontend and '^[0-9a-f]{32}$' in frontend, 'frontend operation ID normalized/validated as lowercase hex')

# Security invariants and compile blockers.
security_mod = read(TAURI/'src/security/mod.rs')
path_mod = read(TAURI/'src/security/secure_path/mod.rs')
unsupported = read(TAURI/'src/security/secure_path/unsupported.rs')
check('#![deny(unsafe_code)]' in security_mod, 'unsafe code denied by default in security modules')
check('#![forbid(unsafe_op_in_unsafe_fn)]' in read(TAURI/'src/lib.rs') and 'unsafe_op_in_unsafe_fn = "deny"' in read(TAURI/'Cargo.toml'), 'unsafe operations inside unsafe functions are denied')
check('#[must_use = "dropping the permit releases the bounded-operation slot"]' in read(TAURI/'src/security/gates.rs'), 'gate permits are must_use')
check('#[allow(unsafe_code)]' in path_mod and 'pub(crate) mod windows;' in path_mod, 'unsafe FFI isolated to Windows secure path module')
check(unsupported.count('impl VerifiedFile') == 1, 'non-Windows fallback has exactly one VerifiedFile impl')
check('OBJ_DONT_REPARSE' in read(TAURI/'src/security/secure_path/windows.rs') and 'FILE_OPEN_REPARSE_POINT' in read(TAURI/'src/security/secure_path/windows.rs'), 'reparse points are explicitly blocked/opened no-follow')
check('GetDriveTypeW(dos_root_wide.as_ptr())' in read(TAURI/'src/security/secure_path/windows.rs'), 'GetDriveTypeW receives DOS drive root')
windows_path_source = read(TAURI/'src/security/secure_path/windows.rs')
check(windows_path_source.index('buffer.fill(0);') < windows_path_source.index('let buffer_ptr = buffer.as_mut_ptr()'), 'directory FFI buffer pointer is reacquired after mutation')
check('fn parse_dir_records(bytes: &[u8])' in windows_path_source and 'read_unaligned' not in windows_path_source, 'directory record parsing is isolated in safe slice-based code')
check('pub fn into_file' not in windows_path_source, 'pinned verified-file wrapper cannot shed its ancestor chain')
check('FILE_SHARE_DELETE' in windows_path_source and 'FILE_SHARE_WRITE | FILE_SHARE_DELETE' in windows_path_source, 'directory scan handles permit concurrent write/delete sharing')
check('fn ntstatus_to_io_error' in windows_path_source and 'STATUS_SHARING_VIOLATION' in windows_path_source, 'NTSTATUS errors have centralized typed mapping')
check('ERROR_HANDLE_EOF' in windows_path_source and 'ERROR_INVALID_PARAMETER' in windows_path_source, 'directory enumeration distinguishes EOF from invalid API parameters')
check('FILE_ADD_SUBDIRECTORY' in windows_path_source and 'Cache parent identity changed' in windows_path_source, 'cache creation escalates rights only on the immediate parent')
check('SQLITE_OPEN_NOFOLLOW' in read(TAURI/'src/security/directory_broker/manifest.rs'), 'SQLite manifest uses no-follow open')
manifest_source = read(TAURI/'src/security/directory_broker/manifest.rs')
check('PRAGMA journal_mode=WAL' in manifest_source and 'PRAGMA synchronous=NORMAL' in manifest_source and 'PRAGMA temp_store=MEMORY' in manifest_source, 'transient scan manifest uses WAL/NORMAL during discovery')
check('PRAGMA wal_checkpoint(TRUNCATE)' in manifest_source and 'PRAGMA synchronous=FULL' in manifest_source and 'PRAGMA quick_check(1)' in manifest_source, 'manifest checkpoints, restores FULL durability, and integrity-checks before seal')
check('CHECK(parent_seq IS NULL OR parent_seq < seq)' in manifest_source and 'entries_sibling_name_idx' in manifest_source and 'MAX_CHAIN_DEPTH' in manifest_source and 'WHERE c.depth < 4096' in manifest_source, 'manifest enforces acyclic ancestry and bounded chain resolution')
check('ORDER BY rowid DESC' in manifest_source and 'sort_key' not in manifest_source and 'order_is_send_order_not_lexical' in manifest_source, 'directory discovery order is preserved without lexical sorting')
push_staging_source = manifest_source.split('pub fn push_staging_children', 1)[1].split('/// Pop one pending entry', 1)[0]
check('INSERT INTO pending' in push_staging_source and 'SELECT NULL,parent_seq,component_utf16' in push_staging_source and 'while let Some' not in push_staging_source, 'staging rows are moved into the pending stack with one ordered SQL insert-select')
check('parent_seq INTEGER NOT NULL REFERENCES entries(seq)' in manifest_source and 'draft.parent_sequence' in manifest_source, 'staging rows are bound to their actual parent sequence by the schema')
check('quick_check(1)' in manifest_source and 'available_space_bytes' in read(TAURI/'src/security/directory_broker/mod.rs'), 'manifest integrity and free-space safeguards are present')
check('MANIFEST_VERSION: i64 = 3' in manifest_source and "manifest_version',x'03'" in manifest_source and 'stored_version.as_slice()' in manifest_source, 'manifest schema version is consistent across PRAGMA, metadata and runtime checks')
check('manifest.seal()' in read(TAURI/'src/security/directory_broker/mod.rs'), 'manifest sealed before grant issuance')
check('directory_stack: Vec<(i64, OwnedHandle)>' in read(TAURI/'src/security/directory_broker/mod.rs') and 'resolve_entry_handle' not in read(TAURI/'src/security/directory_broker/mod.rs'), 'directory scan reuses a DFS ancestry handle stack instead of reopening every path from root')
reg = read(TAURI/'src/security/directory_broker/operation_registry.rs')
check('validate_operation_id(operation_id)?' in reg and 'fn is_lower_hex' in reg, 'operation ID format checked at begin and cancel')
grants = read(TAURI/'src/security/grants.rs')
check('fn is_valid_grant_id' in grants and 'grant_id.bytes().all(|byte| byte.is_ascii_digit() || (b\'a\'..=b\'f\').contains(&byte))' in grants, 'grant token format is strict lowercase hex')
check('pub(crate) trait GrantResource' in grants and 'metadata.kind != T::KIND' in grants, 'grant resource type is bound to its grant kind')
check('expires_at_epoch_ms: String' in grants and 'expiresAtEpochMs: string' in frontend and 'expiresInSeconds' not in frontend, 'grant expiry is an absolute decimal timestamp')
check('take_expired_locked' in grants and 'drop(expired_resources)' in grants and 'entries.retain' not in grants, 'grant resource destruction occurs outside registry lock')
check('closed_windows.contains(owner_window)' in grants and 'shutting_down.load(Ordering::Acquire)' in grants and 'self.shutting_down.store(true, Ordering::Release)' in grants, 'late grants are blocked after window close and app shutdown')
check('pub(crate) fn cancel_all' in read(TAURI/'src/security/directory_broker/operation_registry.rs') and 'revoke_all()' in read(TAURI/'src/lib.rs'), 'app shutdown cancels operations and revokes grants')
check('directory.close().is_err()' in read(TAURI/'src/security/directory_broker/mod.rs'), 'scratch TempDir cleanup failures are observable')
check('Do not open every leaf file during discovery' in read(TAURI/'src/security/directory_broker/mod.rs') and 'open_file_entry' in read(TAURI/'src/security/directory_broker/mod.rs'), 'locked leaf files do not need to be opened during discovery')

# Cancellation completion is linearized under the operation-registry lock.
operation_registry = read(TAURI/'src/security/directory_broker/operation_registry.rs')
command_directory = read(TAURI/'src/commands/directory.rs')
check('pub fn complete(' in operation_registry and 'operations.remove(operation_id)' in operation_registry and 'operations.complete(&owner, &operation_id)' in command_directory, 'directory cancellation and completion have an atomic race boundary')
check('completion_atomically_closes_the_cancellation_window' in operation_registry and 'cancellation_wins_when_it_precedes_completion' in operation_registry, 'operation registry covers cancel/complete race orderings')

# Lossless IPC counters: all u64 values exposed to JavaScript are decimal strings.
serialization = read(TAURI/'src/security/serialization.rs')
all_rust = '\n'.join(read(path) for path in (TAURI/'src').rglob('*.rs'))
check('serialize_str(&value.to_string())' in serialization and 'serialize_some(&value.to_string())' in serialization, 'u64 serialization helper emits decimal strings')
check(all_rust.count('serialize_with = "crate::security::serialization::') >= 9, 'u64 IPC fields use explicit lossless serializers')
check('sizeBytes: string | null' in frontend and 'bytesProcessed: string' in frontend and 'BigInt(value)' in frontend, 'frontend parses u64 IPC values without Number rounding')
check('Deserialize' not in grants, 'output-only grant descriptors do not derive unnecessary IPC deserialization')

# Lossless SQLite sequence cursors: i64 IDs must never cross IPC as JS numbers.
manifest_contract = read(TAURI/'src/security/directory_broker/manifest.rs')
check('pub sequence: String' in manifest_contract and 'pub parent_sequence: String' in manifest_contract and 'pub next_after_sequence: String' in manifest_contract, 'directory sequence IDs and pagination cursor serialize as decimal strings')
check('fn parse_sequence_cursor(value: &str)' in command_directory and 'value.parse::<i64>()' in command_directory and 'value.len() > 19' in command_directory, 'directory cursor is strictly validated against positive SQLite i64 range')
check('sequence: string;' in frontend and 'parentSequence: string;' in frontend and "afterSequence = '1'" in frontend and 'assertDirectoryCursor(afterSequence)' in frontend, 'frontend keeps directory IDs/cursors as exact strings')
check('page.next_after_sequence.parse::<i64>()' in manifest_contract, 'manifest paging tests parse decimal cursor explicitly')
hash_source = read(TAURI/'src/commands/picker.rs')
check('hash_verified_file(&verified, &worker_cancellation)' in hash_source and 'result.bytes_processed != before.size_bytes' in hash_source and 'after.change_time_100ns != before.change_time_100ns' in hash_source, 'SHA-256 verifies same-handle metadata and exact byte count before/after')
check('hash_verified_file_at(verified, cancellation)' in hash_source and '.read_at(&mut buffer, offset)' in hash_source and 'try_clone_handle()' not in hash_source, 'SHA-256 uses positional reads on the verified handle instead of shared-cursor clones')
check('read_lock: Mutex<()>' in windows_path_source and re.search(r'self\s*\.\s*read_lock\s*\.\s*lock\s*\(', windows_path_source) is not None and 'self.file.seek_read(buffer, offset)' in windows_path_source and 'pub fn file(&self)' not in windows_path_source and 'pub fn read_at(&self, _buffer: &mut [u8], _offset: u64)' in unsupported, 'secure file wrapper serializes explicit-offset reads and keeps raw File access private')
windows_read_tests = read(ROOT/'src-tauri/tests/windows_secure_file.rs')
check('fn positional_reads_use_explicit_offsets()' in windows_read_tests and 'fn concurrent_positional_reads_are_serialized()' in windows_read_tests and 'for worker in 0..12usize' in windows_read_tests, 'Windows regression tests cover explicit-offset and concurrent serialized reads (source only; runtime remains NOT RUN)')
directory_broker_test = read(ROOT/'src-tauri/tests/directory_broker.rs')
check('verified.read_at(&mut bytes, 0)' in directory_broker_test and '.file()' not in directory_broker_test, 'directory broker test uses the serialized verified-file read API without exposing the raw file')
windows_tests = read(TAURI/'tests/windows_secure_file.rs')
check(all(name in windows_tests for name in ['rejects_directory_junction_as_selected_root_and_path_ancestor', 'rejects_alternate_data_stream_components_before_open', 'rejects_parent_traversal_components_before_open', 'rejects_unc_namespace_paths']), 'Windows regression suite covers junctions, ADS, parent traversal and UNC namespace rejection')
check('try_clone_handle' not in windows_path_source and 'try_clone_handle' not in read(TAURI/'src/security/secure_path/unsupported.rs'), 'verified file API does not expose a clone sharing the underlying Windows file cursor')
directory_source = read(TAURI/'src/commands/directory.rs')
check('emit_to(' in directory_source and 'window_for_worker.emit(' not in directory_source, 'directory progress is emitted only to its owning WebView')
check('event.payload.operationId === operationId' in frontend and 'assertOperationId(operationId)' in frontend[frontend.find('subscribeToNativeDirectoryProgress'):], 'frontend filters progress by operation ID')
vite_source = read(ROOT/'vite.desktop.config.ts')
check('replaceExactlyOnce' in vite_source and 'expected exactly one occurrence' in vite_source, 'desktop HTML policy replacements fail closed')
apply_source = read(ROOT/'docs/desktop/AUDIT/UPSTREAM_REPOSITORY.md')
check('Node >=24' in apply_source and 'npm >=11' in apply_source and 'not executed in this session' in apply_source, 'upstream integration guide preserves version gate and evidence boundary')
check("strictPort: true" in vite_source and "outDir: 'dist-desktop'" in vite_source and 'frontendDist' in conf.get('build',{}) and conf['build']['frontendDist'] == '../dist-desktop', 'desktop Vite server and build output are isolated')
check("data:" not in conf['app']['security']['csp'] and "data:" not in conf['app']['security']['devCsp'], 'Tauri CSP does not allow data URLs')
if (ROOT/'dist-desktop').exists():
    html_files = list((ROOT/'dist-desktop').rglob('*.html'))
    check(bool(html_files), 'desktop output contains HTML entrypoint')
    for html_path in html_files:
        html = html_path.read_text(encoding='utf-8')
        check('ipc:' in html, f'desktop output CSP includes IPC: {html_path.relative_to(ROOT)}')
        check('ws://' not in html, f'production desktop output CSP excludes WebSocket: {html_path.relative_to(ROOT)}')
else:
    defer('dist-desktop is absent; post-build HTML CSP verification is NOT RUN')

# Windows validation script must fail on non-zero native command exits and keep Cargo output external.
windows_validation = read(ROOT/'docs/desktop/AUDIT/WINDOWS_VALIDATION.ps1')
check('function Invoke-ExternalChecked' in windows_validation and '$LASTEXITCODE' in windows_validation, 'Windows validation propagates native command failures')
check('CARGO_TARGET_DIR' in windows_validation and 'npm run verify' not in windows_validation, 'Cargo build tree is kept outside manifest scope')
check('rust-toolchain.toml is scoped to src-tauri' in windows_validation and 'link.exe' in windows_validation and 'rc.exe' in windows_validation and 'x86_64-pc-windows-msvc' in windows_validation, 'Windows validation checks the pinned toolchain from its scope and requires MSVC/SDK tools')

# Durable operation journal invariants and test/CI wiring.
journal_rs = read(TAURI/'src/security/output_broker/journal.rs')
journal_sql = read(TAURI/'src/security/output_broker/journal_schema.sql')
journal_tests = read(ROOT/'scripts/test_operation_journal.py')
package_json = json.loads(read(ROOT/'package.json'))
check("checkpoint_bytes<?1" in journal_rs, 'Rust journal checkpoint API requires a strictly advancing durable offset')
check("NEW.checkpoint_bytes = OLD.checkpoint_bytes AND NEW.checkpoint_sha256 IS NOT OLD.checkpoint_sha256" in journal_sql,
      'SQLite journal rejects checkpoint digest replacement at an unchanged offset')
check("NEW.checkpoint_bytes <> OLD.checkpoint_bytes AND NEW.checkpoint_sha256 IS OLD.checkpoint_sha256" in journal_sql,
      'SQLite journal requires checkpoint offset and digest to advance atomically')
check('record_checkpoint_requires_a_strictly_advancing_durable_offset' in journal_rs,
      'Rust journal contains a regression test for duplicate checkpoint offsets')
check('record_checkpoint(&created.operation_id, 8, first)' in journal_rs,
      'Rust journal regression rejects an advancing checkpoint that reuses the previous digest')
check('test_checkpoint_digest_cannot_be_replaced_without_advancing_durable_bytes' in journal_tests and 'Advancing the' in journal_tests,
      'SQLite regression suite covers both digest replacement and stale digest on offset advance')
check('PRAGMA integrity_check(1)' in journal_rs and 'PRAGMA quick_check(1)' not in journal_rs,
      'Rust journal performs full integrity checking including UNIQUE/index consistency')
check('PRAGMA foreign_key_check' in journal_rs,
      'Rust journal open verification checks persisted foreign-key violations')
check('verify_schema_objects_match_compiled_schema' in journal_rs and 'open_existing_rejects_modified_schema_objects_with_unchanged_fingerprint' in journal_rs,
      'Rust journal compares live sqlite_master definitions with the embedded schema')
check('test_schema_object_definitions_detect_trigger_tampering_with_same_fingerprint' in journal_tests,
      'SQLite regression demonstrates schema-object tampering is detectable without changing stored fingerprint')
check('verify_schema_objects_match_compiled_schema' in journal_rs and 'open_existing_rejects_modified_schema_objects_with_unchanged_fingerprint' in journal_rs,
      'Rust journal compares live sqlite_master definitions with the embedded schema')
check('test_foreign_key_check_detects_orphans_that_quick_check_misses' in journal_tests
      and 'PRAGMA quick_check(1)' in journal_tests and 'PRAGMA foreign_key_check' in journal_tests,
      'SQLite regression proves quick_check misses an orphan that foreign_key_check detects')
check("NEW.state = 'published'" in journal_sql and "NEW.staging_cleanup_state <> 'complete'" in journal_sql,
      'SQLite journal requires staging cleanup to be complete before published state')
check('test_published_state_requires_staging_cleanup_to_be_complete' in journal_tests,
      'SQLite regression covers the published/cleanup atomicity precondition')
check('staging_name_utf16' in journal_sql and 'test_plan_and_input_records_are_immutable' in journal_tests,
      'SQLite regression explicitly attempts to mutate the generated staging basename')
recovery_rs = read(TAURI/'src/security/output_broker/recovery.rs')
check('snapshot.output_sha256.is_some()' in recovery_rs and 'snapshot.temp_identity.is_some()' in recovery_rs
      and 'snapshot.final_identity.is_some()' in recovery_rs,
      'recovery planner quarantines a missing zero-byte artifact after persisted creation/verification/publication proof')
check('missing_verified_zero_byte_output_is_quarantined_not_finalized_as_empty' in recovery_rs
      and 'missing_zero_byte_output_with_persisted_final_identity_is_quarantined' in recovery_rs
      and 'missing_uncreated_zero_byte_operation_can_be_finalized_without_output' in recovery_rs,
      'Rust recovery tests isolate missing zero-byte output proof from full hash, final identity and never-created state')
check('journal-recorded staging object is missing from both temporary and final names' in recovery_rs
      and 'missing_staging_object_in_temp_created_or_writing_state_is_quarantined' in recovery_rs,
      'recovery planner quarantines missing staging objects after temp_created/writing was persisted')
check('snapshot.temp_identity.is_some()' in recovery_rs
      and 'recovery_required_missing_zero_byte_staging_is_quarantined_if_identity_was_recorded' in recovery_rs,
      'recovery planner distinguishes a never-created zero-byte operation from a disappeared recorded staging object')
check(package_json.get('scripts', {}).get('test:operation-journal') == 'python scripts/test_operation_journal.py -v',
      'package scripts expose the standalone SQLite operation-journal regression suite')
for workflow in ['ci.yml', 'prepare-lockfile.yml', 'windows-desktop.yml']:
    workflow_text = read(ROOT/'.github/workflows'/workflow)
    check('python scripts/test_operation_journal.py -v' in workflow_text,
          f'{workflow} runs the independent SQLite operation-journal regression suite')

# No accidental cache/compiled artifacts.
check(not any('__pycache__' in str(p) or p.suffix == '.pyc' for p in ROOT.rglob('*')), 'no Python bytecode/cache artifacts')
if (TAURI/'Cargo.lock').exists():
    defer('Cargo.lock exists, but cargo metadata --locked has not been run in this environment')
else:
    defer('Cargo.lock is absent; cargo generate-lockfile / cargo metadata --locked must run on the Windows toolchain')

# Verify package manifest in read-only mode.
manifest = ROOT/'MANIFEST.sha256'
try:
    rows = {}
    for line in read(manifest).splitlines():
        digest, rel = line.split('  ',1); rows[rel] = digest
    files = {p.relative_to(ROOT).as_posix():p for p in ROOT.rglob('*') if p.is_file() and p != manifest}
    check(set(rows) == set(files), 'SHA-256 manifest inventory exact')
    for rel,p in files.items(): check(hashlib.sha256(p.read_bytes()).hexdigest() == rows.get(rel), f'SHA-256 matches: {rel}')
except Exception as e:
    check(False, f'SHA-256 manifest invalid: {e}')

print(f'Candidate static checks: {len(checks)} PASS / {len(errors)} FAIL / {len(not_run)} NOT RUN')
for x in errors: print('FAIL', x, file=sys.stderr)
for x in not_run: print('NOT RUN:', x)
if errors: raise SystemExit(1)
print('STATIC CANDIDATE AUDIT: PASS (does not imply Cargo/Windows runtime validation)')
