param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Trace,
    [ValidateRange(1,100)][int]$Runs = 10,
    [switch]$ShowSamples,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$diagnostic = if ($Trace) { (Resolve-Path -LiteralPath $Trace).Path } else { '' }
$image = if ($Capture) {
    $dir = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
    Join-Path $dir.FullName 'pulse.launch.png'
}
[PulseSmoke]::CheckLaunchFilter((Resolve-Path -LiteralPath $Exe).Path,$diagnostic,$Runs,$image,$ShowSamples.IsPresent)
