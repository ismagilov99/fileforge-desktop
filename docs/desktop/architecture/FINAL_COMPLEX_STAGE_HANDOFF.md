# FileForge — единый handoff для финального сложного этапа

**Дата фиксации пользовательского решения:** 23 декабря 2026 года  
**Текущая точка:** единый финальный сложный этап 5/5; простые проходы направлений 1–4 выполнены, исходные acceptance gates остаются открытыми  
**Назначение документа:** сохранить между чатами полный объём сложных задач этапов 1–4, которые не следует растягивать на множество мелких запросов. Эти задачи собираются в один отдельный финальный рабочий этап — **«Финальный сложный этап: интеграция, безопасность и полная квалификация»**.

> Этот документ — обязательная передача контекста для следующих сессий разработки. Перед изменениями следующая сессия должна открыть текущий ZIP, прочитать этот файл и сверить перечисленные пункты с актуальным исходным кодом. Этот список — backlog и критерии, а не утверждение, что перечисленные функции уже существуют.

---

## 1. Новое обязательное правило организации работы

Пользователь изменил порядок выполнения проекта. Нужно следовать именно этой модели, не возвращаясь самовольно к прежнему режиму бесконечных мелких контрольных точек.

1. **Один запрос = одна рабочая попытка одного этапа.** Это одна полноценная рабочая попытка одного текущего этапа. В рамках одного запроса нужно исследовать связанные части проекта, выполнить все простые и безопасные задачи текущего этапа, провести проверки, исправить найденные ошибки и собрать один актуальный полный ZIP. Не дробить один небольшой шаг на несколько запросов и не выдавать ZIP после каждой мелкой правки.
2. **Не блокировать продвижение сложными задачами.** Если задача требует недоступной платформы, значительной новой архитектуры, рискованного изменения файловой системы, внешнего оборудования, утверждения криптографического/лицензионного профиля или полноценной интеграции, её не имитировать и не выполнять поверхностно. Зафиксировать её в этом документе с причиной, зависимостями и точными критериями приёмки.
3. **Продвигаться по простому потоку этапов 1 → 2 → 3 → 4.** В каждом из четырёх этапов выполнять доступную простую работу, не пытаясь любой ценой закрыть его самые тяжёлые задачи. После прохождения простого потока сформировать отдельный финальный сложный этап, который объединит весь отложенный backlog из этапов 1, 2, 3 и 4.
4. **Финальный сложный этап должен быть одним крупным запросом пользователя.** В нём нужно решать связанные тяжёлые задачи как единый инженерный пакет: сначала аудит и архитектурный план, затем реализация, интеграция, системные тесты, независимый аудит и один итоговый ZIP. Не распылять их обратно на десятки несвязанных «следующих шагов».
5. **Сохранять четыре исходных направления и 38 требований.** Облегчение очередности не означает исключение требований, изменение их содержания, уменьшение security gates или переименование незавершённых функций в готовые.
6. **Разделять «простая часть выполнена» и «этап принят».** Этап 1 технически остаётся не принятым по исходным acceptance criteria. По решению пользователя можно переходить к простому потоку этапа 2, но запрещено объявлять этап 1 полностью закрытым. То же правило применяется к этапам 2–4.
7. **Каждый результат — полный проект, не патч.** В конце каждого рабочего запроса отдавать единый ZIP с исходниками, ресурсами, тестами, документацией, матрицами, manifest, полным source bundle и контрольной суммой. ZIP должен быть собран из одного актуального рабочего дерева и независимо проверен.
8. **Никаких выдуманных PASS.** Статический анализ, парсинг YAML, тестовый harness и исходный Windows-тест — разные уровни доказательств. Тест, который не запускался, маркировать `NOT RUN`/`BLOCKED`; код, который не компилировался, не считать проверенным runtime-кодом.
9. **Не включать Desktop-запись преждевременно.** До завершения Output Broker, durable journal/recovery и обязательных Windows acceptance gates любые Desktop-функции записи, копирования, перемещения, создания архивов и извлечения файлов остаются отключёнными. Никакого fallback на произвольные frontend paths или старые write handlers.
10. **Не задавать повторно уже известные вопросы.** Использовать текущий ZIP, документы и зафиксированные решения. Уточнение требуется только если объективно отсутствует критическая информация, которую нельзя восстановить из проекта.

---

## 2. Перестроенная последовательность выполнения

Это не замена исходного четырёхэтапного roadmap. Это новая политика очередности: простой поток выполняется первым, сложный backlog собирается в один финальный пакет.

| Очередь | Направление | Что делать в обычном запросе | Что не делать в этой очереди |
|---|---|---|---|
| 1 | Foundation + Security (исходный этап 1) | Только оставшиеся локальные, безопасные, малозатратные исправления, документация и автоматизация, не требующие полноценной Windows qualification. | Не имитировать native multi-root, Windows runtime, lockfiles, ACL, TOCTOU, filesystem matrix или Miri/fuzz результаты. Их перенести в финальный сложный этап. |
| 2 | Output Broker + Core Operations (исходный этап 2) | Сделать простые изолированные подготовительные элементы и regression coverage, которые не создают файлов и не обходят security boundary. | Не создавать «почти работающий» writer, не включать Copy/Move/ZIP/export и не выдавать статическую схему за durable journal/recovery. |
| 3 | Processing Engines + Formats (исходный этап 3) | Довести простые проверки существующих Web-профильных функций, документацию форматов, небольшие чистые тестируемые улучшения без новых парсеров/кодеков. | Не подключать непроверенные 7z/TAR/AES/медиа библиотеки, не обещать lossless/metadata-preserving поведение без соответствующих тестов. |
| 4 | Product Integration + Release (исходный этап 4) | Выполнить локальные UI, документационные, доступностные и тестовые исправления, не требующие системной интеграции. | Не заявлять LocalSend, COM Virtual Files, Android SAF, clean-machine release или полную accessibility/E2E qualification без реальных целевых тестов. |
| 5 | **Финальный сложный этап** | Одним запросом пользователя последовательно спроектировать, реализовать, связать и квалифицировать весь накопленный тяжёлый backlog всех четырёх направлений. | Не пропускать критерии безопасности ради скорости; не объявлять неподдерживаемые платформы проверенными. |

