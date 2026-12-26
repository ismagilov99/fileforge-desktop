import { describe, expect, it } from 'vitest';
import { calculateCrc32, Crc32Accumulator } from '../src/core/crc32';

describe('incremental CRC32', () => {
  it('matches the standard CRC-32 check value', () => {
    expect(calculateCrc32(new TextEncoder().encode('123456789'))).toBe(0xcbf43926);
  });

  it('matches one-shot CRC when updated over different chunk boundaries', () => {
    const bytes = new TextEncoder().encode('incremental crc across multiple boundaries');
    const accumulator = new Crc32Accumulator();
    accumulator.update(bytes.subarray(0, 7));
    accumulator.update(bytes.subarray(7, 18));
    accumulator.update(bytes.subarray(18));
    expect(accumulator.digest()).toBe(calculateCrc32(bytes));
    expect(accumulator.digest()).toBe(calculateCrc32(bytes));
  });

  it('rejects writes after finalization', () => {
    const accumulator = new Crc32Accumulator();
    accumulator.digest();
    expect(() => accumulator.update(new Uint8Array([1]))).toThrow(/finalized/i);
  });
  it('matches standard CRC-32 check values for empty and canonical test vectors', () => {
    expect(calculateCrc32(new Uint8Array())).toBe(0x00000000);
    expect(calculateCrc32(new TextEncoder().encode('123456789'))).toBe(0xcbf43926);
    expect(calculateCrc32(new TextEncoder().encode('The quick brown fox jumps over the lazy dog'))).toBe(0x414fa339);
  });

  it('handles subarray offsets and deterministic chunk boundaries', () => {
    const payload = new TextEncoder().encode('FileForge ZIP integrity '.repeat(4096));
    const backing = new Uint8Array(payload.length + 8);
    backing.set(payload, 4);
    const view = backing.subarray(4, 4 + payload.length);
    const expected = 0x76caf9d3; // zlib.crc32 over the fixed UTF-8 test payload.
    const accumulator = new Crc32Accumulator();
    for (let offset = 0; offset < view.length; offset += 997) {
      accumulator.update(view.subarray(offset, Math.min(offset + 997, view.length)));
    }
    expect(calculateCrc32(payload)).toBe(expected);
    expect(accumulator.digest()).toBe(expected);
  });

});
