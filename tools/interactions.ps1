param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(5,1000)][int]$Samples = 100,
    [switch]$Live,
    [switch]$ShowSamples
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$times = [PulseSmoke]::InteractionTimes((Resolve-Path -LiteralPath $Exe).Path,$Samples,$Live.IsPresent)
$labels = @('Filter','Select','Reverse PID sort')
"UI input through completed Win32 paint, $Samples samples each, live refresh = $($Live.IsPresent)"
for ($i=0; $i -lt $labels.Count; $i++) {
    $values = @($times[$i] | Sort-Object)
    $median = ($values[[Math]::Floor(($Samples-1)/2)] + $values[[Math]::Floor($Samples/2)]) / 2
    '{0,-18} median {1,7:F2} ms   p95 {2,7:F2} ms   max {3,7:F2} ms' -f $labels[$i], $median, $values[[Math]::Ceiling($Samples*0.95)-1], $values[-1]
    if ($ShowSamples) { 'Samples (ms) ' + (($times[$i] | ForEach-Object { '{0:F3}' -f $_ }) -join ' ') }
}
