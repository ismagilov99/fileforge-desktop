## 9. Список тестовых артефактов и доказательств для финального сложного этапа

Сложный этап считается подготовленным к приёмке только когда в архив добавлены соответствующие воспроизводимые доказательства:

1. `package-lock.json`, `src-tauri/Cargo.lock`, их provenance и manifest hashes.
2. Полные CI logs с точной версией Node/npm/Rust/MSVC/Windows SDK/WebView2, runner image, OS build, volume type и exit code.
3. Typecheck/lint/Vitest/Playwright/Vite Web+Desktop build/CSP/Tauri package reports.
4. Cargo fmt/check/test/Clippy/Miri/proptest/fuzz results (включая команды, seed/corpus и crash reproducer).
5. Windows filesystem/ACL/security matrix с отдельным non-admin прогоном.
6. Output Broker transaction tests: crash at each journal state, disk full, cancellation races, no-clobber collision, identity mismatch, >4 GiB and source mutation.
7. Recovery idempotency tests с before/after journal snapshots and output file identities.
8. ZIP/7z/TAR interoperability fixtures, hashes, CRC and malformed corpus.
9. Image metadata/orientation/lossless fixtures, pixel/bitstream comparisons and privacy policy.
10. Audio/video remux codec-container matrix and independent playback validation.
11. LocalSend two-device tests, Windows Virtual Files target app results, Android SAF device/provider results.
12. Accessibility/E2E/performance results with screenshots/reports and test environment descriptions.
13. SBOM, npm audit, cargo audit, cargo deny, license review, package/installers SHA-256 and release notes.
14. Final 38-requirement matrix and finding disposition. Unknown F-15/F-75/F-76/F-77/F-79 may be resolved only after their original report wording is recovered.

---
