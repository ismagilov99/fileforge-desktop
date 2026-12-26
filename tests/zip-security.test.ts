import { describe, expect, it } from 'vitest';
import JSZip from 'jszip';
import { LIMITS } from '../src/core/config';
import {
  calculateCrc32,
  extractZipEntryBounded,
  inspectZipCentralDirectory,
  verifyZipArchiveIntegrity,
} from '../src/core/zip-security';

interface ZipFixtureEntry {
  name: string;
  /** Optional legacy-encoded name bytes; the default helper writes UTF-8. */
  nameBytes?: Uint8Array;
  utf8Flag?: boolean;
  data?: Uint8Array;
  method?: 0 | 8;
  descriptor?: 'signed' | 'unsigned';
  declaredSize?: number;
  declaredCrc?: number;
  directory?: boolean;
  localExtra?: Uint8Array;
  centralExtra?: Uint8Array;
}

async function deflateRaw(input: Uint8Array): Promise<Uint8Array> {
  const stream = new CompressionStream('deflate-raw');
  const writer = stream.writable.getWriter();
  await writer.write(input);
  await writer.close();
  return new Uint8Array(await new Response(stream.readable).arrayBuffer());
}

function concat(parts: Uint8Array[]): Uint8Array {
  const total = parts.reduce((sum, part) => sum + part.byteLength, 0);
  const result = new Uint8Array(total);
  let offset = 0;
  for (const part of parts) {
    result.set(part, offset);
    offset += part.byteLength;
  }
  return result;
}

async function makeZip(fixtures: ZipFixtureEntry[], comment = new Uint8Array()): Promise<ArrayBuffer> {
  const encoder = new TextEncoder();
  const localParts: Uint8Array[] = [];
  const centralParts: Uint8Array[] = [];
  let localOffset = 0;

  for (const fixture of fixtures) {
    const name = fixture.nameBytes ?? encoder.encode(fixture.name);
    const plain = fixture.directory ? new Uint8Array() : fixture.data ?? encoder.encode('hello');
    const method = fixture.directory ? 0 : fixture.method ?? 0;
    const compressed = method === 8 ? await deflateRaw(plain) : plain;
    const actualCrc = calculateCrc32(plain);
    const declaredCrc = fixture.declaredCrc ?? actualCrc;
    const declaredSize = fixture.declaredSize ?? plain.byteLength;
    const descriptor = fixture.descriptor;
    const flags = (fixture.utf8Flag === false ? 0 : 0x0800) | (descriptor ? 0x0008 : 0);
    const descriptorBytes = descriptor ? (descriptor === 'signed' ? 16 : 12) : 0;
    const localExtra = fixture.localExtra ?? new Uint8Array();
    const centralExtra = fixture.centralExtra ?? new Uint8Array();

    const local = new Uint8Array(30 + name.length + localExtra.length + compressed.length + descriptorBytes);
    const localView = new DataView(local.buffer);
    localView.setUint32(0, 0x04034b50, true);
    localView.setUint16(4, 20, true);
    localView.setUint16(6, flags, true);
    localView.setUint16(8, method, true);
    localView.setUint32(14, descriptor ? 0 : declaredCrc, true);
    localView.setUint32(18, descriptor ? 0 : compressed.length, true);
    localView.setUint32(22, descriptor ? 0 : declaredSize, true);
    localView.setUint16(26, name.length, true);
    localView.setUint16(28, localExtra.length, true);
    local.set(name, 30);
    local.set(localExtra, 30 + name.length);
    const dataOffset = 30 + name.length + localExtra.length;
    local.set(compressed, dataOffset);
    if (descriptor) {
      const offset = dataOffset + compressed.length;
      let pointer = offset;
      if (descriptor === 'signed') {
        localView.setUint32(pointer, 0x08074b50, true);
        pointer += 4;
      }
      localView.setUint32(pointer, declaredCrc, true);
      localView.setUint32(pointer + 4, compressed.length, true);
      localView.setUint32(pointer + 8, declaredSize, true);
    }
    localParts.push(local);

    const central = new Uint8Array(46 + name.length + centralExtra.length);
    const centralView = new DataView(central.buffer);
    centralView.setUint32(0, 0x02014b50, true);
    centralView.setUint16(4, 20, true);
    centralView.setUint16(6, 20, true);
    centralView.setUint16(8, flags, true);
    centralView.setUint16(10, method, true);
    centralView.setUint32(16, declaredCrc, true);
    centralView.setUint32(20, compressed.length, true);
    centralView.setUint32(24, declaredSize, true);
    centralView.setUint16(28, name.length, true);
    centralView.setUint16(30, centralExtra.length, true);
    centralView.setUint16(32, 0, true);
    centralView.setUint16(34, 0, true);
    centralView.setUint32(38, fixture.directory ? 0x10 : 0, true);
    centralView.setUint32(42, localOffset, true);
    central.set(name, 46);
    central.set(centralExtra, 46 + name.length);
    centralParts.push(central);
    localOffset += local.length;
  }

  const locals = concat(localParts);
  const central = concat(centralParts);
  if (comment.byteLength > 0xffff) throw new RangeError('ZIP comment is too long.');
  const eocd = new Uint8Array(22 + comment.byteLength);
  const eocdView = new DataView(eocd.buffer);
  eocdView.setUint32(0, 0x06054b50, true);
  eocdView.setUint16(8, fixtures.length, true);
  eocdView.setUint16(10, fixtures.length, true);
  eocdView.setUint32(12, central.length, true);
  eocdView.setUint32(16, locals.length, true);
  eocdView.setUint16(20, comment.byteLength, true);
  eocd.set(comment, 22);
  return concat([locals, central, eocd]).buffer;
}

