import { isFileForgeDesktop } from '../platform/native';

const TOOL_META: Record<string, { title: string; subtitle: string }> = {
  images: { title: 'Изображения', subtitle: 'Преобразование изображений на устройстве.' },
  text: { title: 'Текст в файл', subtitle: 'Создание текстового документа в выбранном формате.' },
  archive: { title: 'Архиватор', subtitle: 'Создание и проверка ZIP-архивов.' },
  merge: { title: 'Объединение', subtitle: 'Сбор текстовых документов в один файл.' },
  hash: { title: 'SHA-256', subtitle: 'Проверка целостности файла по криптографическому отпечатку.' },
};

const SETTINGS: Array<{ tool: string; selector: string; label: string }> = [
  { tool: 'images', selector: '#imageSettings', label: 'Параметры преобразования' },
  { tool: 'text', selector: '#panel-text > .settings-card', label: 'Формат и имя файла' },
  { tool: 'archive', selector: '#archiveSettings', label: 'Параметры ZIP' },
  { tool: 'merge', selector: '#mergeImportOptions', label: 'Параметры импорта' },
  { tool: 'merge', selector: '#mergeSettings', label: 'Параметры результата' },
];

function node<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string, text?: string): HTMLElementTagNameMap[K] {
  const result = document.createElement(tag);
  if (className) result.className = className;
  if (text !== undefined) result.textContent = text;
  return result;
}

export function initWebShell(): void {
  const sidebar = document.querySelector<HTMLElement>('.sidebar');
  const main = document.querySelector<HTMLElement>('#appMain');
  const tabs = sidebar?.querySelector<HTMLElement>('.tabs');
  const intro = main?.querySelector<HTMLElement>('.intro');
  if (!sidebar || !main || !tabs || !intro) return;
  // Restore the original flat Web tab strip. Desktop-only help controls and wrappers
  // must not change the browser profile's layout or accessibility tree.
  for (const item of Array.from(tabs.querySelectorAll<HTMLElement>(':scope > .tool-nav-item'))) {
    const tab = item.querySelector<HTMLButtonElement>(':scope > .tab');
    if (tab) item.replaceWith(tab);
  }
  intro.after(tabs);
  sidebar.hidden = true;
}

