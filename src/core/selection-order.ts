/**
 * Monotonic selection ordering shared by files and folders.
 *
 * The decimal-string wire format intentionally avoids JavaScript Number
 * precision loss and can be passed through structured-clone worker messages.
 * The upper bound is SQLite's signed 64-bit INTEGER maximum so this sequence
 * can later be persisted without changing its representation.
 *
 * `nextManyAsync()` reserves a bounded batch at the moment the UI accepts the
 * user's selection. Persistent storage requires Web Locks for every mutation;
 * when locks are unavailable, persistent allocation fails closed. Gaps are
 * allowed; reuse is not.
 */
export const MAX_SELECTION_SEQUENCE = 9_223_372_036_854_775_807n;
const MAX_PERSISTED_CURSOR = MAX_SELECTION_SEQUENCE + 1n;
const CANONICAL_POSITIVE_DECIMAL = /^[1-9][0-9]{0,18}$/;
const CANONICAL_CURSOR_DECIMAL = /^(?:[1-9][0-9]{0,18}|9223372036854775808)$/;
export const SELECTION_SEQUENCE_STORAGE_KEY = 'fileforge.selection.sequence.v1';
export const SELECTION_SEQUENCE_LOCK_NAME = 'fileforge.selection.sequence.lock.v1';
/** Maximum events in a directory batch: 150 files plus 150 directories. */
export const MAX_SELECTION_BATCH_SIZE = 300;

export interface SequenceStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** Small abstraction makes the cross-context critical section unit-testable. */
export interface SequenceLockManager {
  request<T>(name: string, callback: () => T | PromiseLike<T>): Promise<T>;
}

function defaultSequenceStorage(): SequenceStorage | undefined {
  // Access to localStorage itself can throw in sandboxed/blocked contexts.
  try {
    if (typeof globalThis.localStorage === 'undefined') return undefined;
    return globalThis.localStorage;
  } catch {
    return undefined;
  }
}

function defaultSequenceLockManager(): SequenceLockManager | undefined {
  try {
    if (typeof navigator === 'undefined' || !navigator.locks) return undefined;
    return {
      request: <T>(name: string, callback: () => T | PromiseLike<T>) =>
        navigator.locks.request(name, { mode: 'exclusive' }, () => callback()),
    };
  } catch {
    return undefined;
  }
}

function parseStoredCursor(value: string): bigint {
  if (!CANONICAL_CURSOR_DECIMAL.test(value)) {
    throw new TypeError('Persisted selection cursor is malformed; refusing to reset and reuse order values.');
  }
  const parsed = BigInt(value);
  if (parsed < 1n || parsed > MAX_PERSISTED_CURSOR) {
    throw new RangeError('Persisted selection cursor is outside the supported range.');
  }
  return parsed;
}

export class SelectionSequencer {
  #next = 1n;
  readonly #storage: SequenceStorage | undefined;
  readonly #lockManager: SequenceLockManager | undefined;
  #initializationError: Error | undefined;

