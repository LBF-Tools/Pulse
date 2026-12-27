using System;
using System.Drawing;
using System.Threading;
using System.Windows.Forms;

// A real, off-screen window with a deliberately stalled message loop.
sealed class HungFixture : Form {
    protected override bool ShowWithoutActivation { get { return true; } }
    [STAThread] static void Main() {
        using (var form = new HungFixture {
            Text = "Pulse responsiveness fixture", ShowInTaskbar = false,
            FormBorderStyle = FormBorderStyle.None, StartPosition = FormStartPosition.Manual,
            Bounds = new Rectangle(-12000, -12000, 80, 80)
        }) {
            form.Shown += delegate {
                Console.WriteLine("ready");
                var worker = new Thread(delegate() {
                    if (Console.ReadLine() != "stall") return;
                    form.Invoke(new Action(delegate {
                        Console.WriteLine("blocked");
                        Console.ReadLine();
                        Console.WriteLine("recovered");
                    }));
                    Console.ReadLine();
                    form.BeginInvoke(new Action(form.Close));
                });
                worker.IsBackground = true;
                worker.Start();
            };
            Application.Run(form);
        }
    }
}
