# Disabled legacy native code

These sources are retained for audit/reference only. They are **not declared by `src/commands/mod.rs` or `src/lib.rs`**, are not compiled into the active Tauri command surface, and are not callable over IPC. The old handlers accept user-controlled path strings and must not be re-enabled until a reviewed Output Broker and path-grant redesign exist.
