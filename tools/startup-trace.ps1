param(
    [string]$Exe = "$PSScriptRoot\..\target\trace\release\pulse.exe",
    [ValidateRange(1,100)][int]$Runs = 5
)
$ErrorActionPreference = 'Stop'
$path = (Resolve-Path -LiteralPath $Exe).Path
$log = [IO.Path]::GetTempFileName()
try {
    for ($i=0; $i -lt $Runs; $i++) {
        $info = New-Object Diagnostics.ProcessStartInfo($path)
        $info.UseShellExecute = $false
        $info.WindowStyle = 'Hidden'
        $info.EnvironmentVariables['PULSE_STARTUP_LOG'] = $log
        $p = [Diagnostics.Process]::Start($info)
        try {
            $timer = [Diagnostics.Stopwatch]::StartNew()
            while (@(Get-Content -LiteralPath $log).Count -le $i) {
                if ($p.HasExited -or $timer.ElapsedMilliseconds -gt 8000) {
                    throw 'No list paint recorded. Check the startup-trace feature and use a standard light or dark theme.'
                }
                Start-Sleep -Milliseconds 40
            }
            Get-Content -LiteralPath $log -Tail 1
        } finally {
            if (!$p.HasExited) {
                [void]$p.CloseMainWindow()
                if (!$p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() }
            }
            $p.Dispose()
        }
    }
} finally {
    Remove-Item -LiteralPath $log
}
