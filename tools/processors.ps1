param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(3,3600)][int]$Seconds = 15,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$image = if ($Capture) {
    $folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
    Join-Path $folder.FullName 'pulse.processors.png'
}
[PulseSmoke]::TestProcessors((Resolve-Path -LiteralPath $Exe).Path, $Seconds, $image)
