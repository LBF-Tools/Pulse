// Integration checks target only the Pulse process launched here.
using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.Threading;
public static partial class PulseSmoke {
    // Each harness runs in its own PowerShell process. Distinguish unrelated
    // families even when long measurements overlap the desktop suite.
    public static readonly string FixtureName = "pulsefixture-"+Guid.NewGuid().ToString("N").Substring(0,8)+".exe";
    [DllImport("user32")] static extern IntPtr GetDlgItem(IntPtr w, int id);
    [DllImport("user32", EntryPoint="SendMessageW")] static extern IntPtr Send(IntPtr w,int msg,int a,int b);
    [DllImport("user32", EntryPoint="SendMessageW", CharSet=CharSet.Unicode)] static extern IntPtr SetText(IntPtr w,int msg,int a,string b);
    [DllImport("user32", EntryPoint="PostMessageW")] static extern bool Post(IntPtr w,int msg,int a,int b);
    [DllImport("user32")] static extern uint GetDpiForWindow(IntPtr w);
    [DllImport("user32")] static extern bool IsWindowEnabled(IntPtr w);
    [DllImport("user32")] static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32")] static extern bool PrintWindow(IntPtr w,IntPtr dc,uint flags);
    [DllImport("user32")] static extern bool GetWindowRect(IntPtr w,out Rectangle r);
    [DllImport("user32")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr value);
    static void Check(bool value,string message){if(!value)throw new Exception(message);}
    static int Count(IntPtr list){return Send(list,0x1004,0,0).ToInt32();}
    static void Wait(Func<bool> ready,string step){
        Stopwatch t=Stopwatch.StartNew();
        while(!ready()){Check(t.ElapsedMilliseconds<5000,step); Thread.Sleep(5);}
    }
    static void SetRate(IntPtr w,int index){
        var combo=GetDlgItem(w,19);
        int count=Send(combo,0x0146,0,0).ToInt32();
        Check(combo!=IntPtr.Zero && (count==3||count==4||count==5) && index>=0 && index<count,"refresh options");
        Send(combo,0x014e,index,0);
        Send(w,0x111,0x10000+19,0);
        Check(Send(combo,0x0147,0,0).ToInt32()==index,"select refresh rate");
    }
    [DllImport("kernel32")] static extern bool GetProcessTimes(IntPtr process,out long creation,out long exit,out long kernel,out long user);
    [DllImport("kernel32")] static extern bool GetThreadTimes(IntPtr thread,out long creation,out long exit,out long kernel,out long user);
    [DllImport("kernel32")] static extern bool QueryProcessCycleTime(IntPtr p,out ulong cycles);
    [DllImport("kernel32")] static extern bool QueryThreadCycleTime(IntPtr t,out ulong cycles);
    [DllImport("kernel32")] static extern IntPtr OpenThread(uint rights,bool inherit,uint id);
    [DllImport("kernel32")] static extern bool CloseHandle(IntPtr h);
    [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
    [DllImport("user32",CharSet=CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,string title);
    [DllImport("user32")] static extern int GetMenuItemCount(IntPtr menu);
    [DllImport("user32")] static extern uint GetMenuState(IntPtr menu,uint id,uint flags);
    [DllImport("user32",EntryPoint="PostMessageW")] static extern bool PostContext(IntPtr w,int msg,IntPtr source,int coords);
    [StructLayout(LayoutKind.Sequential)]
    struct GuiThreadInfo {
        public uint Size,Flags;
        public IntPtr Active,Focus,Capture,MenuOwner,MoveSize,Caret;
        public Rectangle CaretBounds;
    }
    [DllImport("user32")] static extern bool GetGUIThreadInfo(uint thread,ref GuiThreadInfo info);
    [DllImport("user32")] static extern short GetAsyncKeyState(int key);
    static bool ReadyForPlainKey(IntPtr w){
        uint owner;
        uint thread=GetWindowThreadProcessId(w,out owner);
        var info=new GuiThreadInfo{Size=(uint)Marshal.SizeOf(typeof(GuiThreadInfo))};
        return thread!=0&&GetGUIThreadInfo(thread,ref info)&&info.Capture==IntPtr.Zero&&
            (info.Flags&0x1c)==0&&GetAsyncKeyState(0x10)>=0&&GetAsyncKeyState(0x11)>=0&&GetAsyncKeyState(0x12)>=0;
    }
    // A popup can be invisible before the owning thread has left its modal
    // loop. Don't deliver the next synthetic click to a closing menu.
    static bool MenuClosed(IntPtr w){
        uint owner;
        uint thread=GetWindowThreadProcessId(w,out owner);
        var info=new GuiThreadInfo{Size=(uint)Marshal.SizeOf(typeof(GuiThreadInfo))};
        return thread!=0&&GetGUIThreadInfo(thread,ref info)&&(info.Flags&0x1c)==0&&ProcessMenu(w)==IntPtr.Zero;
    }
    static IntPtr ProcessMenu(IntPtr w){
        var popup=MenuWindow(w);
        return popup==IntPtr.Zero ? IntPtr.Zero : Send(popup,0x1e1,0,0);
    }
    // Popup creation, menu tracking, and the final close can be separate
    // Win32 events. Wait for the target thread and the specific popup.
    static bool Tracking(IntPtr w,IntPtr menu){
        uint owner;
        uint thread=GetWindowThreadProcessId(w,out owner);
        var info=new GuiThreadInfo{Size=(uint)Marshal.SizeOf(typeof(GuiThreadInfo))};
        return thread!=0 && GetGUIThreadInfo(thread,ref info) && (info.Flags&0x14)!=0
            && MenuWindow(w,menu)!=IntPtr.Zero;
    }
    static void AwaitPopup(IntPtr w,IntPtr menu,string step){
        Wait(()=>Tracking(w,menu),step);
        // Synchronize with the menu loop before posting the accelerator.
        Send(w,0,0,0);
        Wait(()=>Tracking(w,menu),step+" became inactive");
    }
    static IntPtr MenuWindow(IntPtr w,IntPtr expected=default(IntPtr)){
        uint owner,pid;
        GetWindowThreadProcessId(w,out owner);
        IntPtr popup=IntPtr.Zero;
        while((popup=FindWindowEx(IntPtr.Zero,popup,"#32768",null))!=IntPtr.Zero){
            GetWindowThreadProcessId(popup,out pid);
            if(pid==owner && IsWindowVisible(popup)
                && (expected==IntPtr.Zero||Send(popup,0x1e1,0,0)==expected))return popup;
        }
        return IntPtr.Zero;
    }
    static int Selected(IntPtr list){return Send(list,0x100c,-1,2).ToInt32();}
    static void Inspect(IntPtr w){
        var list=GetDlgItem(w,11);
        Wait(()=>Selected(list)>=0&&IsWindowVisible(GetDlgItem(w,13))&&MenuClosed(w),"select process and finish menu");
        // This is setup for layout and process tests. A user holding Ctrl
        // changes Enter to Watch. Drive the Details command directly here.
        // The accessibility and first-use checks still exercise Enter.
        Check(Post(w,0x111,14,0),"post Details command");
        try { Wait(()=>IsWindowVisible(GetDlgItem(w,14)),"open details for selected process"); }
        catch {
            Console.WriteLine("Details timeout | rows {0}, selected {1}, actions {2}, menu closed {3}, enabled {4}",
                Count(list),Selected(list),IsWindowVisible(GetDlgItem(w,13)),MenuClosed(w),IsWindowEnabled(w));
            throw;
        }
    }
    [DllImport("user32")] static extern IntPtr GetSubMenu(IntPtr menu,int pos);
    [DllImport("user32")] static extern uint GetMenuItemID(IntPtr menu,int pos);
    static IntPtr ContainingMenu(IntPtr menu,uint command){
        for(int i=0;i<GetMenuItemCount(menu);i++){
            if(GetMenuItemID(menu,i)==command)return menu;
            var child=GetSubMenu(menu,i);
            if(child!=IntPtr.Zero&&GetMenuState(child,command,0)!=uint.MaxValue)return child;
        }
        return IntPtr.Zero;
    }
    static uint State(IntPtr menu,uint command){
        var owner=ContainingMenu(menu,command);
        return owner==IntPtr.Zero?uint.MaxValue:GetMenuState(owner,command,0);
    }
    static void ChooseItem(IntPtr w,IntPtr menu,uint command,char key){
        var owner=ContainingMenu(menu,command);
        Check(owner!=IntPtr.Zero&&(GetMenuState(owner,command,0)&3)==0,"missing or disabled command "+command);
        if(owner!=menu){
            char group=GetMenuState(owner,34,0)!=uint.MaxValue?'i':GetMenuState(owner,91,0)!=uint.MaxValue?'f':GetMenuState(owner,84,0)!=uint.MaxValue?'m':'g';
            AwaitPopup(w,menu,"root menu for command "+command);
            Check(Post(w,0x102,group,1),"submenu accelerator");
            AwaitPopup(w,owner,"open submenu "+group+" for command "+command);
        }
        else AwaitPopup(w,owner,"menu for command "+command);
        Check(Post(w,0x102,key,1),"menu accelerator");
    }
    static uint Options(IntPtr w,uint item,char key=' '){
        Wait(()=>MenuClosed(w),"previous menu still active");
        Check(Post(GetDlgItem(w,12),0xf5,0,0),"post More");
        IntPtr menu=IntPtr.Zero;
        Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"More menu missing for command "+item+" ("+key+")");
        uint state=State(menu,item);
        if(key==' '){AwaitPopup(w,menu,"More command "+item);Post(w,0x1f,0,0);}
        else ChooseItem(w,menu,item,key);
        Wait(()=>MenuClosed(w),"More menu dismissal "+item+" ("+key+")");
        Check(state!=uint.MaxValue,"missing option "+item);
        Send(w,0,0,0);
        return state;
    }
    static void SwitchTheme(IntPtr w){
        bool dark=(Send(GetDlgItem(w,11),0x1000,0,0).ToInt32()&255)<128;
        uint item=dark?30u:31u;
        Options(w,item,dark?'l':'d');
        Wait(()=>((Send(GetDlgItem(w,11),0x1000,0,0).ToInt32()&255)<128)!=dark,"change theme");
        Check((Options(w,item)&8)!=0,"theme radio state");
    }
    static void CheckMenu(IntPtr w,IntPtr list,bool group,bool mouse,bool choose,bool changeSelection=false,bool footer=false,bool actionable=false){
        if(footer){
            Wait(()=>IsWindowVisible(GetDlgItem(w,13)),"Actions not visible");
            Check(Post(GetDlgItem(w,13),0xf5,0,0),"post Actions");
        }else if(mouse){
            int dpi=(int)GetDpiForWindow(list);
            int pt=((40*dpi/96)<<16)|(82*dpi/96);
            Post(list,0x204,2,pt);Post(list,0x205,0,pt);
        }else{
            Check(PostContext(list,0x7b,list,-1),"post keyboard context menu");
        }
        IntPtr menu=IntPtr.Zero;
        Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"context menu missing");
        try{
            if(group){
                Check(GetMenuItemCount(menu)==1 && (GetMenuState(menu,26,0)&3)==0,"group menu actions");
            }else{
                uint treeState=GetMenuState(menu,126,0);
                Check(GetMenuItemCount(menu)==(treeState==uint.MaxValue?12:13),"process menu actions");
                if(treeState!=uint.MaxValue&&!actionable)Check((treeState&3)!=0,"tree enabled on a protected row");
                foreach(uint id in new uint[]{17,24,25,34,37,71,82,87,91,113,114,128})Check((State(menu,id)&3)==0,"file or copy action missing");
                foreach(uint id in new uint[]{15,16,84,88}){
                    var state=State(menu,id);
                    Check(state!=uint.MaxValue && ((state&3)==0)==actionable,"incorrect process action availability");
                }
            }
            if(changeSelection){
                SetText(GetDlgItem(w,10),12,0,"pulse_no_match_45678");
                Check(Count(list)==0,"filter while menu is open");
            }
        }finally{
            if(choose){Post(w,0x102,'d',1);}
            else Post(w,0x1f,0,0);
        }
        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"menu dismissal");
        if(changeSelection){
            Thread.Sleep(100);
            Check(!IsWindowVisible(GetDlgItem(w,18)),"menu command followed a changed selection");
        }
    }

    sealed class Meter : IDisposable {
        readonly Process p=new Process();
        IntPtr w,list,ui;
        public IntPtr Window { get { return w; } }
        public int Id { get { return p.Id; } }
        public bool OwnsWindow(){
            uint owner;
            return !p.HasExited && GetWindowThreadProcessId(w,out owner)!=0 && owner==p.Id;
        }
        long kernelStart,userStart,uiKernelStart,uiUserStart;
        bool splitCpu;
        ulong total,draw;
        long start;
        bool direct;
        public void Open(string exe,bool monitor=false,bool processors=false,string file=null,bool throughput=false,bool memory=false,string watch=null,bool lockedStart=false){
            monitor|=watch!=null;
            direct=monitor;
            p.StartInfo=new ProcessStartInfo(exe,watch!=null?"--watch "+watch:file!=null?"--file \""+file+"\"":memory?"--memory":throughput?"--throughput":processors?"--processors":monitor?"--monitor":""){UseShellExecute=false,WindowStyle=ProcessWindowStyle.Hidden};
            p.Start();
            Wait(()=>{p.Refresh();w=p.MainWindowHandle;return w!=IntPtr.Zero;},"window missing");
            list=GetDlgItem(w,11);
            if(monitor||file!=null)Wait(()=>IsWindowVisible(GetDlgItem(w,33))&&!IsWindowVisible(list),"direct monitor launch");
            else if(!lockedStart)Wait(()=>Count(list)>0,"no data");
            uint pid;
            var tid=GetWindowThreadProcessId(w,out pid);
            Check(pid==p.Id,"wrong window");
            ui=OpenThread(0x0800,false,tid); // THREAD_QUERY_LIMITED_INFORMATION
            Check(ui!=IntPtr.Zero,"UI thread unavailable");
            if(!monitor&&file==null&&!lockedStart)SetRate(w,1);
        }
        public double CpuMilliseconds(){
            long created,exited,kernel,user;
            Check(GetProcessTimes(p.Handle,out created,out exited,out kernel,out user),"session CPU time");
            return (kernel+user)/10000.0;
        }
        public void StopTestInstance(){
            Check(!p.HasExited,"test app already exited");
            p.Kill();
            Check(p.WaitForExit(3000),"test instance termination");
            w=IntPtr.Zero;
        }
        public ulong UiCycles(){
            ulong cycles;
            Check(QueryThreadCycleTime(ui,out cycles),"UI cycles");
            return cycles;
        }
        public void Begin(bool splitCpu=false){
            p.Refresh();
            start=Stopwatch.GetTimestamp();
            // Read both modes at one instant so they always add up to total CPU.
            long created,exited;
            Check(GetProcessTimes(p.Handle,out created,out exited,out kernelStart,out userStart),"initial CPU times");
            // Keep the UI interval inside the process interval. The residual
            // includes every other thread, including ones that have exited.
            this.splitCpu=splitCpu;
            if(splitCpu)Check(GetThreadTimes(ui,out created,out exited,out uiKernelStart,out uiUserStart),"initial UI times");
            Check(QueryProcessCycleTime(p.Handle,out total),"process cycles");
            Check(QueryThreadCycleTime(ui,out draw),"UI cycles");
        }
        public void Resources(string label){
            p.Refresh();
            Console.WriteLine("{0} | private {1:F2} MiB | working set {2:F2} MiB | handles {3} | GDI {4} | USER {5}",
                label,p.PrivateMemorySize64/1048576.0,p.WorkingSet64/1048576.0,p.HandleCount,
                GetGuiResources(p.Handle,0),GetGuiResources(p.Handle,1));
        }
        public bool End(string label,bool inTray=false,bool minimized=false,bool deferCheck=false){
            p.Refresh();
            double elapsed=(Stopwatch.GetTimestamp()-start)/(double)Stopwatch.Frequency;
            long created,exited,kernel,user,uiKernel=0,uiUser=0;
            if(splitCpu)Check(GetThreadTimes(ui,out created,out exited,out uiKernel,out uiUser),"final UI times");
            Check(GetProcessTimes(p.Handle,out created,out exited,out kernel,out user),"final CPU times");
            double kernelMs=(kernel-kernelStart)/10000.0,userMs=(user-userStart)/10000.0;
            double used=kernelMs+userMs;
            ulong all,window;
            Check(QueryProcessCycleTime(p.Handle,out all),"process cycles");
            Check(QueryThreadCycleTime(ui,out window),"UI cycles");
            int rows=Count(list);
            bool iconic=IsIconic(w);
            bool valid=!p.HasExited&&(minimized?iconic:inTray?iconic&&!IsWindowVisible(w):!iconic&&(direct?rows==0&&!IsWindowVisible(list):rows>0));
            Console.WriteLine("{0} | {1} rows | {2:F1} s | CPU {3:F2} ms/s | UI {4:F2} Mcycles/s | workers {5:F2} Mcycles/s | private {6:F2} MiB | kernel {7:F2} ms/s | user {8:F2} ms/s",
                label,rows,elapsed,used/elapsed,(window-draw)/1e6/elapsed,
                ((double)(all-total)-(window-draw))/1e6/elapsed,p.PrivateMemorySize64/1048576.0,
                kernelMs/elapsed,userMs/elapsed);
            if(splitCpu){
                long k=uiKernel-uiKernelStart,u=uiUser-uiUserStart;
                long restK=kernel-kernelStart-k,restU=user-userStart-u;
                if(k<0||u<0||restK<0||restU<0)
                    Console.WriteLine("{0} | CPU split unavailable, inconsistent thread and process counters",label);
                else {
                    double scale=10000.0*elapsed;
                    Console.WriteLine("{0} | CPU ms/s | UI kernel {1:F3} user {2:F3} | other threads kernel {3:F3} user {4:F3}",
                        label,k/scale,u/scale,restK/scale,restU/scale);
                }
            }
            if(!valid){
                string failure=label+" changed state. Exited="+p.HasExited+", minimized="+iconic+", visible="+IsWindowVisible(w)+", rows="+rows;
                if(!deferCheck)throw new Exception(failure);
                Console.WriteLine(failure);
            }
            return valid;
        }
        public void Dispose(){
            if(ui!=IntPtr.Zero)CloseHandle(ui);
            if(w!=IntPtr.Zero)Post(w,0x10,0,0);
            if(!p.HasExited&&!p.WaitForExit(3000)){p.Kill();p.WaitForExit();}
            p.Dispose();
        }
    }
    [DllImport("user32")] static extern bool IsZoomed(IntPtr w);
    [DllImport("user32")] static extern bool IsIconic(IntPtr w);
    // All Auto labels have identical text except for one digit. A change
    // elsewhere (e.g. background mode) is not evidence of a slower interval.
    static int[] StatusPixels(IntPtr w){
        int dpi=(int)GetDpiForWindow(w);
        Rectangle r;Check(GetClientRect(w,out r),"window bounds");
        int width=270*dpi/96, height=24*dpi/96;
        using(var b=new Bitmap(width,height)){
            using(var g=Graphics.FromImage(b)){
                var src=GetDC(w);var dst=g.GetHdc();
                try{Check(BitBlt(dst,0,0,width,height,src,20*dpi/96,r.Height-30*dpi/96,0x00cc0020),"status capture");}
                finally{g.ReleaseHdc(dst);ReleaseDC(w,src);}
            }
            var hashes=new int[width];
            for(int x=0;x<width;x++)for(int y=0;y<height;y++)
                hashes[x]=unchecked(hashes[x]*31+b.GetPixel(x,y).ToArgb());
            return hashes;
        }
    }
    // Only the interval digit changes between 1 s and a slower cadence.
    enum Footer { Unknown, Fast, Slower }
    static Footer AutoFooter(IntPtr w,int[] fast){
        int[] current=StatusPixels(w);
        int first=current.Length,last=-1;
        if(fast.Length!=current.Length)return Footer.Unknown;
        for(int x=0;x<current.Length;x++)if(current[x]!=fast[x]){
            first=Math.Min(first,x);
            last=x;
        }
        if(last<0)return Footer.Fast;
        int dpi=(int)GetDpiForWindow(w);
        if(first>=90*dpi/96&&last<175*dpi/96&&last-first<=12*dpi/96)return Footer.Slower;
        return Footer.Unknown;
    }
    // Each state has its own process. Test only the launched windows. A
    // session notification exercises Pulse's lock path without locking Windows.
    [DllImport("kernel32")] static extern bool GetSystemTimes(out ulong idle,out ulong kernel,out ulong user);
    public static void Endurance(string exe,int seconds,string baseline){
        CheckTestDesktop("endurance startup");
        using(var reference=String.IsNullOrEmpty(baseline)?null:new Meter())
        using(var paused=new Meter())
        using(var locked=new Meter())
        using(var live=new Meter())
        using(var auto=new Meter()){
            paused.Open(exe);
            Post(paused.Window,0x112,0xf020,0);
            Wait(()=>IsIconic(paused.Window),"minimize fixture");
            locked.Open(exe);
            Send(locked.Window,0x2b1,7,0);
            Thread.Sleep(1000);
            live.Open(exe);
            Thread.Sleep(400);
            auto.Open(exe);
            if(reference!=null){
                Thread.Sleep(350);
                reference.Open(baseline);
                Console.WriteLine("Reference Auto build: "+baseline);
            }
            var meters=reference==null?new[]{auto,live,paused,locked}:new[]{auto,live,paused,locked,reference};
            string[] labels={"Auto","Every 1 s","Minimized","Simulated lock","Reference Auto"};
            foreach(var m in meters){
                Check(SetWindowPos(m.Window,new IntPtr(1),0,0,0,0,0x13),"lower fixture without activation");
            }
            if(reference!=null){
                Send(reference.Window,6,1,0);
                SetRate(reference.Window,0);
            }
            Send(auto.Window,6,1,0);
            SetRate(auto.Window,0);
            Thread.Sleep(6000);
            for(int i=0;i<meters.Length;i++)meters[i].Resources(labels[i]+" start");
            ulong idle,kernel,user;
            bool available=GetSystemTimes(out idle,out kernel,out user)&&GetActiveProcessorCount(0xffff)<=64;
            foreach(var m in meters)m.Begin();
            var timer=Stopwatch.StartNew();
            for(int until=Math.Min(60,seconds);;until=Math.Min(until+60,seconds)){
                int delay=until*1000-(int)timer.ElapsedMilliseconds;
                if(delay>0)Thread.Sleep(delay);
                CheckTestDesktop("endurance at "+until+" s");
                Console.WriteLine("Cumulative measurements at {0} s",until);
                ulong idleNow,kernelNow,userNow;
                if(available && GetSystemTimes(out idleNow,out kernelNow,out userNow)){
                    double total=(kernelNow-kernel)+(userNow-user);
                    if(total>0 && idleNow>=idle && idleNow-idle<=total)
                        Console.WriteLine("Desktop CPU {0:F1}% over this interval",100*(1-(idleNow-idle)/total));
                    idle=idleNow;kernel=kernelNow;user=userNow;
                }
                bool valid=true;
                for(int i=0;i<meters.Length;i++){
                    valid&=meters[i].End(labels[i],false,meters[i]==paused,true);
                    if(until==seconds)meters[i].Resources(labels[i]+" end");
                }
                Check(valid,"Interrupted endurance measurement at "+until+" s");
                if(until==seconds)break;
            }
            // The Auto instance was launched after both holds began. Its PID
            // must appear only after each held window receives a fresh sample.
            foreach(var m in new[]{paused,locked}){
                var w=m.Window;
                var list=GetDlgItem(w,11);
                SetText(GetDlgItem(w,10),12,0,"pid:"+auto.Id);
                Check(Count(list)==0,"held snapshot included a later process");
                if(m==paused)Post(w,0x112,0xf120,0);
                else Send(w,0x2b1,8,0);
                Wait(()=>Count(list)==1,"resume must refresh the held process list");
            }
            Console.WriteLine("PASS held lists excluded the later Auto fixture and found it after restore or simulated unlock.");
        }
    }
    [DllImport("wtsapi32.dll",SetLastError=true)]
    static extern bool WTSQuerySessionInformationW(IntPtr server,int session,int info,out IntPtr buffer,out int length);
    [DllImport("wtsapi32.dll")] static extern void WTSFreeMemory(IntPtr buffer);
    static bool? DesktopLocked(){
        // WTS_CURRENT_SESSION, WTSSessionInfoEx. WTSINFOEXW's level-one
        // union starts on an eight-byte boundary. Its first three DWORDs
        // are SessionId, SessionState and SessionFlags (0 = locked on Win11).
        IntPtr data;int bytes;
        if(!WTSQuerySessionInformationW(IntPtr.Zero,-1,25,out data,out bytes))return null;
        try{
            if(bytes<20||data==IntPtr.Zero||Marshal.ReadInt32(data)!=1)return null;
            if(Marshal.ReadInt32(data,12)!=0)return null; // Only WTSActive can demonstrate desktop activity.
            int flags=Marshal.ReadInt32(data,16);
            if(flags!=0&&flags!=1)return null;
            return flags==0;
        }finally{WTSFreeMemory(data);}
    }
    public static void CheckTestDesktop(string step){
        var locked=DesktopLocked();
        if(locked!=false)throw new Exception("Measurement interrupted during "+step+
            (locked==true?": desktop locked. Pulse pauses sampling on lock.":": unknown Windows lock state.")+
            " Repeat on an unlocked test desktop.");
    }

    [DllImport("api-ms-win-core-realtime-l1-1-1.dll")] static extern void QueryInterruptTime(out ulong ticks);
    [DllImport("kernel32")] static extern bool QueryUnbiasedInterruptTime(out ulong ticks);
    // Bracket the active clock with two interrupt-time reads. A busy test
    // host, a debugger pause or a clock adjustment cannot by itself confirm
    // sleep. Compare the lower bound now with the upper bound at startup.
    static ulong SleepClock(bool upper){
        ulong before,active,after;
        QueryInterruptTime(out before);
        Check(QueryUnbiasedInterruptTime(out active),"active clock unavailable");
        QueryInterruptTime(out after);
        ulong wall=upper?after:before;
        return wall>active?wall-active:0;
    }

    public static bool ObserveSleep(string exe,string fixture,int timeout,bool simulate){
        CheckTestDesktop("sleep observation startup");
        using(var app=new Meter()){
            app.Open(exe);
            var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
            string query="pid:"+app.Id;
            SetText(edit,12,0,query);
            Wait(()=>Count(list)==1,"missing pre-sleep row");
            Check(Post(edit,0x100,0x28,1),"select pre-sleep row");
            Wait(()=>Selected(list)==0,"missing selection before sleep");
            var baseline=SleepClock(true);
            var clock=Stopwatch.StartNew();
            if(simulate){
                Send(w,0x218,4,0);
                Thread.Sleep(1250);
                Send(w,0x218,18,0);
            }else{
                Console.WriteLine("Waiting for at least 5 seconds of Windows sleep or hibernation and an unlocked desktop. No power action will be requested.");
                for(;;){
                    Thread.Sleep(500);
                    if(clock.Elapsed.TotalSeconds>=timeout)return false;
                    Check(app.OwnsWindow(),"fixture exited while waiting for sleep");
                    ulong now=SleepClock(false);
                    if(now>=baseline && now-baseline>=50000000 && DesktopLocked()==false){
                        Console.WriteLine("Windows sleep clock advanced by at least {0:F2} s",(now-baseline)/1e7);
                        break;
                    }
                }
            }
            CheckTestDesktop("resume");
            Check(app.OwnsWindow() && SearchText(edit)==query && Count(list)==1 && Selected(list)==0,
                "resume changed the selected fixture");
            using(var child=Process.Start(new ProcessStartInfo(fixture,"alert"){
                UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
            })){
                try{
                    Check(FixtureReply(child,"post-resume fixture")=="ready","post-resume child startup");
                    SetText(edit,12,0,"pid:"+child.Id);
                    var timer=Stopwatch.StartNew();
                    Wait(()=>Count(list)==1,"no new process discovered after resume");
                    Console.WriteLine("New child visible after {0} ms",timer.ElapsedMilliseconds);
                    Check(Post(edit,0x100,0x28,1),"select post-resume child");
                    Wait(()=>Selected(list)==0 && IsWindowVisible(GetDlgItem(w,13)) &&
                        IsWindowEnabled(GetDlgItem(w,13)),"new process not actionable");
                }finally{
                    child.StandardInput.Close();
                    if(!child.WaitForExit(3000))child.Kill();
                }
                Wait(()=>Count(list)==0 && Selected(list)<0 && !IsWindowVisible(GetDlgItem(w,13)),
                    "stale selection or action after child exit");
            }
            CheckTestDesktop("sleep observation completion");
            Console.WriteLine(simulate?"PASS simulated suspend and resume only. Selection, discovery and exit verified.":
                "PASS observed sleep and resume. Selection, discovery and exit verified.");
            return true;
        }
    }

    // Observe an ordinary session lock. Never lock, unlock or inhibit sleep.
    // A timeout or short observation cannot count as a ten-minute pass.
    public static void ObserveLock(string exe,string fixture,int timeout,bool simulate){
        Check(DesktopLocked()==false,"start on an unlocked Windows desktop with WTS available");
        var clock=Stopwatch.StartNew();
        using(var warm=new Meter()){
            warm.Open(exe);
            Check(SetWindowPos(warm.Window,new IntPtr(1),0,0,0,0,0x13),"lower observer");
            if(simulate)Send(warm.Window,0x2b1,7,0);
            else{
                Console.WriteLine("Waiting for a normal session lock. No system settings will change.");
                while(DesktopLocked()==false&&clock.Elapsed.TotalSeconds<timeout)Thread.Sleep(1000);
                if(DesktopLocked()!=true){Console.WriteLine("INCOMPLETE no lock observed");return;}
            }
            Console.WriteLine(simulate?"Simulated lock on one fixture":"Windows reported a session lock");
            using(var cold=simulate?null:new Meter()){
                if(cold!=null)cold.Open(exe,lockedStart:true);
                var meters=simulate?new[]{warm}:new[]{warm,cold};
                Thread.Sleep(2500);
                if(!simulate&&DesktopLocked()!=true){Console.WriteLine("INCOMPLETE lock ended during startup");return;}
                using(var child=Process.Start(new ProcessStartInfo(fixture,"alert"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
                })){
                    try{
                        Check(FixtureReply(child,"lock fixture")=="ready","lock child startup");
                        foreach(var m in meters)SetText(GetDlgItem(m.Window,10),12,0,"pid:"+child.Id);
                        var starts=Array.ConvertAll(meters,m=>m.CpuMilliseconds());
                        var ends=(double[])starts.Clone();
                        var timer=Stopwatch.StartNew();
                        double seconds=0;
                        while(simulate?timer.Elapsed.TotalSeconds<5:DesktopLocked()==true&&clock.Elapsed.TotalSeconds<timeout){
                            Thread.Sleep(1000);
                            if(!simulate&&DesktopLocked()!=true)break;
                            bool held=Array.TrueForAll(meters,m=>Count(GetDlgItem(m.Window,11))==0);
                            var sample=Array.ConvertAll(meters,m=>m.CpuMilliseconds());
                            if(!simulate&&DesktopLocked()!=true)break;
                            Check(held,"held snapshot included later child");
                            ends=sample;
                            seconds=timer.Elapsed.TotalSeconds;
                        }
                        if(simulate)Send(warm.Window,0x2b1,8,0);
                        if(seconds==0){Console.WriteLine("INCOMPLETE lock too short to sample");return;}
                        for(int i=0;i<meters.Length;i++){
                            double cost=(ends[i]-starts[i])/seconds;
                            Console.WriteLine("{0} | {1:F1} s | CPU {2:F3} ms/s",i==0?"Open before lock":"Started during lock",seconds,cost);
                            if(!simulate&&seconds>=600)Check(cost<=0.5,"locked CPU exceeded 0.5 ms/s");
                        }
                        if(!simulate&&DesktopLocked()!=false){Console.WriteLine("INCOMPLETE unlock not observed");return;}
                        foreach(var m in meters)Wait(()=>Count(GetDlgItem(m.Window,11))==1,"missing child after unlock");
                        Console.WriteLine(simulate?"PASS simulated hold and resume only":
                            seconds>=600?"PASS physical session lock, startup during lock and resume":
                            "INCOMPLETE resumed after a short physical lock");
                    }finally{
                        child.StandardInput.Close();
                        if(!child.WaitForExit(3000))child.Kill();
                    }
                }
            }
        }
    }
    // Credit only intervals bounded by two unlocked observations. A long
    // observation gap could hide sleep, even if Windows is now unlocked.
    sealed class ChurnClock {
        readonly Stopwatch wall=Stopwatch.StartNew();
        readonly long limit;
        long last;
        bool held;
        public long Active {get;private set;}
        public long Excluded {get{return last-Active;}}
        public int Breaks {get;private set;}
        public ChurnClock(int maxPauseSeconds){limit=1000L*maxPauseSeconds;}
        public void Sample(long now,bool? locked){
            Check(locked.HasValue||limit>0,"Measurement interrupted: unknown or disconnected Windows session.");
            long delta=now-last;
            bool gap=delta>5000;
            if(!held&&(locked!=false||gap)){
                Check(limit>0,locked==true?"Measurement interrupted: desktop locked. Pulse pauses sampling on lock.":
                    "Measurement interrupted: desktop observation gap over five seconds.");
                Breaks++;
            }
            if(!held&&locked==false&&!gap)Active+=delta;
            held=locked!=false;
            last=now;
            Check(Excluded<=limit,"Measurement interrupted: cumulative pause budget exceeded.");
        }
        public Meter Target;
        public void Poll(){
            do{
                bool? locked=DesktopLocked();
                int before=Breaks;
                bool wasHeld=held;
                Sample(wall.ElapsedMilliseconds,locked);
                if(before!=Breaks)Console.WriteLine("Interruption {0} at {1:F1} active s: {2}",Breaks,Active/1000.0,
                    !locked.HasValue?"unknown or disconnected session":held?"desktop locked":"observation gap");
                if(!held&&(wasHeld||before!=Breaks))Console.WriteLine("Desktop available, {0:F1} s excluded so far",Excluded/1000.0);
                if(held)Thread.Sleep(500);
            }while(held);
            Check(Target==null||Target.OwnsWindow(),"Churn window no longer belongs to the test process");
        }
    }
    public static void CheckChurnClock(){
        var clock=new ChurnClock(20);
        clock.Sample(1000,false);
        clock.Sample(1200,true);
        clock.Sample(10500,true);
        clock.Sample(11000,false);
        clock.Sample(12000,false);
        Check(clock.Active==2000&&clock.Excluded==10000&&clock.Breaks==1,"pause accounting");
        clock.Sample(18000,false);
        Check(clock.Active==2000&&clock.Excluded==16000&&clock.Breaks==2,"unobserved gap");
        clock.Sample(19000,true);
        clock.Sample(22000,false);
        Check(clock.Active==2000&&clock.Excluded==20000&&clock.Breaks==3,"cumulative boundary");
        ExpectInterruption(clock,22001,true,"budget");
        ExpectInterruption(new ChurnClock(0),100,true,"locked");
        ExpectInterruption(new ChurnClock(0),5001,false,"gap");
        ExpectInterruption(new ChurnClock(0),100,null,"unknown");
        clock=new ChurnClock(4);
        clock.Sample(1000,false);
        clock.Sample(1500,true);
        clock.Sample(3000,null);
        clock.Sample(4000,false);
        clock.Sample(4500,false);
        Check(clock.Active==1500&&clock.Excluded==3000&&clock.Breaks==1,"session transition");
        ExpectInterruption(clock,5600,null,"budget");
        Console.WriteLine("PASS churn clock: lock, resume, gap, cumulative timeout, strict mode and unknown session");
    }
    static void ExpectInterruption(ChurnClock clock,long time,bool? state,string reason){
        try{clock.Sample(time,state);}
        catch(Exception e){if(e.Message.Contains(reason))return;throw;}
        throw new Exception("Missing interruption: "+reason);
    }
    // Keep timing outliers in the log. On a busy desktop, distinguish
    // delayed sampling from an incorrect selection or broken pipe.
    static void WaitForChurn(ChurnClock clock,Func<bool> ready,string step){
        long start=clock.Active;
        while(true){
            clock.Poll();
            if(ready())break;
            Check(clock.Active-start<30000,step);
            Thread.Sleep(25);
        }
        if(clock.Active-start>5000)Console.WriteLine("Slow step: {0} ({1} active ms)",step,clock.Active-start);
    }
    // Real wall-clock churn. Only select a child launched by this run.
    // Wait for it to be ready and send a complete line before closing stdin.
    public static void Churn(string exe,string fixture,int seconds,int interval,int maxPauseSeconds){
        var timer=new ChurnClock(maxPauseSeconds);
        timer.Poll();
        long startupWait=timer.Excluded;
        using(var app=new Meter()){
            app.Open(exe);
            timer.Target=app;
            var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
            Check(SetWindowPos(w,new IntPtr(1),0,0,0,0,0x13),"lower churn window");
            Check(Count(list)>0 && Selected(list)<0,"initial table");
            app.Resources("Start");
            timer.Poll();
            long start=timer.Active,checkpoint=start,finish=start+1000L*seconds,pretest=timer.Excluded;
            int runs=0,verified=timer.Breaks,initialBreaks=timer.Breaks;
            app.Begin();
            while(timer.Active<finish || runs<seconds/interval || verified!=timer.Breaks){
                timer.Poll();
                int generation=timer.Breaks;
                long next=Math.Min(finish,start+1000L*(runs+1)*interval);
                Check(!IsIconic(w) && SearchText(edit)=="","churn window changed");
                using(var child=Process.Start(new ProcessStartInfo(fixture,"alert"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
                })){
                    try{
                        var ready=child.StandardOutput.ReadLineAsync();
                        WaitForChurn(timer,()=>ready.IsCompleted,"fixture startup");
                        Check(ready.Result=="ready","fixture did not acknowledge start");
                        SetText(edit,12,0,"pid:"+child.Id);
                        WaitForChurn(timer,()=>Count(list)==1,"new child missing from live snapshot");
                        Check(Selected(list)<0,"new child inherited a selection");
                        Check(Post(edit,0x100,0x28,1),"select child");
                        WaitForChurn(timer,()=>Selected(list)==0 && IsWindowVisible(GetDlgItem(w,13)),"child selection");
                        Check(!child.HasExited,"unexpected child exit");
                        child.StandardInput.WriteLine("exit");
                        child.StandardInput.Close();
                        WaitForChurn(timer,()=>child.HasExited,"fixture exit");
                        Check(child.ExitCode==0,"fixture exit code");
                    }finally{
                        if(!child.HasExited){child.Kill();child.WaitForExit();}
                    }
                    WaitForChurn(timer,()=>Count(list)==0 && Selected(list)<0 && !IsWindowVisible(GetDlgItem(w,13)),"dead selection or stale action");
                }
                SetText(edit,12,0,"");
                Check(Count(list)>0 && Selected(list)<0,"selection revived on clear");
                runs++;
                // A lock during the final child or delay requires another
                // complete cycle with a PID launched after the last resume.
                verified=generation;
                timer.Poll();
                while(timer.Active<next){
                    Thread.Sleep((int)Math.Min(500,next-timer.Active));
                    timer.Poll();
                }
                if(timer.Active>=checkpoint || timer.Active>=finish){
                    app.Resources(String.Format("{0:F1} active s | {1} cycles",(timer.Active-start)/1000.0,runs));
                    checkpoint+=300000;
                }
            }
            CheckTestDesktop("churn completion");
            int breaks=timer.Breaks-initialBreaks;
            app.End(breaks==0?"Live churn":"Live churn (wall time including interruptions)");
            Console.WriteLine("PASS {0}: {1} natural starts and exits, no stale selections, {2:F1} active s, {3} breaks, {4:F1} excluded s, {5:F1} s waiting before launch, {6:F1} s excluded during setup",
                breaks==0?"uninterrupted":"resumed",runs,(timer.Active-start)/1000.0,breaks,(timer.Excluded-pretest)/1000.0,startupWait/1000.0,(pretest-startupWait)/1000.0);
        }
    }
    public static void GpuCost(string exe,string test,int seconds){
        CheckTestDesktop("GPU startup");
        using(var app=new Meter()){
            app.Open(exe);
            Thread.Sleep(3200);
            using(var target=Process.GetProcessById(app.Id)){
                long creation,exit,kernel,user;
                Check(GetProcessTimes(target.Handle,out creation,out exit,out kernel,out user),"GPU target identity");
                var start=new ProcessStartInfo(test,"--exact gpu::tests::live_window_gpu --ignored --nocapture"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardOutput=true,RedirectStandardError=true
                };
                start.EnvironmentVariables["PULSE_GPU_PID"]=app.Id.ToString();
                start.EnvironmentVariables["PULSE_GPU_BORN"]=creation.ToString();
                start.EnvironmentVariables["PULSE_GPU_SECONDS"]=seconds.ToString();
                app.Begin();
                using(var probe=Process.Start(start)){
                    var output=probe.StandardOutput.ReadToEndAsync();
                    var error=probe.StandardError.ReadToEndAsync();
                    if(!probe.WaitForExit((seconds+30)*1000)){
                        probe.Kill();probe.WaitForExit();
                        throw new Exception("GPU measurement timed out");
                    }
                    Console.Write(output.Result);
                    Console.Write(error.Result);
                    Check(probe.ExitCode==0&&output.Result.Contains("test result: ok. 1 passed"),"incomplete GPU measurement");
                }
                CheckTestDesktop("GPU end");
                Check(SearchText(GetDlgItem(app.Window,10))=="" &&
                    Send(GetDlgItem(app.Window,19),0x147,0,0).ToInt32()==1,"GPU target changed view or rate");
                app.End("Every 1 s");
            }
        }
    }
    public static void Adaptive(string exe,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var live=new Meter())
            using(var app=new Meter()){
                // Both samplers see the same desktop load. Offset their
                // deadlines to reduce contention between process queries.
                live.Open(exe);
                Thread.Sleep(400);
                app.Open(exe);
                var w=app.Window;
                // Simulate foreground policy even if Windows denied activation.
                Send(w,6,1,0);
                SetRate(w,0);
                Thread.Sleep(1800);
                var fast=StatusPixels(w);
                var t=Stopwatch.StartNew();
                // Start both clocks together, without conditioning the run on
                // a quiet interval. Include Auto's initial fast period.
                live.Begin();
                app.Begin();
                int slow=0,unknown=0;
                for(int i=0;i<seconds;i++){
                    Thread.Sleep(Math.Max(0,(i+1)*1000-(int)t.ElapsedMilliseconds));
                    var interval=AutoFooter(w,fast);
                    if(interval==Footer.Unknown)unknown++;
                    if(interval==Footer.Slower){
                        if(slow==0)Console.WriteLine("First slow footer after {0:F1} s including warmup",t.Elapsed.TotalSeconds+1.8);
                        slow++;
                    }
                }
                app.End("Auto");
                live.End("Fixed 1s");
                Console.WriteLine("Slower footer (3, 5 or 7 s) observed on {0} of {1} checks, {2} unrecognized.",slow,seconds,unknown);
                // Re-establish foreground policy if Windows switched focus
                // during the measurement, then wait for a verified slow label.
                Send(w,6,1,0);
                t.Restart();
                while(AutoFooter(w,fast)!=Footer.Slower && t.Elapsed.TotalSeconds<30)Thread.Sleep(200);
                if(AutoFooter(w,fast)!=Footer.Slower){
                    Console.WriteLine("Wake check inconclusive. No quiet interval in the last 30 s.");
                    return;
                }
                t.Restart();
                Check(Post(GetDlgItem(w,10),0x100,0x24,0),"post Home"); // Home in the empty search edit
                Wait(()=>AutoFooter(w,fast)==Footer.Fast,"input failed to wake Auto");
                Console.WriteLine("Input to live footer {0:F0} ms",t.Elapsed.TotalMilliseconds);
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    // Hold the view, window dimensions and Details target constant. Only
    // change the filter (one build) or the executable (two builds).
    public static void Filtered(string exe,string baseline,int seconds,bool fixedRate,bool pauseList){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            bool both=pauseList||!String.IsNullOrEmpty(baseline);
            if(String.IsNullOrEmpty(baseline))baseline=exe;
            const string filter="company:Microsoft Corporation";
            for(int round=0;round<2;round++){
                using(var app=new Meter())
                using(var other=new Meter()){
                    if(round==1){other.Open(baseline);Thread.Sleep(400);}
                    app.Open(exe);
                    if(round==0){Thread.Sleep(400);other.Open(baseline);}
                    var meters=new[]{app,other};
                    foreach(var p in meters){
                        var w=p.Window;int dpi=(int)GetDpiForWindow(w);
                        Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"size filter window");
                        if(p==app||both)SetText(GetDlgItem(w,10),12,0,filter);
                    }
                    Thread.Sleep(1800);
                    string target=null;
                    foreach(var p in meters){
                        var w=p.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                        if(p==other&&!both)SetText(edit,12,0,"exe:"+System.IO.Path.GetFileName(target));
                        Wait(()=>Count(list)>0,"matching executable");
                        Post(edit,0x100,0x28,1);
                        Inspect(w);
                        Wait(()=>IsWindowEnabled(GetDlgItem(w,17)),"Details path");
                        string path=SearchText(GetDlgItem(w,18));
                        if(target==null)target=path;
                        // Working set order can change between snapshots. Before timing,
                        // allow the second window to find the first window's exact path.
                        // A missing match still invalidates the run.
                        for(int i=0;i<12&&!String.Equals(target,path,StringComparison.OrdinalIgnoreCase);i++){
                            if(Selected(list)+1>=Count(list))break;
                            Check(Post(list,0x100,0x28,1),"advance Details target");
                            Thread.Sleep(100);
                            path=IsWindowEnabled(GetDlgItem(w,17))?SearchText(GetDlgItem(w,18)):null;
                        }
                        Check(String.Equals(target,path,StringComparison.OrdinalIgnoreCase),"different Details executables");
                        if(p==other&&!both)SetText(edit,12,0,"");
                        Send(w,6,1,0);SetRate(w,pauseList&&p==app?4:fixedRate?1:0);
                    }
                    Thread.Sleep(3200);
                    app.Begin();other.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End(pauseList?"Paused company":"Current company");
                    other.End(pauseList?"Auto company":both?"Baseline company":"Unfiltered");
                    foreach(var p in meters){
                        var w=p.Window;
                        Check(SearchText(GetDlgItem(w,10))==(p==app||both?filter:"")&&
                            IsWindowVisible(GetDlgItem(w,14))&&Selected(GetDlgItem(w,11))>=0&&
                            String.Equals(target,SearchText(GetDlgItem(w,18)),StringComparison.OrdinalIgnoreCase),"Details target or filter changed");
                    }
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void Profile(string exe,string baseline,int seconds,bool adaptive,bool compareIO,bool compareEco,bool compareNewest,bool compareMemory,bool compareManual,bool compareAlerts,bool interact){
        CheckTestDesktop("profile startup");
        // Reverse the foreground/background order in the second round.
        int rounds=String.IsNullOrEmpty(baseline)?1:2;
        for(int i=0;i<rounds;i++){
            using(var app=new Meter())
            using(var other=rounds==2?new Meter():null){
                if(i==1){other.Open(baseline);Thread.Sleep(400);}
                app.Open(exe);
                if(i==0 && other!=null){Thread.Sleep(400);other.Open(baseline);}
                // Compare the full Newest first preset, including its creation-time sort.
                if(compareAlerts){
                    OpenAlerts(app.Window);ChooseAlert(app.Window,'5');
                    OpenAlerts(app.Window);ChooseAlert(app.Window,'b');
                    var alertMenu=OpenAlerts(app.Window);
                    Check((GetMenuState(alertMenu,2012,0)&8)!=0&&(GetMenuState(alertMenu,2023,0)&8)!=0,"profile alert thresholds");
                    Post(app.Window,0x1f,0,0);
                    Wait(()=>ProcessMenu(app.Window)==IntPtr.Zero,"close profile settings");
                }
                if(compareNewest)Send(app.Window,0x111,56,0);
                if(compareMemory)Send(app.Window,0x111,57,0);
                // The I/O comparison keeps both copies sorted by working set.
                if(compareIO)Send(app.Window,0x111,54,0);
                if(adaptive||compareEco||compareManual){
                    // Apply the foreground policy to both copies. Windows
                    // normally assigns foreground activation to only one.
                    foreach(var p in new[]{app,other}){
                        Send(p.Window,6,1,0);
                        SetRate(p.Window,p==other&&compareManual?3:p==other&&compareEco?2:0);
                    }
                }
                Thread.Sleep(3200);
                app.Begin(splitCpu:true);
                if(other!=null)other.Begin(splitCpu:true);
                if(interact){
                    var clock=Stopwatch.StartNew();
                    int keys=0;
                    for(int t=0;t<seconds;t+=7){
                        // Post only to the fixture edits. Home keeps the query empty.
                        foreach(var p in new[]{app,other})
                            Check(Post(GetDlgItem(p.Window,10),0x100,0x24,1),"post Auto input");
                        keys++;
                        Thread.Sleep(Math.Max(0,Math.Min(t+7,seconds)*1000-(int)clock.ElapsedMilliseconds));
                    }
                    Console.WriteLine("{0} Home keys per window, spaced seven seconds apart",keys);
                }else{
                    for(int remaining=seconds;remaining>0;remaining-=5){
                        Thread.Sleep(Math.Min(remaining,5)*1000);
                        CheckTestDesktop("profile");
                    }
                }
                CheckTestDesktop("profile end");
                foreach(var meter in new[]{app,other}){
                    if(meter==null)continue;
                    var w=meter.Window;
                    Check(SearchText(GetDlgItem(w,10)).Length==0 && IsWindowVisible(GetDlgItem(w,11))
                        && Send(GetDlgItem(w,20),0xf0,0,0).ToInt32()==1,"profile needs the unfiltered List view");
                }
                app.End(compareAlerts?"Alerts on":compareMemory?"Compare memory":compareNewest?"Newest first":(compareEco||compareManual)?"Auto":compareIO?"I/O layout":adaptive?"Current Auto":"Current ");
                if(other!=null)other.End(compareAlerts?"Alerts off":compareManual?"Manual":compareEco?"Every 5 s":(compareIO||compareNewest||compareMemory)?"Default layout":adaptive?"Baseline Auto":"Baseline");
            }
        }
    }
    [DllImport("user32")] static extern bool SetWindowPos(IntPtr w,IntPtr after,int x,int y,int width,int height,uint flags);
    [DllImport("user32")] static extern bool GetClientRect(IntPtr w,out Rectangle r);
    [DllImport("user32")] static extern bool RedrawWindow(IntPtr w,IntPtr rect,IntPtr region,uint flags);
    [DllImport("gdi32")] static extern IntPtr CreateRectRgn(int left,int top,int right,int bottom);
    [DllImport("gdi32")] static extern int CombineRgn(IntPtr dest,IntPtr a,IntPtr b,int mode);
    [DllImport("gdi32")] static extern bool DeleteObject(IntPtr handle);

    // Include the edit, filtering, selection sync and pending repaints. Do not
    // invalidate the controls here, since avoiding redundant paints is measured.
    public static double[] SearchCost(string exe,int rounds){
        using(var app=new Meter()){
            app.Open(exe);
            var w=app.Window;
            var edit=GetDlgItem(w,10);
            var list=GetDlgItem(w,11);
            SetRate(w,2);
            Thread.Sleep(500);
            string[] queries={"pulse.exe","12345"};
            var result=new double[queries.Length];
            for(int q=0;q<queries.Length;q++){
                var query=queries[q];
                var samples=new double[rounds];
                for(int i=-2;i<rounds;i++){
                    ulong t=app.UiCycles();
                    for(int end=1;end<=query.Length+1;end++){
                        string next=end>query.Length?"":query.Substring(0,end);
                        Check(SetText(edit,12,0,next)!=IntPtr.Zero,"set search text");
                        Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"flush pending search paints");
                        Send(w,0,0,0);
                        Wait(()=>!GetUpdateRect(list,IntPtr.Zero,false)&&!GetUpdateRect(edit,IntPtr.Zero,false),"search paint pending");
                        if(q==0 && end==query.Length)Check(Count(list)>0,"Pulse missing from name search");
                    }
                    if(i>=0)samples[i]=(app.UiCycles()-t)/1000000.0;
                    Check(Count(list)>1,"clear search");
                }
                Array.Sort(samples);
                result[q]=samples[rounds/2];
            }
            return result;
        }
    }
    // Replay the same invalidations on each build, independently of which
    // real processes happen to be moving or changing at the time.
    public static double[] OverviewCost(string exe,int frames){
        var previous=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;
                Thread.Sleep(1250);
                SetRate(w,3);
                var dpi=(int)GetDpiForWindow(w);
                Rectangle bounds;
                Check(GetClientRect(w,out bounds),"overview size");
                var region=CreateRectRgn(bounds.Width-400*dpi/96,0,bounds.Width,(62*dpi+48)/96);
                Check(region!=IntPtr.Zero,"overview region");
                try{
                    var samples=new double[frames];
                    using(var process=Process.GetProcessById(app.Id)){
                        uint before=0;
                        for(int i=-5;i<frames;i++){
                            ulong t=app.UiCycles();
                            Check(RedrawWindow(w,IntPtr.Zero,region,0x101),"redraw overview");
                            Send(w,0,0,0);
                            if(i>=0)samples[i]=(app.UiCycles()-t)/1000000.0;
                            if(i==-1)before=GetGuiResources(process.Handle,0);
                        }
                        uint after=GetGuiResources(process.Handle,0);
                        Check(before!=0 && after<=before+4,"growing GDI count during identical repaints");
                        Array.Sort(samples);
                        return new[]{samples[frames/2],samples[(int)Math.Ceiling(frames*0.95)-1],before,after};
                    }
                }finally{DeleteObject(region);}
            }
        }finally{SetThreadDpiAwarenessContext(previous);}
    }
    public static double[][] PaintCost(string exe,int frames,string baseline){
        var previous=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            CheckTestDesktop("table repaint start");
            using(var app=new Meter())
            using(var other=String.IsNullOrEmpty(baseline)?null:new Meter()){
                app.Open(exe);
                if(other!=null)other.Open(baseline);
                var apps=other==null?new[]{app}:new[]{app,other};
                var lists=Array.ConvertAll(apps,a=>GetDlgItem(a.Window,11));
                // Keep both snapshots stationary. A five-second refresh can
                // otherwise fall inside one build's measurements under load.
                Thread.Sleep(1200); // Allow both samplers to supply CPU deltas.
                foreach(var a in apps)SetRate(a.Window,3);
                var list=lists[0];
                var header=Send(list,0x101f,0,0);
                Rectangle table,head;
                Check(GetClientRect(list,out table),"table bounds");
                Check(GetClientRect(header,out head),"header bounds");
                int[] x=new int[7];
                for(int i=0;i<6;i++)x[i+1]=x[i]+Send(list,0x101d,i,0).ToInt32();
                int rows=Math.Min(16,Send(list,0x1028,0,0).ToInt32()); // LVM_GETCOUNTPERPAGE
                Check(rows>=6&&Count(list)>=rows,"need six populated rows");
                int step=(table.Height-head.Height)/rows;
                if(other!=null){
                    Rectangle b,h;
                    Check(GetClientRect(lists[1],out b)&&b==table,"different table bounds");
                    Check(GetClientRect(Send(lists[1],0x101f,0,0),out h)&&h==head,"different headers");
                    Check(GetDpiForWindow(list)==GetDpiForWindow(lists[1])&&Count(lists[1])>=rows,"different scale or too few rows");
                    Check(Send(list,0x1028,0,0)==Send(lists[1],0x1028,0,0),"different row heights");
                    for(int i=0;i<6;i++)Check(Send(lists[1],0x101d,i,0).ToInt32()==x[i+1]-x[i],"different column widths");
                }
                var result=Array.ConvertAll(apps,a=>new double[3]);
                for(int pattern=0;pattern<3;pattern++){
                    CheckTestDesktop("table repaint");
                    var region=CreateRectRgn(0,0,0,0);
                    Check(region!=IntPtr.Zero,"allocate repaint region");
                    try{
                        for(int i=0;i<rows;i++){
                            int left=pattern==2?0:pattern==1?2:2+i%4;
                            int right=pattern==0?left+1:6;
                            var cell=CreateRectRgn(x[left],head.Height+i*step,x[right],head.Height+(i+1)*step);
                            Check(cell!=IntPtr.Zero,"allocate repaint cell");
                            try{Check(CombineRgn(region,region,cell,2)!=0,"repaint region");}
                            finally{DeleteObject(cell);}
                        }
                        var samples=Array.ConvertAll(apps,a=>new double[frames]);
                        for(int i=-3;i<frames;i++){
                            for(int j=0;j<apps.Length;j++){
                                int k=(i&1)==0?j:apps.Length-1-j;
                                ulong t=apps[k].UiCycles();
                                Check(RedrawWindow(lists[k],IntPtr.Zero,region,0x101),"redraw table");
                                Send(lists[k],0,0,0); // Wait for the UI thread to finish.
                                if(i>=0)samples[k][i]=(apps[k].UiCycles()-t)/1000000.0;
                            }
                        }
                        for(int k=0;k<apps.Length;k++){
                            Check(samples[k].Length>0&&Array.TrueForAll(samples[k],v=>v>0),"missing repaint cycles");
                            Array.Sort(samples[k]);
                            result[k][pattern]=(samples[k][(frames-1)/2]+samples[k][frames/2])/2;
                        }
                    }finally{DeleteObject(region);}
                }
                CheckTestDesktop("table repaint end");
                return result;
            }
        }finally{SetThreadDpiAwarenessContext(previous);}
    }
    static int GraphPixels(IntPtr w){
        int dpi=(int)GetDpiForWindow(w);
        int hash=17;
        using(var b=Painted(w)){
            for(int y=10*dpi/96;y<60*dpi/96;y++)
                for(int x=360*dpi/96;x<b.Width;x++)
                    hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
        }
        return hash;
    }
    static void CheckGraphs(IntPtr w){
        // Compare actual client pixels after a live update with the same
        // frame redrawn by the full-layout path. Skip a racing sample.
        SetRate(w,1);
        Thread.Sleep(350);
        int prior=GraphPixels(w);
        for(int i=0;i<3;i++){
            Wait(()=>{Thread.Sleep(100);return GraphPixels(w)!=prior;},"graph did not advance");
            int live=GraphPixels(w);
            Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x181),"full graph redraw");
            prior=GraphPixels(w);
            if(live==prior){Console.WriteLine("Live graph matches full redraw.");return;}
        }
        throw new Exception("live graph differs from full redraw");
    }
    static Bitmap Painted(IntPtr h){
        Rectangle r; Check(GetClientRect(h,out r),"control bounds");
        Check(r.Width>0&&r.Height>0,"empty client size "+r.Width+" x "+r.Height);
        var b=new Bitmap(r.Width,r.Height);
        try{
            using(var g=Graphics.FromImage(b)){
                var src=GetDC(h);
                Check(src!=IntPtr.Zero,"missing control DC");
                try{
                    var dst=g.GetHdc();
                    try{Check(BitBlt(dst,0,0,r.Width,r.Height,src,0,0,0x00cc0020),"control capture");}
                    finally{g.ReleaseHdc(dst);}
                }finally{ReleaseDC(h,src);}
            }
            return b;
        }catch{b.Dispose();throw;}
    }
    static void CheckButtons(IntPtr w){
        foreach(int id in new[]{12,13,14,17,19,20,21,22,23,24}){
            var button=GetDlgItem(w,id);
            Check(IsWindowVisible(button),"hidden control "+id);
            try{
                using(var b=Painted(button)){
                    int bg=b.GetPixel(0,0).ToArgb(),different=0;
                    for(int y=3;y<b.Height-3;y++)for(int x=3;x<b.Width-3;x++)
                        if(b.GetPixel(x,y).ToArgb()!=bg)different++;
                    Check(different>20,"blank live control");
                }
            }catch(Exception e){throw new Exception("Control "+id+" paint check failed. "+e.Message,e);}
        }
    }
    // Read the live inspector before requesting a full repaint. Invalidate
    // bugs would otherwise be hidden by PrintWindow or a second layout.
    static int[] DetailPixels(IntPtr w){
        int dpi=(int)GetDpiForWindow(w);
        using(var b=Painted(w)){
            int side=(ExpandedNav(w)?174:56)*dpi/96;
            int step=(b.Width-side-32*dpi/96)/5;
            var hashes=new int[5];
            for(int i=0;i<5;i++){
                int left=side+16*dpi/96+i*step;
                int right=left+step-5*dpi/96;
                for(int y=b.Height-125*dpi/96;y<b.Height-78*dpi/96;y++)
                    for(int x=left;x<right;x++)
                        hashes[i]=unchecked(hashes[i]*31+b.GetPixel(x,y).ToArgb());
            }
            return hashes;
        }
    }
    static void CheckDetailCards(IntPtr w){
        Thread.Sleep(180);
        int age=DetailPixels(w)[4];
        int[] live=null;
        Wait(()=>{Thread.Sleep(85);live=DetailPixels(w);return live[4]!=age;},"live age never changed");
        Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x181),"redraw Details");
        Check(System.Linq.Enumerable.SequenceEqual(live,DetailPixels(w)),"live Details differ from full repaint");
        Console.WriteLine("Live age advanced and all five Details cards matched a full redraw.");
    }
    static int PrivatePixels(IntPtr w){
        int dpi=(int)GetDpiForWindow(w);
        using(var b=Painted(w)){
            int side=(ExpandedNav(w)?174:56)*dpi/96;
            int x=side+26*dpi/96+(b.Width-side-32*dpi/96)/5;
            int top=b.Height-104*dpi/96;
            int hash=17;
            for(int y=top;y<top+24*dpi/96;y++)for(int i=x;i<x+90*dpi/96;i++)
                hash=unchecked(hash*31+b.GetPixel(i,y).ToArgb());
            return hash;
        }
    }
    [DllImport("user32")] static extern bool GetCursorPos(out Point pt);
    [DllImport("user32")] static extern int GetSystemMetrics(int index);
    // Compare the initial geometry with the ordinary WM_SIZE path at the
    // same client size. Catch a bad first frame even if resizing repairs it.
    public static void StartupLayout(string exe,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;
                var list=GetDlgItem(w,11);
                Rectangle frame;
                Check(GetWindowRect(w,out frame),"initial window bounds");
                int width=frame.Width-frame.X,height=frame.Height-frame.Y;
                var ids=new[]{10,11,12,19,20,21,22,36,99,100,101,102,103,104,105,106,107,108,109,110,111,112};
                Func<int,Rectangle> bounds=id=>{
                    var item=GetDlgItem(w,id);
                    Rectangle b;
                    Check(IsWindowVisible(item),"startup control hidden "+id);
                    Check(GetWindowRect(item,out b)&&b.Width>b.X&&b.Height>b.Y,"startup control bounds "+id);
                    return b;
                };
                var initial=Array.ConvertAll(ids,id=>bounds(id));
                Func<int,int> column=i=>Send(list,0x101d,i,0).ToInt32();
                var widths=Array.ConvertAll(new[]{0,1,2,3,4,5},i=>column(i));
                Check(Array.TrueForAll(widths,v=>v>0)&&ActivePage(w,100),"initial columns and navigation");
                Check(Send(list,0x1028,0,0).ToInt32()>0&&Count(list)>0,"initial table is populated");
                Check(SetWindowPos(w,IntPtr.Zero,0,0,width-44,height-17,0x16),"resize for startup check");
                Check(SetWindowPos(w,IntPtr.Zero,0,0,width,height,0x16),"restore initial size");
                Send(w,0,0,0);
                for(int n=0;n<ids.Length;n++){
                    var after=bounds(ids[n]);
                    Check(initial[n]==after,"startup control "+ids[n]+" changed from "+initial[n]+" to "+after);
                }
                for(int i=0;i<widths.Length;i++)Check(widths[i]==column(i),"initial column width "+i);
                if(!String.IsNullOrEmpty(image)){
                    SetText(GetDlgItem(w,10),12,0,"pid:"+app.Id);
                    Wait(()=>Count(list)==1,"isolate test app");
                    Thread.Sleep(150);
                    Capture(w,image);
                }
                Console.WriteLine("PASS startup and resize agree for {0} controls and {1} columns at {2} x {3}, {4} dpi",ids.Length,widths.Length,width,height,GetDpiForWindow(w));
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void Resize(string exe,string output,int settleMs){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;
                int dpi=(int)GetDpiForWindow(w);
                // CW_USEDEFAULT can place a test window on another monitor.
                // Keep moving buttons away from the stationary pointer so a
                // real hover highlight doesn't look like a stale-pixel failure.
                Point cursor;
                if(!GetCursorPos(out cursor)){
                    // Pointer position is only a hover-avoidance hint. Still
                    // compare live pixels and reject missing/blank controls.
                    cursor=Point.Empty;
                    Console.WriteLine("Pointer position unavailable. Using the default test location.");
                }
                int maxWidth=1010*dpi/96;
                int left=cursor.X>maxWidth?0:Math.Max(0,GetSystemMetrics(0)-maxWidth);
                int top=Math.Max(0,Math.Min(GetSystemMetrics(1)-752*dpi/96,cursor.Y-270*dpi/96));
                Check(SetWindowPos(w,IntPtr.Zero,left,top,0,0,0x15),"position resize fixture");
                dpi=(int)GetDpiForWindow(w);
                SetRate(w,0);
                int errors=0,checks=0;
                int themes=(Options(w,29)&3)==0?2:1;
                for(int mode=0;mode<themes*2;mode++){
                    if(mode==themes){
                        var edit=GetDlgItem(w,10);
                        SetText(edit,12,0,"pid:"+app.Id);
                        Post(edit,0x100,0x28,0);
                        Inspect(w);
                        Wait(()=>IsWindowVisible(GetDlgItem(w,17))&&IsWindowEnabled(GetDlgItem(w,17)),"expanded details");
                    }
                    if(mode!=0&&themes>1)SwitchTheme(w);
                    int[] ids=mode<themes?new[]{19,12,20,21,22,36,99}:new[]{19,12,20,21,22,13,14,17,23,24,36,99,113};
                    Thread.Sleep(350);
                    if(mode>=themes)CheckButtons(w);
                    var expected=Array.ConvertAll(ids,id=>Painted(GetDlgItem(w,id)));
                    try{
                        int[] widths={910,837,968,810,946,850,935,862,941,837,777,862,900,980};
                        for(int step=0;step<2*widths.Length;step++){
                            int width=widths[step%widths.Length];
                            int height=step<widths.Length?(step%3==0?665:step%3==1?570:696):696;
                            if(step>=widths.Length){
                                for(int k=4;k>0;k--)
                                    Check(SetWindowPos(w,IntPtr.Zero,0,0,(width+7*k)*dpi/96,height*dpi/96,0x16),"rapid resize");
                            }
                            Check(SetWindowPos(w,IntPtr.Zero,0,0,width*dpi/96,height*dpi/96,0x16),"resize");
                            if(settleMs>0)Thread.Sleep(settleMs);
                            Rectangle frame,table=Rectangle.Empty;
                            Check(GetClientRect(w,out frame)&&GetWindowRect(GetDlgItem(w,11),out table),"resize bounds");
                            bool side=frame.Width>=(932*dpi+48)/96;
                            for(int id=100;id<=112;id++){
                                var item=GetDlgItem(w,id);
                                Check(IsWindowVisible(item)&&ExpandedNav(w)==side,"navigation visibility "+id);
                                Rectangle button;
                                Check(GetWindowRect(item,out button)&&button.Width<=table.X,"navigation overlaps table");
                            }
                            for(int n=0;n<ids.Length;n++){
                                var a=expected[n];
                                using(var b=Painted(GetDlgItem(w,ids[n]))){
                                    int diff=0;
                                    Check(a.Size==b.Size,"control changed size");
                                    for(int y=0;y<a.Height;y++)for(int x=0;x<a.Width;x++)
                                        if(a.GetPixel(x,y)!=b.GetPixel(x,y))diff++;
                                    checks++;
                                    if(diff>0){
                                        if(errors<5){
                                            Console.WriteLine("Resize {0}, control {1}, {2} pixels differ",step,ids[n],diff);
                                            a.Save(System.IO.Path.Combine(output,"expected-"+ids[n]+".png"));
                                            b.Save(System.IO.Path.Combine(output,"resized-"+ids[n]+".png"));
                                        }
                                        errors++;
                                    }
                                }
                            }
                        }
                    }finally{foreach(var b in expected)b.Dispose();}
                }
                Console.WriteLine("{0} matches out of {1} live resize checks.",checks-errors,checks);
                Check(errors==0,"stale control pixels after resize");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void RevealOwnFile(string exe) {
        using(var app=new Meter()){
            app.Open(exe);
            var w=app.Window;
            var edit=GetDlgItem(w,10);
            SetText(edit,12,0,System.IO.Path.GetFileName(exe));
            Wait(()=>Count(GetDlgItem(w,11))==1,"location test target");
            Post(edit,0x100,0x28,0);
            Inspect(w);
            var location=GetDlgItem(w,24);
            Wait(()=>IsWindowVisible(location)&&IsWindowEnabled(location),"location button");
            var path=new System.Text.StringBuilder(32768);
            ReadText(GetDlgItem(w,18),0xd,path.Capacity,path);
            Check(String.Equals(path.ToString(),exe,StringComparison.OrdinalIgnoreCase),"wrong test executable");
            Send(location,0xf5,0,0);
            Wait(()=>IsWindowEnabled(location),"shell request did not finish");
        }
    }
    static void Measure(Process p,int seconds,string mode){
        p.Refresh();var cpu=p.TotalProcessorTime;
        Stopwatch clock=Stopwatch.StartNew();
        Thread.Sleep(seconds*1000);
        p.Refresh();
        Console.WriteLine("{0} CPU ms/s {1:F2}, private MiB {2:F2}, working set MiB {3:F2}, handles {4}",mode,(p.TotalProcessorTime-cpu).TotalMilliseconds/clock.Elapsed.TotalSeconds,p.PrivateMemorySize64/1048576.0,p.WorkingSet64/1048576.0,p.HandleCount);
    }
    static void Capture(IntPtr w,string image){
        if(String.IsNullOrEmpty(image))return;
        Rectangle r; GetWindowRect(w,out r);
        using(var bmp=new Bitmap(r.Width-r.X,r.Height-r.Y)){
            using(var g=Graphics.FromImage(bmp)){
                var dc=g.GetHdc();try{Check(PrintWindow(w,dc,2),"capture");}finally{g.ReleaseHdc(dc);}
            }
            bmp.Save(image,System.Drawing.Imaging.ImageFormat.Png);
        }
    }
    [DllImport("user32")] static extern IntPtr GetDC(IntPtr w);
    [DllImport("user32")] static extern int ReleaseDC(IntPtr w,IntPtr dc);
    [DllImport("gdi32")] static extern bool BitBlt(IntPtr dest,int x,int y,int width,int height,IntPtr src,int sx,int sy,uint op);
    // Sample the painted list directly. PrintWindow would trigger a full redraw
    // and conceal stale cells left behind by a partial update.
    static int CellPixels(IntPtr list,int column){
        int dpi=(int)GetDpiForWindow(list);
        int x=0;
        for(int i=0;i<column;i++)x+=Send(list,0x101d,i,0).ToInt32();
        int width=Send(list,0x101d,column,0).ToInt32(),height=80*dpi/96;
        using(var b=new Bitmap(width,height)){
            using(var g=Graphics.FromImage(b)){
                var src=GetDC(list);var dst=g.GetHdc();
                try{Check(BitBlt(dst,0,0,width,height,src,x,26*dpi/96,0x00cc0020),"list capture");}
                finally{g.ReleaseHdc(dst);ReleaseDC(list,src);}
            }
            int hash=17;
            for(int y=0;y<height;y++)for(int col=0;col<width;col++)
                hash=unchecked(hash*31+b.GetPixel(col,y).ToArgb());
            return hash;
        }
    }
    static void StartWatch(IntPtr w,IntPtr list){
        Check(PostContext(list,0x7b,list,-1),"open watch menu");
        Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"watch menu");
        ChooseItem(w,ProcessMenu(w),34,'w');
        Wait(()=>IsWindowVisible(GetDlgItem(w,33))&&!IsWindowVisible(list),"compact watch view");
    }
    static int WatchValue(IntPtr w,bool memory){
        int dpi=(int)GetDpiForWindow(w);
        using(var b=Painted(w)){
            int hash=17;
            for(int y=130*dpi/96;y<164*dpi/96;y++)for(int x=memory?b.Width/2:20*dpi/96;x<(memory?b.Width-20*dpi/96:b.Width/2);x++)
                hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
            return hash;
        }
    }
    [DllImport("kernel32")] static extern uint GetActiveProcessorCount(ushort group);
    static int GridPixels(IntPtr w){
        int dpi=(int)GetDpiForWindow(w),hash=17;
        using(var b=Painted(w)){
            for(int y=98*dpi/96;y<b.Height-45*dpi/96;y+=2)
                for(int x=20*dpi/96;x<b.Width-20*dpi/96;x+=2)
                    hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
        }
        return hash;
    }
    static int ProcessorTimeLabel(IntPtr w,int dpi) {
        using(var b=Painted(w)){
            int hash=17;
            for(int y=b.Height-96*dpi/96;y<b.Height-72*dpi/96;y++)
                for(int x=b.Width-91*dpi/96;x<b.Width-31*dpi/96;x++)
                    hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
            return hash;
        }
    }
    static int TileEdge(IntPtr w,int dpi) {
        using(var b=Painted(w)){
            int hash=17;
            for(int y=95*dpi/96;y<=99*dpi/96;y++)
                hash=unchecked(hash*31+b.GetPixel(30*dpi/96,y).ToArgb());
            return hash;
        }
    }
    // Compare the same live grid modes in two standalone processes. Force
    // equally many full repaints on both UI threads, alternating order.
    public static void GridCost(string exe,string baseline,int frames,int seconds,bool throughput=false){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var current=new Meter())
            using(var prior=new Meter()){
                var apps=new[]{current,prior};
                foreach(var a in apps){
                    if(throughput){
                        a.Open(a==current?exe:baseline,true,false,null,true);
                        continue;
                    }
                    a.Open(a==current?exe:baseline,true,true);
                    Options(a.Window,48,'k');
                    Check((Options(a.Window,48)&8)!=0,"enable kernel traces");
                }
                Thread.Sleep(2600);
                foreach(bool physical in new[]{false,true}){
                    if(throughput && physical)break;
                    string mode=throughput?"Disk and network":physical?"Physical":"Logical";
                    if(physical && System.Array.Exists(apps,a=>(Options(a.Window,2111)&3)!=0))break;
                    if(!throughput)foreach(var a in apps){
                        if(physical)Options(a.Window,2111,'c');
                        Check(((Options(a.Window,2111)&8)!=0)==physical,"chart mode");
                    }
                    if(seconds>0){
                        foreach(var a in apps)a.Begin();
                        Thread.Sleep(seconds*1000);
                        current.End(mode+" current");
                        prior.End(mode+" baseline");
                    }
                    var costs=new[]{new double[frames],new double[frames]};
                    for(int i=0;i<frames+4;i++){
                        for(int k=0;k<2;k++){
                            int j=(i+k)%2;
                            var a=apps[j];
                            ulong t=a.UiCycles();
                            Check(RedrawWindow(a.Window,IntPtr.Zero,IntPtr.Zero,0x141),"redraw grid");
                            Send(a.Window,0,0,0);
                            if(i>=4)costs[j][i-4]=(a.UiCycles()-t)/1000000.0;
                        }
                    }
                    for(int j=0;j<2;j++){
                        Array.Sort(costs[j]);
                        Console.WriteLine("{0} {1} | {2} forced frames | UI Mcycles/frame median {3:F3}, p95 {4:F3}",
                            mode,j==0?"current":"baseline",frames,costs[j][frames/2],costs[j][(int)Math.Ceiling(.95*frames)-1]);
                    }
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestProcessors(string exe,int seconds,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe,true,true);
                var w=app.Window;
                int dpi=(int)GetDpiForWindow(w);
                Check((Options(w,47)&8)!=0,"direct processor view");
                Check((Options(w,48,'k')&8)==0,"kernel default");
                Check((Options(w,48)&8)!=0,"kernel overlay enabled");
                Thread.Sleep(1500);
                int initial=GridPixels(w);
                if(GetActiveProcessorCount(0xffff)<=64)
                    Wait(()=>{Thread.Sleep(120);return GridPixels(w)!=initial;},"processor charts did not change");
                app.Begin();
                Thread.Sleep(seconds*1000);
                app.End("Logical processors + kernel 1s");
                Capture(w,image);
                var back=GetDlgItem(w,33);
                Action<int> segment=x=>Send(w,0x201,1,(72*dpi/96<<16)|(x*dpi/96));
                Action<string> shot=label=>{
                    Thread.Sleep(125);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,label+".png"));
                };
                bool hasMap=(Options(w,2111)&3)==0;
                if(hasMap){
                    Check((Options(w,2111)&8)==0,"logical CPUs by default");
                    segment(190);
                    Check((Options(w,2111)&8)!=0,"physical core segment");
                    app.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End("Physical cores + kernel 1s");
                    shot("cores");
                    Send(w,0x201,1,(106*dpi/96<<16)|(31*dpi/96));
                    shot("core");
                    int highlight=TileEdge(w,dpi);
                    Post(back,0x100,0x0d,1);
                    Wait(()=>TileEdge(w,dpi)!=highlight,"Enter expands core");
                    shot("detail");
                    Rectangle chart;GetClientRect(w,out chart);
                    Action<bool> step=next=>Send(w,0x201,1,((chart.Height-84*dpi/96)<<16)|(chart.Width/2+(next?69:-21)*dpi/96));
                    int live=ProcessorTimeLabel(w,dpi);
                    Send(w,0x201,1,((chart.Height/2)<<16)|(chart.Width/2));
                    Wait(()=>ProcessorTimeLabel(w,dpi)!=live,"click to inspect sample");
                    shot("marker");
                    step(true);
                    shot("detail-next");
                    Check(ProcessorTimeLabel(w,dpi)!=live,"marker follows CPU changes");
                    step(false);
                    Post(back,0x100,0x23,1);
                    Wait(()=>ProcessorTimeLabel(w,dpi)==live,"End restores live sample");
                    Post(back,0x100,0x26,1);
                    Wait(()=>ProcessorTimeLabel(w,dpi)!=live,"Up selects previous sample");
                    Send(w,0x201,1,((chart.Height-84*dpi/96)<<16)|(chart.Width-46*dpi/96));
                    Wait(()=>ProcessorTimeLabel(w,dpi)==live,"click Live");
                    Post(back,0x100,0x1b,1);
                    Wait(()=>TileEdge(w,dpi)==highlight,"Esc restores the same core");
                    Check((Options(w,2111)&8)!=0,"Esc kept core grid");
                    segment(66);
                    Check((Options(w,2111)&8)==0&&TileEdge(w,dpi)==highlight,"CPU 0 follows core selection");
                    Post(back,0x100,0x20,1);
                    Thread.Sleep(90);
                    Check((Options(w,2111)&8)!=0&&TileEdge(w,dpi)==highlight,"Space regroups selected CPU");
                    Options(w,2111,'c');
                    Check((Options(w,2111)&8)==0,"restore logical CPU view by menu");
                    Post(back,0x100,0x24,0);
                    Wait(()=>TileEdge(w,dpi)!=highlight,"clear selection after regroup");
                }
                Check(SetWindowPos(w,IntPtr.Zero,0,0,485*dpi/96,340*dpi/96,0x16),"resize processor grid");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Thread.Sleep(150);
                if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                Rectangle r;
                GetClientRect(w,out r);
                if(GetActiveProcessorCount(0xffff)<=64){
                    int edge=TileEdge(w,dpi);
                    Send(w,0x201,1,(106*dpi/96<<16)|(31*dpi/96));
                    Wait(()=>TileEdge(w,dpi)!=edge,"select CPU 0");
                    int selected=TileEdge(w,dpi);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"selected.png"));
                    if(hasMap){
                        segment(195);
                        Check((Options(w,2111)&8)!=0,"group in minimum-size grid");
                        shot("core-small");
                        int tile=(106*dpi/96<<16)|(31*dpi/96);
                        Send(w,0x201,1,tile);
                        Send(w,0x203,1,tile);
                        Wait(()=>TileEdge(w,dpi)!=selected,"double-click to expand");
                        shot("detail-small");
                        Post(back,0x100,0x26,1);
                        shot("marker-small");
                        Post(back,0x100,0x23,1);
                        Options(w,48,'k');
                        Check((Options(w,48)&8)==0,"hide kernel trace in detail");
                        shot("detail-total");
                        Options(w,48,'k');
                        Send(w,0x201,1,(72*dpi/96<<16)|(r.Width-65*dpi/96));
                        Wait(()=>TileEdge(w,dpi)==selected,"All charts restores selection");
                        var where=new Point(31*dpi/96,106*dpi/96);
                        Check(ClientToScreen(w,ref where)&&PostContext(w,0x7b,w,(where.X&65535)|(where.Y<<16)),"tile context");
                        Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"chart menu for expansion");
                        ChooseItem(w,ProcessMenu(w),2112,'x');
                        Wait(()=>ProcessMenu(w)==IntPtr.Zero&&TileEdge(w,dpi)!=selected,"context expand");
                        Options(w,2112,'g');
                        Wait(()=>TileEdge(w,dpi)==selected,"context return to grid");
                        if(GetActiveProcessorCount(0xffff)>2){
                            // Move through grouped tiles in both directions. The last
                            // tile also exercises multi-digit labels in the narrow footer.
                            Post(back,0x100,0x25,1);
                            shot("core-last");
                            Post(back,0x100,0x27,1);
                            Wait(()=>TileEdge(w,dpi)==selected,"arrow keys wrap back to first core");
                        }
                        Check(Post(GetDlgItem(w,12),0xf5,0,0),"open processor menu");
                        Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"processor menu");
                        if(!String.IsNullOrEmpty(image)){
                            Thread.Sleep(100);
                            using(var b=Painted(MenuWindow(w)))b.Save(System.IO.Path.ChangeExtension(image,"core-menu.png"),System.Drawing.Imaging.ImageFormat.Png);
                        }
                        Post(w,0x1f,0,0);
                        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"close processor menu");
                        Post(back,0x100,0x74,1);
                        Thread.Sleep(220);
                        Check((Options(w,2111)&8)!=0,"keep grouping across refresh");
                        segment(66);
                    }
                    Post(back,0x100,0x24,0);
                    Wait(()=>TileEdge(w,dpi)!=selected,"Home to track busiest");
                    Post(back,0x100,0x27,0);
                    Wait(()=>TileEdge(w,dpi)==selected,"right arrow selects CPU 0");
                    Send(w,0x201,1,(106*dpi/96<<16)|(31*dpi/96));
                    Wait(()=>TileEdge(w,dpi)!=selected,"click to clear selection");
                }
                Send(w,0x201,1,(72*dpi/96<<16)|(r.Width-65*dpi/96));
                Check((Options(w,47)&8)==0,"overview link");
                Send(w,0x201,1,(140*dpi/96<<16)|(65*dpi/96));
                Check((Options(w,47)&8)!=0 && (Options(w,48)&8)!=0,"CPU chart and overlay preference");
                if(hasMap){
                    Wait(()=>(Options(w,2111)&3)==0,"topology available again");
                    segment(190);
                }
                Post(w,0x112,0xf020,0);
                Wait(()=>IsIconic(w),"minimize processors");
                Post(w,0x112,0xf120,0);
                Wait(()=>!IsIconic(w),"restore processors");
                Check((Options(w,47)&8)!=0 && (Options(w,48)&8)!=0,"restore grid and kernel mode");
                if(hasMap)Wait(()=>(Options(w,2111)&8)!=0,"restore core grouping");
                Check(PostContext(w,0x7b,w,100|(160<<16)),"open chart menu");
                Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"chart menu");
                Post(w,0x102,'p',1);
                Wait(()=>ProcessMenu(w)==IntPtr.Zero,"chart menu dismissal");
                Check((Options(w,47)&8)==0,"return to overview");
                var list=GetDlgItem(w,11);
                Check(Count(list)==0,"hidden list populated during processor sampling");
                Send(GetDlgItem(w,33),0xf5,0,0);
                Wait(()=>IsWindowVisible(list)&&Count(list)>0,"return to live processes");
                Send(w,0x111,47,0);
                Check(!IsWindowVisible(list)&&(Options(w,47)&8)!=0,"processor command from list");
                Console.WriteLine("Processor charts, modes, theme, resize, minimize and return passed. Physical core, expanded view and time marker tests run = "+hasMap);
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestSystem(string exe,string fixture,int seconds,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var direct=new Meter()){
                direct.Open(exe,true);
                var w=direct.Window;
                var list=GetDlgItem(w,11);
                Thread.Sleep(1500);
                direct.Begin();
                Thread.Sleep(seconds*1000);
                direct.End("Direct system monitor 1s");
                Send(GetDlgItem(w,33),0xf5,0,0);
                Wait(()=>IsWindowVisible(list)&&Count(list)>0,"populate first list after direct launch");
                Check(IsWindowVisible(GetDlgItem(w,10))&&IsWindowVisible(GetDlgItem(w,19)),"restore list toolbar");
            }
            using(var child=Process.Start(new ProcessStartInfo(fixture,"child"){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true}))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;
                    var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                    SetText(edit,12,0,"pid:"+child.Id);
                    Wait(()=>Count(list)==1,"one fixture");
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select fixture");
                    Rectangle before,compact,after;
                    GetWindowRect(w,out before);
                    Options(w,35,'m');
                    Wait(()=>ActivePage(w,106)&&!IsWindowVisible(list),"open system monitor");
                    GetWindowRect(w,out compact);
                    Check(compact==before,"inline monitor changed window placement");
                    Thread.Sleep(250);
                    int initial=WatchValue(w,false);
                    if(GetActiveProcessorCount(0xffff)<=64)
                        Wait(()=>{Thread.Sleep(80);return WatchValue(w,false)!=initial;},"system CPU did not update");
                    child.StandardInput.Close();
                    Check(child.WaitForExit(3000),"fixture exit");
                    Thread.Sleep(3500);
                    Check(Count(list)==1,"hidden list still updating");
                    Capture(w,image);
                    int dpi=(int)GetDpiForWindow(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize system monitor");
                    GetWindowRect(w,out before);
                    if((Options(w,29)&3)==0)SwitchTheme(w);
                    Thread.Sleep(150);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    Post(w,0x112,0xf020,0);
                    Wait(()=>IsIconic(w),"minimize system monitor");
                    Post(w,0x112,0xf120,0);
                    Wait(()=>!IsIconic(w)&&ActivePage(w,106),"restore system monitor");
                    Thread.Sleep(1300);
                    Post(w,0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Count(list)==0&&Selected(list)<0,"return and discard exited fixture");
                    GetWindowRect(w,out after);
                    Check(before==after && IsWindowVisible(GetDlgItem(w,23)),"restore placement and filter");
                    SetText(edit,12,0,app.Id.ToString());
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select live process");
                    Rectangle client;
                    GetClientRect(w,out client);
                    int point=((28*dpi/96)<<16)|(client.Width-65*dpi/96);
                    Post(w,0x201,1,point);Post(w,0x202,0,point);
                    Wait(()=>ActivePage(w,106)&&!IsWindowVisible(list),"open via graph");
                    Post(w,0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Selected(list)==0,"return with live selection");
                    Thread.Sleep(1200);
                    Check(Selected(list)==0 && IsWindowVisible(GetDlgItem(w,13)),"delayed monitor reply changed selection");
                    Console.WriteLine("System counters, pause, resize, restore, graph click and selection passed.");
                }finally{
                    if(!child.HasExited){child.StandardInput.Close();child.WaitForExit(3000);}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    static void FileReady(IntPtr w){
        var timer=Stopwatch.StartNew();
        do {
            Thread.Sleep(150);
            if((Options(w,52)&3)==0)return;
        } while(timer.ElapsedMilliseconds<25000);
        throw new Exception("timed out checking file");
    }
    static IntPtr OpenDialog(int owner){
        IntPtr dialog=IntPtr.Zero;
        uint pid;
        while((dialog=FindWindowEx(IntPtr.Zero,dialog,"#32770",null))!=IntPtr.Zero){
            GetWindowThreadProcessId(dialog,out pid);
            if(pid==owner&&IsWindowVisible(dialog))return dialog;
        }
        return IntPtr.Zero;
    }
    static int FileRows(IntPtr w,int dpi) {
        using(var b=Painted(w)){
            int hash=17;
            for(int y=208*dpi/96;y<360*dpi/96;y+=2)
                for(int x=25*dpi/96;x<b.Width-24*dpi/96;x+=2)
                    hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
            return hash;
        }
    }
    public static void TestSharedFile(string exe,string path,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        var holders=new Process[6];
        try{
            for(int i=0;i<holders.Length;i++){
                var child=holders[i]=Process.Start(new ProcessStartInfo(fixture,"file \""+path+"\""){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
                });
                var ready=child.StandardOutput.ReadLineAsync();
                Check(ready.Wait(5000)&&ready.Result=="ready","open shared file");
            }
            using(var app=new Meter()){
                app.Open(exe,false,false,path);
                var w=app.Window;var back=GetDlgItem(w,33);
                FileReady(w);
                int dpi=(int)GetDpiForWindow(w);
                Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize shared file lookup");
                Thread.Sleep(150);
                using(var b=Painted(w)){
                    var bg=b.GetPixel(30*dpi/96,226*dpi/96);
                    int ink=0;
                    for(int x=32*dpi/96;x<300*dpi/96;x++)
                        for(int y=215*dpi/96;y<246*dpi/96;y++)
                            if(b.GetPixel(x,y)!=bg)ink++;
                    Check(ink>10,"missing application name");
                }
                int first=FileRows(w,dpi);
                Post(back,0x100,0x22,0);
                Wait(()=>FileRows(w,dpi)!=first,"next result page");
                if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"page2.png"));
                Post(back,0x100,0x24,0);
                Wait(()=>FileRows(w,dpi)==first,"return to first page");
                Send(w,0x111,52,0);
                Send(back,0xf5,0,0);
                Wait(()=>IsWindowVisible(GetDlgItem(w,11))&&Count(GetDlgItem(w,11))>0,"leave while checking");
                Thread.Sleep(900);
                Check(!IsWindowVisible(back),"late report changed the active view");
                Console.WriteLine("Six shared owners, retry, pagination and leaving during refresh passed.");
            }
        }finally{
            foreach(var p in holders){
                if(p==null)continue;
                p.StandardInput.Close();
                p.WaitForExit(3000);
                p.Dispose();
            }
            SetThreadDpiAwarenessContext(context);
        }
    }
    [DllImport("user32",EntryPoint="GetWindowLongW")] static extern int GetWindowStyle(IntPtr w,int index);
    public static void TestFile(string exe,string path,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                using(var held=System.IO.File.Open(path,System.IO.FileMode.CreateNew,System.IO.FileAccess.Write,System.IO.FileShare.None)){
                    app.Open(exe,false,false,path);
                    var w=app.Window;var list=GetDlgItem(w,11);var back=GetDlgItem(w,33);
                    Check((GetWindowStyle(w,-20)&0x10)!=0,"file drops disabled at launch");
                    FileReady(w);
                    Thread.Sleep(250);
                    Capture(w,image);
                    Post(back,0x100,13,0);
                    Wait(()=>IsWindowVisible(list)&&Selected(list)>=0&&Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1,"file user in tree");
                    Send(w,0x111,20,0);
                    var filter="pid:"+app.Id;
                    SetText(GetDlgItem(w,10),12,0,filter);
                    Wait(()=>Count(list)==1,"filtered before lookup");
                    Post(GetDlgItem(w,10),0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"selection before lookup");
                    Options(w,51,'u');
                    IntPtr dialog=IntPtr.Zero;
                    Wait(()=>(dialog=OpenDialog(app.Id))!=IntPtr.Zero,"open native picker");
                    var field=GetDlgItem(dialog,1148);
                    if(field==IntPtr.Zero)field=GetDlgItem(dialog,1152);
                    Check(field!=IntPtr.Zero,"file field");
                    SetText(field,12,0,path);
                    Post(dialog,0x111,1,0);
                    Wait(()=>IsWindowVisible(back)&&!IsWindowVisible(list),"open locked file from picker");
                    FileReady(w);
                    int dpi=(int)GetDpiForWindow(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize file lookup");
                    if((Options(w,29)&3)==0)SwitchTheme(w);
                    Thread.Sleep(180);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                }
                var main=app.Window;
                var go=GetDlgItem(main,33);
                Send(main,0x111,52,0);
                FileReady(main);
                if(!String.IsNullOrEmpty(image))Capture(main,System.IO.Path.ChangeExtension(image,"released.png"));
                Rectangle bounds;GetClientRect(main,out bounds);
                int scale=(int)GetDpiForWindow(main);
                Send(main,0x201,1,(228*scale/96<<16)|(bounds.Width-90*scale/96));
                Check(IsWindowVisible(go)&&!IsWindowVisible(GetDlgItem(main,11)),"released owner disappeared");
                Post(go,0x100,27,0);
                Wait(()=>IsWindowVisible(GetDlgItem(main,11))&&Selected(GetDlgItem(main,11))==0&&SearchText(GetDlgItem(main,10))=="pid:"+app.Id,"restore live filter and selection");
                Console.WriteLine("File lookup, live jump, locked-file picker, resize, refresh and return passed.");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    static int SpikeHeader(IntPtr w,int dpi) {
        using(var b=Painted(w)){
            int hash=17;
            for(int y=59*dpi/96;y<94*dpi/96;y++)
                for(int x=181*dpi/96;x<438*dpi/96;x++)
                    hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
            return hash;
        }
    }
    [DllImport("user32",CharSet=CharSet.Unicode)]
    static extern int GetWindowText(IntPtr w,System.Text.StringBuilder buf,int count);
    static string Caption(IntPtr w){
        var b=new System.Text.StringBuilder(1024);
        GetWindowText(w,b,b.Capacity);
        return b.ToString();
    }
    static void ConfirmFixture(IntPtr owner,int appId,int childId,bool accept){
        IntPtr dialog=IntPtr.Zero;
        Wait(()=>{
            uint id;
            dialog=FindWindowEx(IntPtr.Zero,IntPtr.Zero,"#32770",null);
            while(dialog!=IntPtr.Zero){
                GetWindowThreadProcessId(dialog,out id);
                if(id==appId && Caption(dialog).StartsWith("Suspend process") && IsWindowVisible(dialog))return true;
                dialog=FindWindowEx(IntPtr.Zero,dialog,"#32770",null);
            }
            return false;
        },"missing suspend confirmation");
        Check(!IsWindowEnabled(owner),"confirmation owner");
        var label=FindWindowEx(dialog,IntPtr.Zero,"Static",null);
        bool verified=false;
        while(label!=IntPtr.Zero){
            var value=Caption(label);
            if(value.Contains("PulseActivity.exe (PID "+childId+")"))verified=true;
            label=FindWindowEx(dialog,label,"Static",null);
        }
        Check(verified,"refusing unexpected suspend target");
        Post(GetDlgItem(dialog,accept?6:7),0xf5,0,0);
        Wait(()=>IsWindowEnabled(owner),"confirmation dismissal");
    }
    public static void TestAppHistory(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var family=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true})){
                try{
                    using(var app=new Meter()){
                        app.Open(exe);
                        var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                        int dpi=(int)GetDpiForWindow(w);
                        string filter="pid:"+family.Id;
                        string name=System.IO.Path.GetFileName(fixture);
                        SetText(edit,12,0,filter);
                        Wait(()=>Count(list)==1,"one fixture for history");
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0,"select history fixture");
                        Options(w,96,'h');
                        Func<bool> opened=()=>Caption(w).EndsWith("App history")&&!IsWindowVisible(list)&&IsWindowVisible(edit);
                        Wait(opened,"open App history");
                        Thread.Sleep(500);
                        family.StandardInput.WriteLine("grow");
                        family.StandardInput.WriteLine("work");
                        family.StandardInput.Flush();
                        Thread.Sleep(1600);
                        Capture(w,image);
                        Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize App history");
                        Send(w,0x201,1,((125*dpi/96)<<16)|(650*dpi/96));
                        Thread.Sleep(150);
                        Capture(w,System.IO.Path.ChangeExtension(image,"seen.png"));
                        SwitchTheme(w);
                        Send(w,0x201,1,((125*dpi/96)<<16)|(445*dpi/96));
                        SetText(edit,12,0,"History Fixture");
                        Thread.Sleep(180);
                        Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                        Post(edit,0x100,27,0);
                        Wait(()=>opened()&&SearchText(edit)=="","clear history search");
                        Send(w,0x111,33,0);
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)==filter&&Selected(list)==0,"restore process selection");
                        Send(w,0x111,96,0);
                        Wait(opened,"reopen history");
                        SetText(edit,12,0,name);
                        Post(edit,0x100,13,0);
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)=="exe:"+name&&Count(list)==3,"show exact live group");
                        family.StandardInput.Close();
                        Check(family.WaitForExit(5000),"exit fixture");
                        Wait(()=>Count(list)==0,"live group exited");
                        Send(w,0x111,96,0);
                        Wait(opened,"open retained history");
                        SetText(edit,12,0,name);
                        Post(edit,0x100,13,0);
                        Thread.Sleep(200);
                        Check(opened(),"exited group cannot drill down");
                        Capture(w,System.IO.Path.ChangeExtension(image,"exited.png"));
                        Options(w,97,'r');
                        Thread.Sleep(200);
                        Capture(w,System.IO.Path.ChangeExtension(image,"reset.png"));
                        Post(w,0x112,0xf020,0);
                        Wait(()=>IsIconic(w),"minimize App history");
                        Post(w,0x112,0xf120,0);
                        Wait(()=>!IsIconic(w)&&opened()&&SearchText(edit)==name,"resume App history");
                        Options(w,98,'c');
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)=="exe:"+name,"stop and clear");
                        Console.WriteLine("App history grouping, exact search, restore, exit, reset, stop and resize passed.");
                    }
                }finally{
                    if(!family.HasExited){family.StandardInput.Close();family.WaitForExit(5000);}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    static bool NavigationTips(IntPtr w){
        uint owner,pid;
        GetWindowThreadProcessId(w,out owner);
        IntPtr tip=IntPtr.Zero;
        while((tip=FindWindowEx(IntPtr.Zero,tip,"tooltips_class32",null))!=IntPtr.Zero){
            GetWindowThreadProcessId(tip,out pid);
            // Thirteen destinations, five permanent commands and each footer
            // command created so far. Reopening Details must not duplicate tips.
            int expected=18;
            foreach(int id in new[]{13,14,113})if(GetDlgItem(w,id)!=IntPtr.Zero)expected++;
            if(pid==owner && Send(tip,0x40d,0,0).ToInt32()==expected)return true;
        }
        return false;
    }
    static bool ActivePage(IntPtr w,int id){
        var button=GetDlgItem(w,id);
        return IsWindowVisible(button)&&Send(button,0xf0,0,0).ToInt64()==1&&!IsWindowVisible(GetDlgItem(w,33));
    }
    static bool ExpandedNav(IntPtr w){
        Rectangle r;
        return IsWindowVisible(GetDlgItem(w,100))&&GetClientRect(GetDlgItem(w,100),out r)&&r.Width>80*GetDpiForWindow(w)/96;
    }
    public static void PageCost(string exe,string label){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;
                Action<int> page=id=>{
                    Send(GetDlgItem(w,id),0xf5,0,0);
                    Wait(()=>ActivePage(w,id),"open page "+id);
                };
                Send(w,6,1,0);
                SetRate(w,0);
                Thread.Sleep(500);
                page(110);
                Thread.Sleep(300);
                app.Begin();
                for(int i=0;i<12;i++){
                    page(i%2==0?106:110);
                    Thread.Sleep(245);
                }
                app.End(label+" 12 page switches");
                page(100);
                Check(IsWindowVisible(GetDlgItem(w,11)),"list not restored");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    // Send notifications to our own test window only. Exercise each hold
    // as the last one remaining, with the other conditions already cleared.
    static void TestSessionHolds(string exe,string fixture){
        using(var app=new Meter()){
            app.Open(exe);
            var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
            Action[] release={
                ()=>Send(w,0x2b1,8,0), // unlock
                ()=>Send(w,0x2b1,1,0), // reconnect to console
                ()=>Send(w,0x218,18,0), // automatic resume
                ()=>{Post(w,0x112,0xf120,0);Wait(()=>!IsIconic(w),"restore session fixture");}
            };
            for(int last=0;last<release.Length;last++){
                Post(w,0x112,0xf020,0);
                Wait(()=>IsIconic(w),"minimize session fixture");
                Send(w,0x2b1,7,0);
                Send(w,0x2b1,4,0);
                Send(w,0x218,4,0);
                using(var child=Process.Start(new ProcessStartInfo(fixture,"alert"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
                })){
                    try{
                        Check(FixtureReply(child,"session fixture")=="ready","session child startup");
                        SetText(edit,12,0,"pid:"+child.Id);
                        for(int i=0;i<release.Length;i++)if(i!=last)release[i]();
                        Thread.Sleep(1250);
                        Check(Count(list)==0,"sampled despite remaining hold "+last);
                        release[last]();
                        Wait(()=>Count(list)==1,"missing live PID after final release "+last);
                        SetText(edit,12,0,"");
                    }finally{
                        child.StandardInput.Close();
                        if(!child.WaitForExit(3000))child.Kill();
                    }
                }
            }
            Console.WriteLine("PASS overlapping minimize, lock, remote disconnect and suspend notifications. All four final releases refreshed the list.");
        }
    }
    public static void TestSampling(string exe,string fixture,bool baseline){
        if(!baseline)TestSessionHolds(exe,fixture);
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            Func<Process> launch=()=>Process.Start(new ProcessStartInfo(fixture,"child"){
                UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true
            });
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                Action<int> page=id=>{
                    Send(GetDlgItem(w,id),0xf5,0,0);
                    Wait(()=>ActivePage(w,id),"switch to "+id);
                };
                Action refresh=()=>Post(edit,0x100,0x74,1);
                // Use Manual to examine the exact last snapshot on return.
                // All intermediate pages already have their own data sources.
                SetRate(w,3);
                page(110);
                Thread.Sleep(850);
                using(var child=launch()){
                    try{
                        var t=Stopwatch.StartNew();
                        foreach(int id in new[]{111,106,103,110,111}){
                            page(id);Thread.Sleep(250);
                        }
                        page(100);
                        SetText(edit,12,0,"pid:"+child.Id);
                        Check(t.ElapsedMilliseconds<3700,"navigation overlapped the regular 5 s sample");
                        int found=Count(list);
                        Console.WriteLine("Five page changes in {0} ms | new fixture in hidden snapshot: {1}",t.ElapsedMilliseconds,found!=0);
                        if(!baseline)Check(found==0,"switching background pages triggered a process scan");
                        refresh();
                        Wait(()=>Count(list)==1,"F5 after background page switches");
                        SetText(edit,12,0,"");
                    }finally{child.StandardInput.Close();child.WaitForExit(3000);}
                }
                Send(w,6,1,0);
                SetRate(w,0);
                Thread.Sleep(1550);
                var fast=StatusPixels(w);
                bool observed=false;
                for(int attempt=0;attempt<(baseline?1:3)&&!observed;attempt++){
                    var t=Stopwatch.StartNew();
                    while(AutoFooter(w,fast)!=Footer.Slower&&t.ElapsedMilliseconds<18000)Thread.Sleep(60);
                    Check(AutoFooter(w,fast)==Footer.Slower,"Auto did not reach a slower interval");
                    using(var child=launch()){
                        try{
                            SetText(edit,12,0,"pid:"+child.Id);
                            Thread.Sleep(90);
                            int graph=GraphPixels(w);
                            t.Restart();
                            while(t.ElapsedMilliseconds<1750&&Count(list)==0){
                                Thread.Sleep(75);
                                if(GraphPixels(w)==graph)continue;
                                Send(w,0,0,0);
                                if(Count(list)==0)observed=true;
                                break;
                            }
                            Console.WriteLine("Graph advanced while new PID still absent: {0} ({1} ms)",observed,t.ElapsedMilliseconds);
                            refresh();
                            Wait(()=>Count(list)==1,"F5 must collect new PID");
                            SetText(edit,12,0,"");
                        }finally{child.StandardInput.Close();child.WaitForExit(3000);}
                    }
                }
                if(!baseline)Check(observed,"no graph update between scans");
                SetRate(w,3);
                Thread.Sleep(200);
                int held=GraphPixels(w);
                Thread.Sleep(1250);
                Check(held==GraphPixels(w),"Manual chart moved");
                Console.WriteLine("Manual chart held | F5 collected both fixtures");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestNavigation(string exe,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;
                int dpi=(int)GetDpiForWindow(w);
                Action<int> click=(id)=>Send(GetDlgItem(w,id),0xf5,0,0);
                Action<int,int> size=(x,y)=>Check(SetWindowPos(w,IntPtr.Zero,0,0,x*dpi/96,y*dpi/96,0x16),"resize");
                foreach(int id in new[]{13,14,17,18,24,113})
                    Check(GetDlgItem(w,id)==IntPtr.Zero,"unused footer control at launch "+id);
                Wait(()=>NavigationTips(w),"initial sidebar tooltips");
                size(1160,750);
                for(int pass=0;pass<3;pass++){
                    if(pass==1){
                        click(99);
                        Post(GetDlgItem(w,101),0x200,0,0x00050005);
                        Wait(()=>NavigationTips(w),"collapsed sidebar tooltips");
                    }
                    if(pass==2){click(99);size(770,530);}
                    Rectangle original;GetWindowRect(w,out original);
                    foreach(int dest in new[]{100,101,102,103,104,105,106,108,106,107,108,109,110,111,112,100}){
                        click(dest);
                        Wait(()=>ActivePage(w,dest),"navigate to "+dest+" in pass "+pass);
                        Check(ExpandedNav(w)==(pass==0),"sidebar width changed on "+dest);
                        Rectangle current;GetWindowRect(w,out current);
                        Check(current==original,"navigation moved the window on "+dest);
                        Rectangle prior=Rectangle.Empty;
                        for(int id=99;id<=112;id++){
                            Rectangle r;GetWindowRect(GetDlgItem(w,id),out r);
                            Check(IsWindowVisible(GetDlgItem(w,id))&&r.Y>=prior.Height&&r.Height<=original.Height,"sidebar order or visibility "+id);
                            if(id>99)Check(ActivePage(w,id)==(id==dest),"selection "+id);
                            prior=r;
                        }
                        // Only the dedicated, filtered fixture may capture document titles.
                        if(dest!=103&&!String.IsNullOrEmpty(image)){
                            Thread.Sleep(260);
                            Capture(w,System.IO.Path.ChangeExtension(image,pass+"."+dest+".png"));
                        }
                    }
                }
                size(1160,750);click(111);
                Post(w,0x100,0x75,0);
                Wait(()=>ActivePage(w,111)&&!ExpandedNav(w),"F6 in Services");
                var users=GetDlgItem(w,112);
                Post(GetDlgItem(w,111),0x100,0x28,0);
                Wait(()=>ActivePage(w,111)&&(Send(users,0xf2,0,0).ToInt32()&8)!=0,"arrow focuses Users without opening it");
                Post(users,0x100,13,0);
                Wait(()=>ActivePage(w,112),"Enter opens Users");
                click(109);click(104);click(112);click(106);click(110);click(100);
                Thread.Sleep(650);
                Check(ActivePage(w,100)&&IsWindowVisible(GetDlgItem(w,11))&&Count(GetDlgItem(w,11))>0,"late replies changed page");
                var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                SetText(edit,12,0,"pid:"+app.Id);
                Wait(()=>Count(list)==1,"one process for details");
                Post(edit,0x100,0x28,0);
                Wait(()=>IsWindowVisible(GetDlgItem(w,13))&&IsWindowVisible(GetDlgItem(w,113))&&NavigationTips(w),"selection buttons and tips");
                foreach(int id in new[]{14,17,18,24})
                    Check(GetDlgItem(w,id)==IntPtr.Zero,"details created on selection "+id);
                Inspect(w);
                Wait(()=>IsWindowEnabled(GetDlgItem(w,17))&&NavigationTips(w),"read process path and check first-use tips");
                var path=GetDlgItem(w,18);
                click(14);
                Wait(()=>!IsWindowVisible(path),"collapse Details");
                Inspect(w);
                Wait(()=>GetDlgItem(w,18)==path&&IsWindowEnabled(GetDlgItem(w,17))&&NavigationTips(w),"reuse Details controls and tooltips");
                click(99);
                if(!String.IsNullOrEmpty(image)){
                    Thread.Sleep(150);
                    Capture(w,System.IO.Path.ChangeExtension(image,"details.png"));
                }
                size(770,530);
                if(!String.IsNullOrEmpty(image)){
                    Thread.Sleep(150);
                    Capture(w,System.IO.Path.ChangeExtension(image,"details.small.png"));
                }
                Post(w,0x112,0xf030,0);
                Wait(()=>IsZoomed(w),"maximize");
                click(106);
                Rectangle area;GetClientRect(w,out area);
                Send(w,0x201,1,((70*dpi/96)<<16)|(area.Width-216*dpi/96));
                Wait(()=>ActivePage(w,108)&&IsZoomed(w),"Disk and network chart link");
                Send(w,0x201,1,((70*dpi/96)<<16)|(area.Width-90*dpi/96));
                Wait(()=>ActivePage(w,106)&&IsZoomed(w),"overview link");
                click(105);click(111);click(112);click(107);
                Post(w,0x100,27,0);
                Wait(()=>IsZoomed(w)&&ActivePage(w,100)&&Selected(list)==0&&Count(list)==1&&SearchText(edit)=="pid:"+app.Id&&IsWindowVisible(GetDlgItem(w,14)),"maximize, filter and details restore");
                Console.WriteLine("All 13 pages passed expanded, collapsed and minimum width navigation, F6, rapid switching, maximized charts and detail restoration.");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    // Inspect both commands during the same popup. Send WM_COMMAND directly so the
    // test does not move focus into More or synthesize another button click.
    static bool WindowActions(IntPtr w){
        Wait(()=>MenuClosed(w)&&IsWindowEnabled(w),"ready for window actions");
        Check(Post(w,0x111,12,0),"open window actions");
        IntPtr menu=IntPtr.Zero;
        Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"window actions popup");
        AwaitPopup(w,menu,"window actions tracking");
        uint activate=GetMenuState(menu,117,0),tree=GetMenuState(menu,37,0);
        Check(Post(w,0x1f,0,0),"dismiss window actions");
        Wait(()=>MenuClosed(w),"close window actions");
        Send(w,0,0,0);
        Check(activate!=uint.MaxValue&&tree!=uint.MaxValue,"missing window commands");
        Check((activate&3)==(tree&3),"inconsistent actions for responsive fixture");
        return (activate&3)==0;
    }
    public static void TestLaunch(string exe,string fixture,string folder,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                string filter="pid:"+app.Id;
                SetText(edit,12,0,filter);
                Wait(()=>Count(list)==1,"initial filter");
                Func<IntPtr> open=()=>{
                    IntPtr d=IntPtr.Zero;
                    Options(w,120,'k');
                    Wait(()=>(d=OpenDialog(app.Id))!=IntPtr.Zero&&GetDlgItem(d,211)!=IntPtr.Zero,"Run new task dialog");
                    Check(!IsWindowEnabled(w)&&SearchText(GetDlgItem(d,211))==""&&SearchText(GetDlgItem(d,212))=="","private empty launcher");
                    Check(Send(GetDlgItem(d,215),0xf0,0,0).ToInt32()==1,"select new process default");
                    return d;
                };
                Func<string[]> receipts=()=>System.IO.Directory.GetFiles(System.IO.Path.GetDirectoryName(fixture),"receipt-*.txt");
                var dialog=open();
                Thread.Sleep(180);
                Capture(dialog,image);
                Post(GetDlgItem(dialog,1),0xf5,0,0);
                Wait(()=>Caption(GetDlgItem(dialog,216)).Contains("Choose a program"),"blank program validation");
                SetText(GetDlgItem(dialog,211),12,0,"PulseMissingProgram_010101.exe");
                SetText(GetDlgItem(dialog,212),12,0,"draft");
                Post(GetDlgItem(dialog,1),0xf5,0,0);
                Wait(()=>IsWindowEnabled(GetDlgItem(dialog,1))&&Caption(GetDlgItem(dialog,216)).Contains("not found"),"missing program recovery");
                Check(SearchText(GetDlgItem(dialog,212))=="draft","keep fields on error");
                if(!String.IsNullOrEmpty(image))Capture(dialog,System.IO.Path.ChangeExtension(image,"error.png"));
                SetText(GetDlgItem(dialog,211),12,0,fixture);
                SetText(GetDlgItem(dialog,213),12,0,"relative");
                Post(GetDlgItem(dialog,1),0xf5,0,0);
                Wait(()=>IsWindowEnabled(GetDlgItem(dialog,1))&&Caption(GetDlgItem(dialog,216)).Contains("full folder"),"reject relative working folder");
                Post(GetDlgItem(dialog,211),0x100,27,0);
                Wait(()=>IsWindowEnabled(w)&&OpenDialog(app.Id)==IntPtr.Zero,"cancel launch");
                Check(SearchText(edit)==filter&&receipts().Length==0,"cancel preserved search");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                dialog=open();
                SetText(GetDlgItem(dialog,211),12,0,@"C:\Program Files\Sample Studio\Studio.exe");
                SetText(GetDlgItem(dialog,212),12,0,"\"Project notes.txt\"");
                SetText(GetDlgItem(dialog,213),12,0,@"C:\Projects\Reports");
                Thread.Sleep(150);
                if(!String.IsNullOrEmpty(image))Capture(dialog,System.IO.Path.ChangeExtension(image,"filled.png"));
                Send(GetDlgItem(dialog,211),0x102,1,0);
                Check((Send(GetDlgItem(dialog,211),0xb0,0,0).ToInt32()>>16)==SearchText(GetDlgItem(dialog,211)).Length,"select all in program field");
                SetText(GetDlgItem(dialog,211),12,0,"");
                Post(GetDlgItem(dialog,214),0xf5,0,0);
                // The launcher and the shell picker are both #32770 windows. Locate
                // the test process's initialized picker independently of their Z order.
                IntPtr picker=IntPtr.Zero,field=IntPtr.Zero;
                var clock=Stopwatch.StartNew();
                while(field==IntPtr.Zero){
                    Check(clock.ElapsedMilliseconds<15000,"browse for executable");
                    Thread.Sleep(30);
                    picker=IntPtr.Zero;
                    while((picker=FindWindowEx(IntPtr.Zero,picker,"#32770","Choose a program"))!=IntPtr.Zero){
                        uint owner;
                        GetWindowThreadProcessId(picker,out owner);
                        if(owner!=app.Id||picker==dialog||!IsWindowVisible(picker))continue;
                        field=GetDlgItem(picker,1148);
                        if(field==IntPtr.Zero)field=GetDlgItem(picker,1152);
                        if(field!=IntPtr.Zero)break;
                    }
                }
                SetText(field,12,0,fixture);
                Post(picker,0x111,1,0);
                Wait(()=>IsWindowEnabled(dialog)&&SearchText(GetDlgItem(dialog,211))==fixture,"browse filled the program field");
                SetText(GetDlgItem(dialog,212),12,0,"\"two words\" & \u03a9");
                SetText(GetDlgItem(dialog,213),12,0,folder);
                Post(GetDlgItem(dialog,213),0x100,13,0);
                Wait(()=>receipts().Length==1,"Enter launched fixture");
                Wait(()=>IsWindowEnabled(w)&&SearchText(edit)==""&&Selected(list)>=0,"reveal launched process");
                string[] lines=System.IO.File.ReadAllLines(receipts()[0]);
                Check(lines.Length==4&&String.Equals(lines[0],folder,StringComparison.OrdinalIgnoreCase)&&lines[1]=="two words"&&lines[2]=="&"&&lines[3]=="\u03a9","working folder, arguments and Unicode");
                Inspect(w);
                Wait(()=>String.Equals(SearchText(GetDlgItem(w,18)),fixture,StringComparison.OrdinalIgnoreCase),"exact launch selection");
                Send(GetDlgItem(w,111),0xf5,0,0);
                Wait(()=>ActivePage(w,111),"Services before launch");
                dialog=open();
                SetText(GetDlgItem(dialog,211),12,0,"\""+fixture+"\"");
                Send(GetDlgItem(dialog,215),0xf5,0,0);
                Check(Send(GetDlgItem(dialog,215),0xf0,0,0)==IntPtr.Zero,"keep current page");
                Post(GetDlgItem(dialog,1),0xf5,0,0);
                Wait(()=>IsWindowEnabled(w)&&receipts().Length==2,"second launch");
                Check(ActivePage(w,111),"preserve Services when follow is unchecked");
                bool found=false;
                foreach(var file in receipts()){
                    var record=System.IO.File.ReadAllLines(file);
                    if(record.Length==1&&String.Equals(record[0],System.IO.Path.GetDirectoryName(fixture),StringComparison.OrdinalIgnoreCase))found=true;
                }
                Check(found,"quoted executable and default folder");
                Console.WriteLine("Run new task passed validation, cancel, picker, Enter, arguments, working directory, exact process selection and page preservation.");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestWindows(string exe,string fixture,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true})){
                try{
                    Check(child.StandardOutput.ReadLine()=="ready","window fixture startup");
                    var draft=FindWindowEx(IntPtr.Zero,IntPtr.Zero,null,"Budget draft - Sample Studio "+child.Id);
                    var notes=FindWindowEx(IntPtr.Zero,IntPtr.Zero,null,"Project notes - Sample Studio "+child.Id);
                    Wait(()=>IsIconic(draft)&&IsWindowVisible(notes)&&!IsIconic(notes),"fixture windows");
                    using(var app=new Meter()){
                        app.Open(exe);
                        var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                        int dpi=(int)GetDpiForWindow(w);
                        Action<int,int> size=(x,y)=>Check(SetWindowPos(w,IntPtr.Zero,0,0,x*dpi/96,y*dpi/96,0x16),"resize Windows");
                        Action<int> click=(id)=>Send(GetDlgItem(w,id),0xf5,0,0);
                        Func<bool> enabled=()=>WindowActions(w);
                        string filter="pid:"+child.Id;
                        SetText(edit,12,0,filter);
                        Wait(()=>Count(list)==1,"fixture process");
                        size(1120,730);
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0,"select window fixture");
                        Send(w,0x111,15,0);
                        Wait(()=>ActivePage(w,103)&&SearchText(edit)=="","open Windows");
                        Wait(enabled,"process windows");
                        Check((Options(w,119)&3)==0,"scoped to the selected process");
                        SetText(edit,12,0,"studio "+child.Id);
                        Wait(enabled,"filter windows by title and PID");
                        if(seconds>0){
                            app.Begin();
                            Thread.Sleep(seconds*1000);
                            app.End("Windows page, two filtered documents");
                        }
                        Thread.Sleep(180);
                        Capture(w,image);
                        size(770,530);
                        Thread.Sleep(150);
                        if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                        // The narrow sidebar is 56 logical pixels wide. Verify translated tab hits.
                        Rectangle area;GetClientRect(w,out area);
                        int top=(127*dpi/96)<<16;
                        Action<int> tab=(x)=>{
                            Send(w,0x201,1,top|x);
                            Send(w,0x202,0,top|x);
                        };
                        tab(area.Width-120*dpi/96);
                        Check(!enabled(),"responding windows excluded from hung category");
                        tab((area.Width+56*dpi/96)/2);
                        Check(IsIconic(draft),"fixture remained minimized");
                        if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"minimized.png"));
                        Check(enabled(),"minimized category");
                        Post(w,0x112,0xf020,0);
                        Wait(()=>IsIconic(w),"minimize Windows page");
                        Post(w,0x112,0xf120,0);
                        Wait(()=>!IsIconic(w)&&ActivePage(w,103)&&SearchText(edit)=="studio "+child.Id,"restore Windows search");
                        Wait(enabled,"refresh after resume");
                        tab(158*dpi/96);
                        SetText(edit,12,0,"absent-window-"+child.Id);
                        Check(!enabled(),"no actions for an empty search");
                        SetText(edit,12,0,"budget "+child.Id);
                        Check(enabled(),"minimized window in search");
                        Send(w,0x201,1,((70*dpi/96)<<16)|(300*dpi/96));
                        Check(SearchText(edit)=="budget "+child.Id,"selected window filter");
                        Check(Post(edit,0x100,13,0x001c0001),"restore key");
                        try { Wait(()=>!IsIconic(draft)&&!IsIconic(notes),"restore selected window"); }
                        catch {
                            Console.WriteLine("Restore timeout | draft iconic {0}, notes iconic {1}, menu closed {2}, target alive {3}",
                                IsIconic(draft),IsIconic(notes),MenuClosed(w),!child.HasExited);
                            throw;
                        }
                        child.StandardInput.WriteLine("minimize");child.StandardInput.Flush();
                        Check(child.StandardOutput.ReadLine()=="minimized"&&IsIconic(draft),"minimize fixture again");
                        int row=((196*dpi/96)<<16)|(225*dpi/96);
                        Send(w,0x201,1,row);
                        Send(w,0x203,1,row);
                        Wait(()=>!IsIconic(draft),"double-click restore");
                        // Only the two windows of our disposable fixture are in scope.
                        uint pid;
                        GetWindowThreadProcessId(draft,out pid);
                        Check(pid==child.Id,"verify document owner");
                        bool mouse=true;
                        Func<string,IntPtr> confirm=phase=>{
                            Wait(()=>IsWindowEnabled(w)&&MenuClosed(w)&&OpenDialog(app.Id)==IntPtr.Zero,"ready for "+phase);
                            if(mouse){
                                Check(Post(w,0x204,2,row)&&Post(w,0x205,0,row),"right-click window row");
                                mouse=false;
                            }else Check(PostContext(w,0x7b,w,-1),"post keyboard window menu");
                            IntPtr menu=IntPtr.Zero,dialog=IntPtr.Zero;
                            Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"window row menu");
                            Check(GetMenuItemCount(menu)==3&&(GetMenuState(menu,118,0)&3)==0,"window-specific actions");
                            ChooseItem(w,menu,118,'c');
                            try { Wait(()=>(dialog=OpenDialog(app.Id))!=IntPtr.Zero&&GetDlgItem(dialog,2)!=IntPtr.Zero,"close window confirmation: "+phase); }
                            catch {
                                Console.WriteLine("Confirmation timeout | {0}, menu closed {1}, enabled {2}, target alive {3}",
                                    phase,MenuClosed(w),IsWindowEnabled(w),!child.HasExited);
                                throw;
                            }
                            bool verified=false;
                            for(var label=FindWindowEx(dialog,IntPtr.Zero,"Static",null);label!=IntPtr.Zero;label=FindWindowEx(dialog,label,"Static",null)){
                                string value=Caption(label);
                                if(value.Contains(Caption(draft))&&value.Contains("WindowFixture.exe")&&value.Contains("PID "+child.Id))verified=true;
                            }
                            Check(verified,"unexpected close target");
                            Check((Send(dialog,0x400,0,0).ToInt32()&65535)==2,"Cancel should be the default");
                            return dialog;
                        };
                        var cancel=confirm("cancel");
                        Post(GetDlgItem(cancel,2),0xf5,0,0);
                        Wait(()=>IsWindowEnabled(w)&&OpenDialog(app.Id)==IntPtr.Zero,"cancel close request");
                        Check(IsWindowVisible(draft)&&IsWindowVisible(notes),"cancellation kept both windows");
                        var changed=confirm("rename");
                        child.StandardInput.WriteLine("rename");child.StandardInput.Flush();
                        Check(child.StandardOutput.ReadLine()=="renamed","change document during confirmation");
                        Post(GetDlgItem(changed,1),0xf5,0,0);
                        Wait(()=>IsWindowEnabled(w)&&OpenDialog(app.Id)==IntPtr.Zero,"confirm stale title");
                        Post(edit,0x100,0x74,0);
                        Wait(()=>!enabled(),"new title no longer matches");
                        Check(IsWindowVisible(draft)&&IsWindowVisible(notes),"stale title prevented close");
                        Check(Caption(draft)=="Revised plan - Sample Studio "+child.Id,"renamed document title");
                        SetText(edit,12,0,"revised "+child.Id);
                        Wait(()=>SearchText(edit)=="revised "+child.Id,"renamed window search applied");
                        Post(edit,0x100,0x74,0);
                        Wait(enabled,"renamed window visible");
                        var close=confirm("targeted close");
                        Post(GetDlgItem(close,1),0xf5,0,0);
                        Wait(()=>!IsWindowVisible(draft),"close only selected document");
                        Check(!child.HasExited&&IsWindowVisible(notes),"sibling document unaffected");
                        Post(edit,0x100,0x74,0);
                        Wait(()=>!enabled(),"drop closed window");
                        Post(edit,0x100,27,0);
                        Wait(()=>ActivePage(w,103)&&SearchText(edit)=="","clear window search");
                        Send(w,0x111,119,0);
                        Check(ActivePage(w,103),"clear process scope");
                        Post(edit,0x100,27,0);
                        Wait(()=>ActivePage(w,100)&&SearchText(edit)==filter&&Count(list)==1,"restore previous process search");
                        click(103);click(111);click(103);
                        SetText(edit,12,0,"notes windowfixture "+child.Id);
                        Wait(enabled,"window process search after rapid navigation");
                        Send(w,0x111,37,0);
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)==""&&Selected(list)>=0&&Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1,"window owner in tree");
                        Inspect(w);
                        Wait(()=>String.Equals(SearchText(GetDlgItem(w,18)),fixture,StringComparison.OrdinalIgnoreCase),"correct window owner path");
                        Console.WriteLine("Window search, restore, cancel, stale title, targeted close, sibling survival and owner jump passed.");
                    }
                }finally{
                    child.StandardInput.Close();
                    child.WaitForExit(3000);
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestWorkspace(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true})){
                try{
                    Check(child.StandardOutput.ReadLine()=="ready","mutex fixture startup");
                    using(var app=new Meter()){
                        app.Open(exe);
                        var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                        int dpi=(int)GetDpiForWindow(w);
                        Action<int,int> size=(width,height)=>Check(SetWindowPos(w,IntPtr.Zero,0,0,width*dpi/96,height*dpi/96,0x16),"resize navigation");
                        Action<string> shot=(name)=>{Thread.Sleep(250);if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,name+".png"));};
                        Func<bool> side=()=>ExpandedNav(w);
                        Action<int> click=(id)=>Send(GetDlgItem(w,id),0xf5,0,0);
                        Thread.Sleep(1250);
                        Capture(w,image);
                        size(1160,750);
                        Wait(side,"sidebar");
                        shot("wide");
                        click(101);
                        Wait(()=>SearchText(edit)=="is:hung","not responding shortcut");
                        shot("filter");
                        click(100);
                        Wait(()=>SearchText(edit)==""&&Count(list)>0,"clear filter from sidebar");
                        click(99);
                        Wait(()=>!side(),"collapse navigation");
                        click(99);
                        Wait(side,"expand navigation");
                        click(104);
                        Wait(()=>Caption(w).EndsWith("App history"),"open history from sidebar");
                        size(770,530);
                        Send(w,0x111,98,0);
                        Wait(()=>IsWindowVisible(list)&&!side(),"narrow restore");
                        Post(edit,0x100,0x75,0);
                        Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"F6 menu");
                        Check(GetMenuState(ProcessMenu(w),101,0)!=uint.MaxValue,"missing narrow filter shortcut");
                        Post(w,0x1f,0,0);
                        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"close F6 menu");
                        shot("compact");
                        size(1070,710);
                        string filter="pid:"+child.Id;
                        SetText(edit,12,0,filter);
                        Wait(()=>Count(list)==1,"one lock fixture");
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0 && IsWindowVisible(GetDlgItem(w,113)),"inspect threads action");
                        shot("selected");
                        PostContext(list,0x7b,list,-1);
                        Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"process pin menu");
                        Check((GetMenuState(ProcessMenu(w),114,0)&3)==0,"pin action missing");
                        Post(w,0x1f,0,0);
                        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"dismiss pin menu");
                        Send(w,0x111,114,0);
                        click(100);
                        Wait(()=>Count(list)>1&&Selected(list)==0,"pin stays first when clearing search");
                        shot("pinned");
                        click(102);
                        Wait(()=>Count(list)==1&&Selected(list)==0&&SearchText(edit)=="is:pinned","pinned page");
                        shot("pins");
                        Send(w,0x111,114,0);
                        Wait(()=>Count(list)==0&&Selected(list)<0,"unpin in filtered view");
                        SetText(edit,12,0,filter);
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0,"reselect pin fixture");
                        Send(w,0x111,114,0);
                        click(113);
                        Func<bool> inspecting=()=>Caption(w).EndsWith("Threads and waits")&&!IsWindowVisible(list);
                        Wait(inspecting,"inspect threads");
                        Thread.Sleep(550);
                        shot("threads");
                        size(770,530);
                        SwitchTheme(w);
                        Post(back,0x100,0x20,0);
                        shot("waiting");
                        Post(w,0x112,0xf020,0);
                        Wait(()=>IsIconic(w),"minimize threads");
                        Post(w,0x112,0xf120,0);
                        Wait(()=>!IsIconic(w)&&inspecting(),"resume threads");
                        Thread.Sleep(450);
                        child.StandardInput.WriteLine("release");child.StandardInput.Flush();
                        Check(child.StandardOutput.ReadLine()=="released","release test mutex");
                        Options(w,85,'r');
                        Thread.Sleep(550);
                        shot("released");
                        Send(w,0x111,33,0);
                        Wait(()=>!side()&&SearchText(edit)==filter&&Selected(list)==0,"return from inspection");
                        size(1100,710);
                        SetText(edit,12,0,"");
                        Wait(()=>side()&&Count(list)>1,"restored navigation");
                        shot("light");
                        Send(w,0x111,113,0);
                        Send(w,0x111,33,0);
                        Thread.Sleep(400);
                        Check(IsWindowVisible(list)&&side(),"late reply after closing");
                        click(102);
                        Wait(()=>Count(list)==1,"pin survived minimize and inspector");
                        child.StandardInput.WriteLine("exit");child.StandardInput.Flush();
                        Check(child.WaitForExit(3000),"exit pinned process");
                        Wait(()=>Count(list)==0&&Selected(list)<0,"drop exited pin");
                        click(105);
                        SetText(edit,12,0,"is:pinned "+filter);
                        Wait(()=>Count(list)==1,"pin at last sighting");
                        Console.WriteLine("Navigation, pinning, exit tracking, compact menu, filter, wait inspector, refresh and return passed.");
                    }
                }finally{
                    child.StandardInput.Close();
                    child.WaitForExit(3000);
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestUsers(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        string marker="sample task \u03a9";
        var args="child --title \""+marker+"\" --mode preview";
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture,args){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true})){
                try{
                    using(var app=new Meter()){
                        app.Open(exe);
                        var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                        int dpi=(int)GetDpiForWindow(w);
                        string filter="pid:"+child.Id;
                        SetText(edit,12,0,filter);
                        Wait(()=>Count(list)==1,"one fixture for Users");
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0,"selected fixture for Users");
                        Options(w,95,'r');
                        Wait(()=>Caption(w).EndsWith("Users")&&!IsWindowVisible(list),"open Users");
                        Thread.Sleep(1250);
                        Capture(w,image);
                        Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize Users");
                        SwitchTheme(w);
                        Post(back,0x100,0x74,0);
                        Thread.Sleep(400);
                        Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                        Post(back,0x100,27,0);
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)==filter&&Selected(list)==0,"restore selection from Users");
                        Send(w,0x111,95,0);
                        Wait(()=>Caption(w).EndsWith("Users"),"reopen Users");
                        Post(back,0x100,0x23,0);
                        Post(back,0x100,13,0);
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)=="session:0"&&Count(list)>0,"open service session");
                        SetText(edit,12,0,filter);
                        Wait(()=>Count(list)==1,"find fixture again");
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0,"select command fixture");
                        Post(w,0x111,91,0);
                        Wait(()=>Caption(w).EndsWith("File information"),"file details");
                        Check(GetDlgItem(w,94)==IntPtr.Zero,"command line visible before reveal");
                        int point=((74*dpi/96)<<16)|(528*dpi/96);
                        Send(w,0x201,1,point);
                        Func<bool> ready=()=>{
                            var box=GetDlgItem(w,94);
                            if(box==IntPtr.Zero)return false;
                            var value=new System.Text.StringBuilder(4096);
                            ReadText(box,0xd,value.Capacity,value);
                            return value.ToString().EndsWith(args);
                        };
                        Wait(ready,"quoted Unicode command line");
                        Check((GetWindowStyle(GetDlgItem(w,94),-16)&0x800)!=0,"read-only command detail");
                        SwitchTheme(w);
                        Thread.Sleep(150);
                        if(!String.IsNullOrEmpty(image))Capture(w,image.Replace(".users.",".command."));
                        Post(w,0x112,0xf020,0);
                        Wait(()=>IsIconic(w)&&GetDlgItem(w,94)==IntPtr.Zero,"hide command line on minimize");
                        Post(w,0x112,0xf120,0);
                        Wait(()=>!IsIconic(w)&&IsWindowVisible(back),"restore File information");
                        Options(w,93,'m');
                        Wait(ready,"second command reveal");
                        Send(w,0x111,85,0);
                        Check(GetDlgItem(w,94)==IntPtr.Zero,"refresh dropped command line");
                        Send(w,0x111,93,0);
                        Send(w,0x111,33,0);
                        Thread.Sleep(350);
                        Check(GetDlgItem(w,94)==IntPtr.Zero&&IsWindowVisible(list)&&SearchText(edit)==filter,"late command reply");
                        Send(w,0x111,95,0);
                        Wait(()=>Caption(w).EndsWith("Users"),"reopen for top process");
                        Thread.Sleep(500);
                        // Find the working-set link from the bottom of the current
                        // page, keeping the clicks clear of the row chevrons.
                        Rectangle area;GetClientRect(w,out area);
                        int size=Math.Max(1,(area.Height-316*dpi/96)/((58*dpi+48)/96));
                        for(int n=size;n>=1&&!IsWindowVisible(list);n--){
                            int y=(200*dpi+48)/96+n*((58*dpi+48)/96);
                            Send(w,0x201,1,(y<<16)|(area.Width*3/4));
                        }
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)==""&&Selected(list)>=0&&Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1,"working set leader in Tree");
                        Console.WriteLine("PASS Users, session drill-down, top process, selection, resize, command reveal, minimize, refresh and late replies");
                    }
                }finally{
                    child.StandardInput.Close();
                    if(!child.WaitForExit(3000))child.Kill();
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestResponsiveness(string exe,string fixture,string image,int inspectPid){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true})){
                try{
                    Action<string> expect=(state)=>{
                        var ack=child.StandardOutput.ReadLineAsync();
                        Check(ack.Wait(5000)&&ack.Result==state,"fixture "+state);
                    };
                    expect("ready");
                    using(var app=new Meter()){
                        app.Open(exe);
                        var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                        string filter="pid:"+child.Id;
                        SetText(edit,12,0,filter);
                        Wait(()=>Count(list)==1,"one process");
                        Send(w,0x111,22,0);
                        Thread.Sleep(1250);
                        Check(Post(GetDlgItem(w,36),0xf5,0,0),"post filter button");
                        IntPtr filters=IntPtr.Zero;
                        Wait(()=>(filters=ProcessMenu(w))!=IntPtr.Zero,"open filters");
                        AwaitPopup(w,filters,"Not responding filter menu");
                        Check(Post(w,0x102,'n',1),"post Not responding accelerator");
                        Wait(()=>SearchText(edit)=="is:hung","Not responding preset");
                        SetText(edit,12,0,filter+" is:hung");
                        Wait(()=>Count(list)==0,"responsive application");
                        child.StandardInput.WriteLine("stall");
                        expect("blocked");
                        var timer=Stopwatch.StartNew();
                        while(Count(list)!=1 && timer.ElapsedMilliseconds<15000) Thread.Sleep(100);
                        Check(Count(list)==1,"Windows did not flag the stalled window");
                        Console.WriteLine("Detected the stalled fixture in {0} ms",timer.ElapsedMilliseconds);
                        SetText(edit,12,0,filter);
                        Thread.Sleep(200);
                        Capture(w,image);
                        Send(w,0x111,20,0);
                        SetText(edit,12,0,filter+" is:hung");
                        Wait(()=>Count(list)==1,"filtered List");
                        Thread.Sleep(1200);
                        Check(Count(list)==1,"status persisted after refresh");
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0 && IsWindowVisible(GetDlgItem(w,113)),"inspect unresponsive process");
                        Send(GetDlgItem(w,113),0xf5,0,0);
                        Wait(()=>Caption(w).EndsWith("Threads and waits"),"unresponsive thread panel");
                        Thread.Sleep(650);
                        if(!String.IsNullOrEmpty(image))Capture(w,image.Replace(".hung.",".hung.threads."));
                        Post(GetDlgItem(w,33),0x100,27,0);
                        Wait(()=>IsWindowVisible(list)&&SearchText(edit)==filter+" is:hung","restore hung process filter");
                        child.StandardInput.WriteLine("recover");
                        expect("recovered");
                        Wait(()=>Count(list)==0,"recovery did not clear status");
                        SetText(edit,12,0,filter);
                        Wait(()=>Count(list)==1,"recovered app still running");
                        Console.WriteLine("Apps, filtered List, and automatic recovery passed.");
                        // Read-only second capture for a signed test host.
                        if(!String.IsNullOrEmpty(image)){
                            SetText(edit,12,0,"pid:"+inspectPid);
                            Wait(()=>Count(list)==1,"one script host");
                            Post(edit,0x100,0x28,0);
                            Wait(()=>Selected(list)==0,"select script host");
                            Post(w,0x111,91,0);
                            Wait(()=>IsWindowVisible(GetDlgItem(w,33))&&!IsWindowVisible(list),"host file information");
                            Wait(()=>{Thread.Sleep(100);return (Options(w,17)&3)==0;},"host signature");
                            Capture(w,image.Replace(".hung.",".signature."));
                        }
                    }
                }finally{
                    child.StandardInput.Close();
                    if(!child.WaitForExit(3000))child.Kill();
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    [DllImport("dwmapi")] static extern int DwmFlush();
    static void CheckFileLayout(IntPtr w,int dpi) {
        // Compare the entire live content area with an explicit repaint.
        // Exclude the native Back/More controls and their hover states.
        using(var live=Painted(w)){
            Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x101),"redraw file information");
            using(var full=Painted(w)){
                Check(live.Size==full.Size,"file panel changed size");
                int differences=0;
                for(int y=50*dpi/96;y<live.Height;y+=2){
                    for(int x=0;x<live.Width;x+=2){
                        if(live.GetPixel(x,y)!=full.GetPixel(x,y))differences++;
                    }
                }
                Check(differences==0,"file panel differs from redraw by "+differences+" sampled pixels");
                // The footer is specific to this view and must actually fit.
                int ink=0;
                var bg=full.GetPixel(4,full.Height-4);
                for(int y=full.Height-32*dpi/96;y<full.Height-9*dpi/96;y++){
                    for(int x=24*dpi/96;x<full.Width-20*dpi/96;x+=2){
                        if(full.GetPixel(x,y)!=bg)ink++;
                    }
                }
                Check(ink>100,"file verification footer missing");
            }
        }
    }
    static IntPtr CsvField(IntPtr parent,string prefix){
        for(IntPtr e=IntPtr.Zero;(e=FindWindowEx(parent,e,"Edit",null))!=IntPtr.Zero;){
            if(SearchText(e).StartsWith(prefix))return e;
        }
        for(IntPtr child=IntPtr.Zero;(child=FindWindowEx(parent,child,null,null))!=IntPtr.Zero;){
            var field=CsvField(child,prefix);
            if(field!=IntPtr.Zero)return field;
        }
        return IntPtr.Zero;
    }
    public static void TestExport(string exe,string fixture,string folder,string image){
        using(var child=Process.Start(new ProcessStartInfo(fixture,"leaf"){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
        }))
        using(var app=new Meter()){
            try{
                Check(child.StandardOutput.ReadLine()=="ready","export fixture");
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                string query="pid:"+child.Id;
                SetText(edit,12,0,"empty_export_test_12345");
                Check(Count(list)==0&&(Options(w,127)&3)!=0,"export disabled when empty");
                SetText(edit,12,0,query);
                Wait(()=>Count(list)==1,"one process to export");
                if(!String.IsNullOrEmpty(image)){
                    Check(Post(GetDlgItem(w,12),0xf5,0,0),"open export menu");
                    Wait(()=>ProcessMenu(w)!=IntPtr.Zero&&(GetMenuState(ProcessMenu(w),127,0)&3)==0,"export action in More");
                    Thread.Sleep(180);
                    using(var popup=Painted(MenuWindow(w)))popup.Save(image,System.Drawing.Imaging.ImageFormat.Png);
                    Post(w,0x1f,0,0);
                    Wait(()=>ProcessMenu(w)==IntPtr.Zero,"dismiss export menu");
                }
                Func<string,IntPtr> choose=label=>{
                    Check((Options(w,127,'p')&3)==0,"export enabled");
                    IntPtr d=IntPtr.Zero,field=IntPtr.Zero;
                    Wait(()=>{
                        d=OpenDialog(app.Id);
                        if(d==IntPtr.Zero||!Caption(d).StartsWith("Export "+label))return false;
                        field=CsvField(d,"Pulse "+label);
                        return field!=IntPtr.Zero;
                    },"CSV Save dialog "+label);
                    Check(!IsWindowEnabled(w)&&Caption(d).EndsWith("1 row"),"frozen row count in Save dialog");
                    return field;
                };
                Func<IntPtr,string,string[]> save=(field,label)=>{
                    var path=System.IO.Path.Combine(folder,label+" "+(char)0x3a9);
                    Check(!System.IO.File.Exists(path+".csv"),"fresh file required");
                    SetText(field,12,0,path);
                    Check(SearchText(field)==path,"explicit test destination");
                    Post(OpenDialog(app.Id),0x111,1,0);
                    Wait(()=>IsWindowEnabled(w)&&System.IO.File.Exists(path+".csv"),"completed Unicode CSV "+label);
                    byte[] data=System.IO.File.ReadAllBytes(path+".csv");
                    Check(data.Length>3&&data[0]==239&&data[1]==187&&data[2]==191,"UTF-8 BOM");
                    var lines=System.IO.File.ReadAllLines(path+".csv");
                    Check(lines.Length==2&&lines[1].StartsWith("\"'+Pulse,Sample.exe\","+child.Id+","),"one quoted, guarded fixture row");
                    return lines;
                };
                choose("Processes");
                Post(OpenDialog(app.Id),0x111,2,0);
                Wait(()=>IsWindowEnabled(w)&&OpenDialog(app.Id)==IntPtr.Zero,"cancel export");
                Check(System.IO.Directory.GetFiles(folder,"*.csv").Length==0,"cancel wrote CSV");
                SetRate(w,3);
                Send(w,0x111,54,0);
                var liveField=choose("Processes");
                SetText(edit,12,0,"pid:"+app.Id);
                Wait(()=>SearchText(edit)=="pid:"+app.Id&&Count(list)==1,"filter changed while picker open");
                string[] live=save(liveField,"live");
                Check(live[0]=="Process name,PID,CPU (%),Working set (bytes),Read I/O (bytes/s),Write I/O (bytes/s)","wrong live columns: "+live[0]);
                SetText(edit,12,0,query);
                SetRate(w,1);
                Wait(()=>Count(list)==1,"restore fixture search");
                Send(w,0x111,57,0);
                var memory=save(choose("Processes"),"memory");
                Check(memory[0]=="Process name,PID,Working set (bytes),Working set change (bytes),Private commit (bytes),Private commit change (bytes)","memory preset order: "+memory[0]);
                child.StandardInput.Close();
                Check(child.WaitForExit(3000),"finish fixture");
                Wait(()=>Count(list)==0,"record fixture exit");
                Send(w,0x111,39,0);
                Wait(()=>ActivePage(w,105),"recent exits");
                SetText(edit,12,0,query);
                Wait(()=>Count(list)==1,"match exit by PID");
                var exit=save(choose("Recent exits"),"exit");
                Check(exit[0]=="Process name,PID,Last seen (s ago),Working set (bytes),Last CPU (%),Peak CPU (%)","wrong exit columns: "+exit[0]);
                Check(System.IO.Directory.GetFiles(folder,"*.tmp").Length==0,"temporary file remained");
                Console.WriteLine("CSV passed | empty menu disabled | Cancel | Manual I/O columns | memory column order | frozen filter | Unicode path | quoted formula prefix | Recent exits | no temporary files");
            }finally{
                if(!child.HasExited)child.StandardInput.Close();
                child.WaitForExit(3000);
            }
        }
    }
    public static void TestIdentity(string exe,string first,string second,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            Func<string,Process> launch=path=>Process.Start(new ProcessStartInfo(path){
                UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true
            });
            using(var a=launch(first))
            using(var b=launch(second))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                    int dpi=(int)GetDpiForWindow(w);
                    Action<string> shot=label=>{
                        if(String.IsNullOrEmpty(image))return;
                        Thread.Sleep(180);
                        Capture(w,label==""?image:System.IO.Path.ChangeExtension(image,label+".png"));
                    };
                    Action<string,int> search=(q,n)=>{
                        var t=Stopwatch.StartNew();
                        SetText(edit,12,0,q);
                        Wait(()=>Count(list)==n,"expected "+n+" matches for "+q+", got "+Count(list));
                        Console.WriteLine("{0} -> {1} in {2} ms",q,n,t.ElapsedMilliseconds);
                    };
                    Action<string> check=path=>{
                        Post(edit,0x100,0x28,1);
                        Wait(()=>Selected(list)==0,"select search match");
                        if(!IsWindowVisible(GetDlgItem(w,14)))Inspect(w);
                        Wait(()=>String.Equals(SearchText(GetDlgItem(w,18)),path,StringComparison.OrdinalIgnoreCase),"verified path for "+path);
                    };
                    search("exe:StudioHost.exe",2);
                    Post(GetDlgItem(w,36),0xf5,0,0);
                    IntPtr m=IntPtr.Zero;
                    Wait(()=>(m=ProcessMenu(w))!=IntPtr.Zero,"open filter menu");
                    IntPtr sub=ContainingMenu(m,1200);
                    Check(sub!=IntPtr.Zero&&sub!=m&&GetMenuItemCount(sub)==3,"file search submenu");
                    AwaitPopup(w,m,"filter menu");
                    Check(Post(w,0x102,'f',1),"post file search accelerator");
                    AwaitPopup(w,sub,"open file search submenu");
                    Check(Post(w,0x102,'c',1),"post company accelerator");
                    Wait(()=>MenuClosed(w)&&SearchText(edit)=="company:"&&Count(list)==0,"company prefix");
                    search("company:ORCHID works",1);check(first);shot("");
                    SetRate(w,1);
                    CheckDetailCards(w);
                    search("company:Maple Works",1);check(second);
                    search("desc:Orchid Media",1);check(first);
                    search(@"path:maple studio\studiohost.exe",1);check(second);
                    SwitchTheme(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize Details");
                    shot("small");
                    CheckDetailCards(w);
                    SetText(edit,12,0,"company:Orchid Works");
                    SetText(edit,12,0,"desc:Maple Media");
                    search("pid:"+a.Id,1);check(first);
                    Thread.Sleep(280);
                    Check(Count(list)==1&&SearchText(edit)=="pid:"+a.Id,"late result changed selection");
                    SetRate(w,3);
                    search("company:Maple Works",1);check(second);
                    Send(GetDlgItem(w,22),0xf5,0,0);
                    Wait(()=>Count(list)==2,"one group and matching member only");
                    Send(GetDlgItem(w,20),0xf5,0,0);
                    search("path:StudioHost.exe",2);
                    b.StandardInput.Close();
                    Check(b.WaitForExit(3000),"worker exit");
                    Post(edit,0x100,0x74,1);
                    Wait(()=>Count(list)==1,"exited process still matched");
                    check(first);
                    SetRate(w,1);
                    SetText(edit,12,0,"company:Microsoft Corporation");
                    Wait(()=>Count(list)>2,"Microsoft file metadata");
                    Thread.Sleep(350);
                    Post(edit,0x100,0x28,1);
                    Wait(()=>Selected(list)==0&&IsWindowEnabled(GetDlgItem(w,17)),"system file selected");
                    if(seconds>0){
                        Send(w,6,1,0);
                        SetRate(w,0);
                        Thread.Sleep(1500);
                        app.Begin();
                        Thread.Sleep(seconds*1000);
                        app.End("Auto with company filter and Details");
                        Check(Count(list)>2 && SearchText(edit)=="company:Microsoft Corporation","filter lost after automatic samples");
                    }
                    shot("system");
                    Console.WriteLine("File search passed | same name | company | description | path | rapid editing | Manual | Apps | exit");
                }finally{
                    if(!a.HasExited)a.StandardInput.Close();
                    if(!b.HasExited)b.StandardInput.Close();
                    a.WaitForExit(3000);b.WaitForExit(3000);
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestMenus(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture,"root"){
                UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
            }))
            using(var app=new Meter()){
                try{
                    Check(child.StandardOutput.ReadLine().Split(' ').Length==2,"fixture descendants");
                    app.Open(exe);
                    var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                    var query="pid:"+child.Id;
                    Action select=()=>{
                        SetText(edit,12,0,query);
                        Wait(()=>Count(list)==1,"filtered parent");
                        Post(edit,0x100,0x28,1);
                        Wait(()=>Selected(list)==0,"parent selected");
                    };
                    Func<IntPtr> open=()=>{
                        Wait(()=>MenuClosed(w),"previous menu is still tracking");
                        Check(PostContext(list,0x7b,list,-1),"post process popup");
                        IntPtr m=IntPtr.Zero;
                        Wait(()=>(m=ProcessMenu(w))!=IntPtr.Zero,"process popup");
                        AwaitPopup(w,m,"process popup tracking");
                        return m;
                    };
                    Action cancel=()=>{
                        Post(w,0x1f,0,0);
                        Wait(()=>MenuClosed(w),"dismiss popup tree");
                    };
                    Action<string> shot=label=>{
                        if(String.IsNullOrEmpty(image))return;
                        Thread.Sleep(180);
                        using(var b=Painted(MenuWindow(w)))b.Save(System.IO.Path.ChangeExtension(image,label+".png"),System.Drawing.Imaging.ImageFormat.Png);
                    };
                    Action<IntPtr,char,uint> branch=(m,key,id)=>{
                        var expected=ContainingMenu(m,id);
                        Check(expected!=IntPtr.Zero&&expected!=m,"nested command "+id);
                        AwaitPopup(w,m,"root menu for branch "+key);
                        Check(Post(w,0x102,key,1),"post branch "+key);
                        AwaitPopup(w,expected,"open branch "+key);
                    };
                    select();
                    var menu=open();
                    Check(GetMenuItemCount(menu)==13,"ten root actions plus three separators");
                    foreach(uint id in new uint[]{14,114,128,37,38,16,126})Check(ContainingMenu(menu,id)==menu,"missing root command "+id);
                    shot("process");
                    foreach(var pair in new[]{Tuple.Create('i',34u,"inspect"),Tuple.Create('f',91u,"files"),Tuple.Create('m',84u,"manage")}){
                        branch(menu,pair.Item1,pair.Item2);
                        shot(pair.Item3);
                        Post(w,0x100,27,1);
                        Wait(()=>ProcessMenu(w)==menu,"Escape returns to parent");
                    }
                    branch(menu,'i',71);
                    SetText(edit,12,0,"pulse_menu_no_match_9983");
                    Check(Count(list)==0,"deselect during submenu");
                    Post(w,0x102,'n',1);
                    Wait(()=>MenuClosed(w),"nested dismissal after changed selection");
                    Send(w,0,0,0);
                    Check(IsWindowVisible(list)&&!IsWindowVisible(GetDlgItem(w,33)),"nested action followed a different selection");
                    select();
                    Check(Post(GetDlgItem(w,12),0xf5,0,0),"post More menu");
                    Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"More");
                    shot("more");
                    branch(menu,'g',39);
                    shot("pages");
                    Post(w,0x102,'x',1);
                    Wait(()=>ActivePage(w,105),"Go to Recent exits");
                    Post(w,0x100,27,1);
                    Wait(()=>IsWindowVisible(list)&&ActivePage(w,100)&&SearchText(edit)==query&&Selected(list)==0,"restore selection from Recent exits");
                    if((Options(w,29)&3)==0){
                        SwitchTheme(w);
                        menu=open();shot("light");
                        branch(menu,'f',91);shot("light-files");
                        cancel();
                    }
                    ChooseRowCommand(w,list,91,'f');
                    Wait(()=>!IsWindowVisible(list)&&Caption(w).Contains("File information"),"File information via submenu");
                    Post(w,0x100,27,1);
                    Wait(()=>IsWindowVisible(list)&&Selected(list)==0,"return from file information");
                    Check(!child.HasExited,"fixture must remain running");
                    Console.WriteLine("Menus passed | 10 top-level actions | Inspect, File and copy, Manage, Go to | Escape | stale selection canceled | theme | File information | Recent exits");
                }finally{
                    if(!child.HasExited)child.StandardInput.Close();
                    child.WaitForExit(3000);
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestFamily(string exe,string fixture,string image,int seconds,bool auto){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var root=Process.Start(new ProcessStartInfo(fixture){
                UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
            }))
            using(var app=new Meter()){
                try{
                    Check(root.StandardOutput.ReadLine()=="ready","nested family ready");
                    app.Open(exe);
                    var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                    var query="pid:"+root.Id;
                    int dpi=(int)GetDpiForWindow(w);
                    Action select=()=>{
                        Send(w,0x111,20,0);
                        SetText(edit,12,0,query);
                        Wait(()=>Count(list)==1,"filtered to parent");
                        Post(edit,0x100,0x28,1);
                        Wait(()=>Selected(list)==0,"select parent");
                    };
                    Action<int> expect=count=>Wait(()=>!IsWindowVisible(list)&&Caption(w).Contains("Family usage")&&Caption(w).Contains("PID "+root.Id+" ")&&Caption(w).EndsWith(count+" processes"),"family count "+count);
                    if(auto){Send(w,6,1,0);SetRate(w,0);}
                    select();
                    ChooseRowCommand(w,list,128,'y');
                    expect(3);
                    Check(ActivePage(w,100),"family sidebar, no Back");
                    root.StandardInput.WriteLine("add");
                    Check(root.StandardOutput.ReadLine()=="added","new child");
                    Post(w,0x100,0x74,1);
                    expect(4);
                    Thread.Sleep(2250);
                    if(seconds>0){
                        app.Begin();Thread.Sleep(seconds*1000);app.End("Family usage (4 members, "+(auto?"Auto":"fixed 1 s")+", parent-only source filter)");
                    }
                    Capture(w,image);
                    if(ExpandedNav(w)){
                        Post(w,0x100,0x75,1);
                        Wait(()=>!ExpandedNav(w)&&ActivePage(w,100),"collapse sidebar in family");
                        Post(w,0x100,0x75,1);
                        Wait(()=>ExpandedNav(w)&&ActivePage(w,100),"expand sidebar in family");
                    }
                    Rectangle client;GetClientRect(w,out client);
                    int rail=(ExpandedNav(w)?174:56)*dpi/96;
                    int click=(142*dpi/96<<16)|(rail+(client.Width-rail)*5/8);
                    Send(w,0x201,1,click);Send(w,0x202,0,click);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"minimum family size");
                    Thread.Sleep(130);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"compact.png"));
                    if((Options(w,29)&3)==0)SwitchTheme(w);
                    Thread.Sleep(180);
                    expect(4);
                    Check(!ExpandedNav(w)&&ActivePage(w,100),"collapsed family sidebar");
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    Post(w,0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Count(list)==1&&Selected(list)==0&&SearchText(edit)==query,"restore filtered parent");
                    ChooseRowCommand(w,list,128,'y');
                    expect(4);
                    Post(w,0x100,0x27,1);
                    Post(w,0x100,0x23,1);
                    Post(w,0x100,13,1);
                    Wait(()=>IsWindowVisible(list)&&SearchText(edit)==""&&Selected(list)>=0&&Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1,"member to Tree");
                    select();
                    SetRate(w,3);
                    ChooseRowCommand(w,list,128,'y');
                    expect(4);
                    root.StandardInput.Close();
                    Check(root.WaitForExit(5500),"fixture shutdown");
                    Post(w,0x100,0x74,1);
                    Wait(()=>Caption(w).EndsWith("Unavailable"),"detect root exit");
                    Post(w,0x100,13,1);
                    Send(w,0,0,0);
                    Check(!IsWindowVisible(list),"stale member jump");
                    Post(w,0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Count(list)==0&&SearchText(edit)==query&&Send(GetDlgItem(w,19),0x147,0,0).ToInt32()==3,"return to Manual after exit");
                    SetRate(w,1);
                    SetText(edit,12,0,"pid:"+app.Id);
                    Wait(()=>Count(list)==1,"select Pulse after exit");
                    Post(edit,0x100,0x28,1);
                    Wait(()=>Selected(list)==0,"self selection");
                    ChooseRowCommand(w,list,128,'y');
                    Wait(()=>Caption(w).Contains("Family usage"),"self monitoring");
                    GetClientRect(w,out client);
                    int close=(75*dpi/96<<16)|(client.Width-50*dpi/96);
                    Send(w,0x201,1,close);Send(w,0x202,0,close);
                    Wait(()=>IsWindowVisible(list)&&Count(list)==1&&Selected(list)==0,"Close restores process selection");
                    ChooseRowCommand(w,list,128,'y');
                    Wait(()=>Caption(w).Contains("Family usage"),"reopen family");
                    Send(w,0x111,105,0);
                    Wait(()=>ActivePage(w,105)&&IsWindowVisible(list),"navigate directly to Recent exits");
                    Console.WriteLine("Family usage passed | persistent sidebar | root-only filter | grandchild | live 3 to 4 | rank by card | themes and minimum width | selection restore | jump to Tree | root exit | Manual restore");
                }finally{
                    if(!root.HasExited)root.StandardInput.Close();
                    root.WaitForExit(6000);
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestEndTree(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        Func<string,Process> start=role=>Process.Start(new ProcessStartInfo(fixture,role){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
        });
        try{
            using(var sibling=start("leaf"))
            using(var root=start("root"))
            using(var app=new Meter()){
                var members=new System.Collections.Generic.List<Process>{root};
                try{
                    Check(sibling.StandardOutput.ReadLine()=="ready","separate fixture");
                    foreach(string pid in root.StandardOutput.ReadLine().Split(' '))members.Add(Process.GetProcessById(int.Parse(pid)));
                    Check(members.Count==3,"root, child and grandchild");
                    app.Open(exe);
                    var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                    var query="pid:"+root.Id;
                    Action select=()=>{
                        SetText(edit,12,0,query);
                        Wait(()=>Count(list)==1,"filtered root only");
                        Post(edit,0x100,0x28,1);
                        Wait(()=>Selected(list)==0,"select root");
                    };
                    Func<IntPtr> review=()=>{
                        ChooseRowCommand(w,list,126,'c');
                        IntPtr d=IntPtr.Zero;
                        Wait(()=>(d=OpenDialog(app.Id))!=IntPtr.Zero&&GetDlgItem(d,223)!=IntPtr.Zero,"tree preview");
                        Check(!IsWindowEnabled(w)&&Caption(d).StartsWith("End process tree"),"modal tree owner");
                        Check((Send(d,0x400,0,0).ToInt32()&65535)==2,"Cancel must be default");
                        Check((GetWindowStyle(GetDlgItem(d,223),-16)&0x800)!=0,"read-only tree");
                        var buf=new System.Text.StringBuilder(4096);
                        ReadText(GetDlgItem(d,223),0xd,buf.Capacity,buf);
                        string preview=buf.ToString();
                        var ids=System.Text.RegularExpressions.Regex.Matches(preview,@"PID (\d+)    PulseTreeFixture\.exe");
                        Check(ids.Count==members.Count&&preview.Split('\n').Length==members.Count,"unexpected preview size: "+preview);
                        foreach(var p in members){
                            Check(!p.HasExited&&String.Equals(p.MainModule.FileName,fixture,StringComparison.OrdinalIgnoreCase),"fixture path mismatch");
                            Check(preview.Contains("PID "+p.Id+"    PulseTreeFixture.exe"),"refusing unverified preview");
                        }
                        Check(preview.Contains("Parent "+members[1].Id)&&!preview.Contains("PID "+sibling.Id+" "),"wrong process relationships");
                        return d;
                    };
                    Action<IntPtr,int> click=(d,id)=>{
                        Check(Post(GetDlgItem(d,id),0xf5,0,0),"dialog button");
                        Wait(()=>IsWindowEnabled(w)&&OpenDialog(app.Id)==IntPtr.Zero,"dialog dismissal");
                    };
                    select();
                    var dialog=review();
                    DwmFlush();Capture(dialog,image);
                    click(dialog,2);
                    Check(members.TrueForAll(p=>!p.HasExited),"Cancel changed fixture");
                    if(!String.IsNullOrEmpty(image)&&(Options(w,29)&3)==0){
                        SwitchTheme(w);
                        dialog=review();
                        DwmFlush();Capture(dialog,System.IO.Path.ChangeExtension(image,"alternate.png"));
                        click(dialog,2);
                    }
                    dialog=review();
                    SetText(edit,12,0,"pulse_no_match_tree_fixture");
                    Wait(()=>Count(list)==0,"clear selection during review");
                    click(dialog,225);
                    select();
                    Wait(()=>IsWindowEnabled(GetDlgItem(w,113)),"action worker idle after deselection");
                    Check(members.TrueForAll(p=>!p.HasExited),"lost selection should cancel approval");
                    // Freeze the table so only the worker's final check can see a new child.
                    SetRate(w,3);
                    dialog=review();
                    root.StandardInput.WriteLine("add");
                    members.Add(Process.GetProcessById(int.Parse(root.StandardOutput.ReadLine())));
                    click(dialog,225);
                    // The Threads button is disabled for the duration of a pending action.
                    Send(w,0,0,0);
                    Wait(()=>IsWindowEnabled(GetDlgItem(w,113)),"tree preflight completion");
                    Check(members.TrueForAll(p=>!p.HasExited),"changed tree should have aborted");
                    SetText(edit,12,0,"pid:"+members[3].Id);
                    Check(Count(list)==0,"Manual table updated during tree preflight");
                    Post(edit,0x100,0x74,1);
                    Wait(()=>Count(list)==1,"refresh family membership");
                    select();
                    dialog=review();
                    click(dialog,225);
                    foreach(var p in members)Check(p.WaitForExit(4500),"verified fixture still alive "+p.Id);
                    Check(!sibling.HasExited,"unrelated same-name process affected");
                    SetRate(w,1);
                    Wait(()=>Count(list)==0,"root remains after live refresh");
                    Console.WriteLine("End tree passed | root-only filter | nested preview | Cancel default | lost selection canceled | new child aborted operation | four reviewed fixture processes exited | same-name sibling survived");
                }finally{
                    if(!root.HasExited)root.StandardInput.Close();
                    sibling.StandardInput.Close();
                    foreach(var p in members){p.WaitForExit(3000);if(p!=root)p.Dispose();}
                    sibling.WaitForExit(3000);
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestSecurity(string exe,string image,int host){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                int dpi=(int)GetDpiForWindow(w);
                Action<int> inspect=pid=>{
                    SetText(edit,12,0,"pid:"+pid);
                    Wait(()=>Count(list)==1,"one process for File information");
                    Post(edit,0x100,0x28,1);
                    Wait(()=>Selected(list)==0,"select inspector target");
                    Post(w,0x111,91,0);
                    Wait(()=>Caption(w).EndsWith("File information"),"file inspector");
                    Wait(()=>{Thread.Sleep(65);return (Options(w,17)&3)==0;},"metadata ready");
                    Check((Options(w,123)&8)!=0&&(Options(w,124)&8)==0,"initial details tab");
                };
                Action securityReady=()=>{
                    Wait(()=>{Thread.Sleep(75);return (Options(w,125)&3)==0;},"SHA-256 ready");
                    Check((Options(w,124)&8)!=0,"Security tab not checked");
                    Wait(()=>!GetUpdateRect(w,IntPtr.Zero,false),"security paint");
                    DwmFlush();
                };
                Action leave=()=>{
                    Send(w,0x111,33,0);
                    Wait(()=>IsWindowVisible(list),"return to table");
                };
                inspect(app.Id);
                Send(w,0x201,1,((76*dpi/96)<<16)|(312*dpi/96));
                securityReady();
                Capture(w,image);
                Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize Security");
                Wait(()=>!GetUpdateRect(w,IntPtr.Zero,false),"narrow security paint");
                DwmFlush();CheckFileLayout(w,dpi);
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Wait(()=>!GetUpdateRect(w,IntPtr.Zero,false),"theme security paint");
                DwmFlush();CheckFileLayout(w,dpi);
                if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                Options(w,93,'m');
                Wait(()=>GetDlgItem(w,94)!=IntPtr.Zero,"command line tab");
                Options(w,124,'u');
                Wait(()=>GetDlgItem(w,94)==IntPtr.Zero,"command line edit still visible");
                securityReady();
                for(int n=0;n<5;n++){
                    Send(w,0x111,85,0);
                    Send(w,0x111,123,0);
                    Send(w,0x111,124,0);
                }
                securityReady();
                Send(w,0x111,85,0);
                leave();
                inspect(host);
                Options(w,124,'u');
                securityReady();
                CheckFileLayout(w,dpi);
                if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"host.png"));
                leave();
                Check(SearchText(edit)=="pid:"+host&&Selected(list)==0,"process selection after Security");
                Console.WriteLine("Security passed | details, hash readiness, tabs, theme, minimum size, refresh, superseded requests, process switch");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestActivity(string exe,string fixture,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true})){
                try{
                    Console.WriteLine("Fixture graphics: "+child.StandardOutput.ReadLine());
                    using(var app=new Meter()){
                        app.Open(exe);
                        var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                        int dpi=(int)GetDpiForWindow(w);
                        string filter="pid:"+child.Id;
                        Action select=()=>{
                            SetText(edit,12,0,filter);
                            Wait(()=>Count(list)==1,"one fixture");
                            Post(edit,0x100,0x28,0);
                            Wait(()=>Selected(list)==0,"select fixture");
                        };
                        Action<char> menu=(key)=>{
                            // A long GPU inspection pauses the list sampler. Wait for
                            // Pulse to validate a new sample before opening a popup.
                            Wait(()=>IsWindowEnabled(GetDlgItem(w,113)),"fresh fixture actions before "+key);
                            Check(Count(list)==1&&Selected(list)==0&&SearchText(edit)==filter&&!child.HasExited,"fixture selection");
                            PostContext(list,0x7b,list,-1);
                            Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"open process menu");
                            ChooseItem(w,ProcessMenu(w),key=='f'?91u:key=='g'?87u:key=='r'?89u:88u,key);
                            Wait(()=>ProcessMenu(w)==IntPtr.Zero,"process menu dismissal");
                        };
                        Action leave=()=>{
                            Post(back,0x100,27,0);
                            Wait(()=>IsWindowVisible(list)&&Selected(list)==0&&SearchText(edit)==filter,"restore fixture");
                        };
                        Action<bool> suspend=(yes)=>{
                            menu('u');
                            ConfirmFixture(w,app.Id,child.Id,yes);
                            Thread.Sleep(260);
                        };
                        Func<System.Threading.Tasks.Task<string>> ping=()=>{
                            child.StandardInput.WriteLine("ping");child.StandardInput.Flush();
                            return child.StandardOutput.ReadLineAsync();
                        };
                        select();
                        menu('f');
                        Wait(()=>IsWindowVisible(back)&&!IsWindowVisible(list),"file information");
                        Wait(()=>{Thread.Sleep(65);return (Options(w,17)&3)==0;},"version data");
                        var shot=String.IsNullOrEmpty(image)?null:image.Replace(".activity.",".fileinfo.");
                        Capture(w,shot);
                        Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize metadata");
                        CheckFileLayout(w,dpi);
                        SwitchTheme(w);
                        Wait(()=>!GetUpdateRect(w,IntPtr.Zero,false),"pending theme paint");
                        CheckFileLayout(w,dpi);
                        // PrintWindow can return the compositor's previous frame.
                        DwmFlush();
                        Capture(w,System.IO.Path.ChangeExtension(shot,"small.png"));
                        Post(back,0x100,0x74,0);
                        leave();
                        menu('g');
                        Wait(()=>IsWindowVisible(back)&&!IsWindowVisible(list),"process GPU panel");
                        Check(SetWindowPos(w,IntPtr.Zero,0,0,980*dpi/96,700*dpi/96,0x16),"resize GPU activity");
                        SwitchTheme(w);
                        Thread.Sleep(2350);
                        if(seconds>0){app.Begin();Thread.Sleep(seconds*1000);app.End("Process GPU");}
                        child.StandardInput.WriteLine("draw");child.StandardInput.Flush();
                        var drawn=child.StandardOutput.ReadLineAsync();
                        Thread.Sleep(3900);
                        Capture(w,image);
                        Check(drawn.Wait(5000)&&drawn.Result=="awake","GPU fixture work");
                        Post(back,0x100,0x74,0);
                        leave();
                        suspend(false);
                        Check(ping().Wait(2000),"cancel suspended fixture");
                        suspend(true);
                        var reply=ping();
                        Check(!reply.Wait(350),"fixture did not stop");
                        Capture(w,String.IsNullOrEmpty(image)?null:image.Replace(".activity.",".suspended."));
                        menu('r');
                        Check(reply.Wait(3000)&&reply.Result=="awake","resume from row");
                        suspend(true);
                        reply=ping();
                        Check(!reply.Wait(350),"fixture did not stop again");
                        SetText(edit,12,0,"pulse_no_match_45678");
                        Wait(()=>Count(list)==0,"hide suspended fixture");
                        Options(w,90,'e');
                        Check(reply.Wait(3000),"resume all while filtered");
                        select();
                        suspend(true);
                        reply=ping();
                        Check(!reply.Wait(350),"fixture did not stop before exit");
                        Post(w,0x10,0,0);
                        Check(reply.Wait(3000),"closing Pulse did not release suspension");
                    }
                    // Ensure the kernel also releases our suspension if Pulse
                    // cannot run its normal shutdown path. Only stop our Meter.
                    using(var crash=new Meter()){
                        crash.Open(exe);
                        var w=crash.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                        SetText(edit,12,0,"pid:"+child.Id);
                        Wait(()=>Count(list)==1,"one fixture for recovery");
                        Post(edit,0x100,0x28,0);
                        Wait(()=>Selected(list)==0,"recovery fixture selection");
                        Post(w,0x111,88,0);
                        ConfirmFixture(w,crash.Id,child.Id,true);
                        Thread.Sleep(260);
                        child.StandardInput.WriteLine("ping");child.StandardInput.Flush();
                        var reply=child.StandardOutput.ReadLineAsync();
                        Check(!reply.Wait(350),"fixture did not stop before forced exit");
                        crash.StopTestInstance();
                        Check(reply.Wait(3000)&&reply.Result=="awake","forced exit left fixture suspended");
                    }
                    Console.WriteLine("PASS file information, GPU activity, cancellation, suspend, resume, filtered resume all and release on normal and forced exit");
                }finally{
                    child.StandardInput.Close();
                    if(!child.WaitForExit(3000)){child.Kill();child.WaitForExit();}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestMemoryView(string exe,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe,true,false,null,false,true);
                var w=app.Window;var list=GetDlgItem(w,11);var back=GetDlgItem(w,33);
                int dpi=(int)GetDpiForWindow(w);
                Action<string> shot=label=>{
                    Thread.Sleep(150);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,label+".png"));
                };
                Func<bool> memory=()=>(Options(w,2110)&8)!=0;
                Check(memory(),"direct Memory view");
                Thread.Sleep(260);
                int initial=GridPixels(w);
                var timer=Stopwatch.StartNew();
                Wait(()=>{Thread.Sleep(80);return GridPixels(w)!=initial;},"no memory chart update");
                long tick=timer.ElapsedMilliseconds;
                Check(tick>1050,"unexpected one-second Memory polling");
                Thread.Sleep(240);
                initial=GridPixels(w);
                timer.Restart();
                Check(Post(back,0x100,0x74,1),"refresh Memory");
                Wait(()=>{Thread.Sleep(25);return GridPixels(w)!=initial;},"no immediate Memory refresh");
                Check(timer.ElapsedMilliseconds<1300,"F5 waited for a periodic tick");
                Console.WriteLine("First graph change {0} ms after initial check, F5 to graph {1} ms",tick,timer.ElapsedMilliseconds);
                if(seconds>0){
                    app.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End("Memory");
                }
                shot("direct");
                Check(SetWindowPos(w,IntPtr.Zero,0,0,485*dpi/96,340*dpi/96,0x16),"minimum Memory layout");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                shot("small");
                if(!String.IsNullOrEmpty(image)){
                    Check(Post(GetDlgItem(w,12),0xf5,0,0),"open Memory menu");
                    Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"Memory options");
                    Thread.Sleep(160);
                    using(var b=Painted(MenuWindow(w)))b.Save(System.IO.Path.ChangeExtension(image,"menu.png"),System.Drawing.Imaging.ImageFormat.Png);
                    Post(w,0x1f,0,0);
                    Wait(()=>ProcessMenu(w)==IntPtr.Zero,"close Memory options");
                }
                Rectangle r;Check(GetClientRect(w,out r),"monitor client");
                Send(w,0x201,1,((73*dpi/96)<<16)|(r.Width-80*dpi/96));
                Check(!memory(),"overview link");
                shot("overview");
                Send(w,0x201,1,((145*dpi/96)<<16)|(r.Width*3/4));
                Check(memory(),"Memory chart click");
                Post(w,0x112,0xf020,0);
                Wait(()=>IsIconic(w),"minimize Memory");
                Post(w,0x112,0xf120,0);
                Wait(()=>!IsIconic(w)&&IsWindowVisible(back),"restore Memory");
                Post(back,0x100,0x74,0);
                Options(w,47,'p');
                Check((Options(w,47)&8)!=0&&!memory(),"switch to logical processors");
                Options(w,2110,'u');
                Check(memory()&&(Options(w,47)&8)==0,"return from logical processors");
                Options(w,92,'n');
                Check((Options(w,92)&8)!=0&&!memory(),"switch to throughput");
                Options(w,2110,'u');
                Check(memory()&&(Options(w,92)&8)==0,"return from throughput");
                Check(Count(list)==0,"process enumeration during direct monitor");
                Post(back,0x100,27,0);
                Wait(()=>IsWindowVisible(list)&&Count(list)>0,"restore process table");
                var edit=GetDlgItem(w,10);
                string filter="pid:"+app.Id;
                SetText(edit,12,0,filter);
                Wait(()=>Count(list)==1,"filtered list");
                Post(edit,0x100,0x28,1);
                Wait(()=>Selected(list)==0,"select Pulse");
                Options(w,2110,'u');
                Wait(()=>!IsWindowVisible(list)&&ActivePage(w,106),"Memory via Go to");
                Check(memory(),"Memory on Performance page");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Thread.Sleep(String.IsNullOrEmpty(image)?1200:5200);shot("page");
                Send(GetDlgItem(w,106),0xf5,0,0);
                Check(!memory()&&ActivePage(w,106),"sidebar returns to overview");
                GetClientRect(w,out r);
                Send(w,0x201,1,((145*dpi/96)<<16)|(r.Width-100*dpi/96));
                Check(memory(),"full Memory chart click");
                Send(GetDlgItem(w,99),0xf5,0,0);
                Check(ActivePage(w,106)&&memory(),"collapsed Memory navigation");
                shot("collapsed");
                Post(w,0x100,27,0);
                Wait(()=>IsWindowVisible(list)&&Count(list)==1&&Selected(list)==0&&SearchText(edit)==filter,"restore filter and selection");
                Console.WriteLine("PASS Memory, direct startup, live graph, minimum layout, themes, minimize, charts, sidebar, menu, filter and selection");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    static int TrafficStatus(IntPtr w,int dpi) {
        using(var b=Painted(w)){
            int hash=17;
            for(int y=10*dpi/96;y<37*dpi/96;y++)
                for(int x=b.Width-137*dpi/96;x<b.Width-72*dpi/96;x++)
                    hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
            return hash;
        }
    }
    public static void TestThroughput(string exe,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe,true,false,null,true);
                var w=app.Window;var list=GetDlgItem(w,11);var back=GetDlgItem(w,33);
                int dpi=(int)GetDpiForWindow(w);
                Check((Options(w,92)&8)!=0,"throughput mode");
                int initial=GridPixels(w);
                Wait(()=>{Thread.Sleep(120);return GridPixels(w)!=initial;},"no disk or network update");
                Thread.Sleep(2100);
                if(seconds>0){
                    app.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End("Disk and network");
                }
                Capture(w,image);
                Action<string> shot=label=>{
                    Thread.Sleep(150);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,label+".png"));
                };
                Rectangle box;Check(GetClientRect(w,out box),"throughput client");
                int live=TrafficStatus(w,dpi);
                int step=(box.Height-126*dpi/96)/2;
                int x=box.Width-32*dpi/96-(box.Width-250*dpi/96)/4;
                Send(w,0x201,1,((95*dpi/96+step/2)<<16)|x);
                Wait(()=>TrafficStatus(w,dpi)!=live,"inspect disk time");
                Thread.Sleep(1150);
                Check(TrafficStatus(w,dpi)!=live,"inspection survives sampling");
                shot("marker");
                string previousPick="initial disk click";
                Func<IntPtr> picker=()=>{
                    IntPtr popup=IntPtr.Zero;
                    Wait(()=>(popup=ProcessMenu(w))!=IntPtr.Zero&&State(popup,2121)!=uint.MaxValue,"device menu after "+previousPick);
                    return popup;
                };
                Action<char> pick=key=>{
                    Post(w,0x102,key,1);
                    Wait(()=>MenuClosed(w),"choose device or metric");
                    previousPick="choosing "+key;
                    Send(w,0,0,0);
                };
                Send(w,0x201,1,((107*dpi/96)<<16)|(248*dpi/96));
                var diskMenu=picker();
                bool diskPresent=State(diskMenu,2130)!=uint.MaxValue;
                bool multiple=State(diskMenu,2131)!=uint.MaxValue;
                bool operations=(State(diskMenu,2125)&3)==0;
                Check(State(diskMenu,2126)!=uint.MaxValue&&(State(diskMenu,2126)&8)==0,"response time menu entry");
                bool response;
                Check(State(diskMenu,2127)!=uint.MaxValue&&(State(diskMenu,2127)&8)==0,"active time menu entry");
                Check(State(diskMenu,2125)!=uint.MaxValue&&(State(diskMenu,2121)&8)!=0&&(State(diskMenu,2122)&8)!=0,"default physical disk and byte view");
                if(!String.IsNullOrEmpty(image)){
                    Thread.Sleep(180);
                    using(var b=Painted(MenuWindow(w)))b.Save(System.IO.Path.ChangeExtension(image,"disk-menu.png"),System.Drawing.Imaging.ImageFormat.Png);
                }
                pick(diskPresent?'1':'a');
                Post(back,0x100,0x44,1);
                diskMenu=picker();
                Check((State(diskMenu,diskPresent?2130u:2121u)&8)!=0,"disk shortcut and device choice");
                pick(operations?'o':'b');
                Check(TrafficStatus(w,dpi)!=live,"disk picker preserves chart marker");
                shot("disk");
                Post(back,0x100,0x44,1);
                response=(State(picker(),2126)&3)==0;
                if(response){
                    int stamp=TrafficStatus(w,dpi);
                    pick('r');
                    shot("response");
                    Check(TrafficStatus(w,dpi)==stamp,"response time preserves pinned instant");
                    Post(back,0x100,0x44,1);
                    diskMenu=picker();
                    Check(State(diskMenu,2126)!=uint.MaxValue&&(State(diskMenu,2126)&8)!=0&&(State(diskMenu,2125)&8)==0&&(State(diskMenu,2122)&8)==0,"exclusive response mode");
                }
                if((State(picker(),2127)&3)==0){
                    pick('t');
                    shot("activity");
                    Check(TrafficStatus(w,dpi)!=live,"active time preserves pinned mode");
                    Post(back,0x100,0x44,1);
                    diskMenu=picker();
                    Check((State(diskMenu,2127)&11)==8&&(State(diskMenu,2126)&8)==0&&(State(diskMenu,2125)&8)==0&&(State(diskMenu,2122)&8)==0,"exclusive active time mode");
                }
                pick(operations?'o':'b');
                var diskPoint=new Point(x,step/2+95*dpi/96);
                Check(ClientToScreen(w,ref diskPoint)&&PostContext(w,0x7b,w,(diskPoint.X&65535)|(diskPoint.Y<<16)),"disk chart context");
                Check((State(picker(),operations?2125u:2122u)&8)!=0,"selected disk rate mode");
                if(multiple){
                    pick('2');
                    shot("second-disk");
                    Post(back,0x100,0x44,1);
                    Check((State(picker(),2131)&8)!=0,"second physical disk");
                    pick('1');
                }else{pick(diskPresent?'1':'a');}
                Send(w,0x201,1,((step+107*dpi/96)<<16)|(248*dpi/96));
                var popupMenu=picker();
                Check((State(popupMenu,2121)&8)!=0&&(State(popupMenu,2122)&8)!=0,"default aggregate and byte units");
                bool hardware=State(popupMenu,2130)!=uint.MaxValue;
                if(!String.IsNullOrEmpty(image)){
                    Thread.Sleep(180);
                    using(var b=Painted(MenuWindow(w)))b.Save(System.IO.Path.ChangeExtension(image,"adapter-menu.png"),System.Drawing.Imaging.ImageFormat.Png);
                }
                pick(hardware?'1':'a');
                Post(back,0x100,0x41,1);
                popupMenu=picker();
                Check((State(popupMenu,hardware?2130u:2121u)&8)!=0,"selection through adapter picker");
                pick('i');
                Check(TrafficStatus(w,dpi)!=live,"network settings preserve chart marker");
                shot("adapter");
                var where=new Point(x,step*3/2+95*dpi/96);
                Check(ClientToScreen(w,ref where)&&PostContext(w,0x7b,w,(where.X&65535)|(where.Y<<16)),"network chart context");
                Check((State(picker(),2123)&8)!=0,"network bits selected");
                Post(w,0x1f,0,0);
                Wait(()=>ProcessMenu(w)==IntPtr.Zero,"dismiss network menu");
                Send(w,0x201,1,((24*dpi/96)<<16)|(box.Width-93*dpi/96));
                Wait(()=>TrafficStatus(w,dpi)==live,"live link");
                Post(back,0x100,0x26,1);
                Wait(()=>TrafficStatus(w,dpi)!=live,"inspect earlier sample");
                Post(back,0x100,0x28,1);
                Post(back,0x100,0x23,1);
                Wait(()=>TrafficStatus(w,dpi)==live,"End restores live");
                Post(back,0x100,0x32,1);
                Wait(()=>TrafficStatus(w,dpi)!=live,"jump to write peak");
                Check(SetWindowPos(w,IntPtr.Zero,0,0,485*dpi/96,340*dpi/96,0x16),"resize throughput");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Thread.Sleep(140);
                shot("small-marker");
                int pinned=TrafficStatus(w,dpi);
                Post(back,0x100,0x23,1);
                Wait(()=>TrafficStatus(w,dpi)!=pinned,"unpin at minimum size");
                shot("small");
                Post(back,0x100,0x44,1);
                Check((State(picker(),operations?2125u:2122u)&8)!=0,"disk mode at minimum size");
                pick('a');
                Post(back,0x100,0x44,1);
                Check((State(picker(),2121)&8)!=0,"restore all disks");
                if((State(picker(),2126)&3)==0){
                    pick('r');
                    shot("small-response");
                    Post(back,0x100,0x44,1);
                    Check((State(picker(),2126)&11)==8,"all disks response at minimum size");
                }
                if((State(picker(),2127)&3)==0){
                    pick('t');
                    shot("small-activity");
                    Post(back,0x100,0x44,1);
                    Check((State(picker(),2127)&11)==8,"all disks active time at minimum size");
                }
                pick('b');
                Post(back,0x100,0x41,1);
                picker();pick('a');
                Post(back,0x100,0x41,1);
                Check((State(picker(),2121)&8)!=0,"aggregate restored at minimum size");
                pick('b');
                Rectangle r;Check(GetClientRect(w,out r),"monitor client");
                Send(w,0x201,1,(((95*dpi/96+(r.Height-126*dpi/96)/4-3*dpi/96))<<16)|(66*dpi/96));
                Wait(()=>TrafficStatus(w,dpi)==pinned,"jump to read peak from legend");
                Action<int> nav=(offset)=>Send(w,0x201,1,((73*dpi/96)<<16)|(r.Width-offset*dpi/96));
                nav(80);
                Check((Options(w,92)&8)==0,"overview link");
                nav(215);
                Check((Options(w,92)&8)!=0,"throughput link");
                Post(w,0x112,0xf020,0);
                Wait(()=>IsIconic(w),"minimize throughput");
                Post(w,0x112,0xf120,0);
                Wait(()=>!IsIconic(w)&&IsWindowVisible(back),"restore throughput");
                Post(back,0x100,0x74,0);
                Options(w,47,'p');
                Check((Options(w,47)&8)!=0&&(Options(w,92)&8)==0,"switch to logical processors");
                Options(w,92,'n');
                Check((Options(w,47)&8)==0&&(Options(w,92)&8)!=0,"return from logical processors");
                Check(Count(list)==0,"process enumeration during direct throughput");
                Post(back,0x100,27,0);
                Wait(()=>IsWindowVisible(list)&&Count(list)>0,"restore process table");
                Options(w,92,'n');
                // Menu dismissal can precede command dispatch and WM_SIZE.
                Wait(()=>!IsWindowVisible(list)&&ActivePage(w,108),"open throughput from table");
                Check((Options(w,92)&8)!=0,"throughput mode after opening from table");
                Thread.Sleep(6500);
                shot("page");
                live=TrafficStatus(w,dpi);
                Post(w,0x100,0x31,1);
                Wait(()=>TrafficStatus(w,dpi)!=live,"inspect inline disk peak");
                shot("page-marker");
                Post(w,0x100,0x41,1);
                popupMenu=picker();
                hardware=State(popupMenu,2130)!=uint.MaxValue;
                pick(hardware?'1':'a');
                Post(w,0x100,0x41,1);
                picker();pick('i');
                shot("page-adapter");
                Post(w,0x100,0x44,1);
                diskMenu=picker();
                diskPresent=State(diskMenu,2130)!=uint.MaxValue;
                pick(diskPresent?'1':'a');
                Post(w,0x100,0x44,1);
                operations=(State(picker(),2125)&3)==0;
                pick(operations?'o':'b');
                shot("page-disk");
                Post(w,0x100,0x44,1);
                response=(State(picker(),2126)&3)==0;
                pick(response?'r':(operations?'o':'b'));
                if(response)shot("page-response");
                Post(w,0x100,0x44,1);
                bool activity=(State(picker(),2127)&3)==0;
                if(activity){
                    pick('t');
                    Post(w,0x100,0x44,1);
                    picker();pick('a');
                    Post(w,0x100,0x23,1);
                    Wait(()=>TrafficStatus(w,dpi)==live,"live active time");
                    Post(w,0x100,0x31,1);
                    Wait(()=>TrafficStatus(w,dpi)!=live,"jump to busiest interval");
                    shot("page-activity");
                    Post(w,0x100,0x44,1);
                    picker();pick(diskPresent?'1':'a');
                    shot("page-drive");
                }else{pick(response?'r':(operations?'o':'b'));}
                Post(w,0x100,0x74,1);
                Wait(()=>TrafficStatus(w,dpi)==live,"F5 clears inspection and recovers live rates");
                Post(w,0x100,0x41,1);
                popupMenu=picker();
                Check((State(popupMenu,2123)&8)!=0&&(State(popupMenu,hardware?2130u:2121u)&8)!=0,"F5 preserves adapter and units");
                pick('a');
                Post(w,0x100,0x44,1);
                diskMenu=picker();
                Check((State(diskMenu,activity?2127u:(response?2126u:(operations?2125u:2122u)))&11)==8&&(State(diskMenu,diskPresent?2130u:2121u)&8)!=0,"F5 preserves disk and rate mode");
                pick('a');
                Console.WriteLine("PASS disk picker, right click, D, aggregate restore and F5. Physical disk = "+diskPresent+", second disk = "+multiple+", IOPS = "+operations+", response time = "+response+", active time = "+activity);
                Console.WriteLine("PASS adapter picker, right click, keyboard, units, aggregate restore, F5. Live hardware adapter selected = "+hardware);
                Console.WriteLine("PASS throughput, shared marker, live link, stepping, peaks, End, F5, themes, resize, minimize, CPU charts, return and sidebar navigation");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Policy {public uint version,control,state;}
    [DllImport("kernel32")]
    static extern bool GetProcessInformation(IntPtr process,int cls,ref Policy policy,int size);
    static bool Eco(Process process){
        var p=new Policy{version=1};
        Check(GetProcessInformation(process.Handle,4,ref p,12),"power throttling query");
        return (p.control&p.state&1)!=0;
    }
    public static void TestPerformance(string exe,string fixture,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture,"child"){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true}))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                    var query="pid:"+child.Id;
                    SetText(edit,12,0,query);
                    Wait(()=>Count(list)==1,"one scheduling fixture");
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select fixture");
                    PostContext(list,0x7b,list,-1);
                    Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"process menu");
                    ChooseItem(w,ProcessMenu(w),84,'s');
                    Wait(()=>IsWindowVisible(back)&&!IsWindowVisible(list)&&ProcessMenu(w)==IntPtr.Zero,"open CPU scheduling");
                    int dpi=(int)GetDpiForWindow(w);
                    Rectangle r;Check(GetClientRect(w,out r),"initial bounds");
                    var priority=child.PriorityClass;var mask=child.ProcessorAffinity;
                    var target=priority==ProcessPriorityClass.BelowNormal?ProcessPriorityClass.Normal:ProcessPriorityClass.BelowNormal;
                    Thread.Sleep(350);
                    Post(back,0x100,target==ProcessPriorityClass.Normal?0x33:0x32,0);
                    Post(back,0x100,0x2e,0);
                    Post(back,0x100,0x20,0);
                    Thread.Sleep(120);
                    var shot=String.IsNullOrEmpty(image)?null:image.Replace(".gpu.",".scheduling.");
                    Capture(w,shot);
                    SwitchTheme(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize scheduling");
                    Check(GetClientRect(w,out r),"panel bounds");
                    Action<int> click=(offset)=>Send(w,0x201,1,((r.Height-40*dpi/96)<<16)|(r.Width-offset*dpi/96));
                    click(80);
                    Thread.Sleep(120);
                    Capture(w,System.IO.Path.ChangeExtension(shot,"small.png"));
                    child.Refresh();
                    Check(child.PriorityClass==priority && child.ProcessorAffinity==mask,"staged changes applied prematurely");
                    click(220);
                    Wait(()=>{child.Refresh();return child.PriorityClass==target;},"apply priority");
                    long bits=mask.ToInt64();
                    if(Environment.ProcessorCount<=64)Check(child.ProcessorAffinity.ToInt64()==(bits & -bits),"apply affinity");
                    var affinity=child.ProcessorAffinity;
                    Thread.Sleep(200);
                    Post(back,0x100,0x45,0);
                    Thread.Sleep(100);
                    click(80);
                    child.Refresh();
                    Check(child.PriorityClass==target&&!Eco(child),"efficiency changed before apply");
                    Capture(w,String.IsNullOrEmpty(image)?null:image.Replace(".gpu.",".efficiency."));
                    click(80); // Edit cancels the pending confirmation.
                    Post(back,0x100,0x74,0);
                    Thread.Sleep(200);
                    child.Refresh();
                    Check(child.PriorityClass==target&&!Eco(child),"cancelled efficiency review");
                    Send(w,0x201,1,((75*dpi/96)<<16)|(r.Width-211*dpi/96));
                    click(80);click(220);
                    Wait(()=>{child.Refresh();return child.PriorityClass==ProcessPriorityClass.Idle&&Eco(child);},"enable efficiency");
                    Thread.Sleep(170);
                    Post(back,0x100,0x45,0);
                    Thread.Sleep(100);
                    click(80);click(220);
                    Wait(()=>{child.Refresh();return child.PriorityClass==ProcessPriorityClass.Normal&&!Eco(child);},"return power to Windows");
                    Check(child.ProcessorAffinity==affinity,"efficiency changed affinity");
                    Post(back,0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Selected(list)==0&&SearchText(edit)==query,"restore after scheduling");
                    SetText(edit,12,0,"");
                    Wait(()=>Count(list)>1,"restore all rows");
                    Options(w,83,'g');
                    Wait(()=>ActivePage(w,109)&&!IsWindowVisible(list),"open GPU");
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,1000*dpi/96,700*dpi/96,0x16),"resize GPU");
                    SwitchTheme(w);
                    Thread.Sleep(2200);
                    if(seconds>0){app.Begin();Thread.Sleep(seconds*1000);app.End("GPU panel");}
                    Capture(w,image);
                    Options(w,86,'p');
                    SwitchTheme(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"shrink GPU");
                    Post(w,0x100,0x22,0);
                    Thread.Sleep(150);
                    Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    Post(w,0x100,0x20,0);
                    Post(w,0x112,0xf020,0);
                    Wait(()=>IsIconic(w),"minimize GPU");
                    Post(w,0x112,0xf120,0);
                    Wait(()=>!IsIconic(w)&&ActivePage(w,109),"restore GPU");
                    Post(w,0x100,0x74,0);
                    Post(w,0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Count(list)>1,"restore after GPU");
                    Console.WriteLine("PASS GPU panel, resize, themes, scheduling review, efficiency on/off, apply and return");
                }finally{
                    child.StandardInput.Close();
                    if(!child.WaitForExit(3000)){child.Kill();child.WaitForExit();}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestCatalog(string exe,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                var original="pid:"+app.Id;
                SetText(edit,12,0,original);
                Wait(()=>Count(list)==1,"one process");
                Post(edit,0x100,0x28,0);
                Wait(()=>Selected(list)==0,"select current process");
                Options(w,76,'v');
                Wait(()=>!IsWindowVisible(list)&&ActivePage(w,111)&&IsWindowVisible(edit)&&SearchText(edit)=="","open Services");
                Func<bool> hasEntry=()=>{Thread.Sleep(65);return (Options(w,80)&3)==0;};
                Wait(hasEntry,"no services returned");
                Capture(w,image);
                if(seconds>0){
                    app.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End("Services");
                }
                SetText(edit,12,0,"pid:0");
                Check(!hasEntry(),"invalid host PID");
                Post(edit,0x100,27,0);
                Wait(()=>SearchText(edit)==""&&ActivePage(w,111),"clear catalog search");
                Options(w,79,'p');
                int dpi=(int)GetDpiForWindow(w);
                Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize services");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Post(edit,0x100,0x22,0);
                Thread.Sleep(150);
                Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                Send(w,0x111,78,0);
                Post(w,0x112,0xf020,0);
                Wait(()=>IsIconic(w),"minimize services");
                Post(w,0x112,0xf120,0);
                Wait(()=>!IsIconic(w)&&ActivePage(w,111),"restore services");
                Post(w,0x100,27,0);
                Wait(()=>IsWindowVisible(list)&&Selected(list)==0&&SearchText(edit)==original,"restore live filter and selection");
                Options(w,75,'a');
                Wait(()=>ActivePage(w,110)&&IsWindowVisible(edit)&&!IsWindowVisible(list),"open Startup apps");
                Check((Options(w,77)&3)==0,"Windows Startup settings link");
                SetText(edit,12,0,"SecurityHealth");
                Thread.Sleep(400);
                Capture(w,System.IO.Path.ChangeExtension(image,"startup.png"));
                SetText(edit,12,0,"pulse_fixture_no_such_entry_647865");
                Check(!hasEntry(),"startup filter");
                Send(w,0x111,78,0);
                Post(w,0x100,27,0);
                Post(w,0x100,27,0);
                Wait(()=>IsWindowVisible(list)&&Selected(list)==0&&SearchText(edit)==original,"return during startup reload");
                Thread.Sleep(1200);
                PostContext(list,0x7b,list,-1);
                Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"process services context menu");
                ChooseItem(w,ProcessMenu(w),82,'v');
                Wait(()=>!IsWindowVisible(list)&&SearchText(edit)==original,"process services filter");
                Thread.Sleep(200);
                Check(!hasEntry(),"test app should host no services");
                SetText(edit,12,0,"RpcSs");
                Wait(hasEntry,"running service lookup");
                Check((Options(w,81)&3)==0,"service host action disabled");
                Send(w,0x111,81,0);
                Thread.Sleep(450);
                if(!IsWindowVisible(list))Capture(w,System.IO.Path.ChangeExtension(image,"jump.png"));
                Wait(()=>IsWindowVisible(list)&&Selected(list)>=0&&SearchText(edit)==""&&Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1,"service host jump to Tree");
                Console.WriteLine("Services, search, pause, resize, Startup apps, process-to-services filter, verified process jump and selection restoration passed.");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestNetwork(string exe,string fixture,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture,"network"){
                UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
            }))
            using(var app=new Meter()){
                try{
                    Check(child.StandardOutput.ReadLine()=="ready","open test sockets");
                    app.Open(exe);
                    var w=app.Window;
                    var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                    Check((Options(w,75)&3)==0,"Startup apps entry");
                    string query="pid:"+child.Id;
                    SetText(edit,12,0,query);
                    Wait(()=>Count(list)==1,"one network fixture");
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select network fixture");
                    PostContext(list,0x7b,list,-1);
                    Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"open process menu");
                    ChooseItem(w,ProcessMenu(w),71,'n');
                    Wait(()=>IsWindowVisible(back)&&!IsWindowVisible(list)&&ProcessMenu(w)==IntPtr.Zero,"network panel");
                    Func<bool> hasEndpoint=()=>{Thread.Sleep(85);return (Options(w,74)&3)==0;};
                    Wait(hasEndpoint,"network endpoints missing");
                    Capture(w,image);
                    if(seconds>0){
                        app.Begin();
                        Thread.Sleep(seconds*1000);
                        app.End("Network panel");
                    }
                    Options(w,72,'p');
                    Post(back,0x100,0x34,0);
                    Check(hasEndpoint(),"UDP filter");
                    child.StandardInput.WriteLine("drop");child.StandardInput.Flush();
                    Check(child.StandardOutput.ReadLine()=="dropped","drop socket");
                    Thread.Sleep(2600);
                    Check(hasEndpoint(),"paused view changed");
                    Post(back,0x100,0x74,0);
                    Wait(()=>!hasEndpoint(),"F5 did not clear closed endpoint");
                    child.StandardInput.WriteLine("add");child.StandardInput.Flush();
                    Check(child.StandardOutput.ReadLine()=="added","restore socket");
                    Post(back,0x100,0x20,0);
                    Wait(hasEndpoint,"resume network updates");
                    Post(back,0x100,0x31,0);
                    int dpi=(int)GetDpiForWindow(w);
                    if((Options(w,29)&3)==0)SwitchTheme(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize network view");
                    Post(back,0x100,0x23,0);
                    Thread.Sleep(150);
                    Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    Post(w,0x112,0xf020,0);
                    Wait(()=>IsIconic(w),"minimize network");
                    Post(w,0x112,0xf120,0);
                    Wait(()=>!IsIconic(w)&&IsWindowVisible(back),"restore network");
                    Post(back,0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Selected(list)==0&&SearchText(edit)==query,"restore selection and filter");
                    Thread.Sleep(1300);
                    Send(w,0x111,71,0);
                    Wait(()=>IsWindowVisible(back),"reopen network");
                    Wait(hasEndpoint,"reopen results");
                    child.StandardInput.Close();
                    Check(child.WaitForExit(3000),"network fixture exit");
                    Wait(()=>!hasEndpoint(),"discard exited network owner");
                    Send(back,0xf5,0,0);
                    Wait(()=>IsWindowVisible(list)&&Count(list)==0&&Selected(list)<0,"no stale network selection");
                    Console.WriteLine("Network menu, loopback sockets, pause, UDP filter, refresh, resume, resize, exit and restore passed.");
                }finally{
                    if(!child.HasExited){child.StandardInput.Close();if(!child.WaitForExit(3000))child.Kill();}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    static IntPtr OpenAlerts(IntPtr w){
        Check(Post(w,0x111,122,0),"open resource alerts");
        IntPtr m=IntPtr.Zero;
        Wait(()=>(m=ProcessMenu(w))!=IntPtr.Zero&&GetMenuState(m,2000,0)!=uint.MaxValue,"alerts popup");
        return m;
    }
    static void ChooseAlert(IntPtr w,char key){
        Check(Post(w,0x102,key,1),"choose alert option");
        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"dismiss alerts");
        Send(w,0,0,0);
    }
    public static void Alerts(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                int dpi=(int)GetDpiForWindow(w);
                Action refresh=()=>Check(Post(edit,0x100,0x74,1),"post F5");
                SetRate(w,3);
                Func<IntPtr> open=()=>OpenAlerts(w);
                Action<char> choose=key=>ChooseAlert(w,key);
                Action clickBell=()=>{
                    Rectangle client;
                    Check(GetClientRect(w,out client),"header bounds");
                    Func<int,int> px=v=>(v*dpi+48)/96;
                    int side=px(ExpandedNav(w)?174:56);
                    int card=Math.Min((client.Width-side-px(345))/2,px(278));
                    int x=client.Width-px(46)-2*card-px(41);
                    Send(w,0x201,1,(px(32)<<16)|x);
                    Send(w,0x202,0,(px(32)<<16)|x);
                };
                Check(Post(GetDlgItem(w,12),0xf5,0,0),"open More");
                IntPtr menu=IntPtr.Zero;
                Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero&&GetMenuState(menu,122,0)!=uint.MaxValue,"alerts in More");
                Post(w,0x102,'e',1);
                Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero&&GetMenuState(menu,2000,0)!=uint.MaxValue,"More to alerts");
                Check((GetMenuState(menu,2000,0)&3)!=0&&(GetMenuState(menu,2010,0)&8)!=0&&(GetMenuState(menu,2020,0)&8)!=0,"default limits");
                if(!String.IsNullOrEmpty(image)){
                    Thread.Sleep(180);
                    using(var popup=Painted(MenuWindow(w)))popup.Save(System.IO.Path.ChangeExtension(image,"menu.png"),System.Drawing.Imaging.ImageFormat.Png);
                }
                choose('6');
                using(var child=Process.Start(new ProcessStartInfo(fixture,"alert"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
                })){
                    try{
                        Check(child.StandardOutput.ReadLine()=="ready","alert fixture");
                        string query="pid:"+child.Id;
                        SetText(edit,12,0,query);
                        refresh();
                        Wait(()=>Count(list)==1,"initial sample");
                        SetText(edit,12,0,query+" is:alert");
                        Check(Count(list)==0,"small fixture exceeded RAM limit");
                        child.StandardInput.WriteLine("grow");
                        Check(child.StandardOutput.ReadLine()=="grown","grow fixture");
                        Thread.Sleep(1250);
                        Check(Count(list)==0,"manual alert triggered without refresh");
                        refresh();
                        Wait(()=>Count(list)==1,"RAM threshold did not trigger");
                        if(!String.IsNullOrEmpty(image))Capture(w,image);
                        menu=open();
                        Check((GetMenuState(menu,2021,0)&8)!=0,"64 MiB unchecked");
                        choose('m');
                        Check(Count(list)==0,"raising threshold did not refilter");
                        open();choose('6');
                        Check(Count(list)==1,"restoring threshold did not refilter");
                        SetText(edit,12,0,"mem>=64MiB");
                        int hits=Count(list);
                        SetText(edit,12,0,"");
                        int all=Count(list);
                        Check(hits>0&&hits<all,"invalid alert population");
                        foreach(int width in new[]{810,1000,1300}){
                            Check(SetWindowPos(w,IntPtr.Zero,0,0,width*dpi/96,630*dpi/96,0x16),"resize alerts");
                            clickBell();Check(Count(list)==hits,"bell filter at "+width);
                            clickBell();Check(Count(list)==all,"bell clear at "+width);
                        }
                        open();choose('s');
                        Check(Count(list)==hits,"show matches from menu");
                        open();choose('5');
                        menu=open();
                        Check((GetMenuState(menu,2012,0)&8)!=0&&(GetMenuState(menu,2021,0)&8)!=0,"independent CPU and RAM limits");
                        choose('c');
                        Check(Count(list)==hits,"disabling CPU changed RAM alerts");
                        open();choose('o');
                        Check(Count(list)==all,"disable all did not leave alert view");
                        SetText(edit,12,0,query+" is:alert");
                        Check(Count(list)==0,"disabled alert still matched");
                        open();choose('6');
                        Check(Count(list)==1,"reenable on compound filter");
                        child.StandardInput.Close();
                        Check(child.WaitForExit(3000),"alert fixture exit");
                        Check(Count(list)==1,"held alert lost before sampling");
                        SetRate(w,1);
                        Wait(()=>Count(list)==0,"alert survived exit on live refresh");
                        Console.WriteLine("Alerts passed | Manual and live | CPU + RAM | {0} RAM hits in {1} rows | 3 header widths | exit cleared",hits,all);
                    }finally{if(!child.HasExited){child.StandardInput.Close();child.WaitForExit(3000);}}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }

    [StructLayout(LayoutKind.Sequential)]
    struct TrayId { public int size; public IntPtr window; public uint id; public Guid guid; }
    [DllImport("shell32")] static extern int Shell_NotifyIconGetRect(ref TrayId icon,out Rectangle bounds);
    // NOTIFYICONDATAW for the x64 test host. Only the identity fields are
    // consumed by NIM_DELETE. The padding keeps the complete structure size.
    [StructLayout(LayoutKind.Sequential,Size=976)]
    struct TrayEntry { public int size; public IntPtr window; public uint id; }
    [DllImport("shell32",EntryPoint="Shell_NotifyIconW")] static extern bool NotifyIcon(uint op,ref TrayEntry entry);
    [DllImport("user32")] static extern uint GetGuiResources(IntPtr process,uint kind);
    static bool HasMeter(IntPtr w){
        var icon=new TrayId{size=Marshal.SizeOf(typeof(TrayId)),window=w,id=1};
        Rectangle bounds;
        return Shell_NotifyIconGetRect(ref icon,out bounds)>=0;
    }
    [DllImport("user32")] static extern bool ClientToScreen(IntPtr w,ref Point point);
    public static void Leaders(string exe,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                int dpi=(int)GetDpiForWindow(w);
                Action<string> shot=label=>{
                    if(String.IsNullOrEmpty(image))return;
                    Thread.Sleep(180);
                    using(var b=Painted(MenuWindow(w)))b.Save(System.IO.Path.ChangeExtension(image,label+".png"),System.Drawing.Imaging.ImageFormat.Png);
                };
                Func<IntPtr> popup=()=>{
                    IntPtr m=IntPtr.Zero;
                    Wait(()=>(m=ProcessMenu(w))!=IntPtr.Zero&&State(m,2101)!=uint.MaxValue,"Top processes heading");
                    return m;
                };
                Func<bool,IntPtr> open=useMemory=>{
                    Rectangle r;Check(GetClientRect(w,out r),"card bounds");
                    var pt=new Point(r.Width-(useMemory?90:305)*dpi/96,30*dpi/96);
                    Check(ClientToScreen(w,ref pt)&&PostContext(w,0x7b,w,(pt.X&65535)|(pt.Y<<16)),"open card menu");
                    return popup();
                };
                Action closed=()=>Wait(()=>ProcessMenu(w)==IntPtr.Zero,"menu dismissal");
                string filter="pulse_leaders_no_match";
                SetText(edit,12,0,filter);
                Wait(()=>Count(list)==0,"empty filtered list");
                Thread.Sleep(1550);
                Check((Options(w,2100)&3)==0,"More entry");
                Post(w,0x111,2100,0);
                popup();Post(w,0x1f,0,0);closed();
                Check(SearchText(edit)==filter&&Count(list)==0,"dismissal preserves filter");
                var cpu=open(false);
                Check((State(cpu,2103)&3)==0,"active CPU process");
                shot("cpu");
                ChooseItem(w,cpu,2102,'m');
                Wait(()=>ProcessMenu(w)!=cpu,"switch from CPU");
                var memory=popup();
                Check((State(memory,2107)&3)==0,"five working sets");
                Thread.Sleep(1300);
                ChooseItem(w,memory,2103,'1');closed();
                Wait(()=>SearchText(edit)==""&&Selected(list)>=0&&Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1,"leader revealed in Tree");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"narrow layout");
                SetText(edit,12,0,filter);
                Wait(()=>Count(list)==0,"empty filtered Tree");
                SetRate(w,3);
                Thread.Sleep(300);
                memory=open(true);
                Check((State(memory,2103)&3)==0,"fresh manual snapshot");
                shot("memory");
                Thread.Sleep(7650);
                ChooseItem(w,memory,2103,'1');closed();
                Send(w,0,0,0);
                Check(SearchText(edit)==filter&&Count(list)==0,"stale choice must not change view");
                memory=open(true);
                Check(State(memory,2103)!=uint.MaxValue&&(State(memory,2103)&3)!=0,"disabled stale rows");
                shot("stale");
                ChooseItem(w,memory,121,'r');closed();
                Wait(()=>{var menu=open(true);bool fresh=(State(menu,2103)&3)==0;Post(w,0x1f,0,0);closed();return fresh;},"fresh rows after refresh");
                Check(SearchText(edit)==filter&&Send(GetDlgItem(w,19),0x147,0,0).ToInt32()==3,"refresh preserves Manual and filter");
                Console.WriteLine("PASS Top processes, both cards, More entry, cancellation, switch, filtered Tree jump across a scan, narrow layout, expiry while open and manual refresh");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void Tray(string exe,int seconds,string image){
        using(var app=new Meter()){
            app.Open(exe);
            var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
            string filter="pid:"+app.Id;
            SetText(edit,12,0,filter);
            Wait(()=>Count(list)==1,"filtered tray fixture");
            Post(edit,0x100,0x28,1);
            Wait(()=>Selected(list)==0,"selected row");
            Action minimize=()=>Check(Post(w,0x112,0xf020,0),"minimize");
            Action hidden=()=>Wait(()=>IsIconic(w)&&!IsWindowVisible(w)&&HasMeter(w),"hidden window and registered tray meter");
            Action restored=()=>{
                Wait(()=>!IsIconic(w)&&IsWindowVisible(w)&&!HasMeter(w),"restored window and removed meter");
                Wait(()=>Count(list)==1&&Selected(list)==0&&SearchText(edit)==filter&&IsWindowEnabled(GetDlgItem(w,113)),"restored selection and fresh actions");
            };
            Action<int> notify=code=>Check(Post(w,0x8007,80|(80<<16),(1<<16)|code),"post icon event");
            Action openMenu=()=>{
                Wait(()=>MenuClosed(w),"previous tray popup still tracking");
                notify(0x7b);
                var m=IntPtr.Zero;
                Wait(()=>(m=ProcessMenu(w))!=IntPtr.Zero,"notification area menu");
                AwaitPopup(w,m,"tray menu tracking");
                Check(GetMenuItemCount(m)==3&&State(m,1)!=uint.MaxValue&&State(m,2)!=uint.MaxValue,"restore and exit commands");
            };
            Check((Options(w,129)&8)==0,"tray should be opt-in");
            minimize();
            Wait(()=>IsIconic(w),"ordinary minimize");
            Thread.Sleep(250);
            Check(IsWindowVisible(w)&&!HasMeter(w),"ordinary minimize unexpectedly hidden");
            Post(w,0x112,0xf120,0);restored();
            Options(w,129,'z');
            Check((Options(w,129)&8)!=0,"tray switch");
            if(!String.IsNullOrEmpty(image)){
                Post(GetDlgItem(w,12),0xf5,0,0);
                Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"open More for tray capture");
                Thread.Sleep(180);
                using(var b=Painted(MenuWindow(w)))b.Save(System.IO.Path.ChangeExtension(image,"options.png"),System.Drawing.Imaging.ImageFormat.Png);
                Post(w,0x1f,0,0);
                Wait(()=>ProcessMenu(w)==IntPtr.Zero,"dismiss More after capture");
            }
            minimize();hidden();
            Thread.Sleep(2200);
            using(var target=Process.GetProcessById(app.Id)){
                var gdi=GetGuiResources(target.Handle,0);var user=GetGuiResources(target.Handle,1);
                app.Begin();
                Thread.Sleep(seconds*1000);
                app.End("Tray meter",true);
                Check(HasMeter(w),"meter disappeared");
                var endGdi=GetGuiResources(target.Handle,0);var endUser=GetGuiResources(target.Handle,1);
                Check(endGdi<=gdi+2&&endUser<=user+2,"growing GDI or USER objects");
                Console.WriteLine("GDI {0} -> {1}, USER {2} -> {3}",gdi,endGdi,user,endUser);
                // Emulate loss of this fixture's notification entry only.
                // Keep the user's Explorer and all other icons running.
                uint pid;GetWindowThreadProcessId(w,out pid);
                Check(!target.HasExited&&pid==target.Id,"wrong tray fixture");
                var entry=new TrayEntry{size=Marshal.SizeOf(typeof(TrayEntry)),window=w,id=1};
                Check(NotifyIcon(2,ref entry)&&!HasMeter(w),"could not remove fixture icon");
                hidden();
                Console.WriteLine("Missing notification icon re-registered on the next tick.");
                // Exercise lock/unlock handling only in our fixture, leaving Windows unlocked.
                Send(w,0x2b1,7,0);
                Thread.Sleep(100);
                ulong before=app.UiCycles();
                Thread.Sleep(2250);
                Check(HasMeter(w),"locked tray lost icon");
                ulong locked=app.UiCycles()-before;
                Send(w,0x2b1,8,0);
                Thread.Sleep(100);
                before=app.UiCycles();
                Thread.Sleep(2250);
                ulong resumed=app.UiCycles()-before;
                Check(resumed>0&&HasMeter(w),"tray did not resume");
                Console.WriteLine("Simulated lock and unlock | UI cycles during lock {0}, after unlock {1}",locked,resumed);
                notify(0x401);restored();
                minimize();hidden();
                notify(0x202);restored();
                Post(w,0x112,0xf030,0);
                Wait(()=>IsZoomed(w),"maximize");
                minimize();hidden();
                openMenu();
                if(!String.IsNullOrEmpty(image)){
                    Thread.Sleep(180);
                    using(var b=Painted(MenuWindow(w)))b.Save(image,System.Drawing.Imaging.ImageFormat.Png);
                }
                Post(w,0x1f,0,0);
                Wait(()=>MenuClosed(w),"dismiss tray menu");hidden();
                openMenu();Post(w,0x102,'r',1);restored();
                Check(IsZoomed(w),"maximized placement lost");
                Post(w,0x112,0xf120,0);
                Wait(()=>!IsZoomed(w)&&MenuClosed(w)&&ReadyForPlainKey(w),"return to normal");
                Options(w,129,'z');
                Check((Options(w,129)&8)==0,"tray switch off");
                minimize();Wait(()=>IsIconic(w),"regular minimize after opt-out");
                Thread.Sleep(180);
                Check(IsWindowVisible(w)&&!HasMeter(w),"opt-out ignored");
                Post(w,0x112,0xf120,0);restored();
                Options(w,129,'z');minimize();hidden();
                openMenu();Post(w,0x102,'x',1);
                Check(target.WaitForExit(4000)&&target.ExitCode==0,"tray exit");
                Wait(()=>!HasMeter(w),"meter not removed on exit");
                Console.WriteLine("Tray opt-in, real shell registration, simulated mouse and keyboard callbacks, selection, menu, maximized restore, opt-out and exit passed.");
            }
        }
    }
    public static void Manual(string exe,string fixture,string image,int seconds,bool graphs){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                var combo=GetDlgItem(w,19);
                Action refresh=()=>Check(Post(edit,0x100,0x74,1),"post F5");
                int rate=graphs?4:3;
                Action toggle=()=>Check(Post(edit,0x100,0x13,1),"post Pause");
                if(graphs){
                    toggle();
                    Wait(()=>Send(combo,0x147,0,0).ToInt32()==4,"Pause key did not hold list");
                    Post(edit,0x100,0x13,0x40000001);
                    Thread.Sleep(100);
                    Check(Send(combo,0x147,0,0).ToInt32()==4,"key repeat toggled list");
                    toggle();
                    Wait(()=>Send(combo,0x147,0,0).ToInt32()==1,"Pause did not restore one-second refresh");
                }
                SetRate(w,rate);
                using(var child=Process.Start(new ProcessStartInfo(fixture,"child"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true
                })){
                    try{
                        string query="pid:"+child.Id;
                        SetText(edit,12,0,query);
                        Send(w,6,0,0);Send(w,6,1,0);
                        Thread.Sleep(1450);
                        Check(Count(list)==0,"a later process appeared without a refresh");
                        refresh();
                        Wait(()=>Count(list)==1,"F5 did not collect the new process");
                        Post(edit,0x100,0x28,1);
                        Wait(()=>Selected(list)==0&&IsWindowEnabled(GetDlgItem(w,113)),"fresh selection");
                        CheckMenu(w,list,false,false,false,actionable:true);
                        Thread.Sleep(300);
                        int prior=GraphPixels(w);
                        app.Begin();
                        Thread.Sleep(seconds*1000);
                        app.End(graphs?"Pause list":"Manual");
                        Check((GraphPixels(w)!=prior)==graphs,"unexpected graph state during hold");
                        Wait(()=>!IsWindowEnabled(GetDlgItem(w,113)),"old snapshot still actionable");
                        Check(Count(list)==1&&Selected(list)==0,"manual selection moved");
                        if(graphs){
                            int staleGraph=GraphPixels(w);
                            Wait(()=>{Thread.Sleep(85);return GraphPixels(w)!=staleGraph;},"graphs stopped on stale snapshot");
                            Check(!IsWindowEnabled(GetDlgItem(w,113)),"graph update enabled stale actions");
                        }
                        if(!String.IsNullOrEmpty(image))Capture(w,image);
                        Check(PostContext(list,0x7b,list,-1),"stale process menu");
                        IntPtr menu=IntPtr.Zero;
                        Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"stale menu missing");
                        try{
                            foreach(uint id in new uint[]{15,16,17,24,34,71,82,84,87,88,91,113,114,128}){
                                uint state=State(menu,id);
                                Check(state!=uint.MaxValue&&(state&3)!=0,"stale action enabled "+id);
                            }
                            Check((State(menu,25)&3)==0,"copy PID unavailable");
                        }finally{Post(w,0x1f,0,0);}
                        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"dismiss stale menu");
                        refresh();
                        Wait(()=>IsWindowEnabled(GetDlgItem(w,113))&&Selected(list)==0,"F5 did not restore fresh actions");
                        if(!String.IsNullOrEmpty(image)){
                            Thread.Sleep(200);
                            Capture(w,System.IO.Path.ChangeExtension(image,"fresh.png"));
                        }
                        // A gap of at least eight seconds breaks rate continuity.
                        SetText(edit,12,0,query+" cpu>=0%");
                        Check(Count(list)==0,"manual CPU crossed a long gap");
                        refresh();
                        Wait(()=>Count(list)==1,"consecutive F5 readings did not restore CPU");
                        SetText(edit,12,0,query);
                        child.StandardInput.Close();
                        Check(child.WaitForExit(3000),"manual fixture exit");
                        Send(w,0x111,21,0);Send(w,0x111,22,0);Send(w,0x111,20,0);
                        SetText(edit,12,0,"is:hung");SetText(edit,12,0,query);
                        Thread.Sleep(1400);
                        Check(Count(list)==1,"filter or view change refreshed Manual");
                        Options(w,121,'o');
                        Wait(()=>Count(list)==0&&Selected(list)<0,"Refresh now did not remove the exited process");
                        Check(Send(combo,0x147,0,0).ToInt32()==rate,"manual rate changed");
                        Send(GetDlgItem(w,107),0xf5,0,0);
                        Wait(()=>ActivePage(w,107),"CPU history from Manual");
                        Send(GetDlgItem(w,100),0xf5,0,0);
                        Wait(()=>ActivePage(w,100)&&IsWindowVisible(combo),"return to Manual");
                        Check(Send(combo,0x147,0,0).ToInt32()==rate,"return lost refresh setting");
                        SetText(edit,12,0,"pid:"+app.Id);
                        Post(w,0x112,0xf020,0);
                        Wait(()=>IsIconic(w),"manual minimize");
                        Post(w,0x112,0xf120,0);
                        Wait(()=>!IsIconic(w)&&Count(list)==1,"restore manual view");
                        Post(edit,0x100,0x28,1);
                        Wait(()=>Selected(list)==0,"select after restore");
                        Check(!IsWindowEnabled(GetDlgItem(w,113)),"restore used pre-pause data for actions");
                        if(graphs){
                            int restored=GraphPixels(w);
                            Wait(()=>{Thread.Sleep(85);return GraphPixels(w)!=restored;},"no graph after restore");
                            Check(!IsWindowEnabled(GetDlgItem(w,113)),"restored graph enabled stale actions");
                            toggle();
                            Wait(()=>Send(combo,0x147,0,0).ToInt32()==1,"Pause did not resume prior rate after restore");
                        }else SetRate(w,1);
                        Wait(()=>IsWindowEnabled(GetDlgItem(w,113)),"automatic sampling did not resume");
                        Console.WriteLine("{0}, idle selection, stale menu, F5, Refresh now, view changes, restore and live resume passed.",graphs?"Pause key and live graphs":"Manual refresh");
                    }finally{
                        if(!child.HasExited){child.StandardInput.Close();child.WaitForExit(3000);}
                    }
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestGrowth(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true}))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                    var id="pid:"+child.Id;
                    int dpi=(int)GetDpiForWindow(w);
                    Action<int> resize=width=>Check(SetWindowPos(w,IntPtr.Zero,0,0,width*dpi/96,665*dpi/96,0x16),"resize growth layout");
                    Action<string> shot=name=>{
                        if(String.IsNullOrEmpty(image))return;
                        Thread.Sleep(150);
                        Capture(w,name==""?image:System.IO.Path.ChangeExtension(image,name+".png"));
                    };
                    Action<char,string> preset=(key,query)=>{
                        Post(GetDlgItem(w,36),0xf5,0,0);
                        Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"comparison filters");
                        Post(w,0x102,key,1);
                        Wait(()=>SearchText(edit)==query,"comparison preset "+query);
                    };
                    resize(1110);
                    SetText(edit,12,0,FixtureName);
                    Wait(()=>Count(list)==3,"growth fixture family");
                    SetText(edit,12,0,id+" privatedelta:0");
                    Check(Count(list)==0,"missing baseline must not match zero");
                    shot("start");
                    Post(edit,0x100,13,1);
                    Wait(()=>Count(list)==1,"Enter starts comparison");
                    // Remove both change columns while sorting by a different column.
                    Send(w,0x111,144,0);
                    Check(Count(list)==1,"comparison stays active with one change column");
                    Send(w,0x111,143,0);
                    Check(Count(list)==0,"hiding both changes must immediately refilter");
                    Send(w,0x111,55,0);
                    preset('g',"privatedelta>=10MiB");
                    SetText(edit,12,0,FixtureName+" privatedelta>=10MiB");
                    Check(Count(list)==0,"baseline initially empty");
                    shot("watch");
                    child.StandardInput.WriteLine("grow");
                    child.StandardInput.Flush();
                    Wait(()=>Count(list)>=1,"automatic growth match");
                    SetText(edit,12,0,id+" privatedelta>=10MiB");
                    Wait(()=>Count(list)==1,"parent grew at least 10 MiB");
                    Post(edit,0x100,0x72,1);
                    Wait(()=>Selected(list)==0,"F3 selects growing process");
                    shot("");
                    preset('r',"ramdelta>=10MiB");
                    SetText(edit,12,0,id+" privatedelta>+8192KiB");
                    Check(Count(list)==1 && Selected(list)==0,"switching presets replaced the baseline");
                    Send(w,0x111,58,0);
                    Wait(()=>Count(list)==0 && Selected(list)<0 && !IsWindowVisible(GetDlgItem(w,13)),"baseline reset clears stale selection");
                    preset('b',"is:new");
                    using(var later=Process.Start(new ProcessStartInfo(fixture,"child"){
                        UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true})){
                        try{
                            var exact="is:new pid:"+later.Id;
                            SetText(edit,12,0,exact);
                            Wait(()=>Count(list)==1,"new process found");
                            resize(770);
                            shot("new");
                            SetText(edit,12,0,exact+" ramdelta>=0");
                            Check(Count(list)==0,"new process cannot match a numeric change");
                            SetText(edit,12,0,exact);
                            Send(w,0x111,39,0);
                            Wait(()=>ActivePage(w,105),"exit review");
                            Post(GetDlgItem(w,36),0xf5,0,0);
                            IntPtr menu=IntPtr.Zero;
                            Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"exit filters");
                            Check(GetMenuState(menu,1100,0)==uint.MaxValue,"live-only comparison shown in exit history");
                            Post(w,0x102,'3',1);
                            Wait(()=>SearchText(edit)=="age<30s","close exit filters");
                            Send(w,0x111,39,0);
                            Wait(()=>SearchText(edit)==exact && Count(list)==1,"restore new process after exit review");
                            Send(w,0x111,58,0);
                            Check(Count(list)==0,"rebase incorporates new process");
                        }finally{if(!later.HasExited){later.StandardInput.Close();later.WaitForExit(3000);}}
                    }
                    Console.WriteLine("Comparison presets, typed activation, live growth, signed thresholds, new processes, rebase, release and exit isolation passed.");
                }finally{if(!child.HasExited){child.StandardInput.Close();child.WaitForExit(3000);}}
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestMemory(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true}))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                    var head=Send(list,0x101f,0,0);
                    var id="pid:"+child.Id;
                    int dpi=(int)GetDpiForWindow(w);
                    Action<int> resize=width=>Check(SetWindowPos(w,IntPtr.Zero,0,0,width*dpi/96,680*dpi/96,0x16),"resize memory layout");
                    Action<char,bool> menu=(key,tracking)=>{
                        Post(head,0x205,0,(10<<16)|35);
                        IntPtr popup=IntPtr.Zero;
                        Wait(()=>(popup=ProcessMenu(w))!=IntPtr.Zero,"memory layout menu");
                        Check((GetMenuState(popup,58,0)!=uint.MaxValue)==tracking,"reset baseline availability");
                        Check(((GetMenuState(popup,144,0)&8)!=0)==tracking,"private change column check");
                        Post(w,0x102,key,1);
                        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"memory layout command");
                        Send(w,0,0,0);
                        Thread.Sleep(150);
                    };
                    resize(1110);
                    SetText(edit,12,0,FixtureName);
                    Wait(()=>Count(list)==3,"memory test family");
                    SetText(edit,12,0,id);
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select fixture");
                    SetRate(w,2);
                    menu('m',false);
                    Check(Count(list)==1 && Selected(list)==0 && SearchText(edit)==id,"memory view retained target");
                    int zero=CellPixels(list,5);
                    child.Refresh();
                    long original=child.PrivateMemorySize64;
                    child.StandardInput.WriteLine("grow");
                    child.StandardInput.Flush();
                    Wait(()=>{child.Refresh();return child.PrivateMemorySize64>=original+8*1024*1024;},"fixture allocation");
                    Post(list,0x100,0x74,1);
                    Wait(()=>{Thread.Sleep(85);return CellPixels(list,5)!=zero;},"private change repaint");
                    SetText(edit,12,0,FixtureName);
                    Wait(()=>Count(list)==3 && Selected(list)==0,"growing parent leads private change sort");
                    Thread.Sleep(230);
                    Capture(w,image);
                    resize(770);
                    Thread.Sleep(200);
                    Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    resize(1110);
                    SetText(edit,12,0,id);
                    Send(w,0x111,39,0);
                    Wait(()=>ActivePage(w,105),"leave memory comparison");
                    Send(w,0x111,39,0);
                    Wait(()=>SearchText(edit)==id && Selected(list)==0,"restore comparison");
                    Thread.Sleep(150);
                    Check(CellPixels(list,5)!=zero,"baseline retained across navigation");
                    menu('b',true);
                    Check(Selected(list)==0 && SearchText(edit)==id,"reset baseline retained selection");
                    Wait(()=>CellPixels(list,5)==zero,"reset private change to zero");
                    menu('d',true);
                    menu('n',false);
                    Check(Selected(list)==0 && Count(list)==1,"switching presets cleared selection");
                    Console.WriteLine("Memory growth, sort, active query, selection, navigation, narrow window, baseline reset and release passed.");
                }finally{
                    if(!child.HasExited){child.StandardInput.Close();child.WaitForExit(3000);}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestAge(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var child=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true}))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                    var head=Send(list,0x101f,0,0);
                    var id="pid:"+child.Id;
                    int dpi=(int)GetDpiForWindow(w);
                    Action<int> resize=width=>Check(SetWindowPos(w,IntPtr.Zero,0,0,width*dpi/96,730*dpi/96,0x16),"resize age layout");
                    Action<char,string> preset=(key,query)=>{
                        Post(GetDlgItem(w,36),0xf5,0,0);
                        Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"age filters");
                        Post(w,0x102,key,1);
                        Wait(()=>SearchText(edit)==query,"age preset "+query);
                    };
                    resize(1100);
                    preset('5',"age<5m");
                    SetText(edit,12,0,FixtureName+" age<5m");
                    Wait(()=>Count(list)==3,"live family");
                    Post(head,0x205,0,(10<<16)|35);
                    Wait(()=>ProcessMenu(w)!=IntPtr.Zero,"column choices");
                    Post(w,0x102,'n',1);
                    Wait(()=>ProcessMenu(w)==IntPtr.Zero && Send(list,0x101d,4,0).ToInt32()>155*dpi/96,"newest layout");
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select newest");
                    Post(list,0x100,0x23,0);
                    Wait(()=>Selected(list)==2,"select oldest");
                    int before=CellPixels(list,5);
                    Wait(()=>{Thread.Sleep(100);return CellPixels(list,5)!=before;},"age did not advance");
                    Inspect(w);
                    Thread.Sleep(200);
                    Capture(w,image);
                    resize(770);
                    Thread.Sleep(200);
                    Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    SetText(edit,12,0,id);
                    Check(Count(list)==1 && Selected(list)==0,"parent was not the oldest process");
                    int threshold=(int)(DateTime.Now-child.StartTime).TotalSeconds+2;
                    SetText(edit,12,0,id+" age<"+threshold+"s");
                    Check(Count(list)==1,"parent before threshold");
                    Wait(()=>Count(list)==0 && Selected(list)<0,"expire row at age threshold");
                    SetText(edit,12,0,id+" age>="+threshold+"s");
                    Wait(()=>Count(list)==1,"inclusive age threshold");
                    child.StandardInput.Close();
                    Check(child.WaitForExit(3000),"family exit");
                    Wait(()=>Count(list)==0,"remove exited parent");
                    Send(w,0x111,39,0);
                    Wait(()=>ActivePage(w,105),"recent exits");
                    preset('3',"age<30s");
                    SetText(edit,12,0,id+" age<5m");
                    Wait(()=>Count(list)==1,"retained age");
                    Post(edit,0x100,0x72,1);
                    Wait(()=>Selected(list)==0 && !IsWindowVisible(GetDlgItem(w,13)),"F3 on read-only exit");
                    Console.WriteLine("Age presets, newest order, live repaint, age cutoff, narrow details and recorded exit passed.");
                }finally{
                    if(!child.HasExited){child.StandardInput.Close();child.WaitForExit(3000);}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestColumns(string exe,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;
                int dpi=(int)GetDpiForWindow(w);
                var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                var head=Send(list,0x101f,0,0);
                Func<int> columns=()=>Send(head,0x1200,0,0).ToInt32();
                Check(columns()==6 && (Options(w,53)&3)==0,"default columns and More entry");
                Check(Post(head,0x205,0,(10<<16)|35),"right click header");
                IntPtr popup=IntPtr.Zero;
                Wait(()=>(popup=ProcessMenu(w))!=IntPtr.Zero,"column choices");
                Check((GetMenuState(popup,130,0)&9)==9 && (GetMenuState(popup,136,0)&11)==0,"column checks");
                Post(w,0x102,'i',1);
                Wait(()=>ProcessMenu(w)==IntPtr.Zero,"choose I/O layout");
                Send(w,0,0,0);
                Check(columns()==6,"I/O layout");
                var query="pid:"+Process.GetCurrentProcess().Id;
                SetText(edit,12,0,query);
                Wait(()=>Count(list)==1,"one process for transfer test");
                Thread.Sleep(2100);
                int initial=CellPixels(list,5);
                var file=System.IO.Path.GetTempFileName();
                try{
                    System.IO.File.WriteAllBytes(file,new byte[2*1024*1024]);
                    Wait(()=>{Thread.Sleep(85);return CellPixels(list,5)!=initial;},"write rate repaint");
                }finally{System.IO.File.Delete(file);}
                SetText(edit,12,0,"");
                Wait(()=>Count(list)>1,"clear query");
                int x=20;
                for(int i=0;i<5;i++)x+=Send(list,0x101d,i,0).ToInt32();
                Send(head,0x201,1,(10<<16)|x);
                Send(head,0x202,0,(10<<16)|x);
                Thread.Sleep(150);
                Capture(w,image);
                if(seconds>0){
                    app.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End("I/O layout 1s");
                }
                SetText(edit,12,0,query);
                Post(edit,0x100,0x28,0);
                Wait(()=>Selected(list)==0,"select process");
                foreach(int cmd in new[]{134,135,138,139,140,141,142,143,144})Send(w,0x111,cmd,0);
                Check(columns()==15 && Selected(list)==0,"all optional columns");
                Options(w,39,'x');
                Wait(()=>columns()==6 && SearchText(edit)=="","exit columns");
                Send(w,0x111,33,0);
                Wait(()=>columns()==15 && SearchText(edit)==query && Selected(list)==0,"restore columns, selection and filter");
                SetText(edit,12,0,"");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize table");
                Send(list,0x1014,900*dpi/96,0);
                Thread.Sleep(150);
                Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                for(int i=131;i<=144;i++)Send(w,0x111,i,0);
                Check(columns()==1 && Count(list)>1,"name only");
                Check(Post(GetDlgItem(w,12),0xf5,0,0),"open More for column reset");
                Wait(()=>(popup=ProcessMenu(w))!=IntPtr.Zero,"More menu");
                Post(w,0x102,'c',1);
                Wait(()=>{var menu=ProcessMenu(w);return menu!=IntPtr.Zero && GetMenuState(menu,55,0)!=uint.MaxValue;},"open picker from More");
                Post(w,0x102,'d',1);
                Wait(()=>columns()==6 && ProcessMenu(w)==IntPtr.Zero,"restore default columns");
                Console.WriteLine("Column menu, I/O preset, live transfer repaint, sorting, exit history, narrow layout and reset passed.");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestSpikes(string exe,string image,int seconds){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;
                int dpi=(int)GetDpiForWindow(w);
                var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                var query="pid:"+app.Id;
                SetText(edit,12,0,query);
                Wait(()=>Count(list)==1,"one process");
                Post(edit,0x100,0x28,0);
                Inspect(w);
                Wait(()=>IsWindowEnabled(GetDlgItem(w,17)),"details enabled");
                Thread.Sleep(5200);
                Options(w,49,'i');
                Wait(()=>ActivePage(w,107)&&!IsWindowVisible(list)&&!IsWindowVisible(edit),"open CPU history");
                Rectangle client;GetClientRect(w,out client);
                Send(w,0x201,1,(132*dpi/96<<16)|(client.Width*2/3));
                Thread.Sleep(130);
                if(seconds>0){
                    app.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End("CPU history 1s");
                }
                int pinned=SpikeHeader(w,dpi);
                Post(w,0x100,0x25,0);
                Wait(()=>SpikeHeader(w,dpi)!=pinned,"step back through CPU history");
                Post(w,0x100,0x24,0);
                Thread.Sleep(150);
                Capture(w,image);
                Check(SetWindowPos(w,IntPtr.Zero,0,0,770*dpi/96,530*dpi/96,0x16),"resize CPU history");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Post(w,0x100,0x23,0);
                Thread.Sleep(220);
                if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                Send(w,0x111,23,0);
                Check(ActivePage(w,107)&&!IsWindowVisible(list)&&SearchText(edit)==query,"live commands blocked during review");
                Options(w,50,'c');
                Check(ActivePage(w,107)&&!IsWindowVisible(list),"clear history without leaving review");
                Post(w,0x100,27,0);
                Wait(()=>IsWindowVisible(list)&&Selected(list)==0&&Count(list)==1&&SearchText(edit)==query&&IsWindowVisible(GetDlgItem(w,14)),"restore selection, search and details");
                Thread.Sleep(1250);
                GetClientRect(w,out client);
                int card=Math.Min((client.Width-((ExpandedNav(w)?174:56)+345)*dpi/96)/2,278*dpi/96);
                int spark=client.Width-46*dpi/96-card-15*dpi/96;
                Send(w,0x201,1,(32*dpi/96<<16)|spark);
                Wait(()=>ActivePage(w,107)&&!IsWindowVisible(list),"open from a point on the small CPU graph");
                Post(w,0x112,0xf020,0);
                Wait(()=>IsIconic(w),"minimize history");
                Post(w,0x112,0xf120,0);
                Wait(()=>!IsIconic(w)&&ActivePage(w,107),"restore history");
                Thread.Sleep(1800);
                Post(w,0x100,0x23,0);
                Thread.Sleep(100);
                GetClientRect(w,out client);
                int step=Math.Min(53*dpi/96,Math.Max(33*dpi/96,(client.Height-301*dpi/96)/5));
                int first=client.Height-44*dpi/96-step*5+step/2;
                for(int i=0;i<5&&!IsWindowVisible(list);i++){
                    Send(w,0x201,1,((first+i*step)<<16)|(client.Width-80*dpi/96));
                }
                Wait(()=>IsWindowVisible(list)&&Selected(list)>=0&&SearchText(edit)==""&&Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1,"reveal live process in tree");
                Console.WriteLine("CPU history timeline, navigation, resize, filter and selection restore, pause and tree jump passed.");
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    public static void TestExits(string exe,string fixture,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var family=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true}))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;
                    var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);var back=GetDlgItem(w,33);
                    SetText(edit,12,0,FixtureName);
                    Wait(()=>Count(list)==3,"live family");
                    family.StandardInput.WriteLine("grow");
                    family.StandardInput.WriteLine("work");
                    family.StandardInput.Flush();
                    Thread.Sleep(2100);
                    var original="pid:"+app.Id;
                    SetText(edit,12,0,original);
                    Post(edit,0x100,0x28,0);
                    Inspect(w);
                    Wait(()=>IsWindowEnabled(GetDlgItem(w,17)),"live details ready");
                    Options(w,39,'x');
                    Wait(()=>ActivePage(w,105)&&!IsWindowVisible(GetDlgItem(w,20))&&SearchText(edit)=="","open recent exits");
                    SetText(edit,12,0,FixtureName);
                    Check(Count(list)==0,"live rows in history");
                    family.StandardInput.Close();
                    Check(family.WaitForExit(4000),"family exit");
                    Wait(()=>Count(list)==3,"record three exits while reviewing");
                    SetText(edit,12,0,FixtureName+" pid:"+family.Id+" mem>1MiB");
                    Check(Count(list)==1,"combined exit search");
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select historical row");
                    SetText(edit,12,0,FixtureName);
                    Check(Selected(list)>=0,"lost exit on search");
                    var head=Send(list,0x101f,0,0);
                    Send(head,0x201,1,0xa0014);
                    Send(head,0x202,0,0xa0014);
                    Check(Selected(list)>=0,"lost exit on sort");
                    Post(list,0x100,13,0);
                    PostContext(list,0x7b,list,-1);
                    Thread.Sleep(350);
                    Check(ProcessMenu(w)==IntPtr.Zero && !IsWindowVisible(GetDlgItem(w,13)) && !IsWindowVisible(GetDlgItem(w,14)),"live actions available in exit history");
                    Capture(w,image);
                    int dpi=(int)GetDpiForWindow(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,775*dpi/96,535*dpi/96,0x16),"resize exit history");
                    if((Options(w,29)&3)==0)SwitchTheme(w);
                    Thread.Sleep(350);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    Post(edit,0x100,27,0);
                    Wait(()=>ActivePage(w,105)&&SearchText(edit)=="","first Escape clears exit search");
                    Post(edit,0x100,27,0);
                    Wait(()=>!ActivePage(w,105)&&Selected(list)==0&&Count(list)==1&&SearchText(edit)==original,"restore live filter and selection");
                    Wait(()=>IsWindowVisible(GetDlgItem(w,14))&&IsWindowEnabled(GetDlgItem(w,17)),"restore live details");
                    Options(w,39,'x');
                    Wait(()=>ActivePage(w,105),"reopen Recent exits after restoring details");
                    SetText(edit,12,0,FixtureName);
                    Check(Count(list)==3,"exit records lost after switching");
                    Options(w,46,'c');
                    Wait(()=>Count(list)==0,"clear retained exits");
                    Send(w,0x111,39,0);
                    Wait(()=>!ActivePage(w,105)&&IsWindowVisible(GetDlgItem(w,20))&&Count(list)==1,"return from exits");
                    using(var shortLived=Process.Start(new ProcessStartInfo(fixture,"child"){
                        UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true})){
                        try{
                            string id="pid:"+shortLived.Id;
                            SetText(edit,12,0,id);
                            Wait(()=>Count(list)==1,"second live process");
                            Post(edit,0x100,0x28,0);
                            Wait(()=>Selected(list)==0,"second live selection");
                            Options(w,39,'x');
                            Wait(()=>ActivePage(w,105),"enter Recent exits before fixture shutdown");
                            SetText(edit,12,0,id);
                            Check(Count(list)==0,"still-running fixture appeared in Recent exits");
                            shortLived.StandardInput.Close();
                            Check(shortLived.WaitForExit(3000),"second fixture exit");
                            Wait(()=>Count(list)==1,"record exit of selected process");
                            Send(w,0x111,39,0);
                            Wait(()=>Count(list)==0&&Selected(list)<0&&!IsWindowVisible(GetDlgItem(w,13)),"exited process regained selection");
                            Options(w,39,'x');
                            Wait(()=>ActivePage(w,105),"reopen Recent exits before minimize");
                            SetText(edit,12,0,id);
                            Check(Count(list)==1,"exit lost before minimize");
                            Post(w,0x112,0xf020,0);
                            Wait(()=>IsIconic(w),"minimize history");
                            Post(w,0x112,0xf120,0);
                            Wait(()=>!IsIconic(w)&&ActivePage(w,105)&&Count(list)==0,"pause did not reset history");
                            Thread.Sleep(1250);
                            Check(Count(list)==0,"restored snapshot revived an exit");
                        }finally{
                            if(!shortLived.HasExited){shortLived.StandardInput.Close();shortLived.WaitForExit(3000);}
                        }
                    }
                    Console.WriteLine("Recent exits, search, sort, read-only state, resize, clear, selection and pause passed.");
                }finally{
                    if(!family.HasExited){family.StandardInput.Close();family.WaitForExit(3000);}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    static bool TitleContains(IntPtr w,string text) {
        var title=new System.Text.StringBuilder(256);
        ReadText(w,0xd,title.Capacity,title);
        return title.ToString().Contains(text);
    }
    static int WatchlistMemory(IntPtr w){
        int dpi=(int)GetDpiForWindow(w),hash=17;
        using(var b=Painted(w)){
            int top=78*dpi/96, bottom=top+(b.Height-46*dpi/96-top)/8;
            for(int y=top;y<bottom;y++)
                for(int x=b.Width-315*dpi/96;x<b.Width-211*dpi/96;x++)
                    hash=unchecked(hash*31+b.GetPixel(x,y).ToArgb());
        }
        return hash;
    }
    // At minimum width the chart is hidden. Compare only the CPU text and
    // live total so changes in unrelated handle counts cannot pass the test.
    static int[] WatchlistActivity(IntPtr w){
        int dpi=(int)GetDpiForWindow(w);
        Func<int,int> px=v=>(v*dpi+48)/96;
        using(var b=Painted(w)){
            int top=px(78),bottom=b.Height-px(46),cpu=b.Width-px(22)-px(108)-px(112);
            Func<int,int,int,int,int> hash=(left,y,right,end)=>{
                int value=17;
                for(;y<end;y++)for(int x=left;x<right;x++)
                    value=unchecked(value*31+b.GetPixel(x,y).ToArgb());
                return value;
            };
            return new[]{hash(cpu-px(62),top,cpu,top+(bottom-top)/8),
                hash(px(22),bottom,b.Width-px(22),b.Height)};
        }
    }
    public static void TestWatchlist(string exe,string fixture,int seconds,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        var children=new System.Collections.Generic.List<Process>();
        try {
            for(int i=0;i<8;i++){
                var child=Process.Start(new ProcessStartInfo(fixture,"alert"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
                });
                children.Add(child);
                Check(child.StandardOutput.ReadLine()=="ready","fixture ready");
            }
            using(var app=new Meter()){
                app.Open(exe,watch:String.Join(" ",children.ConvertAll(p=>p.Id.ToString())));
                var w=app.Window;
                var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                Wait(()=>TitleContains(w,"Watchlist (8)"),"eight direct watches");
                Thread.Sleep(1500);
                var initial=WatchlistMemory(w);
                children[0].StandardInput.WriteLine("grow");
                Check(children[0].StandardOutput.ReadLine()=="grown","memory fixture");
                Wait(()=>{Thread.Sleep(100);return WatchlistMemory(w)!=initial;},"watchlist memory unchanged");
                app.Resources("Eight watches before");
                app.Begin();
                Thread.Sleep(seconds*1000);
                app.End("Watchlist 8 at 1s");
                app.Resources("Eight watches after");
                Capture(w,image);
                int dpi=(int)GetDpiForWindow(w);
                Check(SetWindowPos(w,IntPtr.Zero,0,0,485*dpi/96,486*dpi/96,0x16),"minimum watchlist");
                Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x101),"paint narrow watchlist");
                var idle=WatchlistActivity(w);
                children[0].StandardInput.WriteLine("work");
                int[] active=null;
                Wait(()=>{
                    Thread.Sleep(40);
                    active=WatchlistActivity(w);
                    return active[0]!=idle[0]&&active[1]!=idle[1];
                },"active watch and live total did not repaint");
                Check(FixtureReply(children[0],"busy watch")=="worked","watch workload");
                Wait(()=>WatchlistActivity(w)[0]==idle[0],"CPU did not return to idle");
                var settled=WatchlistActivity(w);
                Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x101),"redraw watchlist");
                Check(System.Linq.Enumerable.SequenceEqual(settled,WatchlistActivity(w)),"partial watchlist differs from full redraw");
                Console.WriteLine("PASS active watch, live total, return to idle and full repaint");
                children[0].StandardInput.WriteLine("exit");
                Check(children[0].WaitForExit(30000),"fixture exit");
                Wait(()=>TitleContains(w,"7 of 8 live"),"exit missed");
                Check(Count(list)==0,"unexpected process scan");
                Thread.Sleep(150);
                if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"exit.png"));
                Post(GetDlgItem(w,33),0x100,27,1);
                Wait(()=>IsWindowVisible(list)&&Count(list)>0,"watchlist to live table");
                for(int i=1;i<=2;i++){
                    SetText(edit,12,0,"pid:"+children[i].Id);
                    Wait(()=>Count(list)==1,"pin fixture");
                    Post(edit,0x100,0x28,1);
                    Wait(()=>Selected(list)==0,"pin selection");
                    Send(w,0x111,114,0);
                }
                Check((Options(w,2113)&3)==0,"watchlist unavailable on More menu");
                Send(w,0x111,2113,0);
                Wait(()=>TitleContains(w,"Watchlist (2)")&&!IsWindowVisible(list),"watch both pins outside filter");
                if((Options(w,29)&3)==0)SwitchTheme(w);
                Thread.Sleep(1300);
                if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"pins.png"));
                Post(GetDlgItem(w,33),0x100,27,1);
                Wait(()=>IsWindowVisible(list)&&Count(list)==1&&Selected(list)==0,"filter and selection restored");
                Check(SearchText(edit)=="pid:"+children[2].Id,"filter changed");
                Console.WriteLine("Watchlist passed. Eight direct readings, memory update, exit, minimum size, two pins, filter and selection restored.");
            }
            using(var single=new Meter()){
                single.Open(exe,watch:children[1].Id.ToString());
                Wait(()=>TitleContains(single.Window,"Watching ")&&Count(GetDlgItem(single.Window,11))==0,"single direct watch");
            }
            using(var pair=new Meter()){
                pair.Open(exe,watch:children[3].Id+" "+children[4].Id);
                var w=pair.Window;
                Thread.Sleep(1200);
                Post(w,0x112,0xf020,0);
                Wait(()=>IsIconic(w),"minimize watchlist");
                Thread.Sleep(250);
                for(int i=3;i<=4;i++){
                    children[i].StandardInput.WriteLine("exit");
                    Check(children[i].WaitForExit(30000),"minimized child exit");
                }
                Thread.Sleep(1600);
                Check(TitleContains(w,"Watchlist (2)"),"watchlist read while minimized");
                Post(w,0x112,0xf120,0);
                Wait(()=>!IsIconic(w)&&TitleContains(w,"0 of 2 live"),"watchlist resume after both exited");
                Check(Count(GetDlgItem(w,11))==0,"unexpected process rows after resume");
                Console.WriteLine("Single direct watch and minimized two-process exit passed.");
            }
        } finally {
            foreach(var child in children){
                child.StandardInput.Close();
                child.WaitForExit(30000);
                child.Dispose();
            }
            SetThreadDpiAwarenessContext(context);
        }
    }
    public static void TestWatch(string exe,string fixture,int seconds,string image){
        var context=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var family=Process.Start(new ProcessStartInfo(fixture){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true}))
            using(var app=new Meter()){
                try{
                    app.Open(exe);
                    var w=app.Window;
                    var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                    SetText(edit,12,0,family.Id.ToString());
                    Wait(()=>Count(list)==1,"fixture in list");
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"watch target");
                    Rectangle before,compact,after;
                    GetWindowRect(w,out before);
                    StartWatch(w,list);
                    Thread.Sleep(1300);
                    GetWindowRect(w,out compact);
                    Check(compact.Width-compact.X<before.Width-before.X,"window did not shrink");
                    var initial=WatchValue(w,true);
                    var cpu=WatchValue(w,false);
                    family.StandardInput.WriteLine("work");
                    family.StandardInput.WriteLine("grow");family.StandardInput.Flush();
                    Wait(()=>{Thread.Sleep(100);return WatchValue(w,true)!=initial;},"watch memory unchanged");
                    Wait(()=>WatchValue(w,false)!=cpu,"watch CPU unchanged");
                    app.Begin();
                    Thread.Sleep(seconds*1000);
                    app.End("Watch 1s");
                    if(!String.IsNullOrEmpty(image))Capture(w,image);
                    int dpi=(int)GetDpiForWindow(w);
                    Check(SetWindowPos(w,IntPtr.Zero,0,0,485*dpi/96,340*dpi/96,0x16),"resize watch");
                    if((Options(w,29)&3)==0)SwitchTheme(w);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"small.png"));
                    Post(w,0x112,0xf020,0);
                    Wait(()=>IsIconic(w),"minimize watch");
                    Post(w,0x112,0xf120,0);
                    Wait(()=>!IsIconic(w)&&IsWindowVisible(GetDlgItem(w,33)),"restore watch");
                    Thread.Sleep(1300);
                    Post(GetDlgItem(w,33),0x100,27,0);
                    Wait(()=>IsWindowVisible(list)&&Selected(list)==0,"return to process");
                    GetWindowRect(w,out after);
                    Check(before==after&&Count(list)==1,"restore window and filter");
                    Thread.Sleep(750);
                    Post(w,0x112,0xf030,0);
                    Wait(()=>IsZoomed(w),"maximize before watch");
                    StartWatch(w,list);
                    Check(!IsZoomed(w),"maximized window did not shrink");
                    Thread.Sleep(1200);
                    family.StandardInput.Close();
                    Check(family.WaitForExit(4000),"fixture exit");
                    Wait(()=>{
                        var title=new System.Text.StringBuilder(256);
                        ReadText(w,0xd,title.Capacity,title);
                        return title.ToString().Contains("Watch stopped");
                    },"watch did not stop after exit");
                    Thread.Sleep(150);
                    if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,"exit.png"));
                    Send(GetDlgItem(w,33),0xf5,0,0);
                    Wait(()=>IsWindowVisible(list)&&Count(list)==0,"return and remove exited process");
                    Check(IsZoomed(w),"original maximized state not restored");
                    Console.WriteLine("Watch updates, resize, minimize, restore, exit, and return passed.");
                }finally{
                    if(!family.HasExited){family.StandardInput.Close();family.WaitForExit(3000);}
                }
            }
        }finally{SetThreadDpiAwarenessContext(context);}
    }
    static int[] RowPixels(IntPtr list){
        using(var b=Painted(list)){
            int h=Math.Min(b.Height,130*(int)GetDpiForWindow(list)/96);
            var bits=b.LockBits(new Rectangle(0,0,b.Width,h),System.Drawing.Imaging.ImageLockMode.ReadOnly,
                System.Drawing.Imaging.PixelFormat.Format32bppArgb);
            try{
                var pixels=new int[h*b.Width];
                for(int y=0;y<h;y++)Marshal.Copy(IntPtr.Add(bits.Scan0,y*bits.Stride),pixels,y*b.Width,b.Width);
                return pixels;
            }finally{b.UnlockBits(bits);}
        }
    }
    static void CheckRowPixels(IntPtr list,string change){
        var partial=RowPixels(list);
        Check(RedrawWindow(list,IntPtr.Zero,IntPtr.Zero,0x101),"full row redraw");
        var full=RowPixels(list);
        if(!System.Linq.Enumerable.SequenceEqual(partial,full)){
            Rectangle r;GetClientRect(list,out r);
            int left=r.Width,top=r.Height,right=0,bottom=0,diff=0;
            for(int j=0;j<partial.Length;j++)if(partial[j]!=full[j]){
                int px=j%r.Width,py=j/r.Width;
                left=Math.Min(px,left);right=Math.Max(px,right);top=Math.Min(py,top);bottom=Math.Max(py,bottom);diff++;
            }
            throw new Exception(String.Format("{0}, {1} pixels differ in x={2}..{3} y={4}..{5}",change,diff,left,right,top,bottom));
        }
    }
    static string FixtureReply(Process child,string step){
        var reply=child.StandardOutput.ReadLineAsync();
        var timer=Stopwatch.StartNew();
        if(!reply.Wait(5000))throw new Exception(step+" timed out, fixture exited="+child.HasExited);
        Check(reply.Result!=null,step+" closed output");
        Console.WriteLine("{0} | {1} | {2} ms",step,reply.Result,timer.ElapsedMilliseconds);
        return reply.Result;
    }
    static void PrepareOrder(Process family){
        family.StandardInput.WriteLine("prepare-order");
        family.StandardInput.Flush();
        Check(FixtureReply(family,"parent standby threads")=="prepared","prepare thread order");
    }
    static void CheckReorder(IntPtr w,IntPtr list,IntPtr edit,Process family){
        // The parent stays selected while the two children overtake it.
        // The second jump also moves two unselected rows relative to one another.
        SetRate(w,2);
        PrepareOrder(family);
        Post(edit,0x100,0x74,0);
        var head=Send(list,0x101f,0,0);
        int x=10;
        for(int i=0;i<4;i++)x+=Send(list,0x101d,i,0).ToInt32();
        int point=(10<<16)|x;
        Send(head,0x201,1,point);Send(head,0x202,0,point);
        Wait(()=>Selected(list)==0,"parent must lead the initial thread sort");
        for(int i=0;i<2;i++){
            family.StandardInput.WriteLine(i==0?"move-first":"move-second");
            family.StandardInput.Flush();
            string step="child "+(i+1);
            Check(FixtureReply(family,step+" thread plan").StartsWith("starting "),"missing worker plan");
            Check(FixtureReply(family,step+" thread creation")=="ready","fixture worker failed to start threads");
            Post(edit,0x100,0x74,0);
            Wait(()=>Selected(list)==i+1,"selected fixture did not move to position "+(i+1));
            Thread.Sleep(250);
            CheckRowPixels(list,"process reorder "+i);
        }
        Check(Selected(list)==2,"parent did not follow reordered rows");
        Post(edit,0x100,0x28,0);
        Wait(()=>Selected(list)==0,"select first process from search");
        Thread.Sleep(100);
        CheckRowPixels(list,"search selection");
        Post(list,0x100,0x28,0);
        Wait(()=>Selected(list)==1,"move keyboard selection");
        Thread.Sleep(100);
        CheckRowPixels(list,"keyboard selection");
        Send(head,0x201,1,0xa0014);Send(head,0x202,0,0xa0014);
        SetRate(w,1);
        Console.WriteLine("Reordered rows and selection match a full redraw.");
    }
    static string SearchText(IntPtr edit){
        var s=new System.Text.StringBuilder(513);
        ReadText(edit,0xd,s.Capacity,s);
        return s.ToString();
    }
    static void ChooseRowCommand(IntPtr w,IntPtr list,uint command,char key){
        PostContext(list,0x7b,list,-1);
        IntPtr menu=IntPtr.Zero;
        Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"navigation menu");
        ChooseItem(w,menu,command,key);
        Wait(()=>ProcessMenu(w)==IntPtr.Zero,"dismiss navigation menu");
    }
    // Compare the live heading and footer against the same window forced
    // through a full redraw. Exclude time-varying charts and the edit caret.
    static void CheckSearchPaint(IntPtr w,IntPtr list,IntPtr edit,Process family){
        int dpi=(int)GetDpiForWindow(w),side=(ExpandedNav(w)?174:56)*dpi/96;
        string query=FixtureName;
        foreach(string value in new[]{"","p",query,"pid:"+family.Id,"pid:0 age<0","age>","is:pinned",query}){
            SetText(edit,12,0,value);
            Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"finish incremental search paint");
            using(var live=Painted(w)){
                Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x181),"redraw search");
                using(var full=Painted(w)){
                    foreach(var box in new[]{new Rectangle(side,0,274*dpi/96,60*dpi/96),
                        new Rectangle(0,live.Height-36*dpi/96,310*dpi/96,36*dpi/96)}){
                        for(int y=box.Top;y<box.Bottom;y++)for(int x=box.Left;x<box.Right;x++)
                            if(live.GetPixel(x,y)!=full.GetPixel(x,y))
                                throw new Exception("Search heading or footer differs at "+x+","+y+" after "+value);
                    }
                }
            }
        }
        Check(Count(list)==3,"fixture search restored");
        Console.WriteLine("Incremental search heading and footer match full redraws on a held snapshot.");
    }
    static void CheckFilters(IntPtr w,IntPtr list,IntPtr edit,Process family,string image){
        var filters=GetDlgItem(w,36);
        Check(IsWindowVisible(filters),"quick filter control missing");
        Post(filters,0xf5,0,0);
        IntPtr menu=IntPtr.Zero;
        Wait(()=>(menu=ProcessMenu(w))!=IntPtr.Zero,"quick filter menu");
        Check(GetMenuItemCount(menu)==16&&ContainingMenu(menu,1200)!=IntPtr.Zero,"missing filter presets");
        if(!String.IsNullOrEmpty(image)){
            Thread.Sleep(180);
            Capture(MenuWindow(w),System.IO.Path.ChangeExtension(image,"presets.png"));
        }
        Post(w,0x102,'w',1);
        Wait(()=>SearchText(edit)=="mem>=500MiB","working set preset");
        Check(Send(filters,0xf0,0,0).ToInt32()==1,"filter indicator");
        SetText(edit,12,0,"cpu>");
        Check(Count(list)==0,"partial comparison");
        SetText(edit,12,0,FixtureName+" threads>=1 mem>0MiB");
        Check(Count(list)==3,"compound filter");
        if(!String.IsNullOrEmpty(image)){
            Thread.Sleep(150);
            Capture(w,System.IO.Path.ChangeExtension(image,"filters.png"));
        }
        SetText(edit,12,0,"parent:"+family.Id+" "+FixtureName);
        Check(Count(list)==2,"reported parent filter");
        Post(edit,0x100,0x28,0);
        Wait(()=>Selected(list)>=0,"select child");
        ChooseRowCommand(w,list,38,'a');
        Wait(()=>Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1 && SearchText(edit)=="" && Selected(list)>=0,"parent jump");
        Check(Send(filters,0xf0,0,0).ToInt32()==0,"active indicator after jump");
        SetText(edit,12,0,"pid:"+family.Id);
        Check(Selected(list)>=0,"jump selected the wrong parent");
        Send(GetDlgItem(w,20),0xf5,0,0);
        Check(Count(list)==1&&Selected(list)==0,"exact PID in list");
        ChooseRowCommand(w,list,37,'t');
        Wait(()=>Send(GetDlgItem(w,21),0xf0,0,0).ToInt32()==1 && SearchText(edit)=="" && Selected(list)>=0,"show in tree");
        SetText(edit,12,0,"pid:"+family.Id);
        Send(GetDlgItem(w,20),0xf5,0,0);
        Check(Selected(list)==0,"tree jump lost process");
        SetText(edit,12,0,FixtureName);
        Console.WriteLine("Quick filters, exact PID, compound search, parent and tree navigation passed.");
    }
    static void Hierarchy(IntPtr w,IntPtr list,IntPtr edit,string fixture,string image,bool checkPaint){
        // Background Auto can take the entire five-second wait between scans.
        // This fixture tests row updates and hierarchy, independent of activation.
        SetRate(w,1);
        using(var family=Process.Start(new ProcessStartInfo(fixture){
                UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true})){
            try{
                SetText(edit,12,0,FixtureName);
                Wait(()=>Count(list)==3,"three fixture processes");
                if(checkPaint){
                    // Two captures must describe the same process count. The
                    // desktop can change between them while a live scan runs.
                    int previous=Send(GetDlgItem(w,19),0x147,0,0).ToInt32();
                    SetRate(w,4);
                    try{CheckSearchPaint(w,list,edit,family);}
                    finally{SetRate(w,previous);}
                }
                CheckFilters(w,list,edit,family,image);
                Post(edit,0x100,0x74,0);
                Thread.Sleep(400);
                if(checkPaint){
                    int ids=CellPixels(list,1),memory=CellPixels(list,3);
                    family.StandardInput.WriteLine("grow");
                    family.StandardInput.Flush();
                    Thread.Sleep(200);
                    Post(edit,0x100,0x74,0);
                    Wait(()=>{Thread.Sleep(100);return CellPixels(list,3)!=memory;},"working set cell did not repaint");
                    Check(Count(list)==3&&CellPixels(list,1)==ids,"PID column changed during partial update");
                    Console.WriteLine("Live working set repaint passed.");
                    SetText(edit,12,0,"pid:"+family.Id);
                    Wait(()=>Count(list)==1,"exact fixture parent");
                    Post(edit,0x100,0x28,0);
                    Inspect(w);
                    Wait(()=>IsWindowEnabled(GetDlgItem(w,24)),"details for parent");
                    Thread.Sleep(250);
                    int initial=PrivatePixels(w);
                    family.StandardInput.WriteLine("grow");
                    family.StandardInput.Flush();
                    Thread.Sleep(200);
                    Post(edit,0x100,0x74,0);
                    Wait(()=>{Thread.Sleep(100);return PrivatePixels(w)!=initial;},"private memory did not repaint");
                    Send(GetDlgItem(w,14),0xf5,0,0);
                    SetText(edit,12,0,FixtureName);
                    Console.WriteLine("Live Details private memory repaint passed.");
                    CheckReorder(w,list,edit,family);
                    family.Refresh();
                    string limit="pid:"+family.Id+" threads<"+(family.Threads.Count+2);
                    SetText(edit,12,0,limit);
                    Check(Count(list)==1,"thread filter before growth");
                    Post(edit,0x100,0x28,0);
                    Wait(()=>Selected(list)==0,"select within live filter");
                    PrepareOrder(family);
                    Wait(()=>Count(list)==0 && Selected(list)<0 && !IsWindowVisible(GetDlgItem(w,13)),"live filter did not drop changed row");
                    Check(!family.HasExited,"fixture exited during filter test");
                    SetText(edit,12,0,limit.Replace("<",">="));
                    Check(Count(list)==1 && Selected(list)<0,"live filter revived selection");
                    SetText(edit,12,0,FixtureName);
                    Console.WriteLine("Live filter membership and deselection passed.");
                }
                Send(GetDlgItem(w,21),0xf5,0,0);
                Check(Count(list)>=3,"tree with ancestors");
                if(!String.IsNullOrEmpty(image)) Thread.Sleep(260);
                if(!String.IsNullOrEmpty(image)) Capture(w,System.IO.Path.ChangeExtension(image,"tree.png"));
                Send(GetDlgItem(w,22),0xf5,0,0);
                Check(Count(list)==4,"summary and three matching members");
                if(!String.IsNullOrEmpty(image)) Thread.Sleep(260);
                if(!String.IsNullOrEmpty(image)) Capture(w,System.IO.Path.ChangeExtension(image,"apps.png"));
                // Exercise the disclosure arrow in the first row and restore it.
                int dpi=(int)GetDpiForWindow(w);
                int point=((40*dpi/96)<<16) | (13*dpi/96);
                Post(list,0x201,1,point);Post(list,0x202,0,point);
                Wait(()=>Count(list)==1,"mouse collapse");
                Post(list,0x201,1,point);Post(list,0x202,0,point);
                Wait(()=>Count(list)==4,"mouse expand");
                Wait(()=>ReadyForPlainKey(w),"disclosure click or modifiers still active");
                // The exact row sequence is meaningful only on a stable sort.
                // Live refresh may move the selected PID between two key presses.
                int liveRate=Send(GetDlgItem(w,19),0x147,0,0).ToInt32();
                SetRate(w,4);
                try {
                    Post(edit,0x100,0x28,0);
                    Func<int,bool> settled=target=>Selected(list)==target&&Send(list,0x100c,-1,1).ToInt32()==target&&MenuClosed(w);
                    Wait(()=>settled(1),"search selects and focuses a real matching member");
                    foreach(int expected in new[]{2,3,1}){
                        // Wait for selection notifications and list painting from the previous key.
                        Check(RedrawWindow(list,IntPtr.Zero,IntPtr.Zero,0x100),"settle list before F3");
                        Wait(()=>ReadyForPlainKey(w),"F3 requires mouse release and no modifiers");
                        Check(Post(list,0x100,0x72,0x003d0001)&&Post(list,0x101,0x72,unchecked((int)0xc03d0001)),"post F3");
                        try { Wait(()=>settled(expected),"F3 must skip the group and wrap"); }
                        catch {
                            Console.WriteLine("F3 expected {0}, selected {1}, count {2}, search {3}, focused row {4}, ready {5}, rate {6}",
                                expected,Selected(list),Count(list),SearchText(edit),Send(list,0x100c,-1,1),ReadyForPlainKey(w),Send(GetDlgItem(w,19),0x147,0,0));
                            throw;
                        }
                    }
                    Check(SearchText(edit)==FixtureName,"F3 changed the query");
                } finally { SetRate(w,liveRate); }
                Console.WriteLine("F3 match navigation and wrap passed.");
                CheckMenu(w,list,false,false,false,footer:true,actionable:true);
                Post(list,0x100,0x25,0); // Left to header
                Wait(()=>Send(list,0x100c,-1,2).ToInt32()==0,"group selected");
                CheckMenu(w,list,true,false,false);
                SetText(edit,12,0,"");
                Check(Send(list,0x100c,-1,2).ToInt32()>=0,"group selection survives clearing search");
                // An unrelated process can start or exit above the group. Identify
                // the member by its process-only control and verify the actual
                // group after narrowing the list, instead of saving a row number.
                Post(list,0x100,0x27,0); // Right opens group
                Post(list,0x100,0x27,0); // Right enters first child
                Wait(()=>Selected(list)>0&&IsWindowVisible(GetDlgItem(w,113)),"expanded member");
                Post(list,0x100,0x25,0);
                Wait(()=>Selected(list)>=0&&!IsWindowVisible(GetDlgItem(w,113)),"return to group header");
                CheckMenu(w,list,true,false,false,footer:true);
                SetText(edit,12,0,FixtureName);
                Check(Selected(list)==0,"return to the original fixture group");
                SetText(edit,12,0,"");
                Post(list,0x100,0x25,0); // collapse
                Send(GetDlgItem(w,20),0xf5,0,0);
                Check(Selected(list)<0,"summary cannot turn into a process");
                Console.WriteLine("Tree and Apps checks passed.");
            }finally{
                family.StandardInput.Close();family.WaitForExit(3000);
            }
        }
    }
    [DllImport("user32")] static extern bool GetUpdateRect(IntPtr h,IntPtr rect,bool erase);
    [DllImport("user32", EntryPoint="SendMessageW", CharSet=CharSet.Unicode)]
    static extern IntPtr ReadText(IntPtr w,int msg,int capacity,System.Text.StringBuilder text);
    // Measure the first keyboard selection and the first opening of Details.
    // Wait for the controls and the verified path, then flush pending paints.
    static double FirstUse(IntPtr w,IntPtr target,int key,Func<bool> ready,string exe){
        var watch=Stopwatch.StartNew();
        Check(Post(target,0x100,key,1),"post first-use key");
        while(!ready()){
            if(watch.ElapsedMilliseconds>=5000){
                var list=GetDlgItem(w,11);
                throw new Exception(String.Format("{0} timed out for {1}. Rows {2}, selected {3}, path visible {4}, copy enabled {5}, expected path {6}",
                    key==13?"Details":"Selection",exe,Count(list),Selected(list),IsWindowVisible(GetDlgItem(w,18)),IsWindowEnabled(GetDlgItem(w,17)),
                    String.Equals(SearchText(GetDlgItem(w,18)),exe,StringComparison.OrdinalIgnoreCase)));
            }
            if(watch.ElapsedMilliseconds<25)Thread.Yield();
            else Thread.Sleep(5);
        }
        Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"finish first-use paint");
        Send(w,0,0,0);
        return watch.Elapsed.TotalMilliseconds;
    }
    // Drive only the fixture's controls. Time through the UI thread's
    // completed paint, excluding Desktop Window Manager composition.
    public static double[][] InteractionTimes(string exe,int samples,bool live){
        return MeasureInteractions(exe,samples,live,null);
    }
    static double[][] MeasureInteractions(string exe,int samples,bool live,Action<IntPtr,IntPtr> screen){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            using(var app=new Meter()){
                app.Open(exe);
                var w=app.Window;var edit=GetDlgItem(w,10);var list=GetDlgItem(w,11);
                if(!live)SetRate(w,3);
                var head=Send(list,0x101f,0,0);
                Check(head!=IntPtr.Zero,"missing process header");
                Action sort=()=>{
                    int pt=(10<<16)|(Send(list,0x101d,0,0).ToInt32()+12);
                    Send(head,0x201,1,pt);
                    Send(head,0x202,0,pt);
                };
                Action finish=()=>{
                    Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"finish interaction paint");
                    Send(w,0,0,0);
                };
                var times=new[]{new double[samples],new double[samples],new double[samples]};
                sort();
                for(int i=-2;i<samples;i++){
                    SetText(edit,12,0,"pid:4294967295");
                    Check(Count(list)==0,"reset selection");
                    SetText(edit,12,0,"");
                    int all=Count(list);
                    Check(all>4 && Selected(list)<0,"reset process filter");
                    Send(list,0x1013,all/2,0);
                    finish();
                    if(screen!=null)screen(list,IntPtr.Zero);
                    var t=Stopwatch.StartNew();
                    Check(Post(edit,0x102,'p',1),"post filter");
                    while(SearchText(edit)!="p"||Count(list)>=all){
                        Check(t.ElapsedMilliseconds<5000,"search did not settle");
                        Thread.Yield();
                    }
                    finish();
                    if(screen!=null)screen(list,edit);
                    double filter=t.Elapsed.TotalMilliseconds;
                    int count=Count(list);
                    Check(count>3 && count<all,"expected matching processes");
                    t.Restart();
                    var select=FirstUse(w,edit,0x28,()=>Selected(list)==0 && IsWindowVisible(GetDlgItem(w,13)),exe);
                    if(screen!=null){screen(list,IntPtr.Zero);select=t.Elapsed.TotalMilliseconds;}
                    t.Restart();
                    sort();
                    finish();
                    if(screen!=null)screen(list,IntPtr.Zero);
                    double reverse=t.Elapsed.TotalMilliseconds;
                    // Reversing the PID order moves the same selected instance
                    // to the opposite end. PID 0, if present, always sorts last.
                    int position=Selected(list),total=Count(list);
                    Check(position>=total-2 && position<total,"PID reversal lost selection at "+position+" of "+total);
                    if(i>=0){times[0][i]=filter;times[1][i]=select;times[2][i]=reverse;}
                }
                return times;
            }
        }finally{SetThreadDpiAwarenessContext(old);}
    }
    // Restrict polling to the visible Pulse class owned by this launch.
    // Process.MainWindowHandle enumerates unrelated top-level windows too.
    static IntPtr LaunchWindow(int id){
        IntPtr w=IntPtr.Zero;
        uint owner;
        while((w=FindWindowEx(IntPtr.Zero,w,"Pulse.TaskManager.Window",null))!=IntPtr.Zero){
            GetWindowThreadProcessId(w,out owner);
            if(owner==id&&IsWindowVisible(w))return w;
        }
        return IntPtr.Zero;
    }
    static void WithLaunchFilter(string exe,string query,bool stall,Action<Process,IntPtr,IntPtr,IntPtr,Stopwatch> inspect,bool afterFirst=false){
        using(var p=new Process()){
            p.StartInfo=new ProcessStartInfo(exe,"--search \""+query+"\""){UseShellExecute=false,WindowStyle=ProcessWindowStyle.Hidden};
            if(stall)p.StartInfo.EnvironmentVariables["PULSE_TEST_STALL"]=afterFirst?"2":"1";
            var clock=Stopwatch.StartNew();
            p.Start();
            IntPtr w=IntPtr.Zero;
            try{
                Wait(()=>(w=LaunchWindow(p.Id))!=IntPtr.Zero,"filtered window missing");
                var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
                Check(SearchText(edit)==query,"startup edit did not match requested filter");
                inspect(p,w,list,edit,clock);
            }finally{
                if(w!=IntPtr.Zero&&!p.HasExited)Post(w,0x10,0,0);
                if(!p.HasExited&&!p.WaitForExit(3000)){p.Kill();p.WaitForExit();}
            }
        }
    }
    public static void CheckLaunchFilter(string exe,string trace,int runs,string image,bool showSamples){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            Action<IntPtr,string> shot=(w,name)=>{if(!String.IsNullOrEmpty(image))Capture(w,System.IO.Path.ChangeExtension(image,name+".png"));};
            WithLaunchFilter(exe,"pulse.exe",false,(p,w,list,edit,clock)=>{
                Wait(()=>Count(list)>0&&!GetUpdateRect(list,IntPtr.Zero,false),"initial filtered rows");
                Check(Selected(list)<0,"launch unexpectedly selected a process");
                shot(w,"filter");
                Post(edit,0x102,'x',1);
                Wait(()=>SearchText(edit)=="pulse.exex","launch caret should append");
                Post(edit,0x100,27,1);
                Wait(()=>SearchText(edit)==""&&Count(list)>1,"clear launch filter with Escape");
                SetText(edit,12,0,"pid:"+p.Id);
                Check(Count(list)==1,"exact launch PID");
            });
            Console.WriteLine("PASS launch filter, no automatic selection, Escape and PID lookup");
            if(!String.IsNullOrEmpty(trace)){
                WithLaunchFilter(trace,"pulse",true,(p,w,list,edit,clock)=>{
                    Func<int> status=()=>Send(w,0x8000+600,0,0).ToInt32();
                    Wait(()=>status()==1&&Count(list)>0,"stall after first populated snapshot");
                    var elapsed=Stopwatch.StartNew();
                    Check(Post(edit,0x100,27,1),"clear initial query");
                    Wait(()=>SearchText(edit)==""&&Count(list)>20,"clear while stalled");
                    int all=Count(list);
                    Send(list,0x1013,all-1,0); // LVM_ENSUREVISIBLE
                    Check(Send(list,0x1027,0,0).ToInt32()>0,"scroll while stalled");
                    string query="pid:"+p.Id;
                    foreach(char c in query)Check(Post(edit,0x102,c,1),"post edit during stall");
                    Wait(()=>SearchText(edit)==query&&Count(list)==1,"filter existing table while stalled");
                    Check(Post(edit,0x100,0x28,1),"select during stall");
                    Wait(()=>Selected(list)==0,"keyboard selection during stall");
                    Check(Post(edit,0x100,27,1),"cancel filter");
                    Wait(()=>SearchText(edit)==""&&Count(list)==all&&Selected(list)>=0,"cancel during stall");
                    Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"finish stalled paint");
                    Check(status()==1,"collector resumed before the UI operations finished");
                    double ms=elapsed.Elapsed.TotalMilliseconds;
                    Wait(()=>status()==2,"collector did not resume");
                    SetText(edit,12,0,"pid:"+p.Id+" cpu>=0%");
                    Wait(()=>Count(list)==1,"CPU did not resume after stall");
                    Console.WriteLine("PASS 2 s stall after first snapshot, scroll, filter, select and Escape in {0:F1} ms, CPU resumed",ms);
                },true);
                WithLaunchFilter(trace,"initial-filter",true,(p,w,list,edit,clock)=>{
                    Check(Count(list)==0,"diagnostic first sample arrived before stall");
                    Post(edit,0x100,27,1);
                    Wait(()=>SearchText(edit)=="","clear while stalled");
                    string query="pid:"+p.Id;
                    foreach(char c in query)Post(edit,0x102,c,1);
                    Wait(()=>SearchText(edit)==query&&!GetUpdateRect(edit,IntPtr.Zero,false),"type while stalled");
                    double typed=clock.Elapsed.TotalMilliseconds;
                    int remaining=Count(list);
                    int phase=Send(w,0x8000+600,0,0).ToInt32();
                    Check(typed<2000&&remaining==0&&phase==1,
                        String.Format("search not usable during stall: {0:F1} ms, {1} rows, stall state {2}",typed,remaining,phase));
                    shot(w,"waiting");
                    Wait(()=>Count(list)==1,"first rows must respect the edited filter");
                    Check(clock.Elapsed.TotalMilliseconds>=2000&&SearchText(edit)==query,"diagnostic delay or edit lost");
                    Console.WriteLine("PASS 2 s collector stall, replacement query ready at {0:F1} ms, one PID row at {1:F1} ms",typed,clock.Elapsed.TotalMilliseconds);
                });
                WithLaunchFilter(trace,"no_such_pulse_name_89912",true,(p,w,list,edit,clock)=>{
                    Check(Count(list)==0,"unexpected initial data");
                    Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"finish initial paint");
                    // Sample the central title, which sits under the CPU column.
                    int before=CellPixels(list,2);
                    Wait(()=>Count(list)==0&&CellPixels(list,2)!=before,"waiting to empty result did not repaint");
                    Check(clock.Elapsed.TotalMilliseconds>=2000,"premature empty result");
                    shot(w,"empty");
                    Console.WriteLine("PASS empty result repainted after collector stall");
                });
                WithLaunchFilter(trace,"pulse",true,(p,w,list,edit,clock)=>{
                    Wait(()=>Send(w,0x8000+600,0,0).ToInt32()==1,"collector did not enter close-test stall");
                    Check(Count(list)==0,"stall required for close check");
                    long posted=clock.ElapsedMilliseconds;
                    Check(Post(w,0x10,0,0),"post close during stall");
                    bool exited=p.WaitForExit(1400);
                    long end=clock.ElapsedMilliseconds;
                    Console.WriteLine("Close during stall | posted at {0} ms, waited {1} ms, visible {2}, exited {3}",
                        posted,end-posted,IsWindowVisible(w),exited);
                    Check(exited&&end<2000,"exit did not complete within stalled startup budget");
                    Console.WriteLine("PASS close during stalled startup in {0} ms from launch",end);
                });
            }
            // One bounded, busy thread in this test process. Pulse must have
            // positive CPU for this exact PID before the filtered row exists.
            var timings=BusyTimes(exe,runs,String.IsNullOrEmpty(image)?null:shot,null);
            if(showSamples)Console.WriteLine("Busy PID samples (ms) "+String.Join(" ",Array.ConvertAll(timings,v=>v.ToString("F2"))));
            Array.Sort(timings);
            Console.WriteLine("Busy PID first positive CPU row | {0} launches | median {1:F1} ms | p95 {2:F1} ms | max {3:F1} ms",runs,(timings[(runs-1)/2]+timings[runs/2])/2,timings[(int)Math.Ceiling(runs*0.95)-1],timings[runs-1]);
        }finally{SetThreadDpiAwarenessContext(old);}
    }
    static double[] BusyTimes(string exe,int runs,Action<IntPtr,string> shot,Action<IntPtr,IntPtr> screen){
        var timings=new double[runs];
        string cpuQuery;
        using(var owner=Process.GetCurrentProcess())cpuQuery="pid:"+owner.Id+" cpu>0%";
        if(shot!=null){
            WithLaunchFilter(exe,cpuQuery,false,(p,w,list,edit,clock)=>{
                if(Count(list)==0)shot(w,"cpu");
            });
        }
        for(int i=0;i<runs;i++){
            using(var stop=new ManualResetEventSlim(false)){
                var busy=new Thread(()=>{var limit=Stopwatch.StartNew();while(!stop.IsSet&&limit.ElapsedMilliseconds<6000)Thread.SpinWait(2000);});
                busy.IsBackground=true;
                busy.Start();
                try{
                    WithLaunchFilter(exe,cpuQuery,false,(p,w,list,edit,clock)=>{
                        Wait(()=>Count(list)==1&&!GetUpdateRect(list,IntPtr.Zero,false)&&Count(list)==1,"no positive CPU sample for busy fixture PID");
                        if(screen!=null)screen(list,edit);
                        timings[i]=clock.Elapsed.TotalMilliseconds;
                    });
                }finally{stop.Set();busy.Join();}
            }
        }
        return timings;
    }
    public static double[] Startup(string exe,bool search,bool inspect){
        return MeasureStartup(exe,search,inspect,null);
    }
    sealed class LaunchTrace {
        public readonly string Log;
        public LaunchTrace(string log){Log=log;}
        public long Begin;
        public double Input;
    }
    static double LaunchMs(long begin){
        return (Stopwatch.GetTimestamp()-begin)*1000.0/Stopwatch.Frequency;
    }
    static double[] MeasureStartup(string exe,bool search,bool inspect,Action<IntPtr,IntPtr> screen,LaunchTrace trace=null){
        using(var p=new Process()){
            p.StartInfo=new ProcessStartInfo(exe){UseShellExecute=false,WindowStyle=ProcessWindowStyle.Hidden};
            if(trace!=null){
                p.StartInfo.EnvironmentVariables["PULSE_STARTUP_LOG"]=trace.Log;
                p.StartInfo.EnvironmentVariables["PULSE_TRACE_SEARCH"]="1";
            }
            long begin=Stopwatch.GetTimestamp();
            p.Start();
            var spawn=LaunchMs(begin);
            IntPtr w=IntPtr.Zero;
            try{
                Wait(()=>(w=LaunchWindow(p.Id))!=IntPtr.Zero,"window missing");
                var visible=LaunchMs(begin);
                var list=GetDlgItem(w,11);
                Wait(()=>Count(list)>0,"no data");
                var ready=LaunchMs(begin);
                if(!search)return new[]{ready,spawn,visible};
                var edit=GetDlgItem(w,10);
                int all=Count(list);
                // Pulse itself matches. Post a character through the message loop
                // so this works without injecting keyboard input into other apps.
                if(trace!=null){trace.Begin=begin;trace.Input=LaunchMs(begin);}
                Check(Post(edit,0x102,'p',1),"post search character");
                var text=new System.Text.StringBuilder(8);
                Wait(()=>{
                    ReadText(edit,0xd,text.Capacity,text);
                    if(text.ToString()!="p")return false;
                    int matches=Count(list);
                    if(matches<1||matches>=all)return false;
                    if(GetUpdateRect(edit,IntPtr.Zero,false)||GetUpdateRect(list,IntPtr.Zero,false))return false;
                    // BeginPaint clears the update region. Wait for the UI thread
                    // to respond again in case it was still drawing the rows.
                    return Count(list)==matches;
                },"first search did not settle");
                var filtered=LaunchMs(begin);
                if(screen!=null){
                    screen(list,edit);
                    var desktop=LaunchMs(begin);
                    if(trace!=null)Check(Send(w,0x8000+601,0,0).ToInt64()==1,
                        "No search trace. Use the matching diagnostic build.");
                    return new[]{ready,desktop,spawn,visible,filtered};
                }
                if(!inspect)return new[]{ready,filtered,spawn,visible};
                Check(SetText(edit,12,0,"pid:"+p.Id)!=IntPtr.Zero && Count(list)==1,"select Pulse by PID");
                Check(RedrawWindow(w,IntPtr.Zero,IntPtr.Zero,0x180),"paint PID filter");
                var select=FirstUse(w,edit,0x28,()=>IsWindowVisible(GetDlgItem(w,13))&&IsWindowVisible(GetDlgItem(w,113)),exe);
                Check(Selected(list)==0,"first selection identity");
                // The path arrives asynchronously. Wait for the expected identity
                // inside the timed interval, then verify it again after painting.
                Func<bool> pathReady=()=>IsWindowVisible(GetDlgItem(w,18))&&IsWindowEnabled(GetDlgItem(w,17))&&
                    String.Equals(SearchText(GetDlgItem(w,18)),exe,StringComparison.OrdinalIgnoreCase);
                var details=FirstUse(w,list,13,pathReady,exe);
                Check(pathReady(),"first Details path changed after paint for "+exe);
                return new[]{ready,filtered,select,details,spawn,visible};
            }finally{
                if(w!=IntPtr.Zero)Post(w,0x10,0,0);
                if(!p.WaitForExit(3000)){p.Kill();p.WaitForExit();}
            }
        }
    }
    public static void Run(string exe,int seconds,string image,string fixture,bool checkPaint){
        var old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        Process p = new Process();
        p.StartInfo=new ProcessStartInfo(exe){UseShellExecute=false,WindowStyle=ProcessWindowStyle.Hidden};
        Stopwatch t=Stopwatch.StartNew();
        p.Start();
        IntPtr w=IntPtr.Zero;
        try {
            Wait(()=>{p.Refresh();w=p.MainWindowHandle;return w!=IntPtr.Zero;},"window missing");
            var list=GetDlgItem(w,11);var edit=GetDlgItem(w,10);
            Wait(()=>Count(list)>0,"no data");
            Console.WriteLine("First nonempty list query after {0} ms, {1} rows",t.ElapsedMilliseconds,Count(list));
            Check(!IsWindowVisible(GetDlgItem(w,13)),"Actions visible without selection");
            if(!String.IsNullOrEmpty(image)){
                Thread.Sleep(2400);
                Capture(w,System.IO.Path.ChangeExtension(image,"overview.png"));
                if((Options(w,29)&3)==0){
                    SwitchTheme(w);
                    Thread.Sleep(1100);
                    Capture(w,System.IO.Path.ChangeExtension(image,"alternate.png"));
                    Options(w,29,'s');
                }
            }
            SetText(edit,12,0,"pulse_no_match_45678");
            Check(Count(list)==0,"no-match filter");
            SetText(edit,12,0,"pulse_no_match_456789");
            Check(Count(list)==0 && IsWindowVisible(GetDlgItem(w,23)),"extend empty result");
            SetText(edit,12,0,"pulse.ex");
            Check(Count(list)>0,"backspace restores matches");
            SetText(edit,12,0,"PULSE.EXE");
            Check(Count(list)>=1,"case-insensitive name");
            SetText(edit,12,0,p.Id.ToString());
            Check(Count(list)>=1,"PID filter");
            Post(edit,0x100,0x28,0);
            Wait(()=>Selected(list)>=0,"keyboard selection");
            int selectedBefore=Selected(list);
            SetText(edit,12,0," "+p.Id.ToString()+" ");
            Check(Selected(list)==selectedBefore && IsWindowVisible(GetDlgItem(w,13)),"unchanged results lost selection");
            CheckMenu(w,list,false,false,true,true);
            SetText(edit,12,0,p.Id.ToString());
            Wait(()=>Count(list)>=1,"restore target after menu");
            CheckMenu(w,list,false,true,true);
            Wait(()=>IsWindowVisible(GetDlgItem(w,18)) && IsWindowEnabled(GetDlgItem(w,17)),"details and path");
            Wait(()=>IsWindowVisible(GetDlgItem(w,24))&&IsWindowEnabled(GetDlgItem(w,24)),"open location unavailable");
            Console.WriteLine("Mouse and keyboard menu checks passed.");
            CheckMenu(w,list,false,false,false,footer:true);
            Options(w,27,'f');
            Check((Options(w,27)&8)!=0,"freeze order");
            Options(w,28,'t');
            Check((Options(w,28,'t')&8)!=0,"always on top");
            Check((Options(w,28)&8)==0,"unpin");
            Thread.Sleep(1200);
            Check(IsWindowEnabled(GetDlgItem(w,17)),"selection across refresh");
            if(checkPaint){CheckGraphs(w);CheckButtons(w);}
            Capture(w,image);
            if((Options(w,29)&3)==0){
                int original=Send(list,0x1000,0,0).ToInt32();
                bool dark=(original&255)<128;
                if(!String.IsNullOrEmpty(image)) Capture(w,System.IO.Path.ChangeExtension(image,dark?"dark.png":"light.png"));
                SwitchTheme(w);
                Thread.Sleep(250);
                Check(((Send(list,0x1000,0,0).ToInt32()&255)<128)!=dark,"theme switch");
                Check(IsWindowEnabled(GetDlgItem(w,17))&&Selected(list)>=0,"theme changed action state");
                if(checkPaint){CheckGraphs(w);CheckButtons(w);}
                if(!String.IsNullOrEmpty(image)) Capture(w,System.IO.Path.ChangeExtension(image,dark?"light.png":"dark.png"));
                Options(w,29,'s');
                Check((Options(w,29)&8)!=0,"use system theme");
                Check(Send(list,0x1000,0,0).ToInt32()==original,"theme restore");
                Console.WriteLine("Light and dark theme checks passed.");
            }
            SetText(edit,12,0,"pulse_no_match_45678");
            Check(!IsWindowEnabled(GetDlgItem(w,17))&&Selected(list)<0&&!IsWindowEnabled(GetDlgItem(w,24)),"filtered target still actionable");
            if(!String.IsNullOrEmpty(image)){
                Thread.Sleep(150);
                Capture(w,System.IO.Path.ChangeExtension(image,"empty.png"));
            }
            Send(GetDlgItem(w,23),0xf5,0,0);
            Check(Count(list)>1&&!IsWindowVisible(GetDlgItem(w,23)),"clear search control");
            SetText(edit,12,0,"pulse_no_match_45678");
            Post(edit,0x100,0x1b,0);
            Wait(()=>Count(list)>1&&!IsWindowVisible(GetDlgItem(w,23)),"Escape clears filter");
            var header=Send(list,0x101f,0,0);
            Check(header!=IntPtr.Zero, "missing list header");
            // Name column click must sort and release frozen order.
            Send(header,0x201,1,0xa0014);
            Send(header,0x202,0,0xa0014);
            Check((Options(w,27)&8)==0,"header click");
            Send(GetDlgItem(w,14),0xf5,0,0);
            Hierarchy(w,list,edit,fixture,image,checkPaint);
            var filters=new double[100];
            for(int i=0;i<100;i++){
                var timer=Stopwatch.StartNew();
                SetText(edit,12,0,i%2==0?"pulse.exe":"");
                filters[i]=timer.Elapsed.TotalMilliseconds;
            }
            Array.Sort(filters);
            Console.WriteLine("Synchronous filter time p50 {0:F3} ms, p95 {1:F3} ms (excludes paint)",filters[49],filters[94]);
            Send(header,0x201,1,0xa0014);Send(header,0x202,0,0xa0014);
            Check(Send(header,0x1200,0,0).ToInt32()==6,"peak CPU column");
            SetRate(w,1);
            Thread.Sleep(500);
            Measure(p,seconds,"Every 1 s");
            Send(GetDlgItem(w,21),0xf5,0,0);
            Measure(p,Math.Max(3,seconds/2),"Tree 1 s");
            Send(GetDlgItem(w,22),0xf5,0,0);
            Measure(p,Math.Max(3,seconds/2),"Apps 1 s");
            Send(GetDlgItem(w,20),0xf5,0,0);
            SetRate(w,2);
            Post(edit,0x100,0x74,0); // F5
            Thread.Sleep(500);
            Measure(p,seconds,"Every 5 s");
            if(!String.IsNullOrEmpty(image)){
                SetText(edit,12,0,"host.exe");
                Thread.Sleep(400);
                Capture(w,System.IO.Path.ChangeExtension(image,"history.png"));
                SetText(edit,12,0,"");
            }
            SetRate(w,0);
            Post(w,0x112,0xf020,0);
            Thread.Sleep(500);
            Measure(p,3,"Minimized");
            Post(w,0x112,0xf120,0);Thread.Sleep(600);
            Check(Count(list)>1,"restore");
            Console.WriteLine("Smoke test passed.");
        }finally{
            if(w!=IntPtr.Zero)Post(w,0x10,0,0);
            if(!p.WaitForExit(3000)){p.Kill();p.WaitForExit();}
            p.Dispose();
            SetThreadDpiAwarenessContext(old);
        }
    }
}
