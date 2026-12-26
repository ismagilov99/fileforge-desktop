# Destination-directory grant — implementation review

**Scope:** consolidated Stage 1 native security substrate. This change does not implement Stage 2 Output Broker and must not enable file writes.

## Threat boundary

The frontend can request an OS folder picker and receives only a `GrantDescriptor` with an opaque UUID token, display name, kind and expiry. It never receives the selected absolute path. The native command derives the owner window from Tauri and checks that the WebView still exists after the modal picker returns. The grant registry independently blocks issuance to a window already marked closed.

`GrantKind::OutputDirectory` is a distinct concrete resource kind backed by `VerifiedOutputDirectory` (a typed wrapper around the Windows verified directory handle). It authorizes exactly `GrantUse::CopyDestination`; the registry's reusable `acquire` API rejects all output resource kinds. The future writer must call `acquire_once::<VerifiedOutputDirectory>(..., CopyDestination, OutputDirectory)` before any side effect. Foreign-window, wrong-use, wrong-type, expired, revoked and replayed tokens fail closed.

## Windows directory handle policy

The destination picker uses `open_selected_output_directory`, not the read-only input directory opener. Path components are parsed as an absolute local drive path and opened one at a time relative to already-opened parent handles. Reparse traversal is blocked with `OBJ_DONT_REPARSE` and `FILE_OPEN_REPARSE_POINT`; object metadata is queried from each returned handle and volume identity is checked. UNC, device, volume-GUID, mapped network, and unsupported filesystem paths are rejected by the existing local-drive broker. A drive/volume root is explicitly rejected as an output destination.

The final selected directory receives `FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY`, which is the minimum native authority needed for future file/folder child creation. The full selected directory and ancestor handle chain is retained, but `FILE_SHARE_DELETE` remains enabled so FileForge does not lock the user's directory tree. This is safe only when every later output operation is rooted at the retained native handle. If the selected folder is renamed, the grant continues to identify that same directory object; it must never re-resolve the old path string or silently switch to a new folder that happens to use the old name. The input-directory scanner has a separate read-only permission policy and must not be reused for output grants.

## Current IPC commands

- `pick_output_directory` — native folder picker; returns an opaque destination grant.
- `revoke_output_directory` — owner-window-scoped revocation.

There is deliberately no `create`, `write`, `stage`, `flush`, `verify`, `publish`, `replace`, or `delete` command in this module. The output command permission file and main capability authorize only the two grant-management commands.

## Tests added

- Grant registry test checks the `OutputDirectory` resource kind, owner binding, exact use scope, denial through reusable acquire, and exactly-once consumption.
- Windows integration tests confirm the handle identity remains stable after a user rename, verify ordinary path-based access can coexist with the open grant, and check that a destination grant can coexist with an input-file grant in the same folder. Those path-based interoperability checks do not prove direct handle-relative child creation. The Output Broker must later add and execute a dedicated NT handle-relative create/write test.
- Windows integration test verifies that the volume root cannot be granted as a destination.

## Verification status and limits

The source-level integration audit, JSON/TOML parsing, grant policy assertions, pure TypeScript/core harnesses and repository manifest are run in the current authoring environment. Rust formatting/compilation/tests, MSVC linking, Tauri command ACL generation, and the Windows filesystem tests still require the pinned Rust 1.92.0 + Windows MSVC environment. These are not marked PASS until run there. In particular, Windows ACL inheritance, NTFS sharing semantics and reparse/junction races require execution on Windows; source review cannot establish them.

The destination grant is authorization infrastructure only. It does not close requirement 16 (atomic output writes), requirement 15 (resume/recovery), or any copy/archive/export requirement. Stage 2 must consume the grant through the Output Broker, use same-directory exclusive staging and verified no-clobber publication, and add durable journal/recovery tests before enabling any output UI.

## Platform semantics references

The Windows access mask used by the destination opener is intentionally limited to `FILE_ADD_FILE` and `FILE_ADD_SUBDIRECTORY` on the selected leaf; Microsoft documents these as the rights to create a file and a subdirectory under a directory. `NtCreateFile` accepts a `RootDirectory` handle and interprets a single `ObjectName` component relative to that directory. `OBJ_DONT_REPARSE` prevents reparse traversal while parsing the name. The selected-directory share mode includes `FILE_SHARE_DELETE`; Microsoft documents that delete access also permits rename operations, which is why the implementation retains the handle identity and requires future writes to be handle-relative instead of relying on the original path string.

- [File Access Rights Constants](https://learn.microsoft.com/en-us/windows/win32/fileio/file-access-rights-constants)
- [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile)
- [OBJECT_ATTRIBUTES](https://learn.microsoft.com/en-us/windows/win32/api/ntdef/ns-ntdef-_object_attributes)
- [CreateFile sharing modes](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilea)
