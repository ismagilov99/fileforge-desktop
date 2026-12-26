import { describe, expect, it } from 'vitest';
import { validateDirectoryPage } from '../src/core/directory-page';
import type { DirectoryEntry } from '../src/platform/native';

const entries: DirectoryEntry[] = [
  { sequence: '2', parentSequence: '1', displayName: 'Docs', kind: 'directory', sizeBytes: '0' },
  { sequence: '3', parentSequence: '2', displayName: 'notes.txt', kind: 'file', sizeBytes: '12' },
];

describe('native directory IPC page validation', () => {
  it('accepts a strictly ordered page with parent-before-child references', () => {
    expect(() => validateDirectoryPage(entries, '1', '3', false)).not.toThrow();
  });

  it('rejects duplicate or decreasing sequence values', () => {
    const invalid = [entries[0]!, { ...entries[1]!, sequence: '2' }];
    expect(() => validateDirectoryPage(invalid, '1', '2', false)).toThrow(/strictly increasing/i);
  });

  it('rejects a child whose parent sequence is not earlier', () => {
    const invalid = [{ ...entries[0]!, parentSequence: '3' }];
    expect(() => validateDirectoryPage(invalid, '1', '2', false)).toThrow(/parent must precede/i);
  });

  it('rejects path separators in a display component', () => {
    for (const displayName of ['../escape', 'parent\\child']) {
      const invalid = [{ ...entries[0]!, displayName }];
      expect(() => validateDirectoryPage(invalid, '1', '2', false)).toThrow(/invalid display component/i);
    }
  });

  it('rejects an oversized page and a stale cursor', () => {
    expect(() => validateDirectoryPage(entries, '1', '3', false, 1)).toThrow(/item limit/i);
    expect(() => validateDirectoryPage(entries, '1', '2', false)).toThrow(/cursor does not match/i);
  });

  it('rejects empty non-advancing pages that claim more data', () => {
    expect(() => validateDirectoryPage([], '1', '1', true)).toThrow(/without advancing/i);
  });
});
