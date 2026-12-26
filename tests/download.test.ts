import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../src/platform/native', () => ({
  isFileForgeDesktop: vi.fn(),
}));

import { isFileForgeDesktop } from '../src/platform/native';
import { downloadBlob } from '../src/core/download';

describe('Desktop output boundary', () => {
  beforeEach(() => {
    vi.mocked(isFileForgeDesktop).mockReturnValue(true);
  });

  it('rejects browser downloads in Tauri Desktop before creating a download URL', () => {
    const createObjectURL = vi.spyOn(URL, 'createObjectURL');

    expect(() => downloadBlob(new Blob(['protected output']), 'result.txt'))
      .toThrow('безопасного Output Broker');
    expect(createObjectURL).not.toHaveBeenCalled();
  });
});


describe('browser download filename boundary', () => {
  beforeEach(() => {
    vi.mocked(isFileForgeDesktop).mockReturnValue(false);
  });

  it('rejects Windows ADS, reserved device names, path syntax and invisible controls before creating a URL', () => {
    const createObjectURL = vi.spyOn(URL, 'createObjectURL');
    const unsafeNames = [
      'report.txt:secret',
      'CON.txt',
      'COM1.log',
      'COM¹.txt',
      'LPT9 .csv',
      '../escape.txt',
      'folder\\escape.txt',
      'report\u202Etxt.exe',
      'trailing-dot.',
      'trailing-space ',
      'decomposed-e\u0301.txt',
      'malformed-\uD800.txt',
      'control-\u0001.txt',
    ];

    for (const filename of unsafeNames) {
      expect(() => downloadBlob(new Blob(['x']), filename), filename)
        .toThrow('Имя результата не прошло проверку безопасности');
    }
    expect(createObjectURL).not.toHaveBeenCalled();
  });

  it('rejects a non-Blob payload before creating a URL', () => {
    const createObjectURL = vi.spyOn(URL, 'createObjectURL');
    expect(() => downloadBlob({} as Blob, 'result.txt')).toThrow('Результат не является корректным файлом.');
    expect(createObjectURL).not.toHaveBeenCalled();
  });
});
