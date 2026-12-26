# Native FileForge backend candidate

This folder contains a Tauri v2 backend integration candidate with secure picker grants and a handle-relative directory discovery broker. It is not a release build.

- Rust toolchain: 1.92.0, x86_64-pc-windows-msvc.
- IPC only exposes opaque grant IDs and bounded pagination/operation IDs; frontend paths are never accepted.
- Native input-file/input-directory and destination-directory grants are distinct, typed and window-bound. Destination grants are one-shot and only the future `CopyDestination` use is allowed.
- Windows destination handles receive `FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY` on the selected leaf; the selected directory and ancestor chain are held without delete sharing. Volume roots, reparse traversal, UNC/device paths and unsupported non-Windows targets fail closed.
- `AppManifest::commands` and a single explicit Tauri capability constrain the active surface.
- Path-taking legacy copy/archive handlers are not compiled and live under `legacy_disabled/`.
- No output writer is enabled: there is no create/stage/flush/verify/publish command, durable transaction journal or crash-recovery protocol yet.

Windows native FFI behavior, filesystem support, ACLs, compiler compatibility, and integration tests must be confirmed on Windows before distribution.