### Терминология статусов

- `DONE — SIMPLE SCOPE`: простые задачи соответствующего направления выполнены в рамках облегчённого потока; исходный полный acceptance gate не закрыт.
- `DEFERRED — FINAL COMPLEX STAGE`: тяжёлая задача сознательно сохранена для единого финального пакета.
- `VERIFIED`: функция и её критерии реально прошли необходимые целевые проверки.
- `NOT RUN` / `BLOCKED`: проверка или функция не выполнена в текущем окружении.
- `NOT IMPLEMENTED`: реализации нет.

Не использовать `DONE` без уточнения `SIMPLE SCOPE`, если обязательные тяжёлые gates остаются открыты.

---

## 3. Состояние проекта, которое следующая сессия должна считать исходным

### 3.1 Технологическая база

- Проект: FileForge 5.5.2, исходный frontend восстановлен; Desktop-кандидат построен на Tauri v2 + Rust.
- Основная структура: `src/`, `src-tauri/`, `tests/`, `e2e/`, `docs/`, `.github/workflows/`.
- Текущий ZIP — единственный источник истины для продолжения. Не полагаться на более старые архивы или число файлов, упомянутое в предыдущих сообщениях.
- В проекте сохранены оригинальные визуальные ресурсы, upstream snapshot и provenance.
- Веб-профиль имеет работающие в исходниках image/text/ZIP/merge workflows, но фактические сборки/запуски зависят от pinned dependencies.

### 3.2 Desktop security/output boundary

- В Tauri зарегистрированы opaque-grant команды выбора входных файлов/папок, чтения каталогов и SHA-256, а также выбор destination directory.
- Destination picker выдаёт отдельный `OutputDirectory` grant, привязанный к окну и предназначенный для `CopyDestination`. Он хранит проверенный native directory handle и цепочку родителей.
- Этот grant **не является Output Broker**: реальной команды создания, записи, flush, publish, replace или cleanup результата нет.
- Desktop output UI и общий browser-download boundary намеренно блокируют output-пути в Tauri Desktop. Добавлен отдельный Vitest regression test, который должен подтвердить отказ browser-download fallback до создания object URL; тест написан, но пока NOT RUN из-за отсутствия Vitest в среде. Это нужно сохранять до полного допуска Output Broker.
- Не восстанавливать legacy `copy_items`/`create_zip`, не принимать absolute paths от WebView и не добавлять path-based fallback.

### 3.3 Directory broker и grants

- Native directory discovery использует Windows handle-oriented код, SQLite manifest и paginated read-only listing.
- Временный directory manifest является metadata для сканирования, а не output journal. Не переиспользовать его для долговечного состояния файловых операций.
- Grant registry имеет owner-window scope, TTL, capacity, kind/use binding и lifecycle cleanup.
- `DirectoryOperationRegistry` пока обслуживает cancellation долгих directory scans. В текущем простом проходе добавлено дополнительное regression coverage для capacity, window isolation, owner-bound cleanup и повторного использования ID. Rust-тесты остаются `NOT RUN` без Rust toolchain.
- `VerifiedFile::read_at` сериализует вызовы Windows `seek_read` внутренним mutex; сырой `File` наружу не выдаётся. 12-worker regression test существует в исходниках, но его Windows runtime результат не подтверждён.

### 3.4 F-09 / пользовательский порядок добавления

- Web-профиль распределяет BigInt sequence как decimal string при событии добавления; диапазон batch резервируется до асинхронной подготовки.
- Для persistent mutations используются Web Locks; отсутствие API приводит к fail-closed поведению.
- Web directory picker сохраняет дерево одного выбранного root за одну операцию; это не нативный multi-root picker.
- Native multi-root file+folder session и durable restoration выбранных элементов между перезапусками отсутствуют.

### 3.5 Текущая матрица функций

На последнем подтверждённом checkpoint было: **21 PARTIAL / 16 NOT IMPLEMENTED / 1 NOT VERIFIED**. Не считать ни одно требование полностью VERIFIED для выпуска Windows Desktop. При начале следующей сессии обязательно заново посчитать статусы по `docs/desktop/AUDIT/REQUIREMENTS_38_CURRENT.csv` и исходному ZIP.

### 3.7 Последнее простое обновление этапа 2 (2026-12-23)

