param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(0,120)][int]$Seconds = 0,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$image = if ($Capture) {
    $folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
    Join-Path $folder.FullName 'pulse.throughput.png'
}
[PulseSmoke]::TestThroughput((Resolve-Path -LiteralPath $Exe).Path, $image, $Seconds)
