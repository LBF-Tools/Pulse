// Compare the visible desktop with the fixture's painted controls. No
// screenshots, process names, window titles or pixel data are persisted.
using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Threading;

public static partial class PulseSmoke {
    [DllImport("user32")] static extern IntPtr WindowFromPoint(Point point);
    delegate bool DisplayCallback(IntPtr monitor,IntPtr dc,IntPtr rect,IntPtr data);
    [DllImport("user32")] static extern bool EnumDisplayMonitors(IntPtr dc,IntPtr rect,DisplayCallback callback,IntPtr data);
    [DllImport("user32")] static extern IntPtr MonitorFromWindow(IntPtr w,uint flags);
    [DllImport("user32")] static extern IntPtr GetAncestor(IntPtr w,uint flags);

    static void GetDisplays(out IntPtr[] monitors,out Rectangle[] bounds){
        var ids=new System.Collections.Generic.List<IntPtr>();
        var areas=new System.Collections.Generic.List<Rectangle>();
        Check(EnumDisplayMonitors(IntPtr.Zero,IntPtr.Zero,(monitor,dc,rect,data)=>{
            ids.Add(monitor);
            areas.Add(Rectangle.FromLTRB(Marshal.ReadInt32(rect),Marshal.ReadInt32(rect,4),
                Marshal.ReadInt32(rect,8),Marshal.ReadInt32(rect,12)));
            return true;
        },IntPtr.Zero),"enumerate monitors");
        monitors=ids.ToArray();
        bounds=areas.ToArray();
    }

    // Raise only our disposable fixture on arrival. Release HWND_TOPMOST
    // without activating it and before checking visibility or reading pixels.
    static void PlaceFixture(IntPtr w,int x,int y){
        Check(SetWindowPos(w,new IntPtr(-1),x,y,0,0,0x11),"place frame fixture");
        Check(SetWindowPos(w,new IntPtr(-2),0,0,0,0,0x13),"release frame fixture");
    }

    static Action<IntPtr,IntPtr> FrameProbe(int display,bool keepVisible=false,bool quiet=false){
        Check(!keepVisible||display>0,"choose a monitor for always on top");
        if(display==0)return CheckFrame;
        IntPtr[] monitors;Rectangle[] bounds;
        GetDisplays(out monitors,out bounds);
        Check(display>0&&display<=monitors.Length,"requested display unavailable");
        var area=bounds[display-1];
        var target=monitors[display-1];
        if(!quiet)Console.WriteLine("Display {0} | {1} x {2} | launch times include repositioning when needed",display,area.Width,area.Height);
        IntPtr placed=IntPtr.Zero;
        return (list,edit)=>{
            var w=GetAncestor(list,2);
            Check(w!=IntPtr.Zero,"missing fixture window");
            if(w!=placed || MonitorFromWindow(w,0)!=target){
                Rectangle frame;
                Check(GetWindowRect(w,out frame),"fixture bounds");
                int x=area.X+Math.Max(0,(area.Width-(frame.Width-frame.X))/2);
                int y=area.Y+Math.Max(0,(area.Height-(frame.Height-frame.Y))/2);
                // Place the fixture once on the explicitly chosen test display.
                // Release HWND_TOPMOST before reading pixels. Never activate
                // the window or lift it again if the user covers the test.
                Check(w!=placed,"fixture moved off the requested display");
                PlaceFixture(w,x,y);
                // Only the opt-in resource test uses Pulse's Always on top
                // command. It affects this disposable window until it closes.
                if(keepVisible){
                    Send(w,0x111,28,0);
                    Check((GetWindowStyle(w,-20)&8)!=0,"Always on top unavailable");
                }
                placed=w;
                Check(MonitorFromWindow(w,0)==target,"fixture did not reach requested display");
            }
            CheckFrame(list,edit);
        };
    }

