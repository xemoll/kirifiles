# Сборка и тесты

Для основной поставки нужны Rust 1.100 или новее и Git. CI использует Rust 1.100.1. Зависимости закреплены в `Cargo.lock`, Git-зависимости — конкретными ревизиями.

```bash
git clone https://github.com/xemoll/kirifiles.git
cd kirifiles
```

## Linux

Нужны компилятор C/C++, pkg-config, XCB, XKBCommon, FreeType и Fontconfig.

Ubuntu и Debian

```bash
sudo apt-get install git build-essential pkg-config libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libfreetype-dev libfontconfig1-dev
CARGO_BUILD_JOBS=1 scripts/cargo-guard.sh build --release --locked -p rf-app --bin kirifiles
./target/release/kirifiles
```

Arch Linux

```bash
sudo pacman -S --needed git base-devel pkgconf libxcb libxkbcommon libxkbcommon-x11 freetype2 fontconfig
CARGO_BUILD_JOBS=1 scripts/cargo-guard.sh build --release --locked -p rf-app --bin kirifiles
```

Скрипт `cargo-guard.sh` последовательно выполняет сборки этого проекта и снижает их приоритет. Количество заданий задаётся через `CARGO_BUILD_JOBS`.

### Тесты

```bash
CARGO_BUILD_JOBS=1 scripts/cargo-guard.sh test --locked -p rf-app -p rf-core -p rf-linux -p rf-settings -p rf-i18n -p rf-archive -p rf-convert -p rf-nearby -p rf-player -p rf-jxl -p rustdecoder -p rf-ui
CARGO_BUILD_JOBS=1 scripts/cargo-guard.sh test --locked --manifest-path vendor/velopack/Cargo.toml --lib cache_tests -- --test-threads=1
CARGO_BUILD_JOBS=1 scripts/cargo-guard.sh test --locked --manifest-path vendor/arboard/Cargo.toml --no-default-features --features wayland-data-control --lib bounded_reads
```

В workspace также находятся Windows-only компоненты. Для Linux используется приведённый список пакетов.

Проверка буфера запускает отдельные процессы и меняет его содержимое. Для X11 используйте изолированный Xvfb. В Ubuntu нужны пакеты `xvfb` и `xauth`.

```bash
KIRI_FILES_TEST_CLIPBOARD=1 xvfb-run -a scripts/cargo-guard.sh test --locked -p rf-linux --test clipboard -- --exact desktop_clipboard_round_trip --ignored --nocapture --test-threads=1
```

Тот же тест можно выполнить в отдельном headless-композиторе Wayland с поддержкой data-control. Передайте его `XDG_RUNTIME_DIR` и `WAYLAND_DISPLAY`, удалите `DISPLAY` из окружения. Основной рабочий стол для этого теста не используйте.

## Windows

Установите Rust с MSVC toolchain, Git и Visual Studio Build Tools с инструментами C++ и Windows SDK. Откройте PowerShell в корне проекта.

```powershell
.\scripts\cargo-guard.cmd build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher
.\target\release\kirifiles.exe
```

```powershell
.\scripts\cargo-guard.cmd test --workspace --locked
.\scripts\cargo-guard.cmd test --locked --manifest-path vendor/velopack/Cargo.toml --lib package_cache_tests -- --test-threads=1
```

`kirilook.exe` запускает быстрый просмотр. `kirifiles_dialog.dll`, `kirifiles-shellguard.exe` и `kirifiles-elevated.exe` обслуживают соответствующие интеграции Windows.

## Изолированный профиль

Для проверки изменений используйте временные файлы и отдельный профиль.

Linux

```bash
KIRI_FILES_CONFIG_DIR=/tmp/kirifiles-test KIRI_FILES_MULTI_INSTANCE=1 ./target/release/kirifiles
```

PowerShell

```powershell
$env:KIRI_FILES_CONFIG_DIR = Join-Path $env:TEMP 'kirifiles-test'
$env:KIRI_FILES_MULTI_INSTANCE = '1'
.\target\release\kirifiles.exe
```

У профиля, заданного через `KIRI_FILES_CONFIG_DIR`, выключены фоновые проверки обновлений. Для проверки установщика и обновлений используйте отдельную установленную копию.

## Переводы и упаковка

```bash
python3 scripts/i18n_source.py --check
python3 scripts/i18n_check.py
python3 scripts/test_emoji_data.py
python3 scripts/check_docs.py
python3 -m unittest discover -s packaging -p 'test_*.py'
```

Установщики собираются Velopack CLI 1.2.161 и требуют .NET SDK 10. Linux AppImage также требует `squashfs-tools`.

```bash
dotnet tool install --global vpk --version 1.2.161
packaging/linux/build-appimage.sh
packaging/linux/build-deb.sh
```

PowerShell

```powershell
dotnet tool install --global vpk --version 1.2.161
.\packaging\windows\build-release.ps1
```

Путь к готовому Linux-бинарнику можно передать через `KIRI_FILES_BINARY`, каталог результатов AppImage — через `KIRI_FILES_RELEASE_DIR`. Windows-скрипт принимает `-BinaryDirectory` и `-OutputDirectory`.

Рабочие команды CI и публикации находятся в [ci.yml](../.github/workflows/ci.yml). Сервер диагностических отчётов собирается и проверяется отдельно по [своему руководству](../services/reports/README.md).
