param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'Sample Task.exe'
$working = [IO.Directory]::CreateDirectory((Join-Path $folder.FullName ("Working "+[char]0x3a9)))
Add-Type -Path "$PSScriptRoot\LaunchFixture.cs" -OutputAssembly $fixture -OutputType WindowsApplication
$image = if ($Capture) {Join-Path $folder.Parent.FullName 'pulse.launch.png'}
try {
    [PulseSmoke]::TestLaunch((Resolve-Path -LiteralPath $Exe).Path, $fixture, $working.FullName, $image)
} finally {
    [IO.File]::WriteAllText((Join-Path $folder.FullName 'done'), '')
}
