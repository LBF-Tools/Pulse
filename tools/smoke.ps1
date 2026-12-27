param([string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe", [int]$Seconds = 6, [switch]$Capture, [switch]$CheckPaint)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$image = if ($Capture) {
    $folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
    Join-Path $folder.FullName 'pulse.png'
}
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName ([PulseSmoke]::FixtureName)
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
[PulseSmoke]::Run((Resolve-Path -LiteralPath $Exe).Path, $Seconds, $image, $fixture, $CheckPaint.IsPresent)
