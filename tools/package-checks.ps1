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
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $files = [ordered]@{
        'diagnostics/Pulse.Trace.exe' = $trace.FullName
        'diagnostics/snapshot-probe.exe' = 'target/probe/release/snapshot-probe.exe'
        'tools/SelectionProbe.cpp' = 'tools/SelectionProbe.cpp'
        'Checks.txt' = 'tools/Checks.txt'
    }
    foreach ($name in 'acceptance','startup','launch-filter','interactions','startup-layout','smoke','resize',
             'menus','navigation','accessibility','watchlist','sampling','manual','identity','windows','responsiveness',
             'spikes','exits','tray','endurance','profile','paint','churn','session-check','recovery','recovery-report',
             'frame-timing','display-moves','startup-trace','visible-cost','first-launch','gpu-counters','field-check') {
        $files["tools/$name.ps1"] = "tools/$name.ps1"
    }
    foreach ($name in 'Smoke','HierarchyFixture','TreeFixture','HungFixture','WindowFixture','RecoveryFixture','TimingLoad','FrameTiming','ActivityFixture') {
        $files["tools/$name.cs"] = "tools/$name.cs"
    }
    # Extend a private copy of the portable archive. No extracted staging
    # tree or second ZIP survives a successful or failed packaging attempt.
    $buffer = [IO.MemoryStream]::new()
    try {
        $inputFile = [IO.File]::OpenRead($app)
        try { $inputFile.CopyTo($buffer) } finally { $inputFile.Dispose() }
        $buffer.Position = 0
        $expected = @{}
        $zip = [IO.Compression.ZipArchive]::new($buffer,[IO.Compression.ZipArchiveMode]::Update,$true)
        try {
            foreach ($entry in $zip.Entries) {
                $stream = $entry.Open()
                try { $expected.Add($entry.FullName,(Get-FileHash -InputStream $stream).Hash) }
                finally { $stream.Dispose() }
            }
            if ($expected['Pulse.exe'] -ne (Get-FileHash 'dist/Pulse.exe').Hash) {
                throw 'Portable archive differs from the release executable.'
            }
            foreach ($file in $files.GetEnumerator()) {
                $path = (Resolve-Path -LiteralPath $file.Value).Path
                $expected.Add($file.Key,(Get-FileHash -LiteralPath $path).Hash)
                [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$path,$file.Key)
            }
        } finally { $zip.Dispose() }
        $buffer.Position = 0
        $zip = [IO.Compression.ZipArchive]::new($buffer,[IO.Compression.ZipArchiveMode]::Read,$true)
        try {
            if ($zip.Entries.Count -ne $expected.Count) { throw 'Check kit entry count mismatch' }
            foreach ($entry in $zip.Entries) {
                $stream = $entry.Open()
                try {
                    if ((Get-FileHash -InputStream $stream).Hash -ne $expected[$entry.FullName]) {
                        throw "Mismatch in $($entry.FullName)"
                    }
                    $expected.Remove($entry.FullName)
                } finally { $stream.Dispose() }
            }
            "Verified $($zip.Entries.Count) check kit files"
        } finally { $zip.Dispose() }
        $buffer.Position = 0
        $digest = (Get-FileHash -InputStream $buffer).Hash
        [IO.File]::WriteAllBytes($kit,$buffer.ToArray())
        if ((Get-FileHash $kit).Hash -ne $digest) { throw 'Check kit mismatch' }
    } finally { $buffer.Dispose() }
    Get-FileHash $kit | Format-List Path,Hash
} finally { Pop-Location }
