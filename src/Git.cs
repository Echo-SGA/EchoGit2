using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Threading.Tasks;

namespace EchoGit2
{
    internal sealed class GitResult
    {
        public int Code;
        public string Out = "";
        public string Err = "";
        public bool TimedOut;

        public bool Ok { get { return Code == 0 && !TimedOut; } }

        public string Text
        {
            get
            {
                string o = (Out ?? "").TrimEnd();
                string e = (Err ?? "").TrimEnd();
                if (o.Length == 0) return e;
                if (e.Length == 0) return o;
                return o + "\n" + e;
            }
        }
    }

    internal sealed class ChangeItem
    {
        public string Path;
        public string OrigPath;
        public char X;
        public char Y;

        public bool Staged { get { return X != '.' && X != '?' && X != ' '; } }
        public bool Unstaged { get { return Y != '.' && Y != ' '; } }
        public bool Untracked { get { return X == '?' && Y == '?'; } }
        public bool Conflicted
        {
            get
            {
                return X == 'U' || Y == 'U' || (X == 'A' && Y == 'A') || (X == 'D' && Y == 'D');
            }
        }

        public char DisplayCode
        {
            get
            {
                if (Untracked) return '?';
                if (Conflicted) return 'U';
                if (Staged) return X;
                return Y;
            }
        }
    }

    internal sealed class RepoStatus
    {
        public string Branch = "";
        public string Upstream = "";
        public int Ahead;
        public int Behind;
        public bool Detached;
        public List<ChangeItem> Items = new List<ChangeItem>();

        public int StagedCount
        {
            get
            {
                int n = 0;
                foreach (ChangeItem c in Items) if (c.Staged) n++;
                return n;
            }
        }

        public int UnstagedCount
        {
            get
            {
                int n = 0;
                foreach (ChangeItem c in Items) if (c.Unstaged || c.Untracked) n++;
                return n;
            }
        }
    }

    internal sealed class CommitInfo
    {
        public string Hash;
        public string Short;
        public string Author;
        public string When;
        public string Subject;
    }

    internal sealed class GitClient
    {
        public string RepoPath = "";
        public static string GitExe = "git";

        public static string FindGit()
        {
            string pf = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
            string pf86 = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);
            string[] candidates = new string[]
            {
                Path.Combine(pf, @"Git\cmd\git.exe"),
                Path.Combine(pf86, @"Git\cmd\git.exe"),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\Git\cmd\git.exe")
            };
            foreach (string c in candidates)
            {
                try { if (File.Exists(c)) return c; }
                catch { }
            }
            return "git";
        }

        public static string Quote(string s)
        {
            if (s == null) return "\"\"";
            return "\"" + s.Replace("\\", "\\\\").Replace("\"", "\\\"") + "\"";
        }

        private ProcessStartInfo StartInfo(string args, bool interactive)
        {
            ProcessStartInfo psi = new ProcessStartInfo(GitExe, "-c core.quotepath=false -c color.ui=false " + args);
            psi.UseShellExecute = false;
            psi.CreateNoWindow = true;
            psi.RedirectStandardOutput = true;
            psi.RedirectStandardError = true;
            psi.RedirectStandardInput = true;
            psi.StandardOutputEncoding = new UTF8Encoding(false);
            psi.StandardErrorEncoding = new UTF8Encoding(false);
            psi.WorkingDirectory = string.IsNullOrEmpty(RepoPath) ? Environment.CurrentDirectory : RepoPath;
            try
            {
                psi.EnvironmentVariables["GIT_PAGER"] = "cat";
                psi.EnvironmentVariables["PAGER"] = "cat";
                psi.EnvironmentVariables["GIT_TERMINAL_PROMPT"] = interactive ? "1" : "0";
                psi.EnvironmentVariables["GCM_INTERACTIVE"] = interactive ? "auto" : "never";
                psi.EnvironmentVariables["LANG"] = "en_US.UTF-8";
                psi.EnvironmentVariables["GIT_EDITOR"] = "true";
                psi.EnvironmentVariables["GIT_SEQUENCE_EDITOR"] = "true";
            }
            catch { }
            return psi;
        }

        public GitResult Run(string args)
        {
            return Run(args, 120000, null);
        }

        public GitResult Run(string args, int timeoutMs, string stdin)
        {
            GitResult res = new GitResult();
            try
            {
                using (Process p = new Process())
                {
                    p.StartInfo = StartInfo(args, false);
                    p.Start();
                    if (stdin != null)
                    {
                        p.StandardInput.Write(stdin);
                        p.StandardInput.Flush();
                    }
                    p.StandardInput.Close();
                    Task<string> so = p.StandardOutput.ReadToEndAsync();
                    Task<string> se = p.StandardError.ReadToEndAsync();
                    if (!p.WaitForExit(timeoutMs))
                    {
                        res.TimedOut = true;
                        try { p.Kill(); } catch { }
                    }
                    Task.WaitAll(new Task[] { so, se }, 5000);
                    res.Out = so.IsCompleted ? so.Result : "";
                    res.Err = se.IsCompleted ? se.Result : "";
                    res.Code = res.TimedOut ? -1 : p.ExitCode;
                }
            }
            catch (Exception ex)
            {
                res.Code = -1;
                res.Err = ex.Message;
            }
            return res;
        }

