/** Explicit legacy-codepage decoding. No heuristic charset guessing is used. */
export const TEXT_SOURCE_ENCODINGS = [
  'utf-8',
  'windows-1251',
  'koi8-r',
  'ibm866',
] as const;

export type TextSourceEncoding = typeof TEXT_SOURCE_ENCODINGS[number];
export type NewlineMode = 'preserve' | 'lf' | 'crlf';

export interface TextDecodeOptions {
  encoding: TextSourceEncoding;
  newlineMode: NewlineMode;
}

export const DEFAULT_TEXT_DECODE_OPTIONS: Readonly<TextDecodeOptions> = Object.freeze({
  encoding: 'utf-8',
  newlineMode: 'preserve',
});

function isTextSourceEncoding(value: unknown): value is TextSourceEncoding {
  return typeof value === 'string' && (TEXT_SOURCE_ENCODINGS as readonly string[]).includes(value);
}

function isNewlineMode(value: unknown): value is NewlineMode {
  return value === 'preserve' || value === 'lf' || value === 'crlf';
}

export function validateTextDecodeOptions(value: unknown): TextDecodeOptions {
  if (!value || typeof value !== 'object') throw new TypeError('Text decode options are required.');
  const candidate = value as Record<string, unknown>;
  if (!isTextSourceEncoding(candidate['encoding']) || !isNewlineMode(candidate['newlineMode'])) {
    throw new TypeError('Unsupported text encoding or newline mode.');
  }
  return { encoding: candidate['encoding'], newlineMode: candidate['newlineMode'] };
}

export function normalizeNewlines(text: string, mode: NewlineMode): string {
  // Keep the exported boundary safe for JavaScript callers as well as typed
  // callers. An unknown mode must never silently become LF normalization.
  if (typeof text !== 'string') throw new TypeError('Text content must be a string.');
  if (!isNewlineMode(mode)) throw new TypeError('Unsupported newline normalization mode.');
  if (mode === 'preserve') return text;
  const normalized = text.replace(/\r\n|\r|\n/g, '\n');
  return mode === 'crlf' ? normalized.replace(/\n/g, '\r\n') : normalized;
}

export function decodeTextBytes(bytes: ArrayBuffer | Uint8Array, options: TextDecodeOptions): string {
  const validated = validateTextDecodeOptions(options);
  const decoder = new TextDecoder(validated.encoding, { fatal: true, ignoreBOM: true });
  return normalizeNewlines(decoder.decode(bytes), validated.newlineMode);
}