- В Web download boundary добавлена строгая проверка basename: отвергаются Windows ADS через `:`, зарезервированные DOS device names (`CON`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, superscript COM/LPT aliases, `CONIN$`, `CONOUT$`), path separators/invalid filename chars, C0/C1 controls, bidi controls, malformed UTF-16, non-NFC Unicode и завершающие dot/space. Проверка выполняется до `URL.createObjectURL`; имя не исправляется молча.
- В `tests/download.test.ts` записана Vitest attack/regression matrix для перечисленных имён и не-Blob payload. Тесты написаны, но не были исполнены, поскольку проектный Vitest/node_modules отсутствуют.
- `WorkerProgress.percent` нормализуется отдельной чистой функцией: принимаются только конечные числа, значение ограничивается диапазоном 0–100. Это процент хода локальной Worker-задачи, не bytes/s, не байты Output Broker и не ETA. Добавлены unit tests для границ и некорректных payloads; Vitest не запускался.
- Интегрированный статический auditor дополнительно требует, чтобы активный `commands/output.rs` экспортировал только `pick_output_directory`/`revoke_output_directory` и не содержал create/write/publish/rename/delete/copy реализацию. Это регрессионный запрет на случайную активацию частичного writer, не доказательство отсутствия всех возможных побочных эффектов в скомпилированном приложении.
- Эти изменения относятся к простому, локально проверяемому слою; они не уменьшают перечень финального сложного этапа. Output Broker, durable journal, crash recovery, byte-level progress/ETA, Copy/Move, archive outputs и Windows failure-injection matrix остаются обязательными и не реализованы.

### 3.6 Известные ограничения среды предыдущих сессий

Ранее использовавшаяся среда имела Linux x86_64, Node 22.16.0, npm 10.9.2, global TypeScript и Python, но не имела Node 24.22.3/npm 11.19.1, `node_modules`, Rust/Cargo, MSVC, PowerShell, Windows, WebView2 и Android toolchain. Сеть/DNS для установки pinned toolchain была недоступна. Эти ограничения могут измениться в новом чате/среде: проверять фактическое окружение заново, не переносить старые ограничения автоматически.

---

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

## 5. Отложенные сложные задачи исходного этапа 2 — Output Broker + Core Operations

Это крупнейший архитектурный блок. До его завершения Desktop output должен оставаться заблокированным.

### 5.1 Output Broker — единственная точка native write

1. Принимать только opaque output grant ID, operation ID и validated relative components/plan, подготовленные native planner-ом. Никаких абсолютных путей от WebView.
2. Разделить source grant и destination grant. Проверять window owner, expiry, kind/use, one-shot semantics и revoke race.
3. Все компоненты открывать относительно закреплённых родительских handles с no-follow semantics; сверять file/volume identity. Не переходить на `std::fs` path traversal при любой ошибке.
4. Открывать output leaf с минимальными правами; не выдавать raw handle frontend.
5. Генерировать temp name только native random source, создавать exclusive и только в нужном destination directory.
6. Не использовать `exists()` → `rename()` как no-clobber; исключить concurrent publisher race.
7. Не разрешать overwrite/replace по умолчанию. Отдельная replace policy требует review, UI confirmation и tested rollback.

### 5.2 Transactional publication protocol

1. **Plan:** validate destination identity, component names, collisions, expected output sizes, format parameters, source identities and free-space policy.
2. **Reserve:** create an operation-specific exclusive staging file in the final parent directory.
3. **Write:** stream bounded chunks from verified sources; propagate backpressure; check cancellation at every read/write boundary.
4. **Flush:** flush output handle and journal state; do not treat successful WriteFile as commit.
5. **Verify:** read back via verified handle; compare exact byte count and SHA-256; re-check parent/output identities and all required metadata.
6. **Publish:** same-directory handle-relative no-replace rename; collision is a typed error.
7. **Complete:** persist final file identity, size, hash and terminal journal state. UI success is allowed only after durable completion.
8. **Cleanup:** delete only the exact temporary file whose parent identity and file ID match the journal. If uncertain, preserve/quarantine, do not delete by name.

### 5.3 Durable operation journal / recovery / Resume — requirements 13, 15, 16

1. Create a journal separate from `directory_broker::manifest` and its transient scan lifecycle.
2. Use durable transaction settings and explicit states: `planned`, `temp_created`, `writing`, `flushed`, `verified`, `published`, `completed`, `cancelled`, `failed`, `recovery_required` (plus documented retry states if needed).
3. Define schema versioning, migration, operation ownership, destination identity, temporary file identity, source identities, expected/actual bytes, hash/chunk checkpoints, timestamps and terminal error.
4. Recovery must be idempotent. Inspect only operation IDs and files owned by that journal; compare parent and file IDs before acting.
5. If state is ambiguous, quarantine and report. Never guess whether publication succeeded.
6. Resume only when source identity/content and staging state can be verified; otherwise restart safely or fail with actionable reason.
7. Test process kill/power interruption at every transition, including between physical flush and journal commit, between rename and journal commit, and after journal completion.
8. Define retention/cleanup, corrupt journal, partial migration, concurrent app instance and locked journal behavior.

### 5.4 Copy / Move / directory outputs — requirement 9

1. Copy recursively from pinned input manifest to destination handle, respecting names/collisions and preserving source files.
2. Define Copy semantics for locked/unreadable files: typed skip/report only where allowed; structural/path identity issues abort. Do not silently report partial copy as complete.
3. Define Move safely. Same-volume rename and cross-volume copy+verify+delete are separate operations; source delete only after durable destination verification and explicit policy.
4. Preserve source timestamps/attributes according to explicit metadata contract, not accidental defaults.
5. Handle hard links, symlinks, junctions and reparse points by explicit policy. Do not follow unsafe entries.
6. Support cancel, progress, ETA, source mutation detection, disk full, destination changed/renamed, process exit and recovery.

### 5.5 ZIP create / extraction / selected-entry extraction — requirements 3, 18, 19, 25

