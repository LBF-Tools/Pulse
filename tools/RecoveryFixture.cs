// Standalone disposable document for a moderated comparison. Every command
// targets this process only. The parent's input pipe controls its lifetime.
using System;
using System.Diagnostics;
using System.Drawing;
using System.Threading;
using System.Windows.Forms;

sealed class RecoveryFixture : Form {
    protected override bool ShowWithoutActivation { get { return true; } }
    volatile bool released;
    volatile bool working;
    void Listen() {
        try {
            string cmd;
            while((cmd=Console.ReadLine())!=null) {
                if(cmd=="finish") break;
                if(cmd=="busy"&&!working){
                    working=true;
                    new Thread(()=>{
                        var timer=Stopwatch.StartNew();
                        while(working&&timer.ElapsedMilliseconds<90000)Thread.SpinWait(25000);
                        working=false;
                    }) { IsBackground=true }.Start();
                    Console.WriteLine("busy");
                } else if(cmd=="idle"){
                    working=false;
                    Console.WriteLine("idle");
                } else if(cmd=="stall"){
                    released=false;
                    BeginInvoke(new Action(()=>{
                        Console.WriteLine("stalled");
                        var limit=Stopwatch.StartNew();
                        while(!released&&limit.ElapsedMilliseconds<90000)Thread.Sleep(80);
                        Console.WriteLine("responsive");
                    }));
                } else if(cmd=="release"){
                    released=true;
                }
            }
        } catch(System.IO.IOException) {
            // The controller closed its pipe.
        } catch(InvalidOperationException) {
            // The document has already closed.
        } finally {
            working=false;
            released=true;
            try { BeginInvoke(new Action(Close)); } catch(InvalidOperationException){}
        }
    }

    [STAThread] static void Main(string[] args) {
        if(args.Length!=1||(args[0]!="Orchid"&&args[0]!="Maple"))return;
        Application.EnableVisualStyles();
        using(var form=new RecoveryFixture()){
            form.Text=args[0]+" - Pulse practice";
            form.ClientSize=new Size(342,112);
            form.StartPosition=FormStartPosition.Manual;
            var bounds=Screen.PrimaryScreen.WorkingArea;
            form.Location=new Point(bounds.Left+30,bounds.Top+(args[0]=="Orchid"?40:224));
            form.Controls.Add(new Label {
                Text="Disposable practice document\r\n\r\nNo files or unsaved work are open.",
                Font=SystemFonts.MessageBoxFont, Dock=DockStyle.Fill, TextAlign=ContentAlignment.MiddleCenter
            });
            form.Shown+=(s,e)=>{
                Console.WriteLine("ready");
                new Thread(form.Listen) {IsBackground=true}.Start();
            };
            Application.Run(form);
        }
    }
}