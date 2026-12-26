import { prepareMergeBatch } from '../engines/merge';
import type { ZipLegacyNameEncoding } from '../core/zip-security';
import type { MergePreparationResult } from '../engines/merge';
import { DEFAULT_TEXT_DECODE_OPTIONS, type TextDecodeOptions } from '../core/text-decoding';

interface PrepareRequest {
  id: string;
  type: 'prepare';
  files: File[];
  decodeOptions?: TextDecodeOptions;
  zipLegacyNameEncoding?: ZipLegacyNameEncoding;
  selectionSequenceBases?: string[];
}
interface CancelRequest { id: string; type: 'cancel' }
type Request = PrepareRequest | CancelRequest;

const controllers = new Map<string, AbortController>();
const workerScope = self as unknown as {
  postMessage(message: unknown): void;
  addEventListener(type: 'message', listener: (event: MessageEvent<Request>) => void): void;
};

workerScope.addEventListener('message', (event: MessageEvent<Request>) => {
  const request = event.data;
  if (request.type === 'cancel') {
    controllers.get(request.id)?.abort();
    return;
  }

  const controller = new AbortController();
  controllers.set(request.id, controller);
  void prepareMergeBatch(
    request.files,
    controller.signal,
    request.decodeOptions ?? DEFAULT_TEXT_DECODE_OPTIONS,
    request.zipLegacyNameEncoding ?? 'cp437',
    request.selectionSequenceBases,
  ).then((result: MergePreparationResult) => {
    if (controller.signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
    workerScope.postMessage({ id: request.id, type: 'complete', result });
  }).catch((error: unknown) => {
    const aborted = error instanceof DOMException && error.name === 'AbortError';
    workerScope.postMessage({
      id: request.id,
      type: aborted ? 'cancelled' : 'failure',
      message: error instanceof Error ? error.message : 'Не удалось проверить файлы.',
    });
  }).finally(() => controllers.delete(request.id));
});
