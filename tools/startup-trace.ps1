param(
    [string]$Exe = "$PSScriptRoot\..\target\trace\release\pulse.exe",
    [ValidateRange(1,100)][int]$Runs = 5,
    [string]$Baseline,
    [switch]$Summary
)
$ErrorActionPreference = 'Stop'
$path = (Resolve-Path -LiteralPath $Exe).Path
# Both clocks use Windows' performance counter. Raw event times and launch
# offsets are in microseconds. The optional summary converts them to ms.
$paths = @($path)
if ($Baseline) { $paths += (Resolve-Path -LiteralPath $Baseline).Path }
$log = [IO.Path]::GetTempFileName()
function Measure-PulseLaunch([string]$image) {
    [IO.File]::WriteAllText($log, '')
    $info = New-Object Diagnostics.ProcessStartInfo($image)
    $info.UseShellExecute = $false
    $info.WindowStyle = 'Hidden'
    $info.EnvironmentVariables['PULSE_STARTUP_LOG'] = $log
    $begin = [Diagnostics.Stopwatch]::GetTimestamp()
    $p = [Diagnostics.Process]::Start($info)
    $started = [Diagnostics.Stopwatch]::GetTimestamp()
    try {
        $timer = [Diagnostics.Stopwatch]::StartNew()
        while (!(Get-Content -LiteralPath $log -Tail 1 -ErrorAction SilentlyContinue)) {
            if ($p.HasExited -or $timer.ElapsedMilliseconds -gt 8000) {
                throw 'No list paint recorded. Check the startup-trace feature and use a standard light or dark theme.'
            }
            Start-Sleep -Milliseconds 40
        }
        $line = Get-Content -LiteralPath $log -Tail 1
        if ($line -match '^qpc=(\d+) (.+)$') {
            $counter = [long]$Matches[1]
            $events = $Matches[2]
            $factor = 1000000.0 / [Diagnostics.Stopwatch]::Frequency
            $spawn = [math]::Round(($started - $begin) * $factor)
            $entry = [math]::Round(($counter - $begin) * $factor)
            "spawn=$spawn entry=$entry $events"
        } else {
            $line
        }
    } finally {
        if (!$p.HasExited) {
            [void]$p.CloseMainWindow()
            if (!$p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() }
        }
        $p.Dispose()
    }
}
try {
    $samples = @{}
    foreach ($image in $paths) { $samples[$image] = @() }
    for ($i=0; $i -lt $Runs; $i++) {
        foreach ($image in $paths) {
            $line = Measure-PulseLaunch $image
            if (!$Summary) {
                if ($Baseline) { "$image $line" } else { $line }
                continue
            }
            $times = @{}
            foreach ($m in [regex]::Matches($line,'(\w+)=(\d+)')) {
                # More than one process scan may complete before the first paint.
                $name = $m.Groups[1].Value
                if (!$times.ContainsKey($name)) { $times[$name] = [long]$m.Groups[2].Value }
            }
            foreach ($required in 'entry','window','nav_ready','columns','visuals','layout','scan','scanned','paint') {
                if (!$times.ContainsKey($required)) { throw "Missing $required in $image trace. Rebuild with startup-trace." }
            }
            $samples[$image] += [pscustomobject][ordered]@{
                'Launch to main' = $times.entry
                'Main to window' = $times.window
                'Create controls' = $times.nav_ready - $times.window
                'Configure controls and columns' = $times.columns - $times.nav_ready
                'Fonts and theme' = $times.visuals - $times.columns
                'Finish initial layout' = $times.layout - $times.visuals
                'Window to layout complete' = $times.layout - $times.window
                'Layout to populated paint' = $times.paint - $times.layout
                'First scan (overlaps UI work)' = $times.scanned - $times.scan
                'Main to populated paint' = $times.paint
                'Launch to populated paint' = $times.entry + $times.paint
            }
        }
        [array]::Reverse($paths)
    }
    if ($Summary) {
        foreach ($image in $samples.Keys | Sort-Object) {
            "$image | $Runs launches | elapsed ms"
            foreach ($name in $samples[$image][0].PSObject.Properties.Name) {
                $values = @($samples[$image] | ForEach-Object { $_.$name } | Sort-Object)
                $mid = ($values[[math]::Floor(($Runs-1)/2)] + $values[[math]::Floor($Runs/2)]) / 2000.0
                $p95 = $values[[math]::Ceiling(.95*$Runs)-1] / 1000.0
                "{0,-35} median {1,8:F2}   p95 {2,8:F2}" -f $name,$mid,$p95
            }
        }
    }
} finally {
    Remove-Item -LiteralPath $log
}
