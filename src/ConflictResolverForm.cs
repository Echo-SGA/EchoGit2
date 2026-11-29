using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Text;
using System.Windows.Forms;

namespace EchoGit2
{
    /// <summary>Rounded filled button used for the conflict side actions.</summary>
    internal sealed class SideButton : Control
    {
        public Color Fill = Theme.Surface2;
        public Color FillHover = Theme.Surface3;
        public Color Frame = Theme.Border;
        public Color TextColor = Theme.Text;
        private bool hover, down;

        public SideButton(string text)
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
            Cursor = Cursors.Hand;
            TabStop = false;
            Text = text;
            Font = Theme.UiSemi;
        }

        public override Size GetPreferredSize(Size proposedSize)
        {
            Size sz = TextRenderer.MeasureText(Text, Font, new Size(int.MaxValue, int.MaxValue),
                TextFormatFlags.NoPadding | TextFormatFlags.SingleLine);
            return new Size(sz.Width + Theme.S(26), Theme.S(30));
        }

        protected override void OnMouseEnter(EventArgs e) { hover = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { hover = false; down = false; Invalidate(); base.OnMouseLeave(e); }
        protected override void OnMouseDown(MouseEventArgs e) { down = true; Invalidate(); base.OnMouseDown(e); }
        protected override void OnMouseUp(MouseEventArgs e) { down = false; Invalidate(); base.OnMouseUp(e); }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Rectangle r = new Rectangle(0, 0, Width, Height);
            Color fill = down ? Theme.Mix(Fill, Color.Black, 0.35f) : (hover ? FillHover : Fill);
            Color txt = Enabled ? TextColor : Theme.Faint;
            Theme.FillRound(g, r, Theme.S(6), fill);
            Theme.StrokeRound(g, r, Theme.S(6), Enabled ? Frame : Theme.Mix(Frame, Theme.Surface, 0.6f));
            Theme.DrawText(g, Text, Font, r, txt,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);
        }
    }

    /// <summary>
    /// The conflict resolver: an editable copy of the conflicted file with the two
    /// sides colored, one-click accept buttons and manual editing, like VS Code.
    /// </summary>
    internal sealed class ConflictResolverForm : Form
    {
        private readonly GitClient git;
        private readonly ConflictDoc doc;

        private Panel headPanel, toolPanel, footPanel;
        private Label lblTitle, lblSub;
        private SideButton btnCur, btnInc;
        private FlatButton btnBoth, btnPrev, btnNext, btnJump, btnBulk, btnCancel, btnSave;
        private FlatButton btnDelSide;
        private Label lblCounter;
        private RichScroll editor;
        private ComboBox comboEnc, comboEol;
        private FlatCheck chkStage;
        private Label lblStatus;
        private DarkMenu jumpMenu, bulkMenu;
        private readonly System.ComponentModel.Container comps = new System.ComponentModel.Container();

        private bool rendering;
        private bool dirty;
        private int currentConflict;
        private int initialRegions;
        private int[] lineStart = new int[0];

        public ConflictResolverForm(GitClient git, string repoRoot, string relPath)
        {
            this.git = git;
            doc = new ConflictDoc();
            doc.Load(git, repoRoot, relPath);

            Text = "Resolve conflict - " + doc.PathRel;
            BackColor = Theme.Bg;
            ForeColor = Theme.Text;
            Font = Theme.Ui;
            AutoScaleMode = AutoScaleMode.None;
            DoubleBuffered = true;
            KeyPreview = true;
            StartPosition = FormStartPosition.CenterParent;
            MinimumSize = new Size(Theme.S(760), Theme.S(520));
            ClientSize = new Size(Theme.S(1060), Theme.S(740));
            try { Theme.DarkTitleBar(this); } catch { }

            BuildUi();
            PrepareMenus();
            WireEvents();
            PrepareChoices();
            initialRegions = doc.Regions.Count;
            ShowMode();
        }
        private void BuildUi()
        {
            editor = new RichScroll(true, false);
            editor.Dock = DockStyle.Fill;

            footPanel = new Panel();
            footPanel.Dock = DockStyle.Bottom;
            footPanel.Height = Theme.S(58);
            footPanel.BackColor = Theme.Surface;
            footPanel.Paint += delegate(object s, PaintEventArgs e)
            { Theme.Line(e.Graphics, 0, 0, footPanel.Width, 0, Theme.Border); };

            toolPanel = new Panel();
            toolPanel.Dock = DockStyle.Top;
            toolPanel.Height = Theme.S(46);
            toolPanel.BackColor = Theme.Bg;

            headPanel = new Panel();
            headPanel.Dock = DockStyle.Top;
            headPanel.Height = Theme.S(64);
            headPanel.BackColor = Theme.Surface;
            headPanel.Paint += delegate(object s, PaintEventArgs e)
            { Theme.Line(e.Graphics, 0, headPanel.Height - 1, headPanel.Width, headPanel.Height - 1, Theme.Border); };

            lblTitle = new Label();
            lblTitle.AutoSize = false;
            lblTitle.Font = Theme.Mono;
            lblTitle.ForeColor = Theme.Text;
            lblTitle.BackColor = Theme.Surface;
            lblTitle.SetBounds(Theme.S(16), Theme.S(9), Theme.S(700), Theme.S(24));
            headPanel.Controls.Add(lblTitle);

            lblSub = new Label();
            lblSub.AutoSize = false;
            lblSub.Font = Theme.UiSmall;
            lblSub.ForeColor = Theme.Muted;
            lblSub.BackColor = Theme.Surface;
            lblSub.SetBounds(Theme.S(16), Theme.S(35), Theme.S(980), Theme.S(22));
            headPanel.Controls.Add(lblSub);

            btnCur = new SideButton("Accept current");
            btnCur.Fill = Theme.Accent;
            btnCur.FillHover = Color.FromArgb(122, 177, 255);
            btnCur.Frame = Theme.Accent;
            btnCur.TextColor = Color.FromArgb(9, 17, 30);
            btnInc = new SideButton("Accept incoming");
            btnInc.Fill = Color.FromArgb(74, 34, 38);
            btnInc.FillHover = Color.FromArgb(96, 46, 50);
            btnInc.Frame = Theme.Red;
            btnInc.TextColor = Color.FromArgb(255, 205, 205);
            btnBoth = new FlatButton("Keep both", BtnKind.Ghost);
            btnDelSide = new FlatButton("Keep file deleted", BtnKind.Danger);

            btnPrev = new FlatButton("\u25C0", BtnKind.Subtle);
            btnNext = new FlatButton("\u25B6", BtnKind.Subtle);
            btnJump = new FlatButton("Conflicts \u25BE", BtnKind.Subtle);
            btnBulk = new FlatButton("More \u25BE", BtnKind.Subtle);

            lblCounter = new Label();
            lblCounter.AutoSize = false;
            lblCounter.Font = Theme.UiSemiSmall;
            lblCounter.ForeColor = Theme.Muted;
            lblCounter.BackColor = Theme.Bg;
            lblCounter.TextAlign = ContentAlignment.MiddleCenter;

            toolPanel.Controls.Add(btnCur);
            toolPanel.Controls.Add(btnInc);
            toolPanel.Controls.Add(btnBoth);
            toolPanel.Controls.Add(btnDelSide);
            toolPanel.Controls.Add(btnPrev);
            toolPanel.Controls.Add(lblCounter);
            toolPanel.Controls.Add(btnNext);
            toolPanel.Controls.Add(btnJump);
            toolPanel.Controls.Add(btnBulk);

            comboEnc = MakeCombo(new string[] { "UTF-8" }, 0);
            comboEol = MakeCombo(new string[] { "CRLF", "LF" }, 0);
            chkStage = new FlatCheck();
            chkStage.Text = "Stage after saving";
            chkStage.Checked = true;

            lblStatus = new Label();
            lblStatus.AutoSize = false;
            lblStatus.Font = Theme.UiSmall;
            lblStatus.ForeColor = Theme.Muted;
            lblStatus.BackColor = Theme.Surface;
            lblStatus.SetBounds(Theme.S(16), Theme.S(21), Theme.S(520), Theme.S(22));

            btnSave = new FlatButton("Save && resolve", BtnKind.Primary);
            btnCancel = new FlatButton("Cancel", BtnKind.Ghost);
            footPanel.Controls.Add(comboEnc);
            footPanel.Controls.Add(comboEol);
            footPanel.Controls.Add(chkStage);
            footPanel.Controls.Add(lblStatus);
            footPanel.Controls.Add(btnSave);
            footPanel.Controls.Add(btnCancel);

            Controls.Add(editor);
            Controls.Add(footPanel);
            Controls.Add(toolPanel);
            Controls.Add(headPanel);

            toolPanel.Resize += delegate { LayoutTool(); };
            footPanel.Resize += delegate { LayoutFoot(); };
            LayoutTool();
            LayoutFoot();
        }

        private static ComboBox MakeCombo(string[] items, int sel)
        {
            ComboBox c = new ComboBox();
            c.DropDownStyle = ComboBoxStyle.DropDownList;
            c.FlatStyle = FlatStyle.Flat;
            c.BackColor = Theme.Surface2;
            c.ForeColor = Theme.Text;
            c.DrawMode = DrawMode.OwnerDrawFixed;
            c.ItemHeight = Theme.S(20);
            c.Font = Theme.Ui;
            c.DrawItem += delegate(object s, DrawItemEventArgs e)
            {
                if (e.Index < 0) return;
                ComboBox cb = (ComboBox)s;
                Color back = (e.State & DrawItemState.Selected) != 0 ? Theme.Surface3 : Theme.Surface2;
                using (SolidBrush b = new SolidBrush(back)) e.Graphics.FillRectangle(b, e.Bounds);
                TextRenderer.DrawText(e.Graphics, cb.Items[e.Index].ToString(), cb.Font, e.Bounds,
                    Theme.Text, TextFormatFlags.Left | TextFormatFlags.VerticalCenter);
            };
            foreach (string it in items) c.Items.Add(it);
            c.SelectedIndex = sel;
            return c;
        }

        private void LayoutTool()
        {
            int y = (toolPanel.Height - Theme.S(30)) / 2;
            int x = Theme.S(14);
            btnCur.Visible = btnCur.Enabled;
            btnInc.Visible = btnInc.Enabled;
            btnCur.Size = btnCur.GetPreferredSize(Size.Empty);
            btnCur.SetBounds(x, y, btnCur.Width, Theme.S(30));
            x = btnCur.Right + Theme.S(8);
            btnInc.Size = btnInc.GetPreferredSize(Size.Empty);
            btnInc.SetBounds(x, y, btnInc.Width, Theme.S(30));
            x = btnInc.Right + Theme.S(8);
            btnBoth.Size = btnBoth.GetPreferredSize(Size.Empty);
            btnBoth.SetBounds(x, y, btnBoth.Width, Theme.S(30));
            x = btnBoth.Right + Theme.S(8);
            btnDelSide.Size = btnDelSide.GetPreferredSize(Size.Empty);
            btnDelSide.SetBounds(x, y, btnDelSide.Width, Theme.S(30));
            x = btnDelSide.Right + Theme.S(16);

            int navW = Theme.S(30);
            btnNext.SetBounds(toolPanel.Width - Theme.S(14) - navW, y, navW, Theme.S(30));
            btnJump.Size = btnJump.GetPreferredSize(Size.Empty);
            btnBulk.Size = btnBulk.GetPreferredSize(Size.Empty);
            btnJump.SetBounds(btnNext.Right + Theme.S(14), y, btnJump.Width, Theme.S(30));
            btnBulk.SetBounds(btnJump.Right + Theme.S(2), y, btnBulk.Width, Theme.S(30));
            btnPrev.SetBounds(btnNext.Left - Theme.S(6) - navW, y, navW, Theme.S(30));
            lblCounter.SetBounds(btnPrev.Left - Theme.S(130), y, Theme.S(124), Theme.S(30));
        }

        private void LayoutFoot()
        {
            int y = (footPanel.Height - Theme.S(28)) / 2;
            btnSave.Size = btnSave.GetPreferredSize(Size.Empty);
            btnSave.SetBounds(footPanel.Width - Theme.S(14) - btnSave.Width, y, btnSave.Width, Theme.S(32));
            btnCancel.Size = btnCancel.GetPreferredSize(Size.Empty);
            btnCancel.SetBounds(btnSave.Left - Theme.S(8) - btnCancel.Width, y, btnCancel.Width, Theme.S(32));
            chkStage.Size = chkStage.GetPreferredSize(Size.Empty);
            chkStage.SetBounds(btnCancel.Left - Theme.S(18) - chkStage.Width, y, chkStage.Width, Theme.S(28));
            comboEol.SetBounds(chkStage.Left - Theme.S(10) - Theme.S(84), y, Theme.S(84), Theme.S(26));
            comboEnc.SetBounds(comboEol.Left - Theme.S(4) - Theme.S(110), y, Theme.S(110), Theme.S(26));
            lblStatus.SetBounds(Theme.S(16), y + Theme.S(2),
                Math.Max(Theme.S(120), comboEnc.Left - Theme.S(28)), Theme.S(22));
        }
        private string repoRoot;
        private bool inRebase;

        private void PrepareChoices()
        {
            repoRoot = git.RepoPath;
            inRebase = DetectRebase();

            List<string> encs = doc.EncodingNames();
            comboEnc.Items.Clear();
            foreach (string e in encs) comboEnc.Items.Add(e);
            string cur = "UTF-8";
            if (doc.EncodingOut is UTF8Encoding && ((UTF8Encoding)doc.EncodingOut).GetPreamble().Length > 0) cur = "UTF-8 (BOM)";
            else if (doc.EncodingOut is UnicodeEncoding) cur = "UTF-16";
            else if (!(doc.EncodingOut is UTF8Encoding)) cur = "ANSI";
            int sel = comboEnc.Items.IndexOf(cur);
            comboEnc.SelectedIndex = sel < 0 ? 0 : sel;
            comboEol.SelectedIndex = doc.LineEndOut == "\n" ? 1 : 0;
        }

        private bool DetectRebase()
        {
            GitResult r = git.Run("rev-parse --git-path rebase-merge");
            if (!r.Ok) return false;
            string p = Path.GetFullPath(Path.Combine(repoRoot, r.Out.Trim()));
            if (Directory.Exists(p)) return true;
            GitResult r2 = git.Run("rev-parse --git-path rebase-apply");
            if (!r2.Ok) return false;
            return Directory.Exists(Path.GetFullPath(Path.Combine(repoRoot, r2.Out.Trim())));
        }

        private void ShowMode()
        {
            lblTitle.Text = "Resolve conflict - " + doc.PathRel;
            bool textMode = doc.Mode == ConflictDocMode.Text;
            bool tooBig = textMode && doc.Lines.Count > ConflictDoc.MaxColorLines;
            bool has = doc.Regions.Count > 0;

            btnCur.Enabled = doc.CurrentSideExists && (textMode ? has : true);
            btnInc.Enabled = doc.IncomingSideExists && (textMode ? has : true);
            btnBoth.Enabled = textMode && has && doc.CurrentSideExists && doc.IncomingSideExists;
            btnCur.Text = textMode ? "Accept current" : (doc.Mode == ConflictDocMode.Binary ? "Take current file" : "Restore current version");
            btnInc.Text = textMode ? "Accept incoming" : (doc.Mode == ConflictDocMode.Binary ? "Take incoming file" : "Restore incoming version");
            btnDelSide.Visible = doc.Mode == ConflictDocMode.Deleted || !doc.CurrentSideExists || !doc.IncomingSideExists;
            btnDelSide.Enabled = true;

            comboEnc.Visible = comboEol.Visible = chkStage.Visible = textMode && !tooBig;
            btnSave.Enabled = textMode && !tooBig;

            bool nav = textMode && doc.Regions.Count > 0 && !tooBig;
            btnPrev.Visible = btnNext.Visible = lblCounter.Visible = nav;
            btnJump.Visible = nav;
            btnBulk.Visible = textMode && !tooBig;

            editor.Box.ReadOnly = textMode ? tooBig : true;
            editor.Box.MaxLength = int.MaxValue;

            lblSub.Text = SideHint();
            if (textMode)
            {
                currentConflict = 0;
                RenderEditor();
                UpdateCounter();
                UpdateStatus();
                if (nav) GoToConflict(0);
            }
            else
            {
                ShowModeInfo();
                UpdateStatus();
            }
            LayoutTool();
            LayoutFoot();
        }

        private string SideHint()
        {
            if (doc.Mode == ConflictDocMode.Binary)
                return "This is a binary file - its two versions cannot be merged line by line. Pick which whole file to keep, then save or use the buttons.";
            if (doc.Mode == ConflictDocMode.Deleted)
                return "One side deleted this file while the other side has content for it. Pick which version of the whole file to keep.";
            if (doc.Synthetic)
                return "One side of the merge deleted this file. The views below show each side's whole file - " +
                    "keep one side, or use the Keep file deleted button.";
            string side = inRebase
                ? "Blue = what your rebased branch has so far.   Red = the commit being replayed."
                : "Blue = your branch (" + doc.CurrentBranch + ").   Red = the incoming changes being merged in.";
            return side + "   You can also edit the text yourself and delete the <<<< ==== >>>> lines. Ctrl+S saves.";
        }

        private void ShowModeInfo()
        {
            List<string> info = new List<string>();
            if (doc.Mode == ConflictDocMode.Binary)
                info.Add("Binary conflict: this file holds data (image, executable, ...), so the two versions cannot be merged as text.");
            else
                info.Add("Delete/modify conflict: one side removed this file, the other side has content for it.");
            info.Add("");
            info.Add("Current side (" + doc.CurrentBranch + "): " +
                (doc.CurrentSideExists ? "has this file" : "deleted this file"));
            info.Add("Incoming side: " + (doc.IncomingSideExists ? "has this file" : "deleted this file"));
            info.Add("");
            info.Add("Pick the whole file you want to keep with the buttons above. The chosen version is written");
            info.Add("to the worktree, staged, and the conflict is resolved.");
            int[] kind = new int[info.Count];
            for (int i = 0; i < kind.Length; i++) kind[i] = 8;
            rendering = true;
            editor.Box.Rtf = ConflictPaint.BuildRtf(info, kind, 100000);
            rendering = false;
            editor.RefreshBars();
        }
        private void PrepareMenus()
        {
            jumpMenu = new DarkMenu();
            bulkMenu = new DarkMenu();
            bulkMenu.AddItem("Accept current in ALL conflicts", delegate { AcceptAllHere(ConflictChoice.Current); });
            bulkMenu.AddItem("Accept incoming in ALL conflicts", delegate { AcceptAllHere(ConflictChoice.Incoming); });
            bulkMenu.AddItem("Keep BOTH sides in all conflicts", delegate { AcceptAllHere(ConflictChoice.Both); });
            bulkMenu.Items.Add(new ToolStripSeparator());
            bulkMenu.AddItem("Restore the original conflicted text", delegate { RestoreHere(); });
            bulkMenu.AddItem("Open the file in an external editor", delegate { OpenExternal(); });
            bulkMenu.AddItem("Reveal the file in Explorer", delegate { RevealHere(); });
            comps.Add(jumpMenu);
            comps.Add(bulkMenu);
        }

        private void WireEvents()
        {
            btnCur.Click += delegate { SideAction(ConflictChoice.Current); };
            btnInc.Click += delegate { SideAction(ConflictChoice.Incoming); };
            btnBoth.Click += delegate { ResolveCurrent(ConflictChoice.Both); };
            btnDelSide.Click += delegate { KeepDeleted(); };
            btnPrev.Click += delegate { GoToConflict(currentConflict - 1); };
            btnNext.Click += delegate { GoToConflict(currentConflict + 1); };
            btnJump.Click += delegate
            {
                jumpMenu.Items.Clear();
                for (int i = 0; i < doc.Regions.Count; i++)
                {
                    int idx = i;
                    jumpMenu.AddItem("Conflict " + (i + 1) + " - line " + (doc.Regions[i].StartLine + 1),
                        delegate { GoToConflict(idx); });
                }
                jumpMenu.Show(btnJump, new Point(0, btnJump.Height));
            };
            btnBulk.Click += delegate { bulkMenu.Show(btnBulk, new Point(0, btnBulk.Height)); };
            btnSave.Click += delegate { TrySave(); };
            btnCancel.Click += delegate { TryClose(); };

            editor.Box.TextChanged += delegate
            {
                if (rendering) return;
                userEdited = true;
                dirty = true;
                UpdateStatus();
            };

            KeyDown += delegate(object s, KeyEventArgs e)
            {
                if (e.Control && (e.KeyCode == Keys.S || e.KeyCode == Keys.Enter))
                {
                    e.Handled = true;
                    e.SuppressKeyPress = true;
                    TrySave();
                }
                else if (e.KeyCode == Keys.Escape)
                {
                    e.Handled = true;
                    e.SuppressKeyPress = true;
                    TryClose();
                }
            };
        }

        private bool userEdited;
        private void RenderEditor()
        {
            rendering = true;
            int keepY = editor.ScrollY;
            int[] kind = ConflictPaint.Classify(doc.Lines);
            editor.Box.Rtf = ConflictPaint.BuildRtf(doc.Lines, kind, ConflictDoc.MaxColorLines);
            rendering = false;
            RebuildLineStarts();
            editor.ScrollY = keepY;
            editor.RefreshBars();
        }

        private void RebuildLineStarts()
        {
            lineStart = new int[doc.Lines.Count];
            int idx = 0;
            for (int i = 0; i < doc.Lines.Count; i++)
            {
                lineStart[i] = idx;
                idx += doc.Lines[i].Length + 1;
            }
        }

        private void SyncFromEditor()
        {
            if (!userEdited || doc.Mode != ConflictDocMode.Text) return;
            string s = editor.Box.Text.Replace("\r\n", "\n").Replace('\r', '\n');
            List<string> nl = new List<string>(s.Split('\n'));
            doc.ReplaceLines(nl);
            userEdited = false;
            dirty = true;
        }

        private void GoToConflict(int i)
        {
            if (doc.Regions.Count == 0)
            {
                currentConflict = 0;
                UpdateCounter();
                return;
            }
            if (i < 0) i = doc.Regions.Count - 1;
            if (i > doc.Regions.Count - 1) i = 0;
            currentConflict = i;

            int line = doc.Regions[i].StartLine;
            if (line < 0) line = 0;
            if (line > doc.Lines.Count - 1) line = doc.Lines.Count - 1;
            int charIdx = lineStart[line];
            Point p = editor.Box.GetPositionFromCharIndex(charIdx);
            int cur = editor.ScrollY;
            editor.ScrollY = cur + p.Y - Theme.S(16);
            UpdateCounter();
        }

        private void UpdateControls()
        {
            if (doc.Mode != ConflictDocMode.Text) return;
            bool has = doc.Regions.Count > 0;
            btnCur.Enabled = has && doc.CurrentSideExists;
            btnInc.Enabled = has && doc.IncomingSideExists;
            btnBoth.Enabled = has && doc.CurrentSideExists && doc.IncomingSideExists;
            btnPrev.Visible = btnNext.Visible = lblCounter.Visible = btnJump.Visible = has;
            UpdateCounter();
            UpdateStatus();
            LayoutTool();
        }

        private void UpdateCounter()
        {
            if (doc.Regions.Count == 0)
            {
                lblCounter.Text = "no conflicts left";
                lblCounter.ForeColor = Theme.Green;
            }
            else
            {
                lblCounter.Text = "conflict " + (currentConflict + 1) + " of " + doc.Regions.Count;
                lblCounter.ForeColor = Theme.Muted;
            }
        }

        private void UpdateStatus()
        {
            if (doc.Mode == ConflictDocMode.Text)
            {
                if (doc.Regions.Count > 0)
                {
                    lblStatus.ForeColor = Theme.Muted;
                    lblStatus.Text = doc.Regions.Count + (doc.Regions.Count == 1 ? " conflict" : " conflicts") +
                        " left - pick a side, keep both, or edit the marked lines. Ctrl+S saves.";
                }
                else
                {
                    lblStatus.ForeColor = Theme.Green;
                    lblStatus.Text = "All conflicts resolved. Save writes the file" +
                        (chkStage.Checked ? " and stages it." : ".");
                }
            }
            else
            {
                lblStatus.ForeColor = Theme.Muted;
                lblStatus.Text = "Pick which whole file version to keep. The result is staged automatically.";
            }
        }

        private void SideAction(ConflictChoice choice)
        {
            if (doc.Mode == ConflictDocMode.Text) { ResolveCurrent(choice); return; }
            TakeWholeFile(choice == ConflictChoice.Current);
        }

        private void ResolveCurrent(ConflictChoice choice)
        {
            if (doc.Mode != ConflictDocMode.Text) return;
            if (doc.Synthetic && choice == ConflictChoice.Incoming && !doc.IncomingSideExists) { KeepDeleted(); return; }
            if (doc.Synthetic && choice == ConflictChoice.Current && !doc.CurrentSideExists) { KeepDeleted(); return; }
            SyncFromEditor();
            if (doc.Regions.Count == 0) { UpdateControls(); return; }
            int i = currentConflict;
            if (i >= doc.Regions.Count) i = doc.Regions.Count - 1;
            doc.ResolveConflict(i, choice);
            userEdited = false;
            dirty = true;
            RenderEditor();
            UpdateControls();
            if (doc.Regions.Count > 0) GoToConflict(Math.Min(i, doc.Regions.Count - 1));
        }

        private void AcceptAllHere(ConflictChoice choice)
        {
            if (doc.Mode != ConflictDocMode.Text) return;
            if (doc.Synthetic && choice == ConflictChoice.Incoming && !doc.IncomingSideExists) { KeepDeleted(); return; }
            if (doc.Synthetic && choice == ConflictChoice.Current && !doc.CurrentSideExists) { KeepDeleted(); return; }
            SyncFromEditor();
            doc.AcceptAll(choice);
            userEdited = false;
            dirty = true;
            currentConflict = 0;
            RenderEditor();
            UpdateControls();
        }

        private void RestoreHere()
        {
            if (doc.Mode != ConflictDocMode.Text) return;
            SyncFromEditor();
            if (dirty && !Dialogs.Confirm(this, "Restore original text?",
                "Throw away everything you accepted or typed and put the conflict markers back?", "Restore", false))
                return;
            doc.RestoreOriginal();
            userEdited = false;
            dirty = false;
            currentConflict = 0;
            RenderEditor();
            UpdateControls();
        }

        private void TakeWholeFile(bool ours)
        {
            GitResult r = git.CheckoutSide(doc.PathRel, ours);
            if (!r.Ok) { lblStatus.ForeColor = Theme.Red; lblStatus.Text = "Git could not take that version: " + r.Text; return; }
            GitResult s = git.Stage(doc.PathRel);
            if (!s.Ok) { lblStatus.ForeColor = Theme.Red; lblStatus.Text = "File taken but staging failed: " + s.Text; return; }
            DialogResult = DialogResult.OK;
            Close();
        }

        private void KeepDeleted()
        {
            if (!Dialogs.Confirm(this, "Keep the file deleted?",
                "The file will be removed and its deletion recorded as the resolution.", "Keep deleted", true)) return;
            GitResult r = git.RemovePath(doc.PathRel);
            if (!r.Ok) { lblStatus.ForeColor = Theme.Red; lblStatus.Text = "git rm failed: " + r.Text; return; }
            DialogResult = DialogResult.OK;
            Close();
        }

        private void OpenExternal()
        {
            try { Process.Start(doc.PathFull); }
            catch (Exception ex) { lblStatus.ForeColor = Theme.Red; lblStatus.Text = "Could not open the editor: " + ex.Message; }
        }

        private void RevealHere()
        {
            try { Process.Start("explorer.exe", "/select,\"" + doc.PathFull + "\""); }
            catch { }
        }

        private void TrySave()
        {
            if (doc.Mode != ConflictDocMode.Text) { Close(); return; }
            SyncFromEditor();
            doc.Parse();
            if (doc.Remaining > 0)
            {
                lblStatus.ForeColor = Theme.Red;
                lblStatus.Text = "There " + (doc.Remaining == 1 ? "is still 1 conflict" : "are still " + doc.Remaining + " conflicts") +
                    " - resolve them (or edit the markers away) before saving.";
                GoToConflict(0);
                return;
            }
            doc.SetEncoding((string)comboEnc.SelectedItem);
            doc.SetLineEnding((string)comboEol.SelectedItem);
            try { doc.Save(); }
            catch (Exception ex)
            {
                Dialogs.Error(this, "Could not save", "Writing " + doc.PathRel + " failed.", ex.Message);
                return;
            }
            if (chkStage.Checked)
            {
                GitResult s = git.Stage(doc.PathRel);
                if (!s.Ok) lblStatus.ForeColor = Theme.Yellow;
                lblStatus.Text = s.Ok ? "Saved and staged." : "Saved, but staging failed: " + s.Text;
            }
            DialogResult = DialogResult.OK;
            Close();
        }

        private void TryClose()
        {
            bool changed = dirty || userEdited || doc.Regions.Count != initialRegions;
            if (changed)
            {
                if (!Dialogs.Confirm(this, "Discard the resolution?",
                    "The file keeps its conflict markers, exactly as it was when you opened this window.",
                    "Discard", true)) return;
            }
            DialogResult = DialogResult.Cancel;
            Close();
        }
    }
}
