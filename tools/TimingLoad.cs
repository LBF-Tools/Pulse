// Optional, bounded desktop contention for the research protocol. Threads
// belong to the test host and never change Pulse or system scheduling.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;

public sealed class TimingLoad : IDisposable {
    [DllImport("kernel32")] static extern bool GetSystemTimes(out ulong idle,out ulong kernel,out ulong user);
    [DllImport("kernel32")] static extern uint GetActiveProcessorCount(ushort group);
    [DllImport("kernel32")] static extern IntPtr GetCurrentThread();
    [DllImport("kernel32")] static extern UIntPtr SetThreadAffinityMask(IntPtr thread,UIntPtr mask);
    readonly Stopwatch clock = Stopwatch.StartNew();
    readonly List<Thread> workers = new List<Thread>();
    readonly List<double> samples = new List<double>();
    readonly ManualResetEvent stop = new ManualResetEvent(false);
    readonly bool loaded;
    volatile int active;
    ulong idle,total;
    Thread controller;
    string failure;

    public TimingLoad(bool loaded) {
        this.loaded=loaded;
        int cores=(int)GetActiveProcessorCount(0xffff);
        if(cores<1||cores>64)throw new NotSupportedException("Aggregate timing requires one processor group.");
        ulong kernel,user;
        if(!GetSystemTimes(out idle,out kernel,out user))throw new Exception("Unavailable CPU counters");
        total=kernel+user;
        try {
            if(loaded){
                for(int i=0;i<Math.Floor(cores*0.8);i++){
                    int slot=i;
                    var thread=new Thread(()=>{
                        // Low-priority workers can cluster on efficiency cores.
                        // Spread only these disposable threads. If a CPU is
                        // unavailable, leave that worker on its default mask.
                        if(slot<IntPtr.Size*8)
                            SetThreadAffinityMask(GetCurrentThread(),new UIntPtr(1UL<<slot));
                        while(clock.Elapsed.TotalSeconds<240&&!stop.WaitOne(0)){
                            if(slot>=active){stop.WaitOne(100);continue;}
                            long until=clock.ElapsedMilliseconds+40;
                            while(clock.ElapsedMilliseconds<until)Thread.SpinWait(2000);
                        }
                    });
                    thread.IsBackground=true;
                    thread.Priority=ThreadPriority.Lowest;
                    thread.Start();
                    workers.Add(thread);
                }
            }
            controller=new Thread(()=>Measure(cores));
            controller.IsBackground=true;
            controller.Start();
        } catch {Dispose();throw;}
    }

    void Measure(int cores){
        while(!stop.WaitOne(500)){
            ulong now,kernel,user;
            if(clock.Elapsed.TotalSeconds>=240){
                failure="Timing run exceeded the four-minute observation limit";
                break;
            }
            if(!GetSystemTimes(out now,out kernel,out user)||kernel+user<=total||now<idle||now-idle>kernel+user-total){
                failure="Invalid system CPU delta";
                break;
            }
            double load=1.0-(double)(now-idle)/(kernel+user-total);
            idle=now;
            total=kernel+user;
            if(loaded){
                int change=(int)Math.Round((0.8-load)*cores*0.75);
                active=Math.Max(0,Math.Min(workers.Count,active+change));
            }
            if(!loaded||clock.Elapsed.TotalSeconds>=4)samples.Add(100*load);
        }
        active=0;
    }

    public void Dispose(){
        stop.Set();
        if(controller!=null&&controller.IsAlive)controller.Join();
        foreach(var worker in workers)worker.Join();
        stop.Dispose();
    }

    // Read after Dispose, once no thread can append more samples.
    public string Summary(bool allowShort=false){
        if(failure!=null)throw new Exception(failure);
        if(allowShort&&samples.Count==0)return "Run too short for a half-second CPU observation.";
        if(samples.Count==0)throw new Exception("No system CPU samples");
        double sum=0;
        int inBand=0;
        foreach(double sample in samples){
            sum+=sample;
            if(sample>=75&&sample<=85)inBand++;
        }
        double mean=sum/samples.Count;
        return String.Format("Desktop CPU mean {0:F1}% | {1}/{2} intervals within 75-85% | {3}",
            mean,inBand,samples.Count,!loaded?"observed workload":
            mean>=75&&mean<=85?"loaded mean in range":"outside target, repeat under controlled load");
    }
}
