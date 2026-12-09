param([switch]$Debug, [switch]$WithMedia)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $options = @('--bundles','nsis','--target','x86_64-pc-windows-msvc')
    if ($Debug) { $options += '--debug' }
    if ($WithMedia) {
        foreach ($program in @('mpv.exe','ffprobe.exe','ffmpeg.exe')) {
            if (!(Test-Path -LiteralPath "src-tauri/resources/tools/$program" -PathType Leaf)) {
                throw "Missing media dependency $program"
            }
        }
        $options += @('--config','src-tauri/tauri.media.conf.json')
    }
    pnpm.cmd tauri build @options
    if ($LASTEXITCODE) { throw "Tauri build failed ($LASTEXITCODE)" }
} finally { Pop-Location }
