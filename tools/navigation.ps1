param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$image = if ($Capture) {
    $dir = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
    Join-Path $dir.FullName 'pulse.navigation.png'
}
[PulseSmoke]::TestNavigation((Resolve-Path -LiteralPath $Exe).Path, $image)
