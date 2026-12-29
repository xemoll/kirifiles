# Installs kirifiles (and KiriLook, its Quick Look companion) for the current user (no admin rights needed):
#   - from a release zip: uses kirifiles.exe and kirilook.exe next to this script
#   - from the source tree: builds the release binaries first (unless -NoBuild)
#   - copies both to %LOCALAPPDATA%\Programs\kirifiles
#   - creates a Start Menu shortcut (and a desktop shortcut with -Desktop)
#   - -Default: also makes it the default file manager (folders and Win+E and the Recycle Bin and This PC open in kirifiles;
#     same HKCU keys as Settings > Advanced, undone there or by -Uninstall)
# Uninstall: install.ps1 -Uninstall
param(
    [switch]$NoBuild,
    [switch]$Desktop,
    [switch]$Default,
    [switch]$Uninstall
)
$classes = "HKCU:\Software\Classes"
$winE = "$classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}"
$recycleBin = "$classes\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shell\open"
$thisPc = "$classes\CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\open"
$fmKeys = @("$classes\Folder\shell\open", "$classes\Folder\shell\explore", $winE)
# zip (CompressedFolder) / 7z, rar, tar… (ArchiveFolder) verbs: older versions pointed them here
$archiveKeys = @("$classes\CompressedFolder\shell\open", "$classes\ArchiveFolder\shell\open")
function Set-Verb($key, $command) {
    New-Item -Path $key -Force | Out-Null
    Set-ItemProperty -Path $key -Name "(default)" -Value $command
    Set-ItemProperty -Path $key -Name "DelegateExecute" -Value ""
}
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$dest = Join-Path $env:LOCALAPPDATA "Programs\kirifiles"
$startMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\kirifiles.lnk"
$desktopLnk = Join-Path ([Environment]::GetFolderPath("Desktop")) "kirifiles.lnk"

