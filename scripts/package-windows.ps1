param([string]$OutputDirectory, [string]$Installer)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$config = Get-Content -LiteralPath "$root/src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json
$version = $config.version
$name = "AuraWallpaper_${version}_x64"
if (!$Installer) {
    $Installer = Join-Path $root "src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/$name-setup.exe"
}
if ([IO.Path]::GetFileName($Installer) -ne "$name-setup.exe") {
    throw "Expected an x64 setup executable for AuraWallpaper $version."
}
if (!(Test-Path -LiteralPath $Installer -PathType Leaf)) {
    throw "Windows installer missing: $Installer"
}
$Installer = (Resolve-Path -LiteralPath $Installer).Path
if (!$OutputDirectory) {
    $OutputDirectory = Join-Path $root "website/public/downloads/windows/$version/x64"
}
$destination = [IO.Path]::GetFullPath($OutputDirectory)
[void][IO.Directory]::CreateDirectory($destination)
$archive = Join-Path $destination "$name.zip"
$temporary = Join-Path $destination ".$name-$([guid]::NewGuid()).tmp"

Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
try {
    $zip = [IO.Compression.ZipFile]::Open($temporary, [IO.Compression.ZipArchiveMode]::Create)
    try {
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $Installer, "app/$name-setup.exe")
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, "$root/THIRD_PARTY_NOTICES.md", 'app/THIRD_PARTY_NOTICES.md')
    } finally {
        $zip.Dispose()
    }

    $zip = [IO.Compression.ZipFile]::OpenRead($temporary)
    try {
        $entry = $zip.GetEntry("app/$name-setup.exe").Open()
        try {
            $expected = (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash
            if ((Get-FileHash -InputStream $entry -Algorithm SHA256).Hash -ne $expected) {
                throw 'The installer in the ZIP does not match the original.'
            }
        } finally {
            $entry.Dispose()
        }
    } finally {
        $zip.Dispose()
    }

    Move-Item -LiteralPath $temporary -Destination $archive -Force
    Write-Output $archive
} finally {
    if ([IO.File]::Exists($temporary)) { [IO.File]::Delete($temporary) }
}
