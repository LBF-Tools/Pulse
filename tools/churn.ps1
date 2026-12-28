param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(10,86400)][int]$Seconds = 7200,
    [ValidateRange(5,120)][int]$Interval = 30,
    [switch]$WaitForUnlock,
    [ValidateRange(1,86400)][int]$MaxPauseSeconds = 7200,
    [switch]$SelfTest
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
if ($SelfTest) { [PulseSmoke]::CheckChurnClock(); return }
if (!$WaitForUnlock -and $PSBoundParameters.ContainsKey('MaxPauseSeconds')) {
    throw '-MaxPauseSeconds requires -WaitForUnlock.'
}
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\churn-$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'PulseChurnFixture.exe'
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$binary = (Resolve-Path -LiteralPath $Exe).Path
"Pulse $((Get-Item $binary).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $binary).Hash)"
$budget = if ($WaitForUnlock) { $MaxPauseSeconds } else { 0 }
[PulseSmoke]::Churn($binary,$fixture,$Seconds,$Interval,$budget)
