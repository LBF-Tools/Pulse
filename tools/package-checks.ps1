# Self-contained Windows desktop validation kit, kept out of the app ZIP.
param([ValidatePattern('^[0-9]{8}$')][string]$Supplement)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if (!$Supplement) { & "$PSScriptRoot\package.ps1" }
    cargo build --offline --release --locked --features startup-trace --target-dir target/trace
    if ($LASTEXITCODE) { throw 'Diagnostic build failed' }
    cargo build --offline --release --locked --manifest-path tools/snapshot-probe/Cargo.toml --target-dir target/probe
    if ($LASTEXITCODE) { throw 'Collector probe build failed' }
    $version = (Get-Item 'dist\Pulse.exe').VersionInfo.ProductVersion
    $trace = Get-Item 'target\trace\release\pulse.exe'
    if ($trace.VersionInfo.ProductVersion -ne $version) { throw 'Diagnostic version mismatch' }
    $app = (Resolve-Path "dist\Pulse-$version-win-x64.zip").Path
    $suffix = if ($Supplement) { "-$Supplement" } else { '' }
    $kit = Join-Path $PWD "dist\Pulse-$version-checks$suffix-win-x64.zip"
    $stage = Join-Path $PWD "artifacts\checks-$([guid]::NewGuid().ToString('N'))"
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [IO.Compression.ZipFile]::ExtractToDirectory($app,$stage)
    if ((Get-FileHash "$stage\Pulse.exe").Hash -ne (Get-FileHash 'dist\Pulse.exe').Hash) {
        throw 'Portable archive differs from the release executable.'
    }
    $diagnostics = [IO.Directory]::CreateDirectory((Join-Path $stage 'diagnostics'))
    Copy-Item -LiteralPath $trace.FullName -Destination (Join-Path $diagnostics.FullName 'Pulse.Trace.exe')
    Copy-Item -LiteralPath 'target/probe/release/snapshot-probe.exe' -Destination $diagnostics.FullName
    $scripts = [IO.Directory]::CreateDirectory((Join-Path $stage 'tools'))
    foreach ($name in 'acceptance','startup','launch-filter','interactions','startup-layout','smoke','resize',
             'menus','navigation','accessibility','watchlist','sampling','manual','identity','windows','responsiveness',
             'spikes','exits','tray','endurance','churn','session-check','recovery','recovery-report',
             'frame-timing','display-moves','startup-trace','visible-cost','first-launch','gpu-counters','field-check') {
        Copy-Item -LiteralPath "tools\$name.ps1" -Destination $scripts.FullName
    }
    foreach ($name in 'Smoke','HierarchyFixture','TreeFixture','HungFixture','WindowFixture','RecoveryFixture','TimingLoad','FrameTiming','ActivityFixture') {
        Copy-Item -LiteralPath "tools\$name.cs" -Destination $scripts.FullName
    }
    Copy-Item -LiteralPath 'tools\SelectionProbe.cpp' -Destination $scripts.FullName
    Copy-Item -LiteralPath 'tools\Checks.txt' -Destination $stage
    $archive = "$stage.zip"
    [IO.Compression.ZipFile]::CreateFromDirectory($stage,$archive)
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        $files = @(Get-ChildItem -LiteralPath $stage -File -Recurse)
        if ($zip.Entries.Count -ne $files.Count) { throw 'Check kit entry count mismatch' }
        foreach ($entry in $zip.Entries) {
            $inputStream = $entry.Open()
            try {
                $expected = Get-FileHash -LiteralPath (Join-Path $stage $entry.FullName)
                if ((Get-FileHash -InputStream $inputStream).Hash -ne $expected.Hash) {
                    throw "Mismatch in $($entry.FullName)"
                }
            } finally { $inputStream.Dispose() }
        }
        "Verified $($files.Count) check kit files"
    } finally { $zip.Dispose() }
    Copy-Item -LiteralPath $archive -Destination $kit
    if ((Get-FileHash $kit).Hash -ne (Get-FileHash $archive).Hash) { throw 'Check kit mismatch' }
    Get-FileHash $kit | Format-List Path,Hash
} finally { Pop-Location }
