param([ValidateRange(10,3600)][int]$Seconds=90,[string]$OutputFile)
$ErrorActionPreference='Stop'
$folder=[IO.Directory]::CreateDirectory("$PSScriptRoot\..\artifacts")
$file=if ($OutputFile) { [IO.Path]::GetFullPath($OutputFile) } else { Join-Path $folder.FullName 'system-load.txt' }
# Capture only the aggregate counters used by Auto, never a process list.
Add-Type -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.IO;
public static class PulseLoad {
    [DllImport("kernel32")] static extern bool GetSystemTimes(out ulong idle,out ulong kernel,out ulong user);
    [StructLayout(LayoutKind.Sequential)] struct Memory {
        public uint Size,Load;
        public ulong Total,Available,Page,FreePage,Virtual,FreeVirtual,Extended;
    }
    [DllImport("kernel32")] static extern bool GlobalMemoryStatusEx(ref Memory m);
    public static void Record(string path,int seconds){
        using(var file=new StreamWriter(path,false,new System.Text.UTF8Encoding(false))){
            var clock=Stopwatch.StartNew();
            for(int i=0;i<=seconds;i++){
                Thread.Sleep(Math.Max(0,i*1000-(int)clock.ElapsedMilliseconds));
                ulong idle,kernel,user;
                var m=new Memory{Size=(uint)Marshal.SizeOf(typeof(Memory))};
                if(!GetSystemTimes(out idle,out kernel,out user)||!GlobalMemoryStatusEx(ref m))
                    throw new Exception("System counters unavailable");
                file.WriteLine("{0} {1} {2}",idle,kernel+user,m.Available);
                file.Flush();
            }
        }
    }
}
'@
[PulseLoad]::Record($file,$Seconds)
Write-Output $file
