using System;
using System.IO;
using System.Windows.Forms;

namespace EchoGit2
{
    internal static class Program
    {
        private static string LogPath
        {
            get { return Path.Combine(Path.GetTempPath(), "echogit2-crash.txt"); }
        }

        private static void Log(string text)
        {
            try { File.AppendAllText(LogPath, DateTime.Now.ToString("s") + "  " + text + Environment.NewLine); }
            catch { }
        }

        [STAThread]
        private static void Main(string[] args)
        {
            AppDomain.CurrentDomain.UnhandledException += delegate(object sender, UnhandledExceptionEventArgs e)
            {
                Log("UNHANDLED: " + e.ExceptionObject);
            };

            try
            {
                Theme.Init();
                GitClient.GitExe = GitClient.FindGit();

                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                Application.SetUnhandledExceptionMode(UnhandledExceptionMode.CatchException);
                Application.ThreadException += delegate(object sender, System.Threading.ThreadExceptionEventArgs e)
                {
                    Log("THREAD: " + e.Exception);
                    try { MessageBox.Show(e.Exception.ToString(), AppInfo.Name + " \u2014 unexpected error"); }
                    catch { }
                };

                string start = args.Length > 0 ? args[0] : null;
                Application.Run(new MainForm(start));
            }
            catch (Exception ex)
            {
                Log("FATAL: " + ex);
                try { MessageBox.Show(ex.ToString(), AppInfo.Name + " \u2014 failed to start"); }
                catch { }
            }
        }
    }
}
