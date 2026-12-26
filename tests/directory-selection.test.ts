import { describe, expect, it } from 'vitest';
import { planDirectoryArchiveSelection } from '../src/core/directory-selection';

function directoryFile(name: string, relativePath: string): File {
  const file = new File(['sample'], name, { type: 'text/plain' });
  Object.defineProperty(file, 'webkitRelativePath', { configurable: true, value: relativePath });
  return file;
}

describe('directory archive selection', () => {
  it('builds nested folders and events in first-encounter order', () => {
    const plan = planDirectoryArchiveSelection([
      directoryFile('readme.md', 'Project/docs/readme.md'),
      directoryFile('types.ts', 'Project/docs/api/types.ts'),
      directoryFile('logo.png', 'Project/images/logo.png'),
    ]);
    expect(plan.folders).toEqual(['Project', 'Project/docs', 'Project/docs/api', 'Project/images']);
    expect(plan.events).toEqual([
      { kind: 'folder', folderPath: 'Project' },
      { kind: 'folder', folderPath: 'Project/docs' },
      { kind: 'file', fileIndex: 0 },
      { kind: 'folder', folderPath: 'Project/docs/api' },
      { kind: 'file', fileIndex: 1 },
      { kind: 'folder', folderPath: 'Project/images' },
      { kind: 'file', fileIndex: 2 },
    ]);
  });

  it('does not re-add already present parent folders', () => {
    const plan = planDirectoryArchiveSelection(
      [directoryFile('new.txt', 'Project/docs/new.txt')],
      ['Project', 'Project/docs'],
    );
    expect(plan.folders).toEqual([]);
    expect(plan.events).toEqual([{ kind: 'file', fileIndex: 0 }]);
  });

  it.each([
    ['Project/../escape.txt', 'escape.txt'],
    ['/Project/escape.txt', 'escape.txt'],
    ['C:/Project/escape.txt', 'escape.txt'],
    ['Project\\docs\\escape.txt', 'escape.txt'],
    ['Project//escape.txt', 'escape.txt'],
    ['Project/./escape.txt', 'escape.txt'],
  ])('rejects unsafe relative path %s', (path, name) => {
    expect(() => planDirectoryArchiveSelection([directoryFile(name, path)])).toThrow();
  });

  it('rejects distinct source folders that collapse to the same sanitized archive path', () => {
    expect(() => planDirectoryArchiveSelection([
      directoryFile('one.txt', 'Project/docs?/one.txt'),
      directoryFile('two.txt', 'Project/docs*/two.txt'),
    ])).toThrow(/конфликтуют после безопасной нормализации/i);
  });

  it('rejects a path whose final segment differs from the File name', () => {
    expect(() => planDirectoryArchiveSelection([directoryFile('different.txt', 'Project/actual.txt')]))
      .toThrow(/не совпадает/i);
  });

  it('rejects excessive nesting and more than the maximum file count', () => {
    const deepPath = `Project/${Array(32).fill('sub').join('/')}/deep.txt`;
    expect(() => planDirectoryArchiveSelection([directoryFile('deep.txt', deepPath)])).toThrow(/структур/i);
    const tooMany = Array.from({ length: 151 }, (_, index) => directoryFile(`file-${index}.txt`, `Project/file-${index}.txt`));
    expect(() => planDirectoryArchiveSelection(tooMany)).toThrow(/not more|не более/i);
  });

  it('allows the exact maximum combined event count of 150 files and 150 folder nodes', () => {
    const files = Array.from({ length: 150 }, (_, index) => directoryFile(`file-${index}.txt`, `Folder-${index}/file-${index}.txt`));
    const plan = planDirectoryArchiveSelection(files);
    expect(plan.files).toHaveLength(150);
    expect(plan.folders).toHaveLength(150);
    expect(plan.events).toHaveLength(300);
  });

  it('counts new folders against the shared folder limit', () => {
    const existing = ['Project', 'Project/sub', ...Array.from({ length: 149 }, (_, index) => `Existing-${index}`)];
    expect(() => planDirectoryArchiveSelection([directoryFile('x.txt', 'Project/sub/x.txt')], existing)).not.toThrow();
    expect(() => planDirectoryArchiveSelection([directoryFile('x.txt', 'New/x.txt')], existing)).toThrow(/folders|папок/i);
  });
});
