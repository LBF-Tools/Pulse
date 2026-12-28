# Source-only Windows graphics counter probe. The observer runs separately.
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(2,3600)][int]$Seconds = 600
)
$ErrorActionPreference = 'Stop'
$binary = (Resolve-Path -LiteralPath $Exe).Path
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $build = cargo test --release --no-run --offline --locked --message-format=json
    if ($LASTEXITCODE) { throw 'Unable to build GPU counter test' }
    $test = @($build | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object {
        $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'pulse' -and $_.profile.test -and $_.executable
    })
    if ($test.Count -ne 1) { throw 'Expected one Pulse test binary' }
    "Pulse $((Get-Item $binary).VersionInfo.ProductVersion), SHA-256 $((Get-FileHash $binary).Hash)"
    [PulseSmoke]::GpuCost($binary,$test[0].executable,$Seconds)
} finally { Pop-Location }
