param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [switch]$MeasurePages
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
if ($MeasurePages) {
    $current = (Resolve-Path -LiteralPath $Exe).Path
    if ($Baseline) {
        $prior = (Resolve-Path -LiteralPath $Baseline).Path
        [PulseSmoke]::PageCost($prior, 'Baseline')
    }
    [PulseSmoke]::PageCost($current, 'Current')
    if ($Baseline) {
        [PulseSmoke]::PageCost($current, 'Current')
        [PulseSmoke]::PageCost($prior, 'Baseline')
    }
    return
}
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $folder.FullName 'PulseSamplingFixture.exe'
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
if ($Baseline) {
    Write-Output 'Baseline'
    [PulseSmoke]::TestSampling((Resolve-Path -LiteralPath $Baseline).Path, $fixture, $true)
}
Write-Output 'Current'
[PulseSmoke]::TestSampling((Resolve-Path -LiteralPath $Exe).Path, $fixture, $false)
