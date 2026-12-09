param([string]$Destination, [string]$ArchiveDirectory)
$ErrorActionPreference = 'Stop'
if (!$Destination) {
    $Destination = Join-Path (Split-Path $PSScriptRoot -Parent) 'src-tauri/resources/tools'
}
$destinationPath = [IO.Path]::GetFullPath($Destination)
$staging = Join-Path ([IO.Path]::GetTempPath()) ("aurawallpaper-" + [guid]::NewGuid())
[void][IO.Directory]::CreateDirectory($staging)
[void][IO.Directory]::CreateDirectory($destinationPath)
$archives = @(
    @{
        Name = 'mpv'
        Url = 'https://github.com/mpv-player/mpv/releases/download/v0.41.0/mpv-v0.41.0-x86_64-pc-windows-msvc.zip'
        Sha256 = '4e197f729f5071c6772f35fffd96e0f36e3e8a044bd9479b136bb09b7c6a80ff'
        Programs = @('mpv.exe')
    },
    @{
        Name = 'ffmpeg'
        Url = 'https://github.com/GyanD/codexffmpeg/releases/download/8.0.1/ffmpeg-8.0.1-essentials_build.zip'
        Sha256 = 'e2aaeaa0fdbc397d4794828086424d4aaa2102cef1fb6874f6ffd29c0b88b673'
        Programs = @('ffmpeg.exe','ffprobe.exe')
    }
)
try {
    $notices = Join-Path $staging 'licenses'
    $verifiedFiles = foreach ($archive in $archives) {
        $archiveName = $archive.Name + '.zip'
        if ($ArchiveDirectory) {
            $zip = Join-Path $ArchiveDirectory $archiveName
        } else {
            $zip = Join-Path $staging $archiveName
            curl.exe --fail --silent --show-error --location --retry 2 --connect-timeout 15 --max-time 600 --proto '=https' --proto-redir '=https' $archive.Url -o $zip
            if ($LASTEXITCODE) { throw "Could not download $($archive.Name)" }
        }
        if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $archive.Sha256) {
            throw "Checksum mismatch for $($archive.Name)."
        }
        $expanded = Join-Path $staging $archive.Name
        Expand-Archive -LiteralPath $zip -DestinationPath $expanded
        foreach ($name in $archive.Programs) {
            $file = @(Get-ChildItem -LiteralPath $expanded -File -Recurse -Filter $name)
            if ($file.Count -ne 1) { throw "Archive does not uniquely contain $name" }
            $file[0].FullName
        }
        if ($archive.Name -eq 'mpv') {
            Get-ChildItem -LiteralPath $expanded -File -Recurse -Filter '*.dll' | ForEach-Object FullName
        }
        $noticeDirectory = Join-Path $notices $archive.Name
        foreach ($file in (Get-ChildItem -LiteralPath $expanded -File -Recurse)) {
            if ($file.Name -notmatch '^(copyright|copying|licen[cs]e|notice|readme)([._-].*)?$') { continue }
            $relative = $file.FullName.Substring($expanded.Length + 1)
            $noticePath = Join-Path $noticeDirectory $relative
            [void][IO.Directory]::CreateDirectory((Split-Path $noticePath -Parent))
            Copy-Item -LiteralPath $file.FullName -Destination $noticePath
        }
    }
    Copy-Item -LiteralPath $verifiedFiles -Destination $destinationPath
    if (Test-Path -LiteralPath $notices -PathType Container) {
        Copy-Item -LiteralPath $notices -Destination $destinationPath -Recurse -Force
    }
    Write-Output "Media tools staged in $destinationPath."
} finally {
    $verified = [IO.Path]::GetFullPath($staging)
    if ((Split-Path $verified -Parent) -eq [IO.Path]::GetTempPath().TrimEnd('\') -and
        (Split-Path $verified -Leaf) -match '^aurawallpaper-[0-9a-f-]{36}$') {
        Remove-Item -LiteralPath $verified -Recurse -Force
    }
}
