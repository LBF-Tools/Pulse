using System;
using System.Runtime.InteropServices;
using System.Reflection;

[assembly: AssemblyTitle("Pulse activity test")]
[assembly: AssemblyProduct("Pulse integration tests")]
[assembly: AssemblyCompany("Local fixture")]
[assembly: AssemblyFileVersion("1.2.3.4")]
[assembly: AssemblyVersion("1.0.0.0")]

public static class ActivityFixture {
    [DllImport("d3d11.dll")]
    static extern int D3D11CreateDevice(IntPtr adapter,int driver,IntPtr software,uint flags,
        IntPtr levels,uint count,uint sdk,out IntPtr device,out int feature,out IntPtr context);
    // Vtable order and buffer layout from the Windows SDK's d3d11.h.
    [StructLayout(LayoutKind.Sequential)]
    struct BufferDesc {public int bytes,usage,bind,cpu,misc,stride;}
    delegate int CreateBuffer(IntPtr self,ref BufferDesc desc,IntPtr initial,out IntPtr buffer);
    delegate void CopyResource(IntPtr self,IntPtr dst,IntPtr src);
    delegate void Flush(IntPtr self);
    static T Method<T>(IntPtr obj,int slot){
        return (T)(object)Marshal.GetDelegateForFunctionPointer(Marshal.ReadIntPtr(Marshal.ReadIntPtr(obj),slot*IntPtr.Size),typeof(T));
    }
    static void Work(IntPtr device,IntPtr context){
        var create=Method<CreateBuffer>(device,3);
        var copy=Method<CopyResource>(context,47);
        var flush=Method<Flush>(context,111);
        var desc=new BufferDesc{bytes=4*1024*1024};
        IntPtr a=IntPtr.Zero,b=IntPtr.Zero;
        try{
            Marshal.ThrowExceptionForHR(create(device,ref desc,IntPtr.Zero,out a));
            Marshal.ThrowExceptionForHR(create(device,ref desc,IntPtr.Zero,out b));
            var elapsed=System.Diagnostics.Stopwatch.StartNew();
            while(elapsed.ElapsedMilliseconds<4400){
                for(int i=0;i<3;i++){copy(context,b,a);copy(context,a,b);}
                flush(context);
                System.Threading.Thread.Sleep(20);
            }
        }finally{
            if(b!=IntPtr.Zero)Marshal.Release(b);
            if(a!=IntPtr.Zero)Marshal.Release(a);
        }
    }
    public static void Main(){
        IntPtr device,context;
        int level;
        int hr=D3D11CreateDevice(IntPtr.Zero,1,IntPtr.Zero,0,IntPtr.Zero,0,7,out device,out level,out context);
        Console.WriteLine(hr>=0?"hardware":"no GPU");
        try{
            string line;
            while((line=Console.ReadLine())!=null){
                if(line=="draw"&&hr>=0)Work(device,context);
                Console.WriteLine("awake");
            }
        }finally{
            if(context!=IntPtr.Zero)Marshal.Release(context);
            if(device!=IntPtr.Zero)Marshal.Release(device);
        }
    }
}
