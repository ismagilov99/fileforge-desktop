# FileForge Desktop

Настольная и мобильная версия FileForge: всё считается на устройстве, ничего не загружается. Оболочка Rust + Tauri 2.

## Платформы

- Windows 10/11 x64: установщик .exe (NSIS) и .msi
- Android 7+: универсальный .apk (arm64, armv7, x86, x86_64), проверено на реальном устройстве

## Безопасность

- Только локальные чтение/запись, сетевых запросов нет
- Потоковое сохранение через staging + журнал (без недозаписанных файлов при сбое)
- SHA-256 по содержимому показывается после сохранения
- Android: Storage Access Framework, доступ только к выбранным вами файлам

## Сборка

    cd desktop && npm install && npx tauri build          # Windows
    powershell -File scripts/sync-android-src.ps1 && npx tauri android build --apk   # Android

## Проверки

    cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && npm run test:bridges

## Лицензия

MIT.