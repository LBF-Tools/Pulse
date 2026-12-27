param([string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe")
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$id = [guid]::NewGuid().ToString('N')
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\location-$id").FullName
$testExe = Join-Path $folder "Pulse, test $id.exe"
$shell = New-Object -ComObject Shell.Application
try {
    Copy-Item -LiteralPath $Exe -Destination $testExe
    [PulseSmoke]::RevealOwnFile($testExe)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 10) {
        foreach ($window in $shell.Windows()) {
            if ($window.Document.Folder.Self.Path -ne $folder) { continue }
            $items = $window.Document.SelectedItems()
            if ($items.Count -eq 1 -and $items.Item(0).Path -eq $testExe) {
                $window.Quit()
                Write-Output 'Explorer selected the exact test executable.'
                return
            }
        }
        Start-Sleep -Milliseconds 100
    }
    throw 'Explorer did not select the test executable.'
} finally {
    if (Test-Path -LiteralPath $testExe) { Remove-Item -LiteralPath $testExe }
    [IO.Directory]::Delete($folder, $false)
}
