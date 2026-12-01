using System;
using System.Collections.Generic;
using System.Drawing;
using System.Globalization;
using System.Text;
using System.Windows.Forms;

namespace EchoGit2
{
    internal enum HelpStyle { Heading1, Heading2, Body, Muted, Bullet, Code, Note, Warning, Think, Spacer }

    internal sealed class HelpBlock
    {
        public HelpStyle Style;
        public string Text;

        public HelpBlock(HelpStyle style, string text)
        {
            Style = style;
            Text = text;
        }
    }

    internal sealed class HelpChapter
    {
        public int Number;
        public string Title = "";
        public string Caption = "";
        public HelpVisualKind Visual;
        public List<HelpBlock> Blocks = new List<HelpBlock>();
    }

    /// <summary>
    /// Built-in Git guide: chapter list on the left, readable page in the middle,
    /// a plain-language diagram on the right. English/Russian switch included.
    /// </summary>
    internal sealed class HelpForm : Form
    {
        private string language;
        private List<HelpChapter> chapters = new List<HelpChapter>();
        private int current;
        private bool syncing;

        private Panel headPanel, footPanel, leftPanel, visualPanel, contentHost, mainHost;
        private Label lblTitle, lblSub, lblLang, lblChaptersTitle, lblVisualTitle, lblVisualCaption, lblStep;
        private FlatButton btnEn, btnRu, btnPrev, btnNext, btnClose;
        private DarkList chapterList;
        private RichScroll body;
        private HelpVisual visual;
        private LogoBox logo;

        public string Language { get { return language; } }

        public HelpForm(string lang)
        {
            language = Normalize(lang);

            Text = AppInfo.Name + " help";
            BackColor = Theme.Bg;
            ForeColor = Theme.Text;
            Font = Theme.Ui;
            AutoScaleMode = AutoScaleMode.None;
            DoubleBuffered = true;
            KeyPreview = true;
            StartPosition = FormStartPosition.CenterParent;
            MinimumSize = new Size(Theme.S(1000), Theme.S(620));
            ClientSize = new Size(Theme.S(1280), Theme.S(820));
            try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); }
            catch { }
            try { Theme.DarkTitleBar(this); } catch { }

