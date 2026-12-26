import { createId } from '../core/ids';
import { LIMITS } from '../core/config';
import { validateFileName, validateFileSize, formatBytes } from '../core/validation';
import { sanitizePathSegment } from '../core/file-names';
import { planDirectoryArchiveSelection } from '../core/directory-selection';
import { downloadBlob } from '../core/download';
import { toUserMessage, isAbortError } from '../core/errors';
import { autoSortFolder, type ArchiveCompressionMethod } from '../engines/archive';
import { createArchiveInWorker } from '../engines/background';
import { state } from './state';
import { $, getOutputName, makeFileRow, makeRemoveButton, resetProgress, setProgress, setupDropzone, setupNamePreview, toast } from './dom';
import { beginOperation, finishOperation, isBusy } from './operation';
import { saveOperation } from './history-panel';
import { isFileForgeDesktop } from '../platform/native';

function folderNames(): string[] {
  const paths = new Map<string, string>();
  const addPath = (path: string): void => {
    if (!path) return;
    const segments = path.split('/');
    for (let depth = 1; depth <= segments.length; depth += 1) {
      const folderPath = segments.slice(0, depth).join('/');
      const key = folderPath.toLocaleLowerCase('en-US');
      if (!paths.has(key)) paths.set(key, folderPath);
    }
  };
  state.archiveFolders.forEach((folder) => addPath(folder.name));
  state.archive.forEach((item) => addPath(item.folder));
  return Array.from(paths.values());
}

function renderArchive(): void {
  const list = $('archiveList');
  list.replaceChildren();
  const folders = folderNames();

  const orderedEvents = [
    ...state.archive.map((item) => ({ kind: 'file' as const, seq: item.seq, item })),
    ...state.archiveFolders.map((folder) => ({ kind: 'folder' as const, seq: folder.seq, folder })),
  ].sort((a, b) => {
    const left = BigInt(a.seq);
    const right = BigInt(b.seq);
    return left < right ? -1 : left > right ? 1 : 0;
  });

  for (const event of orderedEvents) {
    if (event.kind === 'folder') {
      const row = makeFileRow(`${event.folder.name}/`, 0, '▱');
      const sequence = document.createElement('span');
      sequence.className = 'selection-sequence';
      sequence.textContent = event.seq;
      sequence.setAttribute('aria-label', `Порядок добавления ${event.seq}`);
      row.querySelector('.file-row-meta')?.prepend(sequence);
      row.querySelector('.file-row-meta')?.append(document.createTextNode(' · Папка'));
      list.append(row);
      continue;
    }

    const item = event.item;
    const row = makeFileRow(item.name, item.file.size, '▤');
    const sequence = document.createElement('span');
    sequence.className = 'selection-sequence';
    sequence.textContent = item.seq;
    sequence.setAttribute('aria-label', `Порядок добавления ${item.seq}`);
    row.querySelector('.file-row-meta')?.prepend(sequence);
    const controls = document.createElement('div');
    controls.className = 'file-row-controls';
    const select = document.createElement('select');
    select.className = 'compact-select';
    select.setAttribute('aria-label', `Папка для ${item.name}`);
    const rootOption = document.createElement('option');
    rootOption.value = '';
    rootOption.textContent = 'Корень архива';
    select.append(rootOption);
    for (const folder of folders) {
      const option = document.createElement('option');
      option.value = folder;
      option.textContent = folder;
      select.append(option);
    }
    select.value = item.folder;
    select.addEventListener('change', () => {
      if (isBusy()) return;
      item.folder = select.value;
      renderArchiveStats();
    });
    controls.append(select, makeRemoveButton(item.name, () => {
      if (isBusy()) return;
      state.archive = state.archive.filter((entry) => entry.id !== item.id);
      renderArchive();
    }));
    row.append(controls);
    list.append(row);
  }

  const totalBytes = state.archive.reduce((sum, item) => sum + item.file.size, 0);
  const hasEntries = state.archive.length > 0 || state.archiveFolders.length > 0;
  $('archiveStats').textContent = hasEntries
    ? `${state.archive.length} файлов · ${formatBytes(totalBytes)} из ${formatBytes(LIMITS.archive.maxTotalBytes)} · ${folders.length} папок`
    : 'Пока ничего не добавлено';
  $('archiveClear').toggleAttribute('disabled', !hasEntries || isBusy() || state.archivePreparing || isFileForgeDesktop());
  $('archiveSort').toggleAttribute('disabled', !state.archive.length || isBusy() || state.archivePreparing || isFileForgeDesktop());
  // Keep the explicit-folder form available even before the first file is added.
  $('archiveTools').hidden = isFileForgeDesktop();
  $('archiveSettings').hidden = !hasEntries || isFileForgeDesktop();
  $('archiveRun').toggleAttribute('disabled', isBusy() || state.archivePreparing || !hasEntries || isFileForgeDesktop());
  $('archiveFiles').toggleAttribute('disabled', isBusy() || state.archivePreparing || isFileForgeDesktop());
  $('archiveDirectoryFiles').toggleAttribute('disabled', isBusy() || state.archivePreparing || isFileForgeDesktop());
}

