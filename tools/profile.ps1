param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [switch]$Adaptive,
    [switch]$Interact,
    [switch]$CompareIO,
    [switch]$CompareNewest,
    [switch]$CompareMemory,
    [switch]$CompareEco,
    [switch]$CompareManual,
    [switch]$CompareAlerts,
    [ValidateRange(5,3600)][int]$Seconds = 30
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
if ($Interact) {
    if (!$Baseline -or $CompareAlerts -or $CompareManual -or $CompareMemory -or $CompareNewest -or $CompareEco -or $CompareIO) {
        throw 'Use -Interact with -Baseline to compare two Auto builds.'
    }
    $Adaptive = $true
}
if ($CompareAlerts) {
    if ($Baseline -or $Adaptive -or $CompareIO -or $CompareEco -or $CompareNewest -or $CompareMemory -or $CompareManual) { throw 'CompareAlerts compares enabled and disabled thresholds on the same executable at one-second refresh.' }
    $Baseline = $Exe
}
if ($CompareManual) {
    if ($Baseline -or $Adaptive -or $CompareIO -or $CompareEco -or $CompareNewest -or $CompareMemory) { throw 'CompareManual compares Auto and Manual on one executable.' }
    $Baseline = $Exe
}
if ($CompareMemory) {
    if ($Baseline -or $Adaptive -or $CompareIO -or $CompareEco -or $CompareNewest) { throw 'CompareMemory compares the two layouts on the same executable at one-second refresh.' }
    $Baseline = $Exe
}
if ($CompareNewest) {
    if ($Baseline -or $Adaptive -or $CompareIO -or $CompareEco) { throw 'CompareNewest runs Newest first and the default layout at a fixed one-second interval.' }
    $Baseline = $Exe
}
if ($CompareEco) {
    if ($Baseline -or $Adaptive -or $CompareIO) { throw 'CompareEco runs Auto and Every 5 s on the same executable.' }
    $Baseline = $Exe
}
if ($CompareIO) {
    if ($Baseline -or $Adaptive) { throw 'CompareIO uses the same executable at a fixed one-second interval.' }
    $Baseline = $Exe
}
if ($Adaptive -and !$Baseline) {
    [PulseSmoke]::Adaptive((Resolve-Path -LiteralPath $Exe).Path,$Seconds)
    return
}
if ($Baseline) { $Baseline = (Resolve-Path -LiteralPath $Baseline).Path }
[PulseSmoke]::Profile((Resolve-Path -LiteralPath $Exe).Path,$Baseline,$Seconds,$Adaptive.IsPresent,$CompareIO.IsPresent,$CompareEco.IsPresent,$CompareNewest.IsPresent,$CompareMemory.IsPresent,$CompareManual.IsPresent,$CompareAlerts.IsPresent,$Interact.IsPresent)
