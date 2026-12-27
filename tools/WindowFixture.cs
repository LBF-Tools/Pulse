using System;
using System.Diagnostics;
using System.Threading;
using System.Windows.Forms;

// Two documents on one UI thread exercise window-level selection.
sealed class WindowFixture : Form {
    protected override bool ShowWithoutActivation { get { return true; } }
    [STAThread] static void Main(){
        string suffix=" - Sample Studio "+Process.GetCurrentProcess().Id;
        using(var notes=new WindowFixture{Text="Project notes"+suffix})
        using(var draft=new WindowFixture{Text="Budget draft"+suffix,WindowState=FormWindowState.Minimized}){
            notes.Shown+=(sender,args)=>{
                draft.Show();
                Console.WriteLine("ready");
                var reader=new Thread(()=>{
                    string command;
                    while((command=Console.ReadLine())!=null){
                        if(command=="rename"){
                            notes.Invoke(new Action(()=>draft.Text="Revised plan"+suffix));
                            Console.WriteLine("renamed");
                        }else if(command=="minimize"){
                            notes.Invoke(new Action(()=>draft.WindowState=FormWindowState.Minimized));
                            Console.WriteLine("minimized");
                        }
                    }
                    notes.BeginInvoke(new Action(()=>notes.Close()));
                });
                reader.IsBackground=true;
                reader.Start();
            };
            Application.Run(notes);
        }
    }
}
