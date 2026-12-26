import { beforeEach, describe, expect, it } from 'vitest';
import JSZip from 'jszip';
import { autoSortFolder, createArchive, type ArchiveItem } from '../src/engines/archive';
import { LIMITS } from '../src/core/config';
import type { ArchiveFolder } from '../src/engines/archive';
import { inspectZipCentralDirectory } from '../src/core/zip-security';

let nextSequence = 1n;
function sequence(): string {
  const result = nextSequence.toString();
  nextSequence += 1n;
  return result;
}
function asItem(name: string, contents: string, folder = '', seq = sequence()): ArchiveItem {
  const file = new File([contents], name, { type: 'text/plain' });
  return { id: `${folder}/${name}`, seq, file, name, folder };
}
function asFolder(name: string, seq = sequence()): ArchiveFolder {
  return { id: `folder/${name}`, seq, name };
}

describe('ZIP creation', () => {
  beforeEach(() => { nextSequence = 1n; });

  it('sorts files using only their basename when parent folders contain dots', () => {
    expect(autoSortFolder('folder.with.dots/image.png')).toBe('Images');
    expect(autoSortFolder('folder.with.dots/Dockerfile')).toBe('Code');
    expect(autoSortFolder('folder.with.dots/Makefile')).toBe('Code');
  });

  it('creates a valid ZIP containing only user-created empty folders', async () => {
    const blob = await createArchive([], [asFolder('Empty'), asFolder('Nested')], new AbortController().signal, () => undefined);
    expect(blob.type).toBe('application/zip');
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(Object.keys(zip.files)).toEqual(['Empty/', 'Nested/']);
    expect(zip.files['Empty/']?.dir).toBe(true);
    expect(zip.files['Nested/']?.dir).toBe(true);
  });

  it('creates a readable archive with file data and an explicit empty folder', async () => {
    const blob = await createArchive([asItem('note.txt', 'hello', 'Docs')], [asFolder('Docs'), asFolder('Empty')], new AbortController().signal, () => undefined);
    expect(blob.type).toBe('application/zip');
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs/note.txt')?.async('string')).toBe('hello');
    expect(zip.files['Empty/']?.dir).toBe(true);
  });

  it('preserves nested directory-tree structure and stable folder/file event order', async () => {
    const blob = await createArchive(
      [{ ...asItem('types.ts', 'type Example = true;', 'Project/docs/api', '4') }],
      [asFolder('Project', '1'), asFolder('Project/docs', '2'), asFolder('Project/docs/api', '3')],
      new AbortController().signal,
      () => undefined,
    );
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(Object.keys(zip.files)).toEqual(['Project/', 'Project/docs/', 'Project/docs/api/', 'Project/docs/api/types.ts']);
    expect(await zip.file('Project/docs/api/types.ts')?.async('string')).toBe('type Example = true;');
  });

  it('accepts a safe nested folder path longer than one legacy path segment limit', async () => {
    const longSegment = 'x'.repeat(100);
    const path = `${longSegment}/${longSegment}/${longSegment}`;
    const blob = await createArchive([], [asFolder(path)], new AbortController().signal, () => undefined);
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(zip.files[`${path}/`]?.dir).toBe(true);
  });

  it('rejects traversal in nested explicit folder paths', async () => {
    await expect(createArchive([], [asFolder('Project/../escape')], new AbortController().signal, () => undefined))
      .rejects.toThrow(/invalid folder|недопустим/i);
  });

  it('creates distinct names for duplicate files in one folder', async () => {
    const blob = await createArchive([
      asItem('report.txt', 'one', 'Docs'),
      asItem('report.txt', 'two', 'Docs'),
    ], [asFolder('Docs')], new AbortController().signal, () => undefined);
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs/report.txt')?.async('string')).toBe('one');
    expect(await zip.file('Docs/report (1).txt')?.async('string')).toBe('two');
  });


  it('renames a root file that collides with an explicit directory', async () => {
    const blob = await createArchive(
      [asItem('Docs', 'root file'), { ...asItem('report.txt', 'nested file'), folder: 'Docs' }],
      [asFolder('Docs')],
      new AbortController().signal,
      () => undefined,
    );
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs (1)')?.async('string')).toBe('root file');
    expect(await zip.file('Docs/report.txt')?.async('string')).toBe('nested file');
  });

  it('creates unique paths for repeated files in different folders without collapsing directories', async () => {
    const blob = await createArchive(
      [
        { ...asItem('report.txt', 'one'), folder: 'Docs' },
        { ...asItem('report.txt', 'two'), folder: 'Images' },
      ],
      [asFolder('Docs'), asFolder('Images')],
      new AbortController().signal,
      () => undefined,
    );
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs/report.txt')?.async('string')).toBe('one');
    expect(await zip.file('Images/report.txt')?.async('string')).toBe('two');
  });

  it('emits folders and files in stable user sequence, not input-array order', async () => {
    const laterFile = asItem('later.txt', 'later', '', '40');
    const firstFolder = asFolder('First', '20');
    const firstFile = asItem('first.txt', 'first', '', '10');
    const lastFolder = asFolder('Last', '30');
    const blob = await createArchive(
      [laterFile, firstFile],
      [lastFolder, firstFolder],
      new AbortController().signal,
      () => undefined,
    );
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    const emitted = Object.keys(zip.files);
    expect(emitted).toEqual(['first.txt', 'First/', 'Last/', 'later.txt']);
  });

  it('rejects duplicate event sequence numbers before generating output', async () => {
    const first = asItem('first.txt', 'first', '', '7');
    const second = asItem('second.txt', 'second', '', '7');
    await expect(createArchive([first, second], [], new AbortController().signal, () => undefined))
      .rejects.toThrow(/duplicate selection sequence/i);
  });

  it('supports explicit STORE and DEFLATE methods with levels 1 through 9', async () => {
    const input = [asItem('payload.txt', 'compressible payload '.repeat(20))];
    const stored = await createArchive(input, [], new AbortController().signal, () => undefined, { method: 'STORE', level: 6 });
    const storedEntries = inspectZipCentralDirectory(await stored.arrayBuffer());
    expect(storedEntries[0]?.compressionMethod).toBe(0);

    for (const level of [1, 6, 9]) {
      const compressed = await createArchive(input, [], new AbortController().signal, () => undefined, { method: 'DEFLATE', level });
      const entries = inspectZipCentralDirectory(await compressed.arrayBuffer());
      expect(entries[0]?.compressionMethod).toBe(8);
    }
  });

  it('rejects invalid compression levels instead of silently clamping them', async () => {
    await expect(createArchive([asItem('x.txt', 'x')], [], new AbortController().signal, () => undefined, { method: 'DEFLATE', level: 10 }))
      .rejects.toThrow(/compression configuration/i);
  });

  it('uses deterministic ZIP timestamps', async () => {
    const blob = await createArchive([asItem('note.txt', 'hello')], [], new AbortController().signal, () => undefined);
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(zip.file('note.txt')?.date.getFullYear()).toBe(1980);
  });

  it('stops when the user cancels after file staging and before compression', async () => {
    const controller = new AbortController();
    await expect(createArchive(
      [asItem('a.txt', 'one'), asItem('b.txt', 'two')],
      [],
      controller.signal,
      () => controller.abort(),
    )).rejects.toMatchObject({ name: 'AbortError' });
  });

  it('rejects an already-aborted operation before work starts', async () => {
    const controller = new AbortController();
    controller.abort();
    await expect(createArchive([asItem('a.txt', 'x')], [], controller.signal, () => undefined)).rejects.toMatchObject({ name: 'AbortError' });
  });

  it('rejects more than the allowed number of empty folders', async () => {
    const folders = Array.from({ length: LIMITS.archive.maxFolders + 1 }, (_, index) => asFolder(`folder-${index}`));
    await expect(createArchive([asItem('a.txt', 'x')], folders, new AbortController().signal, () => undefined)).rejects.toThrow(new RegExp(`${LIMITS.archive.maxFolders} папок`, 'i'));
  });

  it('counts file-assigned folders together with explicitly created folders', async () => {
    const folders = Array.from({ length: LIMITS.archive.maxFolders }, (_, index) => asFolder(`folder-${index}`));
    const item = { ...asItem('a.txt', 'x'), folder: 'auto-category' };
    await expect(createArchive([item], folders, new AbortController().signal, () => undefined))
      .rejects.toThrow(new RegExp(`${LIMITS.archive.maxFolders} уникальных папок`, 'i'));
  });

  it('rejects an empty archive request', async () => {
    await expect(createArchive([], [], new AbortController().signal, () => undefined)).rejects.toThrow(/добавь хотя бы один файл или пустую папку/i);
  });
});
