param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName '+Pulse,Sample.exe'
Add-Type -Path "$PSScriptRoot\TreeFixture.cs" -OutputAssembly $fixture -OutputType WindowsApplication
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.export-menu.png'}
[PulseSmoke]::TestExport((Resolve-Path -LiteralPath $Exe).Path, $fixture, $folder.FullName, $image)
