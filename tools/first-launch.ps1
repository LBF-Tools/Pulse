# No warmup, file hashing, version inspection or retry before this launch.
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(0,128)][int]$Display = 0
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs","$PSScriptRoot\FrameTiming.cs"
$binary = (Resolve-Path -LiteralPath $Exe).Path
$boot = (Get-CimInstance Win32_OperatingSystem).LastBootUpTime
$existing = @(Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($binary)) -ErrorAction SilentlyContinue)
if ($existing.Count) { throw 'Another instance is running. No first launch measurement made.' }
"Boot {0:o} | observation {1:o} | prior launches and cache state unverified" -f $boot,(Get-Date)
try { [PulseSmoke]::FirstLaunch($binary,$Display) }
finally { "Pulse $((Get-Item $binary).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $binary).Hash)" }