        public static string ResolveRoot(string path)
        {
            try
            {
                ProcessStartInfo psi = new ProcessStartInfo(GitExe, "rev-parse --show-toplevel");
                psi.UseShellExecute = false;
                psi.CreateNoWindow = true;
                psi.RedirectStandardOutput = true;
                psi.RedirectStandardError = true;
                psi.StandardOutputEncoding = new UTF8Encoding(false);
                psi.WorkingDirectory = path;
                using (Process p = Process.Start(psi))
                {
                    string o = p.StandardOutput.ReadToEnd();
                    p.StandardError.ReadToEnd();
                    p.WaitForExit(15000);
                    if (p.ExitCode != 0) return null;
                    string root = o.Trim();
                    return root.Length > 0 ? root : null;
                }
            }
            catch
            {
                return null;
            }
        }

        public static string Version()
        {
            try
            {
                ProcessStartInfo psi = new ProcessStartInfo(GitExe, "--version");
                psi.UseShellExecute = false;
                psi.CreateNoWindow = true;
                psi.RedirectStandardOutput = true;
                using (Process p = Process.Start(psi))
                {
                    string o = p.StandardOutput.ReadToEnd().Trim();
                    p.WaitForExit(5000);
                    return o;
                }
            }
            catch
            {
                return "";
            }
        }

        public RepoStatus GetStatus()
        {
            RepoStatus st = new RepoStatus();
            GitResult r = Run("status --porcelain=v2 -z --untracked-files=all --branch");
            if (!r.Ok)
            {
                st.Branch = "?";
                return st;
            }
            string[] parts = r.Out.Split('\0');
            for (int i = 0; i < parts.Length; i++)
            {
                string t = parts[i];
                if (t.Length == 0) continue;
                char kind = t[0];
                if (kind == '#')
                {
                    string body = t.Substring(2);
                    if (body.StartsWith("branch.head "))
                    {
                        st.Branch = body.Substring(12);
                        if (st.Branch == "(detached)") st.Detached = true;
                    }
                    else if (body.StartsWith("branch.upstream "))
                    {
                        st.Upstream = body.Substring(16);
                    }
                    else if (body.StartsWith("branch.ab "))
                    {
                        string[] ab = body.Substring(10).Split(' ');
                        if (ab.Length == 2)
                        {
                            int v;
                            if (int.TryParse(ab[0].TrimStart('+'), out v)) st.Ahead = v;
                            if (int.TryParse(ab[1].TrimStart('-'), out v)) st.Behind = v;
                        }
                    }
                    continue;
                }
                if (kind == '?')
                {
                    ChangeItem ci = new ChangeItem();
                    ci.Path = t.Substring(2);
                    ci.X = '?';
                    ci.Y = '?';
                    st.Items.Add(ci);
                    continue;
                }
                if (kind == '!') continue;
                if (kind == '1')
                {
                    string[] f = SplitN(t, ' ', 9);
                    if (f.Length >= 9)
                    {
                        ChangeItem ci = new ChangeItem();
                        ci.X = f[1].Length > 0 ? f[1][0] : '.';
                        ci.Y = f[1].Length > 1 ? f[1][1] : '.';
                        ci.Path = f[8];
                        st.Items.Add(ci);
                    }
                    continue;
                }
                if (kind == '2')
                {
                    string[] f = SplitN(t, ' ', 10);
                    if (f.Length >= 10)
                    {
                        ChangeItem ci = new ChangeItem();
                        ci.X = f[1].Length > 0 ? f[1][0] : '.';
                        ci.Y = f[1].Length > 1 ? f[1][1] : '.';
                        ci.Path = f[9];
                        if (i + 1 < parts.Length)
                        {
                            ci.OrigPath = parts[i + 1];
                            i++;
                        }
                        st.Items.Add(ci);
                    }
                    continue;
                }
                if (kind == 'u')
                {
                    string[] f = SplitN(t, ' ', 11);
                    if (f.Length >= 11)
                    {
                        ChangeItem ci = new ChangeItem();
                        ci.X = 'U';
                        ci.Y = 'U';
                        ci.Path = f[10];
                        st.Items.Add(ci);
                    }
                }
            }
            return st;
        }

        private static string[] SplitN(string s, char sep, int count)
        {
            string[] all = s.Split(new char[] { sep }, count);
            return all;
        }

        public List<CommitInfo> GetLog(int count)
        {
            List<CommitInfo> list = new List<CommitInfo>();
            GitResult r = Run("log -n " + count + " --date=relative --pretty=format:%H%x1f%h%x1f%an%x1f%ar%x1f%s");
            if (!r.Ok || r.Out.Trim().Length == 0) return list;
            string[] lines = r.Out.Replace("\r", "").Split('\n');
            foreach (string line in lines)
            {
                if (line.Length == 0) continue;
                string[] f = line.Split('\x1f');
                if (f.Length < 5) continue;
                CommitInfo c = new CommitInfo();
                c.Hash = f[0];
                c.Short = f[1];
                c.Author = f[2];
                c.When = f[3];
                c.Subject = f[4];
                list.Add(c);
            }
            return list;
        }

