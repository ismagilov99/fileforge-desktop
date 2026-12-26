import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface GrantDescriptor {
  grantId: string;
  displayName: string;
  kind: 'inputFile' | 'inputDirectory' | 'outputDirectory';
  sizeBytes: string | null;
  expiresAtEpochMs: string;
}

export interface HashResult {
  bytesProcessed: string;
  sha256: string;
}

export interface DirectoryEntry {
  sequence: string;
  parentSequence: string;
  displayName: string;
  kind: 'directory' | 'file';
  sizeBytes: string;
}

export interface DirectoryPage {
  entries: DirectoryEntry[];
  nextAfterSequence: string;
  hasMore: boolean;
}

export interface DirectoryPickResponse {
  grant: GrantDescriptor;
  directoriesScanned: string;
  filesDiscovered: string;
  totalBytes: string;
}

export interface DirectoryScanProgress {
  operationId: string;
  directoriesScanned: string;
  filesDiscovered: string;
  bytesDiscovered: string;
}

/** Convert IPC decimal counters to BigInt without precision loss. */
export function parseNativeU64(value: string): bigint {
  if (!/^(0|[1-9][0-9]*)$/.test(value)) {
    throw new TypeError('Native counter must be an unsigned decimal string.');
  }
  return BigInt(value);
}

export function isFileForgeDesktop(): boolean {
  return isTauri();
}

function requireDesktop(): void {
  if (!isTauri()) {
    throw new Error('Эта операция доступна только в desktop-версии FileForge.');
  }
}

/** Backend accepts exactly 32 lowercase hexadecimal characters. */
export function createOperationId(): string {
  requireSecureRandomSupport();
  return crypto.randomUUID().replaceAll('-', '').toLowerCase();
}

function requireSecureRandomSupport(): void {
  if (!globalThis.crypto || typeof globalThis.crypto.randomUUID !== 'function') {
    throw new Error('Secure operation IDs are unavailable in this runtime.');
  }
}

export async function pickNativeFile(): Promise<GrantDescriptor | null> {
  requireDesktop();
  return invoke<GrantDescriptor | null>('pick_input_file');
}

export async function calculateNativeSha256(
  grantId: string,
  operationId = createOperationId(),
): Promise<HashResult> {
  requireDesktop();
  assertOperationId(operationId);
  return invoke<HashResult>('hash_granted_file', { grantId, operationId });
}

export async function cancelNativeHash(operationId: string): Promise<boolean> {
  requireDesktop();
  assertOperationId(operationId);
  return invoke<boolean>('cancel_native_hash', { operationId });
}

export async function revokeNativeFileGrant(grantId: string): Promise<boolean> {
  requireDesktop();
  return invoke<boolean>('revoke_file_grant', { grantId });
}

export async function pickNativeDirectory(
  operationId = createOperationId(),
): Promise<DirectoryPickResponse | null> {
  requireDesktop();
  assertOperationId(operationId);
  return invoke<DirectoryPickResponse | null>('pick_input_directory', { operationId });
}

export async function listNativeDirectory(
  grantId: string,
  afterSequence = '1',
  pageSize = 100,
): Promise<DirectoryPage> {
  requireDesktop();
  assertDirectoryCursor(afterSequence);
  return invoke<DirectoryPage>('list_input_directory', {
    grantId,
    afterSequence,
    pageSize,
  });
}

export async function cancelNativeDirectoryScan(operationId: string): Promise<boolean> {
  requireDesktop();
  assertOperationId(operationId);
  return invoke<boolean>('cancel_directory_scan', { operationId });
}

export async function revokeNativeDirectoryGrant(grantId: string): Promise<boolean> {
  requireDesktop();
  return invoke<boolean>('revoke_input_directory', { grantId });
}

/** Select a Windows destination folder and receive an opaque, one-shot grant. */
export async function pickNativeOutputDirectory(): Promise<GrantDescriptor | null> {
  requireDesktop();
  return invoke<GrantDescriptor | null>('pick_output_directory');
}

/** Revoke an unused destination grant when the user changes/cancels the target. */
export async function revokeNativeOutputDirectory(grantId: string): Promise<boolean> {
  requireDesktop();
  return invoke<boolean>('revoke_output_directory', { grantId });
}

export async function subscribeToNativeDirectoryProgress(
  operationId: string,
  listener: (progress: DirectoryScanProgress) => void,
): Promise<UnlistenFn> {
  requireDesktop();
  assertOperationId(operationId);
  return listen<DirectoryScanProgress>('fileforge://directory-scan-progress', (event) => {
    if (event.payload.operationId === operationId) listener(event.payload);
  });
}

function assertDirectoryCursor(value: string): void {
  if (!/^[1-9][0-9]{0,18}$/.test(value) || (value.length === 19 && value > '9223372036854775807')) {
    throw new TypeError('afterSequence must be a positive SQLite i64 decimal cursor.');
  }
}

function assertOperationId(value: string): void {
  if (!/^[0-9a-f]{32}$/.test(value)) {
    throw new TypeError('operationId must contain exactly 32 lowercase hexadecimal characters.');
  }
}