export function initDesktopShell(): void {
  if (!isFileForgeDesktop()) return;
  const workspace = document.querySelector<HTMLElement>('.workspace');
  const main = document.querySelector<HTMLElement>('#appMain');
  const shell = document.querySelector<HTMLElement>('.shell');
  const topbarActions = document.querySelector<HTMLElement>('.topbar-actions');
  const tabs = document.querySelector<HTMLElement>('.tabs');
  if (!workspace || !main || !shell || !topbarActions || !tabs) return;

  const workspaceHeader = node('header', 'desktop-workspace-header');
  const headerCopy = node('div');
  const breadcrumb = node('div', 'desktop-breadcrumb');
  breadcrumb.append(node('span', undefined, 'FileForge'), node('span', undefined, ' / '));
  const activeTitle = node('strong', undefined, 'Изображения');
  activeTitle.id = 'desktopActiveToolTitle';
  breadcrumb.append(activeTitle);
  const subtitle = node('p', 'desktop-workspace-subtitle', TOOL_META['images']!.subtitle);
  subtitle.id = 'desktopActiveToolSubtitle';
  headerCopy.append(breadcrumb, subtitle);
  const scope = node('div', 'desktop-scope-chip', 'Windows Desktop · локальная обработка');
  workspaceHeader.append(headerCopy, scope);
  const intro = main.querySelector('.intro');
  if (intro) intro.before(workspaceHeader);
  else main.prepend(workspaceHeader);

  const inspector = node('aside', 'desktop-inspector');
  inspector.id = 'desktopInspector';
  inspector.setAttribute('aria-label', 'Параметры активного инструмента');
  const inspectorHeader = node('div', 'desktop-inspector-header');
  const inspectorTitleWrap = node('div');
  const inspectorTitle = node('h2', undefined, 'Параметры изображений');
  inspectorTitle.id = 'desktopInspectorTitle';
  inspectorTitleWrap.append(inspectorTitle, node('p', undefined, 'Настройки выбранного инструмента'));
  const close = node('button', 'secondary-button desktop-inspector-close', '×');
  close.type = 'button';
  close.setAttribute('aria-label', 'Закрыть панель параметров');
  inspectorHeader.append(inspectorTitleWrap, close);
  const inspectorBody = node('div', 'desktop-inspector-body');
  inspectorBody.id = 'desktopInspectorContent';
  inspector.append(inspectorHeader, inspectorBody);
  workspace.append(inspector);

  for (const setting of SETTINGS) {
    const control = document.querySelector<HTMLElement>(setting.selector);
    if (!control) continue;
    const section = node('section', 'desktop-inspector-section');
    section.dataset['inspectorTool'] = setting.tool;
    section.setAttribute('aria-label', setting.label);
    section.append(control);
    inspectorBody.append(section);
  }

  const empty = node('p', 'desktop-inspector-empty', 'У этого инструмента нет дополнительных параметров. Основная операция находится в центральной рабочей области.');
  empty.id = 'desktopInspectorEmpty';
  inspectorBody.prepend(empty);

  const capability = node('section', 'desktop-capability-card');
  capability.append(node('h3', undefined, 'Текущий режим'));
  capability.append(node('p', undefined, 'Сейчас доступны защищённый просмотр выбранной папки и вычисление SHA-256 по открытому системному дескриптору.'));
  capability.append(node('p', undefined, 'Операции с архивами, преобразование, объединение и сохранение результатов не включены: для них ещё нужен нативный потоковый движок, Output Broker и восстановление после сбоев.'));
  capability.append(node('p', undefined, 'Целевое правило Desktop: без искусственных квот на число и размер файлов. Обработка должна идти потоками с ограниченной памятью; физические пределы диска и файловой системы сохраняются.'));
  inspectorBody.append(capability);

  const toggle = document.querySelector<HTMLButtonElement>('#desktopInspectorToggle');
  if (toggle) {
    toggle.hidden = false;
    const initialOverlayLayout = window.matchMedia('(max-width: 1199px)').matches;
    toggle.setAttribute('aria-expanded', String(!initialOverlayLayout));
    toggle.addEventListener('click', () => {
      const overlayLayout = window.matchMedia('(max-width: 1199px)').matches;
      const className = overlayLayout ? 'inspector-open' : 'inspector-collapsed';
      document.documentElement.classList.toggle(className);
      const expanded = overlayLayout
        ? document.documentElement.classList.contains('inspector-open')
        : !document.documentElement.classList.contains('inspector-collapsed');
      toggle.setAttribute('aria-expanded', String(expanded));
    });
  }
  close.addEventListener('click', () => {
    document.documentElement.classList.remove('inspector-open');
    if (toggle) toggle.setAttribute('aria-expanded', 'false');
  });
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      document.documentElement.classList.remove('inspector-open');
      if (toggle && window.matchMedia('(max-width: 1199px)').matches) toggle.setAttribute('aria-expanded', 'false');
    }
  });

  const statusBar = node('div', 'desktop-status-bar');
  const statusLeft = node('div', 'desktop-status-left');
  const statusRight = node('div', 'desktop-status-right');
  statusLeft.append(node('span', 'desktop-status-item', 'Локальная обработка · файлы остаются на устройстве'));
  const folderStatus = node('span', 'desktop-status-item', 'Папка не выбрана');
  folderStatus.id = 'desktopFolderStatus';
  statusLeft.append(folderStatus);
  statusRight.append(node('span', 'desktop-status-item', 'Запись результатов: отключена до безопасного Output Broker'));
  statusBar.append(statusLeft, statusRight);
  const footer = shell.querySelector('.footer');
  if (footer) footer.before(statusBar);
  else shell.append(statusBar);

  const updateActiveTool = () => {
    const activeTab = tabs.querySelector<HTMLButtonElement>('.tab.active');
    const tool = activeTab?.dataset['tab'] ?? 'images';
    const meta = TOOL_META[tool] ?? TOOL_META['images']!;
    activeTitle.textContent = meta.title;
    subtitle.textContent = meta.subtitle;
    inspectorTitle.textContent = tool === 'archive' ? 'Параметры архива' : `Настройки: ${meta.title.toLocaleLowerCase('ru-RU')}`;
    for (const section of inspectorBody.querySelectorAll<HTMLElement>('.desktop-inspector-section')) {
      const shouldHide = section.dataset['inspectorTool'] !== tool;
      if (section.hidden !== shouldHide) section.hidden = shouldHide;
    }
    const activeSections = Array.from(inspectorBody.querySelectorAll<HTMLElement>('.desktop-inspector-section:not([hidden])'));
    const hasVisibleSettings = activeSections.some((section) => {
      const child = section.firstElementChild as HTMLElement | null;
      return Boolean(child && !child.hidden);
    });
    if (empty.hidden !== hasVisibleSettings) empty.hidden = hasVisibleSettings;
  };
  const settingsObserver = new MutationObserver((records) => {
    if (records.some((record) => record.target !== empty)) updateActiveTool();
  });
  settingsObserver.observe(inspectorBody, { attributes: true, attributeFilter: ['hidden'], subtree: true });
  tabs.addEventListener('click', (event) => {
    if ((event.target as Element | null)?.closest('.tab')) updateActiveTool();
  });
  const tabsObserver = new MutationObserver(updateActiveTool);
  tabsObserver.observe(tabs, { attributes: true, attributeFilter: ['class'], subtree: true });
  updateActiveTool();

  const directoryStatus = document.querySelector<HTMLElement>('#directoryStatus');
  if (directoryStatus) {
    const mirrorStatus = () => {
      folderStatus.textContent = directoryStatus.textContent?.trim() || 'Папка не выбрана';
      folderStatus.title = folderStatus.textContent;
    };
    mirrorStatus();
    const observer = new MutationObserver(mirrorStatus);
    observer.observe(directoryStatus, { childList: true, characterData: true, subtree: true });
  }

  // Desktop uses the same real directory manifest in the left rail; no fake folder rows are inserted.
  const folderPicker = document.querySelector<HTMLButtonElement>('#desktopOpenFolder');
  if (folderPicker) folderPicker.hidden = false;
}


/** Keep real option controls visible in the inspector, but non-interactive until their
 * corresponding native streaming/output engines are implemented and accepted. */
export function lockDesktopInspectorControls(): void {
  if (!isFileForgeDesktop()) return;
  for (const id of ['imageSettings', 'archiveSettings', 'mergeSettings']) {
    const panel = document.getElementById(id);
    if (panel) panel.hidden = false;
  }
  const inspector = document.getElementById('desktopInspectorContent');
  if (!inspector) return;
  for (const control of inspector.querySelectorAll<HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement | HTMLButtonElement>(
    '.desktop-inspector-section input, .desktop-inspector-section select, .desktop-inspector-section textarea, .desktop-inspector-section button',
  )) {
    control.disabled = true;
    control.title = 'Параметр будет активирован после подключения и проверки нативного потокового движка.';
  }
}
