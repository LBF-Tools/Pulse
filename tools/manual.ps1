param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(9,300)][int]$Seconds = 10,
    [switch]$LiveGraphs,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName ([PulseSmoke]::FixtureName)
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$name = if ($LiveGraphs) {'pulse.paused.png'} else {'pulse.manual.png'}
$image = if ($Capture) {Join-Path $folder.Parent.FullName $name}
[PulseSmoke]::Manual((Resolve-Path -LiteralPath $Exe).Path, $fixture, $image, $Seconds, $LiveGraphs.IsPresent)
