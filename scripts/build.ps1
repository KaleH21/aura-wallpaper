param([switch]$Debug, [switch]$WithMedia, [string]$DownloadDirectory)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $options = @('--bundles','nsis','--target','x86_64-pc-windows-msvc')
    if ($Debug) { $options += '--debug' }
    if (!$Debug -or $WithMedia) {
        & "$PSScriptRoot/media-tools.ps1"
        $options += @('--config','src-tauri/tauri.media.conf.json')
    }
    pnpm.cmd tauri build @options
    if ($LASTEXITCODE) { throw "Tauri build failed ($LASTEXITCODE)" }
    if (!$Debug) {
        $packageOptions = @{}
        if ($DownloadDirectory) { $packageOptions.OutputDirectory = $DownloadDirectory }
        & "$PSScriptRoot/package-windows.ps1" @packageOptions
    }
} finally { Pop-Location }
