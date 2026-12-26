import { LIMITS } from '../core/config';
import { isAbortError } from '../core/errors';
import { extractZipEntryBounded, inspectZipCentralDirectory, type ZipEntryMetadata, type ZipLegacyNameEncoding } from '../core/zip-security';
import { sanitizePathSegment } from '../core/file-names';
import { formatBytes } from '../core/validation';
import { downloadBlob } from '../core/download';
import { verifyZipFileInWorker } from '../engines/background';
import { isFileForgeDesktop } from '../platform/native';
import { $, toast } from './dom';

let archiveBuffer: ArrayBuffer | null = null;
let archiveEntries: ZipEntryMetadata[] = [];
let activeController: AbortController | null = null;
let activeFileName = '';
let activeFile: File | null = null;
let loadGeneration = 0;

function clearArchive(resetFileInput = true): void {
  loadGeneration += 1;
  activeController?.abort();
  activeController = null;
  archiveBuffer = null;
  archiveEntries = [];
  activeFileName = '';
  activeFile = null;
  if (resetFileInput) ($('zipBrowseFile') as HTMLInputElement).value = '';
  ($('zipBrowseSearch') as HTMLInputElement).value = '';
  $('zipBrowseSearchField').hidden = true;
  $('zipBrowseEntries').replaceChildren();
  $('zipBrowseStatus').textContent = 'Архив не выбран.';
  ($('zipBrowseClear') as HTMLButtonElement).disabled = true;
  ($('zipBrowseTest') as HTMLButtonElement).disabled = true;
  $('zipBrowseCancel').hidden = true;
}

function renderEntries(): void {
  const target = $('zipBrowseEntries');
  target.replaceChildren();
  const query = ($('zipBrowseSearch') as HTMLInputElement).value.trim().toLocaleLowerCase();
  const visible = archiveEntries.filter((entry) => entry.name.toLocaleLowerCase().includes(query));
  for (const entry of visible) {
    const row = document.createElement('div');
    row.className = 'file-row zip-entry-row';
    const icon = document.createElement('span');
    icon.className = 'file-row-icon';
    icon.setAttribute('aria-hidden', 'true');
    icon.textContent = entry.isDirectory ? '▱' : '▤';
    const body = document.createElement('div');
    body.className = 'file-row-body';
    const title = document.createElement('strong');
    title.className = 'file-row-name';
    title.textContent = entry.name;
    title.title = entry.name;
    const meta = document.createElement('span');
    meta.className = 'file-row-meta';
    meta.textContent = entry.isDirectory
      ? 'Папка'
      : `${formatBytes(entry.uncompressedSize)} · ${entry.compressionMethod === 0 ? 'STORE' : 'DEFLATE'} · CRC32`;
    body.append(title, meta);
    row.append(icon, body);
    if (!entry.isDirectory) {
      const button = document.createElement('button');
      button.className = 'secondary-button compact-button';
      button.type = 'button';
      button.textContent = 'Извлечь';
      button.disabled = activeController !== null || isFileForgeDesktop();
      if (isFileForgeDesktop()) button.title = 'Извлечение в Desktop временно закрыто до реализации Output Broker; каталог и поиск доступны.';
      button.setAttribute('aria-label', `Извлечь ${entry.name}`);
      button.addEventListener('click', () => void extractEntry(entry));
      row.append(button);
    }
    target.append(row);
  }
  if (!visible.length && archiveEntries.length) {
    const empty = document.createElement('p');
    empty.className = 'muted';
    empty.textContent = 'По этому запросу записей нет.';
    target.append(empty);
  }
  ($('zipBrowseTest') as HTMLButtonElement).disabled = !archiveBuffer || activeController !== null;
  $('zipBrowseStatus').textContent = archiveBuffer
    ? `${activeFileName} · ${archiveEntries.length} записей · показано ${visible.length}. ${isFileForgeDesktop() ? 'В Desktop извлечение заблокировано до Output Broker.' : 'Извлечение каждой записи проверяет размер и CRC32.'}`
    : 'Архив не выбран.';
}

async function openArchive(file: File): Promise<void> {
  clearArchive(false);
  const generation = loadGeneration;
  if (file.size < 22 || file.size > LIMITS.merge.maxZipBytes) {
    toast(`ZIP должен иметь размер от 22 байт до ${formatBytes(LIMITS.merge.maxZipBytes)}.`, 'warning');
    return;
  }
  try {
    const buffer = await file.arrayBuffer();
    if (generation !== loadGeneration) return;
    const legacyNameEncoding = ($('zipBrowseNameEncoding') as HTMLSelectElement).value as ZipLegacyNameEncoding;
    const entries = inspectZipCentralDirectory(buffer, legacyNameEncoding);
    if (generation !== loadGeneration) return;
    archiveBuffer = buffer;
    archiveEntries = entries;
    activeFileName = file.name;
    activeFile = file;
    $('zipBrowseSearchField').hidden = false;
    ($('zipBrowseClear') as HTMLButtonElement).disabled = false;
    ($('zipBrowseTest') as HTMLButtonElement).disabled = false;
    renderEntries();
    toast(`ZIP проверен: ${entries.length} записей.`, 'success');
  } catch (error) {
    if (generation !== loadGeneration) return;
    clearArchive();
    toast(error instanceof Error ? error.message : 'ZIP-архив отклонён.', 'error');
  }
}

