<p align="center">
  <img src="docs/screenshots/kirifiles.svg" width="88" height="88" alt="Логотип Kiri Files">
</p>

<h1 align="center">Kiri Files</h1>

<p align="center">Файловый менеджер для Linux и Windows с вкладками, двумя панелями и быстрым просмотром.</p>

<p align="center">
  <a href="https://github.com/xemoll/kirifiles/releases/latest"><strong>Скачать</strong></a> ·
  <a href="docs/installation.md">Установка</a> ·
  <a href="docs/building.md">Сборка</a> ·
  <a href="https://github.com/xemoll/kirifiles/issues">Сообщить об ошибке</a>
</p>

![Kiri Files на Linux — список файлов и панель предварительного просмотра](docs/screenshots/preview-linux.png)

<details>
<summary>Светлая тема</summary>

![Kiri Files на Linux в светлой теме](docs/screenshots/files-light-linux.png)

</details>

## Что умеет Kiri Files

- **Две панели.** Откройте исходную папку слева, папку назначения справа и переключайтесь между ними клавишей `F6`. В каждой панели можно работать с вкладками.
- **Просмотр файлов.** Листайте изображения и читайте текст прямо в папке. Для просмотра в отдельном окне есть KiriLook.
- **Архивы.** Откройте ZIP, проверьте содержимое и извлеките нужные файлы в выбранную папку.
- **Навигация.** Введите путь в адресную строку, отфильтруйте список или найдите действие в палитре команд.
- **Оформление.** Переключайтесь между светлой и тёмной темами, отмечайте файлы и папки цветом.

В [первом выпуске 0.1.0](https://github.com/xemoll/kirifiles/releases/tag/v0.1.0) у Kiri Files появились собственный профиль и канал обновлений. Дополнен русский перевод, исправлены ошибки при замене файлов в Linux и обработке имён в Windows.

## Скачать

Готовые сборки предназначены для **x86_64**. Все файлы, исходники и `SHA256SUMS` находятся в [релизах](https://github.com/xemoll/kirifiles/releases/latest).

| Система | Пакет | Как использовать |
|---|---|---|
| Windows | [Setup](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles-win-Setup.exe) | Установить для текущего пользователя |
| Windows | [Portable ZIP](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles-win-Portable.zip) | Распаковать и запустить `Kiri Files.exe` |
| Linux | [AppImage](https://github.com/xemoll/kirifiles/releases/latest/download/kirifiles.AppImage) | Разрешить исполнение и запустить |
| Linux | [DEB](https://github.com/xemoll/kirifiles/releases/latest) | Установить через APT в Debian или Ubuntu |
| Linux | [tar.gz](https://github.com/xemoll/kirifiles/releases/latest/download/KiriFiles-linux-x86_64.tar.gz) | Распаковать и запустить `KiriFiles/kirifiles` |

Windows Setup, поставляемый Portable ZIP и Linux AppImage поддерживают обновления из этого репозитория. Автоматическую загрузку можно выключить в настройках. DEB, tar.gz и отдельно скопированный исполняемый файл обновляются вручную.

Windows-сборки пока не имеют подписи издателя. SmartScreen может показывать предупреждение. Требования к Linux, запуск без FUSE и проверка контрольных сумм описаны в [руководстве по установке](docs/installation.md).

## Сразу после запуска

Kiri Files использует отдельный профиль и может работать рядом с RustyFiles. Глобальный поиск по Alt+Space, фоновый индекс имён и работа после закрытия окна изначально выключены. Удаление требует подтверждения.

Назначение файловым менеджером по умолчанию и системные интеграции Windows включаются отдельно в настройках. Возможности платформ различаются. В частности, док-панель, организатор файлов по правилам, замена системных диалогов и режим оболочки относятся к Windows.

| Действие | Клавиши |
|---|---|
| Новая вкладка | `Ctrl+T` |
| Закрыть вкладку | `Ctrl+W` |
| Вернуть закрытую вкладку | `Ctrl+Shift+T` |
| Перейти к адресу | `Ctrl+L` |
| Открыть родительскую папку | `Alt+↑` |
| Включить две панели | `Ctrl+Shift+D` |
| Переключить панель | `F6` |
| Переименовать | `F2` |
| Открыть палитру команд | `Ctrl+Shift+P` |

## Обновления и отчёты

Обновления загружаются только из [релизов Kiri Files](https://github.com/xemoll/kirifiles/releases). Применение запускается кнопкой перезапуска. На Windows загруженная версия также может примениться при следующем обычном запуске.

Отчёты не отправляются автоматически. В настройках откройте диагностику, просмотрите текст и сохраните JSON. Приватная отправка подготовлена в коде, но пока выключена в поставляемой конфигурации. Автоматическое скрытие личных данных имеет ограниченное покрытие, поэтому проверьте содержимое перед передачей сопровождающему.

Подробнее о [данных и сетевых подключениях](PRIVACY.md), [безопасности](SECURITY.md) и [устройстве обновлений](docs/updates.md).

## Разработка

Приложение написано на Rust и использует GPUI. Общий интерфейс находится в `crates/rf-app`, платформенные операции — в `rf-linux` и `rf-win`.

- [Сборка и тесты](docs/building.md)
- [Как предложить изменение](CONTRIBUTING.md)
- [Структура проекта](docs/contributing/architecture.md)
- [Документация](docs/README.md)

## Лицензия и происхождение

[MIT](LICENSE). Авторство RustyFiles и уведомления сторонних компонентов сохранены. База этой версии — RustyFiles 1.3.5, ревизия [`649e7bf`](https://github.com/gelenmedya/rustyfiles/commit/649e7bf07622f8a759fc0c946ab09e857e3161b4). Kiri Files выпускается отдельно от исходного проекта.

[Происхождение и изменения](UPSTREAM.md) · [Сторонние компоненты](THIRD-PARTY-NOTICES.md)

Kiri (霧) по-японски означает «туман».
