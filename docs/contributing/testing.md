# Testing a change

Write down the failure first. Keep the same files, settings and steps for the fixed build. Use a fresh test folder when an operation changes its input.

## Choose the smallest test

Run from the repository root. In Windows PowerShell use the `.cmd` guard. Calling its PowerShell script directly can lose the `--` before test arguments. The [guard](../../scripts/cargo-guard.ps1) serialises builds and defaults to four jobs, no incremental compilation and no dev/test debug information. A toolchain can go first, for example `.\scripts\cargo-guard.cmd +1.100.1 test -p rf-core`. For a shared Cargo build directory, clean only the package you mean to clean.

| Change | First check |
|---|---|
| Tree, sorting, names, paths or parsing | `.\scripts\cargo-guard.cmd test -p rf-core navtree` for the tree. Change the filter for other modules. rf-core also uses property tests. |
| Windows shell or file operations | `.\scripts\cargo-guard.cmd test -p rf-win switcher` for switcher rules, or use the affected module name. |
| Archive reader | `.\scripts\cargo-guard.cmd test -p rf-archive rar_split_volumes_via_rarchive` exercises the [volume fixtures](../../crates/rf-archive/tests/data/volumes/README.md). |
| Setting | `.\scripts\cargo-guard.cmd test -p rf-settings`, then `.\scripts\cargo-guard.cmd test -p rf-app --lib settings_` for placement, pages, reset and search. |
| Settings words | `.\scripts\cargo-guard.cmd test -p rf-app --lib every_settings_text_has_a_turkish_source_and_its_english` |
| Translations | `.\scripts\cargo-guard.cmd test -p rf-i18n`. [`python scripts/i18n_check.py de-DE ja-JP`](../../scripts/i18n_check.py) compares those locale IDs, empty values and placeholders with `_source.json`. Omit the codes to check all. |
| Add-on list and appearance | `.\scripts\cargo-guard.cmd test -p rf-app --lib addons` includes the list checks in `addons` and `addons_page`. Run the same command with `addon_look` for the appearance file. |
| Controls, Ferry or shell recovery | Run `.\scripts\cargo-guard.cmd test -p rf-ui`, `-p rf-nearby` or `-p rf-shellguard` as appropriate. The guard's recovery logic has fakes. |

A filter matches part of a test name. Check that at least one relevant test ran. To find names, use `.\scripts\cargo-guard.cmd test -p rf-app --lib -- --list`. Add a regression test for the smallest unit that demonstrates the cause. For file operations check the result on disk, including what remains after failure or cancellation.

### Timing and failures

Some ordinary tests have time limits. For example [the navigation tree test](../../crates/rf-core/src/navtree.rs) rebuilds thousands of rows. If it fails, stop competing work on your test machine and rerun that test alone.

```powershell
.\scripts\cargo-guard.cmd test -p rf-core thousands_of_rows_stay_cheap_to_rebuild -- --test-threads=1 --nocapture
```

Repeat failures on clean upstream main with the same toolchain and profile. Include both results. Never raise a timing limit, skip the test or repair an unrelated failure in the same change.

Read an ignored test before selecting it. [`open_100k`](../../crates/rf-app/src/bench.rs) opens real windows. [`the_real_list_and_a_release_file_arrive`](../../crates/rf-app/src/addons.rs) downloads a release file. Avoid running all ignored tests together.

### Wider checks

The [build guide](../building.md) lists the supported Linux and Windows commands. [CI](../../.github/workflows/ci.yml) runs the platform test suites, release builds, translation checks and package checks. The reports service has a separate Node test job.

On Windows, run the complete workspace before submitting shared changes.

```powershell
.\scripts\cargo-guard.cmd test --workspace --locked
```

Linux uses the package list in the build guide because the workspace includes Windows-only components. macOS code is retained from upstream and is outside the published Kiri Files builds.

## Start a test copy

Open a fresh PowerShell session in the repository root. The following creates two separate folders. Put disposable test files in `$files`. Keep the printed path so you can recognise this window. The variables last for this session and its children.

```powershell
$tag = [guid]::NewGuid().ToString('N')
$root = Join-Path $env:TEMP "rf-test-$tag"
$cfg = Join-Path $root 'settings'
$files = Join-Path $root 'files'
New-Item -ItemType Directory -Path $cfg,$files -Force | Out-Null
$env:KIRI_FILES_CONFIG_DIR = $cfg
$env:KIRI_FILES_MULTI_INSTANCE = '1'
$env:KIRI_FILES_LOOK_INSTANCE = $tag
$env:KIRI_FILES_NO_DOCK = '1'
$env:KIRI_FILES_MUTE = '1'
$files
.\scripts\cargo-guard.cmd run -p rf-app --bin kirifiles -- "$files"
```

