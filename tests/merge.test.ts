import { describe, expect, it } from 'vitest';
import JSZip from 'jszip';
import { prepareMergeBatch, prepareMergeFiles } from '../src/engines/merge';
import { decodeTextBytes } from '../src/core/text-decoding';
import { LIMITS } from '../src/core/config';

async function makeZip(entries: Array<{ name: string; data: string | Uint8Array }>): Promise<File> {
  const zip = new JSZip();
  for (const entry of entries) zip.file(entry.name, entry.data);
  const bytes = await zip.generateAsync({ type: 'arraybuffer', streamFiles: true, compression: 'DEFLATE' });
  return new File([bytes], 'input.zip', { type: 'application/zip' });
}

describe('ZIP text merge integration', () => {
  it('extracts supported UTF-8 text entries in archive order', async () => {
    const file = await makeZip([
      { name: 'first.txt', data: 'Первая строка' },
      { name: 'folder/second.md', data: '# Вторая строка' },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files.map((entry) => entry.name)).toEqual(['first.txt', 'folder/second.md']);
    expect(result.files.map((entry) => entry.content)).toEqual(['Первая строка', '# Вторая строка']);
  });

  it('keeps ZIP entries grouped under the sequence of the original add event', async () => {
    const archive = await makeZip([
      { name: 'first.txt', data: 'one' },
      { name: 'second.txt', data: 'two' },
    ]);
    const direct = new File(['three'], 'third.txt', { type: 'text/plain' });
    const result = await prepareMergeBatch(
      [archive, direct],
      new AbortController().signal,
      undefined,
      'cp437',
      ['100', '101'],
    );
    expect(result.files.map((item) => [item.name, item.seq, item.seqPart])).toEqual([
      ['first.txt', '100', 1],
      ['second.txt', '100', 2],
      ['third.txt', '101', 0],
    ]);
  });

  it('rejects a merge preparation when sequence bases do not match selected inputs', async () => {
    const direct = new File(['three'], 'third.txt', { type: 'text/plain' });
    await expect(prepareMergeBatch([direct], new AbortController().signal, undefined, 'cp437', []))
      .rejects.toThrow(/порядковых номеров/i);
  });

  it('recognizes supported extensionless filenames inside dotted ZIP folders', async () => {
    const file = await makeZip([
      { name: 'folder.with.dots/Dockerfile', data: 'FROM scratch' },
      { name: 'folder.with.dots/Makefile', data: 'all:' },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files.map((entry) => entry.name)).toEqual([
      'folder.with.dots/Dockerfile',
      'folder.with.dots/Makefile',
    ]);
    expect(result.skippedCount).toBe(0);
  });

  it('counts only supported text entries toward the merged-file limit', async () => {
    const directFiles = Array.from({ length: LIMITS.merge.maxFiles - 1 }, (_, index) =>
      new File([`content-${index}`], `direct-${index}.txt`, { type: 'text/plain' }),
    );
    const archive = await makeZip([
      { name: 'ignored.png', data: new Uint8Array([1, 2, 3]) },
      { name: 'included.txt', data: 'included' },
    ]);
    const zipFile = new File([archive], 'one.zip', { type: 'application/zip' });
    const result = await prepareMergeFiles([...directFiles, zipFile], new AbortController().signal);
    expect(result.files).toHaveLength(LIMITS.merge.maxFiles);
    expect(result.files.at(-1)?.name).toBe('included.txt');
    expect(result.skippedCount).toBe(1);
  });

  it('preserves a UTF-8 BOM in direct text files', async () => {
    const file = new File(['\uFEFFbody'], 'bom.txt', { type: 'text/plain' });
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files[0]?.content).toBe('\uFEFFbody');
  });

  it('preserves a UTF-8 BOM in text entries imported from ZIP', async () => {
    const file = await makeZip([{ name: 'bom.txt', data: '\uFEFFbody' }]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files[0]?.content).toBe('\uFEFFbody');
  });

  it('preserves dotfiles and normalizes decomposed Unicode ZIP names', async () => {
    const file = await makeZip([
      { name: '.gitignore', data: '*.log' },
      { name: 'folder/e\u0301.txt', data: 'unicode name' },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files.map((entry) => entry.name)).toEqual(['.gitignore', 'folder/é.txt']);
  });

  it('rejects a batch whose compressed input bytes exceed the aggregate limit before reading archives', async () => {
    const makeLargeInput = (name: string, size: number) => ({
      name,
      size,
      arrayBuffer: async () => { throw new Error('must not read an over-limit input'); },
    }) as unknown as File;
    const first = makeLargeInput('first.zip', LIMITS.merge.maxTotalInputBytes);
    const second = makeLargeInput('second.zip', 1);
    await expect(prepareMergeBatch([first, second], new AbortController().signal))
      .rejects.toThrow(/суммарный размер выбранных исходных файлов/i);
  });

  it('caps skipped-entry details while preserving the exact total skip count', async () => {
    const makeUnsupportedZip = (prefix: string) => makeZip(
      [
        ...Array.from({ length: 49 }, (_, index) => ({
          name: `${prefix}/image-${index}.png`,
          data: new Uint8Array([1, 2, 3]),
        })),
        { name: `${prefix}/keep.txt`, data: 'kept' },
      ],
    );
    const files = [
      await makeUnsupportedZip('one'),
      await makeUnsupportedZip('two'),
      await makeUnsupportedZip('three'),
      new File(['extra'], 'extra.txt', { type: 'text/plain' }),
    ];
    const result = await prepareMergeBatch(files, new AbortController().signal);
    expect(result.files.map((item) => item.name)).toEqual(['one/keep.txt', 'two/keep.txt', 'three/keep.txt', 'extra.txt']);
    expect(result.skippedCount).toBe(147);
    expect(result.skipped).toHaveLength(LIMITS.merge.maxSkippedDetails);
  });

  it('rejects the ZIP as a whole when a later text entry contains invalid UTF-8', async () => {
    const file = await makeZip([
      { name: 'first.txt', data: 'valid text' },
      { name: 'second.txt', data: new Uint8Array([0xff, 0xfe, 0xfd]) },
    ]);
    await expect(prepareMergeFiles([file], new AbortController().signal)).rejects.toThrow(/ZIP отклонён|UTF-8/i);
  });

  it('reports unsupported entries without extracting them', async () => {
    const file = await makeZip([
      { name: 'note.txt', data: 'text' },
      { name: 'image.png', data: new Uint8Array([1, 2, 3, 4]) },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files).toHaveLength(1);
    expect(result.skipped).toHaveLength(1);
    expect(result.skipped[0]?.name).toContain('image.png');
  });
});

describe('legacy text decoding', () => {
  it('decodes Windows-1251, KOI8-R and CP866 without heuristic guessing', () => {
    const vectors: Array<{ encoding: 'windows-1251' | 'koi8-r' | 'ibm866'; bytes: number[] }> = [
      { encoding: 'windows-1251', bytes: [0xcf, 0xf0, 0xe8, 0xe2, 0xe5, 0xf2] },
      { encoding: 'koi8-r', bytes: [0xf0, 0xd2, 0xc9, 0xd7, 0xc5, 0xd4] },
      { encoding: 'ibm866', bytes: [0x8f, 0xe0, 0xa8, 0xa2, 0xa5, 0xe2] },
    ];
    for (const vector of vectors) {
      expect(decodeTextBytes(new Uint8Array(vector.bytes), { encoding: vector.encoding, newlineMode: 'preserve' })).toBe('Привет');
    }
  });

  it('normalizes CRLF, LF and standalone CR when explicitly requested', () => {
    const bytes = new TextEncoder().encode('a\r\nb\rc\n');
    expect(decodeTextBytes(bytes, { encoding: 'utf-8', newlineMode: 'lf' })).toBe('a\nb\nc\n');
    expect(decodeTextBytes(bytes, { encoding: 'utf-8', newlineMode: 'crlf' })).toBe('a\r\nb\r\nc\r\n');
    expect(decodeTextBytes(bytes, { encoding: 'utf-8', newlineMode: 'preserve' })).toBe('a\r\nb\rc\n');
  });

  it('preserves a UTF-8 BOM and respects the exact byteOffset/byteLength of a view', () => {
    const backing = new Uint8Array([0x00, 0xef, 0xbb, 0xbf, 0xd0, 0x9f, 0x00]);
    const slice = backing.subarray(1, 6);
    expect(decodeTextBytes(slice, { encoding: 'utf-8', newlineMode: 'preserve' })).toBe('\uFEFFП');
  });

  it('rejects invalid newline modes instead of silently normalizing to LF', () => {
    expect(() => decodeTextBytes(new Uint8Array([0x61]), {
      encoding: 'utf-8', newlineMode: 'invalid' as 'preserve',
    })).toThrow(/unsupported text encoding or newline mode/i);
  });

  it('uses the selected legacy encoding for direct files and rejects invalid options', async () => {
    const file = new File([new Uint8Array([0xcf, 0xf0, 0xe8, 0xe2, 0xe5, 0xf2])], 'legacy.txt');
    const result = await prepareMergeFiles([file], new AbortController().signal, {
      encoding: 'windows-1251', newlineMode: 'lf',
    });
    expect(result.files[0]?.content).toBe('Привет');
    await expect(prepareMergeFiles([file], new AbortController().signal, {
      encoding: 'invalid' as 'windows-1251', newlineMode: 'lf',
    })).rejects.toThrow(/unsupported text encoding/i);
  });
});

