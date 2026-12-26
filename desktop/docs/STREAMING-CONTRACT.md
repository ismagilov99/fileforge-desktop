# Streaming save + reconcile (этап 3)

## Контракт
save_begin(name) -> {id,target}
save_chunk(id,seq,dataB64 <= 1 MiB) -> written
save_finish(id) -> {path,sha256,size}
save_abort(id) -> bool
recovery_reconcile(confirm) -> {confirmed, items[]}

## Гарантии
- Begin долговечен ДО создания staging; create_stage использует create_new.
- Чанки строго по порядку. Нарушение порядка не убивает сессию; ошибка I/O — закрывает.
- SHA-256 инкрементальный (StreamHash); размер — сумма чанков, без narrowing.
- Публикация атомарна. AlreadyExists = ничего не закоммичено. Иная ошибка при
  существующей цели = неоднозначный commit: staging и Begin сохраняются, Abort не пишется.
- Reconcile по умолчанию dry-run. Удаляет только staging, чьё имя совпадает с ID,
  каталог открыт read-only через Broker::open_existing, а цель НЕ существует.
- Лимит одновременных сессий: MAX_SAVE_SESSIONS; idle TTL 300 с (lazy reap).
- Save Dialog выполняется в blocking-воркере, не на main thread.

## CSP
scripts/make-csp.py хеширует реальные inline-блоки и строит политику.
script-src = 'self' + sha256. style-src сохраняет 'unsafe-inline', потому что UI
задаёт style-атрибуты динамически (хеши атрибутов CSP не покрывает).
connect-src разрешает только 'self', ipc:, http://ipc.localhost.
Любая правка inline-блока инвалидирует хеш; реальный WebView-прогон обязателен.

## Честные границы
- Лимит 32 МиБ снят только для desktop streaming save. Декодирование изображений
  и .text()/arrayBuffer() остаются RAM-bound (64/256 МиБ).
- Picker-команды (native_pick_files/native_pick_folder) остались синхронными с
  блокирующим диалогом. Их влияние на event loop — отдельный NOT VERIFIED гейт.
- Rust я не компилировал в этой среде: первое фактическое доказательство дают
  cargo-логи на целевой машине.