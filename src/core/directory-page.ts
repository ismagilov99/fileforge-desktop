export interface DirectoryPageEntry {
  sequence: string;
  parentSequence: string;
  displayName: string;
  kind: 'directory' | 'file';
  sizeBytes: string;
}

const MAX_SQLITE_I64 = 9_223_372_036_854_775_807n;

function parsePositiveI64(value: unknown, label: string): bigint {
  if (typeof value !== 'string' || !/^[1-9][0-9]{0,18}$/.test(value)) {
    throw new TypeError(`${label} must be a positive decimal SQLite i64 string.`);
  }
  const parsed = BigInt(value);
  if (parsed > MAX_SQLITE_I64) throw new RangeError(`${label} exceeds the SQLite i64 range.`);
  return parsed;
}

function parseNonNegativeI64(value: unknown, label: string): bigint {
  if (typeof value !== 'string' || !/^(0|[1-9][0-9]{0,18})$/.test(value)) {
    throw new TypeError(`${label} must be a non-negative decimal SQLite i64 string.`);
  }
  const parsed = BigInt(value);
  if (parsed > MAX_SQLITE_I64) throw new RangeError(`${label} exceeds the SQLite i64 range.`);
  return parsed;
}

/** Validate an untrusted IPC page before the UI uses it to build a hierarchy. */
export function validateDirectoryPage(
  entries: readonly DirectoryPageEntry[],
  afterSequence: string,
  nextAfterSequence: string,
  hasMore: boolean,
  maxEntries = 100,
): void {
  if (!Array.isArray(entries) || !Number.isSafeInteger(maxEntries) || maxEntries < 1 || entries.length > maxEntries) {
    throw new RangeError('Directory page exceeds its requested item limit.');
  }
  let previous = parsePositiveI64(afterSequence, 'afterSequence');
  for (const [index, entry] of entries.entries()) {
    if (!entry || (entry.kind !== 'file' && entry.kind !== 'directory')) {
      throw new TypeError(`Directory entry ${index} has an invalid kind.`);
    }
    const sequence = parsePositiveI64(entry.sequence, `entry[${index}].sequence`);
    const parentSequence = parsePositiveI64(entry.parentSequence, `entry[${index}].parentSequence`);
    parseNonNegativeI64(entry.sizeBytes, `entry[${index}].sizeBytes`);
    if (sequence <= previous) throw new Error('Directory page sequence is not strictly increasing.');
    if (parentSequence >= sequence) throw new Error('Directory entry parent must precede its child.');
    if (typeof entry.displayName !== 'string' || !entry.displayName || entry.displayName.length > 32_767
      || /[\/\\\u0000-\u001f\u007f]/.test(entry.displayName)) {
      throw new TypeError(`Directory entry ${index} contains an invalid display component.`);
    }
    previous = sequence;
  }
  const next = parsePositiveI64(nextAfterSequence, 'nextAfterSequence');
  if (entries.length > 0 && next !== previous) {
    throw new Error('Directory pagination cursor does not match the final sequence.');
  }
  if (hasMore && entries.length === 0) {
    throw new Error('Directory page claims more data without advancing the cursor.');
  }
  if (next < parsePositiveI64(afterSequence, 'afterSequence')) {
    throw new Error('Directory pagination cursor moved backwards.');
  }
}
