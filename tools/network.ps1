param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(0,120)][int]$Seconds = 0,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName ([PulseSmoke]::FixtureName)
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$image = if ($Capture) { Join-Path $folder.Parent.FullName 'pulse.network.png' }
[PulseSmoke]::TestNetwork((Resolve-Path -LiteralPath $Exe).Path, $fixture, $image, $Seconds)
