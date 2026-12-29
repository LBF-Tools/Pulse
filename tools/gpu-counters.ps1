# Independent check alongside gpu-cost.ps1. Keep only counts and aggregate
# rates for the supplied Pulse process and the disposable D3D11 control.
param(
    [Parameter(Mandatory)][int]$PulseId,
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(6,3600)][int]$Samples = 30
)
$ErrorActionPreference = 'Stop'
$app = Get-Process -Id $PulseId
$binary = (Resolve-Path -LiteralPath $Exe).Path
if (!$app.Handle -or $app.Path -ne $binary -or !$app.MainWindowHandle) {
    throw 'Supply the PID of a running Pulse window with the specified executable.'
}
$dir = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\counters-$([guid]::NewGuid().ToString('N'))")
$fixture = Join-Path $dir.FullName 'Control.exe'
Add-Type -Path "$PSScriptRoot\ActivityFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$info = [Diagnostics.ProcessStartInfo]::new($fixture)
$info.UseShellExecute = $false
$info.CreateNoWindow = $true
$info.RedirectStandardInput = $true
$info.RedirectStandardOutput = $true
$control = [Diagnostics.Process]::Start($info)
try {
    $ready = $control.StandardOutput.ReadLineAsync()
    if (!$ready.Wait(10000) -or $ready.Result -ne 'hardware') { throw 'No hardware D3D11 control.' }
    $targets = @($control,$app)
    $labels = 'D3D11 control','Pulse'
    $engine = 0,0
    $memory = 0,0
    $advances = 0,0
    $previous = @{},@{}
    $control.StandardInput.WriteLine('draw')
    $paths = '\GPU Engine(*)\Running Time','\GPU Process Memory(*)\Total Committed'
    $count = 0
    "Pulse $($app.ProductVersion) | SHA-256 $((Get-FileHash $binary).Hash)"
    Get-Counter -Counter $paths -SampleInterval 1 -MaxSamples $Samples | ForEach-Object {
        $count++
        for ($i=0; $i -lt 2; $i++) {
            $target = $targets[$i]
            if ($target.HasExited) { throw 'Observed process exited before the last counter sample.' }
            $prefix = "pid_$($target.Id)_*"
            $next = @{}
            $committed = $false
            $advanced = $false
            foreach ($value in $_.CounterSamples) {
                if ($value.Status -notin 0,1 -or $value.InstanceName -notlike $prefix) { continue }
                if ($value.Path.EndsWith('\running time',[StringComparison]::OrdinalIgnoreCase)) {
                    $key = $value.InstanceName
                    $next[$key] = $value.RawValue
                    if ($previous[$i].ContainsKey($key) -and $value.RawValue -gt $previous[$i][$key]) {
                        $advanced = $true
                    }
                } elseif ($value.Path.EndsWith('\total committed',[StringComparison]::OrdinalIgnoreCase)) {
                    $committed = $true
                }
            }
            if ($next.Count) { $engine[$i]++ }
            if ($advanced) { $advances[$i]++ }
            if ($committed) { $memory[$i]++ }
            $previous[$i] = $next
        }
    }
    for ($i=0; $i -lt 2; $i++) {
        "$($labels[$i]) | engine instances in $($engine[$i])/$count samples | advancing in $($advances[$i]) intervals | memory in $($memory[$i])/$count samples"
    }
    if ($count -ne $Samples -or !$advances[0]) { throw 'Incomplete samples or no measured D3D11 work.' }
    if (!$engine[1]) { 'Pulse GPU use unavailable. No process engine instances were exposed.' }
} finally {
    $control.StandardInput.Close()
    if (!$control.WaitForExit(10000)) { $control.Kill() }
    $control.Dispose()
    $app.Dispose()
}
