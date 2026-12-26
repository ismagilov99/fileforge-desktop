## 4. Отложенные сложные задачи исходного этапа 1 — Foundation + Security

Все пункты ниже переносятся в финальный сложный этап. Простые локальные исправления и документацию разрешено выполнять раньше, но полное принятие этапа 1 не заявлять до прохождения gates.

### 4.1 Воспроизводимая сборка и provenance зависимостей — F-05, F-30, F-32, F-33, F-55, F-60, F-66

1. Получить/создать `package-lock.json` строго для текущего upstream revision на Node `24.22.3` и npm `11.19.1`. Не генерировать lockfile на другой версии npm и не считать случайно созданный lockfile приемлемым.
2. Получить/создать `src-tauri/Cargo.lock` на Rust `1.92.0` для `x86_64-pc-windows-msvc` с проверяемым registry/source state.
3. Проверить lockfile diffs, источник каждого dependency, транзитивные версии, license obligations и yanked/wildcard/Git dependencies.
4. Выполнить чистый `npm ci`, format/lint/typecheck/unit tests, Web build, Desktop Vite build, CSP verification и Playwright E2E.
5. Выполнить `cargo fmt --check`, `cargo metadata --locked`, `cargo check --locked`, `cargo test --locked`, Clippy с warnings denied, Tauri dev/package на Windows MSVC.
6. Выполнить `npm audit`, `cargo audit`, `cargo deny` и SBOM. SBOM писать вне source tree; сохранить исходный файл, команду, tool versions и hash.
7. Исполнить PowerShell `WINDOWS_VALIDATION.ps1`, а не только парсить/просматривать скрипт. Проверить, что после генерации lockfiles/manifest рабочее дерево чистое и изменения явно review/commit-ready.
8. Проверить `staticlib` по реальному desktop/mobile target matrix; не удалять crate type только по предположению.
9. Сверить npm/Cargo lockfiles с upstream revision и manifest; не скрывать внезапное обновление транзитивных зависимостей.

### 4.2 F-09/F-10 — native multi-root и persistent selection session

1. Реализовать настоящую нативную multi-select сессию для нескольких файлов и папок, а не выдавать два раздельных picker-вызова за multi-root.
2. Определить модель session manifest и opaque grants: owner-window binding, ограничения количества, TTL, revoke, lifecycle on window/app close.
3. Глобальный monotonic sequence назначать ровно в момент user acceptance для каждого выбранного элемента, включая несколько файлов, папок, поддеревьев, archive entries и merge inputs.
4. Сохранить sequence через native picker → grant → directory scan → DTO → UI list → Worker preparation → output planner.
5. Реализовать durable selected-item restoration после перезапуска, но не сохранять живые/непрозрачные grant tokens как будто они вечные. После рестарта заново авторизовать источник или корректно обозначить его как требующий повторного выбора.
6. Проверить actual `navigator.locks`, `localStorage`, Web Workers, reload, two-window concurrency и packaged Tauri WebView на поддерживаемых Windows версиях.
7. Добавить тесты на reorder race, duplicate event, same-file double add, batch reservation, stale storage cursor, rollback, exhaustion и window close.

### 4.3 Cache metadata privacy и crash scavenger — F-16, F-73

1. Принять и задокументировать модель конфиденциальности transient filename/metadata manifest: что хранится, какие имена/пути могут попасть на диск, сколько живут, кто может читать.
2. Определить необходимость encryption at rest по threat model. Не добавлять собственную криптографию; если encryption нужен, выбрать auditable library, key source/lifetime и recovery semantics.
3. Реализовать startup scavenger для `fileforge-manifest-*` orphan directories после hard process kill.
4. Scavenger должен идентифицировать каталог и файл по trusted owner, path/handle identity, creation/last-write policy и manifest schema/app identity. Никогда не удалять по одному prefix имени.
5. Не удалять каталог, если identity изменилась, путь стал reparse point, volume не соответствует или состояние неоднозначно; вместо этого quarantine/report.
6. Проверить crash/power loss, stale owner, locked DB/WAL/SHM, partial creation, replacement path и concurrent app instances.

### 4.4 WebView/native trust boundary — F-17, F-78

1. Добавить отдельную политику навигации/origin: разрешённые app origins, deep links, external links, redirects, popup/new-window handling и remote navigation rejection.
2. Разобрать custom protocol, localhost/dev server и packaged origin отдельно; не полагаться на CSP как на замену navigation guard.
3. Все внешние URL открывать через explicit allowlisted system browser flow, не разрешать сторонней странице получать native IPC контекст.
4. Проверить origin spoofing, redirects, encoded schemes, `file:`/`javascript:`/data-like URLs, malformed URL, subframe/popups и window recreation.
5. Выполнить интеграционные тесты внутри packaged Tauri WebView; source assertion недостаточен.

