import { verifyZipArchiveIntegrity, type ZipLegacyNameEncoding } from '../core/zip-security';

interface VerifyRequest {
  id: string;
  type: 'verify';
  file: File;
  legacyNameEncoding: ZipLegacyNameEncoding;
}
interface CancelRequest { id: string; type: 'cancel' }
type Request = VerifyRequest | CancelRequest;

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
  void request.file.arrayBuffer().then((archive) => verifyZipArchiveIntegrity(
    archive,
    request.legacyNameEncoding,
    controller.signal,
    (progress) => workerScope.postMessage({ id: request.id, type: 'progress', progress }),
  )).then((result) => {
    if (controller.signal.aborted) throw new DOMException('Проверка архива отменена.', 'AbortError');
    workerScope.postMessage({ id: request.id, type: 'complete', result });
  }).catch((error: unknown) => {
    const aborted = controller.signal.aborted || error instanceof DOMException && error.name === 'AbortError';
    workerScope.postMessage({
      id: request.id,
      type: aborted ? 'cancelled' : 'failure',
      message: error instanceof Error ? error.message : 'Не удалось проверить ZIP-архив.',
    });
  }).finally(() => controllers.delete(request.id));
});
