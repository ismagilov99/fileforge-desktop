import { describe, expect, it } from 'vitest';
import { normalizeWorkerProgress } from '../src/core/worker-client';

describe('worker progress contract', () => {
  it('preserves finite percentages inside the documented range', () => {
    expect(normalizeWorkerProgress(0)).toEqual({ percent: 0 });
    expect(normalizeWorkerProgress(42.5)).toEqual({ percent: 42.5 });
    expect(normalizeWorkerProgress(100)).toEqual({ percent: 100 });
  });

  it('clamps underflow and overflow without allowing a false value above completion', () => {
    expect(normalizeWorkerProgress(-1)).toEqual({ percent: 0 });
    expect(normalizeWorkerProgress(101)).toEqual({ percent: 100 });
    expect(normalizeWorkerProgress(Number.MAX_VALUE)).toEqual({ percent: 100 });
  });

  it('maps malformed or non-numeric worker payloads to unknown progress at zero', () => {
    for (const value of [undefined, null, NaN, Infinity, -Infinity, '50', {}, true]) {
      expect(normalizeWorkerProgress(value)).toEqual({ percent: 0 });
    }
  });
});
