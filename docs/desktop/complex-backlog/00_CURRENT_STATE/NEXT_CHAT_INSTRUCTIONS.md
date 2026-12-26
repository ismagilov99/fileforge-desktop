# Инструкции для следующего чата — FileForge Stage 5/5

## 1. Обязательное чтение и входные артефакты

Сначала открой самый новый `FileForge_Desktop_CURRENT.zip`, `FileForge_Desktop_FULL_SOURCE.md` и `FileForge_Complex_Backlog.zip`. Проверь ZIP CRC, SHA256SUMS внутри backlog, `MANIFEST.sha256`, актуальные `PROJECT_STATUS.md`, `NEXT_STEPS.md`, `FINAL_COMPLEX_STAGE_HANDOFF.md` и `STAGE5_LOCAL_EVIDENCE.md`. Не полагайся на старые сообщения или на файлы из предыдущей сессии, если текущие артефакты доступны.

## 2. Согласованная модель пользователя

- Текущий режим — **единый финальный сложный этап 5/5**, который объединяет все не выполненные сложные задачи направлений 1–4.
- За один пользовательский запрос сделать максимум связанной инженерной работы: аудит → проектирование → реализация → тесты → независимая перепроверка → обновление документов → три финальных артефакта. Не дробить один небольшой пункт на множество микроответов.
- Нельзя обещать бесконечную фоновую работу. Работать в рамках текущего запроса и честно фиксировать то, что не может быть выполнено из-за отсутствующих toolchain/OS/device.
- Не выкидывать сложные задачи, не снижать критерии, не маскировать `NOT RUN` под `PASS`.
- Всегда сохранять все исходные 38 requirement IDs и F-01…F-87. Неизвестные F-15/F-75/F-76/F-77/F-79 не выдумывать.
- **Desktop output остаётся read-only** до прохождения Windows security substrate и реального Output Broker acceptance. Не включать legacy writers или browser fallback.

## 3. Текущий Stage 5 фактический checkpoint

### Сделано в исходниках

1. Добавлен внутренний SQLite operation journal с guarded state machine, append-only events, schema identity/version/fingerprint, input manifest, checkpoint/progress, cleanup/quarantine state и pure recovery planner. Модуль не зарегистрирован как Tauri write command.
2. Checkpoint offset и prefix SHA-256 обязаны продвигаться совместно. Rust API запрещает repeated offset; SQL trigger блокирует digest-only update и offset-only advance.
3. Recovery planner переводит пропавший staging object после `TempCreated`/`Writing` в quarantine; `RecoveryRequired` zero-byte object можно завершить без output только при отсутствии persisted/observed proof of creation. Rust tests на эти ветки authored, но NOT RUN.
4. Open path сравнивает все application-owned `sqlite_master` table/index/trigger definitions с fresh in-memory DB из embedded schema, а не доверяет только stored fingerprint. Rust tamper/reopen test authored, NOT RUN.
5. Journal verification использует `PRAGMA integrity_check(1)` и отдельный `PRAGMA foreign_key_check`. Полный integrity scan дороже; performance profiling и retention limits обязательны до production.
6. Созданы Python/SQLite независимые регрессии: **23 PASS / 0 FAIL** (`python -B scripts/test_operation_journal.py -v`). Это проверяет реальный SQL schema/triggers на host SQLite, но не rust/rusqlite wrapper и не Windows I/O.
7. Тесты подключены к npm verify, desktop static aliases, Linux CI, lock-preparation CI и Windows CI.

### Остаток и стоп-факторы

- Текущий integrated static audit: **412 PASS / 0 FAIL / 2 NOT RUN**. Два NOT RUN — post-build Desktop CSP (`dist-desktop/` отсутствует) и Cargo metadata/lockfile (Rust/Cargo/Cargo.lock отсутствуют). Manifest: **286 managed files** на последней проверенной точке; пересчитай после новых изменений.
- Project records **67 PASS**, feature source audit **79 PASS**.
- Processing core **22 assertions PASS**; ZIP **78 assertions + 1,024 deterministic mutations PASS**; theme contrast **102 pairs PASS** + negative-path test; SBOM path regression PASS; SQLite schema/core smoke PASS.
- Полный `npm run verify` прошёл processing core, ZIP, все 23 SQLite tests, contrast positive/negative, manifest check, затем остановился на `format:check`: Biome отсутствует (`exit 127`). После этого lint/typecheck/Vitest/Vite build/Playwright/npm audit не достигнуты.
- Latest parser-only checks: TypeScript 63 файла, JavaScript 9 файлов, Python AST 7 файлов, JSON 6, TOML 6 и YAML 5 — PASS. Это не typecheck/build.
- Среда: Linux x86_64, Node 22.16.0, npm 10.9.2, Python 3.13.5, SQLite 3.46.1. Проект pins Node 24.22.3/npm 11.19.1/Rust 1.92.0. Нет `node_modules`, package-lock, Cargo.lock, Rust/Cargo/rustfmt, PowerShell, MSVC/Windows SDK/WebView2, Android SDK/device. DNS/toolchain downloads недоступны. Chromium headless DOM probing timed out. Всё перепроверить в новом окружении — не считать ограничения постоянными.

## 4. Следующие зависимости работ (не пропускать)

### A. Stage 1 — Windows security substrate
- Package/Cargo lockfiles generated and reviewed under exact pinned versions; Node/Rust build gates.
- F-09/F-10 native multi-root picker and persistent selected-item restoration; no ephemeral grants persisted.
- Cache privacy, owner/DACL/ancestors, crash scavenger; WebView origin/navigation guard; UTF-16 names and DTO identity mapping.
- Handle-relative no-follow path traversal, TOCTOU, reparse/junction policy, identity-based cleanup, ACL/ownership/sharing, inaccessible tree behavior, portable names, metadata.
- NTFS/ReFS + non-admin Windows tests: source replacement, rename/delete, permission revoke, AV/share violation, network/removable volumes, disk full, process/power loss. Miri/property/fuzz and independent security review.
- Recover original evidence for unknown F-15/F-75/F-76/F-77/F-79.

