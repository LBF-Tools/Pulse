param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$image = if ($Capture) { Join-Path $PSScriptRoot '..\artifacts\pulse.leaders.png' }
[PulseSmoke]::Leaders((Resolve-Path -LiteralPath $Exe).Path, $image)
