param([Parameter(Mandatory)][string]$Installer, [switch]$ExpectMedia)
$ErrorActionPreference = 'Stop'
$root = Join-Path (Split-Path $PSScriptRoot -Parent) '.tooling'
[void][IO.Directory]::CreateDirectory($root)
$directory = Join-Path $root ('install-smoke-' + [guid]::NewGuid().ToString('N'))
$setup = (Resolve-Path -LiteralPath $Installer).Path
$known = @(Get-Process aurawallpaper -ErrorAction SilentlyContinue)
if ($known.Count) { throw 'A running AuraWallpaper already exists. Smoke test must not target it.' }
(Get-AuthenticodeSignature -LiteralPath $setup).Status
$install = Start-Process -FilePath $setup -ArgumentList "/S /D=$directory" -WindowStyle Hidden -Wait -PassThru
if ($install.ExitCode -ne 0) { throw "Installer exit code $($install.ExitCode)" }
$program = Join-Path $directory 'aurawallpaper.exe'
if (!(Test-Path -LiteralPath $program)) { throw 'Installed binary missing' }
$uninstaller = Join-Path $directory 'uninstall.exe'
$userdata = Join-Path $directory 'test-user'
[void][IO.Directory]::CreateDirectory($userdata)
$savedData = $env:AURAWALLPAPER_DATA_DIR
$env:AURAWALLPAPER_DATA_DIR = $userdata
$p = $null
try {
  if ($ExpectMedia) {
    foreach ($name in 'mpv.exe','ffmpeg.exe','ffprobe.exe') {
      $file = Join-Path $directory "tools/$name"
      if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Bundled file missing: $name" }
    }
  }
  $p = Start-Process -FilePath $program -ArgumentList '--background' -WindowStyle Hidden -PassThru
  Start-Sleep -Seconds 4
  $p.Refresh()
  if ($p.HasExited) { throw "Application exited unexpectedly ($($p.ExitCode))" }
  $benchmark = [scriptblock]::Create((Get-Content -LiteralPath (Join-Path $PSScriptRoot 'benchmark.ps1') -Raw))
  & $benchmark -RootProcessId $p.Id -Samples 5 -IntervalSeconds 1 -OutputPath (Join-Path $root 'benchmark-tray.csv')
  $reopen = Start-Process -FilePath $program -WindowStyle Hidden -PassThru
  if (!$reopen.WaitForExit(12000)) { Stop-Process -Id $reopen.Id -ErrorAction SilentlyContinue; throw 'Second instance did not return' }
  $p.Refresh()
  if ($p.MainWindowTitle -ne 'AuraWallpaper') { throw 'Single-instance launch did not open the management window' }
  & $benchmark -RootProcessId $p.Id -Samples 5 -IntervalSeconds 1 -OutputPath (Join-Path $root 'benchmark-open.csv')
  if (!$p.CloseMainWindow()) { throw 'Could not close management window' }
  Start-Sleep -Seconds 3
  $p.Refresh()
  if ($p.HasExited) { throw 'Closing UI also closed the tray core' }
  if ($p.MainWindowTitle -eq 'AuraWallpaper') { throw 'Management window remained open' }
  & $benchmark -RootProcessId $p.Id -Samples 5 -IntervalSeconds 1 -OutputPath (Join-Path $root 'benchmark-reclosed.csv')
  $childCount = @(Import-Csv (Join-Path $root 'benchmark-reclosed.csv') | Where-Object Process -EQ 'msedgewebview2').Count
  if ($childCount -gt 0) { throw 'WebView2 descendants remained after management window closed' }
  if (!(Test-Path -LiteralPath (Join-Path $userdata 'library.sqlite3'))) { throw 'No isolated wallpaper database was created' }
  "Installed x64 app, launched tray, reopened via single-instance, closed management window."
} finally {
  $env:AURAWALLPAPER_DATA_DIR = $savedData
  if ($p -and !$p.HasExited) { Stop-Process -Id $p.Id; $p.WaitForExit() }
  if (Test-Path -LiteralPath $uninstaller) {
    $remove = Start-Process -FilePath $uninstaller -ArgumentList '/S' -WindowStyle Hidden -Wait -PassThru
    if ($remove.ExitCode -ne 0 -or (Test-Path -LiteralPath $program)) { throw "Uninstall did not remove the smoke-test executable" }
    'Uninstall removed executable.'
  }
}