### B. Stage 2 — actual secure Output Broker
- Replace path-based SQLite constructors with a verified private app-data directory, owner/DACL/ancestor proof and safe DB + rollback journal/sidecar open strategy (custom VFS or reviewed handle-relative approach). `SQLITE_OPEN_NOFOLLOW` alone is not enough.
- Implement Windows handle-relative writer: exclusive same-volume staging, bounded streaming, FlushFileBuffers, read-back/hash, no-clobber publication, identity-bound cleanup and durable directory metadata.
- Implement real recovery executor (planner now pure only), crash-idempotency and fault injection for every journal state, cancellation races, disk full, collisions, source/destination mutation, >4GiB/sparse files.
- Only then wire Copy/Move, archive/text/image writes and progress/speed/ETA. No path-based fallback.

### C. Stage 3 — processing engines
- ZIP64, AES-256/KDF/key lifecycle, split/join, SFX policy, 7z/TAR variants, archive browse/search/edit/merge/repack, EXIF/privacy, orientation/lossless conversion, audio/video remux, CP1251/KOI8/CP866 conversions.
- Independent archiver/codec interoperability, malformed corpus, true coverage-guided fuzzing, resource exhaustion, cancellation/backpressure/bounded parallelism. Current 78 ZIP assertions and deterministic mutations are not full fuzz/format acceptance.

### D. Stage 4 — integration and release
- Bind UI only to accepted native operations; queue, progress/speed/ETA, cancellation/error/recovery, virtualization and capability states.
- LocalSend discovery/trust/pairing/protected transfer with two devices.
- Windows COM Virtual Files with STA/delayed rendering and target-app interoperability.
- Android SAF URI grants/provider lifecycle on real device.
- Playwright/axe/assistive technology, performance, clean install/upgrade/uninstall, signing, SBOM, dependency/license/security audits and release evidence.

## 5. Journal-specific caveats

- `OperationJournal::create_new/open_existing` remain path-based scaffolding. Create-then-reopen race, parent ancestors, DB leaf and SQLite sidecars are not secured by current code. Do not wire to production.
- `verify_schema_objects_match_compiled_schema` + `integrity_check(1)` + `foreign_key_check` are source-authored; Rust is not compiled/tested in present environment. Python tests verify SQL and comparison concept only.
- Full `integrity_check` complexity/cost must be benchmarked with defined journal retention/size caps.
- Recovery planner is pure decision logic; not an executor. Never delete or rename using names alone.

## 6. Visual reference checkpoint (2026-12-23)

- The current web UI has been refactored to a full-width desktop shell with a left vertical tool rail and a responsive horizontal mobile rail. This is a closer structural match to `public/visual-references/03_Orbital.webp`, not a pixel-identical implementation.
- The supplied Orbital screenshot also shows a real file-browser/tree, archive inspector, media preview strip, transfer queue/progress and LAN/LocalSend device panel. These are not all implemented as integrated, functional desktop features. Do not add decorative fake controls to imply they work. Track their functionality and acceptance independently.
- The application icon follows the separate refractive F/logo concept in `04_FileForge_Orbital_Refractive_Catalyst_Logo.webp`. Tauri icon sizes, browser favicon/ICO, Apple touch icon and the 128px UI brand asset are checked by `scripts/verify_visual_assets.py`. The simplified glyph visible in the screenshot's top-left corner is not the same artwork as the dedicated logo concept.
- The Desktop sidebar now hosts the native read-only directory manifest with depth indentation and paged loading; the header folder button uses the same native picker. It is not a full expandable tree/breadcrumb implementation. The Web profile keeps those native-only controls hidden. Do not treat the manifest as write authority or multi-root selection.
- Chromium screenshot/render verification timed out in the available environment. Source/CSS checks are not a visual runtime PASS; verify rendering in supported browsers and on Windows before claiming parity.

## 6.1 Latest reproducible visual/package checkpoint (2026-12-23)

- `scripts/verify_visual_assets.py`: 30 PASS.
- `scripts/verify_integrated.py`: 412 PASS / 0 FAIL / 2 NOT RUN (built Desktop CSP and Cargo metadata/lockfile).
- Manifest: 286 managed files; project ZIP: 287 entries; embedded backlog: 66 files plus `SHA256SUMS.txt`; standalone backlog: 67 entries. Four original visual references pass SHA-256/size checks.
- Source bundle regeneration, project/backlog ZIP CRC and byte parity pass. This does not imply a browser screenshot, Vite/Tauri build, Windows runtime, or release acceptance.

## 7. Mandatory final delivery — exactly three files

1. `FileForge_Desktop_CURRENT.zip`: complete project, all binary assets, docs/tests, manifest and embedded `docs/desktop/complex-backlog/`.
2. `FileForge_Desktop_FULL_SOURCE.md`: every UTF-8 source/docs/test file embedded, binary files indexed with byte size + SHA256. This is a separate artifact and is intentionally not duplicated inside the project ZIP.
3. `FileForge_Complex_Backlog.zip`: byte-identical standalone copy of embedded backlog folder, including its `SHA256SUMS.txt`.

Before delivery: run `python scripts/package_handoff.py`; this regenerates backlog sums and manifest, builds the sorted project ZIP, generates the separate source Markdown and standalone backlog ZIP, then runs the independent handoff verifier. Also rerun the available app/static audits. Give SHA256 values in response, but do not produce a fourth checksum artifact.
