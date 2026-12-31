param(
    [string]$BinaryDirectory,
    [string]$OutputDirectory,
    [string]$Vpk = 'vpk'
)
$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
if (-not $BinaryDirectory) { $BinaryDirectory = Join-Path $Root 'target/release' }
if (-not $OutputDirectory) { $OutputDirectory = Join-Path $Root 'target/windows-release' }
$Version = (Select-String -Path (Join-Path $Root 'Cargo.toml') -Pattern '^version = "([^"]+)"' | Select-Object -First 1).Matches.Groups[1].Value
if (-not ((& $Vpk --help) -match 'CLI 1\.2\.161')) { throw 'Velopack CLI 1.2.161 is required' }
$Binaries = @('kirifiles.exe', 'kirilook.exe', 'kirifiles-shellguard.exe', 'kirifiles-elevated.exe', 'kirifiles_dialog.dll')
foreach ($Name in $Binaries + @('kirifiles-launcher.exe')) {
    if (-not (Test-Path -LiteralPath (Join-Path $BinaryDirectory $Name) -PathType Leaf)) { throw "Missing $Name" }
}
$Launcher = (Resolve-Path (Join-Path $BinaryDirectory 'kirifiles-launcher.exe')).Path
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
$OutputDirectory = (Resolve-Path $OutputDirectory).Path
$Stage = Join-Path $OutputDirectory ([guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $Stage | Out-Null
$Payload = Join-Path $Stage 'app'
New-Item -ItemType Directory -Path $Payload | Out-Null
try {
    foreach ($Name in $Binaries) { Copy-Item -LiteralPath (Join-Path $BinaryDirectory $Name) -Destination $Payload }
    foreach ($Name in @('LICENSE', 'README.md', 'UPSTREAM.md', 'PRIVACY.md', 'SECURITY.md', 'CONTRIBUTING.md', 'THIRD-PARTY-NOTICES.md')) {
        Copy-Item -LiteralPath (Join-Path $Root $Name) -Destination $Payload
    }
    Copy-Item -LiteralPath (Join-Path $Root 'licenses') -Destination $Payload -Recurse
    Copy-Item -LiteralPath (Join-Path $Root 'docs') -Destination $Payload -Recurse
    Copy-Item -LiteralPath (Join-Path $Root 'scripts/install.ps1') -Destination $Payload
    Copy-Item -LiteralPath (Join-Path $Root 'scripts/vpk-sign.ps1') -Destination $Stage
    Copy-Item -LiteralPath $Launcher -Destination (Join-Path $Stage 'launcher.exe')
    Push-Location $Stage
    try {
        & $Vpk '[win]' pack --packId kirifiles --packVersion $Version --packTitle 'Kiri Files' `
            --packAuthors 'Kiri Files contributors, RustyFiles contributors' --packDir $Payload `
            --mainExe kirifiles.exe --runtime win-x64 --channel win --outputDir $OutputDirectory `
            --icon (Join-Path $Root 'crates/rf-app/assets/kirifiles.ico') --delta None --skip-updates --yes `
            --signParallel 1 --signTemplate 'pwsh -NoProfile -File vpk-sign.ps1 launcher.exe {{file}}'
    } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw "Velopack failed with $LASTEXITCODE" }
    python (Join-Path $Root 'packaging/prepare_release.py') $OutputDirectory win $Version
    if ($LASTEXITCODE -ne 0) { throw 'Release preparation failed' }
    python (Join-Path $Root 'packaging/verify_release.py') $OutputDirectory win $Version
    if ($LASTEXITCODE -ne 0) { throw 'Release verification failed' }
    $Portable = Join-Path $OutputDirectory 'kirifiles-win-Portable.zip'
    $Zip = [IO.Compression.ZipFile]::OpenRead($Portable)
    try {
        $Entry = $Zip.GetEntry('Kiri Files.exe')
        if (-not $Entry) { throw 'Portable launcher is missing' }
        $Stream = $Entry.Open()
        try { $PackedHash = (Get-FileHash -InputStream $Stream).Hash } finally { $Stream.Dispose() }
        if ($PackedHash -ne (Get-FileHash -LiteralPath $Launcher).Hash) { throw 'Portable launcher does not match the source-built launcher' }
    } finally { $Zip.Dispose() }
} finally {
    Remove-Item -LiteralPath $Stage -Recurse -Force
}
