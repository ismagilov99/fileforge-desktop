## 7. Отложенные сложные задачи исходного этапа 4 — Product Integration + Release

### 7.1 Full UI integration and requirement honesty

- Connect native capabilities to actual screens only after command contracts and native tests pass.
- Add destination/source selection, multi-root queue, operation queue, status, progress, MB/s/ETA, skip/error detail, cancellation and result actions.
- Keep controls hidden/disabled when capability is absent; do not let UI imply functionality exists just because a tab or enum exists.
- Virtualize large file/archive listings; avoid DOM explosion and memory spikes.
- Validate all three themes against the original reference images in actual browser and packaged WebView; preserve original image files byte-for-byte.

### 7.2 LocalSend / LAN — requirement 5

- Confirm exact protocol compatibility and license/trademark constraints before describing it as LocalSend-compatible.
- Implement discovery, pairing, user trust, device identity, session expiry, TLS/encryption, replay protection, bounded transfer and cancellation.
- Define LAN threat model: hostile Wi-Fi, spoofed discovery, MITM, stale pairing, malicious peer, partial transfer and disk exhaustion.
- Test two actual devices on isolated networks, including interrupted transfer and wrong/untrusted device rejection.

### 7.3 Windows Virtual Files / drag-out — requirement 38

- Implement Windows COM `IDataObject`, `FILEGROUPDESCRIPTOR`/`FILEDESCRIPTOR`, `FILECONTENTS`, delayed rendering and stream lifetime.
- Respect COM apartment/STA requirements, reference counting, thread marshaling, cancellation and deterministic resource cleanup.
- Avoid eager materializing all outputs just to start drag; support large outputs through streams.
- Test interoperability with Telegram Desktop, browsers, email clients and Windows Explorer; test target cancellation, repeated reads and app exit while drag is active.

### 7.4 Android Storage Access Framework

- Implement a separate Android provider based on SAF URI grants, persisted URI permissions, document tree traversal and provider streams.
- Do not reuse Windows path grants or assume a path exists for a content URI.
- Define cancellation, provider failures, metadata limitations, document replacement and permission revocation.
- Build and test on Android SDK/emulator plus physical devices and real document providers.

### 7.5 Accessibility, performance and release

- Run Playwright E2E, keyboard-only, screen-reader/ARIA, contrast and focus-order tests on supported themes/viewport sizes.
- Run performance benchmarks on wide/deep trees, large archive catalogues, image batches, long text merges and large-file operations; measure memory, handles, throughput and responsiveness.
- Test clean Windows install, upgrade, uninstall, data retention and rollback. Validate WebView2 runtime requirements and signed installer.
- Run Android app build/sign/install separately from Windows desktop.
- Complete security review, SBOM, dependency provenance, signing, checksums and incident/debug logs with privacy-safe redaction.
- Reconcile all 38 requirements and findings. Each requirement must be `VERIFIED` with target evidence or explicitly `NOT IMPLEMENTED/UNSUPPORTED` with corresponding UI gate.

---


### Simple-work checkpoint (2026-12-23)

- Extended accessibility E2E coverage from four tabs to all five panels, including SHA-256; added tab/tabpanel relationship assertions, ArrowLeft wrapping, Home/End navigation, selected-tab uniqueness, theme persistence after reload, skip-link keyboard behavior, and explicit progressbar range checks. These Playwright tests are authored but NOT RUN in the current authoring environment because project dependencies are absent.
- Fixed the SHA-256 indeterminate progressbar markup to declare `aria-valuemin="0"` and `aria-valuemax="100"`, matching the other progress indicators.
- Strengthened forced-colors keyboard focus styling so component-level outline resets cannot suppress the system Highlight outline.
- Added a compact 320–360 px header treatment and expanded the responsive E2E matrix to 320/360/375/440 px. The Playwright viewport checks are authored but NOT RUN here.
- Corrected Warm Sand text-token contrast: muted, accent, accent-strong, success and warning colors were darkened. Added `scripts/check-theme-contrast.mjs`, checking 102 foreground/background pairs across three themes against the WCAG AA 4.5:1 normal-text threshold; this standalone Node test executes locally and passes. Added `scripts/test-theme-contrast.mjs`, which deliberately lowers a Warm Sand token in a temporary stylesheet and verifies the checker rejects it; both commands are wired into verify and all four CI/release workflows.
- This local slice does not implement LocalSend, Windows COM Virtual Files, Android SAF, native operation-queue UI, virtualization, clean-machine installer/upgrade or actual screen-reader/device qualification. The original Stage 4 acceptance gate remains OPEN.
