param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(0,600)][int]$Seconds = 0,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'WindowFixture.exe'
Add-Type -ReferencedAssemblies System.Windows.Forms,System.Drawing -Path "$PSScriptRoot\WindowFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.windows.png'}
[PulseSmoke]::TestWindows((Resolve-Path -LiteralPath $Exe).Path, $fixture, $image, $Seconds)
