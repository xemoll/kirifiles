Kiri Files 0.1.1 исправляет сравнение папок в Linux и работу с настройками, перенесёнными из Windows. Текущий профиль можно оставить на месте.

## Скачать для x86_64

| Система | С установкой | Без установки |
|---|---|---|
| Windows | [Установщик](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles-win-Setup.exe) | [Portable ZIP](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles-win-Portable.zip) |
| Linux | [DEB](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles_0.1.1_amd64.deb) | [AppImage](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles.AppImage) · [tar.gz](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/KiriFiles-linux-x86_64.tar.gz) |

## Что исправлено

- В Linux при сравнении папок файл `a\b` и файл `b` в каталоге `a` теперь считаются разными объектами.
- Если в Windows было выбрано классическое контекстное меню, в Linux снова работает правый клик. Удерживайте Shift при щелчке для дополнительных команд.
- Поиск по настройкам в Linux больше не предлагает функции, доступные только в Windows. При сбросе страницы сохраняются настройки Windows, включая канал обновлений.
- В Linux исправлена связь между окнами при длинном пути к каталогу `XDG_RUNTIME_DIR`.

## Как обновиться с 0.1.0

В Windows Setup, Portable ZIP и Linux AppImage откройте раздел обновлений в настройках, проверьте наличие новой версии и перезапустите Kiri Files после загрузки. Пользователям DEB и tar.gz нужно скачать новый пакет вручную.

Распакуйте Portable ZIP целиком и откройте `Kiri Files.exe` в корне папки. У сборок Windows пока нет подписи издателя. SmartScreen может показать предупреждение.

Для Linux нужна glibc 2.35 или новее. Выполните `chmod +x kirifiles.AppImage`. Без FUSE запускайте `./kirifiles.AppImage --appimage-extract-and-run`.

Отчёты о сбоях можно просмотреть, отредактировать и сохранить на компьютере. Отправка отключена. Не прикладывайте к публичным обращениям журналы с личными данными.

[Установка](https://github.com/xemoll/kirifiles/blob/v0.1.1/docs/installation.md) · [Контрольные суммы](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/SHA256SUMS) · [Исходники](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/KiriFiles-0.1.1-source.tar.gz) · [Лицензии и авторство](https://github.com/xemoll/kirifiles/blob/v0.1.1/UPSTREAM.md)