1. Integrate current ZIP engine behind Output Broker; no Blob download fallback in Desktop.
2. Create archive streaming without materializing the full ZIP output in RAM. Preserve validated order and folder structure; support empty folders.
3. Extract full archive and selected entry through same broker. Validate central/local header agreement, path traversal, absolute paths, drive prefixes, ADS, symlink/special file, file/directory conflicts, Unicode and collision behavior.
4. Decide ZIP64 support, data descriptors, unsupported compression methods and encryption policy. Reject unsupported input cleanly.
5. Apply CRC plus final size/hash read-back at output boundary; test malformed/corrupt archives and decompression bombs/resource limits.
6. Test cross-tool interoperability (e.g. Windows Explorer and at least one independent ZIP implementation) on pinned fixtures.

### 5.6 Text / merge / image outputs — requirements 1, 2, 4, 12, 17

1. Route TXT/MD/HTML/JSON/CSV/XML/text-merge output through broker, never generic browser download.
2. Route image conversions and image-to-ZIP through broker when Desktop mode is active.
3. Define byte-level metadata/signature policy: timestamps, comments, archive extras, application/service signatures, EXIF/XMP/IPTC, color profiles and output reproducibility.
4. Define source/destination metadata preservation policy, with explicit supported and unsupported attributes.
5. Add golden byte fixtures and independent readback tests. Compare output names, sizes, hashes, line endings and metadata exactly.

### 5.7 Space, streaming, backpressure, resources and progress — requirements 7, 8, 10, 11, 13

1. Estimate required space with known input sizes plus format overhead, journal/temp reserve and safety margin; explain estimate limitations.
2. Do not treat preflight as a reservation. Handle disk-full after preflight at every write/flush/journal/publish stage.
3. Design bounded pipeline: fixed-size chunks, bounded queues, backpressure and bounded worker concurrency; no whole-file/full-output materialization.
4. Track bytes read/written/verified, current file, total-known/unknown, retries/skipped inputs, throughput smoothing and ETA confidence.
5. Keep UI progress monotonic without fabricated percentages. ETA must be absent/unknown when denominator is unknown or rate unstable.
6. Define cancellation cleanup and process shutdown; do not delete a replacement temp file after identity change.
7. Stress memory, handles, threads, disk pressure and huge directories; document actual resource caps rather than claiming unlimited size/count.

### 5.8 Output opening and external result handling — requirement 37

- Implement open/reveal output only after operation journal records a verified published output identity. Use strict allowlist and validated result grants; reject arbitrary user-provided paths and untrusted URLs.

### 5.9.1 Stable typed error mapping

Before implementing UI error reporting, finalize the planned error vocabulary in `OUTPUT_BROKER_DESIGN.md`. It includes invalid/expired grant, access denied, source/destination identity change, name conflict, unsupported filesystem, disk full, cancellation, read-back verification mismatch, recovery-required and generic I/O failure. The wire envelope must use stable codes plus operation/stage/retryability metadata; it must not return raw absolute paths, arbitrary OS error strings or unfiltered Win32/NTSTATUS values to the WebView. Retryability is allowed only when it cannot duplicate or overwrite a committed result. The current list is design-only until mapped from actual Windows error cases and covered by tests.

### 5.9 Stage 2 mandatory test matrix

- no-clobber conflicts and simultaneous competing publishers;
- reparse/junction swap at every parent and final component;
- parent rename/delete while grant live; verify no path redirection;
- volume/mount substitution and unsupported FS;
- >4 GiB streams, sparse files, Unicode/long paths, file/directory path conflicts;
- disk full at plan/reserve/write/flush/journal/verify/rename/cleanup;
- cancellation and hard process kill at every journal transition;
- readback hash/size mismatch; source mutation and source deletion;
- cleanup refuses replacement file with mismatched file ID;
- crash restart and repeated recovery prove idempotency;
- standard-user permission denial, locked files and concurrent filesystem mutation;
- Windows NTFS first; ReFS/exFAT/FAT32/removable/network separately qualified.

---

## 6. Отложенные сложные задачи исходного этапа 3 — Processing Engines + Formats

### 6.1 ZIP advanced behavior

- Finish ZIP capability policy: STORE/DEFLATE, levels 1–9, ZIP64, data descriptors, unsupported methods, Unicode extra fields and timestamps.
- Validate archive-without-extracting against malformed local headers, central directory, CRC, size mismatch, overlap, duplicate entries and decompression bombs.
- Add parser fuzzing, corpus minimization and interoperability fixtures.
- Implement archive search at scale with virtualized results and measurable complexity.
- Implement archive edit/rewrite and archive-to-archive merge only through transactional broker rewrite, preserving supported metadata and making unsupported metadata loss explicit.
- Implement repack/format conversion only after secure streaming adapters exist.

### 6.2 Encryption, split volumes and SFX — requirements 20, 21, 28

- Select a supported ZIP AES-256 profile only after security/interoperability review. Specify AES mode/profile, PBKDF2/KDF parameters, salt/verifier handling, password lifetime, key zeroization limits, wrong-password errors and compatibility.
- Do not claim AES support from generic ZIP crypto or weak legacy ZipCrypto.
- Define split-volume naming, numbering, index/manifest, checksums, missing/duplicate/out-of-order parts and interrupted joins.
- Treat SFX EXE as a separate signed-executable product feature: executable generation, code signing, trust/reputation/AV, installer provenance, malware scanning and user confirmation. Do not generate unsigned executables as a casual archive option.

### 6.3 7z / TAR families — requirement 22

- Select maintained/audited libraries for 7z, TAR, TAR.GZ, TAR.BZ2, TAR.XZ; review API safety, licenses, supply chain and native dependencies.
- Define format capabilities, compression profiles, links/special entries, long names, sparse files, ownership/permissions, timestamps and unsupported metadata.
- Apply same path/name policy, limits, streaming and Output Broker publication.
- Add per-format golden fixtures, malformed corpus, independent interoperability, >4 GiB and high-compression-ratio resource tests.

