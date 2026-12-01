using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Text;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace EchoGit2
{
    public sealed partial class MainForm
    {
        private int savedSplit;
        private string helpLang = "";

        private static string DataDir
        {
            get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), AppInfo.Name); }
        }

        private static string RecentFile
        {
            get { return Path.Combine(DataDir, "recent.txt"); }
        }

        private static string SettingsFile
        {
            get { return Path.Combine(DataDir, "settings.txt"); }
        }

        private static void EnsureDataDir()
        {
            try
            {
                if (Directory.Exists(DataDir)) return;
                Directory.CreateDirectory(DataDir);
                // Carry over settings and recent repositories from the previous name.
                string oldDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "EasyGit");
                if (!Directory.Exists(oldDir)) return;
                foreach (string name in new string[] { "settings.txt", "recent.txt" })
                {
                    try
                    {
                        string src = Path.Combine(oldDir, name);
                        string dst = Path.Combine(DataDir, name);
                        if (File.Exists(src) && !File.Exists(dst)) File.Copy(src, dst);
                    }
                    catch { }
                }
            }
            catch { }
        }

        private List<string> ReadRecent()
        {
            List<string> list = new List<string>();
            try
            {
                if (!File.Exists(RecentFile)) return list;
                foreach (string line in File.ReadAllLines(RecentFile))
                {
                    string s = line.Trim();
                    if (s.Length > 0 && !list.Contains(s)) list.Add(s);
                }
            }
            catch { }
            return list;
        }

        private void AddRecent(string path)
        {
            List<string> list = ReadRecent();
            list.RemoveAll(delegate(string s) { return string.Equals(s, path, StringComparison.OrdinalIgnoreCase); });
            list.Insert(0, path);
            if (list.Count > 12) list.RemoveRange(12, list.Count - 12);
            try
            {
                EnsureDataDir();
                File.WriteAllLines(RecentFile, list.ToArray());
            }
            catch { }
            RefreshRecent();
        }

        private void RemoveRecent(string path)
        {
            List<string> list = ReadRecent();
            list.RemoveAll(delegate(string s) { return string.Equals(s, path, StringComparison.OrdinalIgnoreCase); });
            try { File.WriteAllLines(RecentFile, list.ToArray()); }
            catch { }
            RefreshRecent();
        }

        private void RefreshRecent()
        {
            if (recentList == null) return;
            List<ListRow> rows = new List<ListRow>();
            foreach (string p in ReadRecent())
            {
                ListRow r = new ListRow();
                string name = Path.GetFileName(p.TrimEnd('\\'));
                r.Text = name.Length == 0 ? p : name;
                r.Sub = p;
                r.Badge = "\u25CF";
                r.BadgeColor = Directory.Exists(p) ? Theme.Accent : Theme.Faint;
                r.Tag = p;
                rows.Add(r);
            }
            recentList.SetRows(rows);
        }

        private void OpenRecentSelected()
        {
            ListRow r = recentList.SelectedRow;
            if (r == null) return;
            OpenRepo((string)r.Tag, true);
        }

        private void ShowRecentMenu(Point at)
        {
            ListRow r = recentList.SelectedRow;
            if (r == null) return;
            string path = (string)r.Tag;
            DarkMenu m = new DarkMenu();
            m.AddItem("Open", delegate { OpenRepo(path, true); });
            m.AddItem("Remove from list", delegate { RemoveRecent(path); });
            m.Show(recentList, at);
        }

        private void LoadSettings()
        {
            EnsureDataDir();
            try
            {
                if (!File.Exists(SettingsFile)) return;
                foreach (string line in File.ReadAllLines(SettingsFile))
                {
                    int eq = line.IndexOf('=');
                    if (eq <= 0) continue;
                    string k = line.Substring(0, eq).Trim();
                    string v = line.Substring(eq + 1).Trim();
                    if (k == "w") { int w; if (int.TryParse(v, out w) && w > 400) Width = w; }
                    else if (k == "h") { int h; if (int.TryParse(v, out h) && h > 300) Height = h; }
                    else if (k == "max" && v == "1") WindowState = FormWindowState.Maximized;
                    else if (k == "split") { int d; if (int.TryParse(v, out d)) savedSplit = d; }
                    else if (k == "helpLang") helpLang = (v == "ru" || v == "en") ? v : "";
                }
            }
            catch { }
        }

        private string LoadLastRepo()
        {
            try
            {
                if (!File.Exists(SettingsFile)) return null;
                foreach (string line in File.ReadAllLines(SettingsFile))
                {
                    if (line.StartsWith("lastRepo="))
                    {
                        string p = line.Substring(9).Trim();
                        return p.Length > 0 && Directory.Exists(p) ? p : null;
                    }
                }
            }
            catch { }
            return null;
        }

        private void SaveSettings()
        {
            try
            {
                EnsureDataDir();
                StringBuilder sb = new StringBuilder();
                sb.AppendLine("lastRepo=" + (repo == null ? "" : repo));
                sb.AppendLine("w=" + (WindowState == FormWindowState.Normal ? Width : RestoreBounds.Width));
                sb.AppendLine("h=" + (WindowState == FormWindowState.Normal ? Height : RestoreBounds.Height));
                sb.AppendLine("max=" + (WindowState == FormWindowState.Maximized ? "1" : "0"));
                try { sb.AppendLine("split=" + split.SplitterDistance); }
                catch { }
                sb.AppendLine("helpLang=" + helpLang);
                File.WriteAllText(SettingsFile, sb.ToString());
            }
            catch { }
        }

        private async Task<GitResult> RunGit(string args, string okMessage)
        {
            if (repo == null || busy) return null;
            string root = repo;
            console.EchoCommand(args);
            SetWorking(true, "Running git\u2026");
            GitResult r = null;
            await Task.Run(delegate
            {
                GitClient g = new GitClient();
                g.RepoPath = root;
                r = g.Run(args);
            });
            SetWorking(false, null);
            if (r == null) return null;
            if (!r.Ok)
            {
                console.Note(r.Text, true);
                Dialogs.Error(this, "Git error", "git " + FirstWord(args) + " failed.", r.Text);
            }
            else if (okMessage != null)
            {
                Toast(okMessage, false);
            }
            return r;
        }

        private static string FirstWord(string s)
        {
            int i = s.IndexOf(' ');
            return i < 0 ? s : s.Substring(0, i);
        }

        private async void StageSelected()
        {
            ChangeTag tag = SelectedTag();
            if (tag == null || tag.Staged) return;
            GitResult r = await RunGit("add -A -- " + GitClient.Quote(tag.Item.Path), "Staged");
            if (r != null && r.Ok) RefreshAll(false);
        }

        private async void UnstageSelected()
        {
            ChangeTag tag = SelectedTag();
            if (tag == null || !tag.Staged) return;
            if (repo == null) return;
            string root = repo;
            console.EchoCommand("reset -q HEAD -- " + GitClient.Quote(tag.Item.Path));
            SetWorking(true, "Unstaging\u2026");
            GitResult r = null;
            await Task.Run(delegate
            {
                GitClient g = new GitClient();
                g.RepoPath = root;
                r = g.Unstage(tag.Item.Path);
            });
            SetWorking(false, null);
            if (r != null && !r.Ok)
            {
                console.Note(r.Text, true);
                Dialogs.Error(this, "Git error", "Could not unstage this file.", r.Text);
            }
            RefreshAll(false);
        }

        private async void StageAll()
        {
            if (status == null || status.Items.Count == 0)
            {
                Toast("Nothing to stage", false);
                return;
            }
            GitResult r = await RunGit("add -A", "Staged all changes");
            if (r != null && r.Ok) RefreshAll(false);
        }

        private async void DiscardSelected()
        {
            ChangeTag tag = SelectedTag();
            if (tag == null || tag.Staged) return;
            ChangeItem item = tag.Item;
            string what = item.Untracked ? "Delete the untracked file" : "Discard all changes in";
            bool ok = Dialogs.Confirm(this, item.Untracked ? "Delete file" : "Discard changes",
                what + " \"" + item.Path + "\"?\n\nThis cannot be undone.", item.Untracked ? "Delete" : "Discard", true);
            if (!ok) return;
            if (repo == null) return;

            string root = repo;
            console.EchoCommand((item.Untracked ? "delete " : "checkout -- ") + GitClient.Quote(item.Path));
            SetWorking(true, "Discarding\u2026");
            GitResult r = null;
            await Task.Run(delegate
            {
                GitClient g = new GitClient();
                g.RepoPath = root;
                r = g.Discard(item);
            });
            SetWorking(false, null);
            if (r != null && !r.Ok)
            {
                console.Note(r.Text, true);
                Dialogs.Error(this, "Could not discard", "The file could not be restored.", r.Text);
            }
            else Toast(item.Untracked ? "File deleted" : "Changes discarded", false);
            RefreshAll(false);
        }

        private async void Commit()
        {
            if (repo == null || busy) return;
            string msg = commitBox.Text.Trim();
            bool amend = chkAmend.Checked;
            if (msg.Length == 0 && !amend)
            {
                Toast("Write a commit message first", true);
                commitBox.Inner.Focus();
                return;
            }
            if (!amend && (status == null || status.StagedCount == 0))
            {
                Toast("Stage some changes first", true);
                return;
            }

            string args = amend ? (msg.Length > 0 ? "commit --amend -F -" : "commit --amend --no-edit") : "commit -F -";
            string stdin = msg.Length > 0 ? msg + "\n" : null;
            string root = repo;
            console.EchoCommand(args);
            SetWorking(true, "Committing\u2026");
            GitResult r = null;
            await Task.Run(delegate
            {
                GitClient g = new GitClient();
                g.RepoPath = root;
                r = g.Run(args, 120000, stdin);
            });
            SetWorking(false, null);

            if (r == null) return;
            if (!r.Ok)
            {
                console.Note(r.Text, true);
                string text = r.Text;
                if (text.IndexOf("nothing to commit", StringComparison.OrdinalIgnoreCase) >= 0)
                {
                    Toast("Nothing staged to commit", true);
                    return;
                }
                Dialogs.Error(this, "Commit failed", "Git could not create the commit.", text);
                return;
            }

            commitBox.Text = "";
            chkAmend.Checked = false;
            Toast("Commit created", false);
            RefreshAll(false);
        }

        private void ShowBranchMenu()
        {
            if (repo == null) return;
            DarkMenu m = new DarkMenu();
            m.AddItem("New branch\u2026", delegate { NewBranch(); });
            m.AddItem("Fetch all", delegate { Fetch(); });
            m.AddSeparator();
            string cur = status == null ? "" : status.Branch;
            foreach (string b in branches)
            {
                string name = b;
                m.AddItem(name, name == cur, delegate { Checkout(name); });
            }
            if (branches.Count == 0) m.AddItem("(no branches)", delegate { });
            m.Show(btnBranch, new Point(0, btnBranch.Height + Theme.S(4)));
        }

        private async void Checkout(string branch)
        {
            if (branch == null || status == null || branch == status.Branch) return;
            GitResult r = await RunGit("checkout " + GitClient.Quote(branch), "Switched to " + branch);
            if (r != null && r.Ok) RefreshAll(false);
        }

        private async void NewBranch()
        {
            string name = Dialogs.Prompt(this, "New branch", "Create a new branch from the current HEAD.\nName it without spaces:", "");
            if (name == null) return;
            name = name.Trim();
            if (name.Length == 0) return;
            if (name.IndexOf(' ') >= 0)
            {
                Dialogs.Error(this, "Invalid name", "Branch names cannot contain spaces.", null);
                return;
            }
            GitResult r = await RunGit("checkout -b " + GitClient.Quote(name), "Created branch " + name);
            if (r != null && r.Ok) RefreshAll(false);
        }

        private async void Fetch()
        {
            await ConsoleRun("git fetch --progress", "Fetch complete");
        }

        private async void Pull()
        {
            await ConsoleRun("git pull --progress --no-edit", "Pull complete");
        }

        private async void Push()
        {
            if (status == null) return;
            string cmd;
            if (!status.Detached && string.IsNullOrEmpty(status.Upstream) && status.Branch.Length > 0)
                cmd = "git push -u origin " + GitClient.Quote(status.Branch) + " --progress";
            else
                cmd = "git push --progress";
            await ConsoleRun(cmd, "Push complete");
        }

        private async Task ConsoleRun(string cmd, string okText)
        {
            if (repo == null || busy) return;
            SwitchTab(2);
            SetWorking(true, "Running\u2026");
            int code = await console.RunCommandAsync(cmd);
            SetWorking(false, null);
            if (code == 0) Toast(okText, false);
        }

        private async void OpenInConsole(string cmd)
        {
            SwitchTab(2);
            console.FocusInput();
            await console.RunCommandAsync(cmd);
        }

        private void OpenSelectedFile()
        {
            ChangeTag tag = SelectedTag();
            if (tag == null) return;
            string full = Path.Combine(repo, tag.Item.Path);
            try
            {
                if (!File.Exists(full))
                {
                    Toast("File does not exist on disk", true);
                    return;
                }
                Process.Start(new ProcessStartInfo(full) { UseShellExecute = true });
            }
            catch (Exception ex)
            {
                Toast("Could not open file: " + ex.Message, true);
            }
        }

        private void RevealInExplorer(string path)
        {
            try
            {
                string full = Path.IsPathRooted(path) ? path : Path.Combine(repo, path);
                if (File.Exists(full))
                    Process.Start("explorer.exe", "/select,\"" + full + "\"");
                else
                    Process.Start("explorer.exe", "\"" + Path.GetDirectoryName(full) + "\"");
            }
            catch (Exception ex)
            {
                Toast("Could not open Explorer: " + ex.Message, true);
            }
        }

        private void CopyText(string text)
        {
            try
            {
                if (!string.IsNullOrEmpty(text)) Clipboard.SetText(text);
                Toast("Copied to clipboard", false);
            }
            catch { }
        }

        private void LayoutDiffButtons()
        {
            if (diffHeader == null || btnStage == null) return;
            bool conflicted = selChange != null && selChange.Conflicted;
            int y = (diffHeader.Height - Theme.S(30)) / 2;
            int x = diffHeader.Width - Theme.S(16);
            btnResolve.Visible = conflicted;
            btnStage.Visible = !conflicted;
            btnUnstage.Visible = !conflicted;
            btnDiscard.Visible = !conflicted;
            int textW;
            if (conflicted)
            {
                btnResolve.Size = btnResolve.GetPreferredSize(Size.Empty);
                btnResolve.SetBounds(x - btnResolve.Width, y, btnResolve.Width, Theme.S(30));
                textW = Math.Max(Theme.S(160), btnResolve.Left - Theme.S(32));
            }
            else
            {
                int w = Theme.S(78);
                btnDiscard.SetBounds(x - w, y, w, Theme.S(30));
                x -= w + Theme.S(8);
                btnUnstage.SetBounds(x - Theme.S(86), y, Theme.S(86), Theme.S(30));
                x -= Theme.S(86) + Theme.S(8);
                btnStage.SetBounds(x - Theme.S(70), y, Theme.S(70), Theme.S(30));
                textW = Math.Max(Theme.S(160), btnStage.Left - Theme.S(32));
            }
            lblDiffTitle.Width = textW;
            lblDiffSub.Width = textW;
        }

        private void ShowHelp()
        {
            using (HelpForm f = new HelpForm(helpLang))
            {
                f.ShowDialog(this);
                helpLang = f.Language;
            }
        }

        private void ResolveSelected()
        {
            ChangeItem item = selChange;
            if (item == null || !item.Conflicted) return;
            ConflictResolverForm dlg = new ConflictResolverForm(git, repo, item.Path);
            DialogResult dr = dlg.ShowDialog(this);
            dlg.Dispose();
            if (dr == DialogResult.OK)
            {
                Toast("Conflict resolved: " + item.Path, false);
                RefreshAll(false);
            }
        }

        private void ShowChangesMenu(Point at)
        {
            ChangeTag tag = SelectedTag();
            if (tag == null) return;
            ChangeItem item = tag.Item;
            DarkMenu m = new DarkMenu();
            if (item.Conflicted)
            {
                m.AddItem("Resolve conflict\u2026", delegate { ResolveSelected(); });
            }
            else if (tag.Staged)
            {
                m.AddItem("Unstage", delegate { UnstageSelected(); });
            }
            else
            {
                m.AddItem("Stage", delegate { StageSelected(); });
                m.AddSeparator();
                m.AddItem(item.Untracked ? "Delete file\u2026" : "Discard changes\u2026", delegate { DiscardSelected(); });
            }
            m.AddSeparator();
            m.AddItem("Open file", delegate { OpenSelectedFile(); });
            m.AddItem("Reveal in Explorer", delegate { RevealInExplorer(item.Path); });
            m.AddItem("Copy path", delegate { CopyText(item.Path); });
            m.Show(changesList, at);
        }

        private void ShowHistoryMenu(Point at)
        {
            ListRow r = historyList.SelectedRow;
            CommitInfo c = r == null ? null : r.Tag as CommitInfo;
            if (c == null) return;
            DarkMenu m = new DarkMenu();
            m.AddItem("Copy hash", delegate { CopyText(c.Hash); });
            m.AddItem("Copy subject", delegate { CopyText(c.Subject); });
            m.AddSeparator();
            m.AddItem("Show details in console", delegate { OpenInConsole("git show --stat " + c.Hash); });
            m.Show(historyList, at);
        }

        private void CopySelectedHash()
        {
            ListRow r = historyList.SelectedRow;
            CommitInfo c = r == null ? null : r.Tag as CommitInfo;
            if (c != null) CopyText(c.Hash);
        }
    }
}
