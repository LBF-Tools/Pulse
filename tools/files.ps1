param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$path = Join-Path $folder.FullName "Pulse sample $([char]0x3a9).txt"
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.file.png'}
$fixture = Join-Path $folder.FullName ([PulseSmoke]::FixtureName)
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$binary = (Resolve-Path -LiteralPath $Exe).Path
try {
    [PulseSmoke]::TestFile($binary,$path,$image)
    [PulseSmoke]::TestSharedFile($binary,$path,$fixture,$image)
} finally {
    if (Test-Path -LiteralPath $path) {Remove-Item -LiteralPath $path}
}
