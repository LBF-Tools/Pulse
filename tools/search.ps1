param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [ValidateRange(3,100)][int]$Samples = 15,
    [ValidateRange(1,20)][int]$Rounds = 2
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$paths = @((Resolve-Path -LiteralPath $Exe).Path)
if ($Baseline) { $paths += (Resolve-Path -LiteralPath $Baseline).Path }
"Median UI thread cycles (millions) for all prefixes and clear, $Samples samples"
for ($i=0; $i -lt $Rounds; $i++) {
    foreach ($path in $paths) {
        $cost = [PulseSmoke]::SearchCost($path, $Samples)
        "{0}  pulse.exe {1:F2}  12345 {2:F2}" -f $path,$cost[0],$cost[1]
    }
    [array]::Reverse($paths)
}
