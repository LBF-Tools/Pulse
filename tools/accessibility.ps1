param(
    [string]$Exe = "$PSScriptRoot\..\target\release\pulse.exe",
    [switch]$NativeUIA
)
$ErrorActionPreference='Stop'
if ($NativeUIA) {
    $compiler=(Get-Command cl.exe -CommandType Application | Select-Object -First 1).Source
    $dir=[IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts\uia-$([guid]::NewGuid().ToString('N'))")
    $probe=Join-Path $dir.FullName 'SelectionProbe.exe'
    Push-Location $dir.FullName
    try {
        & $compiler /nologo /EHsc /std:c++17 /O2 "$PSScriptRoot\SelectionProbe.cpp" user32.lib ole32.lib oleaut32.lib
        if ($LASTEXITCODE -or !(Test-Path -LiteralPath $probe)) { throw 'Unable to build selection probe.' }
    } finally { Pop-Location }
}
Add-Type -AssemblyName Accessibility
Add-Type -ReferencedAssemblies Accessibility -TypeDefinition @"
using Accessibility;
using System;
using System.Runtime.InteropServices;
public class AccessiblePulse {
 [DllImport("oleacc.dll")] public static extern int AccessibleObjectFromWindow(IntPtr w,uint kind,ref Guid iid,[MarshalAs(UnmanagedType.Interface)] out IAccessible acc);
 [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr window,int id);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
 [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
 public static bool SelectionReady(IntPtr window,IntPtr list) {
    return Send(list,0x100c,-1,2).ToInt32()==0 && Send(list,0x100c,-1,1).ToInt32()==0
        && IsWindowVisible(GetDlgItem(window,13)) && GetAsyncKeyState(0x10)>=0
        && GetAsyncKeyState(0x11)>=0 && GetAsyncKeyState(0x12)>=0;
 }
 // Test the row exposed to assistive technology independently of the
 // list-view messages used to drive selection. Do not log other rows.
 public static void CheckSelection(IntPtr list,int pid,string name) {
    Guid g=typeof(IAccessible).GUID; IAccessible a;
    int hr=AccessibleObjectFromWindow(list,0xfffffffc,ref g,out a);
    if(hr!=0)Marshal.ThrowExceptionForHR(hr);
    var child=a.accSelection;
    if(!(child is int)||(int)child<=0||Convert.ToInt32(a.get_accRole(child))!=34||
       (Convert.ToInt32(a.get_accState(child))&2)==0||
       !String.Equals(a.get_accName(child),name,StringComparison.OrdinalIgnoreCase))
        throw new Exception("The selected process is missing from the accessible list.");
    var text=a.get_accDescription(child)??String.Empty;
    if(!text.StartsWith("PID: "+pid+",",StringComparison.Ordinal)||
       !text.Contains("CPU: ")||!text.Contains("Working set: ")||!text.Contains("Threads: "))
        throw new Exception("The accessible row is missing the expected PID or counter labels.");
 }
 [DllImport("user32.dll",EntryPoint="SendMessageW")] public static extern IntPtr Send(IntPtr w,int msg,int a,int b);
 [DllImport("user32.dll",EntryPoint="PostMessageW")] public static extern bool Post(IntPtr w,int msg,int a,int b);
 [DllImport("user32.dll",EntryPoint="SendMessageW",CharSet=CharSet.Unicode)] public static extern IntPtr Input(IntPtr w,int msg,int a,string b);
 public static string Describe(IntPtr window,int id) {
    var hwnd=GetDlgItem(window,id);
    if(hwnd==IntPtr.Zero)return "absent";
    Guid g=typeof(IAccessible).GUID;
    IAccessible a;
    int hr=AccessibleObjectFromWindow(hwnd,0xfffffffc,ref g,out a);
    if(hr!=0) Marshal.ThrowExceptionForHR(hr);
    var state=Convert.ToInt32(a.get_accState(0));
    if((state & 0x100000)==0 || (state & 0x8000)!=0)throw new Exception("Control "+id+" hidden or not focusable");
    return a.get_accName(0);
 }
}
"@
$runner = [Diagnostics.ProcessStartInfo]::new((Resolve-Path -LiteralPath $Exe).Path)
$runner.UseShellExecute = $false
$runner.WindowStyle = 'Hidden'
$p = [Diagnostics.Process]::Start($runner)
function Assert-PulseLabel([int]$Id,[string]$Name) {
    $label = [AccessiblePulse]::Describe($w,$Id)
    if ($label -notlike $Name) { throw "Control $Id expected '$Name', got '$label'" }
}
function Set-PulseTestPage([int]$Id,[string]$QueryName) {
    [void][AccessiblePulse]::Send($w,0x111,$Id,0)
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ([AccessiblePulse]::Send([AccessiblePulse]::GetDlgItem($w,$Id),0xf0,0,0).ToInt32() -ne 1) {
        if ($clock.ElapsedMilliseconds -gt 5000) { throw "Navigation to $Id failed" }
        Start-Sleep -Milliseconds 20
    }
    Assert-PulseLabel 10 $QueryName
}
try {
    if (!$p.WaitForInputIdle(5000)) { throw 'Application startup timeout' }
    $p.Refresh()
    $w = $p.MainWindowHandle
    if (!$w.ToInt64()) { throw 'Missing test window' }
    $edit = [AccessiblePulse]::GetDlgItem($w,10)
    $list = [AccessiblePulse]::GetDlgItem($w,11)
    $nav = @('All processes','Not responding','Pinned','Windows','App history','Recent exits','Performance','CPU history','Disk & network','GPU monitor','Startup apps','Services','Users')
    foreach ($pass in 1,2) {
        Assert-PulseLabel 10 'Search name, PID or filter*'
        Assert-PulseLabel 11 'Processes'
        Assert-PulseLabel 19 'Refresh interval'
        Assert-PulseLabel 99 'Menu'
        for ($i=0; $i -lt $nav.Count; $i++) { Assert-PulseLabel (100+$i) $nav[$i] }
        [void][AccessiblePulse]::Send($w,0x111,99,0)
    }
    Set-PulseTestPage 103 'Search title, app or PID'
    Set-PulseTestPage 104 'Search app history'
    Set-PulseTestPage 105 'Search recent exits'
    Assert-PulseLabel 11 'Recent exits'
    Set-PulseTestPage 110 'Search startup apps'
    Set-PulseTestPage 111 'Search services or PID'
    Set-PulseTestPage 100 'Search name, PID or filter*'
    Assert-PulseLabel 11 'Processes'
    [void][AccessiblePulse]::Input($edit,12,0,"pid:$($p.Id)")
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ([AccessiblePulse]::Send($list,0x1004,0,0).ToInt32() -ne 1) {
        if ($clock.ElapsedMilliseconds -gt 5000) { throw 'Missing fixture' }
        Start-Sleep -Milliseconds 20
    }
    if (![AccessiblePulse]::Post($edit,0x100,0x28,1)) { throw 'Could not post Down to the search edit' }
    $clock.Restart()
    while (![AccessiblePulse]::SelectionReady($w,$list)) {
        if ($clock.ElapsedMilliseconds -gt 5000) { throw 'Fixture did not gain selection, row focus and actions with modifiers released' }
        Start-Sleep -Milliseconds 20
    }
    [AccessiblePulse]::CheckSelection($list,$p.Id,[IO.Path]::GetFileName($runner.FileName))
    'PASS Microsoft Active Accessibility selected row, process name, exact PID and counter labels.'
    if ($NativeUIA) {
        & $probe $p.Id ([IO.Path]::GetFileName($runner.FileName))
        if ($LASTEXITCODE) { throw "Native UI Automation selection check failed with code $LASTEXITCODE." }
    }
    if (![AccessiblePulse]::Post($list,0x100,13,0x001c0001)) { throw 'Could not post Enter to the process table' }
    $clock.Restart()
    while (![AccessiblePulse]::IsWindowVisible([AccessiblePulse]::GetDlgItem($w,18))) {
        if ($clock.ElapsedMilliseconds -gt 5000) {
            $selected = [AccessiblePulse]::Send($list,0x100c,-1,2).ToInt32()
            $expanded = [AccessiblePulse]::IsWindowVisible([AccessiblePulse]::GetDlgItem($w,14))
            throw "Missing Details path. Selected row $selected, expanded $expanded."
        }
        Start-Sleep -Milliseconds 20
    }
    Assert-PulseLabel 18 'Executable path'
    'PASS Windows accessibility names and focusable state for 13 sidebar destinations in both widths, six searches, both tables, refresh and Details path.'
} finally {
    if (!$p.HasExited) { [void]$p.CloseMainWindow(); if (!$p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
    $p.Dispose()
}
