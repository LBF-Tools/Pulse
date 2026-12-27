param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(4,300)][int]$Seconds = 12,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$image = if ($Capture) { Join-Path $PSScriptRoot '..\artifacts\pulse.tray.png' }
[PulseSmoke]::Tray((Resolve-Path -LiteralPath $Exe).Path, $Seconds, $image)
