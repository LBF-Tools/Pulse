# Aggregate only the anonymous records written by recovery.ps1. Keep test
# data in memory so the self-test can never contribute a participant.
[CmdletBinding(DefaultParameterSetName='Report')]
param(
    [Parameter(ParameterSetName='Report')][string]$Root,
    [Parameter(ParameterSetName='Report')][switch]$Paired,
    [Parameter(Mandatory,ParameterSetName='Test')][switch]$SelfTest
)
$ErrorActionPreference='Stop'
if (!$Root) {$Root=Join-Path (Split-Path -Parent $PSScriptRoot) 'artifacts'}
$tools='Pulse','Windows Task Manager','FastTask','Argus'
$tasks='Find','CPU','Recover'
$order=0,1,3,2
function Get-TrialMedian($Values) {
    $sorted=@($Values | Sort-Object)
    if (!$sorted.Count) {return}
    $lower=[Math]::Floor(($sorted.Count-1)/2)
    $upper=[Math]::Floor($sorted.Count/2)
    ($sorted[$lower]+$sorted[$upper])/2
}
function Get-TrialSummary($Records,[switch]$Compare) {
    $seen=@{}
    foreach($r in $Records) {
        foreach($field in 'participant','round','confidence','elapsed_ms') {
            if ($r.$field -isnot [long] -and $r.$field -isnot [int]) {throw "Invalid numeric field $field."}
        }
        if ($r.participant -notin (1..8) -or $r.round -notin (1..4) -or $r.task -notin $tasks -or
            $r.confidence -notin (1..5) -or
            $r.elapsed_ms -lt 0 -or $r.tool -ne $tools[($order[$r.round-1]+$r.participant-1)%4]) {
            throw 'Invalid trial or unexpected tool order. Check the original trial files.'
        }
        $allowed=@('completed','skipped','timeout','wrong document closed')
        if ($r.task -eq 'Recover') {$allowed+='still open'} else {$allowed+='wrong PID','document closed'}
        if ($r.outcome -notin $allowed) {throw 'Unrecognized trial outcome.'}
        $key="$($r.participant)/$($r.round)/$($r.task)"
        if ($seen.ContainsKey($key)) {throw "Duplicate participant/round/task $key. Keep one study per folder."}
        $seen[$key]=$true
    }
    $participants=@($Records | ForEach-Object {$_.participant} | Sort-Object -Unique)
    if ($Compare) {
        # Match anonymous participants within each task. Missing observations,
        # unsuccessful responses and time differences have distinct denominators.
        foreach ($other in $tools[1..3]) {
            foreach ($task in $tasks) {
                $matched=0
                $pulseOnly=0
                $otherOnly=0
                $neither=0
                $delta=@(foreach ($p in $participants) {
                    $rows=@($Records | Where-Object { $_.participant -eq $p -and $_.task -eq $task })
                    $a=$rows | Where-Object tool -eq 'Pulse'
                    $b=$rows | Where-Object tool -eq $other
                    if (!$a -or !$b) { continue }
                    $matched++
                    if ($a.outcome -eq 'completed' -and $b.outcome -eq 'completed') {
                        [long]$a.elapsed_ms - [long]$b.elapsed_ms
                    } elseif ($a.outcome -eq 'completed') { $pulseOnly++ }
                    elseif ($b.outcome -eq 'completed') { $otherOnly++ }
                    else { $neither++ }
                })
                [pscustomobject][ordered]@{
                    Other=$other
                    Task=$task
                    MissingPair=$participants.Count-$matched
                    Matched=$matched
                    PulseOnlyCompleted=$pulseOnly
                    OtherOnlyCompleted=$otherOnly
                    NeitherCompleted=$neither
                    BothCompleted=$delta.Count
                    PulseFaster=@($delta | Where-Object { $_ -lt 0 }).Count
                    Tied=@($delta | Where-Object { $_ -eq 0 }).Count
                    OtherFaster=@($delta | Where-Object { $_ -gt 0 }).Count
                    MedianPulseMinusOtherMs=Get-TrialMedian $delta
                }
            }
        }
        return
    }
    foreach($tool in $tools) {
        foreach($task in $tasks) {
            $rows=@($Records | Where-Object {$_.tool -eq $tool -and $_.task -eq $task})
            $ok=@($rows | Where-Object outcome -eq 'completed')
            [pscustomobject][ordered]@{
                Tool=$tool
                Task=$task
                Participants=$participants.Count
                Missing=$participants.Count-$rows.Count
                Completed=$ok.Count
                WrongPID=@($rows | Where-Object outcome -eq 'wrong PID').Count
                WrongClosed=@($rows | Where-Object outcome -eq 'wrong document closed').Count
                TargetClosed=@($rows | Where-Object outcome -eq 'document closed').Count
                StillOpen=@($rows | Where-Object outcome -eq 'still open').Count
                Skipped=@($rows | Where-Object outcome -eq 'skipped').Count
                Timeout=@($rows | Where-Object outcome -eq 'timeout').Count
                CompletedMedianMs=Get-TrialMedian @($ok | ForEach-Object {$_.elapsed_ms})
                ConfidenceMedian=Get-TrialMedian @($rows | ForEach-Object {$_.confidence})
            }
        }
    }
}
if ($SelfTest) {
    $records=@(foreach($p in 1..4) {
        [pscustomobject]@{participant=$p;round=@(1,3,4,2)[$p-1];task='CPU';tool='Pulse';
            elapsed_ms=100*$p;confidence=$p;outcome=@('completed','wrong PID','skipped','completed')[$p-1]}
    })
    $summary=@(Get-TrialSummary $records)
    $cpu=$summary[1]
    if ($summary.Count -ne 12 -or $summary[0].Missing -ne 4 -or $null -ne $summary[0].CompletedMedianMs -or
        $cpu.CompletedMedianMs -ne 250 -or $cpu.ConfidenceMedian -ne 2.5 -or $cpu.WrongPID -ne 1 -or
        $cpu.Skipped -ne 1 -or $cpu.Completed -ne 2) {throw 'Recovery aggregation failed'}
    try {Get-TrialSummary ($records+$records) | Out-Null; throw 'Duplicate was accepted'}
    catch {if ($_.Exception.Message -notlike 'Duplicate participant/*') {throw}}
    $controls=@(foreach($p in 1..4) {
        [pscustomobject]@{participant=$p;round=@(2,1,3,4)[$p-1];task='CPU';tool='Windows Task Manager';
            elapsed_ms=@(200,100,150,400)[$p-1];confidence=3;outcome=@('completed','completed','timeout','completed')[$p-1]}
    })
    $pairs=@(Get-TrialSummary ($records+$controls) -Compare)
    $cpu=$pairs[1]
    if ($pairs.Count -ne 9 -or $cpu.Matched -ne 4 -or $cpu.BothCompleted -ne 2 -or
        $cpu.NeitherCompleted -ne 1 -or $cpu.OtherOnlyCompleted -ne 1 -or
        $cpu.MedianPulseMinusOtherMs -ne -50 -or $cpu.PulseFaster -ne 1 -or $cpu.Tied -ne 1 -or
        $pairs[4].MissingPair -ne 4 -or $null -ne $pairs[4].MedianPulseMinusOtherMs) {throw 'Paired comparison failed'}
    'PASS recovery summary, paired outcomes, missing rounds, medians and duplicate detection. No observations saved.'
    return
}
if (!(Test-Path -LiteralPath $Root -PathType Container)) {throw "Study folder not found: $Root"}
$records=@(foreach($folder in Get-ChildItem -LiteralPath $Root -Directory -Filter 'trial-*') {
    $file=Join-Path $folder.FullName 'results.jsonl'
    if (Test-Path -LiteralPath $file -PathType Leaf) {
        foreach($line in Get-Content -LiteralPath $file -Encoding UTF8) {
            if ($line.Trim()) {$line | ConvertFrom-Json}
        }
    }
})
if (!$records.Count) {Write-Warning 'No participant trials found. Fixture self-tests are excluded.';return}
Get-TrialSummary $records -Compare:$Paired