### 6.4 Image metadata / EXIF / lossless operations — requirements 1, 12, 31, 32, 33

- Define a metadata privacy contract for EXIF, GPS, XMP, IPTC, ICC/color profile, orientation, timestamps and application tags.
- Implement correct orientation from explicit metadata, not unspecified browser defaults.
- Implement metadata-preserving conversion only when codec supports it and round-trip tests prove behavior.
- Implement lossless JPEG transforms/rotation or document exact unsupported transforms; no Canvas round-trip may be labelled lossless.
- Separate pixel-lossless and bitstream-lossless claims; test pixel equality, color profile and encoded bytes as appropriate.
- Use safe, maintained image parsing/writing libraries; fuzz metadata and malformed image structures; stress pixel dimensions/memory/animation.

### 6.5 Audio/video remux — requirement 34

- Define remux as container repacking without codec transcoding; enumerate supported containers and codec combinations.
- Select demuxer/muxer dependencies and review licenses, security history, native builds and supply chain.
- Preserve streams, timestamps, chapters, subtitles, attachments and metadata only where supported.
- Reject incompatible codecs without silent transcoding. Test large files, malformed containers, timestamp edge cases, cancellation, memory and independent playback.

### 6.6 Encoding and text output — requirement 35

- Preserve explicit CP1251, KOI8-R and CP866 decoding, no heuristic guessing.
- Add real Vitest/browser/WebView fixture coverage for malformed byte sequences, fatal/replace policy, BOMs, newline preservation and CRLF/LF normalization.
- Ensure text output routes through broker on Desktop and CSV formula-injection behavior remains clear and byte-faithful.

### 6.7 Bounded concurrency — requirement 26

- Design native bounded pipeline/Rayon only after memory model and cancellation contract. Bound workers, in-flight bytes, handles and result queue.
- Preserve deterministic user-add order across concurrent preparation/compression/verification.
- Add backpressure, early cancellation, failure propagation and no unbounded task spawning.
- Benchmark throughput and resource ceilings on representative Windows systems; parallelism must not break handle identity or shared file cursor semantics.

---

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

## 8. Полная карта 38 требований: что финальный сложный этап обязан проверить

Этот список фиксирует исходные requirement IDs. Не удалять и не перенумеровывать строки.

| ID | Требование | Тяжёлый остаток, который нельзя считать закрытым только по Web-профилю |
|---:|---|---|
| 1 | PNG/JPEG/WebP/GIF/BMP/SVG conversion + ZIP | Native broker-backed writer; explicit metadata/EXIF/color policy; codec correctness and fixtures. |
| 2 | TXT/MD/HTML/JSON/CSV/XML export | Broker-backed Desktop writes; byte-level output contract and Windows runtime. |
| 3 | ZIP create | Streaming native writer, same-directory staging, atomic no-clobber publish, journal and recovery. |
| 4 | Merge UTF-8 text including ZIP entries | Broker output, supported ZIP feature policy, encoding/newline and runtime fixtures. |
| 5 | LAN transfer / LocalSend | Protocol compatibility, discovery, pairing, trust, TLS/security and real-device tests. |
| 6 | Preserve user add order | Native multi-root session, persistent selected-item restoration, end-to-end sequence and WebView runtime. |
| 7 | No artificial size/count limits | Resource-safe limits/capacity policy, huge-file/tree stress and user-visible behavior; never promise unlimited resources. |
| 8 | Free-space check and graceful stop | Destination space estimate, disk-full recovery at every transaction stage and Windows tests. |
| 9 | Recursive traversal/copy | Secure Copy/Move through broker, skip/report semantics, ACL/reparse/identity validation. |
| 10 | MB/s + ETA | True byte totals/current/remaining for output; measured throughput, stable ETA and unknown-total behavior. |
| 11 | Streaming processing | Bounded memory pipeline, chunk streaming, backpressure and cancellation. |
| 12 | No service signatures/extra metadata | Written-byte policy and independent byte-level fixtures; no writer means not verified. |
| 13 | Cancellation cleans temporary data | Durable cleanup/recovery, startup orphan scavenger and process-kill tests. |
| 14 | Post-operation integrity | Destination read-back size/hash and I/O-fault tests. |
| 15 | Resume after interruption | Durable checkpoints, source identity, recovery/reconciliation and restart tests. |
| 16 | Atomic output writes | Handle-relative staging, flush, same-parent no-clobber publication and power-failure limits. |
| 17 | Preserve source dates/metadata | Explicit supported metadata contract and safe native application after publication. |
| 18 | ZIP extraction / CP866 / zip-slip | Broker extraction, ZIP64/encryption decision, path policy, malformed archive fuzzing. |
| 19 | Browse ZIP / selected entry | Safe broker-backed selected-entry extraction and final destination verification. |
| 20 | AES-256 ZIP | Reviewed encryption profile/KDF/password lifecycle/interoperability. |
| 21 | Split volumes and join | Volume format/index, integrity, missing part and interrupted join policy. |
| 22 | 7z/TAR/TAR.GZ/TAR.BZ2/TAR.XZ | Maintained parsers/codecs, licenses, security limits and per-format fixtures. |
| 23 | Edit existing archive | Transactional rewrite, collision policy, preservation of supported metadata. |
| 24 | Merge archives | Archive-to-archive import, ordering/collision/metadata and broker publication. |
| 25 | ZIP STORE/DEFLATE 1–9 | Desktop broker integration, actual builds, CRC and cross-tool interoperability. |
| 26 | Parallel processing | Bounded native pipeline, backpressure, deterministic order and cancellation. |
| 27 | Test archive without extracting | Real Vitest/WebView runtime, malformed-archive fuzzing and bounded-resource tests. |
| 28 | SFX EXE | Signed executable format, trust/AV/malware review and installer policy. |
| 29 | Archive format conversion | Safe streaming parser/encoder adapters and broker-backed repack pipeline. |
| 30 | Search inside archive | Large catalog virtualization, responsiveness and packaged WebView tests. |
| 31 | Preserve EXIF/metadata | Metadata parser/writer, privacy policy and round-trip fixtures. |
| 32 | Auto-orientation/lossless rotation | Explicit orientation parser, lossless transform or explicit unsupported profile. |
| 33 | Lossless image conversion | Codec-specific lossless transform and pixel/bitstream proof. |
| 34 | Audio/video remux | Container/codec compatibility, maintained libs, large-file and independent-playback tests. |
| 35 | CP1251/KOI8/CP866 + newline normalization | Real Node/browser/WebView tests for BOM, malformed bytes and line-ending behavior. |
| 36 | SHA-256 | Windows runtime, multi-file/batch progress, >4 GiB, mutation, cancellation and independent hash. |
| 37 | Open output folder/application | Allowlisted open/reveal command tied to a verified published output grant. |
| 38 | Drag to Telegram/browser/email via Virtual Files | STA COM virtual file provider, delayed rendering, cleanup and target application interoperability. |

