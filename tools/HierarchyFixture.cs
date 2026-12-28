using System;
using System.Diagnostics;
using System.Threading;
using System.Net;
using System.Net.Sockets;

// Children leave automatically when the parent's input pipe closes.
public class HierarchyFixture {
    static void StartStandbyThreads(int count){
        for(int j=0;j<count;j++){
            var t=new Thread(()=>Thread.Sleep(Timeout.Infinite));
            t.IsBackground=true;
            t.Start();
        }
    }
    public static void Main(string[] args) {
        if(args.Length==1&&args[0]=="alert"){
            Console.WriteLine("ready");
            byte[] data=null;
            string request;
            while((request=Console.ReadLine())!=null){
                if(request=="grow"){
                    data=new byte[72*1024*1024];
                    for(int i=0;i<data.Length;i+=4096)data[i]=1;
                    Console.WriteLine("grown");
                }else if(request=="work"){
                    var timer=Stopwatch.StartNew();
                    while(timer.ElapsedMilliseconds<650)Thread.SpinWait(10000);
                    Console.WriteLine("worked");
                }else break;
            }
            GC.KeepAlive(data);
            return;
        }
        if(args.Length==1&&args[0]=="network"){
            var listener=new TcpListener(IPAddress.Loopback,0);
            listener.Start();
            try{
                using(var client=new TcpClient())
                using(var udp=new UdpClient(new IPEndPoint(IPAddress.Loopback,0))){
                    client.Connect((IPEndPoint)listener.LocalEndpoint);
                    using(var peer=listener.AcceptTcpClient()){
                        Console.WriteLine("ready");
                        if(Console.ReadLine()=="drop"){
                            udp.Close();
                            Console.WriteLine("dropped");
                            if(Console.ReadLine()=="add"){
                                using(var again=new UdpClient(new IPEndPoint(IPAddress.Loopback,0))){
                                    Console.WriteLine("added");
                                    Console.ReadLine();
                                }
                            }
                        }
                    }
                }
            }finally{listener.Stop();}
            return;
        }
        if(args.Length==2&&args[0]=="file"){
            using(var file=System.IO.File.Open(args[1],System.IO.FileMode.Open,System.IO.FileAccess.Read,System.IO.FileShare.Read)){
                Console.WriteLine("ready");
                Console.ReadLine();
            }
            return;
        }
        if(args.Length>0){
            // Standby workers make the sort order change on demand. They exit
            // with this fixture child when its input pipe closes.
            string line;
            while((line=Console.ReadLine())!=null){
                int count;
                if(!Int32.TryParse(line,out count) || count<1 || count>128){
                    Console.WriteLine("invalid thread count: "+line);
                    continue;
                }
                StartStandbyThreads(count);
                Console.WriteLine("ready");
            }
            return;
        }
        var children=new Process[2];
        try{
            for(int i=0;i<children.Length;i++){
                children[i]=Process.Start(new ProcessStartInfo(
                    Process.GetCurrentProcess().MainModule.FileName,"child"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
                });
            }
            byte[] pages=null;
            string command;
            while((command=Console.ReadLine())!=null){
                // Runtime thread counts can differ across the three processes.
                // Establish a real lead, then acknowledge the change to the test.
                if(command=="prepare-order"){
                    using(var self=Process.GetCurrentProcess()){
                        int before=self.Threads.Count;
                        int high=before;
                        foreach(var worker in children){
                            worker.Refresh();
                            high=Math.Max(high,worker.Threads.Count);
                        }
                        StartStandbyThreads(high-before+4);
                        Console.WriteLine("prepared");
                    }
                }
                if(command=="move-first"||command=="move-second"){
                    int index=command=="move-first"?0:1;
                    var worker=children[index];
                    int target;
                    using(var self=Process.GetCurrentProcess())target=self.Threads.Count+4;
                    if(index==1){
                        children[0].Refresh();
                        target=Math.Max(target,children[0].Threads.Count+4);
                    }
                    worker.Refresh();
                    int count=Math.Max(1,target-worker.Threads.Count);
                    Console.WriteLine("starting "+count);
                    worker.StandardInput.WriteLine(count);
                    worker.StandardInput.Flush();
                    Console.WriteLine(worker.StandardOutput.ReadLine());
                }
                if(command=="work"){
                    var timer=Stopwatch.StartNew();
                    while(timer.ElapsedMilliseconds<350)Thread.SpinWait(10000);
                }
                if(command=="grow"){
                    pages=new byte[(pages==null?16:32)*1024*1024];
                    for(int i=0;i<pages.Length;i+=4096)pages[i]=1;
                }
            }
            GC.KeepAlive(pages);
        }finally{
            foreach(var child in children){
                if(child==null)continue;
                child.StandardInput.Close();
                child.WaitForExit(3000);
                child.Dispose();
            }
        }
    }
}
