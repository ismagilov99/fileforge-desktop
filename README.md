FileForge Desktop

A local-first file processing environment built with Rust and Tauri 2.

FileForge Desktop is a native desktop implementation of the FileForge product ecosystem, designed around local data processing, controlled filesystem access, and a clearly separated application architecture.

The project combines a TypeScript-based user interface with a Rust application layer and the Tauri 2 runtime. Its architecture is designed to establish an explicit boundary between the presentation layer and privileged operating-system operations.

Core principles: Local-first · Native execution · Explicit trust boundaries · Data integrity · Fail-closed security

"Web Application" (https://ismagilov99.github.io/fileforge/) · "Web Source Code" (https://github.com/ismagilov99/fileforge) · "Desktop Releases" (https://github.com/ismagilov99/fileforge-desktop/releases) · "Repository" (https://github.com/ismagilov99/fileforge-desktop)

---

Project Overview

FileForge provides a unified environment for common file-processing workflows, including image conversion, document generation, archive operations, protected containers, and text composition.

The Desktop implementation extends this product model beyond the browser environment by introducing a native application runtime and a dedicated system integration layer.

Unlike a conventional browser application, a desktop application must account for operating-system permissions, filesystem identity, concurrent operations, application lifecycle, and reliable output publication.

FileForge Desktop is designed with these concerns as architectural responsibilities rather than incidental implementation details.

The project follows a local-first model: user data is intended to remain on the user's device, and file operations are designed around local execution.

Product Ecosystem

FileForge consists of two related implementations:

Implementation| Technology| Purpose
FileForge Web| TypeScript, Vite| Browser-based file utilities
FileForge Desktop| Rust, Tauri 2, TypeScript| Native desktop application and system integration

Both implementations share the same product direction while operating in different runtime environments.

The Desktop implementation introduces native capabilities and platform-specific integration without treating the browser runtime as a substitute for operating-system-level functionality.

Core Capabilities

The product is organized around five functional areas.

Module| Description
Image Processing| Image format conversion, output configuration, and image processing workflows.
Text & Documents| Generation of files from text and structured content across multiple document formats.
Archive Management| Archive creation, extraction, integrity verification, and archive-related workflows.
Protected Containers| Password-protected data containers using authenticated encryption.
Text Composition| Combining multiple text sources into a single output with configurable ordering and separators.

The functional model is shared with the FileForge ecosystem. Native execution and platform-dependent operations are implemented through the Desktop architecture.

Architecture

FileForge Desktop uses a layered architecture that separates presentation, application orchestration, native execution, and operating-system integration.

┌─────────────────────────────────────────────┐
│               Presentation Layer            │
│                                             │
│              TypeScript · Vite              │
│                                             │
│     UI · Navigation · User Interaction      │
└──────────────────────┬──────────────────────┘
                       │
                       │ Tauri IPC
                       │ Explicit command boundary
                       ▼
┌─────────────────────────────────────────────┐
│              Application Runtime            │
│                                             │
│                  Tauri 2                    │
│                                             │
│       Commands · Lifecycle · Coordination   │
└──────────────────────┬──────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────┐
│                 Native Layer                │
│                                             │
│                    Rust                     │
│                                             │
│  Validation · Filesystem Policy · Identity  │
│  Hashing · Journal Foundation · Security    │
└──────────────────────┬──────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────┐
│             Operating System                │
│                                             │
│       Filesystem · Native Dialogs           │
│       Platform APIs · Permissions           │
└─────────────────────────────────────────────┘

Architectural Responsibilities

Presentation Layer

The frontend is responsible for rendering the interface, managing user interaction, presenting application state, and communicating with the native runtime through defined interfaces.

It does not serve as an unrestricted filesystem execution environment.

Application Runtime

Tauri 2 provides the application shell and the communication boundary between the WebView and native code.

Application commands form an explicit interface through which frontend requests can reach privileged native functionality.

Native Layer

Rust is used for system-level functionality where explicit control over data representation, filesystem interaction, validation, and resource lifecycle is important.

The native layer is the intended enforcement point for filesystem policies and security-sensitive operations.

Operating-System Integration

Platform-dependent behavior is isolated behind native integration points. This allows application logic to remain distinct from operating-system-specific implementation details.

Engineering Principles

1. Explicit Trust Boundaries

The WebView and native runtime are treated as separate trust domains.

Communication between them is based on explicit application interfaces rather than unrestricted access to native resources.

2. Least Privilege

Filesystem access should be granted only for the resources required by a particular operation.

User-selected resources and destination permissions are handled through controlled platform interfaces.

3. Fail-Closed Execution

Security-sensitive operations should fail explicitly when required validation, authorization, or integrity conditions cannot be established.

A failed validation must not silently transition into an alternative execution path with weaker guarantees.

4. Data Integrity

File processing is designed around explicit integrity requirements.

Relevant mechanisms include:

- SHA-256 content hashing.
- File identity and metadata validation.
- Staging-oriented output design.
- Explicit operation states.
- Recovery-oriented journal architecture.
- Controlled handling of incomplete or ambiguous operations.

5. Separation of Platform Concerns

The application architecture distinguishes product logic from platform-specific filesystem and permission mechanisms.

This makes platform integration an explicit engineering concern rather than a collection of implicit assumptions inside the UI.

6. Reproducible Engineering

Build configuration, dependency versions, static verification, automated tests, and release workflows are maintained as part of the project.

The intention is to make engineering decisions inspectable and verification repeatable.

Security Architecture

FileForge follows a local-first security model.

Its design focuses on minimizing unnecessary data exposure and controlling access to local resources.

Key security considerations include:

- No FileForge backend is required for the intended local file-processing workflow.
- User-controlled content is treated as untrusted input.
- File extensions and MIME declarations are not considered sufficient proof of file content.
- Filesystem access is mediated by native application boundaries.
- Output operations require explicit authorization and validation.
- Cryptographic operations use authenticated encryption where applicable.
- Integrity-sensitive state transitions are designed to reject inconsistent states.
- Ambiguous recovery conditions must not be silently interpreted as successful operations.

Protected Data Containers

The FileForge product includes a protected-container format based on authenticated encryption.

The documented cryptographic design uses:

- AES-256-GCM for authenticated encryption.
- PBKDF2 for password-based key derivation.
- Salt-based key derivation.
- Authenticated Additional Data (AAD).
- Per-block nonce handling for chunk-oriented container processing.

Cryptographic correctness depends on nonce uniqueness, authentication verification, key handling, and correct implementation of the complete container protocol.

Data Integrity and Operation Lifecycle

Filesystem operations require more than a successful write call.

A reliable output workflow must account for:

1. Resource authorization.
2. Input validation.
3. Destination validation.
4. Operation identity.
5. Controlled staging.
6. Incremental integrity verification.
7. Output publication.
8. Cleanup and recovery.

The project includes a SQLite-backed operation-journal foundation with explicit state transitions, append-only event records, schema identity checks, and recovery-planning logic.

The journal is designed to support auditable operation state and consistent recovery decisions.

This architecture establishes a foundation for transactional file-processing workflows, where an operation's state and the resulting filesystem artifacts must remain consistent.

Technology Stack

Component| Technology
Programming language — native layer| Rust
Desktop framework| Tauri 2
Frontend language| TypeScript
Frontend build system| Vite
Native serialization| Serde
Cryptographic hashing| SHA-256
Operation journal foundation| SQLite
Frontend testing| Vitest
Browser automation| Playwright
Static analysis and formatting| TypeScript, Biome
Build automation| npm scripts, GitHub Actions

Dependency versions are maintained in the project manifests and lockfiles.

Repository Structure

fileforge-desktop/
│
├── src/
│   ├── Application interface
│   ├── Product modules
│   ├── UI components
│   └── Frontend logic
│
├── src-tauri/
│   ├── Rust application entry points
│   ├── Tauri configuration
│   ├── Native command integration
│   └── Platform runtime configuration
│
├── desktop/
│   └── Desktop-specific components
│
├── docs/
│   └── Architecture and engineering documentation
│
├── tests/
│   └── Automated tests
│
├── e2e/
│   └── End-to-end scenarios
│
├── scripts/
│   └── Verification and development automation
│
├── .github/
│   └── CI workflows
│
├── package.json
├── package-lock.json
├── vite.config.ts
├── vite.desktop.config.ts
└── README.md

Development Environment

Requirements

The current development configuration specifies:

- Node.js ">= 24.22.3"
- npm ">= 11.19.1"
- Rust "1.92+"
- Tauri 2 system prerequisites for the target operating system.

Windows development additionally requires the native build dependencies specified by the Tauri toolchain.

Install Dependencies

npm ci

Run Desktop Development Environment

npm run desktop:dev

Build Desktop Application

npm run desktop:build

Frontend Development Server

npm run dev

Verification and Quality

The repository provides dedicated verification commands for frontend correctness, static analysis, tests, and Desktop-specific source checks.

Type Checking

npm run typecheck

Linting

npm run lint

Unit Tests

npm test

Desktop Static Verification

npm run verify:desktop-static

Integrated Verification

npm run verify

Verification is organized around explicit checks rather than relying exclusively on successful compilation.

The project includes checks for source consistency, UI structure, visual assets, operation-journal behavior, and application-specific contracts.

Actual verification results should be associated with the relevant commit, toolchain, and execution environment.

Build and Release

Desktop packaging is managed through the Tauri build system.

The repository includes configuration for Windows installer targets and automation for project verification.

Release artifacts and their supported platforms should be taken from the corresponding published release.

"View Desktop Releases" (https://github.com/ismagilov99/fileforge-desktop/releases)

Project Status

FileForge Desktop is under active development.

The current development branch is focused on consolidating the native application architecture, filesystem security boundaries, operation-state management, and platform integration.

The project is being developed with an emphasis on correctness, explicit security contracts, and reproducible verification.

Related Projects

- "FileForge Web" (https://github.com/ismagilov99/fileforge) — browser implementation of the FileForge product.
- "FileForge Web Application" (https://ismagilov99.github.io/fileforge/) — live web application.
- "FileForge Desktop Releases" (https://github.com/ismagilov99/fileforge-desktop/releases) — published desktop builds.
- "Issues" (https://github.com/ismagilov99/fileforge-desktop/issues) — project issues and development discussions.

License

FileForge Desktop is distributed under the MIT License, subject to the licensing terms of individual components where applicable.

See "LICENSE" (LICENSE) for details.