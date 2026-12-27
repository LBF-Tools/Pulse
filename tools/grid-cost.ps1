param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline = "$PSScriptRoot\..\artifacts\v0.58.0\Pulse.exe",
    [ValidateRange(10,500)][int]$Frames = 50,
    [ValidateRange(0,120)][int]$Seconds = 12,
    [switch]$Throughput
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
[PulseSmoke]::GridCost((Resolve-Path -LiteralPath $Exe).Path,(Resolve-Path -LiteralPath $Baseline).Path,$Frames,$Seconds,$Throughput.IsPresent)
