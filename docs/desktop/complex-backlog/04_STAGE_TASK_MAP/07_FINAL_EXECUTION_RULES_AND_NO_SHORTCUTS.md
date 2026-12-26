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

## 13. Внешние технические референсы, использованные при Stage 3 review

Эти ссылки являются нормативными или техническими ориентирами для следующего сложного прохода; они не означают, что FileForge уже полностью соответствует всем вариантам форматов.

- **Node.js v24.22.3 — TypeScript modules / type stripping:** https://nodejs.org/download/release/v24.22.3/docs/api/typescript.html. Начиная с Node 23.6 и 22.18 type stripping включён по умолчанию; с Node 24.12 он стабилен. Это обосновывает совместимый runner, который не передаёт legacy `--experimental-strip-types` закреплённому Node 24.
- **WHATWG Encoding Standard:** https://encoding.spec.whatwg.org/. Использовать точные codec labels и byte-to-code-point expectations; не добавлять эвристическое определение кодировки.
- **MDN TextDecoder encoding labels:** https://developer.mozilla.org/en-US/docs/Web/API/TextDecoder/encoding. Справочник совместимости browser/ICU labels для UTF-8 и legacy code pages.
- **RFC 1951 — DEFLATE Compressed Data Format Specification:** https://www.rfc-editor.org/rfc/rfc1951. Базовый формат для DEFLATE interoperability fixtures и decompression boundary tests.
- **Library of Congress — ZIP File Format (ZIP_PK):** https://www.loc.gov/preservation/digital/formats/fdd/fdd000354. Вторичный preservation-oriented обзор ZIP структуры, центрального каталога и связанных возможностей.

Для финальной приёмки нужны независимые архиваторы/парсеры и реальные corpus/interoperability tests; собственные binary fixtures и mutation smoke из текущего простого прохода не заменяют внешнюю совместимость, coverage-guided fuzzing или проверку зашифрованных и многотомных архивов.
