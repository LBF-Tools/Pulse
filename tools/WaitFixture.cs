using System;
using System.Threading;
using System.Runtime.InteropServices;

// One real mutex dependency, always released on input or pipe closure.
class WaitFixture {
    [DllImport("kernel32")] static extern uint WaitForSingleObject(IntPtr handle,uint ms);
    static void Main(){
        using(var mutex=new Mutex(true)){
            var waiter=new Thread(delegate(){
                if(WaitForSingleObject(mutex.SafeWaitHandle.DangerousGetHandle(),60000)==0)
                    mutex.ReleaseMutex();
            });
            waiter.Name="Preview worker";
            waiter.IsBackground=true;
            waiter.Start();
            Console.WriteLine("ready");
            Console.ReadLine();
            mutex.ReleaseMutex();
            waiter.Join(2000);
            Console.WriteLine("released");
            Console.ReadLine();
        }
    }
}