async function testArchive(): Promise<void> {
  const file = activeFile;
  if (!file || activeController) return;
  const controller = new AbortController();
  const testGeneration = loadGeneration;
  let verificationSummary: string | null = null;
  activeController = controller;
  $('zipBrowseCancel').hidden = false;
  $('zipBrowseStatus').textContent = 'Проверка всех файлов архива в отдельном потоке…';
  renderEntries();
  try {
    const legacyNameEncoding = ($('zipBrowseNameEncoding') as HTMLSelectElement).value as ZipLegacyNameEncoding;
    const result = await verifyZipFileInWorker(file, legacyNameEncoding, controller.signal, (progress) => {
      if (testGeneration !== loadGeneration || activeController !== controller) return;
      $('zipBrowseStatus').textContent = `Проверка архива: ${Math.round(progress.percent)}% · CRC32 каждой записи.`;
    });
    if (testGeneration !== loadGeneration) return;
    verificationSummary = `Проверка завершена: ${result.filesChecked} файлов и ${result.directoriesChecked} папок · ${formatBytes(result.uncompressedBytesChecked)}. Все CRC32 совпали.`;
    toast(`Архив цел: ${result.filesChecked} файлов, ${result.directoriesChecked} папок, ${formatBytes(result.uncompressedBytesChecked)} распакованных данных. Все CRC32 совпали.`, 'success');
  } catch (error) {
    if (testGeneration !== loadGeneration) return;
    if (isAbortError(error)) toast('Проверка архива отменена.', 'warning');
    else toast(error instanceof Error ? error.message : 'Проверка архива не пройдена.', 'error');
  } finally {
    if (activeController === controller) {
      activeController = null;
      if (testGeneration === loadGeneration) {
        $('zipBrowseCancel').hidden = true;
        renderEntries();
      }
    }
  }
}

async function extractEntry(entry: ZipEntryMetadata): Promise<void> {
  if (isFileForgeDesktop()) {
    toast('Извлечение ZIP в Desktop отключено до реализации безопасного Output Broker.', 'warning');
    return;
  }
  if (!archiveBuffer || activeController || entry.isDirectory) return;
  const controller = new AbortController();
  const extractionGeneration = loadGeneration;
  const sourceBuffer = archiveBuffer;
  activeController = controller;
  $('zipBrowseCancel').hidden = false;
  renderEntries();
  try {
    const bytes = await extractZipEntryBounded(
      sourceBuffer,
      entry,
      Math.min(LIMITS.merge.maxEntryBytes, entry.uncompressedSize),
      controller.signal,
    );
    if (controller.signal.aborted || extractionGeneration !== loadGeneration) throw new DOMException('Операция отменена.', 'AbortError');
    const leafName = entry.name.slice(entry.name.lastIndexOf('/') + 1);
    const safeName = sanitizePathSegment(leafName, 'file').filename;
    const stableBytes = bytes.slice().buffer as ArrayBuffer;
    const blob = new Blob([stableBytes], { type: 'application/octet-stream' });
    downloadBlob(blob, safeName);
    toast(`Извлечено: ${entry.name} (${formatBytes(bytes.byteLength)}). CRC32 совпадает.`, 'success');
  } catch (error) {
    if (extractionGeneration !== loadGeneration) return;
    if (isAbortError(error)) toast('Извлечение отменено.', 'warning');
    else toast(error instanceof Error ? error.message : 'Не удалось извлечь запись ZIP.', 'error');
  } finally {
    if (activeController === controller) {
      activeController = null;
      if (extractionGeneration === loadGeneration) {
        $('zipBrowseCancel').hidden = true;
        renderEntries();
      }
    }
  }
}

export function initZipBrowser(): void {
  if (isFileForgeDesktop()) {
    // The current ZIP reader materializes the full archive in WebView memory and
    // enforces browser quotas. Do not expose it as an allegedly unlimited Desktop path.
    $('zipBrowserCard').hidden = true;
    return;
  }
  $('zipBrowseFile').addEventListener('change', () => {
    const input = $('zipBrowseFile') as HTMLInputElement;
    const file = input.files?.[0];
    if (file) void openArchive(file);
  });
  $('zipBrowseSearch').addEventListener('input', renderEntries);
  $('zipBrowseNameEncoding').addEventListener('change', () => {
    const file = activeFile;
    if (file) void openArchive(file);
  });
  $('zipBrowseCancel').addEventListener('click', () => activeController?.abort());
  $('zipBrowseTest').addEventListener('click', () => void testArchive());
  $('zipBrowseClear').addEventListener('click', clearArchive);
  clearArchive();
}
