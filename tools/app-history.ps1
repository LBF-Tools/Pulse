param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'Pulse History Fixture.exe'
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.history.png'}
[PulseSmoke]::TestAppHistory((Resolve-Path -LiteralPath $Exe).Path, $fixture, $image)
