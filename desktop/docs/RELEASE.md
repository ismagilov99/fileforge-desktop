# Релиз FileForge (этап 4)

## Что делает оркестратор
powershell -NoProfile -File scripts\release-prep.ps1 -Tag v0.6.0 -PinToolchain

Порядок: pin toolchain -> lockfiles -> иконки -> UI -> CSP -> bundle-конфиг ->
release-preflight -> npm ci -> bridge-контракт -> статический аудит ->
fmt/clippy/test --locked -> tauri build -> копирование артефактов ->
SBOM -> SHA256SUMS -> верификатор релиза. Любой красный шаг останавливает всё.

Первый tauri build скачивает WiX и NSIS — нужна сеть.
Первый запуск после пиннинга может докачать точный Rust toolchain.

## Артефакты
dist/release/nsis/*-setup.exe   установщик без прав администратора (currentUser)
dist/release/msi/*.msi          корпоративный MSI (ru-RU)
dist/SHA256SUMS.txt             манифест SHA-256 (вне каталога артефактов)
dist/sbom.cdx.json              CycloneDX 1.5

## Проверка вручную
python scripts\verify-release.py --project-root .. --artifacts dist\release ^
  --sums dist\SHA256SUMS.txt --sbom dist\sbom.cdx.json --tag v0.6.0

## Чего релиз НЕ содержит
- Authenticode-подписи. SmartScreen покажет предупреждение; это ожидаемо.
- Updater-артефактов (.sig, latest.json). Верификатор их отвергает.
- macOS/Linux/Android сборок.
- Проверки установки на чистом профиле Windows — это отдельный ручной гейт.

## WebView2
webviewInstallMode = downloadBootstrapper. Если на целевой машине нет
WebView2 Runtime, установщик скачает его — нужна сеть. Windows 11 обычно
уже содержит runtime.

## Ручной гейт перед публикацией
1. Установить NSIS-инсталлятор на чистом профиле Windows.
2. Запустить приложение, проверить 19/19 самодиагностики и «Самотест ядра».
3. Сохранить файл >32 МиБ, проверить SHA-256 из тоста.
4. Удалить приложение, проверить отсутствие остатков в app-data.