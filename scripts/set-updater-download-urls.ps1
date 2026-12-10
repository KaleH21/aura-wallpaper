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
    $releaseId = & $GitHubCli release view $Tag --repo $Repository --json databaseId --jq .databaseId
    if ($LASTEXITCODE -or $releaseId -notmatch '^\d+$') { throw "Could not resolve release $Tag." }
    $releaseJson = & $GitHubCli api "repos/$Repository/releases/$releaseId"
    if ($LASTEXITCODE) { throw "Could not list assets for $Tag." }
    $release = $releaseJson | ConvertFrom-Json
    if ($release.tag_name -cne $Tag) { throw 'GitHub returned the wrong release.' }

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
        $asset = $release.assets | Where-Object { $_.id -eq $id }
        if (!$asset -or $asset.state -ne 'uploaded') {
            throw "Updater asset $id does not belong to $Tag."
        }
        # GitHub assigns draft assets temporary download paths until publication.
        $entry.url = "https://github.com$expectedPath$([uri]::EscapeDataString($asset.name))"
    }

    [IO.File]::WriteAllText($path, ($manifest | ConvertTo-Json -Depth 12))
    & $GitHubCli release upload $Tag $path --repo $Repository --clobber
    if ($LASTEXITCODE) { throw 'Could not upload the updated manifest.' }
} finally {
    if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
    [IO.Directory]::Delete($directory)
}
