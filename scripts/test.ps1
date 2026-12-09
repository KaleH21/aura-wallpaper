$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    foreach ($task in @('lint', 'typecheck', 'test', 'build')) {
        pnpm.cmd $task
        if ($LASTEXITCODE) { throw "pnpm $task failed ($LASTEXITCODE)" }
    }
    cargo fmt --manifest-path src-tauri/Cargo.toml --check
    if ($LASTEXITCODE) { throw "cargo fmt failed ($LASTEXITCODE)" }
    cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
    if ($LASTEXITCODE) { throw "cargo clippy failed ($LASTEXITCODE)" }
    cargo test --locked --manifest-path src-tauri/Cargo.toml
    if ($LASTEXITCODE) { throw "cargo test failed ($LASTEXITCODE)" }
} finally { Pop-Location }
