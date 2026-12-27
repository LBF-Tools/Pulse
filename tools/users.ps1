param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'PulseInspect.exe'
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.users.png'}
[PulseSmoke]::TestUsers((Resolve-Path -LiteralPath $Exe).Path, $fixture, $image)
