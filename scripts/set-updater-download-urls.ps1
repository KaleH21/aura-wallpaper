param(
    [Parameter(Mandatory)][string]$Repository,
    [Parameter(Mandatory)][string]$Tag,
    [string]$GitHubCli = 'gh'
)
$ErrorActionPreference = 'Stop'
$directory = Join-Path ([IO.Path]::GetTempPath()) ("aura-updater-" + [guid]::NewGuid())
[void][IO.Directory]::CreateDirectory($directory)
$path = Join-Path $directory 'latest.json'
try {
    & $GitHubCli release download $Tag --repo $Repository --pattern latest.json --dir $directory
    if ($LASTEXITCODE) { throw 'Could not download the update manifest.' }
    $manifest = Get-Content -LiteralPath $path -Raw | ConvertFrom-Json
    if ("v$($manifest.version.TrimStart('v'))" -cne $Tag) { throw 'Manifest version does not match the release tag.' }

    foreach ($platform in $manifest.platforms.PSObject.Properties) {
        $entry = $platform.Value
        $url = [uri]$entry.url
        $expectedPath = "/$Repository/releases/download/$Tag/"
        if ($url.Scheme -eq 'https' -and $url.Host -eq 'github.com' -and $url.AbsolutePath.StartsWith($expectedPath)) {
            continue
        }
        $prefix = "/repos/$Repository/releases/assets/"
        if ($url.Scheme -ne 'https' -or $url.Host -ne 'api.github.com' -or !$url.AbsolutePath.StartsWith($prefix)) {
            throw "Unexpected updater asset URL for $($platform.Name)."
        }
        $id = $url.AbsolutePath.Substring($prefix.Length)
        if ($id -notmatch '^\d+$') { throw 'Invalid updater asset ID.' }
        $download = & $GitHubCli api "repos/$Repository/releases/assets/$id" --jq .browser_download_url
        if ($LASTEXITCODE -or !$download) { throw "Could not resolve updater asset $id." }
        $downloadUrl = [uri]$download
        if ($downloadUrl.Scheme -ne 'https' -or $downloadUrl.Host -ne 'github.com' -or
            !$downloadUrl.AbsolutePath.StartsWith($expectedPath)) {
            throw "Updater asset $id does not belong to $Tag."
        }
        $entry.url = $download
    }

    [IO.File]::WriteAllText($path, ($manifest | ConvertTo-Json -Depth 12))
    & $GitHubCli release upload $Tag $path --repo $Repository --clobber
    if ($LASTEXITCODE) { throw 'Could not upload the updated manifest.' }
} finally {
    if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
    [IO.Directory]::Delete($directory)
}
