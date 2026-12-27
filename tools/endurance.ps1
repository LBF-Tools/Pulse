param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [ValidateRange(5,3600)][int]$Seconds = 600
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
if ($Baseline) { $Baseline = (Resolve-Path -LiteralPath $Baseline).Path }
[PulseSmoke]::Endurance((Resolve-Path -LiteralPath $Exe).Path,$Seconds,$Baseline)
