import './style.css';
import { APP_TEMPLATE } from './ui/template';
import { toast } from './ui/dom';
import { setupTabs } from './ui/tabs';
import { setupTheme } from './ui/theme';
import { initImages, revokeImagePreviews } from './ui/images-tab';
import { initText } from './ui/text-tab';
import { initArchive } from './ui/archive-tab';
import { initMerge } from './ui/merge-tab';
import { initHistory } from './ui/history-panel';
import { cancelCurrentOperation } from './ui/operation';
import { revokeDownloads } from './core/download';
import { isFileForgeDesktop } from './platform/native';
import { cleanupHashTool, initHashTool } from './ui/hash-tab';
import { initZipBrowser } from './ui/zip-browser';
import { cleanupDirectoryInspector, initDirectoryInspector } from './ui/directory-inspector';
import { initToolHelp } from './ui/tool-help';
import { initDesktopShell, initWebShell, lockDesktopInspectorControls } from './ui/desktop-shell';

const app = document.querySelector<HTMLDivElement>('#app');
if (!app) throw new Error('Не найден корневой элемент приложения.');

// GitHub Pages cannot attach frame-ancestors as a response header. Refuse to
// initialize when embedded; this is defense in depth, not a substitute for X-Frame-Options.
if (window.top !== window.self) {
  app.textContent = 'FileForge нельзя открыть внутри встроенного окна. Открой сайт в отдельной вкладке.';
  throw new Error('FileForge refuses to initialize inside a frame.');
}

const desktopProfile = isFileForgeDesktop();
if (desktopProfile) {
  document.documentElement.classList.add('desktop-app');
  // Load the three-panel Desktop visual system only inside the Tauri runtime.
  // Awaiting the stylesheet prevents the incorrect Web shell flashing first.
  await import('./style.desktop.css');
}

// The template is static. Every user-controlled string is inserted later via
// textContent, form values or typed Blob data — never interpolated into HTML.
app.innerHTML = APP_TEMPLATE;

if (desktopProfile) initDesktopShell();
else initWebShell();
setupTabs();
setupTheme();
if (desktopProfile) initToolHelp();
initImages();
initText();
initArchive();
initMerge();
initHistory();
initHashTool();
initZipBrowser();
initDirectoryInspector();

function applyDesktopOutputGate(): void {
  if (!isFileForgeDesktop()) return;
  const notice = document.createElement('div');
  notice.className = 'notice desktop-readonly-banner';
  notice.id = 'desktopOutputGate';
  notice.setAttribute('role', 'status');
  notice.textContent = 'Режим только чтение: доступны защищённый просмотр входной папки и SHA-256. Работа с архивами и сохранение результатов подключаются после потокового движка, безопасного Output Broker и восстановления после сбоев.';
  const main = document.querySelector('#appMain');
  if (main) main.insertBefore(notice, main.firstChild);
  for (const id of ['imageRun', 'textRun', 'archiveRun', 'mergeRun', 'imageFiles', 'archiveFiles', 'archiveDirectoryFiles', 'mergeFiles', 'textInput', 'folderName', 'zipBrowseFile', 'zipBrowseNameEncoding', 'zipBrowseSearch', 'zipBrowseTest']) {
    const control = document.getElementById(id) as (HTMLButtonElement | HTMLInputElement | HTMLTextAreaElement | null);
    if (control) {
      control.disabled = true;
      control.title = 'Отключено до реализации и проверки безопасного Output Broker.';
      if (control instanceof HTMLTextAreaElement) control.placeholder = 'Ввод текста будет включён вместе с безопасным сохранением результатов.';
    }
  }
  const archiveTools = document.getElementById('archiveTools');
  if (archiveTools) archiveTools.hidden = true;
  const zipBrowserCard = document.getElementById('zipBrowserCard');
  if (zipBrowserCard) zipBrowserCard.hidden = true;
  const folderSubmit = document.querySelector<HTMLButtonElement>('#folderForm button[type=submit]');
  if (folderSubmit) folderSubmit.disabled = true;
  const privacyChip = document.querySelector<HTMLElement>('.privacy-chip');
  const privacyLabel = document.querySelector<HTMLElement>('.privacy-label');
  if (privacyChip) privacyChip.dataset['mode'] = 'read-only';
  if (privacyLabel) privacyLabel.textContent = 'Desktop · только чтение';
  const introCopy = document.querySelector('.intro-copy');
  if (introCopy) introCopy.textContent = 'Локальная обработка на устройстве. В текущей сборке доступны защищённый просмотр папки и потоковый SHA-256; обработка и запись файлов подключаются после завершения безопасного нативного конвейера.';
}

applyDesktopOutputGate();
lockDesktopInspectorControls();

window.addEventListener('unhandledrejection', (event) => {
  console.error('[FileForge] Unhandled promise rejection:', event.reason);
  toast('Произошла непредвиденная ошибка. Подробности доступны в консоли разработчика.', 'error');
});

window.addEventListener('error', (event) => {
  console.error('[FileForge] Runtime error:', event.error ?? event.message);
});

window.addEventListener('beforeunload', () => {
  revokeImagePreviews();
  revokeDownloads();
  cleanupHashTool();
  cleanupDirectoryInspector();
});
document.addEventListener('keydown', (event) => {
  if (event.key === 'Escape') cancelCurrentOperation();
});

