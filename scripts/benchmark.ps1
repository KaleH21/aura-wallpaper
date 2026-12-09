param(
    [Parameter(Mandatory)][ValidateRange(1,2147483647)][int]$RootProcessId,
    [ValidateRange(2,3600)][int]$Samples = 30,
    [ValidateRange(1,60)][int]$IntervalSeconds = 2,
    [string]$OutputPath = 'aurawallpaper-benchmark.csv'
)
$ErrorActionPreference = 'Stop'
$logicalProcessors = (Get-CimInstance Win32_ComputerSystem).NumberOfLogicalProcessors
$previous = @{}
$records = for ($i = 0; $i -lt $Samples; $i++) {
    $tree = @(Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId)
    $ids = [Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($RootProcessId)
    do {
        $count = $ids.Count
        foreach ($entry in $tree) {
            if ($ids.Contains($entry.ParentProcessId)) { [void]$ids.Add($entry.ProcessId) }
        }
    } while ($count -ne $ids.Count)
    $now = [DateTime]::UtcNow
    $processes = @(Get-Process -Id ([int[]]$ids) -ErrorAction SilentlyContinue)
    if (!$processes.Where({ $_.Id -eq $RootProcessId })) { throw 'AuraWallpaper has exited.' }
    foreach ($process in $processes) {
        $key = "$($process.Id)-$($process.StartTime.Ticks)"
        $cpu = if ($previous.ContainsKey($key)) {
            $last = $previous[$key]
            100 * ($process.TotalProcessorTime.TotalSeconds - $last.Cpu) / (($now - $last.Time).TotalSeconds * $logicalProcessors)
        }
        $previous[$key] = @{ Time = $now; Cpu = $process.TotalProcessorTime.TotalSeconds }
        [pscustomobject]@{
            Timestamp = $now.ToString('o'); Sample = $i; Process = $process.ProcessName; ProcessId = $process.Id
            WorkingSetBytes = $process.WorkingSet64; PrivateBytes = $process.PrivateMemorySize64; CpuPercent = if ($null -ne $cpu) { $cpu.ToString([Globalization.CultureInfo]::InvariantCulture) }
        }
    }
    if ($i -lt $Samples - 1) { Start-Sleep -Seconds $IntervalSeconds }
}
$records | Export-Csv -LiteralPath $OutputPath -NoTypeInformation