function renderArchiveStats(): void {
  const folders = folderNames();
  const totalBytes = state.archive.reduce((sum, item) => sum + item.file.size, 0);
  $('archiveStats').textContent = `${state.archive.length} файлов · ${formatBytes(totalBytes)} из ${formatBytes(LIMITS.archive.maxTotalBytes)} · ${folders.length} папок`;
}

async function addArchiveFiles(files: File[]): Promise<void> {
  if (isFileForgeDesktop()) {
    toast('Импорт файлов в Desktop будет включён вместе с потоковым нативным архиватором.', 'warning');
    return;
  }
  if (isBusy()) {
    toast('Дождись завершения текущей операции.', 'warning');
    return;
  }
  if (state.archivePreparing || state.imagePreparing || state.mergePreparing) {
    toast('Дождись завершения подготовки файлов: порядок добавления должен оставаться однозначным.', 'warning');
    return;
  }

  // Reserve the entire FileList in one critical section before validation or
  // worker activity can introduce completion-order differences.
  state.archivePreparing = true;
  renderArchive();
  try {
    const sequences = await state.selectionSequence.nextManyAsync(files.length);
    const rejected: string[] = [];
    for (const [index, file] of files.entries()) {
      try {
        if (state.archive.length >= LIMITS.archive.maxFiles) throw new Error(`Лимит — ${LIMITS.archive.maxFiles} файлов.`);
        validateFileName(file);
        validateFileSize(file, LIMITS.archive.maxFileBytes);
        const total = state.archive.reduce((sum, item) => sum + item.file.size, 0) + file.size;
        if (total > LIMITS.archive.maxTotalBytes) throw new Error(`Общий размер выбранных файлов превысит ${formatBytes(LIMITS.archive.maxTotalBytes)}.`);
        state.archive.push({ id: createId('archive'), seq: sequences[index]!, file, name: file.name, folder: '' });
      } catch (error) {
        rejected.push(`${file.name}: ${toUserMessage(error)}`);
      }
    }
    if (state.archive.length) toast(`В архиве файлов: ${state.archive.length}.`, 'success');
    rejected.slice(0, 4).forEach((message) => toast(message, 'warning'));
    if (rejected.length > 4) toast(`Ещё отклонено файлов: ${rejected.length - 4}.`, 'warning');
  } catch (error) {
    toast(toUserMessage(error), 'error');
  } finally {
    state.archivePreparing = false;
    renderArchive();
  }
}

