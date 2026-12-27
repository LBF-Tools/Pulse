param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(0,120)][int]$Seconds = 0,
    [switch]$Auto,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'PulseSuite.exe'
Add-Type -Path "$PSScriptRoot\FamilyFixture.cs" -OutputAssembly $fixture -OutputType WindowsApplication
foreach ($file in 'RenderHost.exe','MediaWorker.exe','FileCache.exe') {
    Copy-Item -LiteralPath $fixture -Destination (Join-Path $folder.FullName $file)
}
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.family.png'}
[PulseSmoke]::TestFamily((Resolve-Path -LiteralPath $Exe).Path, $fixture, $image, $Seconds, $Auto.IsPresent)
