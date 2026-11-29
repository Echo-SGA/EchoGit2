using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace EchoGit2
{
    internal sealed class ConsolePanel : Panel
    {
        private readonly RichScroll output;
        private readonly Panel inputBar;
        private readonly DarkTextBox input;
        private readonly FlatButton stop;
        private readonly FlatButton clear;
        private readonly Label prompt;
        private readonly Label hint;
        private readonly Label cwd;
        private readonly List<FlatButton> quick = new List<FlatButton>();

        public event EventHandler CommandFinished;

        private readonly List<string> history = new List<string>();
        private int histIndex;
        private string draft = "";
        private Process proc;
        private bool running;
        private int lineStart;
        private Color curColor = Theme.Text;
        private string workDir = "";

        private const int WM_SETREDRAW = 0x000B;

        [DllImport("user32.dll", CharSet = CharSet.Auto)]
        private static extern IntPtr SendMessage(IntPtr hWnd, int msg, IntPtr wParam, IntPtr lParam);

        /// <summary>Convenience alias for the console text surface.</summary>
        private RichTextBox Out
        {
            get { return output.Box; }
        }

        public ConsolePanel()
        {
            BackColor = Theme.ConsoleBg;
            Padding = new Padding(0);

            output = new RichScroll(false, true);
            output.BackColor = Theme.ConsoleBg;
            output.Box.ReadOnly = true;
            output.Box.BorderStyle = BorderStyle.None;
            output.Box.ForeColor = Theme.Text;
            output.Box.Font = Theme.Mono;
            output.Box.DetectUrls = false;
            output.Box.HideSelection = false;
            output.Box.ShortcutsEnabled = true;
            output.Box.KeyDown += OnOutputKeyDown;

            inputBar = new Panel();
            inputBar.BackColor = Theme.Surface;
            inputBar.Paint += delegate(object s, PaintEventArgs e)
            {
                Theme.Line(e.Graphics, 0, 0, inputBar.Width, 0, Theme.Border);
            };

            prompt = new Label();
            prompt.Text = "\u276F";
            prompt.ForeColor = Theme.Accent;
            prompt.Font = new Font("Segoe UI", 11f);
            prompt.TextAlign = ContentAlignment.MiddleCenter;
            prompt.BackColor = Theme.Surface;

            input = new DarkTextBox(false);
            input.Placeholder = "Type a command \u2014 git or shell.  \u2191\u2193 history, Ctrl+C stops";
            input.Inner.KeyDown += OnInputKeyDown;

            stop = new FlatButton("Stop", BtnKind.Danger);
            stop.Small = true;
            stop.Visible = false;
            stop.Click += delegate { StopProcess(); };

            clear = new FlatButton("Clear", BtnKind.Subtle);
            clear.Small = true;
            clear.Click += delegate { ClearOutput(); };

            hint = new Label();
            hint.Text = "Enter runs \u00B7 \u2191\u2193 history \u00B7 Ctrl+C stops \u00B7 full shell: pipes, flags and stdin all work";
            hint.ForeColor = Theme.Faint;
            hint.Font = Theme.UiSmall;
            hint.BackColor = Theme.Surface;
            hint.AutoSize = false;
            hint.TextAlign = ContentAlignment.MiddleLeft;

            cwd = new Label();
            cwd.Text = "";
            cwd.ForeColor = Theme.Faint;
            cwd.Font = Theme.MonoSmall;
            cwd.BackColor = Theme.Surface;
            cwd.TextAlign = ContentAlignment.MiddleRight;
            cwd.AutoSize = false;

            AddQuick("status", "git status");
            AddQuick("log", "git log --oneline -20");
            AddQuick("fetch", "git fetch --progress");
            AddQuick("pull", "git pull --progress --no-edit");
            AddQuick("push", "git push --progress");

            inputBar.Controls.Add(prompt);
            inputBar.Controls.Add(input);
            inputBar.Controls.Add(stop);
            inputBar.Controls.Add(clear);
            inputBar.Controls.Add(hint);
            inputBar.Controls.Add(cwd);
            foreach (FlatButton b in quick) inputBar.Controls.Add(b);

            Controls.Add(output);
            Controls.Add(inputBar);
        }

        private void AddQuick(string text, string command)
        {
            FlatButton b = new FlatButton(text, BtnKind.Subtle);
            b.Small = true;
            b.Tag = command;
            b.Click += async delegate
            {
                await RunCommandAsync((string)b.Tag);
            };
            quick.Add(b);
        }

        public string WorkDir
        {
            get { return workDir; }
            set
            {
                workDir = value == null ? "" : value;
                cwd.Text = workDir;
                cwd.Visible = workDir.Length > 0;
                LayoutBar();
            }
        }

        public void FocusInput()
        {
            input.Inner.Focus();
        }

        public void ClearOutput()
        {
            output.ClearText();
            lineStart = 0;
            curColor = Theme.Text;
            Out.SelectionStart = 0;
            Out.SelectionLength = 0;
        }

        public void Banner()
        {
            ClearOutput();
            WriteLine(AppInfo.Name + " console", Theme.Accent);
            WriteLine("Working directory: " + (workDir.Length > 0 ? workDir : "(none)"), Theme.Muted);
            WriteLine("Any command works here \u2014 git or Windows shell. Output streams live, and stdin is forwarded while a command runs.", Theme.Faint);
            WriteLine("", Theme.Text);
        }

        public void EchoCommand(string cmd)
        {
            EnsureLineStart();
            Write("> ", Theme.Accent);
            Write("git " + cmd, Theme.Text);
            NewLine();
            ScrollToEnd();
        }

        public void Note(string text, bool error)
        {
            WriteLine(text, error ? Theme.Red : Theme.Faint);
        }

        public async Task<int> RunCommandAsync(string command)
        {
            string cmd = (command ?? "").Trim();
            if (cmd.Length == 0) return 0;
            if (running)
            {
                WriteLine("A command is already running \u2014 press Stop first.", Theme.Yellow);
                return -1;
            }

            if (cmd.Equals("clear", StringComparison.OrdinalIgnoreCase) || cmd.Equals("cls", StringComparison.OrdinalIgnoreCase))
            {
                ClearOutput();
                return 0;
            }
            if (cmd.Equals("cd", StringComparison.OrdinalIgnoreCase))
            {
                WriteLine(workDir, Theme.Muted);
                return 0;
            }
            if (cmd.StartsWith("cd ", StringComparison.OrdinalIgnoreCase))
            {
                string dir = cmd.Substring(3).Trim().Trim('"');
                try
                {
                    string full = System.IO.Path.IsPathRooted(dir) ? dir : System.IO.Path.Combine(workDir, dir);
                    full = System.IO.Path.GetFullPath(full);
                    if (System.IO.Directory.Exists(full))
                    {
                        workDir = full;
                        cwd.Text = workDir;
                        WriteLine(workDir, Theme.Muted);
                    }
                    else WriteLine("Not a directory: " + dir, Theme.Red);
                }
                catch (Exception ex) { WriteLine(ex.Message, Theme.Red); }
                return 0;
            }

            AddHistory(cmd);
            EnsureLineStart();
            Write("> ", Theme.Accent);
            Write(cmd, Theme.Text);
            NewLine();
            ScrollToEnd();

            ProcessStartInfo psi = new ProcessStartInfo("cmd.exe", "/d /s /c \"chcp 65001>nul & " + cmd + "\"");
            psi.UseShellExecute = false;
            psi.CreateNoWindow = true;
            psi.RedirectStandardOutput = true;
            psi.RedirectStandardError = true;
            psi.RedirectStandardInput = true;
            psi.StandardOutputEncoding = new UTF8Encoding(false);
            psi.StandardErrorEncoding = new UTF8Encoding(false);
            if (workDir.Length > 0) psi.WorkingDirectory = workDir;
            try
            {
                psi.EnvironmentVariables["GIT_PAGER"] = "cat";
                psi.EnvironmentVariables["PAGER"] = "cat";
                psi.EnvironmentVariables["GIT_TERMINAL_PROMPT"] = "1";
                psi.EnvironmentVariables["GIT_FLUSH"] = "1";
                psi.EnvironmentVariables["TERM"] = "dumb";
            }
            catch { }

            Process p = new Process();
            p.StartInfo = psi;
            try
            {
                p.Start();
            }
            catch (Exception ex)
            {
                WriteLine(ex.Message, Theme.Red);
                return -1;
            }

            proc = p;
            running = true;
            UpdateRunningUi();
            DateTime started = DateTime.Now;

            Task r1 = Task.Run(delegate { Pump(p.StandardOutput, false); });
            Task r2 = Task.Run(delegate { Pump(p.StandardError, true); });
            await Task.Run(delegate
            {
                p.WaitForExit();
                Task.WaitAll(new Task[] { r1, r2 }, 4000);
            });

            int code = 0;
            try { code = p.ExitCode; } catch { }
            p.Dispose();
            proc = null;
            running = false;
            UpdateRunningUi();

            // The user may have scrolled up while the command streamed; keep their place
            // rather than dragging the view to the bottom when the command finishes.
            bool follow = output.AtBottom;
            int keepY = output.ScrollY;

            if (lineStart < Out.TextLength) NewLine();
            double secs = (DateTime.Now - started).TotalSeconds;
            if (code != 0)
                WriteLine("\u2716 exit " + code + "   (" + secs.ToString("0.0") + "s)", Theme.Red, follow, keepY);
            else
                WriteLine("\u2713 done   (" + secs.ToString("0.0") + "s)", Color.FromArgb(90, 140, 100), follow, keepY);
            if (CommandFinished != null) CommandFinished(this, EventArgs.Empty);
            return code;
        }

        private void Pump(System.IO.StreamReader reader, bool isErr)
        {
            char[] buf = new char[2048];
            try
            {
                int n;
                while ((n = reader.Read(buf, 0, buf.Length)) > 0)
                {
                    string text = new string(buf, 0, n);
                    if (!IsHandleCreated) break;
                    BeginInvoke((Action)delegate { AppendChunk(text, isErr); });
                }
            }
            catch
            {
            }
        }

        private void AppendChunk(string s, bool isErr)
        {
            if (string.IsNullOrEmpty(s)) return;
            bool follow = output.AtBottom;
            int keepY = output.ScrollY;
            Color baseColor = isErr ? Color.FromArgb(222, 182, 182) : Theme.Text;
            curColor = baseColor;
            SendMessage(Out.Handle, WM_SETREDRAW, IntPtr.Zero, IntPtr.Zero);
            try
            {
                int i = 0;
                StringBuilder run = new StringBuilder();
                while (i < s.Length)
                {
                    char ch = s[i];
                    if (ch == '\x1b')
                    {
                        FlushRun(run, baseColor);
                        i = ParseAnsi(s, i);
                        continue;
                    }
                    if (ch == '\r')
                    {
                        FlushRun(run, baseColor);
                        if (i + 1 < s.Length && s[i + 1] == '\n')
                        {
                            NewLine();
                            i += 2;
                            continue;
                        }
                        EraseCurrentLine();
                        i++;
                        continue;
                    }
                    if (ch == '\n')
                    {
                        FlushRun(run, baseColor);
                        NewLine();
                        i++;
                        continue;
                    }
                    if (ch == '\b')
                    {
                        FlushRun(run, baseColor);
                        Backspace();
                        i++;
                        continue;
                    }
                    run.Append(ch);
                    i++;
                }
                FlushRun(run, baseColor);
            }
            finally
            {
                SendMessage(Out.Handle, WM_SETREDRAW, (IntPtr)1, IntPtr.Zero);
                Out.Invalidate();
            }
            TrimOutput(follow, ref keepY);
            KeepView(follow, keepY);
        }

        private void FlushRun(StringBuilder run, Color baseColor)
        {
            if (run.Length == 0) return;
            Write(run.ToString(), curColor.A == 0 ? baseColor : curColor);
            run.Length = 0;
        }

        private int ParseAnsi(string s, int i)
        {
            int j = i + 1;
            if (j >= s.Length) return s.Length;
            if (s[j] == '[')
            {
                j++;
                int start = j;
                while (j < s.Length && !(s[j] >= '@' && s[j] <= '~')) j++;
                if (j >= s.Length) return s.Length;
                char final = s[j];
                string body = s.Substring(start, j - start);
                if (final == 'm') ApplySgr(body);
                return j + 1;
            }
            return j + 1;
        }

        private void ApplySgr(string body)
        {
            if (body.Length == 0) { curColor = Theme.Text; return; }
            string[] parts = body.Split(';');
            foreach (string p in parts)
            {
                int v;
                if (!int.TryParse(p, out v)) continue;
                if (v == 0) curColor = Theme.Text;
                else if (v == 1) { }
                else if (v == 39) curColor = Theme.Text;
                else if (v == 31 || v == 91) curColor = Theme.Red;
                else if (v == 32 || v == 92) curColor = Theme.Green;
                else if (v == 33 || v == 93) curColor = Theme.Yellow;
                else if (v == 34 || v == 94) curColor = Theme.Accent;
                else if (v == 35 || v == 95) curColor = Theme.Purple;
                else if (v == 36 || v == 96) curColor = Color.FromArgb(120, 210, 220);
                else if (v == 37 || v == 97) curColor = Theme.Text;
                else if (v == 90) curColor = Theme.Muted;
            }
        }

        private void Write(string text, Color color)
        {
            if (string.IsNullOrEmpty(text)) return;
            int len = Out.TextLength;
            Out.SelectionStart = len;
            Out.SelectionLength = 0;
            Out.SelectionColor = color;
            Out.SelectedText = text;
        }

        public void WriteLine(string text, Color color)
        {
            WriteLine(text, color, output.AtBottom, output.ScrollY);
        }

        private void WriteLine(string text, Color color, bool follow, int keepY)
        {
            EnsureLineStart();
            Write(text, color);
            NewLine();
            KeepView(follow, keepY);
        }

        private void NewLine()
        {
            int len = Out.TextLength;
            Out.SelectionStart = len;
            Out.SelectionLength = 0;
            Out.SelectionColor = curColor;
            Out.SelectedText = "\n";
            lineStart = Out.TextLength;
        }

        private void EnsureLineStart()
        {
            if (lineStart > Out.TextLength) lineStart = Out.TextLength;
        }

        private void EraseCurrentLine()
        {
            EnsureLineStart();
            int len = Out.TextLength - lineStart;
            if (len <= 0) return;
            Out.Select(lineStart, len);
            Out.SelectedText = "";
            Out.SelectionStart = lineStart;
            Out.SelectionLength = 0;
        }

        private void Backspace()
        {
            if (Out.TextLength <= lineStart) return;
            Out.Select(Out.TextLength - 1, 1);
            Out.SelectedText = "";
        }

        private void ScrollToEnd()
        {
            output.ScrollToBottom();
        }

        private void KeepView(bool follow, int keepY)
        {
            if (follow)
            {
                output.ScrollToBottom();
                return;
            }
            output.ScrollY = Math.Max(0, keepY);
            output.AnchorCaretInView();
        }

        private void TrimOutput(bool follow, ref int keepY)
        {
            if (Out.TextLength <= 250000) return;
            int cut = 120000;
            Out.Select(0, cut);
            Out.SelectedText = "";
            lineStart = Math.Max(0, lineStart - cut);
            keepY = Math.Max(0, keepY - cut);
            KeepView(follow, keepY);
        }

        private void OnOutputKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Control && e.KeyCode == Keys.C) e.SuppressKeyPress = true;
        }

        private async void OnInputKeyDown(object sender, KeyEventArgs e)
        {
            if (e.KeyCode == Keys.Enter && !e.Shift)
            {
                e.SuppressKeyPress = true;
                string text = input.Text;
                input.Text = "";
                if (running) SendStdin(text);
                else await RunCommandAsync(text);
                return;
            }
            if (e.Control && e.KeyCode == Keys.C)
            {
                e.SuppressKeyPress = true;
                if (running) StopProcess();
                return;
            }
            if (e.KeyCode == Keys.Up)
            {
                e.SuppressKeyPress = true;
                if (history.Count == 0) return;
                if (histIndex == history.Count) draft = input.Text;
                if (histIndex > 0) histIndex--;
                input.Text = history[histIndex];
                input.Inner.SelectionStart = input.Text.Length;
                return;
            }
            if (e.KeyCode == Keys.Down)
            {
                e.SuppressKeyPress = true;
                if (histIndex >= history.Count) return;
                histIndex++;
                input.Text = histIndex == history.Count ? draft : history[histIndex];
                input.Inner.SelectionStart = input.Text.Length;
                return;
            }
        }

        private void AddHistory(string cmd)
        {
            if (history.Count == 0 || history[history.Count - 1] != cmd) history.Add(cmd);
            if (history.Count > 200) history.RemoveAt(0);
            histIndex = history.Count;
            draft = "";
        }

        private void SendStdin(string line)
        {
            if (proc == null) return;
            try
            {
                proc.StandardInput.Write(line + "\r\n");
                proc.StandardInput.Flush();
                EnsureLineStart();
                Write("\u2192 " + line, Theme.Faint);
                NewLine();
                ScrollToEnd();
            }
            catch (Exception ex)
            {
                WriteLine("stdin: " + ex.Message, Theme.Red);
            }
        }

        private void StopProcess()
        {
            Process p = proc;
            if (p == null) return;
            try
            {
                ProcessStartInfo psi = new ProcessStartInfo("taskkill", "/T /F /PID " + p.Id);
                psi.UseShellExecute = false;
                psi.CreateNoWindow = true;
                using (Process killer = Process.Start(psi))
                {
                    if (killer != null) killer.WaitForExit(3000);
                }
            }
            catch
            {
                try { p.Kill(); } catch { }
            }
            Note("Stopped by user.", true);
        }

        private void UpdateRunningUi()
        {
            stop.Visible = running;
            prompt.ForeColor = running ? Theme.Yellow : Theme.Accent;
            LayoutBar();
        }

        protected override void OnResize(EventArgs e)
        {
            base.OnResize(e);
            int barH = Theme.S(88);
            if (inputBar != null)
            {
                inputBar.SetBounds(0, Height - barH, Width, barH);
                output.SetBounds(0, 0, Width, Height - barH);
                LayoutBar();
            }
        }

        private void LayoutBar()
        {
            if (inputBar == null) return;
            int pad = Theme.S(14);
            int inputH = Theme.S(36);
            int y = Theme.S(10);
            int buttonsW = 0;
            clear.SetBounds(0, 0, Theme.S(60), Theme.S(26));
            stop.SetBounds(0, 0, Theme.S(60), Theme.S(26));
            int clearW = Theme.S(58);
            int stopW = running ? Theme.S(58) : 0;
            buttonsW = clearW + stopW + (running ? Theme.S(8) : 0);

            clear.SetBounds(inputBar.Width - pad - clearW, y + Theme.S(5), clearW, Theme.S(26));
            if (running) stop.SetBounds(clear.Left - Theme.S(8) - stopW, y + Theme.S(5), stopW, Theme.S(26));

            prompt.SetBounds(pad - Theme.S(2), y, Theme.S(20), inputH);
            int inputX = pad + Theme.S(20);
            int inputW = Math.Max(Theme.S(120), inputBar.Width - inputX - pad - buttonsW - Theme.S(12));
            input.SetBounds(inputX, y, inputW, inputH);

            int qx = pad;
            int qy = y + inputH + Theme.S(9);
            foreach (FlatButton b in quick)
            {
                Size sz = b.GetPreferredSize(Size.Empty);
                b.SetBounds(qx, qy, sz.Width, Theme.S(24));
                qx += sz.Width + Theme.S(6);
            }
            hint.SetBounds(qx + Theme.S(8), qy, Math.Max(Theme.S(60), inputBar.Width - qx - pad - Theme.S(8)), Theme.S(24));
            cwd.SetBounds(inputBar.Width - pad - Theme.S(320), qy, Theme.S(320), Theme.S(24));
            hint.Visible = inputBar.Width > Theme.S(760);
            cwd.Visible = workDir.Length > 0 && inputBar.Width > Theme.S(1100);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing && proc != null)
            {
                try { proc.Kill(); } catch { }
            }
            base.Dispose(disposing);
        }
    }
}