For release measurements use `run --release` in the last line. To open the add-on store instead, replace `"$files"` after `--` with `--settings=addons`. Close the test copy and use a fresh shell for normal work.

**Isolation has limits.** These variables separate settings and forwarding. They do not virtualise files, the registry, global shortcuts, the network, other applications or the benchmark directory. An add-on may keep its own data elsewhere. Use a disposable VM for integration work. Never kill Explorer, change the registered shell, install dialog replacements, take over folder associations or request administrator rights as a test on a working PC. Never test removal on real files.

## Test-copy variables

Set only the controls needed for the run. Many flags check presence, so a value of `0` can still turn them on. Start a fresh session to clear them.

| Variable | What changes |
|---|---|
| `KIRI_FILES_CONFIG_DIR` | A nonempty folder redirects [settings and local data](../../crates/rf-settings/src/lib.rs). Ordinary app update checks are skipped. Installed test add-ons still have their own checks. |
| `KIRI_FILES_MULTI_INSTANCE=1` | Skips normal forwarding and automatic KiriLook startup. Extra instances normally skip indexing. |
| `KIRI_FILES_INSTANCE` | A unique suffix gives launches their own [single-instance group](../../crates/rf-win/src/single_instance.rs). For handover tests omit `KIRI_FILES_MULTI_INSTANCE` and reuse the same suffix and configuration in both launches. |
| `KIRI_FILES_LOOK_INSTANCE` | Separate suffix for [KiriLook](../../crates/rf-app/src/look/ipc.rs). `KIRI_FILES_MUTE=1` mutes playback for tests. |
| `KIRI_FILES_NO_DOCK=1` | Keeps this file manager from starting or stopping a Dock. |
| `KIRI_FILES_INDEX=1`, `KIRI_FILES_INDEX_ROOTS`, `KIRI_FILES_NO_INDEX=1` | Allow the indexer in an extra instance, restrict it to semicolon-separated scratch roots, or suppress it. The [normal settings](../../crates/rf-app/src/settings.rs) still apply. |
| `KIRI_FILES_ADDONS_MANIFEST`, `KIRI_FILES_THEMES_MANIFEST` | Supply a local catalogue path. Referenced pictures and downloads may still use the network. |
| `KIRI_FILES_FAKE_UPDATE=1` or `important`, `KIRI_FILES_WHATS_NEW_VERSION` | Simulate an [update](../../crates/rf-app/src/installer.rs) or select a version for [What's new](../../crates/rf-app/src/whats_new.rs) in a test configuration. |
| `KIRI_FILES_RENDERER` | Compare `auto`, `gpu` and `cpu`. `KIRI_FILES_FAST_START` accepts `1` or `0` to pin the startup choice. |
| `KIRI_FILES_GLASS=1`, `KIRI_FILES_NO_BACKDROP=1` | Request glass for a run or simulate missing system backdrops. Try them separately. |
| `RUST_LOG`, `KIRI_FILES_TRACE_START`, `KIRI_FILES_TRACE_LIVE`, `KIRI_FILES_TRACE_STALL`, `KIRI_FILES_GPU_LOG`, `KIRI_FILES_GLASS_STATS` | [Time startup, lists and stalls or sample GPU use](performance-and-memory.md). |
| `KIRI_FILES_TRACE_HANDOVER=1`, `KIRI_FILES_TRACE_OPEN=1` | Trace [handover](../../crates/rf-win/src/handover.rs) or [desktop open](../../crates/rf-app/src/shell/desktop/open.rs) in both processes. |
| `KIRI_FILES_PREVIEW_TRACE=1`, `KIRI_FILES_LOOK_TRACE=1`, `KIRI_FILES_NO_PREFETCH=1` | Write `preview-trace.log` in the test config, time KiriLook on stderr or disable JPEG preview prefetch. |
| `KIRI_FILES_RUSTDECODER=1`, `KIRI_FILES_VIDEO_TRACE=1` | Try the KiriLook decoder route or log completed video thumbnails to stderr. |
| `KIRI_FILES_VIDEO_HELPERS`, `KIRI_FILES_VIDEO_PRIORITY`, `KIRI_FILES_VIDEO_GPU` | Compare 1–4 [thumbnail helpers](../../crates/rf-app/src/video_thumb.rs), CPU priority `normal` or `background`, or GPU priority `normal`. |
| `KIRI_FILES_GLASS_BG_FPS`, `KIRI_FILES_GLASS_MAX_FPS` | Compare [background glass rates](../../crates/rf-glass/src/rest.rs) or override the [capture session rate](../../crates/rf-glass/src/wgc.rs). Zero disables the background rate rules for the first option. |

### Specialised controls

Use fakes first. These controls affect individual parts. A fake tray does not make the rest of a live shell safe.

- [Desktop cover](../../crates/rf-app/src/shell/cover.rs) uses `KIRI_FILES_DESKTOP_DIR` for a scratch desktop. Leave `KIRI_FILES_COVER_REAL_DESKTOP` unset. `KIRI_FILES_SWITCHER_DRY_CLOSE=1` suppresses real close requests in the switcher.
- [Tray source](../../crates/rf-app/src/dock/tray_source.rs) takes `KIRI_FILES_TRAY_FAKE=1` and `KIRI_FILES_TRAY_FAKE_FOCUS_MS` for a delayed focus request. [Notifications](../../crates/rf-win/src/toasts/mod.rs) take `KIRI_FILES_TOASTS_FAKE` with `many`, `arriving`, `empty`, `denied` or `notasked`. `KIRI_FILES_TOASTS_REMOVE=0` disables removal.
- `KIRI_FILES_EJECT_FAKE=1` exercises simulated eject paths. `KIRI_FILES_DOCK_LANG=ENG` substitutes a keyboard label. `KIRI_FILES_CC_WITHOUT` takes comma-separated `media`, `sound`, `brightness`, `wifi`, `bluetooth` or `network` for missing [control centre](../../crates/rf-app/src/dock/control_centre.rs) parts.
- `KIRI_FILES_DOCK_SHADOW=1`, `KIRI_FILES_PREVIEW_RIM` (1–44) and `KIRI_FILES_PREVIEW_THUMB_ORIGIN=0` compare island shadows and [preview geometry](../../crates/rf-app/src/dock/hover_preview.rs).
- `KIRI_FILES_KEYS_LOG_ONLY=1` logs decisions without swallowing keys. [Tray host](../../crates/rf-app/src/shell/trayhost.rs) probes include `KIRI_FILES_TRAY_LOG_ONLY`, `KIRI_FILES_TRAY_NO_START_BROADCAST`, `KIRI_FILES_TRAY_RECT_PACKING`, `KIRI_FILES_TRAY_VISIBLE` and `KIRI_FILES_TRAY_ANSWER_AS_EXPLORER`. Log-only mode can still create a window or hook. [Shell controls](../../crates/rf-app/src/shell/live.rs) `KIRI_FILES_SET_WORKAREA=0` and `KIRI_FILES_KEEP_MINIMIZED=1` leave those behaviours alone.
- `KIRI_FILES_QUICK_SEARCH_NOACTIVATE` shows search without taking foreground. Leave integration overrides `KIRI_FILES_QUICK_HOTKEY`, `KIRI_FILES_STATE_API` and Linux `KIRI_FILES_DBUS_FILEMANAGER1` unset for ordinary tests. `KIRI_FILES_WINDOWS_DIALOG` and `KIRI_FILES_DIALOG_OFF` are read by the [dialog DLL](../../crates/rf-dialog/src/lib.rs). `KIRI_FILES_TRY_PART` is a debug preview input for [hyperdownload](../../crates/rf-app/src/hyperdownload.rs).

### Names to leave alone

The app supplies `KIRI_FILES_LOOK` to [add-ons](../addons/look.md). `KIRI_FILES_AFTER_EXIT`, `KIRI_FILES_ISLAND_SELECT` and `KIRI_FILES_SHELL_READY_EVENT` carry restart, selection and shell readiness messages. Leave these to the caller.

The PDF and internet shortcut tests set `KIRI_FILES_PDF_END_TEST` and `KIRI_FILES_URL_TEST_READER` for their own children. `KIRI_FILES_BUILT`, `KIRI_FILES_COMMIT` and `KIRI_FILES_STAMP_BUILD` belong to the build. None of these selects a test configuration.

## Try the real window

Repeat the issue, then undo or cancel, navigate away while loading and reopen. Check empty, busy and failed states. For Settings, search for the row, change it, reopen and reset the page. For layout changes try the [keyboard, speech, motion, contrast and direction checks](design.md#try-the-same-task-several-ways). Run the [required leak check](performance-and-memory.md#required-leak-check) for long-lived resources.

Give the OS and build, steps, expected and actual result, test commands and any failures. Attach a cropped screenshot of the change or a short GIF for motion. Show the actual state, include useful alternative text and remove private names, paths, notifications and wallpaper. Keep recordings out of the commit. Say which windows, platforms or devices you did not test.