if ($Uninstall) {
    Get-Process kirifiles, kirilook -ErrorAction SilentlyContinue | Stop-Process
    Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "KiriLook" -ErrorAction SilentlyContinue
    # default file manager: only our own overrides (folders must keep opening after uninstall)
    $open = (Get-ItemProperty "$classes\Folder\shell\open\command" -ErrorAction SilentlyContinue).'(default)'
    if ($open -like "*kirifiles*") { $fmKeys | ForEach-Object { Remove-Item $_ -Recurse -Force -ErrorAction SilentlyContinue } }
    foreach ($k in @($recycleBin, $thisPc)) {
        if ((Get-ItemProperty "$k\command" -ErrorAction SilentlyContinue).'(default)' -like "*kirifiles*") {
            Remove-Item $k -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    foreach ($k in $archiveKeys) {
        if ((Get-ItemProperty "$k\command" -ErrorAction SilentlyContinue).'(default)' -like "*kirifiles*") {
            Remove-Item $k -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    # "opens archives" app registration (Default apps / Open with), made by the app itself
    Remove-Item "$classes\kirifiles.Archive" -Recurse -Force -ErrorAction SilentlyContinue
    foreach ($e in '.zip', '.7z', '.rar', '.tar', '.tgz', '.txz', '.tzst', '.tbz2', '.tbz') {
        Remove-ItemProperty "$classes\$e\OpenWithProgids" -Name "kirifiles.Archive" -ErrorAction SilentlyContinue
    }
    Remove-Item "HKCU:\Software\kirifiles" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty "HKCU:\Software\RegisteredApplications" -Name "kirifiles" -ErrorAction SilentlyContinue
    # Open/Save dialogs: Windows' own come back (only our registrations go)
    foreach ($c in '{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}', '{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}') {
        if ((Get-ItemProperty "$classes\CLSID\$c\InprocServer32" -ErrorAction SilentlyContinue).'(default)' -like "*kirifiles_dialog.dll") {
            Remove-Item "$classes\CLSID\$c" -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    Remove-Item $startMenu, $desktopLnk -ErrorAction SilentlyContinue
    Remove-Item $dest -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host "kirifiles was removed. Settings stay in %APPDATA%\kirifiles; delete that folder to remove them too."
    return
}

# a release zip has the programs next to this script; the source tree builds them
$zip = (Test-Path (Join-Path $PSScriptRoot "kirifiles.exe")) -and (Test-Path (Join-Path $PSScriptRoot "kirilook.exe"))
if ($zip) {
    $docs = $PSScriptRoot
    $exe = Join-Path $PSScriptRoot "kirifiles.exe"
    $dlExe = Join-Path $PSScriptRoot "kirilook.exe"
    $dll = Join-Path $PSScriptRoot "kirifiles_dialog.dll"
    $guard = Join-Path $PSScriptRoot "kirifiles-shellguard.exe"
    $elevated = Join-Path $PSScriptRoot "kirifiles-elevated.exe"
} else {
    $docs = $root
    if (-not $NoBuild) {
        Push-Location $root
        & (Join-Path $PSScriptRoot "cargo-guard.cmd") build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-launcher -p rf-elevate
        if ($LASTEXITCODE -ne 0) { Pop-Location; throw "The build failed." }
        Pop-Location
    }
    $exe = Join-Path $root "target\release\kirifiles.exe"
    $dlExe = Join-Path $root "target\release\kirilook.exe"
    $dll = Join-Path $root "target\release\kirifiles_dialog.dll"
    # (the Dock hides Windows' taskbar through it, and gives it back if the Dock stops: issue 445)
    $guard = Join-Path $root "target\release\kirifiles-shellguard.exe"
    # (the switch "Features that need administrator rights" sets this helper up: without it beside the app the switch stays off)
    $elevated = Join-Path $root "target\release\kirifiles-elevated.exe"
}
foreach ($e in @($exe, $dlExe, $dll)) { if (-not (Test-Path $e)) { throw "Not found: $e (build with: cargo build --release -p rf-app -p rf-dialog -p rf-shellguard -p rf-launcher -p rf-elevate)" } }

New-Item -ItemType Directory $dest -Force | Out-Null
Copy-Item (Join-Path $docs "LICENSE"), (Join-Path $docs "THIRD-PARTY-NOTICES.md"), (Join-Path $docs "UPSTREAM.md"), (Join-Path $docs "PRIVACY.md"), (Join-Path $docs "SECURITY.md"), (Join-Path $docs "licenses") -Destination $dest -Recurse -Force
$running = @(Get-Process kirifiles, kirilook -ErrorAction SilentlyContinue)
$running | Stop-Process -Force -ErrorAction SilentlyContinue
# Stop-Process doesn't wait: the exe stays locked until the process is really gone
$running | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
for ($try = 1; ; $try++) {
    try { Copy-Item $exe, $dlExe $dest -Force -ErrorAction Stop; break }
    catch {
        if ($try -ge 10) { throw }
        Start-Sleep -Milliseconds 500
    }
}
# the taskbar guard (a release zip of an older version may not have it)
if (Test-Path $guard) {
    try { Copy-Item $guard $dest -Force -ErrorAction Stop }
    catch { Write-Warning "kirifiles-shellguard.exe was not replaced (in use?): $_" }
} else { Write-Warning "kirifiles-shellguard.exe not found: without it the Dock cannot hide Windows' taskbar" }
# the administrator helper (a release zip of an older version may not have it)
if (Test-Path $elevated) {
    try { Copy-Item $elevated $dest -Force -ErrorAction Stop }
    catch { Write-Warning "kirifiles-elevated.exe was not replaced (in use?): $_" }
} else { Write-Warning "kirifiles-elevated.exe not found: without it the administrator switch in Settings cannot be turned on" }
# The dialog DLL may be loaded in running apps (when Open/Save dialogs are on): a loaded DLL
# can't be overwritten but can be renamed. Apps keep the old one; new dialogs load the new.
Get-ChildItem $dest -Filter "kirifiles_dialog.old-*.dll" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
$dllDest = Join-Path $dest "kirifiles_dialog.dll"
try { Copy-Item $dll $dllDest -Force -ErrorAction Stop }
catch {
    Rename-Item $dllDest ("kirifiles_dialog.old-{0}.dll" -f [DateTime]::Now.Ticks) -ErrorAction Stop
    Copy-Item $dll $dllDest -Force -ErrorAction Stop
}

# Windows caches an exe's display name; drop ours so a new FileDescription shows up
$mui = "HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache"
foreach ($n in 'kirifiles.exe', 'kirilook.exe') {
    foreach ($v in 'FriendlyAppName', 'ApplicationCompany') {
        Remove-ItemProperty $mui -Name "$(Join-Path $dest $n).$v" -ErrorAction SilentlyContinue
    }
}

$shell = New-Object -ComObject WScript.Shell
foreach ($lnkPath in @($startMenu) + $(if ($Desktop) { @($desktopLnk) } else { @() })) {
    $lnk = $shell.CreateShortcut($lnkPath)
    $lnk.TargetPath = Join-Path $dest "kirifiles.exe"
    $lnk.WorkingDirectory = $dest
    $lnk.Description = "kirifiles - a fast file manager"
    $lnk.Save()
}
if ($Default) {
    $app = Join-Path $dest "kirifiles.exe"
    # back up whatever per-user folder verbs exist before overwriting them (once)
    $backup = Join-Path $dest "klasor-acma-yedek.reg"
    $open = (Get-ItemProperty "$classes\Folder\shell\open\command" -ErrorAction SilentlyContinue).'(default)'
    if ((Test-Path "$classes\Folder\shell") -and $open -notlike "*kirifiles*" -and -not (Test-Path $backup)) {
        reg.exe export "HKCU\Software\Classes\Folder\shell" $backup /y | Out-Null
        Write-Host "Your previous folder settings were backed up to $backup"
    }
    Set-Verb "$classes\Folder\shell\open\command" "`"$app`" `"%1`""
    Set-Verb "$classes\Folder\shell\explore\command" "`"$app`" `"%1`""
    Set-Verb "$winE\shell\opennewwindow\command" "`"$app`""
    Set-Verb "$recycleBin\command" "`"$app`" `"shell:RecycleBinFolder`""
    Set-Verb "$thisPc\command" "`"$app`" `"shell:MyComputerFolder`""
    # Windows' own archive handlers stay Explorer's (pointing them here merged "File Explorer"
    # and kirifiles into one "Open with" entry); archives: Settings → Default apps → kirifiles
    foreach ($k in $archiveKeys) {
        if ((Get-ItemProperty "$k\command" -ErrorAction SilentlyContinue).'(default)' -like "*kirifiles*") {
            Remove-Item $k -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    Write-Host "Folders and Win+E and the Recycle Bin and This PC now open in kirifiles. To undo use Settings > Advanced."
}
# KiriLook was stopped for the copy: start it again (Space on the desktop and in Explorer
# needs it running; otherwise it only comes back at the next sign-in or kirifiles launch)
$autostart = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).KiriLook
if ($autostart -or ($running | Where-Object { $_.ProcessName -eq "kirilook" })) {
    Start-Process -FilePath (Join-Path $dest "kirilook.exe") -ArgumentList "--background"
    Write-Host "KiriLook was restarted."
}
Write-Host "Installed to $dest (kirifiles.exe and kirilook.exe)."
Write-Host "Start it from the Start menu: kirifiles. Press Space on a file for KiriLook."
