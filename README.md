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
<summary>Две панели в светлой теме</summary>

![Папка и открытый ZIP-архив в соседних панелях на Linux](docs/screenshots/files-light-linux.png)

</details>

## Что умеет Kiri Files

- **Две панели.** Нажмите `Ctrl+Shift+D`, чтобы открыть вторую панель. Клавиша `F6` переключает фокус между панелями.
- **Просмотр файлов.** Листайте изображения и читайте текст прямо в папке. Для просмотра в отдельном окне есть KiriLook.
- **Архивы.** Откройте ZIP, проверьте содержимое и извлеките нужные файлы в выбранную папку.
- **Навигация.** Введите путь в адресную строку, отфильтруйте список или найдите действие в палитре команд.
- **Оформление.** Переключайтесь между светлой и тёмной темами, отмечайте файлы и папки цветом.

## Скачать

[Kiri Files 0.1.1](https://github.com/xemoll/kirifiles/releases/tag/v0.1.1) для **x86_64** · [Исходный код](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/KiriFiles-0.1.1-source.tar.gz) · [Контрольные суммы](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/SHA256SUMS)

| Система | Пакет | Как использовать |
|---|---|---|
| Windows | [Setup](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles-win-Setup.exe) | Установить для текущего пользователя |
| Windows | [Portable ZIP](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles-win-Portable.zip) | Распаковать и запустить `Kiri Files.exe` |
| Linux | [AppImage](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles.AppImage) | Разрешить исполнение и запустить |
| Linux | [DEB](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/kirifiles_0.1.1_amd64.deb) | Установить через APT в Debian или Ubuntu |
| Linux | [tar.gz](https://github.com/xemoll/kirifiles/releases/download/v0.1.1/KiriFiles-linux-x86_64.tar.gz) | Распаковать и запустить `KiriFiles/kirifiles` |

Для встроенных обновлений выбирайте Setup, Portable ZIP или AppImage. Пакеты DEB, tar.gz и отдельный EXE обновляются вручную.

Windows-сборки пока не имеют подписи издателя. SmartScreen может показывать предупреждение. Требования к Linux, запуск без FUSE и проверка контрольных сумм описаны в [руководстве по установке](docs/installation.md).

## Сразу после запуска

Kiri Files использует отдельный профиль и может работать рядом с RustyFiles. Глобальный поиск по `Alt+Space`, фоновый индекс имён и работа после закрытия окна изначально выключены. Удаление требует подтверждения.

В настройках можно назначить Kiri Files файловым менеджером по умолчанию. В Windows также доступны док-панель, сортировка файлов по правилам, замена системных диалогов и режим оболочки.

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

Приложение проверяет [релизы Kiri Files](https://github.com/xemoll/kirifiles/releases) и загружает новую версию в фоне. Для установки нажмите кнопку перезапуска. На Windows обновление также может установиться при следующем запуске. Автоматическую загрузку можно отключить в настройках.

После сбоя Rust приложение предложит открыть отчёт при следующем запуске. В разделе диагностики можно прочитать отчёт, исправить текст и сохранить JSON без подключения к сети. В версии 0.1.1 отправка отключена. Проверьте, остались ли в тексте имена и пути к личным файлам, прежде чем делиться отчётом.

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
