using System;
using System.Diagnostics;
using System.Threading;

// Every member exits when its own input pipe closes, including on test failure.
class TreeFixture {
    static Process Child(string role){
        return Process.Start(new ProcessStartInfo(Process.GetCurrentProcess().MainModule.FileName,role){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
        });
    }
    static void Main(string[] args){
        if(args[0]=="leaf"){Console.WriteLine("ready");Console.ReadLine();return;}
        Thread.Sleep(40);
        using(var child=Child(args[0]=="root"?"branch":"leaf")){
            string desc=child.StandardOutput.ReadLine();
            Console.WriteLine(child.Id+(desc=="ready"?"":" "+desc));
            if(Console.ReadLine()=="add"){
                using(var extra=Child("leaf")){
                    extra.StandardOutput.ReadLine();
                    Console.WriteLine(extra.Id);
                    Console.ReadLine();
                }
            }
        }
    }
}