---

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

## 10. Порядок выполнения единого финального сложного запроса

В одном большом запросе выполнить следующие логические действия без выпуска промежуточного неполного ZIP:

1. Распаковать и проверить последний актуальный ZIP; сравнить manifest, source bundle, status, roadmap и requirement matrix. Определить фактическое окружение и наличие целевых toolchains/devices.
2. Составить dependency graph между этапами: security substrate → output broker/journal → format engines → UI/integrations/release. Отметить задачи, которые могут выполняться параллельно, и те, которые строго блокируют последующие.
3. Закрепить API/ADR для Output Broker, operation journal, metadata/name policy, platform grants, network/virtual-file/SAF providers.
4. Реализовать согласованную архитектуру, не вводя обходных путей. Каждая write operation должна идти через один broker.
5. Выполнить этапные тесты после каждого крупного слоя; не ждать финала, чтобы впервые обнаружить несовместимость.
6. Провести независимый security review: искать path re-resolution, TOCTOU, reparse-follow, stale handle, ID reuse, cleanup by name, race/cancellation issues, unbounded allocations, archive traversal, parser bombs, privilege mistakes and secrets leakage.
7. Запустить весь целевой runtime matrix. Если конкретная OS/device отсутствует, сохранить её как NOT RUN и не засчитывать соответствующую acceptance часть.
8. Исправить обнаруженные дефекты и повторить затронутые плюс регрессионные тесты.
9. Обновить все 38 требований, F-01…F-87 triage, README/ADR/security review/evidence/changelog/status/next steps. Не терять исторические/unknown findings.
10. Сформировать один окончательный полный ZIP, source bundle, manifest, SBOM и SHA-256; независимо распаковать архив, прогнать CRC и сверить все managed files побайтово.
11. В ответе выдать один главный ZIP, контрольную сумму, краткое резюме PASS/FAIL/NOT RUN и точный список ограничений. Никакого заявления о production-ready до всех согласованных gates.

---

## 11. Запрещённые shortcut-решения

- Не включать Desktop write path до полной приёмки Output Broker.
- Не использовать `std::fs`/обычные path-based операции после failure handle-relative API.
- Не проверять no-clobber через `exists()` перед `rename()`.
- Не удалять временный файл/каталог по prefix без проверенной file/parent identity.
- Не считать directory discovery manifest durable output journal.
- Не считать `cargo check`, YAML parse, static audit или source assertion заменой runtime/Windows acceptance.
- Не ставить PASS для тестов, которые только написаны.
- Не обещать unlimited size/count; любой resource ceiling должен быть измерен и прозрачно объяснён.
- Не включать AES/7z/TAR/audio/video/SFX/LocalSend/Virtual Files/SAF на основании неподтверждённой совместимости или непроверенной библиотеки.
- Не хранить live opaque grant как persistent path permission после перезапуска.
- Не исправлять missing F-15/F-75/F-76/F-77/F-79 догадками.
- Не удалять исходные четыре visual references или upstream provenance.
- Не менять IDs 1–38 и F-01…F-87 ради красивой статистики.

---

## 12. Команды/артефакты, которые надо сверить в следующем чате

- Рабочее дерево: `/mnt/data/fileforge_work/` — только если эта среда сохранит такой путь; в новом чате проверить и не предполагать его существование.
- Главный архив: `FileForge_Desktop_CURRENT.zip` — использовать только если это действительно самый свежий архив текущей сессии.
- Roadmap: `docs/desktop/architecture/FOUR_STAGE_ROADMAP.md`.
- Этот handoff: `docs/desktop/architecture/FINAL_COMPLEX_STAGE_HANDOFF.md`.
- Статус: `PROJECT_STATUS.md`.
- Следующие действия: `NEXT_STEPS.md`.
- Функциональная матрица: `docs/desktop/AUDIT/REQUIREMENTS_38_CURRENT.csv` и `.md`.
- Findings: `docs/desktop/AUDIT/FINDINGS_TRIAGE.md`, `FINDINGS_F01_F87_CURRENT.csv`, оригинальный `original-review/`.
- Output contract: `docs/desktop/architecture/OUTPUT_BROKER_DESIGN.md`.
- Security: `docs/desktop/AUDIT/SECURITY_REVIEW.md`, `WINDOWS_FINAL_GATES.md`, `WINDOWS_VALIDATION.ps1`.
- Evidence: `docs/desktop/AUDIT/VERIFICATION_EVIDENCE.md`.

