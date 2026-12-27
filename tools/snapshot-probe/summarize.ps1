# Run from any directory. Specify -Path to summarize a fresh probe run.
param([string[]]$Path = @("$PSScriptRoot/sample.csv", "$PSScriptRoot/sample-2.csv", "$PSScriptRoot/sample-3.csv"))
$ErrorActionPreference = 'Stop'
function Get-ProbePercentile([double[]]$Values, [double]$Percentile) {
    $ordered = @($Values | Sort-Object)
    return $ordered[[Math]::Ceiling($ordered.Count * $Percentile) - 1]
}
$rows = foreach ($file in $Path) {
    $batch = Import-Csv -LiteralPath $file
    if (!$batch) { throw "Empty input $file" }
    foreach ($method in 'nt_full', 'toolhelp', 'toolhelp_metrics') {
        if (@($batch | Where-Object method -eq $method).Count -ne 100) { throw "Missing samples in $file" }
    }
    foreach ($group in ($batch | Group-Object method)) {
        if (($group.Group.round | Sort-Object -Unique).Count -ne 100) { throw "Invalid rounds in $file" }
    }
    $batch
}
foreach ($group in ($rows | Group-Object method)) {
    $data = $group.Group
    $ms = @($data | ForEach-Object { [double]$_.elapsed_us / 1000 })
    $coverage = if ($group.Name -eq 'toolhelp_metrics') {
        $pairs = ($data | Measure-Object metric_pairs -Sum).Sum
        [Math]::Round(100 * $pairs / ($data | Measure-Object entries -Sum).Sum, 2)
    }
    [pscustomobject]@{
        Method = $group.Name
        N = $data.Count
        P50ms = [Math]::Round((Get-ProbePercentile $ms 0.50), 3)
        P95ms = [Math]::Round((Get-ProbePercentile $ms 0.95), 3)
        P99ms = [Math]::Round((Get-ProbePercentile $ms 0.99), 3)
        MaxMs = [Math]::Round(($ms | Measure-Object -Maximum).Maximum, 3)
        EntriesMin = ($data | Measure-Object entries -Minimum).Minimum
        EntriesMax = ($data | Measure-Object entries -Maximum).Maximum
        MedianEntries = Get-ProbePercentile $data.entries 0.50
        MedianPairs = Get-ProbePercentile $data.metric_pairs 0.50
        CoveragePct = $coverage
        MedianNtBytes = Get-ProbePercentile $data.nt_bytes 0.50
    }
}
