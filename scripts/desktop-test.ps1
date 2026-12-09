param(
    [Parameter(Mandatory)][string]$ToolsDirectory
)
$ErrorActionPreference = 'Stop'
$env:AURAWALLPAPER_TEST_TOOLS = (Resolve-Path -LiteralPath $ToolsDirectory).Path
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    cargo test --locked --manifest-path src-tauri/Cargo.toml --lib native_workerw_video -- --ignored
    if ($LASTEXITCODE) { throw "Native desktop test failed ($LASTEXITCODE)" }
} finally { Pop-Location }