**Ключевая передача следующему чату:** не пытаться бесконечно закрывать Windows/Output Broker/advanced formats/integrations по одному маленькому запросу. Сначала пройти простые части этапов 1–4, сохраняя один полный ZIP на запрос; затем использовать этот файл как единое техническое задание для одного финального сложного этапа.



---

## 13. Stage 5 execution checkpoint — 2026-12-23

This is the current progress record for the consolidated final complex stage. It supersedes earlier simple-stage snapshots for current status, but does not erase their historical evidence or close any original acceptance gate.

### 13.1 Implemented and locally exercised

- `journal.rs` provides a SQLite-backed operation metadata/state-machine foundation with transaction-scoped state transitions, append-only event records, schema identity/version/fingerprint verification, identity-bound staging metadata, progress/checkpoint fields, cleanup states and a recovery planner interface. `verify_connection()` now also executes `PRAGMA foreign_key_check` after `integrity_check(1)` so persisted orphan relationships are rejected on reopen.
- `record_checkpoint` requires `checkpoint_bytes < durable_bytes`; a repeated offset is rejected by the Rust API.
- The SQL `operation_mutation_state_guard` rejects both partial checkpoint mutations: changing `checkpoint_sha256` without advancing `checkpoint_bytes`, and advancing `checkpoint_bytes` while retaining the old digest. Byte offset and prefix hash are one atomic checkpoint fact.
- `scripts/test_operation_journal.py` executes the shared SQL schema with the host SQLite engine. Current result: **23 PASS / 0 FAIL**. It covers schema identity and hardening pragmas, schema fingerprint/live-schema-object consistency and append-only behavior, transactional schema install, operation/input atomicity, state machine legality, cancellation/cleanup/quarantine, checkpoint digest/offset rules, crash-before/after commit, same-volume constraint and foreign-key orphan detection (`quick_check` does not replace `foreign_key_check`).
- The SQL trigger now requires `staging_cleanup_state='complete'` as part of the transition into `published`; a direct `published` update while cleanup is pending is rejected and creates no `published` event. `test_published_state_requires_staging_cleanup_to_be_complete` exercises the trigger with SQLite.
- Recovery now quarantines a missing zero-byte output if the journal records any prior-artifact proof: staging identity, complete output hash or final identity. Only a genuinely never-created zero-byte operation may return `FinalizeWithoutOutput`. Separate Rust tests isolate the three proof types and a no-proof negative control; they are authored but not executed without Cargo.
- Rust unit tests cover strict offset advance and stale/repeated digest attempts, plus recovery of missing verified versus never-created zero-byte outputs. They are authored but **NOT RUN** because this environment has no Rust/Cargo/rustfmt.
- The Python suite is called by `npm run verify`, desktop static aliases, Linux CI, lock-preparation CI and Windows CI. `verify_integrated.py` checks the API/SQL/test/package/CI wiring.
- Existing processing tests re-run: text/CRC **22 assertions PASS**; ZIP **78 assertions + 1,024 deterministic mutations PASS**; theme contrast **102 pairs PASS** plus negative-path regression; SBOM path regression PASS; project records **67 PASS**; feature source audit **79 PASS**.

### 13.2 Exact limitations — not production-ready

1. `OperationJournal::create_new` and `open_existing` still accept ordinary paths. `SQLITE_OPEN_NOFOLLOW` protects the final database filename only; it does not secure parent-directory ancestors, the initial create-then-reopen gap or SQLite rollback-journal sidecars. Do not wire these constructors into a production Output Broker until a private app-data directory, owner/DACL/ancestor verification and a safe handle-relative/custom-VFS strategy for DB and sidecars are implemented and tested.
2. The recovery planner is decision logic only. It does not open, truncate, quarantine, delete, rename or publish filesystem objects.
3. There is no `VerifiedOutputFile` / complete handle-relative create-write-flush-readback-no-clobber-publish-cleanup executor, no durable directory-metadata protocol, and no registered Tauri writer command.
4. No native multi-root picker/session restoration, cache crash scavenger or complete WebView trust boundary has been accepted.
5. The journal Rust code and Rust unit tests have not been compiled or run. The Python suite executes SQLite schema/triggers with a different SQLite binding, not pinned rusqlite.
6. No NTFS/ReFS process-kill/power-loss/disk-full/share-violation/AV/permission-revocation race matrix has run. No non-administrator Windows test has run.

### 13.3 Current acceptance state and next dependency order

- Original 38-row matrix remains at its last evidence-confirmed **21 PARTIAL / 16 NOT IMPLEMENTED / 1 NOT VERIFIED**. Journal scaffolding does not complete Resume or any output requirement. Recalculate before promoting any status.
- Unknown source wording for F-15/F-75/F-76/F-77/F-79 remains unresolved and must be recovered from original source materials.
- Do not expose native writing until the security substrate and safe journal open are accepted on Windows.
- Next engineering order: (a) pinned toolchain/lockfiles and Windows proof; (b) secure journal database/sidecar location and opening; (c) handle-relative file creation/write/flush/read-back/publication/identity cleanup; (d) real recovery executor and crash matrix; (e) broker integration and Copy/Move/archive/text/image operations; (f) advanced formats/media; (g) integrations/UI/release.

