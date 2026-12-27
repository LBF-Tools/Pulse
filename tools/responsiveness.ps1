param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [int]$InspectPid = $PID,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'PulseHungFixture.exe'
Add-Type -ReferencedAssemblies System.Drawing,System.Windows.Forms -Path "$PSScriptRoot\HungFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.hung.png'}
[PulseSmoke]::TestResponsiveness((Resolve-Path -LiteralPath $Exe).Path, $fixture, $image, $InspectPid)
