$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    pnpm.cmd tauri dev
    if ($LASTEXITCODE) { throw "Tauri dev failed ($LASTEXITCODE)" }
} finally { Pop-Location }
