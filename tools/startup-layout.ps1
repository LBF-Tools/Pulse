param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$image = if ($Capture) {
    $folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
    Join-Path $folder.FullName 'pulse.startup-layout.png'
}
[PulseSmoke]::StartupLayout((Resolve-Path -LiteralPath $Exe).Path, $image)
