$tool = Join-Path (Split-Path $PSScriptRoot -Parent) '.tooling'
$env:RUSTUP_HOME = Join-Path $tool 'rustup'
$env:CARGO_HOME = Join-Path $tool 'cargo'
$env:XWIN_CACHE_DIR = Join-Path $tool 'xwin-cache'
$env:Path = "$env:CARGO_HOME\bin;$(Join-Path $tool 'llvm');$(Join-Path $tool 'xwin');$env:Path"
$values = cargo xwin env --target x86_64-pc-windows-msvc
if ($LASTEXITCODE) { throw 'Cargo xwin could not resolve the local SDK' }
foreach ($line in $values) {
  if ($line -match '^export (\w+)="(.*)";$' -and $matches[1] -notin @('PATH','CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUNNER')) {
    [Environment]::SetEnvironmentVariable($matches[1], $matches[2], 'Process')
  }
}
$env:RC = Join-Path $tool 'llvm/llvm-rc.exe'
$env:INCLUDE = ((@('crt/include','sdk/include/ucrt','sdk/include/um','sdk/include/shared','sdk/include/winrt') | ForEach-Object { Join-Path $env:XWIN_CACHE_DIR "xwin/$_" }) -join ';')
$env:CARGO_BUILD_JOBS = '4'
# The local xwin CRT libraries reference PDBs that are absent from the SDK cache.
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS += ' -C link-arg=/ignore:4099'
$env:RUSTDOCFLAGS = '-C linker=lld-link ' + $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
Write-Output 'The local x64 Rust and Windows SDK environment is ready.'
