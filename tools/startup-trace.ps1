param(
    [string]$Exe = "$PSScriptRoot\..\target\trace\release\pulse.exe",
    [ValidateRange(1,100)][int]$Runs = 5,
    [string]$Baseline,
    [switch]$Summary,
    [switch]$ShowSamples,
    [switch]$Search,
    [ValidateRange(0,128)][int]$Display = 0,
    [switch]$Loaded
)
$ErrorActionPreference = 'Stop'
if ($Display -and !$Search) {throw '-Display requires -Search.'}
if ($ShowSamples -and !$Summary) {throw '-ShowSamples requires -Summary. Omit both for raw traces.'}
if ($Search) {
    Add-Type -AssemblyName System.Drawing
    Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs","$PSScriptRoot\FrameTiming.cs"
}
$measureCpu=$Loaded -or ($Search -and $Summary)
if ($measureCpu) {Add-Type -Path "$PSScriptRoot\TimingLoad.cs"}
$load=$null
$path = (Resolve-Path -LiteralPath $Exe).Path
# Both clocks use Windows' performance counter. Raw event times and launch
# offsets are in microseconds. The optional summary converts them to ms.
$paths = @($path)
if ($Baseline) { $paths += (Resolve-Path -LiteralPath $Baseline).Path }
$log = [IO.Path]::GetTempFileName()
function Measure-PulseLaunch([string]$image) {
    [IO.File]::WriteAllText($log, '')
    if ($Search) {
        return [PulseSmoke]::SearchTrace($image,$Display,$log)
    }
    $info = New-Object Diagnostics.ProcessStartInfo($image)
    $info.UseShellExecute = $false
    $info.WindowStyle = 'Hidden'
    $info.EnvironmentVariables['PULSE_STARTUP_LOG'] = $log
    $info.EnvironmentVariables.Remove('PULSE_TRACE_SEARCH')
    $begin = [Diagnostics.Stopwatch]::GetTimestamp()
    $p = [Diagnostics.Process]::Start($info)
    $started = [Diagnostics.Stopwatch]::GetTimestamp()
    try {
        $timer = [Diagnostics.Stopwatch]::StartNew()
        while (!(Get-Content -LiteralPath $log -Tail 1 -ErrorAction SilentlyContinue)) {
            if ($p.HasExited -or $timer.ElapsedMilliseconds -gt 8000) {
                throw 'No list paint recorded. Use a matching startup-trace build.'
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
    if ($Summary) {
        'Diagnostic observations only. Use frame-timing.ps1 on the portable executable for acceptance.'
        if ($Search) {"Typed search | display $Display (0 uses Windows placement) | includes placement and desktop readback"}
        foreach ($image in $paths) {"$image | SHA-256 $((Get-FileHash -LiteralPath $image).Hash)"}
    }
    if ($measureCpu) {
        $load=[TimingLoad]::new($Loaded.IsPresent)
        if ($Loaded) {Start-Sleep -Seconds 4}
    }
    $samples = @{}
    foreach ($image in $paths) { $samples[$image] = @() }
    for ($i=0; $i -lt $Runs; $i++) {
        foreach ($image in $paths) {
            $line = Measure-PulseLaunch $image
            if (!$Summary -and !$Search) {
                if ($Baseline) { "$image $line" } else { $line }
                continue
            }
            $times = @{}
            $filteredPaint = $null
            foreach ($m in [regex]::Matches($line,'(\w+)=(\d+)')) {
                # More than one process scan may complete before the first paint.
                $name = $m.Groups[1].Value
                if ($Search -and $name -in 'filter_start','filter_end' -and $times.ContainsKey($name)) {
                    throw "Multiple $name events. Expected one typed search."
                }
                if ($name -eq 'paint' -and $times.ContainsKey('filter_end') -and $null -eq $filteredPaint) {
                    $filteredPaint=[long]$m.Groups[2].Value
                }
                if (!$times.ContainsKey($name)) { $times[$name] = [long]$m.Groups[2].Value }
            }
            foreach ($required in 'entry','window','nav_ready','columns','visuals','layout','scan','scanned','paint') {
                if (!$times.ContainsKey($required)) { throw "Missing $required in $image trace. Rebuild with startup-trace." }
            }
            $stages = [ordered]@{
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
            if ($Search) {
                foreach ($required in 'spawn','window_seen','rows_seen','input','filtered','desktop','filter_start','filter_end','tips','update') {
                    if (!$times.ContainsKey($required)) {throw "Missing $required in search trace."}
                }
                if ($null -eq $filteredPaint) {throw 'No populated paint after filtering.'}
                if ($times.spawn -gt $times.window_seen -or $times.window_seen -gt $times.rows_seen -or
                    $times.rows_seen -gt $times.input -or $times.entry -gt $times.window_seen -or
                    $times.paint -gt $times.filter_start) {throw 'Out-of-order launch observations.'}
                $stages['Launch to input posted']=$times.input
                $stages['Input to filter handler']=$times.entry+$times.filter_start-$times.input
                $stages['Read and apply filter']=$times.filter_end-$times.filter_start
                $stages['Filter end to list paint']=$filteredPaint-$times.filter_end
                $stages['Paint to observer confirmation']=$times.filtered-$times.entry-$filteredPaint
                $stages['Desktop capture and placement']=$times.desktop-$times.filtered
                $stages['Launch to visible search']=$times.desktop
                if ($stages.Values | Where-Object {$_ -lt 0}) {throw 'Out-of-order search trace.'}
            }
            # Old diagnostic executables lack these markers. Keep missing
            # stages out of their summaries rather than treating them as zero.
            if ($times.ContainsKey('submit_worker')) {
                if (!$times.ContainsKey('workers') -or !$times.ContainsKey('sampler_entry') -or
                    $times.workers -lt $times.submit_worker -or $times.sampler_entry -lt $times.submit_worker) {
                    throw 'Missing or out-of-order sampler launch.'
                }
                $stages['Submit sampler launch'] = $times.workers - $times.submit_worker
                $stages['Submit to sampler entry'] = $times.sampler_entry - $times.submit_worker
                if ($times.ContainsKey('pool_entry')) {
                    if ($times.pool_entry -lt $times.submit_worker -or $times.pool_entry -gt $times.sampler_entry) {
                        throw 'Out-of-order thread pool callback.'
                    }
                    $stages['Pool callback to sampler entry'] = $times.sampler_entry - $times.pool_entry
                }
            } elseif ($times.ContainsKey('spawn_worker')) {
                $stages['Create sampler thread'] = $times.workers - $times.spawn_worker
            }
            foreach ($pair in @(
                @('Read launch arguments','main','arguments'),
                @('Register session notifications','layout','session'),
                @('Install tooltips','update','tips'),
                @('Enumeration and parsing','scan','enumerated'),
                @('Native process query','query_start','query_end'),
                @('Counter deltas','enumerated','deltas'),
                @('Publish snapshot','publish_start','published'),
                @('Sort rows','sort_start','sorted'),
                @('Populated list draw','paint_start','paint')
            )) {
                if ($times.ContainsKey($pair[1]) -and $times.ContainsKey($pair[2])) {
                    $duration = $times[$pair[2]] - $times[$pair[1]]
                    if ($duration -lt 0) { throw "Out-of-order trace for $($pair[0])" }
                    $stages[$pair[0]] = $duration
                }
            }
            if (!$Summary -or $ShowSamples) {
                if ($Baseline) { "$image $line" } else { $line }
            }
            if ($Summary) {$samples[$image] += [pscustomobject]$stages}
        }
        [array]::Reverse($paths)
    }
    if ($load) {
        $load.Dispose()
        $meter=$load
        $load=$null
        $meter.Summary($true)
    }
    if ($Summary) {
        foreach ($image in $samples.Keys | Sort-Object) {
            "$image | $Runs launches | elapsed ms"
            foreach ($name in $samples[$image][0].PSObject.Properties.Name) {
                $values = @($samples[$image] | Where-Object { $null -ne $_.$name } | ForEach-Object { $_.$name } | Sort-Object)
                if ($values.Count -ne $Runs) { "$name incomplete ($($values.Count)/$Runs)"; continue }
                $mid = ($values[[math]::Floor(($Runs-1)/2)] + $values[[math]::Floor($Runs/2)]) / 2000.0
                $p95 = $values[[math]::Ceiling(.95*$Runs)-1] / 1000.0
                "{0,-35} median {1,8:F3}   p95 {2,8:F3}   max {3,8:F3}" -f $name,$mid,$p95,($values[-1]/1000.0)
            }
            if ($Search) {
                $rows=$samples[$image]
                $slow=0..($Runs-1) | Sort-Object { $rows[$_].'Launch to visible search' } -Descending | Select-Object -First 3
                foreach ($index in $slow) {
                    $s=$rows[$index]
                    "Search #{0} (ms) | launch to main {1:F3} | main to input {2:F3} | handler wait {3:F3} | filter {4:F3} | list paint {5:F3} | observer {6:F3} | desktop match {7:F3} | total {8:F3}" -f
                        ($index+1),($s.'Launch to main'/1000),(($s.'Launch to input posted'-$s.'Launch to main')/1000),
                        ($s.'Input to filter handler'/1000),($s.'Read and apply filter'/1000),($s.'Filter end to list paint'/1000),
                        ($s.'Paint to observer confirmation'/1000),($s.'Desktop capture and placement'/1000),($s.'Launch to visible search'/1000)
                }
            }
        }
    }
} finally {
    if ($load) {$load.Dispose()}
    Remove-Item -LiteralPath $log
}
