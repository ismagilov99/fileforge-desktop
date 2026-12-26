import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { deflateRawSync } from 'node:zlib';

const repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const temporaryRoot = await mkdtemp(join(tmpdir(), 'fileforge-zip-processing-'));
let checks = 0;
function pass(condition, message) {
  assert.ok(condition, message);
  checks += 1;
}
function equal(actual, expected, message) {
  assert.equal(actual, expected, message);
  checks += 1;
}
function throws(callback, pattern, message) {
  assert.throws(callback, pattern, message);
  checks += 1;
}
function throwsCode(callback, code, message) {
  assert.throws(callback, (error) => error?.code === code, message);
  checks += 1;
}
async function rejects(promise, pattern, message) {
  await assert.rejects(promise, pattern, message);
  checks += 1;
}
async function rejectsCode(promise, code, message) {
  await assert.rejects(promise, (error) => error?.code === code, message);
  checks += 1;
}
function concat(parts) {
  const length = parts.reduce((total, part) => total + part.byteLength, 0);
  const result = new Uint8Array(length);
  let offset = 0;
  for (const part of parts) {
    result.set(part, offset);
    offset += part.byteLength;
  }
  return result;
}
function extraField(id, bytes = new Uint8Array()) {
  const result = new Uint8Array(4 + bytes.byteLength);
  const view = new DataView(result.buffer);
  view.setUint16(0, id, true);
  view.setUint16(2, bytes.byteLength, true);
  result.set(bytes, 4);
  return result;
}
function asArrayBuffer(bytes) {
  return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
}

