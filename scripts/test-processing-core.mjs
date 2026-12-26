import assert from 'node:assert/strict';
import { decodeTextBytes, normalizeNewlines, validateTextDecodeOptions } from '../src/core/text-decoding.ts';
import { Crc32Accumulator, calculateCrc32 } from '../src/core/crc32.ts';

let checks = 0;
function equal(actual, expected, message) {
  assert.equal(actual, expected, message);
  checks += 1;
}
function throws(callback, pattern, message) {
  assert.throws(callback, pattern, message);
  checks += 1;
}

// Fixed independently encoded Cyrillic vectors. No automatic charset detection
// is involved: each byte sequence is decoded only with its selected code page.
const legacyVectors = [
  { encoding: 'windows-1251', bytes: [0xcf, 0xf0, 0xe8, 0xe2, 0xe5, 0xf2] },
  { encoding: 'koi8-r', bytes: [0xf0, 0xd2, 0xc9, 0xd7, 0xc5, 0xd4] },
  { encoding: 'ibm866', bytes: [0x8f, 0xe0, 0xa8, 0xa2, 0xa5, 0xe2] },
];
for (const vector of legacyVectors) {
  equal(
    decodeTextBytes(Uint8Array.from(vector.bytes), { encoding: vector.encoding, newlineMode: 'preserve' }),
    'Привет',
    `${vector.encoding} golden vector`,
  );
}

const utf8BOM = Uint8Array.from([0xef, 0xbb, 0xbf, 0xd0, 0x9f, 0xd1, 0x80, 0x0d, 0x0a]);
equal(decodeTextBytes(utf8BOM, { encoding: 'utf-8', newlineMode: 'preserve' }), '\uFEFFПр\r\n', 'UTF-8 BOM and original line endings are preserved');

const backing = Uint8Array.from([0x00, 0xcf, 0xf0, 0xe8, 0xe2, 0xe5, 0xf2, 0xff]);
equal(
  decodeTextBytes(backing.subarray(1, 7), { encoding: 'windows-1251', newlineMode: 'preserve' }),
  'Привет',
  'Uint8Array view byteOffset/byteLength are respected',
);

equal(normalizeNewlines('a\r\nb\rc\n', 'preserve'), 'a\r\nb\rc\n', 'preserve newline mode');
equal(normalizeNewlines('a\r\nb\rc\n', 'lf'), 'a\nb\nc\n', 'LF newline mode');
equal(normalizeNewlines('a\r\nb\rc\n', 'crlf'), 'a\r\nb\r\nc\r\n', 'CRLF newline mode');
equal(normalizeNewlines('', 'lf'), '', 'empty text normalization');

throws(
  () => decodeTextBytes(Uint8Array.from([0xc3, 0x28]), { encoding: 'utf-8', newlineMode: 'preserve' }),
  /encoded data was not valid|encoding/i,
  'malformed UTF-8 is rejected in fatal mode',
);
throws(() => validateTextDecodeOptions(null), /options are required/i, 'null options rejected');
throws(() => validateTextDecodeOptions({ encoding: 'utf8', newlineMode: 'lf' }), /unsupported text encoding/i, 'unknown encoding alias rejected');
throws(() => validateTextDecodeOptions({ encoding: 'utf-8', newlineMode: 'native' }), /unsupported text encoding/i, 'unknown newline policy rejected');
throws(() => normalizeNewlines('a\nb', 'unknown'), /unsupported newline/i, 'runtime newline mode guard');
throws(() => normalizeNewlines(42, 'lf'), /must be a string/i, 'runtime text type guard');

// Standard CRC-32 check values (IEEE polynomial, reflected representation).
equal(calculateCrc32(new Uint8Array()), 0x00000000, 'empty CRC-32 vector');
equal(calculateCrc32(new TextEncoder().encode('123456789')), 0xcbf43926, 'canonical CRC-32 vector');
equal(calculateCrc32(new TextEncoder().encode('The quick brown fox jumps over the lazy dog')), 0x414fa339, 'text CRC-32 vector');

const payload = new TextEncoder().encode('FileForge ZIP integrity '.repeat(4096));
const expectedPayloadCrc = 0x76caf9d3;
equal(calculateCrc32(payload), expectedPayloadCrc, 'independent fixed payload CRC-32 vector');
const backingPayload = new Uint8Array(payload.byteLength + 8);
backingPayload.set(payload, 4);
const view = backingPayload.subarray(4, 4 + payload.byteLength);
const accumulator = new Crc32Accumulator();
for (let offset = 0; offset < view.byteLength; offset += 997) {
  accumulator.update(view.subarray(offset, Math.min(offset + 997, view.byteLength)));
}
equal(accumulator.digest(), expectedPayloadCrc, 'incremental CRC across uneven chunks and subarray offsets');
equal(accumulator.digest(), expectedPayloadCrc, 'digest is stable when requested more than once');
throws(() => accumulator.update(new Uint8Array([0x01])), /already finalized/i, 'writes after digest are rejected');

console.log(`processing-core regression: PASS (${checks} assertions; 3 legacy code pages, UTF-8/BOM/newlines, CRC-32)`);
