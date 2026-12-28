# Move only a disposable Pulse window. No display settings are changed.
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(1,50)][int]$Passes = 5
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs","$PSScriptRoot\FrameTiming.cs"
$binary = (Resolve-Path -LiteralPath $Exe).Path
"Pulse $((Get-Item $binary).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $binary).Hash)"
[PulseSmoke]::DisplayMoves($binary,$Passes)
