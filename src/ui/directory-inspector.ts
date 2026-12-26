import {
  cancelNativeDirectoryScan,
  createOperationId,
  isFileForgeDesktop,
  listNativeDirectory,
  pickNativeDirectory,
  revokeNativeDirectoryGrant,
  subscribeToNativeDirectoryProgress,
  type DirectoryEntry,
  type GrantDescriptor,
} from '../platform/native';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { formatBytes } from '../core/validation';
import { validateDirectoryPage } from '../core/directory-page';
import { $, toast } from './dom';

const PAGE_SIZE = 100;

let activeGrant: GrantDescriptor | null = null;
let activeOperationId: string | null = null;
let unlistenProgress: UnlistenFn | null = null;
let generation = 0;
let nextAfterSequence = '1';
let hasMore = false;
let listing = false;
let loadedCount = 0;
let depthBySequence = new Map<string, number>([['1', 0]]);
let lastProgress: { at: number; bytes: bigint } | null = null;
let smoothedRate = 0;

function formatNativeBytes(value: string): string {
  if (!/^(0|[1-9][0-9]*)$/.test(value)) throw new TypeError('Invalid native byte count.');
  const bytes = BigInt(value);
  const units = ['Б', 'КБ', 'МБ', 'ГБ', 'ТБ', 'ПБ', 'ЭБ'];
  let divisor = 1n;
  let unitIndex = 0;
  while (unitIndex < units.length - 1 && bytes >= divisor * 1024n) {
    divisor *= 1024n;
    unitIndex += 1;
  }
  if (unitIndex === 0) return `${bytes.toString()} ${units[unitIndex]}`;
  const tenths = (bytes * 10n + divisor / 2n) / divisor;
  return `${(tenths / 10n).toString()}.${(tenths % 10n).toString()} ${units[unitIndex]}`;
}

function setStatus(message: string): void {
  $('directoryStatus').textContent = message;
}

function renderEntry(entry: DirectoryEntry): HTMLElement {
  const row = document.createElement('div');
  row.className = 'file-row directory-entry-row';
  row.setAttribute('role', 'listitem');
  const depth = Math.max(0, Math.min(20, (depthBySequence.get(entry.parentSequence) ?? 0) + 1));
  row.style.paddingInlineStart = `${12 + depth * 14}px`;
  const icon = document.createElement('span');
  icon.className = 'file-row-icon directory-kind-icon';
  icon.setAttribute('aria-hidden', 'true');
  const svgNamespace = 'http://www.w3.org/2000/svg';
  const iconSvg = document.createElementNS(svgNamespace, 'svg');
  iconSvg.setAttribute('viewBox', '0 0 24 24');
  iconSvg.setAttribute('fill', 'none');
  iconSvg.setAttribute('stroke', 'currentColor');
  iconSvg.setAttribute('stroke-width', '1.7');
  iconSvg.setAttribute('stroke-linecap', 'round');
  iconSvg.setAttribute('stroke-linejoin', 'round');
  if (entry.kind === 'directory') {
    const folderShape = document.createElementNS(svgNamespace, 'path');
    folderShape.setAttribute('d', 'M3 7.5A2.5 2.5 0 0 1 5.5 5H10l2 2h6.5A2.5 2.5 0 0 1 21 9.5v8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z');
    const folderTop = document.createElementNS(svgNamespace, 'path');
    folderTop.setAttribute('d', 'M3.5 10h17');
    iconSvg.append(folderShape, folderTop);
  } else {
    const fileShape = document.createElementNS(svgNamespace, 'path');
    fileShape.setAttribute('d', 'M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z');
    const fileFold = document.createElementNS(svgNamespace, 'path');
    fileFold.setAttribute('d', 'M14 2v6h6M8 13h8M8 17h8');
    iconSvg.append(fileShape, fileFold);
  }
  icon.append(iconSvg);
  const body = document.createElement('div');
  body.className = 'file-row-body';
  const name = document.createElement('strong');
  name.className = 'file-row-name';
  name.textContent = entry.displayName;
  name.title = entry.displayName;
  const meta = document.createElement('span');
  meta.className = 'file-row-meta';
  meta.textContent = entry.kind === 'directory' ? 'Папка' : formatNativeBytes(entry.sizeBytes);
  body.append(name, meta);
  const sequence = document.createElement('span');
  sequence.className = 'selection-sequence';
  sequence.textContent = entry.sequence;
  sequence.setAttribute('aria-label', `Порядок обнаружения ${entry.sequence}`);
  row.append(icon, body, sequence);
  return row;
}

