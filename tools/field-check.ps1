# Run on a test desktop with Pulse unobstructed. Keep the environment and
# original timings together, including failed attempts. Never elevate or
# change display settings. Launch a new PowerShell host for each fixture.
param(
    [string]$Exe = "$PSScriptRoot\..\Pulse.exe",
    [string]$Probe = "$PSScriptRoot\..\diagnostics\snapshot-probe.exe",
    [ValidateRange(0,128)][int]$Display = 0,
    [switch]$Loaded,
    [switch]$Quick,
    [switch]$VisibleCost,
    [switch]$KeepVisible,
    [switch]$Displays
)
$ErrorActionPreference='Stop'
if ($KeepVisible -and (!$VisibleCost -or !$Display)) {throw '-KeepVisible needs -VisibleCost and an explicit -Display.'}
$binary=(Resolve-Path -LiteralPath $Exe).Path
$probePath=(Resolve-Path -LiteralPath $Probe).Path
$folder=[IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\field-$(Get-Date -Format yyyyMMdd-HHmmss)-$PID").FullName
"Field check logs in $folder"
Add-Type -AssemblyName System.Windows.Forms
$system=Get-CimInstance Win32_OperatingSystem
$cpu=Get-CimInstance Win32_Processor
$principal=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
$hostInfo=[ordered]@{
    Started=(Get-Date).ToString('o')
    Windows=$system.Caption
    Build="$($system.Version).$((Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').UBR)"
    LastBoot=$system.LastBootUpTime.ToString('o')
    Elevated=$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    LogicalProcessors=[Environment]::ProcessorCount
    PhysicalCores=($cpu | Measure-Object NumberOfCores -Sum).Sum
    VisibleMemoryMiB=[Math]::Round($system.TotalVisibleMemorySize/1024)
    AvailableMiB=[Math]::Round($system.FreePhysicalMemory/1024)
    ProcessCount=@(Get-Process).Count
    PowerPlan=(powercfg.exe /getactivescheme)
    HighContrast=[Windows.Forms.SystemInformation]::HighContrast
    Remote=[Windows.Forms.SystemInformation]::TerminalServerSession
    Displays=[Windows.Forms.Screen]::AllScreens.Count
    DisplayIndex=$Display
    Version=(Get-Item -LiteralPath $binary).VersionInfo.ProductVersion
    SHA256=(Get-FileHash -LiteralPath $binary).Hash
    ProbeSHA256=(Get-FileHash -LiteralPath $probePath).Hash
    Quick=$Quick.IsPresent
    Loaded=$Loaded.IsPresent
    KeepVisible=$KeepVisible.IsPresent
}
$hostInfo | ConvertTo-Json | Set-Content "$folder\environment.json" -Encoding UTF8
$results=[Collections.Generic.List[object]]::new()
function Invoke-FieldCheck([string]$Name,[string]$Command,[string[]]$Arguments){
    Write-Host "Running $Name"
    $file=Join-Path $folder "$Name.txt"
    $previous=$ErrorActionPreference
    try {
        $ErrorActionPreference='Continue'
        & $Command @Arguments 2>&1 | ForEach-Object {$_.ToString()} | Out-File $file -Encoding utf8 -ErrorAction Stop
        $code=$LASTEXITCODE
    } finally { $ErrorActionPreference=$previous }
    $results.Add([pscustomobject]@{Check=$Name;Exit=$code})
    $results | Export-Csv "$folder\commands.csv" -NoTypeInformation
    Get-Content $file | Where-Object {$_ -match ' \| n=|^Desktop CPU|^PASS |^Every 1 s|^nt_basic skipped'}
    if ($code -ne 0) {Write-Warning "$Name did not complete. See $file"}
}
function Invoke-FieldScript([string]$Name,[string]$Script,[string[]]$Options) {
    Invoke-FieldCheck $Name 'powershell.exe' (@('-NoProfile','-File',"$PSScriptRoot\$Script.ps1",'-Exe',$binary)+$Options)
}
$timing=@('-Display',"$Display")
if($Quick){$timing+=@('-Runs','5','-Samples','10')}
Invoke-FieldCheck 'collectors' $probePath @()
Invoke-FieldScript 'accessibility' 'accessibility' @()
Invoke-FieldScript 'frames' 'frame-timing' $timing
Invoke-FieldScript 'cpu-sort' 'frame-timing' ($timing+'-CpuSort')
if ($Loaded) {
    Invoke-FieldScript 'frames-loaded' 'frame-timing' ($timing+'-Loaded')
    Invoke-FieldScript 'cpu-sort-loaded' 'frame-timing' ($timing+'-Loaded'+'-CpuSort')
}
if ($Displays) {Invoke-FieldScript 'displays' 'display-moves' @()}
if ($VisibleCost) {
    $seconds=if($Quick){'10'}else{'600'}
    $options=@('-Display',"$Display",'-Seconds',$seconds)
    if ($KeepVisible) {$options+='-KeepVisible'}
    Invoke-FieldScript 'visible' 'visible-cost' $options
}
if ((Get-FileHash -LiteralPath $binary).Hash -ne $hostInfo.SHA256) {throw 'Pulse changed during testing.'}
if ($results | Where-Object {$_.Exit -ne 0}) {throw "Incomplete checks. See $folder\commands.csv"}
if ($Quick) {'Short run only. Insufficient trials for acceptance.'}
'Commands completed. Review workload, unavailable counters, display scales and timing limits separately.'