    static int[] FramePixels(IntPtr source, Rectangle area){
        using(var b=new Bitmap(area.Width,area.Height,PixelFormat.Format32bppArgb)){
            using(var g=Graphics.FromImage(b)){
                var src=GetDC(source);
                Check(src!=IntPtr.Zero,"missing capture DC");
                try {
                    var dst=g.GetHdc();
                    try {
                        uint op=source==IntPtr.Zero?0x40cc0020u:0x00cc0020u;
                        Check(BitBlt(dst,0,0,b.Width,b.Height,src,area.X,area.Y,op),"frame capture");
                    }finally{g.ReleaseHdc(dst);}
                }finally{ReleaseDC(source,src);}
            }
            var bits=b.LockBits(new Rectangle(0,0,b.Width,b.Height),ImageLockMode.ReadOnly,PixelFormat.Format32bppArgb);
            try{
                var pixels=new int[b.Width*b.Height];
                for(int y=0;y<b.Height;y++)
                    Marshal.Copy(IntPtr.Add(bits.Scan0,y*bits.Stride),pixels,y*b.Width,b.Width);
                return pixels;
            }finally{b.UnlockBits(bits);}
        }
    }

    static bool Exposed(IntPtr control,Rectangle area,out Rectangle desktop,bool explain=false){
        var top=area.Location;
        Check(ClientToScreen(control,ref top),"control position");
        desktop=new Rectangle(top,area.Size);
        foreach(var x in new[]{desktop.Left,desktop.Left+area.Width/2,desktop.Right-1})
            foreach(var y in new[]{desktop.Top,desktop.Top+area.Height/2,desktop.Bottom-1}){
                var hit=WindowFromPoint(new Point(x,y));
                if(hit==control)continue;
                if(explain){
                    uint pid,owner;
                    GetWindowThreadProcessId(control,out pid);
                    GetWindowThreadProcessId(hit,out owner);
                    string kind=hit==IntPtr.Zero?"no window":owner==pid?"fixture control":"other window";
                    Console.WriteLine("Exposure failed at sample offset {0},{1} | {2}",x-desktop.Left,y-desktop.Top,kind);
                }
                return false;
            }
        return true;
    }

    static bool FrameMatches(IntPtr control,Rectangle area,bool edit,out string reason){
        string part=edit?"search":"list";
        reason=part+" is covered or off screen";
        Rectangle desktop;
        if(!Exposed(control,area,out desktop))return false;
        var painted=FramePixels(control,area);
        var shown=FramePixels(IntPtr.Zero,desktop);
        int first=area.Width,last=-1,ink=0;
        for(int i=0;i<painted.Length;i++){
            if(((painted[i]^painted[0])&0xffffff)!=0)ink++;
            if(((painted[i]^shown[i])&0xffffff)==0)continue;
            if(!edit){reason="list differs from the desktop at "+(i%area.Width)+","+(i/area.Width);return false;}
            int x=i%area.Width;
            first=Math.Min(x,first);last=Math.Max(x,last);
        }
        // The native insertion caret can blink between the two captures.
        // Require nonblank content even if the two blank surfaces agree.
        reason=ink<=12?part+" is blank":part+" differs across "+(last-first+1)+" columns";
        return ink>12 && last-first<2;
    }

    static void FrameAreas(IntPtr list,IntPtr edit,out Rectangle rows,out Rectangle field){
        int dpi=(int)GetDpiForWindow(list);
        Rectangle header;
        Check(GetWindowRect(Send(list,0x101f,0,0),out header),"frame header");
        int top=header.Height-header.Y+1;
        int width=Send(list,0x101d,0,0).ToInt32()+Send(list,0x101d,1,0).ToInt32();
        rows=new Rectangle(2,top,width-4,56*dpi/96);
        field=Rectangle.Empty;
        if(edit!=IntPtr.Zero){
            Rectangle bounds;
            Check(GetClientRect(edit,out bounds),"frame search box");
            field=new Rectangle(1,1,Math.Min(120*dpi/96,bounds.Width-2),bounds.Height-2);
        }
    }

    static void CheckFrame(IntPtr list,IntPtr edit){
        var clock=Stopwatch.StartNew();
        Rectangle rows,field;
        FrameAreas(list,edit,out rows,out field);
        while(true){
            string reason;
            if((edit==IntPtr.Zero||FrameMatches(edit,field,true,out reason)) && FrameMatches(list,rows,false,out reason))return;
            Check(clock.ElapsedMilliseconds<3000,"desktop pixels did not match. "+reason);
            CheckTestDesktop("frame capture");
            Thread.Sleep(2);
        }
    }

