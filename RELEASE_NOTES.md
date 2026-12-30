Первый выпуск Kiri Files для Windows и Linux на базе RustyFiles 1.3.5. У приложения свой профиль и свой канал обновлений. Его можно установить рядом с RustyFiles.

## Скачать для x86_64

| Система | С установкой | Без установки |
|---|---|---|
| Windows | [Установщик](https://github.com/xemoll/kirifiles/releases/download/v0.1.0/kirifiles-win-Setup.exe) | [Portable ZIP](https://github.com/xemoll/kirifiles/releases/download/v0.1.0/kirifiles-win-Portable.zip) |
| Linux | [DEB](https://github.com/xemoll/kirifiles/releases/download/v0.1.0/kirifiles_0.1.0_amd64.deb) | [AppImage](https://github.com/xemoll/kirifiles/releases/download/v0.1.0/kirifiles.AppImage) · [tar.gz](https://github.com/xemoll/kirifiles/releases/download/v0.1.0/KiriFiles-linux-x86_64.tar.gz) |

**Windows.** Распакуйте Portable ZIP целиком и откройте `Kiri Files.exe` в корне папки. Сборки пока без подписи издателя, поэтому SmartScreen может показать предупреждение.

**Linux.** Нужна glibc 2.35 или новее. Для AppImage выполните `chmod +x kirifiles.AppImage` и запустите файл. Без FUSE используйте `./kirifiles.AppImage --appimage-extract-and-run`.

Встроенные обновления доступны в Setup, Portable ZIP и AppImage. Храните переносимые сборки в каталоге, доступном для записи. DEB и tar.gz обновляются вручную. Файлы `.nupkg` и `.json` нужны службе обновлений.

## Что изменилось

- Дополнен русский перевод, в том числе названия системных папок на Linux. Пользовательские названия закладок сохраняются.
- Удаление требует подтверждения. Глобальный поиск, фоновая индексация и работа после закрытия окна по умолчанию выключены.
- На Linux улучшено восстановление при прерванной замене файлов и папок. Исправлена обработка путей при навигации и запуске программ.
- На Windows исправлены проверка имён перед вызовом Win32 и распознавание собственной оболочки при удалении программы.
- Исправлено декодирование DNxHR HQX, обновлены библиотеки для D-Bus.
- После сбоя Rust (panic) при следующем запуске можно открыть, отредактировать и сохранить отчёт. Отправка отключена. Дампы памяти не собираются.

[Установка и проверка файлов](https://github.com/xemoll/kirifiles/blob/v0.1.0/docs/installation.md) · [SHA256SUMS](https://github.com/xemoll/kirifiles/releases/download/v0.1.0/SHA256SUMS) · [Исходники](https://github.com/xemoll/kirifiles/releases/download/v0.1.0/KiriFiles-0.1.0-source.tar.gz) · [Лицензии и авторство](https://github.com/xemoll/kirifiles/blob/v0.1.0/UPSTREAM.md)
