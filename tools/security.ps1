param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
$image = if ($Capture) {Join-Path $folder.FullName 'pulse.security.png'}
[PulseSmoke]::TestSecurity((Resolve-Path -LiteralPath $Exe).Path, $image, $PID)
Write-Output ("Expected SHA-256 of Pulse: " + (Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash.ToLowerInvariant())
