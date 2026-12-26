import type { SelectedImage } from '../engines/images';
import type { ArchiveFolder, ArchiveItem } from '../engines/archive';
import { SelectionSequencer } from '../core/selection-order';
import type { MergeInput } from '../engines/text';
import { loadHistory, type HistoryEntry } from '../core/history';

export type OperationKind = 'images' | 'archive' | 'text' | 'merge';

export interface AppState {
  images: Array<SelectedImage & { seq: string }>;
  archive: ArchiveItem[];
  archiveFolders: ArchiveFolder[];
  selectionSequence: SelectionSequencer;
  merge: Array<MergeInput & { id: string; seq: string }>;
  mergeSkipped: Array<{ name: string; reason: string }>;
  mergeSkippedCount: number;
  history: HistoryEntry[];
  activeAbort: AbortController | null;
  activeOperation: OperationKind | null;
  imagePreparing: boolean;
  imagePrepareAbort: AbortController | null;
  mergePreparing: boolean;
  mergePrepareAbort: AbortController | null;
  archivePreparing: boolean;
  theme: 'orbital' | 'warm-sand' | 'obsidian';
}

export const state: AppState = {
  images: [],
  archive: [],
  archiveFolders: [],
  selectionSequence: new SelectionSequencer(),
  merge: [],
  mergeSkipped: [],
  mergeSkippedCount: 0,
  history: loadHistory(),
  activeAbort: null,
  activeOperation: null,
  imagePreparing: false,
  imagePrepareAbort: null,
  mergePreparing: false,
  mergePrepareAbort: null,
  archivePreparing: false,
  theme: 'orbital',
};
