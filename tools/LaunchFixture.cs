using System;
using System.IO;
using System.Diagnostics;
using System.Threading;

// Record only the test's own launch. Exit on a local marker or after 15 seconds.
static class LaunchFixture {
    [STAThread] static void Main(string[] args){
        var dir=AppDomain.CurrentDomain.BaseDirectory;
        string stem=Path.Combine(dir,"receipt-"+Process.GetCurrentProcess().Id);
        using(var writer=new StreamWriter(stem+".tmp")){
            writer.WriteLine(Environment.CurrentDirectory);
            foreach(string arg in args) writer.WriteLine(arg);
        }
        File.Move(stem+".tmp",stem+".txt");
        for(int i=0;i<300&&!File.Exists(Path.Combine(dir,"done"));i++)Thread.Sleep(50);
    }
}