function makeZip(fixtures, eocdOverrides = {}) {
  const encoder = new TextEncoder();
  const localParts = [];
  const centralParts = [];
  let localOffset = 0;

  for (const fixture of fixtures) {
    const name = fixture.nameBytes ?? encoder.encode(fixture.name);
    const plain = fixture.directory ? new Uint8Array() : fixture.data ?? encoder.encode('hello');
    const method = fixture.directory ? 0 : fixture.method ?? 0;
    const compressed = method === 8 ? new Uint8Array(deflateRawSync(plain)) : plain;
    const actualCrc = fixture.directory ? 0 : crc32(plain);
    const declaredCrc = fixture.declaredCrc ?? actualCrc;
    const declaredSize = fixture.declaredSize ?? plain.byteLength;
    const descriptor = fixture.descriptor;
    const flags = (fixture.utf8Flag === false ? 0 : 0x0800)
      | (descriptor ? 0x0008 : 0)
      | (fixture.encrypted ? 0x0001 : 0);
    const localExtra = fixture.localExtra ?? new Uint8Array();
    const centralExtra = fixture.centralExtra ?? new Uint8Array();
    const descriptorBytes = descriptor ? (descriptor === 'signed' ? 16 : 12) : 0;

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
    const dataStart = 30 + name.length + localExtra.length;
    local.set(compressed, dataStart);
    if (descriptor) {
      let pointer = dataStart + compressed.length;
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
    centralView.setUint16(4, fixture.unixPlatform ? 0x0314 : 20, true);
    centralView.setUint16(6, 20, true);
    centralView.setUint16(8, flags, true);
    centralView.setUint16(10, method, true);
    centralView.setUint32(16, declaredCrc, true);
    centralView.setUint32(20, compressed.length, true);
    centralView.setUint32(24, declaredSize, true);
    centralView.setUint16(28, name.length, true);
    centralView.setUint16(30, centralExtra.length, true);
    centralView.setUint16(32, 0, true);
    centralView.setUint16(34, fixture.diskStart ?? 0, true);
    centralView.setUint32(38, fixture.externalAttributes ?? (fixture.directory ? 0x10 : 0), true);
    centralView.setUint32(42, fixture.localOffsetOverride ?? localOffset, true);
    central.set(name, 46);
    central.set(centralExtra, 46 + name.length);
    centralParts.push(central);
    localOffset += local.length;
  }

  const locals = concat(localParts);
  const central = concat(centralParts);
  const comment = eocdOverrides.comment ?? new Uint8Array();
  if (!(comment instanceof Uint8Array) || comment.byteLength > 0xffff) {
    throw new TypeError('ZIP comment must be a Uint8Array no longer than 65,535 bytes.');
  }
  const eocd = new Uint8Array(22 + comment.byteLength);
  const view = new DataView(eocd.buffer);
  view.setUint32(0, 0x06054b50, true);
  view.setUint16(4, eocdOverrides.diskNumber ?? 0, true);
  view.setUint16(6, eocdOverrides.centralDisk ?? 0, true);
  view.setUint16(8, eocdOverrides.entriesOnDisk ?? fixtures.length, true);
  view.setUint16(10, eocdOverrides.totalEntries ?? fixtures.length, true);
  view.setUint32(12, eocdOverrides.centralSize ?? central.length, true);
  view.setUint32(16, eocdOverrides.centralOffset ?? locals.length, true);
  view.setUint16(20, comment.byteLength, true);
  eocd.set(comment, 22);
  return { buffer: asArrayBuffer(concat([locals, central, eocd])), centralOffset: locals.length };
}

// A compact CRC implementation for ZIP fixture metadata. The production CRC
// is independently exercised by test-processing-core.mjs and Vitest.
const table = new Uint32Array(256);
for (let n = 0; n < 256; n += 1) {
  let value = n;
  for (let bit = 0; bit < 8; bit += 1) value = value & 1 ? 0xedb88320 ^ (value >>> 1) : value >>> 1;
  table[n] = value >>> 0;
}
function crc32(bytes) {
  let value = 0xffffffff;
  for (const byte of bytes) value = table[(value ^ byte) & 0xff] ^ (value >>> 8);
  return (value ^ 0xffffffff) >>> 0;
}

try {
  const compilerArgs = [
    '--target', 'ES2022', '--module', 'commonjs', '--moduleResolution', 'node',
    '--lib', 'ES2022,DOM', '--skipLibCheck', '--strict',
    '--outDir', temporaryRoot, 'src/core/zip-security.ts',
  ];
  const require = createRequire(import.meta.url);
  let compiler;
  try {
    // Prefer the repository-pinned TypeScript binary. Invoke its JS entrypoint
    // through node.exe so Windows never has to spawn a .cmd shim directly.
    const localCompiler = require.resolve('typescript/bin/tsc');
    compiler = spawnSync(process.execPath, [localCompiler, ...compilerArgs], {
      cwd: repositoryRoot, encoding: 'utf8', windowsHide: true,
    });
  } catch (resolveError) {
    if (process.platform === 'win32') {
      throw new Error('Project-local TypeScript compiler is required for the Windows ZIP regression harness.', { cause: resolveError });
    }
    // Offline Linux authoring environments may only expose a global tsc.
    compiler = spawnSync('tsc', compilerArgs, { cwd: repositoryRoot, encoding: 'utf8' });
  }
  if (compiler.error) throw compiler.error;
  if (compiler.status !== 0) {
    throw new Error(`TypeScript compilation of ZIP core failed (exit ${compiler.status}):\n${compiler.stdout}\n${compiler.stderr}`);
  }
  const zipCore = require(join(temporaryRoot, 'zip-security.js'));
  const { inspectZipCentralDirectory, extractZipEntryBounded, verifyZipArchiveIntegrity } = zipCore;
  pass(typeof inspectZipCentralDirectory === 'function' && typeof extractZipEntryBounded === 'function'
    && typeof verifyZipArchiveIntegrity === 'function', 'compiled source exports ZIP parser, bounded extractor and integrity verifier');

  const text = new TextEncoder();
  const storedPayload = text.encode('FileForge STORE archive fixture');
  const storedZip = makeZip([{ name: 'folder/note.txt', data: storedPayload }]);
  const [storedEntry] = inspectZipCentralDirectory(storedZip.buffer);
  equal(storedEntry.name, 'folder/note.txt', 'UTF-8 path is parsed');
  const extracted = await extractZipEntryBounded(storedZip.buffer, storedEntry, 4096);
  equal(new TextDecoder().decode(extracted), 'FileForge STORE archive fixture', 'STORE entry is extracted with verified CRC');
  const storedIntegrity = await verifyZipArchiveIntegrity(storedZip.buffer);
  equal(storedIntegrity.filesChecked, 1, 'STORE archive integrity file count');
  equal(storedIntegrity.uncompressedBytesChecked, storedPayload.byteLength, 'STORE archive integrity byte count');

  const eocdLikeComment = new Uint8Array(22);
  const eocdLikeView = new DataView(eocdLikeComment.buffer);
  eocdLikeView.setUint32(0, 0x06054b50, true);
  // The fake final candidate has a zero-length comment and empty central
  // directory, so its central range cannot end at its own offset.
  const commentedZip = makeZip([{ name: 'comment-safe.txt', data: text.encode('valid archive') }], {
    comment: eocdLikeComment,
  });
  const [commentedEntry] = inspectZipCentralDirectory(commentedZip.buffer);
  equal(commentedEntry.name, 'comment-safe.txt', 'EOCD-like signature in ZIP comment does not hide the real EOCD');
  equal(new TextDecoder().decode(await extractZipEntryBounded(commentedZip.buffer, commentedEntry, 1024)),
    'valid archive', 'archive with EOCD-like trailing comment remains extractable');

  const deflatePayload = new Uint8Array(16_384);
  let randomState = 0x9e3779b9;
  for (let index = 0; index < deflatePayload.length; index += 1) {
    randomState ^= randomState << 13;
    randomState ^= randomState >>> 17;
    randomState ^= randomState << 5;
    deflatePayload[index] = randomState & 0xff;
  }
  const deflateZip = makeZip([{ name: 'compressed.bin', data: deflatePayload, method: 8 }]);
  const [deflateEntry] = inspectZipCentralDirectory(deflateZip.buffer);
  equal(deflateEntry.compressionMethod, 8, 'DEFLATE method is parsed');
  const deflateOutput = await extractZipEntryBounded(deflateZip.buffer, deflateEntry, 20_000);
  equal(Buffer.compare(Buffer.from(deflateOutput), Buffer.from(deflatePayload)), 0, 'DEFLATE entry is extracted byte-for-byte');
  equal((await verifyZipArchiveIntegrity(deflateZip.buffer)).filesChecked, 1, 'DEFLATE entry is verified as a stream');
  const overDeclaredDeflate = makeZip([{ name: 'over-declared.bin', data: text.encode('actual shorter payload'), method: 8, declaredSize: 64 }]);
  const [overDeclaredEntry] = inspectZipCentralDirectory(overDeclaredDeflate.buffer);
  await rejectsCode(extractZipEntryBounded(overDeclaredDeflate.buffer, overDeclaredEntry, 128),
    'ZIP_SIZE_MISMATCH', 'DEFLATE output smaller than declared size is rejected');
  const underDeclaredDeflate = makeZip([{ name: 'under-declared.bin', data: text.encode('x'.repeat(10_000)), method: 8, declaredSize: 10 }]);
  const [underDeclaredEntry] = inspectZipCentralDirectory(underDeclaredDeflate.buffer);
  await rejectsCode(extractZipEntryBounded(underDeclaredDeflate.buffer, underDeclaredEntry, 20_000),
    'ZIP_DECOMPRESSION_LIMIT', 'DEFLATE output larger than declared size is stopped while streaming');

  const cp866 = new Uint8Array([0x8f, 0xe0, 0xa8, 0xa2, 0xa5, 0xe2, 0x2e, 0x74, 0x78, 0x74]);
  const cp866Zip = makeZip([{ name: 'legacy.txt', nameBytes: cp866, utf8Flag: false }]);
  equal(inspectZipCentralDirectory(cp866Zip.buffer, 'ibm866')[0].name, 'Привет.txt', 'legacy CP866 file name decoding');
  const cp437 = new Uint8Array([0x82, 0x2e, 0x74, 0x78, 0x74]);
  const cp437Zip = makeZip([{ name: 'legacy.txt', nameBytes: cp437, utf8Flag: false }]);
  equal(inspectZipCentralDirectory(cp437Zip.buffer)[0].name, 'é.txt', 'legacy CP437 default file name decoding');

  for (const unsafeName of [
    '../escape.txt', '/absolute.txt', 'C:/drive.txt', 'folder/../escape.txt', '///',
    'CON.txt', 'NUL.txt', 'COM1.log', 'LPT9.txt', 'COM¹.txt', 'report.txt:secret',
    'folder./file.txt', 'bad\u0000name.txt',
  ]) {
    const unsafe = makeZip([{ name: unsafeName }]);
    throwsCode(() => inspectZipCentralDirectory(unsafe.buffer), 'ZIP_UNSAFE_NAME', `unsafe path is rejected through typed ZIP_UNSAFE_NAME: ${unsafeName}`);
  }
  const decomposedUnicode = makeZip([{ name: 'Cafe\u0301.txt' }]);
  equal(inspectZipCentralDirectory(decomposedUnicode.buffer)[0].name, 'Café.txt',
    'decomposed archive names are normalized to NFC before display/use');
  const normalizationCollision = makeZip([{ name: 'Café.txt' }, { name: 'Cafe\u0301.txt' }]);
  throwsCode(() => inspectZipCentralDirectory(normalizationCollision.buffer), 'ZIP_DUPLICATE_PATH',
    'Unicode-normalization-equivalent archive paths cannot collide silently');

  for (const fixtures of [
    [{ name: 'same.txt' }, { name: 'same.txt' }],
    [{ name: 'A.txt' }, { name: 'a.txt' }],
    [{ name: 'folder/', directory: true }, { name: 'folder' }],
    [{ name: 'file' }, { name: 'file/child.txt' }],
  ]) {
    const collision = makeZip(fixtures);
    throws(() => inspectZipCentralDirectory(collision.buffer), /повторяется путь|конфликтует|одновременно используется как файл и папка/i, 'duplicate/colliding paths rejected');
  }

  const malformedUtf8 = makeZip([{ name: 'unused', nameBytes: Uint8Array.from([0xc3, 0x28]), utf8Flag: true }]);
  throws(() => inspectZipCentralDirectory(malformedUtf8.buffer), /помеченное как UTF-8.*некорректную последовательность/i, 'malformed UTF-8 entry name rejected');
  const zip64Extra = extraField(0x0001);
  const zip64 = makeZip([{ name: 'large.bin', centralExtra: zip64Extra }]);
  throws(() => inspectZipCentralDirectory(zip64.buffer), /ZIP64.*не поддерживается/i, 'ZIP64 extra field rejected fail-closed');
  const zip64Sentinel = makeZip([{ name: 'large-count.txt' }], { entriesOnDisk: 0xffff, totalEntries: 0xffff });
  throwsCode(() => inspectZipCentralDirectory(zip64Sentinel.buffer), 'ZIP64_UNSUPPORTED', 'ZIP64 EOCD count sentinel rejected fail-closed');
  const zip64EntrySize = makeZip([{ name: 'large-entry.bin', method: 8, declaredSize: 0xffffffff }]);
  throwsCode(() => inspectZipCentralDirectory(zip64EntrySize.buffer), 'ZIP64_UNSUPPORTED', 'ZIP64 per-entry size sentinel rejected fail-closed');
  const encrypted = makeZip([{ name: 'encrypted.txt', encrypted: true }]);
  throws(() => inspectZipCentralDirectory(encrypted.buffer), /Зашифрованные/i, 'encrypted ZIP entry rejected fail-closed');
  const unsupportedMethod = makeZip([{ name: 'odd.txt', method: 99 }]);
  throws(() => inspectZipCentralDirectory(unsupportedMethod.buffer), /Метод сжатия ZIP.*не поддерживается/i, 'unsupported compression method rejected');
  const multidiskEntry = makeZip([{ name: 'part.txt', diskStart: 1 }]);
  throws(() => inspectZipCentralDirectory(multidiskEntry.buffer), /другой том архива/i, 'entry referencing another volume rejected');
  const multidiskArchive = makeZip([{ name: 'part.txt' }], { diskNumber: 1 });
  throws(() => inspectZipCentralDirectory(multidiskArchive.buffer), /Многотомные ZIP-архивы/i, 'multi-disk archive rejected');

  const wrongCrc = makeZip([{ name: 'wrong-crc.txt', data: text.encode('hello'), declaredCrc: 1 }]);
  const [wrongCrcEntry] = inspectZipCentralDirectory(wrongCrc.buffer);
  await rejects(extractZipEntryBounded(wrongCrc.buffer, wrongCrcEntry, 1024), /контрольная сумма/i, 'CRC mismatch rejected during extraction');
  await rejects(verifyZipArchiveIntegrity(wrongCrc.buffer), /контрольная сумма/i, 'CRC mismatch rejected during whole-archive verification');

  const highRatio = makeZip([{ name: 'bomb.txt', data: text.encode('x'.repeat(20_000)), method: 8 }]);
  throws(() => inspectZipCentralDirectory(highRatio.buffer), /коэффициент сжатия/i, 'high expansion ratio rejected in preflight');
  const truncated = makeZip([{ name: 'truncated.txt', data: text.encode('payload') }]);
  throws(() => inspectZipCentralDirectory(truncated.buffer.slice(0, -8)), /не найдена корректная центральная директория/i, 'truncated archive rejected');
  await rejects(verifyZipArchiveIntegrity(storedZip.buffer, 'cp437', AbortSignal.abort()), (error) => error?.name === 'AbortError', 'pre-aborted whole-archive verification cancels');
  const [cancelEntry] = inspectZipCentralDirectory(deflateZip.buffer);
  await rejects(extractZipEntryBounded(deflateZip.buffer, cancelEntry, 20_000, AbortSignal.abort()), (error) => error?.name === 'AbortError', 'pre-aborted entry extraction cancels');

  const empty = makeZip([]);
  equal((await verifyZipArchiveIntegrity(empty.buffer)).filesChecked, 0, 'empty archive verifies with zero entries');
  // Deterministic mutation smoke: malformed headers and offsets must produce
  // controlled parser outcomes, never an out-of-bounds DataView RangeError.
  let mutationState = 0x51f15e5d;
  let mutationCount = 0;
  let controlledMutationRejections = 0;
  for (let iteration = 0; iteration < 1024; iteration += 1) {
    mutationState ^= mutationState << 13;
    mutationState ^= mutationState >>> 17;
    mutationState ^= mutationState << 5;
    const mutated = new Uint8Array(storedZip.buffer.slice(0));
    const index = (mutationState >>> 0) % mutated.length;
    mutated[index] ^= 1 << (iteration % 8);
    try {
      inspectZipCentralDirectory(asArrayBuffer(mutated));
    } catch (error) {
      if (error instanceof RangeError || !String(error?.code ?? '').startsWith('ZIP_')) {
        throw new Error(`ZIP mutation ${iteration} leaked an uncontrolled parser error at byte ${index}.`, { cause: error });
      }
      controlledMutationRejections += 1;
    }
    mutationCount += 1;
  }
  equal(mutationCount, 1024, '1024 deterministic ZIP byte mutations complete');
  pass(controlledMutationRejections >= 128, 'malformed ZIP mutations are rejected through typed ZIP errors rather than generic exceptions');

  // Data descriptors are legal with or without the optional signature. Exercise
  // both layouts because the signature can be ambiguous with a CRC value.
  for (const descriptor of ['signed', 'unsigned']) {
    const descriptorZip = makeZip([{ name: `${descriptor}.txt`, data: text.encode('descriptor payload'), descriptor }]);
    const [descriptorEntry] = inspectZipCentralDirectory(descriptorZip.buffer);
    equal(new TextDecoder().decode(await extractZipEntryBounded(descriptorZip.buffer, descriptorEntry, 1024)),
      'descriptor payload', `${descriptor} data descriptor is accepted and CRC-verified`);
  }
  // CRC equals descriptor signature: check both legal layouts so the parser
  // legal layouts so the parser does not mistake an unsigned CRC for a marker.
  for (const descriptor of ['signed', 'unsigned']) {
    const ambiguous = makeZip([{
      name: `ambiguous-${descriptor}.txt`,
      data: text.encode('descriptor payload'),
      descriptor,
      declaredCrc: 0x08074b50,
    }]);
    const [ambiguousEntry] = inspectZipCentralDirectory(ambiguous.buffer);
    equal(ambiguousEntry.name, `ambiguous-${descriptor}.txt`,
      `${descriptor} descriptor accepts CRC equal to descriptor signature`);
  }

  const badDescriptor = makeZip([{ name: 'bad-descriptor.txt', data: text.encode('descriptor payload'), descriptor: 'signed' }]);
  const badDescriptorNameLength = new DataView(badDescriptor.buffer).getUint16(26, true);
  const badDescriptorCentralOffset = new DataView(badDescriptor.buffer).getUint32(badDescriptor.buffer.byteLength - 6, true);
  const badDescriptorCentralNameLength = new DataView(badDescriptor.buffer).getUint16(badDescriptorCentralOffset + 28, true);
  const badDescriptorCompressedSize = new DataView(badDescriptor.buffer).getUint32(badDescriptorCentralOffset + 20, true);
  const badDescriptorOffset = 30 + badDescriptorNameLength + badDescriptorCompressedSize;
  new DataView(badDescriptor.buffer).setUint32(badDescriptorOffset + 4, 0x12345678, true);
  throwsCode(() => inspectZipCentralDirectory(badDescriptor.buffer), 'ZIP_DESCRIPTOR_MISMATCH', 'corrupted data descriptor is rejected');

  const multiEntry = makeZip([
    { name: 'one.txt', data: text.encode('one') },
    { name: 'two.txt', data: text.encode('two') },
    { name: 'nested/', directory: true },
  ]);
  const progress = [];
  const multiResult = await verifyZipArchiveIntegrity(multiEntry.buffer, 'cp437', undefined, (value) => progress.push(value));
  equal(multiResult.filesChecked, 2, 'multi-entry verifier counts files');
  equal(multiResult.directoriesChecked, 1, 'multi-entry verifier counts directories');
  equal(multiResult.uncompressedBytesChecked, 6, 'multi-entry verifier reports checked uncompressed bytes');
  equal(progress.length, 3, 'whole-archive progress is reported once per entry');
  pass(progress.every(Number.isFinite) && progress[0] > 0 && progress[0] < progress[1] && progress[1] < progress[2] && progress[2] === 100, 'whole-archive progress is finite, monotonic and ends at 100 percent');

  const directoryZip = makeZip([{ name: 'empty-folder/', directory: true }]);
  const [directoryEntry] = inspectZipCentralDirectory(directoryZip.buffer);
  equal((await extractZipEntryBounded(directoryZip.buffer, directoryEntry, 0)).byteLength, 0, 'valid empty directory extracts as an empty result');

  const headerMismatch = makeZip([{ name: 'header.txt' }]);
  new DataView(headerMismatch.buffer).setUint16(8, 8, true);
  throwsCode(() => inspectZipCentralDirectory(headerMismatch.buffer), 'ZIP_HEADER_MISMATCH', 'local/central method mismatch rejected');
  const centralRangeMismatch = makeZip([{ name: 'central-range.txt' }], { centralOffset: 1 });
  throwsCode(() => inspectZipCentralDirectory(centralRangeMismatch.buffer), 'ZIP_CENTRAL_RANGE', 'EOCD central-directory offset mismatch rejected');
  const localRange = makeZip([{ name: 'local-range.txt' }]);
  const localRangeView = new DataView(localRange.buffer);
  const localRangeCentralOffset = localRangeView.getUint32(localRange.buffer.byteLength - 6, true);
  localRangeView.setUint32(localRangeCentralOffset + 42, localRangeCentralOffset, true);
  throwsCode(() => inspectZipCentralDirectory(localRange.buffer), 'ZIP_LOCAL_RANGE', 'local record cannot point inside the central directory');
  const overlappingData = makeZip([{ name: 'overlapping-data.txt' }]);
  const overlapView = new DataView(overlappingData.buffer);
  const overlapCentralOffset = overlapView.getUint32(overlappingData.buffer.byteLength - 6, true);
  const overlapNameLength = overlapView.getUint16(26, true);
  const overlapDataOffset = 30 + overlapNameLength;
  const overlapSize = overlapCentralOffset - overlapDataOffset + 1;
  overlapView.setUint32(18, overlapSize, true);
  overlapView.setUint32(22, overlapSize, true);
  overlapView.setUint32(overlapCentralOffset + 20, overlapSize, true);
  overlapView.setUint32(overlapCentralOffset + 24, overlapSize, true);
  throwsCode(() => inspectZipCentralDirectory(overlappingData.buffer), 'ZIP_DATA_OVERLAP', 'entry data cannot overlap the central directory');

  const malformedCentralExtra = makeZip([{ name: 'bad-extra.txt', centralExtra: Uint8Array.from([1, 2, 3]) }]);
  throwsCode(() => inspectZipCentralDirectory(malformedCentralExtra.buffer), 'ZIP_TRUNCATED', 'truncated central extra field rejected');
  const malformedLocalExtra = makeZip([{ name: 'bad-local-extra.txt', localExtra: Uint8Array.from([1, 2, 3]) }]);
  throwsCode(() => inspectZipCentralDirectory(malformedLocalExtra.buffer), 'ZIP_TRUNCATED', 'truncated local extra field rejected');
  const harmlessExtra = extraField(0xcafe, Uint8Array.from([0x10, 0x20, 0x30]));
  const unknownExtraZip = makeZip([{
    name: 'future-extra.txt',
    data: text.encode('unknown extension is safely ignored'),
    localExtra: harmlessExtra,
    centralExtra: harmlessExtra,
  }]);
  const [unknownExtraEntry] = inspectZipCentralDirectory(unknownExtraZip.buffer);
  equal(new TextDecoder().decode(await extractZipEntryBounded(unknownExtraZip.buffer, unknownExtraEntry, 1024)),
    'unknown extension is safely ignored', 'well-formed unknown extra fields remain forward-compatible');

  const storedSizeMismatch = makeZip([{ name: 'dishonest-store.txt', data: text.encode('tiny'), declaredSize: 100 }]);
  throwsCode(() => inspectZipCentralDirectory(storedSizeMismatch.buffer), 'ZIP_STORED_SIZE', 'STORE size mismatch rejected during preflight');
  const longName = makeZip([{ name: 'x'.repeat(4097) }]);
  throwsCode(() => inspectZipCentralDirectory(longName.buffer), 'ZIP_NAME_LENGTH', 'oversized filename is rejected before decoding');
  const tooManyFiles = makeZip(Array.from({ length: 101 }, (_, index) => ({ name: `entry-${index}.txt` })));
  throwsCode(() => inspectZipCentralDirectory(tooManyFiles.buffer), 'ZIP_TOO_MANY_FILES', 'file count limit is enforced');
  const tooManyFolders = makeZip(Array.from({ length: 151 }, (_, index) => ({ name: `folder-${index}/`, directory: true })));
  throwsCode(() => inspectZipCentralDirectory(tooManyFolders.buffer), 'ZIP_TOO_MANY_DIRECTORIES', 'directory count limit is enforced');

  const tooLargeEntry = makeZip([{ name: 'too-large.bin', method: 8, data: text.encode('small'), declaredSize: 50 * 1024 * 1024 + 1 }]);
  throwsCode(() => inspectZipCentralDirectory(tooLargeEntry.buffer), 'ZIP_ENTRY_TOO_LARGE', 'declared uncompressed entry size limit enforced');

  const unixSymlink = makeZip([{ name: 'link', unixPlatform: true, externalAttributes: (0xa000 << 16) }]);
  throwsCode(() => inspectZipCentralDirectory(unixSymlink.buffer), 'ZIP_SYMLINK', 'Unix symbolic link entry rejected');
  const reparsePoint = makeZip([{ name: 'junction', externalAttributes: 0x0400 }]);
  throwsCode(() => inspectZipCentralDirectory(reparsePoint.buffer), 'ZIP_REPARSE_POINT', 'Windows reparse-point entry rejected');
  const specialFile = makeZip([{ name: 'device', unixPlatform: true, externalAttributes: (0x2000 << 16) }]);
  throwsCode(() => inspectZipCentralDirectory(specialFile.buffer), 'ZIP_SPECIAL_FILE', 'Unix special file entry rejected');

  await rejectsCode(extractZipEntryBounded(storedZip.buffer, {
    ...storedEntry, dataOffset: storedZip.buffer.byteLength + 1,
  }, 4096), 'ZIP_DATA_RANGE', 'forged metadata cannot read beyond archive bounds');
  await rejectsCode(extractZipEntryBounded(storedZip.buffer, storedEntry, -1), 'ZIP_ENTRY_LIMIT', 'negative extraction cap rejected');
  console.log(`ZIP processing regression: PASS (${checks} assertions; EOCD comments/descriptor collisions/STORE/DEFLATE/CP437/CP866/path/extras/ZIP64/encryption/volumes/CRC/counts/limits/symlinks/cancel; 1,024 mutations)`);
} finally {
  await rm(temporaryRoot, { recursive: true, force: true });
}
