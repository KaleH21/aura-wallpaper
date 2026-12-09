$ErrorActionPreference = 'Stop'
foreach ($command in @('node.exe', 'pnpm.cmd', 'rustc.exe', 'cargo.exe')) {
    Get-Command $command -ErrorAction Stop | Out-Null
}
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    pnpm.cmd install --frozen-lockfile
    if ($LASTEXITCODE) { throw "pnpm install failed ($LASTEXITCODE)" }
    cargo fetch --locked --manifest-path src-tauri/Cargo.toml
    if ($LASTEXITCODE) { throw "cargo fetch failed ($LASTEXITCODE)" }
} finally { Pop-Location }