### 4.5 Имена и filesystem semantics — F-11, F-20, F-36, F-42, F-44, F-62

1. Сохранить исходные Windows имена lossless в UTF-16 code units; не заменять оригинальное имя необратимо display sanitizer-ом.
2. Разделить raw source identity/name, safe output component и UI display name. Добавить стабильный collision disambiguator в DTO для отображения разных имён, которые после sanitization совпадают.
3. Определить portable output-name policy: DOS reserved names (`CON`, `PRN`, `AUX`, `NUL`, `COM1…`, `LPT1…` и варианты), trailing spaces/dots, empty/dot components, control chars, Unicode normalization, case-fold collisions, ADS colon, separator handling, path length и component byte/UTF-16 limits.
4. Определить collision policy для file-vs-directory и ancestor-vs-descendant конфликтов независимо от порядка добавления.
5. Квалифицировать NTFS, ReFS, exFAT, FAT32, removable volumes, MTP/virtual devices, SUBST, network shares и namespace roots отдельно. Не объявлять весь Windows filesystem stack одинаково поддерживаемым.
6. Проверить file attributes/tag queries, creation/write/change times, hard links, alternate streams, mount points, symlinks/junctions, reparse tags и sharing semantics.

### 4.6 Directory scan: partial errors и производительность — F-39, F-49, F-50

1. Разделить root failure, inaccessible directory, inaccessible leaf, locked file, deleted-after-enumeration и metadata-query failure.
2. Не представлять частичный manifest как полный успешный список. Добавить typed result/skip diagnostics и UI summary с exact skipped count.
3. Измерить большие wide/deep trees, very wide fan-out, max-depth, metadata information class calls, SQLite staging/pending and file-open chain reconstruction.
4. Проверить `open_file_entry` chain cost и возможность bulk planner handle reuse; оптимизировать только по benchmark evidence.
5. Стрессовать disk reserve/free-space heuristic для scan manifest: это отдельное место хранения, не output free-space preflight.

### 4.7 Security/runtime и исходный triage backlog

1. F-21: выполнить Rust compilation и Windows 12-worker serialized positional-read regression; проверить mutation/source identity и hash semantics.
2. F-22/F-23/F-24: когда появится Output Broker, повторно проверить legacy ZIP/copy paths и удалить/изолировать их так, чтобы никто не мог включить их по ошибке.
3. F-35/F-58: свести исторические ADR/STATUS и два README в согласованную документацию, явно пометив superseded records.
4. F-61: Miri, proptest/property tests, fuzzing для parser/FFI/record readers и security-sensitive code. Сохранить seed/reproducer и crash corpus.
5. F-66: реальный PowerShell validation execution и проверка artifact outputs.
6. F-86: подтвердить crate type по desktop/mobile build matrix.
7. F-18/F-85: проверить grant token lookup и lifecycle на практике; текущий HashMap lookup для случайных 122-bit tokens не считать самостоятельным blocker без доказательства timing side-channel.
8. F-03 не объявлять Clippy ошибкой без реального compiler/lint output. F-01/F-02 отозваны; не возвращать. F-06 output dependencies намеренно отсутствуют, пока output выключен. F-15/F-75/F-76/F-77/F-79 не имеют исходного текста в пакете и не должны быть придуманы — для закрытия нужны исходный оригинальный findings report/источник.

### 4.8 Обязательная Windows acceptance matrix этапа 1

- Чистая Windows 11 x64 среда, стандартная и elevated учётные записи.
- Pinned Node/npm/Rust/MSVC/Windows SDK/WebView2.
- NTFS и ReFS автоматические тесты; exFAT/FAT32/removable/MTP/network/SUBST qualification отдельно, если заявляются как supported.
- Non-admin LocalAppData/cache creation, ACL inheritance, redirected/profile paths, cache-root reparse attempt.
- Junction/symlink/mount/reparse, parent rename/delete/replacement, identity race, ADS, hard links и UNC rejection.
- Locked files, concurrent delete/write/sharing, access denied в directory descendants, root scan failure.
- Zero-byte, sparse, multi-GB и >4 GiB файлы, long Unicode names, wide/deep trees.
- Cancellation/window close/app exit, orphan cleanup, source mutation while hashing.
- Полные logs, exit codes, runner image, volume type, toolchain versions и artifact hashes.

---