async function revokeCurrentGrant(): Promise<void> {
  const grant = activeGrant;
  activeGrant = null;
  ($('directoryClose') as HTMLButtonElement).disabled = true;
  if (!grant || !isFileForgeDesktop()) return;
  try {
    await revokeNativeDirectoryGrant(grant.grantId);
  } catch (error) {
    toast(error instanceof Error ? error.message : 'Не удалось закрыть разрешение на папку.', 'warning');
  }
}

async function stopProgressSubscription(): Promise<void> {
  const unlisten = unlistenProgress;
  unlistenProgress = null;
  if (unlisten) {
    try { unlisten(); } catch { /* Window teardown may already have removed the event target. */ }
  }
}

function updateProgress(bytesValue: string, directories: string, files: string): void {
  if (!/^(0|[1-9][0-9]*)$/.test(bytesValue) || !/^(0|[1-9][0-9]*)$/.test(directories) || !/^(0|[1-9][0-9]*)$/.test(files)) {
    setStatus('Backend отправил некорректные счётчики прогресса; событие проигнорировано.');
    return;
  }
  const bytes = BigInt(bytesValue);
  const now = performance.now();
  if (lastProgress) {
    const elapsed = now - lastProgress.at;
    const delta = bytes - lastProgress.bytes;
    if (elapsed > 50 && delta >= 0n) {
      const sample = Number(delta) * 1000 / elapsed;
      if (Number.isFinite(sample) && sample >= 0) smoothedRate = smoothedRate === 0 ? sample : smoothedRate * 0.65 + sample * 0.35;
    }
  }
  lastProgress = { at: now, bytes };
  const rate = smoothedRate > 0 ? ` · скорость обнаружения ~${formatBytes(smoothedRate)}/с` : '';
  setStatus(`Сканирование: ${directories} папок · ${files} файлов · ${formatNativeBytes(bytesValue)}${rate}. ETA не показывается: общий объём заранее неизвестен.`);
}

async function pickDirectory(): Promise<void> {
  if (!isFileForgeDesktop() || activeOperationId || listing) return;
  generation += 1;
  const requestGeneration = generation;
  await stopProgressSubscription();
  await revokeCurrentGrant();
  $('directoryEntries').replaceChildren();
  ($('directoryLoadMore') as HTMLButtonElement).hidden = true;
  nextAfterSequence = '1';
  hasMore = false;
  loadedCount = 0;
  depthBySequence = new Map([['1', 0]]);
  lastProgress = null;
  smoothedRate = 0;

  let operationId: string;
  try {
    operationId = createOperationId();
  } catch (error) {
    setStatus('Не удалось создать защищённый идентификатор операции.');
    toast(error instanceof Error ? error.message : 'Secure random is unavailable.', 'error');
    return;
  }
  activeOperationId = operationId;
  ($('directoryPick') as HTMLButtonElement).disabled = true;
  const desktopFolderAction = document.querySelector<HTMLButtonElement>('#desktopOpenFolder');
  if (desktopFolderAction) desktopFolderAction.disabled = true;
  $('directoryCancel').hidden = false;
  setStatus('Ожидание системного диалога выбора папки…');

  try {
    try {
      unlistenProgress = await subscribeToNativeDirectoryProgress(operationId, (progress) => {
        if (requestGeneration !== generation || activeOperationId !== operationId) return;
        updateProgress(progress.bytesDiscovered, progress.directoriesScanned, progress.filesDiscovered);
      });
    } catch (error) {
      toast(error instanceof Error ? `События прогресса недоступны: ${error.message}` : 'События прогресса недоступны.', 'warning');
    }

    const result = await pickNativeDirectory(operationId);
    if (requestGeneration !== generation) {
      if (result?.grant) await revokeNativeDirectoryGrant(result.grant.grantId).catch(() => undefined);
      return;
    }
    if (!result) {
      setStatus('Выбор папки отменён. Разрешение не выдано.');
      return;
    }
    if (result.grant.kind !== 'inputDirectory' || !result.grant.grantId) {
      throw new Error('Backend вернул некорректное разрешение на директорию.');
    }
    activeGrant = result.grant;
    ($('directoryClose') as HTMLButtonElement).disabled = false;
    setStatus(`Сканирование завершено: ${result.directoriesScanned} папок · ${result.filesDiscovered} файлов · ${formatNativeBytes(result.totalBytes)}. Просмотр ниже выполняется постранично.`);
    await loadNextPage(requestGeneration);
  } catch (error) {
    if (requestGeneration === generation) {
      setStatus('Сканирование не завершено. Разрешение не сохранено.');
      toast(error instanceof Error ? error.message : 'Не удалось просканировать папку.', 'error');
      await revokeCurrentGrant();
    }
  } finally {
    if (requestGeneration === generation) {
      activeOperationId = null;
      ($('directoryPick') as HTMLButtonElement).disabled = false;
      const desktopFolderAction = document.querySelector<HTMLButtonElement>('#desktopOpenFolder');
      if (desktopFolderAction) desktopFolderAction.disabled = false;
      $('directoryCancel').hidden = true;
      await stopProgressSubscription();
    }
  }
}