The current reproducible evidence, toolchain boundary and exact test commands are recorded in `docs/desktop/architecture/STAGE5_LOCAL_EVIDENCE.md`, `docs/desktop/AUDIT/VERIFICATION_EVIDENCE.md` and `PROJECT_STATUS.md`. This checkpoint is not a production release or acceptance sign-off.


### 13.4 Recovery planner defect found and corrected at source

A separate source audit found that `TempCreated`/`Writing` previously returned `FinalizeWithoutOutput` when both staging and final names were absent, despite the journal having already persisted a temp identity. That could mistake disappearance of a previously created object for an operation that never created output. `RecoveryRequired` also needed to distinguish a zero-byte operation with a recorded `temp_identity` from one where no staging identity was ever recorded.

The planner now quarantines a missing staging object in `TempCreated`/`Writing`, and only allows `FinalizeWithoutOutput` for a `RecoveryRequired` zero-byte operation when both observed names and both persisted temp/final identities are absent and no verified output hash exists. Added Rust unit tests: `missing_staging_object_in_temp_created_or_writing_state_is_quarantined` and `recovery_required_missing_zero_byte_staging_is_quarantined_if_identity_was_recorded`. These tests are AUTHORED / NOT RUN because Rust/Cargo is unavailable; do not treat the source fix as runtime-verified.


### 13.5 Recovery-state ambiguity regression and staging-name immutability coverage

A follow-up source/schema pass verified that `staging_name_utf16` was already protected by `operation_plan_immutable`; the earlier audit concern was missing direct negative-test coverage, not an actual schema bypass. `test_plan_and_input_records_are_immutable` now separately attempts to mutate both destination and staging names with a revision increment and expects SQLite to reject both. The 23-test Python SQLite suite passes.

The two recovery planner corrections in §13.4 remain authored Rust code/tests only. `TempCreated`/`Writing` with no observed temp or final object now quarantines instead of returning `FinalizeWithoutOutput`; `RecoveryRequired` zero-byte missing output also quarantines when a temp identity had already been recorded. These recovery tests have not run because rustc/Cargo are absent.


### 13.7 Latest Stage 5 verification and recovery-proof isolation

- The current `recovery.rs` zero-byte branch is backed by three separately isolated persisted-artifact proofs: prior staging identity, full SHA-256, and final identity. `FinalizeWithoutOutput` is the negative-control result only when no proof was persisted and neither name is observed. Rust tests are AUTHORED / NOT RUN.
- Current integrated source audit: **408 PASS / 0 FAIL / 2 NOT RUN**. Current manifest: **282 managed files**, verified by `node scripts/generate-manifest.mjs --check`.
- Reproduced local results: journal **23 PASS / 0 FAIL**; processing core **22 assertions PASS**; ZIP **78 assertions + 1,024 deterministic mutations PASS**; contrast **102 pairs PASS** plus negative path; SBOM path regression PASS; project records **67 PASS**; feature source audit **79 PASS**; SQLite application schema PASS; core smoke PASS.
- The only integrated NOT RUN items remain built Desktop CSP (`dist-desktop/` absent) and Cargo metadata/lockfile (Cargo and `Cargo.lock` absent). These do not replace the much larger Windows/Android runtime blockers enumerated above.


### 13.6 Full journal integrity verification

`verify_connection()` now uses `PRAGMA integrity_check(1)` instead of `quick_check(1)`. SQLite documents that `quick_check` skips UNIQUE constraints and index/table consistency, while `integrity_check` examines missing/surplus index entries and UNIQUE/CHECK/NOT NULL constraints; neither validates foreign keys, so the separate `PRAGMA foreign_key_check` remains required. This is relevant to the journal's active-destination unique index. The Python harness checks `integrity_check(1) = ok`; the Rust call is source-level only because Cargo is unavailable. Full integrity scan has O(N log N) complexity according to SQLite's docs, so profile it against a defined journal-retention cap before production use.


### 13.8 Live schema-object and full database-integrity verification

The Rust journal open path now verifies more than `application_id`, `user_version` and the stored schema source fingerprint. It reads all application-owned `sqlite_master` rows (`type`, `name`, `tbl_name`, `sql`) and compares them with a fresh in-memory database created from the exact embedded `JOURNAL_SCHEMA`. This detects dropped/rewritten tables, indexes or triggers even when an unchanged metadata fingerprint is left behind. A Rust regression test for reopening after a trigger definition is weakened is authored but **NOT RUN** because Cargo is unavailable. The Python SQLite suite independently exercises the same comparison concept and reports **23 PASS / 0 FAIL**.

`verify_connection()` now uses `PRAGMA integrity_check(1)` rather than `quick_check(1)`. The full check includes index/table consistency and UNIQUE/CHECK/NOT NULL constraints; a separate `PRAGMA foreign_key_check` is still required because integrity checking does not validate FK relationships. The extra full scan has greater cost and must be profiled against a defined journal retention/size cap.

The full `npm run verify` command was run in this checkpoint: the processing-core suite (22 assertions), ZIP suite (78 assertions plus 1,024 deterministic mutations), 23 SQLite tests, both theme contrast gates and 282-file manifest check all passed. It then stopped at `npm run format:check` because Biome is not installed (`exit 127`); subsequent lint/typecheck/Vitest/build/E2E/audit steps were not reached. Integrated static source audit remains **408 PASS / 0 FAIL / 2 NOT RUN**, project records **67 PASS**, feature source audit **79 PASS**. The latest parser-only syntax checks parsed 63 TypeScript files, 9 JavaScript files, 7 Python files, 6 JSON, 6 TOML and 5 YAML files without syntax errors. No Rust compilation or Windows/Android runtime is claimed.
