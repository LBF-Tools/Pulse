param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [string]$Baseline,
    [switch]$Overview,
    [ValidateRange(5,500)][int]$Frames = 40,
    [ValidateRange(1,20)][int]$Rounds = 3
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$paths = @((Resolve-Path -LiteralPath $Exe).Path)
if ($Baseline) { $paths += (Resolve-Path -LiteralPath $Baseline).Path }
"Median UI thread cycles per repaint (millions), $Frames frames per pattern"
for ($i=0; $i -lt $Rounds; $i++) {
    foreach ($path in $paths) {
        if ($Overview) {
            $cost = [PulseSmoke]::OverviewCost($path, $Frames)
            "{0}  graphs {1:F3} median, {2:F3} p95, GDI {3} to {4}" -f $path,$cost[0],$cost[1],$cost[2],$cost[3]
            continue
        }
        $cost = [PulseSmoke]::PaintCost($path, $Frames)
        "{0}  sparse {1:F3}  numeric {2:F3}  full {3:F3}" -f $path,$cost[0],$cost[1],$cost[2]
    }
    [array]::Reverse($paths)
}
