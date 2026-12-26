import { LIMITS } from './config';
import { sanitizePathSegment } from './file-names';

export interface DirectoryArchiveFile {
  file: File;
  name: string;
  folder: string;
}

export type DirectoryArchiveEvent =
  | { kind: 'folder'; folderPath: string }
  | { kind: 'file'; fileIndex: number };

export interface DirectoryArchivePlan {
  files: DirectoryArchiveFile[];
  /** New safe folder paths, in first-encounter order. */
  folders: string[];
  /** The exact order in which the user-added directory tree is reserved. */
  events: DirectoryArchiveEvent[];
}

const MAX_RELATIVE_PATH_SEGMENTS = 32;
const MAX_RELATIVE_PATH_BYTES = 1024;
const encoder = new TextEncoder();

/**
 * Convert a browser directory-input FileList into a safe, deterministic archive
 * event plan. `webkitRelativePath` is untrusted metadata: absolute paths,
 * traversal, empty segments, backslashes, inconsistent basenames and excessive
 * depth are rejected before any sequence values are reserved.
 *
 * Browser directory inputs expose files, not empty directories. Empty folders
 * must still be added explicitly through the existing folder control.
 */
export function planDirectoryArchiveSelection(
  selectedFiles: readonly File[],
  existingFolderPaths: readonly string[] = [],
): DirectoryArchivePlan {
  if (!selectedFiles.length) {
    throw new Error('В выбранной папке не найдено файлов. Пустые папки добавляй отдельно.');
  }
  if (selectedFiles.length > LIMITS.archive.maxFiles) {
    throw new Error(`В одной папке можно добавить не более ${LIMITS.archive.maxFiles} файлов за раз.`);
  }

  const existing = new Set(existingFolderPaths.map((path) => path.toLocaleLowerCase('en-US')));
  if (existing.size > LIMITS.archive.maxFolders) {
    throw new Error(`В ZIP уже превышен лимит ${LIMITS.archive.maxFolders} папок.`);
  }
  const added = new Set<string>();
  // Distinct source paths must not silently collapse into one archive folder
  // after sanitization (for example, `docs?` and `docs*` both become `docs_`).
  // Case-only variants intentionally share one key for cross-platform ZIP
  // compatibility; other sanitized collisions are rejected.
  const safeFolderOrigins = new Map<string, string>();
  const folders: string[] = [];
  const files: DirectoryArchiveFile[] = [];
  const events: DirectoryArchiveEvent[] = [];

  for (const [fileIndex, file] of selectedFiles.entries()) {
    const relativePath = file.webkitRelativePath;
    if (typeof relativePath !== 'string' || !relativePath || relativePath.length > MAX_RELATIVE_PATH_BYTES) {
      throw new Error(`Не удалось безопасно прочитать относительный путь файла «${file.name}».`);
    }
    if (relativePath.startsWith('/') || relativePath.startsWith('\\') || /^[a-z]:/i.test(relativePath) || relativePath.includes('\\')) {
      throw new Error(`Абсолютный или некорректный путь в выбранной папке отклонён: «${file.name}».`);
    }

    const rawSegments = relativePath.split('/');
    if (rawSegments.length < 2 || rawSegments.length > MAX_RELATIVE_PATH_SEGMENTS
      || rawSegments.some((segment) => !segment || segment === '.' || segment === '..')) {
      throw new Error(`Путь файла «${file.name}» содержит недопустимую структуру каталогов.`);
    }
    const rawName = rawSegments.at(-1)!;
    if (rawName !== file.name) {
      throw new Error(`Имя файла не совпадает с относительным путём: «${file.name}».`);
    }

    const rawDirectories = rawSegments.slice(0, -1);
    const safeDirectories: string[] = [];
    for (let depth = 1; depth <= rawDirectories.length; depth += 1) {
      const rawPath = rawDirectories.slice(0, depth).join('/');
      const sourceKey = rawPath.normalize('NFC').toLocaleLowerCase('en-US');
      const safePath = rawDirectories.slice(0, depth)
        .map((segment) => sanitizePathSegment(segment, 'folder').filename)
        .join('/');
      const safeKey = safePath.toLocaleLowerCase('en-US');
      const previousSource = safeFolderOrigins.get(safeKey);
      if (previousSource !== undefined && previousSource !== sourceKey) {
        throw new Error(`Имена разных исходных папок конфликтуют после безопасной нормализации: «${safePath}».`);
      }
      safeFolderOrigins.set(safeKey, sourceKey);
    }
    for (const segment of rawDirectories) safeDirectories.push(sanitizePathSegment(segment, 'folder').filename);
    const safePath = [...safeDirectories, sanitizePathSegment(rawName, 'file').filename].join('/');
    if (encoder.encode(safePath).byteLength > MAX_RELATIVE_PATH_BYTES) {
      throw new Error(`Относительный путь файла «${file.name}» слишком длинный.`);
    }

    for (let depth = 1; depth <= safeDirectories.length; depth += 1) {
      const folderPath = safeDirectories.slice(0, depth).join('/');
      const key = folderPath.toLocaleLowerCase('en-US');
      if (existing.has(key) || added.has(key)) continue;
      if (existing.size + folders.length >= LIMITS.archive.maxFolders) {
        throw new Error(`В ZIP можно создать не более ${LIMITS.archive.maxFolders} папок.`);
      }
      added.add(key);
      folders.push(folderPath);
      events.push({ kind: 'folder', folderPath });
    }

    const folder = safeDirectories.join('/');
    files.push({ file, name: sanitizePathSegment(file.name, 'file').filename, folder });
    events.push({ kind: 'file', fileIndex });
  }

  if (events.length > LIMITS.archive.maxFiles + LIMITS.archive.maxFolders) {
    throw new Error('В выбранном дереве слишком много файловых и папочных элементов.');
  }
  return { files, folders, events };
}
