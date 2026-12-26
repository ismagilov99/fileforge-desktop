import { describe, expect, it } from 'vitest';
import {
  assertUniqueSelectionSequences,
  compareSelectionSequence,
  MAX_SELECTION_BATCH_SIZE,
  MAX_SELECTION_SEQUENCE,
  parseSelectionSequence,
  SELECTION_SEQUENCE_STORAGE_KEY,
  SelectionSequencer,
  type SequenceStorage,
  type SequenceLockManager,
} from '../src/core/selection-order';

class MemorySequenceStorage implements SequenceStorage {
  readonly values = new Map<string, string>();
  failWrites = false;

  getItem(key: string): string | null {
    return this.values.get(key) ?? null;
  }

  setItem(key: string, value: string): void {
    if (this.failWrites) throw new Error('storage unavailable');
    this.values.set(key, value);
  }
}

class SerialSequenceLockManager implements SequenceLockManager {
  #tail: Promise<void> = Promise.resolve();

  request<T>(_name: string, callback: () => T | PromiseLike<T>): Promise<T> {
    const result = this.#tail.then(callback);
    this.#tail = result.then(() => undefined, () => undefined);
    return result;
  }
}


describe('stable selection sequence', () => {
  it('assigns one monotonically increasing sequence across files and folders in memory-only mode', () => {
    const order = new SelectionSequencer(null, null);
    const fileA = order.next();
    const fileB = order.next();
    const folderA = order.next();
    const fileC = order.next();

    expect([fileA, fileB, folderA, fileC]).toEqual(['1', '2', '3', '4']);
    expect(compareSelectionSequence(fileC, folderA)).toBeGreaterThan(0);
  });

  it('does not reuse values after an item is removed', () => {
    const order = new SelectionSequencer(null, null);
    expect(order.next()).toBe('1');
    expect(order.next()).toBe('2');
    // Deletion is deliberately outside the allocator: it cannot roll back.
    expect(order.next()).toBe('3');
  });

  it('restores the next value from persistent storage after a reload', async () => {
    const storage = new MemorySequenceStorage();
    const locks = new SerialSequenceLockManager();
    const firstSession = new SelectionSequencer(storage, locks);
    expect(firstSession.isPersistent).toBe(true);
    expect(await firstSession.nextAsync()).toBe('1');
    expect(await firstSession.nextAsync()).toBe('2');
    expect(storage.getItem(SELECTION_SEQUENCE_STORAGE_KEY)).toBe('3');

    const reloadedSession = new SelectionSequencer(storage, locks);
    expect(reloadedSession.peekNext()).toBe('3');
    expect(await reloadedSession.nextAsync()).toBe('3');
  });

  it('reserves contiguous ranges atomically across concurrent contexts', async () => {
    const storage = new MemorySequenceStorage();
    const locks = new SerialSequenceLockManager();
    const firstContext = new SelectionSequencer(storage, locks);
    const secondContext = new SelectionSequencer(storage, locks);

    expect(firstContext.isAtomicAcrossContexts).toBe(true);
    const [first, second] = await Promise.all([
      firstContext.nextManyAsync(3),
      secondContext.nextManyAsync(2),
    ]);
    expect(first).toEqual(['1', '2', '3']);
    expect(second).toEqual(['4', '5']);
    expect(storage.getItem(SELECTION_SEQUENCE_STORAGE_KEY)).toBe('6');
  });

  it('reserves an entire add-event batch before slower preparation can finish', async () => {
    const storage = new MemorySequenceStorage();
    const locks = new SerialSequenceLockManager();
    const firstContext = new SelectionSequencer(storage, locks);
    const secondContext = new SelectionSequencer(storage, locks);
    const firstBatchReservation = firstContext.nextManyAsync(2);
    const secondBatchReservation = secondContext.nextManyAsync(1);
    const [firstBatch, secondBatch] = await Promise.all([firstBatchReservation, secondBatchReservation]);
    expect(firstBatch).toEqual(['1', '2']);
    expect(secondBatch).toEqual(['3']);
  });

  it('does not return an order value when the persistence write fails', async () => {
    const storage = new MemorySequenceStorage();
    const locks = new SerialSequenceLockManager();
    const order = new SelectionSequencer(storage, locks);
    storage.failWrites = true;

    await expect(order.nextAsync()).rejects.toThrow('storage unavailable');
    storage.failWrites = false;
    expect(await order.nextAsync()).toBe('1');
  });

  it('rejects synchronous mutation when persistence is active', async () => {
    const storage = new MemorySequenceStorage();
    const order = new SelectionSequencer(storage, new SerialSequenceLockManager());
    expect(() => order.next()).toThrow(/must use nextManyAsync/i);
    expect(() => order.observe('120')).toThrow(/must use observeAsync/i);
    expect(await order.nextAsync()).toBe('1');
  });

  it('fails closed when a batch reservation exceeds the configured workflow ceiling', async () => {
    const storage = new MemorySequenceStorage();
    const order = new SelectionSequencer(storage, new SerialSequenceLockManager());
    await expect(order.nextManyAsync(MAX_SELECTION_BATCH_SIZE + 1)).rejects.toThrow(/between 0 and/i);
    expect(storage.getItem(SELECTION_SEQUENCE_STORAGE_KEY)).toBeNull();
  });

  it('reserves the maximum directory-tree event batch atomically', async () => {
    const storage = new MemorySequenceStorage();
    const order = new SelectionSequencer(storage, new SerialSequenceLockManager());
    const batch = await order.nextManyAsync(MAX_SELECTION_BATCH_SIZE);
    expect(batch).toHaveLength(300);
    expect(batch[0]).toBe('1');
    expect(batch.at(-1)).toBe('300');
    expect(storage.getItem(SELECTION_SEQUENCE_STORAGE_KEY)).toBe('301');
  });

  it('returns an empty reservation without modifying persistent state', async () => {
    const storage = new MemorySequenceStorage();
    const order = new SelectionSequencer(storage, new SerialSequenceLockManager());
    expect(await order.nextManyAsync(0)).toEqual([]);
    expect(storage.getItem(SELECTION_SEQUENCE_STORAGE_KEY)).toBeNull();
  });

  it('fails closed when a batch reservation cannot fit in the signed 64-bit range', async () => {
    const storage = new MemorySequenceStorage();
    const locks = new SerialSequenceLockManager();
    const order = new SelectionSequencer(storage, locks);
    await order.observeAsync(MAX_SELECTION_SEQUENCE.toString());
    await expect(order.nextManyAsync(2)).rejects.toThrow(/exceed/i);
  });

  it('fails closed when the persisted cursor is malformed without crashing sequencer construction', async () => {
    const storage = new MemorySequenceStorage();
    storage.values.set(SELECTION_SEQUENCE_STORAGE_KEY, '0007');
    const order = new SelectionSequencer(storage, new SerialSequenceLockManager());
    expect(() => order.peekNext()).toThrow(/malformed/i);
    await expect(order.nextAsync()).rejects.toThrow(/malformed/i);
  });

  it('fails closed when browser storage cannot be read at startup', async () => {
    const inaccessibleStorage: SequenceStorage = {
      getItem: () => { throw new Error('storage access denied'); },
      setItem: () => undefined,
    };
    const order = new SelectionSequencer(inaccessibleStorage, new SerialSequenceLockManager());
    await expect(order.nextAsync()).rejects.toThrow(/storage access denied/i);
  });

  it('refuses shared-storage batch allocation when Web Locks are unavailable', async () => {
    const order = new SelectionSequencer(new MemorySequenceStorage(), null);
    expect(order.isAtomicAcrossContexts).toBe(false);
    await expect(order.nextManyAsync(1)).rejects.toThrow(/Web Locks API is not supported/i);
  });

  it('fails closed if the persisted cursor is removed or rolled back', async () => {
    const storage = new MemorySequenceStorage();
    const order = new SelectionSequencer(storage, new SerialSequenceLockManager());
    expect(await order.nextAsync()).toBe('1');
    storage.values.delete(SELECTION_SEQUENCE_STORAGE_KEY);
    await expect(order.nextAsync()).rejects.toThrow(/disappeared/i);

    storage.values.set(SELECTION_SEQUENCE_STORAGE_KEY, '1');
    expect(() => order.peekNext()).toThrow(/backwards/i);
  });

  it('can resume after observing persisted values without moving backwards', async () => {
    const storage = new MemorySequenceStorage();
    const locks = new SerialSequenceLockManager();
    const order = new SelectionSequencer(storage, locks);
    await order.observeAsync('120');
    expect(await order.nextAsync()).toBe('121');
    await order.observeAsync('3');
    expect(await order.nextAsync()).toBe('122');
  });

  it('rejects non-canonical, zero, negative and out-of-range values', () => {
    for (const invalid of ['', '0', '01', '-1', '+1', '1.0', '9'.repeat(20), null, 1]) {
      expect(() => parseSelectionSequence(invalid)).toThrow();
    }
    expect(parseSelectionSequence(MAX_SELECTION_SEQUENCE.toString())).toBe(MAX_SELECTION_SEQUENCE);
  });

  it('rejects duplicate event sequence values', () => {
    expect(() => assertUniqueSelectionSequences(['1', '2', '1'])).toThrow(/duplicate/i);
    expect(() => assertUniqueSelectionSequences(['1', '2', '3'])).not.toThrow();
  });

  it('fails closed rather than wrapping at the signed 64-bit ceiling', async () => {
    const order = new SelectionSequencer(null, null);
    order.observe(MAX_SELECTION_SEQUENCE.toString());
    await expect(order.nextManyAsync(1)).rejects.toThrow(/exhausted/i);
  });
});
