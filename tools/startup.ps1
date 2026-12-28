param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [switch]$Search,
    [switch]$Inspect,
    [switch]$Modules,
    [switch]$ShowSamples,
    [ValidateRange(1,100)][int]$Runs = 10
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$paths = @((Resolve-Path -LiteralPath $Exe).Path)
if ($Baseline) { $paths += (Resolve-Path -LiteralPath $Baseline).Path }
$results = @{}
$labels = @('nonempty list query')
$withSearch = $Search -or $Inspect
if ($withSearch) { $labels += 'filtered list after typing p' }
if ($Inspect) { $labels += 'first selection', 'first Details including path' }
$labels += 'process start returned', 'visible window detected'
if ($withSearch) { $labels += 'first search after list ready' }
foreach ($path in $paths) {
    $results[$path] = @{}
    foreach ($label in $labels) { $results[$path][$label] = @() }
    [void][PulseSmoke]::Startup($path,$withSearch,$Inspect.IsPresent)
}
for ($i=0; $i -lt $Runs; $i++) {
    if ($i % 2 -eq 1) { [array]::Reverse($paths) }
    foreach ($path in $paths) {
        $times = [PulseSmoke]::Startup($path,$withSearch,$Inspect.IsPresent)
        # Pair the two checkpoints within each launch. Subtracting separate
        # percentiles would mix timings from unrelated processes.
        if ($withSearch) { $times += ($times[1] - $times[0]) }
        for ($j=0;$j -lt $labels.Count;$j++) { $results[$path][$labels[$j]] += $times[$j] }
    }
    if ($i % 2 -eq 1) { [array]::Reverse($paths) }
}
foreach ($path in $paths) {
    foreach ($label in $labels) {
        $samples = $results[$path][$label]
        $sorted = @($samples | Sort-Object)
        if ($ShowSamples) { "$path $label (ms) " + (($samples | ForEach-Object { "{0:F2}" -f $_ }) -join ' ') }
        $mid = ($sorted[[math]::Floor(($Runs-1)/2)] + $sorted[[math]::Floor($Runs/2)]) / 2
        "{0}  {1} warm launches, {2} in ms, median {3:F1}, p95 {4:F1}, range {5:F1}-{6:F1}" -f $path,$Runs,$label,$mid,$sorted[([math]::Ceiling(0.95*$Runs)-1)],$sorted[0],$sorted[-1]
    }
}
if ($Modules) {
    # Keep module enumeration separate from the timed startup samples.
    $optional = 'pdh.dll','version.dll','shell32.dll','wintrust.dll','crypt32.dll','bcrypt.dll'
    foreach ($path in $paths) {
        $info = New-Object Diagnostics.ProcessStartInfo($path)
        $info.UseShellExecute = $false
        $info.WindowStyle = 'Hidden'
        $p = [Diagnostics.Process]::Start($info)
        try {
            if (!$p.WaitForInputIdle(5000)) { throw "Window did not become ready for $path" }
            Start-Sleep -Milliseconds 1100
            $p.Refresh()
            $loaded = @($p.Modules | Where-Object { $_.ModuleName -in $optional } | Select-Object -ExpandProperty ModuleName)
            $found = if ($loaded.Count) { $loaded -join ', ' } else { 'none' }
            "{0}  {1} modules, {2:F2} MiB private, optional libraries loaded = {3}" -f $path,$p.Modules.Count,($p.PrivateMemorySize64 / 1MB),$found
        } finally {
            if (!$p.HasExited) {
                [void]$p.CloseMainWindow()
                if (!$p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() }
            }
            $p.Dispose()
        }
    }
}
