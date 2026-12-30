# Run from a normal Windows desktop using Windows PowerShell. Tests open
# disposable windows, including a deliberately unresponsive child fixture.
param(
    [ValidateSet('All','Model','Desktop','Endurance','Churn','Timing','Loaded')][string]$Suite = 'All',
    [string]$Baseline,
    [switch]$Prebuilt,
    [switch]$Quick,
    [switch]$WaitForUnlock,
    [ValidateRange(1,86400)][int]$MaxPauseSeconds = 7200
)
$ErrorActionPreference = 'Stop'
if ($WaitForUnlock -and $Suite -ne 'Churn') { throw '-WaitForUnlock requires -Suite Churn.' }
if (!$WaitForUnlock -and $PSBoundParameters.ContainsKey('MaxPauseSeconds')) {
    throw '-MaxPauseSeconds requires -WaitForUnlock.'
}
if ($Baseline) { $Baseline = (Resolve-Path -LiteralPath $Baseline).Path }
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $folder = [IO.Directory]::CreateDirectory((Join-Path $PWD 'artifacts\acceptance'))
    $log = Join-Path $folder.FullName ("{0}-{1}-{2}.txt" -f (Get-Date -Format 'yyyyMMdd-HHmmss'),$Suite,$PID)
    $shell = (Get-Command powershell.exe -CommandType Application | Select-Object -First 1).Source
    function Write-PulseResult([string]$Text) {
        Add-Content -LiteralPath $log -Value $Text -Encoding UTF8
        Write-Output $Text
    }
    function Invoke-PulseCheck([string]$Program,[string[]]$Arguments) {
        Write-PulseResult ("`n> {0} {1}" -f [IO.Path]::GetFileName($Program),($Arguments -join ' '))
        # Cargo reports build progress on stderr even on success. Use its
        # exit status, preserving both streams for later inspection.
        $previous = $ErrorActionPreference
        try {
            $ErrorActionPreference = 'Continue'
            & $Program @Arguments 2>&1 | ForEach-Object { Write-PulseResult $_.ToString() }
            $status = $LASTEXITCODE
        } finally { $ErrorActionPreference = $previous }
        Write-PulseResult "Exit $status"
        if ($status -ne 0) { throw "Check failed. See $log" }
    }
    $failedChecks = [Collections.Generic.List[string]]::new()
    function Assert-PulseDesktop([string]$Step) {
        # Churn has its own session clock, including opt-in pause/resume.
        if ($Suite -eq 'Churn') { return }
        if (!('PulseSmoke' -as [type])) {
            $refs = 'System.Drawing'
            if ($PSEdition -eq 'Core') {
                $refs = (Get-ChildItem -Path "$PSHOME/ref/*.dll","$PSHOME/System.Drawing.Common.dll","$PSHOME/System.Private.Windows.*.dll").FullName
            }
            Add-Type -ReferencedAssemblies $refs -Path "$PSScriptRoot\Smoke.cs"
        }
        try { [PulseSmoke]::CheckTestDesktop($Step) }
        catch {
            Write-PulseResult "INCOMPLETE $($_.Exception.GetBaseException().Message)"
            throw "Desktop unavailable. See $log"
        }
    }
    function Invoke-PulseDesktopCheck([string]$Name,[string[]]$Options) {
        Assert-PulseDesktop "before $Name"
        # Every desktop fixture owns its own process. Preserve its exit code
        # and continue with independent checks so failures do not hide others.
        $arguments = @('-NoProfile','-File',"tools\$Name.ps1")
        if ($Name -notin 'recovery','recovery-report') { $arguments += @('-Exe',$exe) }
        try { Invoke-PulseCheck $shell ($arguments + $Options) }
        catch {
            Assert-PulseDesktop $Name
            $failedChecks.Add("$Name $($Options -join ' ')".Trim())
            Write-PulseResult "FAILED $Name | $($_.Exception.Message)"
        }
        Assert-PulseDesktop "after $Name"
    }
    Write-PulseResult ("Pulse {0} checks | {1:o} | quick = {2} | {3} | {4} logical processors" -f $Suite,(Get-Date),$Quick.IsPresent,[Environment]::OSVersion.Version,[Environment]::ProcessorCount)
    Write-PulseResult "Log file $log"
    if ($Prebuilt) {
        if ($Suite -eq 'Model') { throw 'Model tests need the Rust project.' }
        Write-PulseResult 'Using packaged executables. Source-level checks omitted.'
    } else {
        $cargo = (Get-Command cargo.exe -CommandType Application | Select-Object -First 1).Source
    }
    if (!$Prebuilt -and $Suite -in 'All','Model') {
        Invoke-PulseCheck $shell @('-NoProfile','-File','tools\churn.ps1','-SelfTest')
        Invoke-PulseCheck $cargo @('fmt','--check')
        Invoke-PulseCheck $cargo @('clippy','--offline','--locked','--all-features','--all-targets','--','-D','warnings')
        $test = @('test','--offline','--locked','--release')
        Invoke-PulseCheck $cargo ($test + '--quiet')
        foreach ($case in 'replay_churn','bracket_collectors','scaled_control_layout') {
            Invoke-PulseCheck $cargo ($test + @($case,'--','--ignored','--nocapture'))
            if (!(Select-String -LiteralPath $log -SimpleMatch "::$case ... ok" -Quiet)) {
                throw "No passing test found for $case. See $log"
            }
        }
    }
    if ($Suite -ne 'Model') {
        Assert-PulseDesktop "$Suite startup"
        if ($Prebuilt) {
            $exe = (Resolve-Path -LiteralPath 'Pulse.exe').Path
        } else {
            $build = @('build','--release','--offline','--locked')
            Invoke-PulseCheck $cargo $build
            $exe = (Resolve-Path -LiteralPath 'target\release\pulse.exe').Path
        }
        $digest = (Get-FileHash -LiteralPath $exe).Hash
        Write-PulseResult ("Pulse {0} | {1} bytes | SHA-256 {2}" -f (Get-Item $exe).VersionInfo.ProductVersion,(Get-Item $exe).Length,$digest)
    }
    if ($Suite -in 'All','Desktop','Timing','Loaded') {
        if ($Prebuilt) {
            $trace = (Resolve-Path -LiteralPath 'diagnostics\Pulse.Trace.exe').Path
        } else {
            Invoke-PulseCheck $cargo ($build + @('--features','startup-trace','--target-dir','target\trace'))
            $trace = (Resolve-Path -LiteralPath 'target\trace\release\pulse.exe').Path
        }
        Write-PulseResult ("Diagnostic SHA-256 {0}" -f (Get-FileHash -LiteralPath $trace).Hash)
        $runs = if ($Quick) { '5' } else { '50' }
        $samples = if ($Quick) { '10' } else { '100' }
        $load = $null
        if ($Suite -in 'Timing','Loaded') {
            Assert-PulseDesktop "before timing"
            if (!('TimingLoad' -as [type])) { Add-Type -Path "$PSScriptRoot\TimingLoad.cs" }
            $load = [TimingLoad]::new($Suite -eq 'Loaded')
        }
        try {
            if ($Suite -eq 'Loaded') { Start-Sleep -Seconds 4 }
            Invoke-PulseDesktopCheck 'startup' @('-Runs',$runs,'-Search','-Modules','-ShowSamples')
            Invoke-PulseDesktopCheck 'launch-filter' @('-Trace',$trace,'-Runs',$runs,'-ShowSamples')
            Invoke-PulseDesktopCheck 'interactions' @('-Samples',$samples,'-ShowSamples')
            Invoke-PulseDesktopCheck 'interactions' @('-Samples',$samples,'-ShowSamples','-Live')
        } finally {
            if ($load) {
                $load.Dispose()
                Write-PulseResult ($load.Summary())
            }
        }
    }
    if ($Suite -in 'All','Desktop') {
        Invoke-PulseDesktopCheck 'startup-layout' @()
        Invoke-PulseDesktopCheck 'smoke' @('-CheckPaint','-Seconds','1')
        Invoke-PulseDesktopCheck 'resize' @('-SettleMs','0')
        foreach ($name in 'menus','navigation','accessibility','watchlist','sampling','manual','identity','windows','responsiveness','spikes','exits','tray') {
            Invoke-PulseDesktopCheck $name @()
        }
        Invoke-PulseDesktopCheck 'recovery' @('-SelfTest')
        Invoke-PulseDesktopCheck 'recovery-report' @('-SelfTest')
        Invoke-PulseDesktopCheck 'session-check' @('-Sleep','-Simulate')
    }
    if ($Suite -in 'All','Endurance') {
        $seconds = if ($Quick) { '30' } else { '600' }
        $options = @('-Seconds',$seconds)
        if ($Baseline) { $options += @('-Baseline',$Baseline) }
        Invoke-PulseDesktopCheck 'endurance' $options
    }
    # The two-hour live run is opt-in. The default suite already covers
    # the deterministic two-hour replay and ten minutes of real sampling.
    if ($Suite -eq 'Churn') {
        $duration = if ($Quick) { '30' } else { '7200' }
        $interval = if ($Quick) { '5' } else { '30' }
        $options = @('-Seconds',$duration,'-Interval',$interval)
        if ($WaitForUnlock) { $options += @('-WaitForUnlock','-MaxPauseSeconds',"$MaxPauseSeconds") }
        Invoke-PulseDesktopCheck 'churn' $options
    }
    if ($Suite -ne 'Model' -and (Get-FileHash -LiteralPath $exe).Hash -ne $digest) {
        throw 'Release binary changed during the checks.'
    }
    if ($failedChecks.Count) {
        Write-PulseResult ("Failed checks: " + ($failedChecks -join ', '))
        throw "One or more desktop checks failed. See $log"
    }
    Write-PulseResult "Completed $Suite checks. Evaluate timing results separately on equivalent hardware."
} finally { Pop-Location }
