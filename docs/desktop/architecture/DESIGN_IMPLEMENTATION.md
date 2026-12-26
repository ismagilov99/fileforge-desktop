# FileForge Desktop — Design implementation contract

## Источник дизайна

Использовать предоставленные пользователем три desktop-концепта и знак FileForge. Не придумывать новый визуальный бренд.

1. **Тёплый песок** (`warm-sand`) — светлая тёплая песочная поверхность, янтарно-медные акценты, спокойные нейтральные панели.
2. **Обсидиан** (`obsidian`) — графитовая поверхность, контрастные холодные голубые и кораллово-красные состояния, более технологичный характер.
3. **Орбитальная** (`orbital`) — глубокий сине-графитовый фон, голубые орбитальные/космические элементы и золотые вторичные акценты. Это рекомендуемая тема по умолчанию, но декоративные орбиты не должны мешать чтению и работе.

Иконки PNG/ICO в `src-tauri/icons/` получены из центральной области предоставленного пользователем изображения с логотипом FileForge. Это исходная версия desktop icon; для 16×16 и 24×24 в дальнейшем желательно создать упрощённый оптический вариант, сохранив тот же силуэт F и орбиту.

## Важное отличие от текущей веб-версии

Текущий `src/style.css` — веб-интерфейс с контейнером `.shell` шириной до 1020 px. Его базовая тёмная палитра и темы `light`/`space` имеют другие значения цветов, чем приложенные desktop-макеты. Поэтому:

- не заменять desktop-макеты текущим `.shell`;
- не переносить Desktop-компоновку в Web-профиль; Web остаётся одноколоночным браузерным интерфейсом с горизонтальной навигацией;
- загружать отдельный `style.desktop.css` только в Tauri-профиле;
- сохранять стабильные внутренние идентификаторы тем (`warm-sand`, `obsidian`, `orbital`), но показывать пользователю только русские названия «Тёплый песок», «Обсидиан», «Орбитальная»;
- при необходимости повторно использовать существующие компоненты файловых списков, прогресса, уведомлений и формы, если это не ломает доступность и поведение;
- оставить веб-версию прежней, пока desktop layout не пройдёт отдельные проверки.

## Структура desktop shell

- **Левая панель:** бренд FileForge, переключение инструментов, дерево папок, нижние действия (хеши, настройки).
- **Центр:** breadcrumb, упорядоченный список выбранных элементов, превью/миниатюры, drop-zone, текущая операция и прогресс.
- **Правая панель:** параметры активного инструмента; для ZIP — формат, компрессия, пароль, тома, многопоточность и действия с архивом; ниже отдельная LAN-панель.
- **Нижняя строка состояния:** место на диске, контрольная сумма/статус, Resume/автозапись и сетевое состояние — показывать только достоверные данные, не имитировать готовность функций, которые ещё не реализованы.

## Responsive и доступность

- Целевой desktop window по умолчанию 1500×920.
- При уменьшении ширины правая панель должна сворачиваться в управляемую панель/вкладку; не сжимать одновременно три колонки до нечитаемого состояния.
- Размеры строк, порядок файлов и прогресс не должны прыгать при смене темы.
- Контраст текста, фокусы клавиатуры, reduced motion и screen-reader labels сохраняются во всех трёх темах.
- Анимация орбит/звёзд не должна ухудшать производительность при обработке файлов.
- Состояния `unsupported`, `cancelled`, `failed`, `verified` и `in progress` визуально различаются; зелёная галочка допустима только после реальной проверки.

## Дизайн не равен функциональности

Макеты содержат controls для возможностей, которые ещё не реализованы (7z, TAR, AES, тома, LocalSend, Resume, SFX и другие). До реализации и приёмочных тестов эти controls должны быть скрыты или явно заблокированы с пометкой «будет добавлено», а не показывать фиктивное состояние.


## Desktop limits and streaming

Desktop must not inherit the browser profile's fixed file-count and byte-size quotas. The target processing path is streaming and back-pressured, with no arbitrary per-file or batch cap imposed by the application. This requirement does not disable format validation, decompression-bomb guards, path/name validation, resource exhaustion handling, filesystem constraints or security checks. The output path must remain fail-closed until Output Broker, durable journal/recovery and the Windows acceptance matrix have passed.


## Desktop/Web profile boundary and current implementation pass

- Visible theme names in Russian: **Орбитальная**, **Тёплый песок**, **Обсидиан**. Persisted IDs remain `orbital`, `warm-sand`, `obsidian` for compatibility.
- Desktop layout CSS is isolated in `src/style.desktop.css` and loaded only after Tauri is detected. The Web profile keeps the centered single-column shell and browser quotas.
- Desktop has a full-width header, left tool rail with a help `?` for every real tool, the native read-only folder manifest, a central active-tool workspace, a right inspector which moves the actual existing settings elements (no cloned controls), and a truthful bottom status strip.
- Desktop ZIP catalog browsing is temporarily hidden because the current reader buffers the entire archive in WebView memory and enforces the browser's 100 MiB quota. Re-exposing that path would violate the Desktop streaming/no-artificial-quota requirement.
- Real parameter groups are moved into the right inspector and remain visible but disabled while their corresponding Desktop engines are unavailable; they are not duplicated as decorative controls. SHA-256 remains in the central workspace.
- Desktop file inputs and drag-and-drop are both rejected before file bytes enter the browser Blob/Worker pipeline. This is a temporary safety gate, not a file-size or file-count quota.
- The Desktop palettes have their own calibrated tokens and theme-color metadata; automated contrast checks cover six independent Web/Desktop profiles (204 foreground/background pairs).
- The target Desktop policy is no fixed application quota on file count or byte size. This is **not yet an implemented unlimited processor**: conversion/export/archive/merge remain fail-closed until a bounded-memory native streaming engine, Output Broker, durable recovery, and Windows acceptance exist. Hardware, disk capacity, filesystem and format constraints are not removed.
- Mockup-only controls (LocalSend, SFX, fake previews, transfer speed/ETA and archive features with no working backend) are not fabricated. Add them only with their real end-to-end implementation.