async function loadNextPage(expectedGeneration = generation): Promise<void> {
  if (!activeGrant || listing || !hasMore && loadedCount > 0) return;
  const grant = activeGrant;
  listing = true;
  ($('directoryLoadMore') as HTMLButtonElement).disabled = true;
  try {
    const requestedCursor = nextAfterSequence;
    const page = await listNativeDirectory(grant.grantId, requestedCursor, PAGE_SIZE);
    if (expectedGeneration !== generation || activeGrant?.grantId !== grant.grantId) return;
    validateDirectoryPage(page.entries, requestedCursor, page.nextAfterSequence, page.hasMore, PAGE_SIZE);
    for (const entry of page.entries) {
      if (!depthBySequence.has(entry.parentSequence)) {
        throw new Error(`Directory entry ${entry.sequence} references a parent that was not present in the preceding manifest pages.`);
      }
      $('directoryEntries').append(renderEntry(entry));
      const rowDepth = (depthBySequence.get(entry.parentSequence) ?? 0) + 1;
      if (entry.kind === 'directory') depthBySequence.set(entry.sequence, rowDepth);
      loadedCount += 1;
    }
    nextAfterSequence = page.nextAfterSequence;
    hasMore = page.hasMore;
    ($('directoryLoadMore') as HTMLButtonElement).hidden = !hasMore;
    setStatus(`Папка просканирована. Загружено записей: ${loadedCount}${hasMore ? ' · есть следующие страницы' : ' · конец списка'}. Размеры и порядок взяты из read-only manifest.`);
  } catch (error) {
    if (expectedGeneration === generation) {
      toast(error instanceof Error ? error.message : 'Не удалось прочитать страницу каталога.', 'error');
      setStatus(`Загружено записей: ${loadedCount}. Не удалось получить следующую страницу.`);
    }
  } finally {
    listing = false;
    ($('directoryLoadMore') as HTMLButtonElement).disabled = false;
  }
}

async function cancelScan(): Promise<void> {
  const operationId = activeOperationId;
  if (!operationId) return;
  ($('directoryCancel') as HTMLButtonElement).disabled = true;
  setStatus('Отправлен запрос отмены. Если системный диалог открыт, его потребуется закрыть вручную.');
  try {
    await cancelNativeDirectoryScan(operationId);
  } catch (error) {
    toast(error instanceof Error ? error.message : 'Не удалось отправить запрос отмены.', 'error');
  } finally {
    ($('directoryCancel') as HTMLButtonElement).disabled = false;
  }
}

export function cleanupDirectoryInspector(): void {
  generation += 1;
  const operationId = activeOperationId;
  activeOperationId = null;
  if (operationId && isFileForgeDesktop()) void cancelNativeDirectoryScan(operationId).catch(() => undefined);
  void stopProgressSubscription();
  void revokeCurrentGrant();
}

export function initDirectoryInspector(): void {
  const pick = $('directoryPick') as HTMLButtonElement;
  const inspector = $('directoryInspector');
  const desktopFolderAction = document.querySelector<HTMLButtonElement>('#desktopOpenFolder');
  if (!isFileForgeDesktop()) {
    inspector.hidden = true;
    pick.disabled = true;
    ($('directoryCancel') as HTMLButtonElement).disabled = true;
    setStatus('Выбор папки доступен только в Windows Desktop.');
  } else {
    inspector.hidden = false;
    if (desktopFolderAction) {
      desktopFolderAction.hidden = false;
      desktopFolderAction.addEventListener('click', () => pick.click());
    }
    pick.addEventListener('click', () => void pickDirectory());
    $('directoryCancel').addEventListener('click', () => void cancelScan());
    $('directoryClose').addEventListener('click', async () => {
      generation += 1;
      await revokeCurrentGrant();
      $('directoryEntries').replaceChildren();
      ($('directoryLoadMore') as HTMLButtonElement).hidden = true;
      setStatus('Разрешение на папку отозвано.');
    });
    $('directoryLoadMore').addEventListener('click', () => void loadNextPage());
  }
}
