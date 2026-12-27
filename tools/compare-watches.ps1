# Run the two executables against the exact same eight disposable processes.
param(
    [string]$Exe,
    [Parameter(Mandatory)][string]$Baseline,
    [ValidateRange(30,3600)][int]$Seconds=120
)
$ErrorActionPreference='Stop'
if(!$Exe){$Exe=Join-Path $PSScriptRoot '..\dist\Pulse.exe'}
$folder=[IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\watch-pair-$([Guid]::NewGuid().ToString('N'))")
$fixture=Join-Path $folder.FullName 'PairedWatch.exe'
Add-Type -Path "$PSScriptRoot\HierarchyFixture.cs" -OutputAssembly $fixture -OutputType ConsoleApplication
$children=@()
$apps=@()
function Confirm-WatchPair([string]$Title){
    $timer=[Diagnostics.Stopwatch]::StartNew()
    foreach($app in $apps){
        do {
            $app.Refresh()
            if($app.HasExited -or $timer.ElapsedMilliseconds -gt 10000){throw "Missing $Title"}
            if($app.MainWindowHandle -and $app.MainWindowTitle.Contains($Title)){break}
            Start-Sleep -Milliseconds 50
        }while($true)
    }
}
try {
    for($i=0;$i -lt 8;$i++){
        $info=[Diagnostics.ProcessStartInfo]::new($fixture,'alert')
        $info.UseShellExecute=$false
        $info.CreateNoWindow=$true
        $info.RedirectStandardInput=$true
        $info.RedirectStandardOutput=$true
        $child=[Diagnostics.Process]::Start($info)
        $children+=$child
        if($child.StandardOutput.ReadLine() -ne 'ready'){throw 'Unready child'}
    }
    $paths=@((Resolve-Path -LiteralPath $Baseline -ErrorAction Stop).Path,(Resolve-Path -LiteralPath $Exe -ErrorAction Stop).Path)
    foreach($path in $paths){
        "Build $((Get-Item $path).VersionInfo.ProductVersion) $((Get-FileHash $path).Hash)"
        $info=[Diagnostics.ProcessStartInfo]::new($path,('--watch '+($children.Id -join ' ')))
        $info.UseShellExecute=$false
        $info.WindowStyle=[Diagnostics.ProcessWindowStyle]::Hidden
        $apps+=[Diagnostics.Process]::Start($info)
    }
    Confirm-WatchPair 'Watchlist (8)'
    # Fill the full history first. A growing graph has different endpoints.
    Start-Sleep -Seconds 65
    Confirm-WatchPair 'Watchlist (8)'
    $cpu=@($apps|ForEach-Object {$_.TotalProcessorTime.TotalMilliseconds})
    $timer=[Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds $Seconds
    Confirm-WatchPair 'Watchlist (8)'
    $elapsed=$timer.Elapsed.TotalSeconds
    for($i=0;$i -lt 2;$i++){
        $app=$apps[$i]
        $used=$app.TotalProcessorTime.TotalMilliseconds-$cpu[$i]
        '{0} | {1:F1} s | CPU {2:F3} ms/s | private {3:F2} MiB | working set {4:F2} MiB | handles {5}' -f @('Baseline','Current')[$i],$elapsed,($used/$elapsed),($app.PrivateMemorySize64/1MB),($app.WorkingSet64/1MB),$app.HandleCount
    }
    $children[0].StandardInput.Close()
    if(!$children[0].WaitForExit(10000)){throw 'Child exit'}
    Confirm-WatchPair '7 of 8 live'
    'PASS Both builds detected the exit after the idle interval.'
} finally {
    foreach($app in $apps){
        if(!$app.HasExited){
            $app.Refresh()
            if(!$app.MainWindowHandle){$null=$app.WaitForInputIdle(5000);$app.Refresh()}
            $null=$app.CloseMainWindow()
            if(!$app.WaitForExit(5000)){
                # This handle is the disposable benchmark copy we started above.
                $app.Kill()
                $null=$app.WaitForExit(5000)
            }
        }
        $app.Dispose()
    }
    foreach($child in $children){
        $child.StandardInput.Close()
        $null=$child.WaitForExit(10000)
        $child.Dispose()
    }
}