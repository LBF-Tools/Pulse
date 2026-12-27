param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [ValidateRange(5,3600)][int]$Seconds = 25,
    [switch]$ComparePaused,
    [switch]$Fixed
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
if ($ComparePaused -and ($Baseline -or $Fixed)) { throw 'ComparePaused runs Pause list and Auto on the same executable.' }
if ($Baseline) { $Baseline = (Resolve-Path -LiteralPath $Baseline).Path }
[PulseSmoke]::Filtered((Resolve-Path -LiteralPath $Exe).Path, $Baseline, $Seconds, $Fixed.IsPresent, $ComparePaused.IsPresent)
