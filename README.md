# <img src="docs/screenshots/kirifiles.svg" width="36" height="36" alt=""> Kiri Files

Файловый менеджер для Linux и Windows. Можно просматривать фотографии прямо в папке, открыть ZIP в соседней панели или сравнить две копии проекта перед переносом файлов.

**[Скачать для Linux](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles.AppImage)** (AppImage) · **[Скачать для Windows](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles-win-Setup.exe)** (Setup) · [Все сборки и контрольные суммы](https://github.com/xemoll/kirifiles/releases/latest)

![В папке «Киото» выделена фотография Фудзи. Справа видны снимок, размер и разрешение](docs/screenshots/preview-linux.png)

## Выделить файлы по маске

Нужно собрать фотографии из смешанной папки? Нажмите `Ctrl+M`, введите `*.jpg;*.png` и нажмите Enter. Выделятся файлы обоих типов, включая `.JPG`. Остальной список останется на виду.

![В диалоге введены маски *.jpg и *.png. Можно заменить выделение, добавить к нему файлы или убрать их из выборки](docs/screenshots/select-mask-linux.png)

Чтобы добавить `*.webp`, снова откройте диалог и выберите **Добавить**. Для исключения черновиков выберите **Убрать** и введите `Черновик-*.png`. Знак `?` заменяет один символ, например `Кадр-??.jpg`.

В выборку попадают только видимые файлы текущей панели. При отмене, пустой маске или отсутствии совпадений прежнее выделение сохраняется. Команда есть в палитре и меню «…», её можно вынести на панель инструментов.

## Какие файлы стоит скопировать?

Слева — папка «Отбор», справа — «В печать». Нужно передать новые материалы и при этом сохранить правки, которые уже внесли в типографии.

![Сравнение папок. Слева выделены «Заметки.md», «Каталог.csv» и «京都.txt». Файл «Съёмка.txt» новее справа](docs/screenshots/compare-linux.png)

1. Нажмите `Ctrl+Shift+D` и откройте вторую папку. Между панелями можно переходить по `F6`.
2. Нажмите `Shift+F2`. Плюс означает, что файла нет с другой стороны. Стрелка вверх отмечает более свежую копию, вниз — более старую.
3. Вернитесь в «Отбор». В палитре команд (`Ctrl+Shift+P`) выберите **«Выделить различия»**. На снимке выделены два новых файла и обновлённый каталог. Свежая версия `Съёмка.txt` уже справа.
4. Проверьте выделение. Нажмите `Shift+F5`, чтобы скопировать файлы в соседнюю панель.

<details>
<summary>Как достать несколько файлов из ZIP</summary>

Откройте архив во второй панели и выделите нужные файлы. Нажмите `Ctrl+C`, перейдите в папку назначения по `F6` и нажмите `Ctrl+V`.

![Из архива справа скопированы два текста. Обложка из ZIP осталась нетронутой](docs/screenshots/files-light-linux.png)

</details>

## Установка

Готовые сборки рассчитаны на x86-64. В Windows для установки достаточно прав текущего пользователя. В Linux нужны glibc 2.35 или новее и графический драйвер с поддержкой Vulkan.

| Система | Со встроенным обновлением | Обновление вручную |
| --- | --- | --- |
| Linux | [AppImage](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles.AppImage) | [DEB](https://github.com/xemoll/kirifiles/releases/download/v0.1.2/kirifiles_0.1.2_amd64.deb) · [tar.gz](https://github.com/xemoll/kirifiles/releases/latest/download/KiriFiles-linux-x86_64.tar.gz) |
| Windows | [Установщик](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles-win-Setup.exe) · [Portable ZIP](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles-win-Portable.zip) | — |

Для AppImage выполните `chmod +x kirifiles.AppImage` и запустите файл. Для Portable ZIP распакуйте весь архив и откройте `Kiri Files.exe` в корне папки. Сборки Windows пока без подписи издателя, поэтому SmartScreen может показать предупреждение.

Kiri Files загружает обновления в фоне и предлагает перезапустить приложение. Автоматическую загрузку можно отключить. [Как устроены обновления](docs/updates.md) · [Установка и удаление](docs/installation.md) · [Что изменилось в 0.1.2](https://github.com/xemoll/kirifiles/releases/tag/v0.1.2)

## Настройки и диагностика

У Kiri Files свой профиль. Можно оставить RustyFiles рядом. При первом запуске фоновый индекс имён, глобальный поиск по `Alt+Space` и работа после закрытия окна выключены. Удаление файлов требует подтверждения.

После сбоя Rust при следующем запуске можно открыть отчёт, убрать личные данные и сохранить JSON. Отправка из приложения пока отключена. [Заявки об ошибках](https://github.com/xemoll/kirifiles/issues/new?template=bug_report.yml) публичны. Проверьте содержимое скриншотов и журналов перед публикацией.

[Решение проблем](docs/troubleshooting.md) · [Какие данные хранятся на компьютере](PRIVACY.md) · [Сообщить об уязвимости](SECURITY.md)

## Исходники

Kiri Files основан на [RustyFiles 1.3.5](https://github.com/gelenmedya/rustyfiles/tree/649e7bf07622f8a759fc0c946ab09e857e3161b4) и выходит отдельно. Интерфейс написан на Rust с GPUI в `crates/rf-app`. Общие операции находятся в `rf-core`, работа с системой — в `rf-linux` и `rf-win`.

[Собрать из исходников](docs/building.md) · [Устройство проекта](docs/contributing/architecture.md) · [Предложить изменение](CONTRIBUTING.md) · [Документация](docs/README.md)

[Отличия от RustyFiles](UPSTREAM.md) · [Лицензия MIT](LICENSE) · [Сторонние компоненты](THIRD-PARTY-NOTICES.md)
