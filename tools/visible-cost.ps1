# One warm, unfiltered process table. Verify painted rows on the desktop
# before measuring and at each checkpoint. The test host is separate.
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(0,128)][int]$Display = 0,
    [ValidateRange(5,3600)][int]$Seconds = 600,
    [switch]$KeepVisible
)
$ErrorActionPreference = 'Stop'
if ($KeepVisible -and !$Display) { throw 'Choose a test monitor with -Display for -KeepVisible.' }
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs","$PSScriptRoot\FrameTiming.cs"
$binary = (Resolve-Path -LiteralPath $Exe).Path
"Pulse $((Get-Item $binary).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $binary).Hash)"
[PulseSmoke]::VisibleCost($binary,$Display,$Seconds,$KeepVisible.IsPresent)
