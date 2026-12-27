param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(2,3600)][int]$Seconds = 15,
    [switch]$System,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName ([PulseSmoke]::FixtureName)
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
if ($System) {
    $image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.system.png'}
    [PulseSmoke]::TestSystem((Resolve-Path -LiteralPath $Exe).Path, $fixture, $Seconds, $image)
    return
}
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.watch.png'}
[PulseSmoke]::TestWatch((Resolve-Path -LiteralPath $Exe).Path, $fixture, $Seconds, $image)
