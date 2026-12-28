# Build the portable ZIP from the locked dependency set. Run from a
# PowerShell prompt with the standard Windows x64 Rust toolchain installed.
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo build --locked --offline --release
    if ($LASTEXITCODE) { throw 'Release build failed' }
    $metadata = cargo metadata --format-version 1 --offline --locked | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Cargo metadata failed' }
    $version = ($metadata.packages | Where-Object name -eq 'pulse').version
    $binary = Get-Item -LiteralPath 'target/release/pulse.exe'
    $info = $binary.VersionInfo
    if (!$version -or $info.ProductVersion -ne $version -or $info.FileDescription -ne 'Pulse Task Manager') {
        throw 'Expected a standard build matching Cargo.toml'
    }
    $entries = [ordered]@{
        'Pulse.exe' = $binary.FullName
        'LICENSE.txt' = (Resolve-Path 'LICENSE').Path
        'QuickStart.txt' = (Resolve-Path 'tools/QuickStart.txt').Path
    }
    foreach ($crate in $metadata.packages | Where-Object name -in @('windows-sys','windows-link')) {
        $entries["Notices/$($crate.name)-$($crate.version)-MIT.txt"] = Join-Path (Split-Path -Parent $crate.manifest_path) 'license-mit'
    }
    $sysroot = rustc --print sysroot
    if ($LASTEXITCODE) { throw 'Rust toolchain unavailable' }
    $entries['Notices/Rust-MIT.txt'] = Join-Path $sysroot 'share/doc/rust/licenses/MIT.txt'
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $dir = [IO.Directory]::CreateDirectory((Join-Path $PWD 'dist')).FullName
    $file = Join-Path $dir "Pulse-$version-win-x64.zip"
    $buffer = [IO.MemoryStream]::new()
    try {
        $zip = [IO.Compression.ZipArchive]::new($buffer,[IO.Compression.ZipArchiveMode]::Create,$true)
        try {
            foreach ($e in $entries.GetEnumerator()) {
                [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$e.Value,$e.Key)
            }
        } finally { $zip.Dispose() }
        [IO.File]::WriteAllBytes($file,$buffer.ToArray())
    } finally { $buffer.Dispose() }
    $zip = [IO.Compression.ZipFile]::OpenRead($file)
    try {
        if ($zip.Entries.Count -ne $entries.Count) { throw 'Unexpected ZIP contents' }
        $payload = ($zip.Entries | Measure-Object Length -Sum).Sum
        Write-Output "Portable payload $payload bytes unpacked, $((Get-Item $file).Length) bytes compressed"
        if ($payload -gt 3MB) { throw 'Portable payload exceeds the 3 MiB budget' }
        foreach ($e in $zip.Entries) {
            $s = $e.Open()
            try {
                if ((Get-FileHash -InputStream $s).Hash -ne (Get-FileHash -LiteralPath $entries[$e.FullName]).Hash) {
                    throw "Archive mismatch for $($e.FullName)"
                }
            } finally { $s.Dispose() }
        }
    } finally { $zip.Dispose() }
    $copy = Join-Path $dir 'Pulse.exe'
    if (!(Test-Path -LiteralPath $copy) -or (Get-FileHash $copy).Hash -ne (Get-FileHash $binary.FullName).Hash) {
        Copy-Item -LiteralPath $binary.FullName -Destination $copy
    }
    Get-FileHash -LiteralPath $file,$copy | Format-List Path,Hash
} finally { Pop-Location }
