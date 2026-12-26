import type { ImageOutput, MergeFormat, TextFormat } from '../core/config';
import { requestWorker, type WorkerProgress } from '../core/worker-client';
import { DEFAULT_ARCHIVE_COMPRESSION, type ArchiveCompressionOptions, type ArchiveFolder, type ArchiveItem, type ArchiveProgress } from './archive';
import type { GeneratedFile, MergeInput } from './text';
import type { MergePreparationResult } from './merge';
import { DEFAULT_TEXT_DECODE_OPTIONS, type TextDecodeOptions } from '../core/text-decoding';
import type { ZipLegacyNameEncoding, ZipIntegrityResult } from '../core/zip-security';

export function exportTextInWorker(
  text: string,
  format: TextFormat,
  signal: AbortSignal,
  onProgress?: (progress: WorkerProgress) => void,
): Promise<GeneratedFile> {
  return requestWorker(
    () => new Worker(new URL('../workers/export.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-export-worker' }),
    { type: 'text', text, format },
    signal,
    onProgress,
  );
}


export function prepareMergeInWorker(
  files: File[],
  signal: AbortSignal,
  decodeOptions: TextDecodeOptions = DEFAULT_TEXT_DECODE_OPTIONS,
  zipLegacyNameEncoding: ZipLegacyNameEncoding = 'cp437',
  selectionSequenceBases?: readonly string[],
): Promise<MergePreparationResult> {
  return requestWorker(
    () => new Worker(new URL('../workers/merge-import.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-merge-import-worker' }),
    { type: 'prepare', files, decodeOptions, zipLegacyNameEncoding, selectionSequenceBases },
    signal,
  );
}

export function mergeFilesInWorker(
  files: MergeInput[],
  format: MergeFormat,
  includeNames: boolean,
  signal: AbortSignal,
  onProgress?: (progress: WorkerProgress) => void,
): Promise<GeneratedFile> {
  return requestWorker(
    () => new Worker(new URL('../workers/export.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-merge-worker' }),
    { type: 'merge', files, format, includeNames },
    signal,
    onProgress,
  );
}

export function createArchiveInWorker(
  files: ArchiveItem[],
  folders: ArchiveFolder[],
  signal: AbortSignal,
  onProgress?: (progress: ArchiveProgress) => void,
  compressionOptions: ArchiveCompressionOptions = DEFAULT_ARCHIVE_COMPRESSION,
): Promise<Blob> {
  return requestWorker(
    () => new Worker(new URL('../workers/archive.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-archive-worker' }),
    { type: 'create', files, folders, compressionOptions },
    signal,
    (progress) => onProgress?.({ percent: progress.percent, current: 0, total: files.length }),
  );
}

export type { ImageOutput };


export function verifyZipFileInWorker(
  file: File,
  legacyNameEncoding: ZipLegacyNameEncoding,
  signal: AbortSignal,
  onProgress?: (progress: WorkerProgress) => void,
): Promise<ZipIntegrityResult> {
  return requestWorker(
    () => new Worker(new URL('../workers/zip-verify.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-zip-verify-worker' }),
    { type: 'verify', file, legacyNameEncoding },
    signal,
    onProgress,
  );
}
