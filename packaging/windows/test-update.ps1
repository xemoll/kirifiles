param(
    [Parameter(Mandatory)][string]$ReleaseDirectory,
    [Parameter(Mandatory)][string]$PreviousPortable
)
$ErrorActionPreference = 'Stop'
$ReleaseDirectory = (Resolve-Path -LiteralPath $ReleaseDirectory).Path
$PreviousPortable = (Resolve-Path -LiteralPath $PreviousPortable).Path
if ((Get-FileHash -LiteralPath $PreviousPortable).Hash -ne '475BB30B88D7FA56A8B55F62AE5EDFE9F06DB28C598910FCAC459033B1C7322D') {
    throw 'The baseline must be the published Kiri Files 0.1.1 portable ZIP'
}
$Assets = (Get-Content -LiteralPath (Join-Path $ReleaseDirectory 'releases.win.json') -Raw | ConvertFrom-Json).Assets
$Full = @($Assets | Where-Object Type -eq 'Full')
if ($Full.Count -ne 1) { throw 'Expected one full update package' }
$Run = Join-Path ([IO.Path]::GetTempPath()) ('Kiri update ' + [guid]::NewGuid().ToString('N'))
$Install = Join-Path $Run 'App'
$Expected = Join-Path $Run 'Expected'
$Profile = Join-Path $Install 'data'
$Log = Join-Path $Run 'update.log'
Expand-Archive -LiteralPath $PreviousPortable -DestinationPath $Install
Expand-Archive -LiteralPath (Join-Path $ReleaseDirectory 'kirifiles-win-Portable.zip') -DestinationPath $Expected
if (-not (Test-Path -LiteralPath (Join-Path $Install '.portable') -PathType Leaf)) { throw 'The baseline is not portable' }
[xml]$BaselineManifest = Get-Content -LiteralPath (Join-Path $Install 'current/sq.version') -Raw
if ($BaselineManifest.package.metadata.version -ne '0.1.1') { throw 'The baseline manifest has the wrong version' }
New-Item -ItemType Directory -Path $Profile | Out-Null
Set-Content -LiteralPath (Join-Path $Profile 'settings.toml') -Value 'language = "ru-RU"' -Encoding utf8
$Sentinel = Join-Path $Profile 'owner-note.txt'
Set-Content -LiteralPath $Sentinel -Value 'Keep this file and its contents.' -Encoding utf8
$Before = (Get-FileHash -LiteralPath $Sentinel).Hash
Set-Content -LiteralPath (Join-Path $Install 'current/obsolete-update-fixture.txt') -Value 'Remove this file when replacing the payload.' -Encoding utf8
try {
    $Package = Join-Path $ReleaseDirectory $Full[0].FileName
    $Arguments = @('--silent', '--rootDir', ('"' + $Install + '"'), '--log', ('"' + $Log + '"'), 'apply', '--norestart', '--package', ('"' + $Package + '"'))
    $Process = Start-Process -FilePath (Join-Path $Install 'Update.exe') -ArgumentList $Arguments -Wait -PassThru
    if ($Process.ExitCode -ne 0) { throw "Updater exited with $($Process.ExitCode)" }
    $Payload = Join-Path $Expected 'current'
    $Applied = Join-Path $Install 'current'
    $ExpectedPaths = @(Get-ChildItem -LiteralPath $Payload -File -Recurse | ForEach-Object { [IO.Path]::GetRelativePath($Payload, $_.FullName) } | Sort-Object)
    $AppliedPaths = @(Get-ChildItem -LiteralPath $Applied -File -Recurse | ForEach-Object { [IO.Path]::GetRelativePath($Applied, $_.FullName) } | Sort-Object)
    if (Compare-Object $ExpectedPaths $AppliedPaths) { throw 'The updated payload has missing or obsolete files' }
    foreach ($File in Get-ChildItem -LiteralPath $Payload -File -Recurse) {
        $Relative = [IO.Path]::GetRelativePath($Payload, $File.FullName)
        if ($Relative -eq 'sq.version') { continue }
        $Target = Join-Path $Applied $Relative
        if ((Get-FileHash -LiteralPath $File.FullName).Hash -ne (Get-FileHash -LiteralPath $Target).Hash) { throw "Updated file differs: $Relative" }
    }
    [xml]$Manifest = Get-Content -LiteralPath (Join-Path $Applied 'sq.version') -Raw
    if ($Manifest.package.metadata.version -ne $Full[0].Version) { throw 'The applied manifest has the wrong version' }
    if ((Get-FileHash -LiteralPath $Sentinel).Hash -ne $Before) { throw 'The profile file changed' }
    if (-not (Select-String -LiteralPath (Join-Path $Profile 'settings.toml') -SimpleMatch 'language = "ru-RU"' -Quiet)) { throw 'The language setting changed' }
    if (-not (Test-Path -LiteralPath (Join-Path $Install '.portable') -PathType Leaf)) { throw 'The portable marker was removed' }
    if (-not (Test-Path -LiteralPath (Join-Path $Install 'Kiri Files.exe') -PathType Leaf)) { throw 'The portable launcher was removed' }
    Write-Output "PASS Windows portable 0.1.1 -> $($Full[0].Version), native updater, exact payload, preserved profile"
} catch {
    if (Test-Path -LiteralPath $Log) { Get-Content -LiteralPath $Log | Write-Output }
    throw
}
