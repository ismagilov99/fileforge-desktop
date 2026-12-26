import {
  calculateNativeSha256,
  cancelNativeHash,
  createOperationId,
  isFileForgeDesktop,
  pickNativeFile,
  revokeNativeFileGrant,
  type GrantDescriptor,
} from '../platform/native';
import { $, toast } from './dom';

let selectedGrant: GrantDescriptor | null = null;
let activeOperationId: string | null = null;
let cancelRequested = false;

function formatNativeBytes(decimalBytes: string): string {
  if (!/^(0|[1-9][0-9]*)$/.test(decimalBytes)) throw new TypeError('Invalid native byte count.');
  const bytes = BigInt(decimalBytes);
  const units = ['Б', 'КБ', 'МБ', 'ГБ', 'ТБ', 'ПБ', 'ЭБ'];
  let unitIndex = 0;
  let divisor = 1n;
  while (unitIndex < units.length - 1 && bytes >= divisor * 1024n) {
    divisor *= 1024n;
    unitIndex += 1;
  }
  if (unitIndex === 0) return `${bytes.toString()} ${units[unitIndex]}`;
  const tenths = (bytes * 10n + divisor / 2n) / divisor;
  return `${(tenths / 10n).toString()}.${(tenths % 10n).toString()} ${units[unitIndex]}`;
}

function renderSelection(): void {
  $('hashFileName').textContent = selectedGrant?.displayName ?? 'Файл не выбран';
  $('hashFileSize').textContent = selectedGrant?.sizeBytes === null || !selectedGrant
    ? 'Выбери один файл через системный диалог.'
    : `${formatNativeBytes(selectedGrant.sizeBytes)} · временное защищённое разрешение`;
  ($('hashRun') as HTMLButtonElement).disabled = !selectedGrant || activeOperationId !== null || !isFileForgeDesktop();
  ($('hashPick') as HTMLButtonElement).disabled = activeOperationId !== null || !isFileForgeDesktop();
}

async function revokeSelectedGrant(): Promise<void> {
  const grant = selectedGrant;
  selectedGrant = null;
  renderSelection();
  if (!grant || !isFileForgeDesktop()) return;
  try {
    // A one-shot hash consumes the grant. A false result here is expected in
    // that case; revocation is still attempted to cover pre-consumption errors.
    await revokeNativeFileGrant(grant.grantId);
  } catch {
    // Revocation is best-effort on teardown; no filesystem path is retained.
  }
}

async function chooseFile(): Promise<void> {
  if (activeOperationId) return;
  await revokeSelectedGrant();
  try {
    const grant = await pickNativeFile();
    if (!grant) {
      toast('Выбор файла отменён.', 'info');
      return;
    }
    if (grant.kind !== 'inputFile' || typeof grant.grantId !== 'string' || !grant.grantId) {
      throw new Error('Системный диалог вернул некорректное разрешение на файл.');
    }
    selectedGrant = grant;
    ($('hashDigest') as HTMLInputElement).value = '';
    $('hashBytesProcessed').textContent = '';
    renderSelection();
  } catch (error) {
    toast(error instanceof Error ? error.message : 'Не удалось выбрать файл.', 'error');
  }
}

async function runHash(): Promise<void> {
  const grant = selectedGrant;
  if (!grant || activeOperationId || !isFileForgeDesktop()) return;

  const operationId = createOperationId();
  activeOperationId = operationId;
  cancelRequested = false;
  $('hashProgress').hidden = false;
  $('hashProgressLabel').textContent = 'Чтение файла блоками по 1 MiB…';
  $('hashProgressValue').textContent = '…';
  $('hashCancel').hidden = false;
  ($('hashRun') as HTMLButtonElement).disabled = true;
  ($('hashPick') as HTMLButtonElement).disabled = true;
  ($('hashDigest') as HTMLInputElement).value = '';
  $('hashBytesProcessed').textContent = '';

  try {
    const result = await calculateNativeSha256(grant.grantId, operationId);
    if (activeOperationId !== operationId || cancelRequested) return;
    if (!/^[0-9a-f]{64}$/.test(result.sha256)) {
      throw new Error('Native backend returned a digest with an invalid format.');
    }
    ($('hashDigest') as HTMLInputElement).value = result.sha256;
    $('hashBytesProcessed').textContent = `Обработано: ${formatNativeBytes(result.bytesProcessed)}. SHA-256 рассчитан по защищённому файловому дескриптору.`;
    $('hashProgressLabel').textContent = 'Проверка завершена.';
    $('hashProgressValue').textContent = 'OK';
    toast('SHA-256 рассчитан.', 'success');
  } catch (error) {
    const message = error instanceof Error ? error.message : 'Не удалось вычислить SHA-256.';
    if (cancelRequested || /cancelled/i.test(message)) toast('Вычисление SHA-256 отменено.', 'warning');
    else toast(message, 'error');
  } finally {
    if (activeOperationId === operationId) activeOperationId = null;
    $('hashCancel').hidden = true;
    ($('hashCancel') as HTMLButtonElement).disabled = false;
    if (!(($('hashDigest') as HTMLInputElement).value)) $('hashProgress').hidden = true;
    // hash_granted_file consumes a one-shot grant on entry. Revoke also covers
    // errors that happened before it was consumed.
    await revokeSelectedGrant();
    renderSelection();
  }
}

async function cancelHash(): Promise<void> {
  const operationId = activeOperationId;
  if (!operationId) return;
  cancelRequested = true;
  ($('hashCancel') as HTMLButtonElement).disabled = true;
  try {
    await cancelNativeHash(operationId);
  } catch (error) {
    toast(error instanceof Error ? error.message : 'Не удалось отправить запрос отмены.', 'error');
  }
}

export function cleanupHashTool(): void {
  const grant = selectedGrant;
  const operationId = activeOperationId;
  selectedGrant = null;
  activeOperationId = null;
  cancelRequested = true;
  if (isFileForgeDesktop() && operationId) {
    void cancelNativeHash(operationId).catch(() => undefined);
  }
  if (grant && isFileForgeDesktop()) {
    void revokeNativeFileGrant(grant.grantId).catch(() => undefined);
  }
}

export function initHashTool(): void {
  const notice = $('hashDesktopNotice');
  if (!isFileForgeDesktop()) {
    notice.textContent = 'Нативная проверка SHA-256 отключена в браузере. Открой приложение FileForge Desktop для использования защищённого файлового дескриптора.';
    ($('hashPick') as HTMLButtonElement).disabled = true;
    ($('hashRun') as HTMLButtonElement).disabled = true;
  } else {
    notice.textContent = 'Windows Desktop: файл открывается через системный диалог, хешируется потоком 1 MiB, а размер и метаданные проверяются до и после чтения. Скорость/ETA пока не передаются.';
    $('hashPick').addEventListener('click', () => void chooseFile());
    $('hashRun').addEventListener('click', () => void runHash());
    $('hashCancel').addEventListener('click', () => void cancelHash());
  }
  renderSelection();
}
