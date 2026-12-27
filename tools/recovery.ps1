# Local, opt-in practice and counterbalanced task trials.
[CmdletBinding(DefaultParameterSetName='Check')]
param(
    [Parameter(ParameterSetName='Check')][switch]$SelfTest,
    [Parameter(Mandatory,ParameterSetName='Study')][ValidateRange(1,8)][int]$Participant,
    [Parameter(Mandatory,ParameterSetName='Study')][ValidateRange(1,4)][int]$Round
)
$ErrorActionPreference='Stop'
$check=$PSCmdlet.ParameterSetName -eq 'Check'
$tools='Pulse','Windows Task Manager','FastTask','Argus'
# Each tool precedes each other tool once per group of four participants.
$order=0,1,3,2
if(!$check){
    $tool=$tools[($order[$Round-1]+$Participant-1)%4]
    Write-Output "Round $Round. Open $tool in its default process view."
    Write-Output 'Use only the two disposable Pulse practice documents. Never end an unrelated app.'
    Write-Output 'Press Enter without an answer to skip a task. Each trial has a 60-second limit.'
    if((Read-Host 'Type ready to start') -ne 'ready'){return}
}
$folder=[IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\trial-$([Guid]::NewGuid().ToString('N'))")
$fixture=Join-Path $folder.FullName 'PulsePractice.exe'
Add-Type -Path "$PSScriptRoot\RecoveryFixture.cs" -ReferencedAssemblies System.Windows.Forms,System.Drawing -OutputAssembly $fixture -OutputType ConsoleApplication
Add-Type -Namespace Practice -Name Window -MemberDefinition '[DllImport("user32")] public static extern bool IsHungAppWindow(IntPtr window);'
function Confirm-TrialReply($Child,[string]$Expected) {
    $reply=$Child.StandardOutput.ReadLineAsync()
    if(!$reply.Wait(10000) -or $reply.Result -ne $Expected){throw "Practice document missed $Expected"}
}
function Test-TrialOutcome($Action,$Answer,$Target,$Other,$Duration){
    if($Other.HasExited){return 'wrong document closed'}
    if($Duration -gt 60000){return 'timeout'}
    if([string]::IsNullOrWhiteSpace($Answer)){return 'skipped'}
    if($Action -eq 'Recover'){
        if($Target.HasExited){return 'completed'}
        return 'still open'
    }
    if($Target.HasExited){return 'document closed'}
    if($Answer.Trim() -eq $Target.Id.ToString()){return 'completed'}
    return 'wrong PID'
}
foreach($action in 'Find','CPU','Recover'){
    $children=@()
    try {
        foreach($name in 'Orchid','Maple'){
            $info=[Diagnostics.ProcessStartInfo]::new($fixture,$name)
            $info.UseShellExecute=$false
            $info.CreateNoWindow=$true
            $info.RedirectStandardInput=$true
            $info.RedirectStandardOutput=$true
            $child=[Diagnostics.Process]::Start($info)
            $children+=$child
            Confirm-TrialReply $child 'ready'
            $child.Refresh()
            if(!$child.MainWindowHandle){throw 'Missing practice window'}
        }
        $index=Get-Random -Maximum 2
        $target=$children[$index]
        $other=$children[1-$index]
        $handle=$target.MainWindowHandle
        $prompt="Find the PID for $($target.MainWindowTitle)"
        if($action -eq 'CPU'){
            $before=$target.TotalProcessorTime
            $target.StandardInput.WriteLine('busy')
            Confirm-TrialReply $target 'busy'
            Start-Sleep -Milliseconds 1500
            $target.Refresh()
            if(($target.TotalProcessorTime-$before).TotalMilliseconds -lt 100){throw 'Practice CPU load missing'}
            $prompt='Which PulsePractice.exe is using CPU? Enter its PID'
        } elseif($action -eq 'Recover'){
            $target.StandardInput.WriteLine('stall')
            Confirm-TrialReply $target 'stalled'
            $timeout=[Diagnostics.Stopwatch]::StartNew()
            while(![Practice.Window]::IsHungAppWindow($handle)){
                if($timeout.ElapsedMilliseconds -gt 15000){throw 'Windows did not mark the practice window as hung'}
                Start-Sleep -Milliseconds 100
            }
            $prompt='End only the unresponsive PulsePractice.exe. Type done when it exits'
        }
        if($check){
            if($action -eq 'Recover'){
                $target.StandardInput.WriteLine('release')
                Confirm-TrialReply $target 'responsive'
                $target.StandardInput.WriteLine('finish')
                if(!$target.WaitForExit(5000)){throw 'Practice document did not close'}
            }
            if((Test-TrialOutcome $action $target.Id.ToString() $target $other 100) -ne 'completed'){throw 'Scoring error'}
            if((Test-TrialOutcome $action '' $target $other 100) -ne 'skipped'){throw 'Skip scoring error'}
            if((Test-TrialOutcome $action 'done' $target $other 60001) -ne 'timeout'){throw 'Timeout scoring error'}
            if($action -ne 'Recover' -and (Test-TrialOutcome $action $other.Id.ToString() $target $other 100) -ne 'wrong PID'){throw 'Wrong selection scoring error'}
            Write-Output "PASS $action practice setup, sibling survival and scoring"
        } else {
            $timer=[Diagnostics.Stopwatch]::StartNew()
            $answer=Read-Host $prompt
            $ms=$timer.ElapsedMilliseconds
            $outcome=Test-TrialOutcome $action $answer $target $other $ms
        }
    } finally {
        foreach($child in $children){
            try {
                # EOF releases the stall, stops the single busy thread and closes the form.
                $child.StandardInput.Close()
                if(!$child.WaitForExit(10000)){throw 'Practice fixture cleanup timed out'}
            } finally { $child.Dispose() }
        }
    }
    if(!$check){
        do {$confidence=Read-Host 'Confidence from 1 (low) to 5 (high)'} until($confidence -match '^[1-5]$')
        $record=[ordered]@{participant=$Participant;round=$Round;tool=$tool;task=$action;outcome=$outcome;elapsed_ms=$ms;confidence=[int]$confidence}
        Add-Content -LiteralPath (Join-Path $folder.FullName 'results.jsonl') -Encoding UTF8 -Value ($record|ConvertTo-Json -Compress)
    }
}
if($check){Write-Output 'Fixture self-check only. No human observations recorded.'}
else {Write-Output "Trial results saved in $($folder.FullName)"}
