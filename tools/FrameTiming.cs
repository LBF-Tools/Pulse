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

    static Action<IntPtr,IntPtr> FrameProbe(int display){
        if(display==0)return CheckFrame;
        IntPtr[] monitors;Rectangle[] bounds;
        GetDisplays(out monitors,out bounds);
        Check(display>0&&display<=monitors.Length,"requested display unavailable");
        var area=bounds[display-1];
        var target=monitors[display-1];
        Console.WriteLine("Display {0} | {1} x {2} | launch times include repositioning when needed",display,area.Width,area.Height);
        return (list,edit)=>{
            var w=GetAncestor(list,2);
            Check(w!=IntPtr.Zero,"missing fixture window");
            if(MonitorFromWindow(w,0)!=target){
                Rectangle frame;
                Check(GetWindowRect(w,out frame),"fixture bounds");
                int x=area.X+Math.Max(0,(area.Width-(frame.Width-frame.X))/2);
                int y=area.Y+Math.Max(0,(area.Height-(frame.Height-frame.Y))/2);
                Check(SetWindowPos(w,IntPtr.Zero,x,y,0,0,0x15),"move frame fixture");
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

    static bool Exposed(IntPtr control,Rectangle area,out Rectangle desktop){
        var top=area.Location;
        Check(ClientToScreen(control,ref top),"control position");
        desktop=new Rectangle(top,area.Size);
        foreach(var x in new[]{desktop.Left,desktop.Left+area.Width/2,desktop.Right-1})
            foreach(var y in new[]{desktop.Top,desktop.Top+area.Height/2,desktop.Bottom-1})
                if(WindowFromPoint(new Point(x,y))!=control)return false;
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
            for(int i=0;i<runs;i++){
                var stages=MeasureStartup(exe,true,false,probe);
                launches[i]=stages[1];
                spawn[i]=stages[2];
                paint[i]=stages[4];
                overhead[i]=stages[1]-stages[4];
            }
            ReportFrames("Process start returned",spawn);
            ReportFrames("Launch through Win32 search paint",paint);
            ReportFrames("Paint to desktop match including capture",overhead);
            ReportFrames("Launch through typed search",launches);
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
            var probe=FrameProbe(display);
            foreach(var path in paths)MeasureStartup(path,true,false,probe);
            for(int i=0;i<runs;i++){
                CheckTestDesktop("paired launch");
                for(int j=0;j<2;j++){
                    int index=(i+j)%2;
                    times[index][i]=MeasureStartup(paths[index],true,false,probe)[1];
                }
            }
            ReportFrames("Current typed search",times[0]);
            ReportFrames("Baseline typed search",times[1]);
        }finally{SetThreadDpiAwarenessContext(old);}
    }

    // Measure one full list at a fixed rate. Only the test host reads back
    // pixels. Establish the display before starting the target CPU counters.
    public static void VisibleCost(string exe,int display,int seconds){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("visible cost startup");
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                FrameProbe(display)(list,IntPtr.Zero);
                var monitor=MonitorFromWindow(w,0);
                Thread.Sleep(6000);
                Action verify=()=>{
                    CheckTestDesktop("visible cost");
                    Check(monitor!=IntPtr.Zero && MonitorFromWindow(w,0)==monitor &&
                        !IsIconic(w) && IsWindowVisible(list) && Count(list)>0 && SearchText(edit)=="" &&
                        Send(GetDlgItem(w,19),0x147,0,0).ToInt32()==1 &&
                        Send(GetDlgItem(w,20),0xf0,0,0).ToInt32()==1,"full list, display or rate changed");
                    CheckFrame(list,IntPtr.Zero);
                };
                verify();
                app.Resources("Start");
                ulong idle,kernel,user;
                Check(GetSystemTimes(out idle,out kernel,out user) && GetActiveProcessorCount(0xffff)<=64,"system CPU");
                app.Begin();
                var clock=Stopwatch.StartNew();
                for(int at=Math.Min(seconds,60);;at=Math.Min(seconds,at+60)){
                    Thread.Sleep(Math.Max(0,at*1000-(int)clock.ElapsedMilliseconds));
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
                    foreach(var offset in positions){
                        Check(SetWindowPos(w,IntPtr.Zero,area.X+offset.X,area.Y+offset.Y,0,0,0x11),"move to display");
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
