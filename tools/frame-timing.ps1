# Keep the Pulse fixture unobstructed. Only timing aggregates and individual
# durations leave memory. The measurements include desktop readback overhead.
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [ValidateRange(0,128)][int]$Display = 0,
    [ValidateRange(1,100)][int]$Runs = 50,
    [ValidateRange(1,1000)][int]$Samples = 100,
    [switch]$Loaded
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs","$PSScriptRoot\FrameTiming.cs"
Add-Type -Path "$PSScriptRoot\TimingLoad.cs"
$binary = (Resolve-Path -LiteralPath $Exe).Path
if ($Baseline) {
    $Baseline = (Resolve-Path -LiteralPath $Baseline).Path
    "Baseline $((Get-Item $Baseline).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $Baseline).Hash)"
}
"Pulse $((Get-Item $binary).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $binary).Hash)"
'Elapsed time through matching desktop pixels. Includes capture and comparison overhead.'
$load = [TimingLoad]::new($Loaded.IsPresent)
try {
    if ($Loaded) { Start-Sleep -Seconds 4 }
    if ($Baseline) {
        [PulseSmoke]::CompareLaunchFrames($binary,$Baseline,$Runs,$Display)
    } else {
        [PulseSmoke]::FrameTiming($binary,$Runs,$Samples,$Display)
    }
} finally {
    $load.Dispose()
    $load.Summary()
}
