# FileForge — пользовательские уточнения и технические gates

Дата фиксации: 2026-12-23.

## Обязательные решения

### F-09: пользовательский порядок

Не считать отсутствием алфавитной сортировки реализацией user ordering.

Требуется:
- единый монотонный `seq`, выделяемый при каждом фактическом добавлении каждого элемента;
- поддержка множественных файлов и папок, в том числе нескольких последовательных операций добавления;
- один упорядоченный selection/session manifest для всех выбранных корневых элементов;
- порядок должен сохраняться в planner, параллельных workers, output writer, progress и recovery;
- порядок завершения worker tasks, алфавит, дата, размер и порядок ОС не должны менять заданный порядок.

Нужны тесты: `file A -> folder B -> file C`, `folder A + folder B`, многократное добавление, отмена между add events, повторное открытие session/checkpoint, параллельная обработка с упорядоченной публикацией. Если API picker возвращает группу элементов, порядок должен быть явно определён/проверен на Windows, а не предполагаться.

Предлагаемая модель для обсуждения при реализации: `selection_seq` для каждого корневого элемента выбора; внутри выбранной папки — `entry_seq`/parent linkage для стабильного discovery. Эффективный порядок строится по `selection_seq` плюс локальная последовательность элементов. Это проектное предложение, не утверждение, что код уже существует.

### Windows security verification

Backend не может называться VERIFIED до реальных tests на Windows x64/MSVC. Минимальный gate:
- `cargo fmt --check`, `cargo check`, `cargo test`, Clippy;
- NTFS runtime; затем отдельно ReFS/exFAT/FAT32/removable where supported;
- reparse point, symlink, junction и parent-swap races;
- ACL least privilege под обычным пользователем;
- parent rename/delete, mount/volume substitution;
- locked/unreadable files/directories, access denied;
- Unicode, surrogate edge cases, reserved/trailing names, long paths, >4 GiB/sparse files;
- cancellation, window close, app exit, crash cleanup, disk full at write/flush/publish boundaries;
- stress wide/deep trees and memory/disk behavior.

Static checks and the existence of tests are not runtime evidence.

### Brand and themes

Наличие PNG/ICO подтверждает только ресурсные assets. Реальная интеграция требует проверить Tauri window icon, taskbar/icon bundle/installer surfaces. Warm Sand, Obsidian, Orbital должны быть реализованы в настоящем frontend через consistent theme tokens and actual theme switcher; screenshot match should be reviewed against the four exact original WebP files.

### Visual references

Only the original files in `03_VISUAL_REFERENCES/` are authoritative. Do not fetch, substitute or regenerate them. Their file names, people, files, sizes, progress, speeds, devices and success labels are mockup content, not app state.

### Full upstream frontend recovery

Public upstream: https://github.com/ismagilov99/fileforge. Recover the exact source first. Record commit SHA. Keep original web UI, `package.json`, lockfile, `vite.config.ts`, tests, E2E, scripts, CSP and deploy configuration. Merge the desktop addon without silently overwriting baseline. Do not rewrite the frontend simply because the Desktop transfer bundle omits it.

In this environment the repository was inspected through the public GitHub page and raw package metadata, but the full tree could not be materialized because the runtime container has no DNS/network access. Upstream recovery remains outstanding.

### Original findings report

The supplied transfer ZIP has `FINDINGS_TRIAGE.md` covering 82 distinct IDs, not the original full 87-item report. F-15, F-75, F-76, F-77 and F-79 have no individual descriptions in the package; F-76 has no occurrence in any text file. Do not create imagined descriptions. Obtain the original report separately if it exists elsewhere.

## Hard implementation gates

1. Upstream frontend recovered and baseline recorded.
2. F-01…F-87 original report recovered if available; missing IDs preserved as unknown until evidence arrives.
3. Current candidate reviewed on Windows and static fixes compile/test.
4. F-09 global user-add sequence designed, implemented and tested.
5. Output Broker contract implemented and runtime-tested before any output mutation.
6. UI wired to actual backend capabilities; no fake states.
7. Each product requirement 1–38 has implementation evidence and tests before status becomes implemented/verified.

## Scope performed in this review

Documentation and audit packaging only. No executable source code changed. This does not claim delivery of all 38 product requirements in this request; missing upstream source and Windows runtime are real blockers to safe integration and verification.
