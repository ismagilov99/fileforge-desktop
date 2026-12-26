# ADR-0001: Tauri v2 + Rust as the desktop runtime

- Status: accepted by implementation direction; awaiting local build verification
- Date: 2026-12-21
- Scope: FileForge desktop foundation

## Context

The existing FileForge 5.5.2 is a Vite + TypeScript local-first browser application. Browser APIs, Blob output and worker-based processing are not an adequate foundation for unbounded native disk I/O. The product needs direct file streaming, stable ordering, cancellation, hashing, atomic publication and later native Windows integrations.

## Requirements

- Reuse existing TypeScript core/workers and validated workflows where appropriate.
- Build a desktop-specific three-panel shell from the supplied Warm Sand, Obsidian and Orbital designs; the current web `.shell` layout is not the desktop mockup.
- Keep large file contents out of the JavaScript heap and IPC payloads.
- Keep UI and native filesystem operations separated.
- Support Windows as the first desktop release target.
- Avoid introducing network services or a local server for core file operations.

## Considered options

- Electron: mature ecosystem, but larger runtime and higher baseline footprint.
- Tauri v2 + Rust: system WebView and native backend; reuses TS UI and enables stream-oriented filesystem engines.
- Fully native UI: stronger OS-native rendering but requires rebuilding the current TypeScript interface.

## Decision

Use Tauri v2 + Rust as a desktop shell and processing backend. Existing TypeScript remains the shared logic/presentation technology, but the desktop gets a dedicated layout shell and theme tokens matching the supplied concepts. Reuse tested file-list/progress/form components only where their current browser assumptions do not leak into desktop mode. Rust owns native filesystem reads/writes, archive streams, hashes, cancellation and future OS integrations.

## Consequences

- Separate native adapter required; browser and desktop execution paths must remain explicit.
- The current web theme tokens (`light`, default dark, `space`) differ from the supplied desktop Warm Sand/Obsidian/Orbital palettes; do not silently reuse the wrong colors or redesign the web site during desktop work.
- Rust compilation and Windows packaging become release gates.
- Capabilities and command surface require a security review.
- Native file paths must not be sent as file contents through IPC.
- Tauri runtime, plugin and crate versions must be pinned and audited in Cargo.lock.

## Revisit when

The app needs non-Windows targets, when Tauri capability constraints are insufficient, or when profiling demonstrates that WebView UI creates material performance or accessibility issues.
