using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace EchoGit2
{
    public sealed partial class MainForm : Form
    {
        private readonly GitClient git = new GitClient();
        private string repo;
        private RepoStatus status;
        private List<CommitInfo> commits = new List<CommitInfo>();
        private List<string> branches = new List<string>();
        private int refreshToken;
        private int diffToken;
        private bool busy;
        private string gitVersion = "";

        private ChangeItem selChange;
        private bool selStaged;

        private Panel topBar, statusBar, leftHead, commitArea, rightHost;
        private Panel diffPage, historyPage, consolePage, diffHeader, welcome;
        private CardPanel welcomeCard;
        private Label lblRepo, lblRepoPath, lblStatusLeft, lblStatusRight, lblChangesTitle, lblDiffTitle, lblDiffSub, lblCommitHint;
        private FlatButton btnOpen, btnHelp, btnBranch, btnFetch, btnPull, btnPush, btnRefresh, btnStageAll, btnStage, btnUnstage, btnDiscard, btnCommit, btnResolve;
        private TabStrip tabs;
        private DarkList changesList, historyList, recentList;
        private DarkTextBox commitBox;
        private FlatCheck chkAmend;
        private DiffView diffView, commitDiffView;
        private ConsolePanel console;
        private SplitContainer split, historySplit;
        private Timer toastTimer;
        private Label welcomeTitle, welcomeTag, welcomeDrop, welcomeRecentLabel, welcomeFoot;
        private LogoBox welcomeLogo;
        private FlatButton welcomeOpen;
        private string defaultStatusRight = "";

        private sealed class ChangeTag
        {
            public ChangeItem Item;
            public bool Staged;

            public override bool Equals(object obj)
            {
                ChangeTag o = obj as ChangeTag;
                if (o == null || o.Item == null || Item == null) return false;
                return o.Item.Path == Item.Path;
            }

            public override int GetHashCode()
            {
                return Item == null || Item.Path == null ? 0 : Item.Path.GetHashCode();
            }
        }

        public MainForm(string startPath)
        {
            Text = AppInfo.Title;
            BackColor = Theme.Bg;
            ForeColor = Theme.Text;
            Font = Theme.Ui;
            AutoScaleMode = AutoScaleMode.None;
            DoubleBuffered = true;
            ClientSize = new Size(Theme.S(1300), Theme.S(840));
            MinimumSize = new Size(Theme.S(1000), Theme.S(620));
            StartPosition = FormStartPosition.CenterScreen;
            KeyPreview = true;
            AllowDrop = true;

            try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); }
            catch { }

            gitVersion = GitClient.Version();

            BuildUi();
            LoadSettings();
            WireEvents();

            DragEnter += delegate(object s, DragEventArgs e)
            {
                if (e.Data != null && e.Data.GetDataPresent(DataFormats.FileDrop)) e.Effect = DragDropEffects.Copy;
            };
            DragDrop += delegate(object s, DragEventArgs e)
            {
                string[] files = e.Data.GetData(DataFormats.FileDrop) as string[];
                if (files != null && files.Length > 0)
                {
                    string p = files[0];
                    if (File.Exists(p)) p = Path.GetDirectoryName(p);
                    OpenRepo(p, true);
                }
            };

            Shown += delegate
            {
                Theme.DarkTitleBar(this);
                try
                {
                    split.Panel1MinSize = Theme.S(320);
                    split.Panel2MinSize = Theme.S(420);
                }
                catch { }
                ApplySplitLayout();
                if (startPath != null && startPath.Length > 0)
                {
                    string full = startPath;
                    try { full = Path.GetFullPath(startPath); } catch { }
                    OpenRepo(full, true);
                }
                else
                {
                    string last = LoadLastRepo();
                    if (last != null) OpenRepo(last, false);
                }
                if (repo == null)
                {
                    welcome.Visible = true;
                    split.Visible = false;
                    LayoutWelcome();
                    RefreshRecent();
                    SetWorking(false, null);
                    btnBranch.Text = "\u2014";
                }
            };
        }

        private static Label MakeLabel(string text, Font font, Color color, Color back)
        {
            Label l = new Label();
            l.Text = text;
            l.Font = font;
            l.ForeColor = color;
            l.BackColor = back;
            l.AutoSize = false;
            l.TextAlign = ContentAlignment.MiddleLeft;
            l.AutoEllipsis = true;
            return l;
        }

        private void BuildUi()
        {
            SuspendLayout();

            topBar = new Panel();
            topBar.Dock = DockStyle.Top;
            topBar.Height = Theme.S(56);
            topBar.BackColor = Theme.Surface;
            topBar.Paint += delegate(object s, PaintEventArgs e)
            {
                Theme.Line(e.Graphics, 0, topBar.Height - 1, topBar.Width, topBar.Height - 1, Theme.Border);
            };

            LogoBox logo = new LogoBox();
            logo.SetBounds(Theme.S(16), Theme.S(14), Theme.S(28), Theme.S(28));
            topBar.Controls.Add(logo);

            lblRepo = MakeLabel(AppInfo.Title, new Font("Segoe UI Semibold", 11f), Theme.Text, Theme.Surface);
            lblRepo.SetBounds(Theme.S(54), Theme.S(8), Theme.S(320), Theme.S(24));
            topBar.Controls.Add(lblRepo);

            lblRepoPath = MakeLabel("No repository open", Theme.UiSmall, Theme.Faint, Theme.Surface);
            lblRepoPath.SetBounds(Theme.S(55), Theme.S(30), Theme.S(420), Theme.S(18));
            topBar.Controls.Add(lblRepoPath);

            btnBranch = new FlatButton("main  \u25BE", BtnKind.Ghost);
            btnBranch.Click += delegate { ShowBranchMenu(); };
            topBar.Controls.Add(btnBranch);

            btnFetch = new FlatButton("Fetch", BtnKind.Ghost);
            btnFetch.Click += delegate { Fetch(); };
            topBar.Controls.Add(btnFetch);

            btnPull = new FlatButton("Pull", BtnKind.Ghost);
            btnPull.Click += delegate { Pull(); };
            topBar.Controls.Add(btnPull);

            btnPush = new FlatButton("Push", BtnKind.Ghost);
            btnPush.Click += delegate { Push(); };
            topBar.Controls.Add(btnPush);

            btnOpen = new FlatButton("Open repo", BtnKind.Primary);
            btnOpen.Click += delegate { OpenRepoDialog(); };
            topBar.Controls.Add(btnOpen);

            btnHelp = new FlatButton("Help", BtnKind.Ghost);
            btnHelp.Click += delegate { ShowHelp(); };
            topBar.Controls.Add(btnHelp);

            topBar.Resize += delegate { LayoutTopBar(); };

            split = new SplitContainer();
            split.Dock = DockStyle.Fill;
            split.Orientation = Orientation.Vertical;
            split.SplitterWidth = Theme.S(6);
            split.BackColor = Theme.Bg;
            split.Panel1.BackColor = Theme.Surface;
            split.Panel2.BackColor = Theme.Bg;
            split.Paint += delegate(object s, PaintEventArgs e)
            {
                int x = split.SplitterDistance + split.SplitterWidth / 2;
                Theme.Line(e.Graphics, x, 0, x, split.Height, Theme.BorderSoft);
            };

            BuildLeftPanel();
            BuildRightPanel();

            welcome = new Panel();
            welcome.Dock = DockStyle.Fill;
            welcome.BackColor = Theme.Bg;
            BuildWelcome();

            statusBar = new Panel();
            statusBar.Dock = DockStyle.Bottom;
            statusBar.Height = Theme.S(28);
            statusBar.BackColor = Theme.Surface;
            statusBar.Paint += delegate(object s, PaintEventArgs e)
            {
                Theme.Line(e.Graphics, 0, 0, statusBar.Width, 0, Theme.Border);
            };

            lblStatusLeft = MakeLabel("", Theme.UiSmall, Theme.Muted, Theme.Surface);
            lblStatusLeft.SetBounds(Theme.S(16), 0, Theme.S(700), statusBar.Height);
            statusBar.Controls.Add(lblStatusLeft);

            lblStatusRight = MakeLabel("", Theme.UiSmall, Theme.Faint, Theme.Surface);
            lblStatusRight.TextAlign = ContentAlignment.MiddleRight;
            lblStatusRight.SetBounds(Theme.S(600), 0, Theme.S(400), statusBar.Height);
            statusBar.Controls.Add(lblStatusRight);

            statusBar.Resize += delegate
            {
                lblStatusLeft.Width = Math.Max(Theme.S(200), statusBar.Width - Theme.S(440));
                lblStatusRight.SetBounds(statusBar.Width - Theme.S(416), 0, Theme.S(400), statusBar.Height);
            };

            toastTimer = new Timer();
            toastTimer.Interval = 6000;
            toastTimer.Tick += delegate
            {
                toastTimer.Stop();
                lblStatusRight.Text = defaultStatusRight;
                lblStatusRight.ForeColor = Theme.Faint;
            };

            Controls.Add(split);
            Controls.Add(welcome);
            Controls.Add(statusBar);
            Controls.Add(topBar);

            ResumeLayout();
            LayoutTopBar();
        }

        private void BuildLeftPanel()
        {
            leftHead = new Panel();
            leftHead.Dock = DockStyle.Top;
            leftHead.Height = Theme.S(46);
            leftHead.BackColor = Theme.Surface;

            lblChangesTitle = MakeLabel("CHANGES", Theme.UiSemiSmall, Theme.Faint, Theme.Surface);
            lblChangesTitle.SetBounds(Theme.S(16), 0, Theme.S(220), leftHead.Height);
            leftHead.Controls.Add(lblChangesTitle);

            btnStageAll = new FlatButton("Stage all", BtnKind.Subtle);
            btnStageAll.Small = true;
            btnStageAll.Click += delegate { StageAll(); };
            leftHead.Controls.Add(btnStageAll);

            btnRefresh = new FlatButton("\u21BB", BtnKind.Subtle);
            btnRefresh.Small = true;
            btnRefresh.Click += delegate { RefreshAll(true); };
            leftHead.Controls.Add(btnRefresh);

            leftHead.Resize += delegate
            {
                int y = (leftHead.Height - Theme.S(24)) / 2;
                btnRefresh.SetBounds(leftHead.Width - Theme.S(16) - Theme.S(28), y, Theme.S(28), Theme.S(24));
                Size sz = btnStageAll.GetPreferredSize(Size.Empty);
                btnStageAll.SetBounds(btnRefresh.Left - Theme.S(6) - sz.Width, y, sz.Width, Theme.S(24));
            };

            changesList = new DarkList();
            changesList.Dock = DockStyle.Fill;
            changesList.EmptyText = "Working tree clean";
            changesList.BackColor = Theme.Surface;
            changesList.SelectionChanged += delegate { ShowSelectedDiff(true); };
            changesList.ItemActivated += delegate { OpenSelectedFile(); };
            changesList.RowRightClick += delegate(object s, MouseEventArgs e) { ShowChangesMenu(e.Location); };

            commitArea = new Panel();
            commitArea.Dock = DockStyle.Bottom;
            commitArea.Height = Theme.S(182);
            commitArea.BackColor = Theme.Surface;
            commitArea.Paint += delegate(object s, PaintEventArgs e)
            {
                Theme.Line(e.Graphics, 0, 0, commitArea.Width, 0, Theme.Border);
            };

            Label cl = MakeLabel("COMMIT MESSAGE", Theme.UiSemiSmall, Theme.Faint, Theme.Surface);
            cl.SetBounds(Theme.S(16), Theme.S(12), Theme.S(200), Theme.S(18));
            commitArea.Controls.Add(cl);

            lblCommitHint = MakeLabel("Ctrl+Enter", Theme.UiSmall, Theme.Faint, Theme.Surface);
            lblCommitHint.TextAlign = ContentAlignment.MiddleRight;
            commitArea.Controls.Add(lblCommitHint);

            commitBox = new DarkTextBox(true);
            commitBox.Placeholder = "Describe your changes\u2026";
            commitArea.Controls.Add(commitBox);

            chkAmend = new FlatCheck();
            chkAmend.Text = "Amend last commit";
            commitArea.Controls.Add(chkAmend);

            btnCommit = new FlatButton("Commit", BtnKind.Primary);
            btnCommit.Click += delegate { Commit(); };
            commitArea.Controls.Add(btnCommit);

            commitArea.Resize += delegate
            {
                int pad = Theme.S(16);
                commitBox.SetBounds(pad, Theme.S(34), commitArea.Width - pad * 2, Theme.S(84));
                chkAmend.SetBounds(pad, Theme.S(126), Theme.S(180), Theme.S(24));
                btnCommit.SetBounds(commitArea.Width - pad - Theme.S(112), Theme.S(122), Theme.S(112), Theme.S(34));
                lblCommitHint.SetBounds(commitArea.Width - pad - Theme.S(220), Theme.S(12), Theme.S(220), Theme.S(18));
            };

            split.Panel1.Controls.Add(changesList);
            split.Panel1.Controls.Add(commitArea);
            split.Panel1.Controls.Add(leftHead);
        }

        private void BuildRightPanel()
        {
            rightHost = new Panel();
            rightHost.Dock = DockStyle.Fill;
            rightHost.BackColor = Theme.Bg;

            tabs = new TabStrip();
            tabs.Height = Theme.S(44);
            tabs.Items = new string[] { "Diff", "History", "Console" };
            tabs.SelectedIndexChanged += delegate { SwitchTab(tabs.Selected); };
            rightHost.Controls.Add(tabs);

            diffPage = new Panel();
            diffPage.Dock = DockStyle.None;
            diffPage.BackColor = Theme.Surface;

            diffHeader = new Panel();
            diffHeader.Dock = DockStyle.Top;
            diffHeader.Height = Theme.S(54);
            diffHeader.BackColor = Theme.Surface;
            diffHeader.Paint += delegate(object s, PaintEventArgs e)
            {
                Theme.Line(e.Graphics, 0, diffHeader.Height - 1, diffHeader.Width, diffHeader.Height - 1, Theme.Border);
            };

            lblDiffTitle = MakeLabel("No file selected", Theme.Mono, Theme.Muted, Theme.Surface);
            lblDiffTitle.SetBounds(Theme.S(16), Theme.S(7), Theme.S(500), Theme.S(22));
            diffHeader.Controls.Add(lblDiffTitle);

            lblDiffSub = MakeLabel("", Theme.UiSmall, Theme.Faint, Theme.Surface);
            lblDiffSub.SetBounds(Theme.S(16), Theme.S(28), Theme.S(500), Theme.S(18));
            diffHeader.Controls.Add(lblDiffSub);

            btnStage = new FlatButton("Stage", BtnKind.Ghost);
            btnStage.Click += delegate { StageSelected(); };
            diffHeader.Controls.Add(btnStage);

            btnUnstage = new FlatButton("Unstage", BtnKind.Ghost);
            btnUnstage.Click += delegate { UnstageSelected(); };
            diffHeader.Controls.Add(btnUnstage);

            btnDiscard = new FlatButton("Discard", BtnKind.Danger);
            btnDiscard.Click += delegate { DiscardSelected(); };
            diffHeader.Controls.Add(btnDiscard);

            btnResolve = new FlatButton("Resolve conflict", BtnKind.Primary);
            btnResolve.Visible = false;
            btnResolve.Click += delegate { ResolveSelected(); };
            diffHeader.Controls.Add(btnResolve);

            diffHeader.Resize += delegate { LayoutDiffButtons(); };

            diffView = new DiffView();
            diffView.Dock = DockStyle.Fill;

            Panel diffHost = new Panel();
            diffHost.Dock = DockStyle.Fill;
            diffHost.BackColor = Theme.Surface;
            diffHost.Padding = new Padding(Theme.S(14), Theme.S(8), 0, 0);
            diffHost.Controls.Add(diffView);

            diffPage.Controls.Add(diffHost);
            diffPage.Controls.Add(diffHeader);

            historyPage = new Panel();
            historyPage.Dock = DockStyle.None;
            historyPage.BackColor = Theme.Bg;
            historyPage.Visible = false;

            historySplit = new SplitContainer();
            historySplit.Dock = DockStyle.Fill;
            historySplit.Orientation = Orientation.Horizontal;
            historySplit.SplitterWidth = Theme.S(6);
            historySplit.BackColor = Theme.Bg;
            historySplit.Panel1.BackColor = Theme.Surface;
            historySplit.Panel2.BackColor = Theme.Surface;

            historyList = new DarkList();
            historyList.Dock = DockStyle.Fill;
            historyList.BackColor = Theme.Surface;
            historyList.EmptyText = "No commits yet";
            historyList.SetRowHeight(32);
            historyList.SelectionChanged += delegate { ShowCommitDiff(); };
            historyList.ItemActivated += delegate { CopySelectedHash(); };
            historyList.RowRightClick += delegate(object s, MouseEventArgs e) { ShowHistoryMenu(e.Location); };

            commitDiffView = new DiffView();
            commitDiffView.Dock = DockStyle.Fill;
            commitDiffView.ShowMessage("Select a commit to see its details.", Theme.Faint);

            Panel commitHost = new Panel();
            commitHost.Dock = DockStyle.Fill;
            commitHost.BackColor = Theme.Surface;
            commitHost.Padding = new Padding(Theme.S(14), Theme.S(8), 0, 0);
            commitHost.Controls.Add(commitDiffView);

            historySplit.Panel1.Controls.Add(historyList);
            historySplit.Panel2.Controls.Add(commitHost);
            historySplit.Paint += delegate(object s, PaintEventArgs e)
            {
                int y = historySplit.SplitterDistance + historySplit.SplitterWidth / 2;
                Theme.Line(e.Graphics, 0, y, historySplit.Width, y, Theme.BorderSoft);
            };
            historyPage.Controls.Add(historySplit);

            consolePage = new Panel();
            consolePage.Dock = DockStyle.None;
            consolePage.BackColor = Theme.ConsoleBg;
            consolePage.Visible = false;

            console = new ConsolePanel();
            console.Dock = DockStyle.Fill;
            consolePage.Controls.Add(console);

            rightHost.Controls.Add(diffPage);
            rightHost.Controls.Add(historyPage);
            rightHost.Controls.Add(consolePage);
            diffPage.BringToFront();
            rightHost.Resize += delegate { LayoutRight(); };
            LayoutRight();

            split.Panel2.Controls.Add(rightHost);
        }

        private void LayoutRight()
        {
            if (rightHost == null || tabs == null) return;
            int th = Theme.S(44);
            tabs.SetBounds(0, 0, rightHost.Width, th);
            Rectangle pr = new Rectangle(0, th, rightHost.Width, Math.Max(0, rightHost.Height - th));
            if (diffPage != null) diffPage.Bounds = pr;
            if (historyPage != null) historyPage.Bounds = pr;
            if (consolePage != null) consolePage.Bounds = pr;
        }

        private void BuildWelcome()
        {
            welcomeCard = new CardPanel();
            welcome.Controls.Add(welcomeCard);

            welcomeLogo = new LogoBox();
            welcomeCard.Controls.Add(welcomeLogo);

            welcomeTitle = MakeLabel(AppInfo.Name, new Font("Segoe UI Semibold", 20f), Theme.Text, Theme.Surface);
            welcomeTitle.TextAlign = ContentAlignment.MiddleCenter;
            welcomeCard.Controls.Add(welcomeTitle);

            welcomeTag = MakeLabel(AppInfo.Tagline, Theme.Ui, Theme.Muted, Theme.Surface);
            welcomeTag.TextAlign = ContentAlignment.MiddleCenter;
            welcomeCard.Controls.Add(welcomeTag);

            welcomeOpen = new FlatButton("Open repository", BtnKind.Primary);
            welcomeOpen.Click += delegate { OpenRepoDialog(); };
            welcomeCard.Controls.Add(welcomeOpen);

            welcomeDrop = MakeLabel("or drop a folder anywhere on this window", Theme.UiSmall, Theme.Faint, Theme.Surface);
            welcomeDrop.TextAlign = ContentAlignment.MiddleCenter;
            welcomeCard.Controls.Add(welcomeDrop);

            welcomeRecentLabel = MakeLabel("RECENT", Theme.UiSemiSmall, Theme.Faint, Theme.Surface);
            welcomeCard.Controls.Add(welcomeRecentLabel);

            recentList = new DarkList();
            recentList.BackColor = Theme.Surface;
            recentList.EmptyText = "No recent repositories yet";
            recentList.ShowScrollbar = false;
            recentList.ItemActivated += delegate { OpenRecentSelected(); };
            recentList.RowRightClick += delegate(object s, MouseEventArgs e) { ShowRecentMenu(e.Location); };
            welcomeCard.Controls.Add(recentList);

            welcomeFoot = MakeLabel("Git runs locally on your machine \u00B7 Ctrl+O opens a repository", Theme.UiSmall, Theme.Faint, Theme.Bg);
            welcomeFoot.TextAlign = ContentAlignment.MiddleCenter;
            welcome.Controls.Add(welcomeFoot);

            welcome.Resize += delegate { LayoutWelcome(); };
            welcomeCard.Resize += delegate { LayoutWelcome(); };
        }

        private void LayoutWelcome()
        {
            if (welcome == null || welcomeCard == null) return;
            int cw = Theme.S(540);
            int ch = Theme.S(430);
            int x = Math.Max(Theme.S(16), (welcome.Width - cw) / 2);
            int y = Math.Max(Theme.S(16), (welcome.Height - ch) / 2);
            welcomeCard.SetBounds(x, y, cw, ch);

            int w = welcomeCard.ClientSize.Width;
            welcomeLogo.SetBounds((w - Theme.S(56)) / 2, Theme.S(30), Theme.S(56), Theme.S(56));
            welcomeTitle.SetBounds(0, Theme.S(96), w, Theme.S(38));
            welcomeTag.SetBounds(0, Theme.S(134), w, Theme.S(22));
            welcomeOpen.SetBounds((w - Theme.S(190)) / 2, Theme.S(172), Theme.S(190), Theme.S(42));
            welcomeDrop.SetBounds(0, Theme.S(224), w, Theme.S(20));
            welcomeRecentLabel.SetBounds(Theme.S(28), Theme.S(258), Theme.S(200), Theme.S(18));
            recentList.SetBounds(Theme.S(20), Theme.S(280), w - Theme.S(40), Theme.S(122));
            welcomeFoot.SetBounds(0, welcome.Height - Theme.S(40), welcome.Width, Theme.S(22));
        }

        private void LayoutTopBar()
        {
            if (topBar == null) return;
            int y = (topBar.Height - Theme.S(30)) / 2;
            int h = Theme.S(30);
            int right = topBar.Width - Theme.S(16);

            btnOpen.SetBounds(right - Theme.S(98), y, Theme.S(98), h);
            right = btnOpen.Left - Theme.S(8);
            btnHelp.SetBounds(right - Theme.S(62), y, Theme.S(62), h);
            right = btnHelp.Left - Theme.S(6);
            btnPush.SetBounds(right - Theme.S(62), y, Theme.S(62), h);
            right = btnPush.Left - Theme.S(6);
            btnPull.SetBounds(right - Theme.S(58), y, Theme.S(58), h);
            right = btnPull.Left - Theme.S(6);
            btnFetch.SetBounds(right - Theme.S(66), y, Theme.S(66), h);
            right = btnFetch.Left - Theme.S(10);

            int bw = Math.Max(Theme.S(120), Math.Min(Theme.S(210), right - Theme.S(430)));
            btnBranch.SetBounds(right - bw, y, bw, h);

            lblRepoPath.Width = Math.Max(Theme.S(120), btnBranch.Left - Theme.S(70));
            lblRepo.Width = Math.Max(Theme.S(120), btnBranch.Left - Theme.S(70));
        }

        private void ApplySplitLayout()
        {
            try
            {
                int w = split.Width;
                int d = (int)(w * 0.32);
                if (d < Theme.S(330)) d = Theme.S(330);
                if (d > w - Theme.S(460)) d = w - Theme.S(460);
                if (d > split.Panel1MinSize && w - d > split.Panel2MinSize) split.SplitterDistance = d;
            }
            catch { }

            try
            {
                int h = historySplit.Height;
                int d = (int)(h * 0.52);
                if (d > Theme.S(120) && h - d > Theme.S(120)) historySplit.SplitterDistance = d;
            }
            catch { }
        }

        private void WireEvents()
        {
            KeyDown += delegate(object s, KeyEventArgs e)
            {
                if (e.Control && e.KeyCode == Keys.O) { OpenRepoDialog(); e.Handled = true; }
                else if (e.KeyCode == Keys.F1) { ShowHelp(); e.Handled = true; }
                else if (e.KeyCode == Keys.F5) { RefreshAll(true); e.Handled = true; }
                else if (e.Control && e.KeyCode == Keys.Enter) { Commit(); e.SuppressKeyPress = true; e.Handled = true; }
                else if (e.Control && e.KeyCode == Keys.D1) { SwitchTab(0); e.Handled = true; }
                else if (e.Control && e.KeyCode == Keys.D2) { SwitchTab(1); e.Handled = true; }
                else if (e.Control && e.KeyCode == Keys.D3) { SwitchTab(2); e.Handled = true; }
                else if (e.Control && e.KeyCode == Keys.L) { SwitchTab(2); console.FocusInput(); e.Handled = true; }
            };

            FormClosing += delegate { SaveSettings(); };

            console.CommandFinished += delegate { if (repo != null) RefreshAll(false); };
        }

        private void SwitchTab(int index)
        {
            if (index < 0 || index > 2) return;
            if (tabs != null && tabs.Selected != index) tabs.Selected = index;
            LayoutRight();
            diffPage.Visible = index == 0;
            historyPage.Visible = index == 1;
            consolePage.Visible = index == 2;
            Panel page = index == 0 ? diffPage : (index == 1 ? historyPage : consolePage);
            page.PerformLayout();
            if (index == 1 && historyList.SelectedIndex < 0 && historyList.Rows.Count > 0)
            {
                historyList.SelectedIndex = 0;
            }
            if (index == 2) console.FocusInput();
        }

        private void OpenRepoDialog()
        {
            string start = repo != null ? repo : Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
            string path = FolderPicker.Pick(this, "Open a Git repository", start);
            if (path != null) OpenRepo(path, true);
        }

        private void OpenRepo(string path, bool interactive)
        {
            if (path == null) return;
            string root = GitClient.ResolveRoot(path);
            if (root == null)
            {
                if (!interactive)
                {
                    if (repo == null) ShowWelcome();
                    return;
                }
                bool init = Dialogs.Confirm(this, "Not a repository",
                    "\"" + path + "\" is not inside a Git repository.\n\nInitialize a new repository here?", "Initialize", false);
                if (!init) return;
                GitResult r = RunInDir(path, "init");
                if (!r.Ok)
                {
                    Dialogs.Error(this, "Could not initialize", "Git could not initialize a repository here.", r.Text);
                    return;
                }
                root = GitClient.ResolveRoot(path);
                if (root == null)
                {
                    Dialogs.Error(this, "Not a repository", "Git could not open this folder.", r.Text);
                    return;
                }
            }

            repo = root;
            git.RepoPath = root;
            AddRecent(root);
            welcome.Visible = false;
            split.Visible = true;
            console.WorkDir = root;
            console.Banner();
            string name = Path.GetFileName(root.TrimEnd('\\'));
            if (name.Length == 0) name = root;
            lblRepo.Text = name;
            lblRepoPath.Text = root;
            Text = AppInfo.Title + " \u2014 " + name;
            defaultStatusRight = (gitVersion.Length > 0 ? gitVersion + "  \u00B7  " : "") + AppInfo.Name + " " + AppInfo.Version;
            lblStatusRight.Text = defaultStatusRight;
            selChange = null;
            diffView.ShowMessage("Select a changed file to view its diff.", Theme.Faint);
            SetWorking(false, null);
            RefreshAll(false);
        }

        private GitResult RunInDir(string dir, string args)
        {
            GitClient g = new GitClient();
            g.RepoPath = dir;
            return g.Run(args);
        }

        private void ShowWelcome()
        {
            repo = null;
            split.Visible = false;
            welcome.Visible = true;
            LayoutWelcome();
            RefreshRecent();
        }

        private GitClient NewGit()
        {
            GitClient g = new GitClient();
            g.RepoPath = repo;
            return g;
        }

        private async void RefreshAll(bool showBusy)
        {
            if (repo == null) return;
            string root = repo;
            int token = ++refreshToken;
            if (showBusy) SetWorking(true, "Refreshing\u2026");

            RepoStatus st = null;
            List<CommitInfo> log = null;
            List<string> br = null;
            string err = null;
            await Task.Run(delegate
            {
                GitClient g = new GitClient();
                g.RepoPath = root;
                try
                {
                    st = g.GetStatus();
                    log = g.GetLog(250);
                    br = g.GetBranches();
                }
                catch (Exception ex)
                {
                    err = ex.Message;
                }
            });

            if (token != refreshToken || IsDisposed) return;
            if (showBusy) SetWorking(false, null);
            if (err != null)
            {
                Toast("Refresh failed: " + err, true);
                return;
            }

            status = st;
            commits = log;
            branches = br;
            UpdateBranchButton();
            PopulateChanges();
            PopulateHistory();
            UpdateStatusBar();
            if (showBusy) Toast("Up to date", false);
        }

        private void UpdateBranchButton()
        {
            string b = status == null ? "" : status.Branch;
            if (string.IsNullOrEmpty(b)) b = "\u2014";
            if (status != null && status.Detached) b = "detached";
            btnBranch.Text = b + "  \u25BE";
        }

        private void UpdateStatusBar()
        {
            if (status == null) return;
            string s = status.Detached ? "detached HEAD" : status.Branch;
            if (status.Ahead > 0) s += "   \u2191" + status.Ahead;
            if (status.Behind > 0) s += "   \u2193" + status.Behind;
            int changed = status.Items.Count;
            if (changed == 0) s += "   \u00B7   working tree clean";
            else s += "   \u00B7   " + changed + (changed == 1 ? " file changed" : " files changed");
            if (status.StagedCount > 0) s += "   \u00B7   " + status.StagedCount + " staged";
            int conflicted = 0;
            foreach (ChangeItem c in status.Items) if (c.Conflicted) conflicted++;
            if (conflicted > 0) s += "   \u00B7   " + conflicted + " conflicted";
            lblStatusLeft.Text = s;
            if (toastTimer != null && !toastTimer.Enabled) lblStatusRight.Text = defaultStatusRight;
        }

        private void PopulateChanges()
        {
            List<ListRow> rows = new List<ListRow>();
            int staged = 0;
            int unstaged = 0;
            if (status != null)
            {
                foreach (ChangeItem c in status.Items) if (c.Staged) staged++;
                foreach (ChangeItem c in status.Items) if (c.Unstaged || c.Untracked) unstaged++;

                if (staged > 0)
                {
                    ListRow h = new ListRow();
                    h.IsHeader = true;
                    h.Text = "Staged  \u00B7  " + staged;
                    rows.Add(h);
                    foreach (ChangeItem c in status.Items)
                    {
                        if (c.Staged) rows.Add(ChangeRow(c, true));
                    }
                }
                if (unstaged > 0)
                {
                    ListRow h = new ListRow();
                    h.IsHeader = true;
                    h.Text = "Changes  \u00B7  " + unstaged;
                    rows.Add(h);
                    foreach (ChangeItem c in status.Items)
                    {
                        if (c.Unstaged || c.Untracked) rows.Add(ChangeRow(c, false));
                    }
                }
            }
            changesList.SetRows(rows);
            lblChangesTitle.Text = "CHANGES" + (rows.Count > 0 ? "  \u00B7  " + status.Items.Count : "");
            ShowSelectedDiff(false);
        }

        private ListRow ChangeRow(ChangeItem c, bool staged)
        {
            ListRow r = new ListRow();
            char code = staged ? c.X : (c.Untracked ? '?' : c.Y);
            if (code == '.' || code == ' ') code = 'M';
            if (c.Conflicted) code = 'U';
            r.Badge = code.ToString();
            r.BadgeColor = BadgeColor(code);
            string name = c.Path;
            string dir = "";
            int slash = c.Path.LastIndexOf('/');
            if (slash >= 0)
            {
                name = c.Path.Substring(slash + 1);
                dir = c.Path.Substring(0, slash);
            }
            if (!string.IsNullOrEmpty(c.OrigPath))
            {
                string on = c.OrigPath;
                int os = on.LastIndexOf('/');
                if (os >= 0) on = on.Substring(os + 1);
                name = on + " \u2192 " + name;
            }
            r.Text = name;
            r.Sub = dir;
            r.Tooltip = c.Path;
            r.Tag = new ChangeTag();
            ((ChangeTag)r.Tag).Item = c;
            ((ChangeTag)r.Tag).Staged = staged;
            return r;
        }

        private static Color BadgeColor(char c)
        {
            switch (c)
            {
                case 'A': return Theme.Green;
                case 'M': return Theme.Yellow;
                case 'D': return Theme.Red;
                case 'R': return Theme.Purple;
                case 'C': return Theme.Purple;
                case 'U': return Theme.Red;
                case '?': return Theme.Accent;
                default: return Theme.Muted;
            }
        }

        private void PopulateHistory()
        {
            List<ListRow> rows = new List<ListRow>();
            foreach (CommitInfo c in commits)
            {
                ListRow r = new ListRow();
                r.Left = c.Short;
                r.Text = c.Subject;
                r.Sub = c.Author + "  \u00B7  " + c.When;
                r.Tooltip = c.Hash;
                r.Tag = c;
                rows.Add(r);
            }
            historyList.SetRows(rows);
            if (rows.Count > 0 && historyList.SelectedIndex < 0) historyList.SelectedIndex = 0;
            else if (rows.Count == 0) commitDiffView.ShowMessage("No commits yet.", Theme.Faint);
        }

        private ChangeTag SelectedTag()
        {
            ListRow r = changesList.SelectedRow;
            if (r == null) return null;
            return r.Tag as ChangeTag;
        }

        private async void ShowSelectedDiff(bool switchTab)
        {
            ChangeTag tag = SelectedTag();
            if (tag == null || tag.Item == null)
            {
                selChange = null;
                lblDiffTitle.Text = "No file selected";
                lblDiffSub.Text = "Pick a file on the left to see its changes";
                btnStage.Enabled = false;
                btnUnstage.Enabled = false;
                btnDiscard.Enabled = false;
                LayoutDiffButtons();
                diffView.ShowMessage("Select a changed file on the left to see its diff here.", Theme.Faint);
                return;
            }

            selChange = tag.Item;
            selStaged = tag.Staged;
            string path = tag.Item.Path;
            bool staged = tag.Staged;
            bool untracked = tag.Item.Untracked;
            bool conflicted = tag.Item.Conflicted;

            if (switchTab && tabs != null && tabs.Selected != 0) SwitchTab(0);

            lblDiffTitle.Text = path;
            if (conflicted) lblDiffSub.Text = "Conflict - pick a side or edit the marked lines";
            else lblDiffSub.Text = staged ? "Staged change" : (untracked ? "Untracked file" : "Unstaged change");
            if (!string.IsNullOrEmpty(tag.Item.OrigPath)) lblDiffSub.Text += "  \u00B7  renamed from " + tag.Item.OrigPath;
            btnStage.Enabled = !staged;
            btnUnstage.Enabled = staged;
            btnDiscard.Enabled = !staged;
            btnDiscard.Text = untracked ? "Delete" : "Discard";
            LayoutDiffButtons();

            int token = ++diffToken;
            string root = repo;
            string text = "";
            await Task.Run(delegate
            {
                GitClient g = new GitClient();
                g.RepoPath = root;
                try
                {
                    if (conflicted)
                    {
                        string full = Path.Combine(root, path.Replace('/', Path.DirectorySeparatorChar));
                        text = File.Exists(full) ? File.ReadAllText(full) : "";
                    }
                    else if (staged) text = g.DiffCached(path);
                    else if (untracked) text = g.DiffUntracked(path);
                    else text = g.DiffWorktree(path);
                }
                catch (Exception ex) { text = ex.Message; }
            });
            if (token != diffToken || IsDisposed) return;
            if (conflicted)
            {
                if (ConflictDoc.LooksBinary(text)) diffView.ShowMessage("Binary file conflict - use Resolve conflict to pick a version.", Theme.Faint);
                else diffView.ShowConflictPreview(text);
                return;
            }
            diffView.SetDiff(text);
        }

        private async void ShowCommitDiff()
        {
            ListRow r = historyList.SelectedRow;
            CommitInfo c = r == null ? null : r.Tag as CommitInfo;
            if (c == null) return;
            int token = ++diffToken;
            string root = repo;
            string hash = c.Hash;
            string text = "";
            await Task.Run(delegate
            {
                GitClient g = new GitClient();
                g.RepoPath = root;
                try { text = g.ShowCommit(hash); }
                catch (Exception ex) { text = ex.Message; }
            });
            if (token != diffToken || IsDisposed) return;
            commitDiffView.SetDiff(text);
        }

        private void Toast(string text, bool error)
        {
            if (lblStatusRight == null) return;
            lblStatusRight.Text = text;
            lblStatusRight.ForeColor = error ? Theme.Red : Theme.Green;
            toastTimer.Stop();
            toastTimer.Start();
        }

        private void SetWorking(bool working, string text)
        {
            busy = working;
            bool can = !working && repo != null;
            btnFetch.Enabled = can;
            btnPull.Enabled = can;
            btnPush.Enabled = can;
            btnBranch.Enabled = can;
            btnRefresh.Enabled = can;
            btnStageAll.Enabled = can;
            btnCommit.Enabled = can;
            btnOpen.Enabled = true;
            if (working)
            {
                lblStatusRight.Text = text == null ? "Working\u2026" : text;
                lblStatusRight.ForeColor = Theme.Accent;
                toastTimer.Stop();
            }
            else if (lblStatusRight.ForeColor == Theme.Accent)
            {
                lblStatusRight.Text = defaultStatusRight;
                lblStatusRight.ForeColor = Theme.Faint;
            }
            UseWaitCursor = working;
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            Theme.DarkTitleBar(this);
        }

        protected override void OnResize(EventArgs e)
        {
            base.OnResize(e);
            LayoutWelcome();
        }
    }
}