/** Add a complete non-empty directory tree while retaining nested paths. */
async function addArchiveDirectoryFiles(files: File[]): Promise<void> {
  if (isFileForgeDesktop()) {
    toast('Импорт папок в Desktop будет включён вместе с потоковым нативным архиватором.', 'warning');
    return;
  }
  if (isBusy()) {
    toast('Дождись завершения текущей операции.', 'warning');
    return;
  }
  if (state.archivePreparing || state.imagePreparing || state.mergePreparing) {
    toast('Дождись завершения подготовки файлов: порядок добавления должен оставаться однозначным.', 'warning');
    return;
  }

  state.archivePreparing = true;
  renderArchive();
  try {
    // The browser directory picker returns untrusted relative-path metadata.
    // Validate the entire selection before reserving sequence values or mutating
    // app state so a malformed tree cannot leave a partial directory structure.
    const existingFolders = folderNames();
    const plan = planDirectoryArchiveSelection(files, existingFolders);
    if (existingFolders.length + plan.folders.length > LIMITS.archive.maxFolders) {
      throw new Error(`В ZIP можно создать не более ${LIMITS.archive.maxFolders} уникальных папок.`);
    }
    if (state.archive.length + plan.files.length > LIMITS.archive.maxFiles) {
      throw new Error(`В архиве можно разместить не более ${LIMITS.archive.maxFiles} файлов. Сначала удали лишние элементы.`);
    }

    let totalBytes = state.archive.reduce((sum, item) => sum + item.file.size, 0);
    for (const entry of plan.files) {
      validateFileName(entry.file);
      validateFileSize(entry.file, LIMITS.archive.maxFileBytes);
      totalBytes += entry.file.size;
      if (!Number.isSafeInteger(totalBytes) || totalBytes > LIMITS.archive.maxTotalBytes) {
        throw new Error(`Общий размер выбранных файлов превысит ${formatBytes(LIMITS.archive.maxTotalBytes)}.`);
      }
    }

    // Folder and file events share one contiguous range. Folder events are
    // emitted at first encounter in the browser's FileList traversal order;
    // no asynchronous preparation can reorder a directory tree after this.
    const sequences = await state.selectionSequence.nextManyAsync(plan.events.length);
    const newFolders = new Map<string, { id: string; seq: string; name: string }>();
    const newFiles: typeof state.archive = [];
    plan.events.forEach((event, index) => {
      const seq = sequences[index]!;
      if (event.kind === 'folder') {
        newFolders.set(event.folderPath.toLocaleLowerCase('en-US'), {
          id: createId('folder'),
          seq,
          name: event.folderPath,
        });
        return;
      }
      const entry = plan.files[event.fileIndex]!;
      newFiles.push({
        id: createId('archive'),
        seq,
        file: entry.file,
        name: entry.name,
        folder: entry.folder,
      });
    });

    // Commit only after the plan and all sequence values are valid.
    state.archiveFolders.push(...newFolders.values());
    state.archive.push(...newFiles);
    toast(`Добавлено: ${newFiles.length} файлов и ${newFolders.size} папок.`, 'success');
  } catch (error) {
    toast(toUserMessage(error), 'error');
  } finally {
    state.archivePreparing = false;
    renderArchive();
  }
}

async function addArchiveFolder(): Promise<void> {
  if (isFileForgeDesktop()) {
    toast('Создание структуры архива в Desktop будет включено вместе с нативным архиватором.', 'warning');
    return;
  }
  if (isBusy() || state.archivePreparing || state.imagePreparing || state.mergePreparing) {
    toast('Дождись завершения текущей подготовки файлов.', 'warning');
    return;
  }
  const input = $('folderName') as HTMLInputElement;
  const rawValue = input.value.trim();
  if (!rawValue) {
    toast('Введи название папки.', 'warning');
    return;
  }
  const normalized = sanitizePathSegment(rawValue, 'folder');
  const safe = normalized.filename.slice(0, 40).replace(/[. ]+$/g, '');
  if (!safe) {
    toast('Название папки недопустимо.', 'warning');
    return;
  }
  const isDuplicate = () => folderNames().some((folder) => folder.toLocaleLowerCase('ru-RU') === safe.toLocaleLowerCase('ru-RU'));
  if (folderNames().length >= LIMITS.archive.maxFolders) {
    toast(`В ZIP можно создать не более ${LIMITS.archive.maxFolders} уникальных папок, включая папки, назначенные файлам.`, 'warning');
    return;
  }
  if (isDuplicate()) {
    toast('Такая папка уже существует.', 'warning');
    return;
  }

  state.archivePreparing = true;
  renderArchive();
  try {
    const seq = await state.selectionSequence.nextAsync();
    // Re-check after the async lock acquisition. The reservation may be a gap
    // if another UI event created the same folder while this operation waited.
    if (folderNames().length >= LIMITS.archive.maxFolders || isDuplicate()) {
      toast('Папка уже существует или достигнут лимит папок.', 'warning');
      return;
    }
    state.archiveFolders.push({ id: createId('folder'), seq, name: safe });
    input.value = '';
    toast(`Папка «${safe}» добавлена.`, 'success');
  } catch (error) {
    toast(toUserMessage(error), 'error');
  } finally {
    state.archivePreparing = false;
    renderArchive();
  }
}

