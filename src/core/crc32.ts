/** Small shared CRC-32 implementation used for PNG IHDR and ZIP integrity checks. */
const CRC32_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let number = 0; number < 256; number += 1) {
    let value = number;
    for (let bit = 0; bit < 8; bit += 1) {
      value = (value & 1) ? (0xedb88320 ^ (value >>> 1)) : (value >>> 1);
    }
    table[number] = value >>> 0;
  }
  return table;
})();

/** Incremental CRC-32 accumulator; supports bounded-memory streaming verification. */
export class Crc32Accumulator {
  #crc = 0xffffffff;
  #finalized = false;
  #result = 0;

  update(data: Uint8Array): this {
    if (this.#finalized) throw new Error('CRC32 accumulator is already finalized.');
    for (const byte of data) this.#crc = CRC32_TABLE[(this.#crc ^ byte) & 0xff]! ^ (this.#crc >>> 8);
    return this;
  }

  digest(): number {
    if (!this.#finalized) {
      this.#result = (this.#crc ^ 0xffffffff) >>> 0;
      this.#finalized = true;
    }
    return this.#result;
  }
}

export function calculateCrc32(data: Uint8Array): number {
  return new Crc32Accumulator().update(data).digest();
}
