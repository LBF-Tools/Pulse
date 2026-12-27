using System;
using System.IO;
using System.Diagnostics;
using System.Threading;

class FamilyFixture {
    static Process Child(string name){
        var path=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,name+".exe");
        var p=Process.Start(new ProcessStartInfo(path){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
        });
        if(p.StandardOutput.ReadLine()!="ready")throw new Exception("fixture not ready");
        return p;
    }
    static void Work(){
        var path=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"sample.bin");
        using(var file=new FileStream(path,FileMode.CreateNew,FileAccess.ReadWrite,FileShare.None,4096,FileOptions.DeleteOnClose)){
            var b=new byte[32768];
            var timer=Stopwatch.StartNew();
            while(!stopped){
                file.Position=0;file.Write(b,0,b.Length);
                file.Position=0;file.Read(b,0,b.Length);
                Thread.SpinWait(20000);
                Thread.Sleep(10+(int)(timer.ElapsedMilliseconds/1000%4)*15);
            }
        }
    }
    static volatile bool stopped;
    static void Main(){
        string name=Process.GetCurrentProcess().ProcessName;
        Thread work=null;
        if(name=="MediaWorker"){work=new Thread(Work);work.Start();}
        var block=new byte[(name=="RenderHost"?18:5)*1024*1024];
        for(int i=0;i<block.Length;i+=4096)block[i]=1;
        Thread.Sleep(45);
        var child=name=="PulseSuite"?Child("RenderHost"):name=="RenderHost"?Child("MediaWorker"):null;
        Process extra=null;
        try{
            Console.WriteLine("ready");
            if(Console.ReadLine()=="add"){
                extra=Child("FileCache");
                Console.WriteLine("added");
                Console.ReadLine();
            }
        }finally{
            stopped=true;
            if(work!=null)work.Join();
            foreach(var p in new[]{child,extra})if(p!=null){
                p.StandardInput.Close();p.WaitForExit(3000);p.Dispose();
            }
            GC.KeepAlive(block);
        }
    }
}