            BuildUi();
            LoadBook();
        }

        private static string Normalize(string lang)
        {
            if (string.Equals(lang, "ru", StringComparison.OrdinalIgnoreCase)) return "ru";
            if (string.Equals(lang, "en", StringComparison.OrdinalIgnoreCase)) return "en";
            try
            {
                if (CultureInfo.CurrentUICulture.TwoLetterISOLanguageName == "ru") return "ru";
            }
            catch { }
            return "en";
        }

        private void BuildUi()
        {
            headPanel = new Panel();
            headPanel.Dock = DockStyle.Top;
            headPanel.Height = Theme.S(88);
            headPanel.BackColor = Theme.Surface;
            headPanel.Paint += delegate(object s, PaintEventArgs e)
            { Theme.Line(e.Graphics, 0, headPanel.Height - 1, headPanel.Width, headPanel.Height - 1, Theme.Border); };

            logo = new LogoBox();
            headPanel.Controls.Add(logo);

            lblTitle = new Label();
            lblTitle.AutoSize = false;
            lblTitle.Font = Theme.UiTitle;
            lblTitle.ForeColor = Theme.Text;
            lblTitle.BackColor = Theme.Surface;
            headPanel.Controls.Add(lblTitle);

            lblSub = new Label();
            lblSub.AutoSize = false;
            lblSub.Font = Theme.UiSmall;
            lblSub.ForeColor = Theme.Muted;
            lblSub.BackColor = Theme.Surface;
            headPanel.Controls.Add(lblSub);

            lblLang = new Label();
            lblLang.AutoSize = false;
            lblLang.Font = Theme.UiSemiSmall;
            lblLang.ForeColor = Theme.Faint;
            lblLang.BackColor = Theme.Surface;
            lblLang.TextAlign = ContentAlignment.MiddleRight;
            lblLang.Text = "LANGUAGE";
            headPanel.Controls.Add(lblLang);

            btnEn = new FlatButton("English", BtnKind.Ghost);
            btnEn.Small = true;
            btnEn.Click += delegate { SwitchLanguage("en"); };
            headPanel.Controls.Add(btnEn);

            btnRu = new FlatButton("Русский", BtnKind.Ghost);
            btnRu.Small = true;
            btnRu.Click += delegate { SwitchLanguage("ru"); };
            headPanel.Controls.Add(btnRu);

            mainHost = new Panel();
            mainHost.Dock = DockStyle.Fill;
            mainHost.BackColor = Theme.Bg;

            contentHost = new Panel();
            contentHost.Dock = DockStyle.Fill;
            contentHost.BackColor = Theme.Bg;
            contentHost.Padding = new Padding(Theme.S(28), Theme.S(6), Theme.S(26), Theme.S(6));

            body = new RichScroll(false, true);
            body.Dock = DockStyle.Fill;
            body.BackColor = Theme.Bg;
            body.Box.ReadOnly = true;
            body.Box.BackColor = Theme.Bg;
            body.Box.ForeColor = Theme.Text;
            body.Box.BorderStyle = BorderStyle.None;
            body.Box.DetectUrls = false;
            body.Box.HideSelection = false;
            body.Box.ShortcutsEnabled = true;
            body.Box.AcceptsTab = true;
            contentHost.Controls.Add(body);

            visualPanel = new Panel();
            visualPanel.Dock = DockStyle.Right;
            visualPanel.Width = Theme.S(356);
            visualPanel.BackColor = Theme.Surface;
            visualPanel.Paint += delegate(object s, PaintEventArgs e)
            { Theme.Line(e.Graphics, 0, 0, 0, visualPanel.Height, Theme.Border); };
            visualPanel.Resize += delegate { LayoutVisual(); };

            lblVisualTitle = new Label();
            lblVisualTitle.AutoSize = false;
            lblVisualTitle.Font = Theme.UiSemiSmall;
            lblVisualTitle.ForeColor = Theme.Faint;
            lblVisualTitle.BackColor = Theme.Surface;
            lblVisualTitle.Text = "VISUAL";
            visualPanel.Controls.Add(lblVisualTitle);

            visual = new HelpVisual();
            visualPanel.Controls.Add(visual);

            lblVisualCaption = new Label();
            lblVisualCaption.AutoSize = false;
            lblVisualCaption.Font = Theme.Ui;
            lblVisualCaption.ForeColor = Theme.Muted;
            lblVisualCaption.BackColor = Theme.Surface;
            lblVisualCaption.TextAlign = ContentAlignment.MiddleLeft;
            visualPanel.Controls.Add(lblVisualCaption);

            leftPanel = new Panel();
            leftPanel.Dock = DockStyle.Left;
            leftPanel.Width = Theme.S(266);
            leftPanel.BackColor = Theme.Surface;
            leftPanel.Paint += delegate(object s, PaintEventArgs e)
            { Theme.Line(e.Graphics, leftPanel.Width - 1, 0, leftPanel.Width - 1, leftPanel.Height, Theme.Border); };
            leftPanel.Resize += delegate { LayoutLeft(); };

            lblChaptersTitle = new Label();
            lblChaptersTitle.AutoSize = false;
            lblChaptersTitle.Font = Theme.UiSemiSmall;
            lblChaptersTitle.ForeColor = Theme.Faint;
            lblChaptersTitle.BackColor = Theme.Surface;
            lblChaptersTitle.Text = "CHAPTERS";
            leftPanel.Controls.Add(lblChaptersTitle);

            chapterList = new DarkList();
            chapterList.BackColor = Theme.Surface;
            chapterList.EmptyText = "No chapters";
            chapterList.SetRowHeight(33);
            chapterList.SelectionChanged += delegate { SelectionChanged(); };
            leftPanel.Controls.Add(chapterList);

            mainHost.Controls.Add(contentHost);
            mainHost.Controls.Add(visualPanel);
            mainHost.Controls.Add(leftPanel);

            footPanel = new Panel();
            footPanel.Dock = DockStyle.Bottom;
            footPanel.Height = Theme.S(64);
            footPanel.BackColor = Theme.Surface;
            footPanel.Paint += delegate(object s, PaintEventArgs e)
            { Theme.Line(e.Graphics, 0, 0, footPanel.Width, 0, Theme.Border); };
            footPanel.Resize += delegate { LayoutFoot(); };

            btnPrev = new FlatButton("\u25C0  Previous", BtnKind.Ghost);
            btnPrev.Click += delegate { GoTo(current - 1); };
            footPanel.Controls.Add(btnPrev);

            btnNext = new FlatButton("Next  \u25B6", BtnKind.Primary);
            btnNext.Click += delegate { GoTo(current + 1); };
            footPanel.Controls.Add(btnNext);

            lblStep = new Label();
            lblStep.AutoSize = false;
            lblStep.Font = Theme.UiSmall;
            lblStep.ForeColor = Theme.Faint;
            lblStep.BackColor = Theme.Surface;
            lblStep.TextAlign = ContentAlignment.MiddleLeft;
            footPanel.Controls.Add(lblStep);

            btnClose = new FlatButton("Close", BtnKind.Ghost);
            btnClose.Click += delegate { Close(); };
            footPanel.Controls.Add(btnClose);

            Controls.Add(mainHost);
            Controls.Add(footPanel);
            Controls.Add(headPanel);

            headPanel.Resize += delegate { LayoutHead(); };
            LayoutHead();
            LayoutLeft();
            LayoutVisual();
            LayoutFoot();

            KeyDown += delegate(object s, KeyEventArgs e)
            {
                if (e.KeyCode == Keys.Escape)
                {
                    e.Handled = true;
                    e.SuppressKeyPress = true;
                    Close();
                }
            };
        }

        private void LayoutHead()
        {
            int pad = Theme.S(18);
            logo.SetBounds(pad, (headPanel.Height - Theme.S(38)) / 2, Theme.S(38), Theme.S(38));

            int y = (headPanel.Height - Theme.S(26)) / 2;
            int right = headPanel.Width - pad;
            btnRu.Size = btnRu.GetPreferredSize(Size.Empty);
            btnRu.SetBounds(right - btnRu.Width, y, btnRu.Width, Theme.S(26));
            right = btnRu.Left - Theme.S(6);
            btnEn.Size = btnEn.GetPreferredSize(Size.Empty);
            btnEn.SetBounds(right - btnEn.Width, y, btnEn.Width, Theme.S(26));
            right = btnEn.Left - Theme.S(12);
            lblLang.SetBounds(right - Theme.S(78), y, Theme.S(78), Theme.S(26));
            right -= Theme.S(90);

            int left = pad + Theme.S(52);
            lblTitle.SetBounds(left, Theme.S(13), Math.Max(Theme.S(160), right - left), Theme.S(28));
            lblSub.SetBounds(left, Theme.S(44), Math.Max(Theme.S(160), right - left), Theme.S(22));
        }

        private void LayoutLeft()
        {
            lblChaptersTitle.SetBounds(Theme.S(16), Theme.S(14), leftPanel.Width - Theme.S(32), Theme.S(20));
            chapterList.SetBounds(Theme.S(6), Theme.S(40), leftPanel.Width - Theme.S(12),
                Math.Max(Theme.S(100), leftPanel.Height - Theme.S(48)));
        }

        private void LayoutVisual()
        {
            int w = visualPanel.Width;
            int h = visualPanel.Height;
            lblVisualTitle.SetBounds(Theme.S(18), Theme.S(14), w - Theme.S(36), Theme.S(20));
            int capH = Theme.S(96);
            visual.SetBounds(Theme.S(12), Theme.S(40), w - Theme.S(24),
                Math.Max(Theme.S(120), h - Theme.S(40) - capH - Theme.S(10)));
            lblVisualCaption.SetBounds(Theme.S(20), h - capH - Theme.S(4), w - Theme.S(40), capH);
        }

        private void LayoutFoot()
        {
            int y = (footPanel.Height - Theme.S(32)) / 2;
            btnPrev.Size = btnPrev.GetPreferredSize(Size.Empty);
            btnPrev.SetBounds(Theme.S(18), y, btnPrev.Width, Theme.S(32));
            btnNext.Size = btnNext.GetPreferredSize(Size.Empty);
            btnNext.SetBounds(btnPrev.Right + Theme.S(8), y, btnNext.Width, Theme.S(32));

            btnClose.Size = btnClose.GetPreferredSize(Size.Empty);
            btnClose.SetBounds(footPanel.Width - Theme.S(18) - btnClose.Width, y, btnClose.Width, Theme.S(32));

            int left = btnNext.Right + Theme.S(18);
            lblStep.SetBounds(left, y + Theme.S(5), Math.Max(Theme.S(80),
                btnClose.Left - left - Theme.S(20)), Theme.S(24));
        }

        private void LoadBook()
        {
            bool ru = language == "ru";
            chapters = ru ? HelpText.Russian() : HelpText.English();

            Text = (ru ? "Справка по Git" : "Git guide") + " - " + AppInfo.Name;
            lblTitle.Text = ru ? "Руководство по Git" : "Git guide";
            lblSub.Text = ru
                ? "Простыми словами: что такое Git, что нажимать и что делать, когда всё сломалось."
                : "Plain words: what Git is, what to click, and what to do when something breaks.";
            lblChaptersTitle.Text = ru ? "ГЛАВЫ" : "CHAPTERS";
            lblVisualTitle.Text = ru ? "КАРТИНКА" : "VISUAL";
            lblChaptersTitle.Text = ru ? "ГЛАВЫ" : "CHAPTERS";
            btnPrev.Text = ru ? "\u25C0  Назад" : "\u25C0  Previous";
            btnNext.Text = ru ? "Дальше  \u25B6" : "Next  \u25B6";
            btnClose.Text = ru ? "Закрыть" : "Close";
            btnEn.Kind = language == "en" ? BtnKind.Primary : BtnKind.Ghost;
            btnRu.Kind = language == "ru" ? BtnKind.Primary : BtnKind.Ghost;
            btnEn.Invalidate();
            btnRu.Invalidate();

            BuildChapterRows(current);
            ShowChapter(current, true);
            LayoutFoot();
        }

        private void BuildChapterRows(int keep)
        {
            List<ListRow> rows = new List<ListRow>();
            for (int i = 0; i < chapters.Count; i++)
            {
                ListRow r = new ListRow();
                r.Text = chapters[i].Number + ". " + chapters[i].Title;
                r.Tooltip = chapters[i].Title;
                r.Tag = i;
                rows.Add(r);
            }
            syncing = true;
            chapterList.SetRows(rows);
            if (keep >= 0 && keep < rows.Count) chapterList.SelectedIndex = keep;
            syncing = false;
        }

        private void SelectionChanged()
        {
            if (syncing) return;
            ListRow r = chapterList.SelectedRow;
            if (r == null) return;
            int index = (int)r.Tag;
            if (index != current) ShowChapter(index, true);
        }

        private void SwitchLanguage(string lang)
        {
            if (lang == language) return;
            language = lang;
            LoadBook();
        }

        private void GoTo(int index)
        {
            if (index < 0 || index >= chapters.Count) return;
            ShowChapter(index, true);
        }

        private void ShowChapter(int index, bool top)
        {
            if (chapters.Count == 0) return;
            if (index < 0) index = 0;
            if (index >= chapters.Count) index = chapters.Count - 1;
            current = index;

            syncing = true;
            chapterList.SelectedIndex = index;
            syncing = false;

            HelpChapter c = chapters[index];
            body.Box.Rtf = BuildRtf(c.Blocks);
            body.Box.Select(0, 0);
            if (top)
            {
                body.ScrollY = 0;
                body.RefreshBars();
            }

            visual.Kind = c.Visual;
            visual.Russian = language == "ru";
            visual.Invalidate();
            lblVisualCaption.Text = c.Caption;
            lblStep.Text = (language == "ru" ? "Глава " : "Chapter ") + c.Number +
                (language == "ru" ? "  ·  всего " : "  ·  ") + chapters.Count +
                (language == "ru" ? "" : " chapters");
            btnPrev.Enabled = index > 0;
            btnNext.Enabled = index < chapters.Count - 1;
        }

        private static string BuildRtf(List<HelpBlock> blocks)
        {
            StringBuilder sb = new StringBuilder(65536);
            sb.Append(@"{\rtf1\ansi\ansicpg1252\deff0");
            sb.Append(@"{\fonttbl{\f0\fswiss Segoe UI;}{\f1\fmodern Consolas;}}");
            sb.Append(@"{\colortbl ;\red230\green233\blue238;\red152\green160\blue172;");
            sb.Append(@"\red91\green157\blue255;\red112\green202\blue132;\red240\green110\blue110;");
            sb.Append(@"\red226\green184\blue92;\red190\green145\blue245;\red108\green116\blue128;}");

            foreach (HelpBlock b in blocks)
            {
                switch (b.Style)
                {
                    case HelpStyle.Heading1:
                        sb.Append(@"\pard\sb0\sa160\keep\cf3\b\fs30 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\b0\f0\par").Append('\n');
                        break;
                    case HelpStyle.Heading2:
                        sb.Append(@"\pard\sb220\sa90\keep\cf1\b\fs24 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\b0\f0\par").Append('\n');
                        break;
                    case HelpStyle.Body:
                        sb.Append(@"\pard\sa120\sl300\slmult1\cf1\fs22 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\f0\par").Append('\n');
                        break;
                    case HelpStyle.Muted:
                        sb.Append(@"\pard\sa100\sl280\slmult1\cf2\fs20 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\f0\par").Append('\n');
                        break;
                    case HelpStyle.Bullet:
                        sb.Append(@"\pard\sa90\li360\fi-180\sl300\slmult1\cf3\fs22 \u8226?\tab \cf1 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\f0\par").Append('\n');
                        break;
                    case HelpStyle.Code:
                        sb.Append(@"\pard\sa80\li180\sl260\slmult1\cf4\f1\fs19 ");
                        string[] lines = (b.Text ?? "").Replace("\r\n", "\n").Replace('\r', '\n').Split('\n');
                        for (int i = 0; i < lines.Length; i++)
                        {
                            AppendEscaped(sb, lines[i]);
                            if (i < lines.Length - 1) sb.Append(@"\line ");
                        }
                        sb.Append(@"\f0\par").Append('\n');
                        break;
                    case HelpStyle.Note:
                        sb.Append(@"\pard\sa140\li180\sl300\slmult1\cf6\fs20 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\f0\par").Append('\n');
                        break;
                    case HelpStyle.Warning:
                        sb.Append(@"\pard\sa140\li180\sl300\slmult1\cf5\fs20 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\f0\par").Append('\n');
                        break;
                    case HelpStyle.Think:
                        sb.Append(@"\pard\sa140\li180\sl300\slmult1\cf7\fs20 ");
                        AppendEscaped(sb, b.Text);
                        sb.Append(@"\f0\par").Append('\n');
                        break;
                    case HelpStyle.Spacer:
                        sb.Append(@"\pard\sa0\par").Append('\n');
                        break;
                }
            }
            sb.Append('}');
            return sb.ToString();
        }

        private static void AppendEscaped(StringBuilder sb, string s)
        {
            if (s == null) return;
            for (int i = 0; i < s.Length; i++)
            {
                char ch = s[i];
                if (ch == '\\') sb.Append(@"\\");
                else if (ch == '{') sb.Append(@"\{");
                else if (ch == '}') sb.Append(@"\}");
                else if (ch == '\t') sb.Append(@"\tab ");
                else if (ch == '\r') { }
                else if (ch == '\n') sb.Append(@"\line ");
                else if (ch < 32) sb.Append(' ');
                else if (ch > 127)
                {
                    int code = ch;
                    if (code > 32767) code -= 65536;
                    sb.Append(@"\u").Append(code).Append('?');
                }
                else sb.Append(ch);
            }
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            Theme.DarkTitleBar(this);
        }
    }
}
