# Observe the current Windows session without changing its lock or power policy.
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(10,14400)][int]$TimeoutSeconds = 1800,
    [switch]$Sleep,
    [switch]$Simulate
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\session-$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'PulseSessionFixture.exe'
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$binary = (Resolve-Path -LiteralPath $Exe).Path
"Pulse $((Get-Item $binary).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $binary).Hash)"
if ($Sleep) {
    if (![PulseSmoke]::ObserveSleep($binary,$fixture,$TimeoutSeconds,$Simulate.IsPresent)) {
        throw 'INCOMPLETE. No qualifying sleep and unlocked resume observed.'
    }
} else {
    [PulseSmoke]::ObserveLock($binary,$fixture,$TimeoutSeconds,$Simulate.IsPresent)
}