async function runArchive(): Promise<void> {
  if (isFileForgeDesktop()) {
    toast('Создание ZIP в Desktop отключено до реализации безопасного Output Broker.', 'warning');
    return;
  }
  if ((!state.archive.length && !state.archiveFolders.length) || !beginOperation('archive')) return;
  const controller = new AbortController();
  state.activeAbort = controller;
  try {
    const filename = getOutputName('archiveOutputName', 'fileforge-archive', 'zip');
    const compressionMethod = ($('archiveCompression') as HTMLSelectElement).value as ArchiveCompressionMethod;
    const compressionLevel = Number(($('archiveCompressionLevel') as HTMLSelectElement).value);
    $('archiveCancel').hidden = false;
    setProgress('archive', 0, 'Подготовка файлов…');
    const blob = await createArchiveInWorker(
      state.archive,
      state.archiveFolders,
      controller.signal,
      (progress) => setProgress('archive', progress.percent, progress.percent < 20 ? 'Добавление файлов…' : 'Формирование ZIP-архива…'),
      { method: compressionMethod, level: compressionLevel },
    );
    if (!(blob instanceof Blob) || blob.type !== 'application/zip' || blob.size < 22 || blob.size > LIMITS.archive.maxOutputBytes) {
      throw new Error('ZIP-результат не прошёл проверку типа или размера. Файл не сохранён.');
    }
    setProgress('archive', 100, 'Архив готов к скачиванию.');
    downloadBlob(blob, filename);
    saveOperation('archive', filename, 'ZIP', blob.size, state.archive.length);
    toast(`Архив ${filename} создан.`, 'success');
  } catch (error) {
    if (isAbortError(error)) toast('Создание архива отменено.', 'warning');
    else toast(toUserMessage(error), 'error');
  } finally {
    $('archiveCancel').hidden = true;
    finishOperation('archive');
    window.setTimeout(() => resetProgress('archive'), 1800);
    renderArchive();
  }
}

export function initArchive(): void {
  setupDropzone('archiveDrop', 'archiveFiles', addArchiveFiles);
  const directoryInput = $('archiveDirectoryFiles') as HTMLInputElement;
  if (isFileForgeDesktop()) {
    directoryInput.disabled = true;
  } else {
    directoryInput.addEventListener('change', () => {
      const selected = Array.from(directoryInput.files ?? []);
      void addArchiveDirectoryFiles(selected).finally(() => { directoryInput.value = ''; });
    });
  }
  $('archiveClear').addEventListener('click', () => {
    if (isBusy()) return;
    state.archive = [];
    state.archiveFolders = [];
    renderArchive();
  });
  $('archiveSort').addEventListener('click', () => {
    if (isBusy()) return;
    state.archive.forEach((item) => { item.folder = autoSortFolder(item.name); });
    // Auto-folders are derived from file assignments; explicit user folders
    // remain in their original add-order sequence and are not overwritten.
    renderArchive();
    toast('Файлы распределены по категориям.', 'success');
  });
  $('folderForm').addEventListener('submit', (event) => {
    event.preventDefault();
    void addArchiveFolder();
  });
  $('archiveCompression').addEventListener('change', () => {
    const storeOnly = ($('archiveCompression') as HTMLSelectElement).value === 'STORE';
    ($('archiveCompressionLevel') as HTMLSelectElement).disabled = storeOnly;
    $('archiveCompressionLevelField').toggleAttribute('hidden', storeOnly);
  });
  $('archiveCompression').dispatchEvent(new Event('change'));
  $('archiveRun').addEventListener('click', () => void runArchive());
  $('archiveCancel').addEventListener('click', () => state.activeAbort?.abort());
  setupNamePreview('archiveOutputName', 'archiveOutputPreview', 'fileforge-archive', () => 'zip');
  renderArchive();
}
