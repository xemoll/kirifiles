В Kiri Files 0.1.2 можно выделить несколько групп файлов одной командой. Например, выберите исходники фотографий и исключите черновики, не меняя порядок файлов в папке.

## Скачать для x86-64

| Система | С установкой | Без установки |
| --- | --- | --- |
| Windows | [Установщик](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/kirifiles-win-Setup.exe) | [Portable ZIP](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/kirifiles-win-Portable.zip) |
| Linux | [DEB](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/kirifiles_0.1.2_amd64.deb) | [AppImage](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/kirifiles.AppImage) · [tar.gz](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/KiriFiles-linux-x86_64.tar.gz) |

## Выделение по маске

1. Нажмите `Ctrl+M`, введите `*.jpg;*.png` и нажмите Enter. Выделятся файлы с обоими расширениями, включая `.JPG`.
2. Ещё раз нажмите `Ctrl+M`. Выберите **Добавить** и введите `*.webp`.
3. Чтобы снять выделение с черновиков, выберите **Убрать** и введите `Черновик-*.png`. Файлы останутся на диске.

Звёздочка заменяет любую часть имени, вопросительный знак — один символ. Маска `Кадр-??.jpg` подходит для `Кадр-08.jpg`, но пропускает `Кадр-108.jpg`. Команда работает только с видимыми файлами текущей панели. Папки и их содержимое она не перебирает. При отмене или отсутствии совпадений прежнее выделение сохраняется.

Команду можно найти в палитре по `Ctrl+Shift+P`, вынести на панель инструментов или назначить ей другое сочетание клавиш.

## Исправления

Поиск по маске `*.txt` теперь находит и файлы, у которых первый символ в имени — звёздочка, например `*черновик.txt`.

Палитра команд показывает назначенное вами сочетание клавиш. После его удаления прежняя комбинация больше не отображается.

## Обновление с 0.1.x

В AppImage, Windows Setup и Portable ZIP проверьте обновления в настройках и перезапустите Kiri Files после загрузки. Для DEB и tar.gz скачайте новый пакет вручную.

В Linux нужна glibc 2.35 или новее. Перед запуском выполните `chmod +x kirifiles.AppImage`. Если FUSE недоступен, выполните `./kirifiles.AppImage --appimage-extract-and-run`.

В Windows распакуйте Portable ZIP целиком и откройте `Kiri Files.exe` в корне папки. Сборки пока без подписи издателя, поэтому SmartScreen может показать предупреждение.

Отчёт после сбоя Rust можно просмотреть, отредактировать и сохранить на компьютере. Отправка из приложения отключена. Не публикуйте журналы с личными данными.

[Установка](https://github.com/xemoll/kirifiles/blob/v0.1.2/docs/installation.md) · [Контрольные суммы](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/SHA256SUMS) · [Исходники](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/KiriFiles-0.1.2-source.tar.gz) · [Лицензии и авторство](https://github.com/xemoll/kirifiles/blob/v0.1.2/UPSTREAM.md)
