import { LIMITS } from '../core/config';
import { formatBytes } from '../core/validation';
import { isFileForgeDesktop } from '../platform/native';

const DESKTOP_PROFILE = isFileForgeDesktop();
const desktopCapacityHint = 'В Desktop не будет искусственных квот на число и общий размер файлов. Для этого нужна потоковая обработка; инструмент временно отключён до её реализации и безопасного сохранения.';
import logoUrl from '../assets/fileforge-icon.png';

/** Static application shell. User-controlled data is rendered with DOM APIs, never interpolated here. */
export const APP_TEMPLATE = `
  <a class="skip-link" href="#appMain">Перейти к инструментам</a>
  <div class="shell">
    <header class="topbar">
      <a class="brand" href="#top" aria-label="FileForge — начало">
        <span class="brand-mark" aria-hidden="true"><img src="${logoUrl}" alt="" /></span>
        <span class="brand-copy"><strong>FileForge</strong><small>Рабочее пространство</small></span>
      </a>
      <div class="topbar-actions">
        <span class="privacy-chip" data-mode="local"><span class="privacy-dot"></span><span class="privacy-label">Локальная обработка</span></span>
        <label class="theme-control"><span class="sr-only">Тема интерфейса</span><select id="themeSelect" aria-label="Тема интерфейса"><option value="orbital">Орбитальная</option><option value="warm-sand">Тёплый песок</option><option value="obsidian">Обсидиан</option></select></label>
        <button class="secondary-button desktop-inspector-toggle" id="desktopInspectorToggle" type="button" aria-controls="desktopInspector" aria-expanded="true" hidden>Параметры</button>
        <button class="secondary-button topbar-folder-button" id="desktopOpenFolder" type="button" aria-label="Открыть папку" hidden>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7.5A2.5 2.5 0 0 1 5.5 5H10l2 2h6.5A2.5 2.5 0 0 1 21 9.5v8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z"/><path d="M3.5 10h17"/></svg><span>Открыть папку</span>
        </button>
      </div>
    </header>

    <div class="workspace">
      <aside class="sidebar" aria-label="Навигация и обзор папок">
        <p class="sidebar-heading">ИНСТРУМЕНТЫ</p>
        <nav class="tabs" role="tablist" aria-label="Инструменты" aria-orientation="vertical">
          <div class="tool-nav-item" role="presentation">

            <button class="tab active" id="tab-images" data-tab="images" role="tab" aria-selected="true" aria-controls="panel-images">
            <svg class="tab-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="m21 15-5-5L5 21"/></svg><span class="tab-label">Изображения</span>
          </button>

            <button class="tool-help" type="button" data-tool-help="images" aria-label="Справка: Изображения" aria-haspopup="dialog">?</button>

          </div>
          <div class="tool-nav-item" role="presentation">

            <button class="tab" id="tab-text" data-tab="text" role="tab" aria-selected="false" aria-controls="panel-text" tabindex="-1">
            <svg class="tab-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6M8 13h8M8 17h8"/></svg><span class="tab-label">Текст в файл</span>
          </button>

            <button class="tool-help" type="button" data-tool-help="text" aria-label="Справка: Текст в файл" aria-haspopup="dialog">?</button>

          </div>
          <div class="tool-nav-item" role="presentation">

            <button class="tab" id="tab-archive" data-tab="archive" role="tab" aria-selected="false" aria-controls="panel-archive" tabindex="-1">
            <svg class="tab-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 4h18v5H3zM5 9v11h14V9M10 13h4M10 17h4"/></svg><span class="tab-label">Архиватор</span>
          </button>

            <button class="tool-help" type="button" data-tool-help="archive" aria-label="Справка: Архиватор" aria-haspopup="dialog">?</button>

          </div>
          <div class="tool-nav-item" role="presentation">

            <button class="tab" id="tab-merge" data-tab="merge" role="tab" aria-selected="false" aria-controls="panel-merge" tabindex="-1">
            <svg class="tab-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M7 7h10l-3-3M17 7l-3 3M17 17H7l3 3M7 17l3-3"/></svg><span class="tab-label">Объединение</span>
          </button>

            <button class="tool-help" type="button" data-tool-help="merge" aria-label="Справка: Объединение" aria-haspopup="dialog">?</button>

          </div>
          <div class="tool-nav-item" role="presentation">

            <button class="tab" id="tab-hash" data-tab="hash" role="tab" aria-selected="false" aria-controls="panel-hash" tabindex="-1">
            <svg class="tab-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 9h16M3 15h16M10 3 8 21M16 3l-2 18"/></svg><span class="tab-label">SHA-256</span>
          </button>

            <button class="tool-help" type="button" data-tool-help="hash" aria-label="Справка: SHA-256" aria-haspopup="dialog">?</button>

          </div>
        </nav>
        <section class="settings-card directory-inspector" id="directoryInspector" aria-label="Обзор выбранной папки" hidden>
          <div class="panel-heading compact-heading"><div><p class="eyebrow">ПАПКИ</p><h3>Обзор каталога</h3><p>Только чтение: содержимое папки не изменяется.</p></div></div>
          <div class="action-row"><button class="secondary-button" id="directoryPick" type="button">Выбрать папку</button><button class="secondary-button danger" id="directoryCancel" type="button" hidden>Отменить сканирование</button><button class="text-button danger-text" id="directoryClose" type="button" disabled>Закрыть доступ</button></div>
          <p class="muted" id="directoryStatus" role="status" aria-live="polite">Выбери папку, чтобы просмотреть её содержимое в режиме только чтения.</p>
          <div class="file-list directory-entry-list" id="directoryEntries" role="list" aria-label="Записи выбранной папки"></div>
          <button class="text-button" id="directoryLoadMore" type="button" hidden>Загрузить ещё</button>
        </section>
        <div class="sidebar-footer">
          <span class="sidebar-footer-mark" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Z"/><path d="m9 12 2 2 4-4"/></svg></span>
          <span><strong>Локальная обработка</strong><small>Файлы остаются на устройстве</small></span>
        </div>
      </aside>

      <main id="appMain" tabindex="-1">
      <section class="intro" id="top">
        <p class="eyebrow">ЛОКАЛЬНЫЕ ИНСТРУМЕНТЫ</p>
        <h1>Работа с файлами — <span>без лишнего.</span></h1>
        <p class="intro-copy">Конвертируй изображения, сохраняй текст, собирай архивы и объединяй документы. Содержимое файлов обрабатывается в браузере и не загружается на сервер FileForge.</p>
      </section>

      <div class="task-status" id="globalTaskStatus" role="status" aria-live="polite" hidden>
        <span class="task-status-indicator" aria-hidden="true"></span>
        <span id="globalTaskStatusText">Выполняется операция…</span>
      </div>
      <section class="panel active" id="panel-images" role="tabpanel" aria-labelledby="tab-images" tabindex="0">
        <div class="panel-heading"><div><p class="eyebrow">01 / КОНВЕРТЕР</p><h2>Преобразование изображений</h2><p>Добавь изображения, выбери формат — остальные настройки можно не трогать.</p></div></div>
        <label class="dropzone" id="imageDrop" for="imageFiles">
          <input id="imageFiles" type="file" accept="image/png,image/jpeg,image/webp,image/gif,image/bmp,image/svg+xml,.png,.jpg,.jpeg,.webp,.gif,.bmp,.svg" multiple />
          <span class="drop-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 18.5h-1A4.5 4.5 0 0 1 6 9.51 6.5 6.5 0 0 1 18.7 8.2a4 4 0 0 1-.2 8h-2"/><path d="M12 21V12m-3.5 3.5L12 12l3.5 3.5"/></svg></span><strong>${DESKTOP_PROFILE ? 'Добавление изображений временно отключено' : 'Перетащи изображения сюда'}</strong><span>${DESKTOP_PROFILE ? 'Включим после потоковой обработки и безопасного сохранения.' : 'или нажми, чтобы выбрать файлы'}</span>
          <small>${DESKTOP_PROFILE ? desktopCapacityHint : `PNG, JPG, WebP, GIF, BMP, SVG · до ${LIMITS.image.maxFiles} файлов · ${formatBytes(LIMITS.image.maxFileBytes)} на файл · ${formatBytes(LIMITS.image.maxTotalBytes)} суммарно · до ${LIMITS.image.maxPixels.toLocaleString('ru-RU')} пикселей на изображение`}</small>
        </label>
        <div class="section-row"><div><h3>Файлы</h3><p class="muted" id="imageCount">Пока ничего не добавлено</p></div><div class="inline-actions"><button class="text-button danger-text" id="imagePrepareCancel" type="button" hidden>Отменить проверку</button><button class="text-button" id="imageClear" type="button" disabled>Очистить</button></div></div>
        <div class="file-list" id="imageList" aria-live="polite"></div>
        <div class="notice result-notice" id="imageFailures" role="status" aria-live="polite" hidden></div>
        <div class="settings-card" id="imageSettings" hidden>
          <div class="field-grid">
            <label class="field"><span>Формат результата</span><select id="imageFormat"><option value="png">PNG</option><option value="jpeg">JPEG</option><option value="webp">WebP</option></select></label>
            <label class="field"><span>Имя ZIP-файла <em>необязательно</em></span><input id="imageOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="imageOutputPreview" />
              <small class="name-preview" id="imageOutputPreview">Имя будет подобрано автоматически.</small></label>
          </div>
          <details class="advanced" id="imageAdvanced"><summary>Дополнительные настройки</summary>
            <div class="advanced-content"><label class="field" id="qualityField"><span>Качество JPEG / WebP <output id="qualityValue">92%</output></span><input id="imageQuality" type="range" min="10" max="100" value="92" /></label>
            <p class="hint">PNG и WebP сохраняют прозрачность. Для JPEG прозрачные области заменяются белым цветом. Анимированные GIF/WebP преобразуются в статичное изображение одного кадра.</p></div>
          </details>
          <div class="action-row"><button class="primary-button" id="imageRun" type="button" disabled>Конвертировать и скачать ZIP</button><button class="secondary-button danger" id="imageCancel" type="button" data-operation-cancel hidden>Отменить</button></div>
          <div class="progress-wrap" id="imageProgress" hidden><div class="progress-head"><span id="imageProgressLabel">Подготовка…</span><span id="imageProgressValue">0%</span></div><div class="progress-track" role="progressbar" aria-label="Обработка изображений" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" id="imageProgressTrack"><div class="progress-bar" id="imageProgressBar"></div></div><p class="hint" id="imageProgressDetail" aria-live="polite"></p></div>
        </div>
      </section>

      <section class="panel" id="panel-text" role="tabpanel" aria-labelledby="tab-text" tabindex="0" hidden>
        <div class="panel-heading"><div><p class="eyebrow">02 / ТЕКСТ</p><h2>Текст в файл</h2><p>Введённое содержимое не дополняется датой, подписью FileForge или статистикой.</p></div></div>
        <label class="field editor-field"><span>Содержимое</span><textarea id="textInput" spellcheck="false" placeholder="Введи или вставь текст…" aria-describedby="textStats textLimitHint textFormatHint"></textarea></label>
        <div class="editor-meta"><span id="textStats">0 символов · 0 Б</span><button class="text-button" id="textClear" type="button">Очистить текст</button></div><p class="hint" id="textLimitHint">${DESKTOP_PROFILE ? desktopCapacityHint : `Лимит ввода: ${formatBytes(LIMITS.text.maxBytes)} UTF-8. Пустой файл разрешён.`}</p>
        <div class="settings-card">
          <div class="field-grid">
            <label class="field"><span>Формат</span><select id="textFormat"><option value="txt">TXT — исходный текст без изменений</option><option value="md">Markdown — исходный текст без изменений</option><option value="html">HTML — текст в простой странице</option><option value="json">JSON — строка JSON</option><option value="csv">CSV — одна ячейка с текстом</option><option value="xml">XML — содержимое элемента document</option></select></label>
            <label class="field"><span>Имя файла <em>необязательно</em></span><input id="textOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="textOutputPreview" />
              <small class="name-preview" id="textOutputPreview">Имя будет подобрано автоматически.</small></label>
          </div>
          <p class="hint" id="textFormatHint">TXT содержит ровно введённый текст, включая пробелы и переносы строк.</p>
          <div class="action-row"><button class="primary-button" id="textRun" type="button">Скачать TXT</button><button class="secondary-button danger" id="textCancel" type="button" data-operation-cancel hidden>Отменить</button></div>
          <div class="progress-wrap" id="textProgress" hidden><div class="progress-head"><span id="textProgressLabel">Создание файла…</span><span id="textProgressValue">…</span></div><div class="progress-track" role="progressbar" aria-label="Создание текстового файла" aria-valuemin="0" aria-valuemax="100" id="textProgressTrack"><div class="progress-bar indeterminate" id="textProgressBar"></div></div></div>
        </div>
      </section>

      <section class="panel" id="panel-archive" role="tabpanel" aria-labelledby="tab-archive" tabindex="0" hidden>
        <div class="panel-heading"><div><p class="eyebrow">03 / АРХИВ</p><h2>Создание ZIP-архива</h2><p>Добавь любые файлы, при необходимости разложи их по папкам.</p></div></div>
        <label class="dropzone" id="archiveDrop" for="archiveFiles"><input id="archiveFiles" type="file" multiple /><span class="drop-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 18.5h-1A4.5 4.5 0 0 1 6 9.51 6.5 6.5 0 0 1 18.7 8.2a4 4 0 0 1-.2 8h-2"/><path d="M12 21V12m-3.5 3.5L12 12l3.5 3.5"/></svg></span><strong>${DESKTOP_PROFILE ? 'Добавление файлов временно отключено' : 'Перетащи файлы сюда'}</strong><span>${DESKTOP_PROFILE ? 'Создание ZIP включим после потоковой защищённой записи.' : 'или нажми, чтобы выбрать'}</span><small>${DESKTOP_PROFILE ? desktopCapacityHint : `До ${LIMITS.archive.maxFiles} файлов · ${formatBytes(LIMITS.archive.maxFileBytes)} на файл · ${formatBytes(LIMITS.archive.maxTotalBytes)} суммарно · итоговый ZIP до ${formatBytes(LIMITS.archive.maxOutputBytes)}`}</small></label>
        <div class="archive-directory-select"><label class="secondary-button archive-directory-picker" for="archiveDirectoryFiles"><input id="archiveDirectoryFiles" class="sr-only" type="file" webkitdirectory multiple aria-describedby="archiveDirectoryHelp" /><span>Выбрать папку целиком</span></label><p class="hint" id="archiveDirectoryHelp">Добавляет файлы и вложенные папки с сохранением структуры. Пустые папки добавляй отдельно кнопкой ниже.</p></div>
        <div class="section-row"><div><h3>Содержимое архива</h3><p class="muted" id="archiveStats">Пока ничего не добавлено</p></div><div class="inline-actions"><button class="text-button" id="archiveSort" type="button" disabled>Автораскладка</button><button class="text-button danger-text" id="archiveClear" type="button" disabled>Очистить</button></div></div>
        <div class="archive-tools" id="archiveTools" hidden><form id="folderForm" class="folder-form"><label class="sr-only" for="folderName">Новая папка</label><input id="folderName" type="text" maxlength="40" placeholder="Название папки" /><button class="secondary-button" type="submit">Добавить папку</button></form><p class="hint">Папку можно назначить каждому файлу. Созданные пустые папки также попадут в ZIP.</p></div>
        <div class="file-list" id="archiveList" aria-live="polite"></div>
        <div class="settings-card" id="archiveSettings" hidden><div class="field-grid"><label class="field"><span>Метод сжатия</span><select id="archiveCompression"><option value="AUTO">Автоматически (рекомендуется)</option><option value="DEFLATE">DEFLATE</option><option value="STORE">STORE (без сжатия)</option></select></label><label class="field" id="archiveCompressionLevelField"><span>Уровень DEFLATE</span><select id="archiveCompressionLevel">${Array.from({ length: 9 }, (_, index) => `<option value="${index + 1}"${index === 5 ? ' selected' : ''}>${index + 1}</option>`).join('')}</select></label></div><p class="hint">AUTO сохраняет уже сжатые форматы без повторного сжатия; DEFLATE позволяет выбрать уровень 1–9; STORE записывает все элементы без сжатия.</p><label class="field"><span>Имя ZIP-файла <em>необязательно</em></span><input id="archiveOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="archiveOutputPreview" />
            <small class="name-preview" id="archiveOutputPreview">Имя будет подобрано автоматически.</small></label><div class="action-row"><button class="primary-button" id="archiveRun" type="button">Создать и скачать ZIP</button><button class="secondary-button danger" id="archiveCancel" type="button" data-operation-cancel hidden>Отменить</button></div><div class="progress-wrap" id="archiveProgress" hidden><div class="progress-head"><span id="archiveProgressLabel">Упаковка…</span><span id="archiveProgressValue">0%</span></div><div class="progress-track" role="progressbar" aria-label="Создание ZIP-архива" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" id="archiveProgressTrack"><div class="progress-bar" id="archiveProgressBar"></div></div></div></div>
        <div class="settings-card zip-browser-card" id="zipBrowserCard">
          <div class="panel-heading compact-heading"><div><p class="eyebrow">ПРОСМОТР / ИЗВЛЕЧЕНИЕ</p><h3>Открыть существующий ZIP</h3><p>Проверка центрального каталога, поиск имён и извлечение выбранной записи с проверкой CRC32.</p></div></div>
          <label class="field"><span>ZIP-файл</span><input id="zipBrowseFile" type="file" accept=".zip,application/zip" /></label>
          <label class="field"><span>Кодировка имён без UTF-8-флага</span><select id="zipBrowseNameEncoding"><option value="cp437">CP437 (стандарт ZIP)</option><option value="ibm866">CP866 (русские DOS/Windows архивы)</option></select></label>
          <div class="field" id="zipBrowseSearchField" hidden><label for="zipBrowseSearch">Поиск по имени</label><input id="zipBrowseSearch" type="search" maxlength="4096" placeholder="Фильтровать пути внутри архива…" autocomplete="off" /></div>
          <p class="muted" id="zipBrowseStatus" role="status" aria-live="polite">Архив не выбран.</p>
          <div class="file-list zip-entry-list" id="zipBrowseEntries" aria-live="polite"></div>
          <div class="action-row"><button class="secondary-button" id="zipBrowseTest" type="button" disabled>Проверить весь архив</button><button class="secondary-button danger" id="zipBrowseCancel" type="button" hidden>Отменить</button><button class="text-button danger-text" id="zipBrowseClear" type="button" disabled>Закрыть архив</button></div>
        </div>
      </section>

      <section class="panel" id="panel-merge" role="tabpanel" aria-labelledby="tab-merge" tabindex="0" hidden>
        <div class="panel-heading"><div><p class="eyebrow">04 / ОБЪЕДИНЕНИЕ</p><h2>Объединение текстовых файлов</h2><p>Добавляй отдельные документы или ZIP. Порядок файлов можно менять.</p></div></div>
        <label class="dropzone" id="mergeDrop" for="mergeFiles"><input id="mergeFiles" type="file" multiple accept=".txt,.md,.markdown,.js,.mjs,.cjs,.ts,.tsx,.jsx,.py,.html,.htm,.css,.scss,.json,.jsonl,.csv,.tsv,.xml,.sql,.sh,.bash,.yaml,.yml,.toml,.ini,.log,.rb,.go,.rs,.java,.php,.c,.cpp,.h,.hpp,.swift,.kt,.kts,.bat,.ps1,.conf,.env,.gitignore,.dockerfile,.makefile,.vue,.svelte,.graphql,.gql,.proto,.diff,.patch,.zip" /><span class="drop-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 18.5h-1A4.5 4.5 0 0 1 6 9.51 6.5 6.5 0 0 1 18.7 8.2a4 4 0 0 1-.2 8h-2"/><path d="M12 21V12m-3.5 3.5L12 12l3.5 3.5"/></svg></span><strong>${DESKTOP_PROFILE ? 'Импорт документов временно отключён' : 'Перетащи текстовые файлы или ZIP'}</strong><span>${DESKTOP_PROFILE ? 'Объединение включим после потоковой обработки и безопасного сохранения.' : 'или нажми, чтобы выбрать'}</span><small>${DESKTOP_PROFILE ? desktopCapacityHint : `До ${LIMITS.merge.maxFiles} файлов · суммарно до ${formatBytes(LIMITS.merge.maxTotalInputBytes)} · один ZIP до ${formatBytes(LIMITS.merge.maxZipBytes)} · одна запись до ${formatBytes(LIMITS.merge.maxEntryBytes)} · распакованный текст до ${formatBytes(LIMITS.merge.maxTotalUncompressedBytes)}`}</small></label>
        <div class="settings-card" id="mergeImportOptions">
          <div class="field-grid">
            <label class="field"><span>Кодировка исходных файлов</span><select id="mergeEncoding"><option value="utf-8">UTF-8 (по умолчанию)</option><option value="windows-1251">Windows-1251 / CP1251</option><option value="koi8-r">KOI8-R</option><option value="ibm866">CP866 / DOS Cyrillic</option></select></label>
            <label class="field"><span>Имена ZIP без UTF-8-флага</span><select id="mergeZipNameEncoding"><option value="cp437">CP437 (стандарт ZIP)</option><option value="ibm866">CP866 (русские DOS/Windows архивы)</option></select></label>
            <label class="field"><span>Переносы строк</span><select id="mergeNewlines"><option value="preserve">Сохранить без изменений</option><option value="lf">Нормализовать в LF</option><option value="crlf">Нормализовать в CRLF</option></select></label>
          </div>
          <p class="hint">Кодировка применяется явно ко всем выбранным текстовым файлам и текстовым записям ZIP. Автоматическое угадывание не используется, чтобы не подменять текст молча.</p>
        </div>
        <div class="section-row"><div><h3>Порядок объединения</h3><p class="muted" id="mergeStats">Пока ничего не добавлено</p></div><div class="inline-actions"><button class="text-button danger-text" id="mergePrepareCancel" type="button" hidden>Отменить проверку</button><button class="text-button danger-text" id="mergeClear" type="button" disabled>Очистить</button></div></div>
        <div class="file-list" id="mergeList" aria-live="polite"></div>
        <div class="notice" id="mergeSkipped" role="status" aria-live="polite" hidden></div>
        <div class="settings-card" id="mergeSettings" hidden>
          <div class="field-grid"><label class="field"><span>Формат результата</span><select id="mergeFormat"><option value="txt">TXT</option><option value="md">Markdown</option><option value="html">HTML</option><option value="json">JSON</option></select></label><label class="field"><span>Имя файла <em>необязательно</em></span><input id="mergeOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="mergeOutputPreview" />
            <small class="name-preview" id="mergeOutputPreview">Имя будет подобрано автоматически.</small></label></div>
          <label class="check-field"><input id="mergeIncludeNames" type="checkbox" /><span>Добавлять имена исходных файлов в результат</span></label>
          <div class="action-row"><button class="primary-button" id="mergeRun" type="button">Объединить и скачать</button><button class="secondary-button danger" id="mergeCancel" type="button" data-operation-cancel hidden>Отменить</button></div>
          <div class="progress-wrap" id="mergeProgress" hidden><div class="progress-head"><span id="mergeProgressLabel">Объединение…</span><span id="mergeProgressValue">…</span></div><div class="progress-track" role="progressbar" aria-label="Объединение файлов" aria-valuemin="0" aria-valuemax="100" id="mergeProgressTrack"><div class="progress-bar indeterminate" id="mergeProgressBar"></div></div></div>
        </div>
      </section>

      <section class="panel" id="panel-hash" role="tabpanel" aria-labelledby="tab-hash" tabindex="0" hidden>
        <div class="panel-heading"><div><p class="eyebrow">05 / ЦЕЛОСТНОСТЬ</p><h2>Проверка SHA-256</h2><p>${DESKTOP_PROFILE ? 'Файл открывается через системный диалог и проверяется по защищённому дескриптору. Путь к файлу из интерфейса не передаётся.' : 'Этот инструмент доступен в Windows Desktop и не использует браузерный доступ к произвольным путям.'}</p></div></div>
        <div class="settings-card">
          <div class="notice" id="hashDesktopNotice" role="status" aria-live="polite">${DESKTOP_PROFILE ? 'В Desktop доступна потоковая проверка выбранного файла по SHA-256.' : 'Проверка SHA-256 доступна только в Windows Desktop.'}</div>
          <div class="section-row"><div><h3 id="hashFileName">Файл не выбран</h3><p class="muted" id="hashFileSize">Выбери один файл через системный диалог.</p></div><div class="inline-actions"><button class="secondary-button" id="hashPick" type="button">Выбрать файл</button></div></div>
          <div class="action-row"><button class="primary-button" id="hashRun" type="button" disabled>Вычислить SHA-256</button><button class="secondary-button danger" id="hashCancel" type="button" hidden>Отменить</button></div>
          <div class="progress-wrap" id="hashProgress" hidden><div class="progress-head"><span id="hashProgressLabel">Чтение файла блоками по 1 MiB…</span><span id="hashProgressValue">…</span></div><div class="progress-track" role="progressbar" aria-label="Вычисление SHA-256" aria-valuemin="0" aria-valuemax="100"><div class="progress-bar indeterminate" id="hashProgressBar"></div></div><p class="hint">Точный процент и скорость не отображаются: текущий IPC-контракт не передаёт прогресс хеширования.</p></div>
          <label class="field" for="hashDigest"><span>SHA-256</span><input id="hashDigest" type="text" readonly autocomplete="off" placeholder="Здесь появится 64-символьный хеш" /></label>
          <p class="hint" id="hashBytesProcessed"></p>
        </div>
      </section>

      <section class="history-section">
        <details id="historyDetails"><summary>Недавние операции <span class="muted" id="historyCount">0</span></summary><div class="history-toolbar"><p class="hint">История хранит только имена результатов, формат, размер и время. Содержимое файлов не сохраняется.</p><button class="text-button danger-text" id="historyClear" type="button">Очистить историю</button></div><div id="historyList" class="history-list"></div></details>
      </section>
      </main>
    </div>
    <footer class="footer"><span>FileForge 5.5.2</span><span>Файлы остаются на устройстве</span></footer>
  </div>
  <div class="download-fallbacks" id="downloadFallbacks" role="region" aria-label="Последние файлы для скачивания" aria-live="polite"></div>
  <div class="toast-region" id="toastRegion" role="region" aria-label="Уведомления" aria-live="polite" aria-atomic="false"></div>
`;