    static void ReportFrames(string label,double[] values){
        Console.WriteLine("{0} samples (ms) {1}",label,String.Join(" ",Array.ConvertAll(values,x=>x.ToString("F2"))));
        Array.Sort(values);
        int n=values.Length;
        Console.WriteLine("{0} | n={1} | median {2:F2} ms | p95 {3:F2} ms | max {4:F2} ms",label,n,
            (values[(n-1)/2]+values[n/2])/2,values[(int)Math.Ceiling(n*.95)-1],values[n-1]);
    }

    // Keep an identifiable row busy while live snapshots can change its
    // rank. Restrict each selection to the test host, then verify the same
    // instance survives removal of the filter, scrolling and CPU sorting.
    public static void CpuSortTiming(string exe,int samples,int display,bool paintOnly){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("CPU sort start");
            Action<IntPtr,IntPtr> probe=paintOnly?null:FrameProbe(display);
            using(var app=new Meter())
            using(var host=Process.GetCurrentProcess())
            using(var stop=new ManualResetEventSlim(false)){
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                var head=Send(list,0x101f,0,0);
                string query="pid:"+host.Id;
                var spin=new Thread(()=>{
                    var limit=Stopwatch.StartNew();
                    while(!stop.IsSet && limit.Elapsed.TotalSeconds<230)Thread.SpinWait(2500);
                });
                spin.IsBackground=true;
                spin.Start();
                try{
                    SetText(edit,12,0,query+" cpu>0%");
                    Wait(()=>Count(list)==1,"busy test host missing");
                    Action<string> filter=q=>Check(SetText(edit,12,0,q)!=IntPtr.Zero,"CPU filter");
                    Action<bool> paint=withEdit=>{
                        Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"finish CPU interaction paint");
                        Send(w,0,0,0);
                        if(probe!=null)probe(list,withEdit?edit:IntPtr.Zero);
                    };
                    int column=Send(list,0x101d,0,0).ToInt32()+Send(list,0x101d,1,0).ToInt32();
                    Check(head!=IntPtr.Zero && column>0 && Send(list,0x101d,2,0).ToInt32()>20,"missing CPU column");
                    int pt=(10<<16)|(column+12);
                    Action sort=()=>{Send(head,0x201,1,pt);Send(head,0x202,0,pt);paint(false);};
                    var filters=new double[samples];var selects=new double[samples];var sorts=new double[samples];
                    int moved=0,previous=-1;
                    for(int i=-2;i<samples;i++){
                        CheckTestDesktop("CPU sorting");
                        Check(spin.IsAlive&&app.OwnsWindow(),"CPU fixture expired");
                        filter("pid:4294967295");
                        filter("");
                        Check(Count(list)>20&&Selected(list)<0,"clear previous CPU selection");
                        Send(list,0x1013,Count(list)/2,0);
                        Check(Send(list,0x1027,0,0).ToInt32()>0,"scroll before filtering");
                        paint(false);
                        var t=Stopwatch.StartNew();
                        filter(query);
                        Check(Count(list)==1 && Selected(list)<0 && SearchText(edit)==query,"exact host filter");
                        paint(true);
                        double filtered=t.Elapsed.TotalMilliseconds;
                        t.Restart();
                        FirstUse(w,edit,0x28,()=>Selected(list)==0 && IsWindowVisible(GetDlgItem(w,13)),exe);
                        if(probe!=null)probe(list,IntPtr.Zero);
                        double selected=t.Elapsed.TotalMilliseconds;
                        filter("");
                        Check(Selected(list)>=0 && Count(list)>20,"selected host missing after clear");
                        Send(list,0x1013,Count(list)-1,0);
                        paint(false);
                        t.Restart();
                        sort();
                        double sorted=t.Elapsed.TotalMilliseconds;
                        int rank=Selected(list);
                        Check(rank>=0,"CPU sort lost selection");
                        if(previous>=0 && Math.Abs(rank-previous)>Count(list)/4)moved++;
                        previous=rank;
                        // Leave several selected rows across real sampling
                        // deadlines. Waiting is outside the input timings.
                        if(i>=0 && i%25==0)Thread.Sleep(1100);
                        filter(query+" cpu>0%");
                        Check(Count(list)==1&&Selected(list)==0&&IsWindowVisible(GetDlgItem(w,13)),
                            "wrong or missing busy host after CPU sort at sample "+i);
                        if(i>=0){filters[i]=filtered;selects[i]=selected;sorts[i]=sorted;}
                    }
                    Check(moved>0,"CPU header never moved the busy host between ends of the table");
                    CheckTestDesktop("CPU sort end");
                    ReportFrames("Exact PID filter after scroll",filters);
                    ReportFrames("Select test host",selects);
                    ReportFrames("CPU sort with live selection",sorts);
                    Console.WriteLine("PASS {0} verified selections, {1} large rank changes including warm-up",samples,moved);
                }finally{stop.Set();spin.Join();}
            }
        }finally{SetThreadDpiAwarenessContext(old);}
    }

    // Exactly one launch. Preserve Win32 timings even if an overlay obscures
    // the desktop. Do not warm the executable or discard a first observation.
    public static void FirstLaunch(string exe,int display){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("first launch");
            var probe=FrameProbe(display);
            Exception failure=null;
            var times=MeasureStartup(exe,true,false,(list,edit)=>{
                try{probe(list,edit);}catch(Exception e){failure=e;}
            });
            Console.WriteLine("Process start {0:F2} ms | window {1:F2} ms | populated list {2:F2} ms | filtered paint {3:F2} ms",
                times[2],times[3],times[0],times[4]);
            if(failure!=null)throw new Exception("No verified desktop frame: "+failure.Message);
            CheckTestDesktop("first launch completion");
            Console.WriteLine("Typed search through desktop match {0:F2} ms | n=1",times[1]);
        }finally{SetThreadDpiAwarenessContext(old);}
    }

    // Keep launch phases from one process together. The only values sent
    // back to the caller are clock readings and fixed stage names.
    public static string SearchTrace(string exe,int display,string log){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("search trace");
            var probe=FrameProbe(display,false,true);
            var trace=new LaunchTrace(log);
            var t=MeasureStartup(exe,true,false,probe,trace);
            string line=System.IO.File.ReadAllText(log).Trim();
            int space=line.IndexOf(' ');
            Check(space>4&&line.StartsWith("qpc="),"missing launch timestamp");
            long ticks=Int64.Parse(line.Substring(4,space-4));
            double entry=(ticks-trace.Begin)*1000000.0/Stopwatch.Frequency;
            Check(entry>=0&&entry<=t[1]*1000,"entry outside measurement");
            return String.Format(System.Globalization.CultureInfo.InvariantCulture,
                "spawn={0:F0} entry={1:F0} window_seen={2:F0} rows_seen={3:F0} input={4:F0} filtered={5:F0} desktop={6:F0} {7}",
                t[2]*1000,entry,t[3]*1000,t[0]*1000,trace.Input*1000,t[4]*1000,t[1]*1000,line.Substring(space+1));
        }finally{SetThreadDpiAwarenessContext(old);}
    }

    // Keep observations paired. Separate percentile ranks can refer to
    // different launches, especially when desktop readback is delayed.
    static void SlowLaunches(string label,double[][] trials){
        var order=new int[trials.Length];
        int over250=0,over500=0;
        for(int i=0;i<trials.Length;i++){
            order[i]=i;
            if(trials[i][1]>250)over250++;
            if(trials[i][1]>500)over500++;
        }
        Array.Sort(order,(a,b)=>trials[b][1].CompareTo(trials[a][1]));
        Console.WriteLine("{0} | over 250 ms {1}/{3} | over 500 ms {2}/{3}",label,over250,over500,trials.Length);
        for(int j=0;j<Math.Min(3,order.Length);j++){
            var t=trials[order[j]];
            Console.WriteLine("{0} #{1} (ms) | start return {2:F2} | until window seen {3:F2} | until rows seen {4:F2} | search and paint {5:F2} | desktop match {6:F2} | total {7:F2}",
                label,order[j]+1,t[2],t[3]-t[2],t[0]-t[3],t[4]-t[0],t[1]-t[4],t[1]);
        }
    }

    public static void FrameTiming(string exe,int runs,int samples,int display){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("frame timing start");
            var probe=FrameProbe(display);
            MeasureStartup(exe,true,false,probe);
            var launches=new double[runs];
            var spawn=new double[runs];
            var paint=new double[runs];
            var overhead=new double[runs];
            var trials=new double[runs][];
            for(int i=0;i<runs;i++){
                var stages=MeasureStartup(exe,true,false,probe);
                trials[i]=stages;
                launches[i]=stages[1];
                spawn[i]=stages[2];
                paint[i]=stages[4];
                overhead[i]=stages[1]-stages[4];
            }
            ReportFrames("Process start returned",spawn);
            ReportFrames("Launch through Win32 search paint",paint);
            ReportFrames("Paint to desktop match including capture",overhead);
            ReportFrames("Launch through typed search",launches);
            SlowLaunches("Typed search",trials);
            ReportFrames("Busy PID",BusyTimes(exe,runs,null,probe));
            var live=MeasureInteractions(exe,samples,true,probe);
            ReportFrames("Filter",live[0]);
            ReportFrames("Select",live[1]);
            ReportFrames("Reverse PID sort",live[2]);
            CheckTestDesktop("frame timing end");
        }finally{SetThreadDpiAwarenessContext(old);}
    }

    public static void CompareLaunchFrames(string exe,string baseline,int runs,int display){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            var paths=new[]{exe,baseline};
            var times=new[]{new double[runs],new double[runs]};
            var trials=new[]{new double[runs][],new double[runs][]};
            var probe=FrameProbe(display);
            foreach(var path in paths)MeasureStartup(path,true,false,probe);
            for(int i=0;i<runs;i++){
                CheckTestDesktop("paired launch");
                for(int j=0;j<2;j++){
                    int index=(i+j)%2;
                    trials[index][i]=MeasureStartup(paths[index],true,false,probe);
                    times[index][i]=trials[index][i][1];
                }
            }
            ReportFrames("Current typed search",times[0]);
            ReportFrames("Baseline typed search",times[1]);
            SlowLaunches("Current",trials[0]);
            SlowLaunches("Baseline",trials[1]);
        }finally{SetThreadDpiAwarenessContext(old);}
    }

    // Measure one full list at a fixed rate. Only the test host reads back
    // pixels. Establish the display before starting the target CPU counters.
    public static void VisibleCost(string exe,int display,int seconds,bool keepVisible){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("visible cost startup");
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                Console.WriteLine("Always on top for this test window: {0}",keepVisible);
                FrameProbe(display,keepVisible)(list,IntPtr.Zero);
                var monitor=MonitorFromWindow(w,0);
                Thread.Sleep(6000);
                Action verify=()=>{
                    CheckTestDesktop("visible cost");
                    Check(app.OwnsWindow(),"test window closed");
                    Check(monitor!=IntPtr.Zero && MonitorFromWindow(w,0)==monitor,"fixture changed displays");
                    Check(!IsIconic(w) && IsWindowVisible(list),"table hidden or minimized");
                    Check(Count(list)>0 && SearchText(edit)=="","empty or filtered list");
                    Check(Send(GetDlgItem(w,19),0x147,0,0).ToInt32()==1,"refresh rate changed");
                    Check(Send(GetDlgItem(w,20),0xf0,0,0).ToInt32()==1,"left the List view");
                    CheckFrame(list,IntPtr.Zero);
                };
                verify();
                app.Resources("Start");
                ulong idle,kernel,user;
                Check(GetSystemTimes(out idle,out kernel,out user) && GetActiveProcessorCount(0xffff)<=64,"system CPU");
                app.Begin(splitCpu:true);
                var clock=Stopwatch.StartNew();
                Rectangle rows,unused;
                FrameAreas(list,IntPtr.Zero,out rows,out unused);
                for(int at=1;at<=seconds;at++){
                    Thread.Sleep(Math.Max(0,at*1000-(int)clock.ElapsedMilliseconds));
                    Check(clock.ElapsedMilliseconds-at*1000<1000,"missed visibility check at second "+at);
                    CheckTestDesktop("visible second "+at);
                    Check(!IsIconic(w)&&MonitorFromWindow(w,0)==monitor,"fixture hidden or moved at second "+at);
                    if(keepVisible)Check((GetWindowStyle(w,-20)&8)!=0,"Always on top was turned off");
                    Check(Exposed(list,rows,out unused,true),"list covered at second "+at);
                    // Keep early observations if the desktop later becomes
                    // unavailable. Only the full requested duration can pass.
                    if(at!=10 && at!=30 && at%60!=0 && at!=seconds)continue;
                    verify();
                    ulong a,b,c;
                    Check(GetSystemTimes(out a,out b,out c) && a>=idle && b>=kernel && c>=user,"CPU sample");
                    double total=(b-kernel)+(c-user);
                    Check(total>0 && a-idle<=total,"CPU delta");
                    Console.WriteLine("Cumulative desktop CPU {0:F2}%",100*(1-(a-idle)/total));
                    app.End("Every 1 s");
                    if(at==seconds)break;
                }
                app.Resources("End");
                Console.WriteLine("PASS {0} one-second exposure checks, with desktop pixel matches at startup, checkpoints and completion.",seconds);
            }
        }finally{SetThreadDpiAwarenessContext(old);}
    }

    public static void DisplayMoves(string exe,int passes){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("display test");
            IntPtr[] monitors;Rectangle[] bounds;
            GetDisplays(out monitors,out bounds);
            Check(monitors.Length>=2,"this test requires two connected monitors");
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                var query="pid:"+app.Id;
                SetText(edit,12,0,query);
                Wait(()=>Count(list)==1,"one test row");
                Check(Post(edit,0x100,0x28,1),"select owned process");
                Func<bool> selected=()=>SearchText(edit)==query && Count(list)==1 && Selected(list)==0 &&
                    IsWindowVisible(GetDlgItem(w,13));
                Wait(selected,"initial selection");
                var scales=new System.Collections.Generic.HashSet<uint>();
                int transitions=0;
                int start=Array.IndexOf(monitors,MonitorFromWindow(w,0));
                Check(start>=0,"window has no monitor");
                for(int step=1;step<=passes*monitors.Length;step++){
                    CheckTestDesktop("display move");
                    int i=(start+step)%monitors.Length;
                    var area=bounds[i];
                    Rectangle frame;
                    Check(GetWindowRect(w,out frame),"move bounds");
                    int dx=Math.Max(0,area.Width-(frame.Width-frame.X));
                    int dy=Math.Max(0,area.Height-(frame.Height-frame.Y));
                    var before=GetDpiForWindow(w);
                    Console.WriteLine("Moving to display {0}, from {1} DPI",i+1,before);
                    // A desktop overlay can cover the centre of one display.
                    // Reposition only the test window, before checking pixels.
                    // Never move another window or retry a content mismatch.
                    var positions=new[]{new Point(dx/2,dy/2),new Point(dx/8,dy/8),
                        new Point(7*dx/8,dy/8),new Point(dx/8,3*dy/4),new Point(7*dx/8,3*dy/4)};
                    for(int p=0;p<positions.Length;p++){
                        var offset=positions[p];
                        if(p==0)PlaceFixture(w,area.X+offset.X,area.Y+offset.Y);
                        else Check(SetWindowPos(w,IntPtr.Zero,area.X+offset.X,area.Y+offset.Y,0,0,0x15),"move to display");
                        Wait(()=>MonitorFromWindow(w,0)==monitors[i] && selected(),"move lost selection");
                        Rectangle rows,field,unused;
                        FrameAreas(list,edit,out rows,out field);
                        if(Exposed(edit,field,out unused)&&Exposed(list,rows,out unused))break;
                        Console.WriteLine("Covered control on display {0} before measurement",i+1);
                    }
                    CheckFrame(list,edit);
                    uint dpi=GetDpiForWindow(w);
                    Check(dpi>0,"missing DPI");
                    scales.Add(dpi);
                    if(dpi!=before)transitions++;
                    Console.WriteLine("Move verified. Checking restore.");
                    Check(Post(w,0x112,0xf020,0),"minimize fixture");
                    Wait(()=>IsIconic(w),"fixture did not minimize");
                    Check(Post(w,0x112,0xf120,0),"restore fixture");
                    Wait(()=>!IsIconic(w)&&IsWindowVisible(w)&&selected(),"restore lost selection");
                    CheckFrame(list,edit);
                    Check(MonitorFromWindow(w,0)==monitors[i] && dpi==GetDpiForWindow(w),"restore changed display");
                    Console.WriteLine("Move {0} | display {1} | {2} x {3} | {4} DPI | selection and restore verified",
                        step,i+1,area.Width,area.Height,dpi);
                }
                Console.WriteLine("PASS {0} moves and restores across {1} displays | {2} distinct DPI values | {3} DPI changes",
                    passes*monitors.Length,monitors.Length,scales.Count,transitions);
            }
        }finally{SetThreadDpiAwarenessContext(old);}
    }
}