describe('ZIP central directory preflight and bounded extraction', () => {
  it('reads and verifies a ZIP produced by the independent JSZip writer', async () => {
    const writer = new JSZip();
    writer.folder('empty-folder');
    writer.file('данные/отчёт.txt', 'independent DEFLATE interoperability fixture', {
      compression: 'DEFLATE',
      compressionOptions: { level: 6 },
    });
    const bytes = await writer.generateAsync({
      type: 'uint8array',
      compression: 'DEFLATE',
      compressionOptions: { level: 6 },
    });
    const archive = bytes.buffer.slice(
      bytes.byteOffset,
      bytes.byteOffset + bytes.byteLength,
    ) as ArrayBuffer;

    const entries = inspectZipCentralDirectory(archive);
    expect(entries.map((entry) => entry.name).sort()).toEqual([
      'empty-folder',
      'данные',
      'данные/отчёт.txt',
    ]);
    expect(entries.filter((entry) => entry.isDirectory).map((entry) => entry.name).sort())
      .toEqual(['empty-folder', 'данные']);
    const textEntry = entries.find((entry) => entry.name === 'данные/отчёт.txt');
    expect(textEntry?.compressionMethod).toBe(8);
    const extracted = await extractZipEntryBounded(archive, textEntry!, 1024);
    expect(new TextDecoder().decode(extracted)).toBe('independent DEFLATE interoperability fixture');

    const integrity = await verifyZipArchiveIntegrity(archive);
    expect(integrity).toMatchObject({ filesChecked: 1, directoriesChecked: 2 });
  });

  it('accepts and extracts a stored UTF-8 archive with a valid CRC32', async () => {
    const archive = await makeZip([{ name: 'note.txt', data: new TextEncoder().encode('hello') }]);
    const [entry] = inspectZipCentralDirectory(archive);
    expect(entry).toMatchObject({ name: 'note.txt', compressedSize: 5, uncompressedSize: 5, isDirectory: false });
    const result = await extractZipEntryBounded(archive, entry!, 1024);
    expect(new TextDecoder().decode(result)).toBe('hello');
  });

  it('does not mistake an EOCD-like byte sequence in the ZIP comment for the real EOCD', async () => {
    const comment = new Uint8Array(22);
    new DataView(comment.buffer).setUint32(0, 0x06054b50, true);
    const archive = await makeZip([{ name: 'comment-safe.txt', data: new TextEncoder().encode('valid archive') }], comment);
    const [entry] = inspectZipCentralDirectory(archive);
    expect(entry?.name).toBe('comment-safe.txt');
    const output = await extractZipEntryBounded(archive, entry!, 1024);
    expect(new TextDecoder().decode(output)).toBe('valid archive');
  });

  it('accepts signed and unsigned data descriptors when the CRC equals the descriptor signature', async () => {
    for (const descriptor of ['signed', 'unsigned'] as const) {
      const archive = await makeZip([{
        name: `${descriptor}.txt`,
        data: new TextEncoder().encode('payload'),
        descriptor,
        declaredCrc: 0x08074b50,
      }]);
      const [entry] = inspectZipCentralDirectory(archive);
      expect(entry?.name).toBe(`${descriptor}.txt`);
    }
  });

  it('normalizes decomposed archive paths to NFC and rejects normalization collisions', async () => {
    const normalizedArchive = await makeZip([{ name: 'Cafe\u0301.txt' }]);
    expect(inspectZipCentralDirectory(normalizedArchive)[0]?.name).toBe('Café.txt');
    const collision = await makeZip([{ name: 'Café.txt' }, { name: 'Cafe\u0301.txt' }]);
    expect(() => inspectZipCentralDirectory(collision)).toThrow(/повторяется путь/i);
  });

  it('accepts structurally valid unknown extra fields while rejecting malformed ones', async () => {
    const extra = new Uint8Array(7);
    const view = new DataView(extra.buffer);
    view.setUint16(0, 0xcafe, true);
    view.setUint16(2, 3, true);
    extra.set([0x10, 0x20, 0x30], 4);
    const archive = await makeZip([{
      name: 'future-extra.txt',
      data: new TextEncoder().encode('extra field payload'),
      localExtra: extra,
      centralExtra: extra,
    }]);
    const [entry] = inspectZipCentralDirectory(archive);
    const output = await extractZipEntryBounded(archive, entry!, 1024);
    expect(new TextDecoder().decode(output)).toBe('extra field payload');
  });

  it('decodes legacy CP866 names when the UTF-8 flag is not set', async () => {
    const cp866Name = new Uint8Array([143, 224, 168, 162, 165, 226, 46, 116, 120, 116]);
    const archive = await makeZip([{ name: 'unused.txt', nameBytes: cp866Name, utf8Flag: false }]);
    const [entry] = inspectZipCentralDirectory(archive, 'ibm866');
    expect(entry?.name).toBe('Привет.txt');
  });

  it('uses the ZIP-specified CP437 default for unflagged legacy names', async () => {
    const legacyName = new Uint8Array([0x82, 0x2e, 0x74, 0x78, 0x74]);
    const archive = await makeZip([{ name: 'unused.txt', nameBytes: legacyName, utf8Flag: false }]);
    const [entry] = inspectZipCentralDirectory(archive);
    expect(entry?.name).toBe('é.txt');
  });

  it('verifies every archive entry and directory without publishing extracted files', async () => {
    const archive = await makeZip([
      { name: 'one.txt', data: new TextEncoder().encode('first') },
      { name: 'folder/', data: new Uint8Array(0), directory: true },
      { name: 'folder/two.txt', data: new TextEncoder().encode('second') },
    ]);
    const progress: number[] = [];
    const result = await verifyZipArchiveIntegrity(archive, 'cp437', undefined, (value) => progress.push(value));
    expect(result).toEqual({ filesChecked: 2, directoriesChecked: 1, uncompressedBytesChecked: 11 });
    expect(progress.at(-1)).toBe(100);
  });

  it('rejects Windows device names and alternate data stream paths in ZIP entries', async () => {
    for (const name of ['CON.txt', 'NUL.txt', 'COM1.log', 'LPT9.txt', 'COM¹.txt', 'report.txt:secret']) {
      const archive = await makeZip([{ name }]);
      expect(() => inspectZipCentralDirectory(archive)).toThrow(/недопустимое|ZIP_UNSAFE_NAME/i);
    }
  });

  it('rejects malformed UTF-8 when the UTF-8 flag is set', async () => {
    const malformedName = new Uint8Array([0xc3, 0x28]);
    const archive = await makeZip([{ name: 'unused.txt', nameBytes: malformedName, utf8Flag: true }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/помеченное как UTF-8/i);
  });

  it('verifies a DEFLATE entry with streaming CRC without creating a full output file', async () => {
    const payload = crypto.getRandomValues(new Uint8Array(8192));
    const archive = await makeZip([{ name: 'payload.bin', data: payload, method: 8 }]);
    const result = await verifyZipArchiveIntegrity(archive);
    expect(result.filesChecked).toBe(1);
    expect(result.uncompressedBytesChecked).toBe(payload.byteLength);
  });

  it('extracts an actual DEFLATE-compressed entry', async () => {
    const text = 'DEFLATE browser archive '.repeat(200);
    const archive = await makeZip([{ name: 'compressed.txt', data: new TextEncoder().encode(text), method: 8 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    expect(entry!.compressionMethod).toBe(8);
    const result = await extractZipEntryBounded(archive, entry!, 20_000);
    expect(new TextDecoder().decode(result)).toBe(text);
  });

  it('rejects actual decompressed output that exceeds the declared size', async () => {
    const plain = new TextEncoder().encode('x'.repeat(10_000));
    const archive = await makeZip([{ name: 'dishonest.txt', data: plain, method: 8, declaredSize: 10 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    await expect(extractZipEntryBounded(archive, entry!, 20_000)).rejects.toThrow(/фактический|распакованный размер/i);
  });

  it('rejects a STORE size mismatch during preflight, before extraction can copy data', async () => {
    const archive = await makeZip([{
      name: 'dishonest-stored.txt',
      data: new TextEncoder().encode('payload'),
      method: 0,
      declaredSize: 0,
    }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/размер несжатой ZIP-записи/i);
  });


  it('rejects forged STORE metadata before allocating the claimed compressed copy', async () => {
    const archive = new ArrayBuffer(8);
    const forgedEntry = {
      name: 'dishonest.bin',
      compressedSize: LIMITS.merge.maxZipBytes,
      uncompressedSize: 0,
      isDirectory: false,
      compressionMethod: 0,
      crc32: 0,
      dataOffset: 0,
    };
    await expect(extractZipEntryBounded(archive, forgedEntry, 0))
      .rejects.toThrow(/размер несжатой записи.*некорректен/i);
  });

  it('accepts signed and unsigned data descriptors', async () => {
    for (const descriptor of ['signed', 'unsigned'] as const) {
      const archive = await makeZip([{ name: `${descriptor}.txt`, data: new TextEncoder().encode('hello'), descriptor }]);
      const [entry] = inspectZipCentralDirectory(archive);
      const result = await extractZipEntryBounded(archive, entry!, 1024);
      expect(new TextDecoder().decode(result)).toBe('hello');
    }
  });

  it('rejects directory records with non-zero CRC', async () => {
    const archive = await makeZip([{ name: 'folder/', directory: true, declaredCrc: 1 }]);
    expect(() => inspectZipCentralDirectory(archive))
      .toThrow(/папки.*некорректный размер, CRC или метод сжатия/i);
  });

  it('rejects forged directory metadata passed directly to the bounded extractor', async () => {
    const forgedDirectory = {
      name: 'folder/',
      compressedSize: 0,
      uncompressedSize: 0,
      isDirectory: true,
      compressionMethod: 0,
      crc32: 1,
      dataOffset: 0,
    };
    await expect(extractZipEntryBounded(new ArrayBuffer(0), forgedDirectory, 0))
      .rejects.toThrow(/папки.*некорректный размер, CRC или метод сжатия/i);
  });

  it('rejects path traversal and absolute paths through the typed ZIP error contract', async () => {
    for (const name of ['../note.txt', '/absolute.txt', 'C:/absolute.txt']) {
      const archive = await makeZip([{ name }]);
      let caught: unknown;
      try {
        inspectZipCentralDirectory(archive);
      } catch (error) {
        caught = error;
      }
      expect(caught).toMatchObject({ code: 'ZIP_UNSAFE_NAME', name: 'FileForgeError' });
    }
  });

  it('rejects more than the configured number of explicit directory entries', async () => {
    const archive = await makeZip(Array.from({ length: LIMITS.merge.maxFolders + 1 }, (_, index) => ({
      name: `folder-${index}/`,
      directory: true,
    })));
    expect(() => inspectZipCentralDirectory(archive)).toThrow(new RegExp(`более ${LIMITS.merge.maxFolders} записей папок`, 'i'));
  });

  it('accepts exactly the configured number of explicit directory entries', async () => {
    const archive = await makeZip(Array.from({ length: LIMITS.merge.maxFolders }, (_, index) => ({
      name: `folder-${index}/`,
      directory: true,
    })));
    const entries = inspectZipCentralDirectory(archive);
    expect(entries).toHaveLength(LIMITS.merge.maxFolders);
    expect(entries.every((entry) => entry.isDirectory)).toBe(true);
  });

  it('rejects the first file entry above the configured merge count', async () => {
    const archive = await makeZip(Array.from({ length: LIMITS.merge.maxFiles + 1 }, (_, index) => ({
      name: `file-${index}.txt`,
      data: new Uint8Array([index & 0xff]),
    })));
    expect(() => inspectZipCentralDirectory(archive)).toThrow(new RegExp(`более ${LIMITS.merge.maxFiles} файлов`, 'i'));
  });

  it('rejects duplicate and case-colliding paths', async () => {
    const archive = await makeZip([{ name: 'note.txt' }, { name: 'NOTE.TXT' }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/повторяется путь/i);
  });

  it('rejects file-first ancestor collisions', async () => {
    const archive = await makeZip([{ name: 'folder/child.txt' }, { name: 'folder' }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/конфликт|используется как файл и папка/i);
  });

  it('allows an explicit directory entry together with its children in either order', async () => {
    const first = await makeZip([{ name: 'folder/child.txt' }, { name: 'folder/', directory: true }]);
    const second = await makeZip([{ name: 'folder/', directory: true }, { name: 'folder/child.txt' }]);
    expect(inspectZipCentralDirectory(first)).toHaveLength(2);
    expect(inspectZipCentralDirectory(second)).toHaveLength(2);
  });

  it('rejects suspicious declared compression ratios before extraction', async () => {
    const archive = await makeZip([{ name: 'bomb.txt', data: new TextEncoder().encode('x'.repeat(20_000)), method: 8, declaredSize: 20_000 }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/коэффициент сжатия/i);
  });

  it('rejects CRC mismatch after extraction', async () => {
    const archive = await makeZip([{ name: 'note.txt', data: new TextEncoder().encode('hello'), declaredCrc: 1 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    await expect(extractZipEntryBounded(archive, entry!, 1024)).rejects.toThrow(/контрольная сумма/i);
  });

  it('rejects truncated archives', async () => {
    expect(() => inspectZipCentralDirectory(new ArrayBuffer(12))).toThrow();
    const archive = await makeZip([{ name: 'note.txt' }]);
    expect(() => inspectZipCentralDirectory(archive.slice(0, -10))).toThrow();
  });

  it('honors an AbortSignal during extraction', async () => {
    const archive = await makeZip([{ name: 'note.txt', data: new TextEncoder().encode('hello'), method: 8 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    const controller = new AbortController();
    controller.abort();
    await expect(extractZipEntryBounded(archive, entry!, 1024, controller.signal)).rejects.toMatchObject({ name: 'AbortError' });
  });
});