  constructor(
    storage: SequenceStorage | null = defaultSequenceStorage() ?? null,
    lockManager: SequenceLockManager | null = defaultSequenceLockManager() ?? null,
  ) {
    // `null` is an explicit test/integration override; `undefined` activates
    // the default expression so tests can disable browser APIs deterministically.
    this.#storage = storage ?? undefined;
    this.#lockManager = lockManager ?? undefined;
    if (!this.#storage) return;

    try {
      const persisted = this.#storage.getItem(SELECTION_SEQUENCE_STORAGE_KEY);
      if (persisted !== null) this.#next = parseStoredCursor(persisted);
    } catch (error) {
      // Do not crash application startup when browser storage is blocked or
      // corrupt. The allocator remains unusable and every later reservation
      // fails closed with the original initialization error.
      this.#initializationError = error instanceof Error
        ? error
        : new Error('Persistent selection storage could not be initialized.');
    }
  }

  /** True when the sequence cursor survives application reloads. */
  get isPersistent(): boolean {
    return this.#storage !== undefined;
  }

  /** True when reservations can be serialized across same-origin windows. */
  get isAtomicAcrossContexts(): boolean {
    return this.#storage !== undefined && this.#lockManager !== undefined;
  }

  /**
   * Synchronous allocation is intentionally limited to an in-memory allocator.
   * Persistent cursors must use `nextManyAsync()` so the storage read/modify/write
   * is protected by Web Locks. This prevents a future caller from accidentally
   * reintroducing a cross-context duplicate sequence race.
   */
  next(): string {
    this.#assertInitialized();
    if (this.#storage) {
      throw new Error('Persistent selection ordering must use nextManyAsync(); synchronous allocation is not safe across contexts.');
    }
    return this.#reserveMany(1)[0]!;
  }

  /**
   * Atomically reserves a contiguous sequence range. Web Locks serialize the
   * localStorage transaction across same-origin WebViews/tabs. If persistent
   * storage exists but Web Locks is unavailable, the operation fails closed;
   * it never falls back to a racy read/modify/write. Without persistent storage,
   * the allocator is explicitly scoped to this in-memory instance.
   */
  async nextManyAsync(count: number): Promise<string[]> {
    this.#assertInitialized();
    if (!Number.isSafeInteger(count) || count < 0 || count > MAX_SELECTION_BATCH_SIZE) {
      throw new RangeError(`Selection sequence reservation count must be between 0 and ${MAX_SELECTION_BATCH_SIZE}.`);
    }
    if (count === 0) return [];

    const reserve = (): string[] => {
      this.#refreshFromStorage();
      return this.#reserveMany(count);
    };

    if (this.#storage && this.#lockManager) {
      return this.#lockManager.request(SELECTION_SEQUENCE_LOCK_NAME, reserve);
    }
    if (this.#storage) {
      throw new Error('Safe multi-context selection ordering is unavailable because the Web Locks API is not supported.');
    }
    return reserve();
  }

  async nextAsync(): Promise<string> {
    return (await this.nextManyAsync(1))[0]!;
  }

  /**
   * Advance a persistent cursor past a historical value under the same lock
   * used by new reservations. Values lower than the current cursor are safe
   * no-ops; malformed, zero, non-canonical and overflowing values are rejected.
   */
  async observeAsync(value: string): Promise<void> {
    this.#assertInitialized();
    const parsed = parseSelectionSequence(value);
    const observe = (): void => {
      this.#refreshFromStorage();
      if (parsed >= this.#next) {
        const nextCursor = parsed + 1n;
        this.#persistCursor(nextCursor);
        this.#next = nextCursor;
      }
    };
    if (this.#storage && this.#lockManager) {
      await this.#lockManager.request(SELECTION_SEQUENCE_LOCK_NAME, observe);
      return;
    }
    if (this.#storage) {
      throw new Error('Safe persistent sequence observation is unavailable because the Web Locks API is not supported.');
    }
    observe();
  }

  /** Synchronous observation is reserved for ephemeral, single-instance use. */
  observe(value: string): void {
    this.#assertInitialized();
    if (this.#storage) {
      throw new Error('Persistent selection ordering must use observeAsync(); synchronous observation is not safe across contexts.');
    }
    const parsed = parseSelectionSequence(value);
    if (parsed >= this.#next) this.#next = parsed + 1n;
  }

  peekNext(): string {
    this.#assertInitialized();
    this.#refreshFromStorage();
    if (this.#next > MAX_SELECTION_SEQUENCE) {
      throw new RangeError('Selection sequence is exhausted.');
    }
    return this.#next.toString(10);
  }

  #reserveMany(count: number): string[] {
    if (count > MAX_SELECTION_BATCH_SIZE) {
      throw new RangeError(`Selection sequence reservation cannot exceed ${MAX_SELECTION_BATCH_SIZE} items.`);
    }
    if (this.#next > MAX_SELECTION_SEQUENCE) {
      throw new RangeError('Selection sequence is exhausted; refusing to wrap or reuse an order value.');
    }
    const countBig = BigInt(count);
    const lastValue = this.#next + countBig - 1n;
    if (lastValue > MAX_SELECTION_SEQUENCE) {
      throw new RangeError('Selection sequence reservation would exceed the signed 64-bit persistence range.');
    }
    const nextCursor = this.#next + countBig;
    const first = this.#next;
    // Allocate the bounded result before persisting, so an allocation failure
    // cannot consume a durable range that the caller never receives.
    const values = Array.from({ length: count }, (_, index) => (first + BigInt(index)).toString(10));
    this.#persistCursor(nextCursor);
    this.#next = nextCursor;
    return values;
  }

  #assertInitialized(): void {
    if (this.#initializationError) {
      throw new Error(`Selection ordering is unavailable: ${this.#initializationError.message}`, { cause: this.#initializationError });
    }
  }

  #refreshFromStorage(): void {
    if (!this.#storage) return;
    const persisted = this.#storage.getItem(SELECTION_SEQUENCE_STORAGE_KEY);
    if (persisted === null) {
      if (this.#next !== 1n) {
        throw new Error('Persisted selection cursor disappeared; refusing to reuse previously reserved order values.');
      }
      return;
    }
    const cursor = parseStoredCursor(persisted);
    if (cursor < this.#next) {
      throw new Error('Persisted selection cursor moved backwards; refusing to reuse order values.');
    }
    if (cursor > this.#next) this.#next = cursor;
  }

  #persistCursor(cursor: bigint): void {
    if (!this.#storage) return;
    if (cursor < 1n || cursor > MAX_PERSISTED_CURSOR) {
      throw new RangeError('Selection cursor is outside the supported persistence range.');
    }
    // Storage exceptions are intentionally propagated. Falling back to an
    // in-memory cursor would silently violate the no-reuse guarantee.
    this.#storage.setItem(SELECTION_SEQUENCE_STORAGE_KEY, cursor.toString(10));
  }
}

export function parseSelectionSequence(value: unknown): bigint {
  if (typeof value !== 'string' || !CANONICAL_POSITIVE_DECIMAL.test(value)) {
    throw new TypeError('Selection sequence must be a canonical positive decimal string.');
  }
  const parsed = BigInt(value);
  if (parsed > MAX_SELECTION_SEQUENCE) {
    throw new RangeError('Selection sequence exceeds the signed 64-bit persistence range.');
  }
  return parsed;
}

export function compareSelectionSequence(left: string, right: string): number {
  const a = parseSelectionSequence(left);
  const b = parseSelectionSequence(right);
  return a < b ? -1 : a > b ? 1 : 0;
}

export function assertUniqueSelectionSequences(values: readonly string[]): void {
  const seen = new Set<string>();
  for (const value of values) {
    parseSelectionSequence(value);
    if (seen.has(value)) throw new Error(`Duplicate selection sequence: ${value}`);
    seen.add(value);
  }
}
