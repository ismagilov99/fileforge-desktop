# FileForge Desktop — historical Phase 01 scope (superseded)

This file records an earlier implementation plan. It is **not evidence that the listed operations are currently active or usable**. The integrated candidate deliberately quarantines the legacy copy/archive modules because they accept arbitrary frontend paths and have no reviewed Output Broker.

## Current active native slice

| Capability | Current state |
|---|---|
| Native file picker | Active candidate command; Windows runtime not yet validated |
| SHA-256 for a granted file | Active candidate command; same-handle metadata checks added; cancellation not implemented |
| Native directory picker | Active candidate command; Windows handle-relative scan candidate |
| Directory manifest and paginated listing | Active candidate code; SQLite schema statically exercised; Rust/Windows runtime not run |
| Directory scan cancellation and grant revocation | Active candidate command surface; UI integration not included in this package |
| Copy / merge / ZIP / extraction / conversion / LAN / Resume | Disabled or not implemented; must not be presented as ready |

## Ordering contract

User-added source items must preserve the order in which the user adds them. The current directory scanner no longer sorts child names alphabetically: it preserves the order returned by native directory enumeration. This is discovery order, not a claim that the filesystem's enumeration order is stable across volumes or machines. A future multi-selection broker must persist a monotonically increasing user-selection sequence for roots and entries.

## Resource and integrity policy

There are no arbitrary per-file byte caps in the native design. Real disk availability, OS/FS limits, bounded memory, cancellation and safe failure remain relevant. The directory manifest is transient discovery metadata, not a Resume journal. It uses WAL/NORMAL during discovery, checkpoints and switches to DELETE/FULL before sealing, runs `quick_check`, and aborts before consuming the configured OS free-space reserve.

## Release gates

No feature may be labelled implemented until its native command is integrated into the UI and its Windows build, tests, negative cases and runtime matrix pass. In particular, output mutations remain disabled until Output Broker, durable operation journal, recovery and no-clobber publication have been independently reviewed.