        public List<string> GetBranches()
        {
            List<string> list = new List<string>();
            GitResult r = Run("for-each-ref --sort=-committerdate --format=%(refname:short) refs/heads");
            if (!r.Ok) return list;
            string[] lines = r.Out.Replace("\r", "").Split('\n');
            foreach (string line in lines)
            {
                string s = line.Trim();
                if (s.Length > 0) list.Add(s);
            }
            return list;
        }

        public string DiffWorktree(string path)
        {
            return Run("diff --no-color --no-ext-diff -- " + Quote(path)).Out;
        }

        public string DiffCached(string path)
        {
            return Run("diff --cached --no-color --no-ext-diff -- " + Quote(path)).Out;
        }

        public string DiffUntracked(string path)
        {
            GitResult r = Run("diff --no-index --no-color -- /dev/null " + Quote(path));
            if (r.Out.Trim().Length > 0) return r.Out;
            try
            {
                string full = Path.Combine(RepoPath, path);
                FileInfo fi = new FileInfo(full);
                if (fi.Length > 1024 * 1024) return "(binary or large file)";
                string[] lines = File.ReadAllLines(full);
                StringBuilder sb = new StringBuilder();
                sb.Append("diff --git a/").Append(path).Append(" b/").Append(path).Append('\n');
                sb.Append("new file mode 100644\n--- /dev/null\n+++ b/").Append(path).Append('\n');
                sb.Append("@@ -0,0 +1,").Append(lines.Length).Append(" @@\n");
                foreach (string l in lines) sb.Append('+').Append(l).Append('\n');
                return sb.ToString();
            }
            catch (Exception ex)
            {
                return ex.Message;
            }
        }

        public string ShowCommit(string hash)
        {
            return Run("show --no-color --no-ext-diff --format=fuller --stat --patch " + hash + " --").Out;
        }

        public string ShowFileAtHead(string path)
        {
            return Run("show HEAD:" + Quote(path)).Out;
        }

        public bool HasHead()
        {
            return Run("rev-parse --verify HEAD").Ok;
        }

        public GitResult Stage(string path)
        {
            return Run("add -A -- " + Quote(path));
        }

        public GitResult Unstage(string path)
        {
            if (HasHead()) return Run("reset -q HEAD -- " + Quote(path));
            return Run("rm --cached -r -q -- " + Quote(path));
        }

        /// <summary>
        /// Unmerged index entries for one path: the three stages of a conflict
        /// (1 = common base, 2 = current side, 3 = incoming side). A missing stage
        /// means that side deleted the file.
        /// </summary>
        public List<int> StageInfo(string path)
        {
            List<int> stages = new List<int>();
            GitResult r = Run("ls-files -u -- " + Quote(path));
            if (!r.Ok) return stages;
            foreach (string line in r.Out.Replace("\r", "").Split('\n'))
            {
                // Format: "mode hash stage<TAB>path"
                string[] f = line.Trim().Split(new char[] { ' ', '\t' }, 4);
                if (f.Length < 4) continue;
                int stage;
                if (int.TryParse(f[2], out stage) && stage >= 1 && stage <= 3 && !stages.Contains(stage))
                    stages.Add(stage);
            }
            stages.Sort();
            return stages;
        }

        public string StageBlob(string path, int stage, out bool ok)
        {
            GitResult r = Run("cat-file blob :" + stage + ":" + Quote(path));
            ok = r.Ok;
            return r.Out;
        }

        public GitResult StageBlobWrite(string path, int stage)
        {
            return Run("checkout -- " + stage + " -- " + Quote(path));
        }

        public GitResult CheckoutSide(string path, bool ours)
        {
            return Run((ours ? "checkout --ours -- " : "checkout --theirs -- ") + Quote(path));
        }

        public GitResult RemovePath(string path)
        {
            return Run("rm -f -- " + Quote(path));
        }

        public string CurrentBranch()
        {
            GitResult r = Run("rev-parse --abbrev-ref HEAD");
            if (!r.Ok) return "";
            return r.Out.Trim();
        }

        public GitResult Discard(ChangeItem item)
        {
            if (item.Untracked)
            {
                try
                {
                    string full = Path.Combine(RepoPath, item.Path);
                    if (Directory.Exists(full)) Directory.Delete(full, true);
                    else File.Delete(full);
                    GitResult ok = new GitResult();
                    return ok;
                }
                catch (Exception ex)
                {
                    GitResult bad = new GitResult();
                    bad.Code = -1;
                    bad.Err = ex.Message;
                    return bad;
                }
            }
            return Run("checkout -- " + Quote(item.Path));
        }
    }
}
