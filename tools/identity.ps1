param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [ValidateRange(0,120)][int]$Seconds = 0,
    [switch]$Capture
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -Path "$PSScriptRoot\Smoke.cs"
$folder = [IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\$([guid]::NewGuid().ToString('N'))")
$paths = foreach ($name in 'Orchid','Maple') {
    $sub = [IO.Directory]::CreateDirectory((Join-Path $folder.FullName "$name Studio"))
    $exePath = Join-Path $sub.FullName 'StudioHost.exe'
    $source = @"
using System;
using System.Reflection;
[assembly: AssemblyTitle("$name Media Helper")]
[assembly: AssemblyCompany("$name Works")]
class $name { public static void Main() { Console.ReadLine(); } }
"@
    Add-Type -TypeDefinition $source -OutputAssembly $exePath -OutputType ConsoleApplication
    $info = [Diagnostics.FileVersionInfo]::GetVersionInfo($exePath)
    if ($info.CompanyName -ne "$name Works" -or $info.FileDescription -ne "$name Media Helper") { throw 'Fixture version information missing' }
    $exePath
}
$image = if ($Capture){ Join-Path $folder.Parent.FullName 'pulse.identity.png' }
[PulseSmoke]::TestIdentity((Resolve-Path -LiteralPath $Exe).Path, $paths[0], $paths[1], $image, $Seconds)
