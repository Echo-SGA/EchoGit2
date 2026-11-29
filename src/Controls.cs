using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

namespace EchoGit2
{
    internal enum BtnKind { Primary, Ghost, Subtle, Danger }

    internal class FlatButton : Control
    {
        public BtnKind Kind = BtnKind.Ghost;
        public bool Small;
        private bool hover, down;

        public FlatButton()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
            Cursor = Cursors.Hand;
            TabStop = false;
        }

        public FlatButton(string text, BtnKind kind)
            : this()
        {
            Text = text;
            Kind = kind;
        }

        private Font PaintFont
        {
            get { return Small ? Theme.UiSemiSmall : Theme.UiSemi; }
        }

        public override Size GetPreferredSize(Size proposedSize)
        {
            Size sz = TextRenderer.MeasureText(Text, PaintFont, new Size(int.MaxValue, int.MaxValue),
                TextFormatFlags.NoPadding | TextFormatFlags.SingleLine);
            int padX = Small ? Theme.S(11) : Theme.S(15);
            return new Size(sz.Width + padX * 2, Small ? Theme.S(26) : Theme.S(32));
        }

        protected override void OnTextChanged(EventArgs e)
        {
            base.OnTextChanged(e);
            Invalidate();
        }

        protected override void OnEnabledChanged(EventArgs e)
        {
            base.OnEnabledChanged(e);
            Invalidate();
        }

        protected override void OnMouseEnter(EventArgs e)
        {
            hover = true;
            Invalidate();
            base.OnMouseEnter(e);
        }

        protected override void OnMouseLeave(EventArgs e)
        {
            hover = false;
            down = false;
            Invalidate();
            base.OnMouseLeave(e);
        }

        protected override void OnMouseDown(MouseEventArgs e)
        {
            down = true;
            Invalidate();
            base.OnMouseDown(e);
        }

        protected override void OnMouseUp(MouseEventArgs e)
        {
            down = false;
            Invalidate();
            base.OnMouseUp(e);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Rectangle r = new Rectangle(0, 0, Width, Height);
            int rad = Theme.S(6);
            Color fill = Color.Transparent;
            Color border = Color.Transparent;
            Color txt = Theme.Text;

            switch (Kind)
            {
                case BtnKind.Primary:
                    fill = down ? Theme.AccentDeep : (hover ? Color.FromArgb(122, 177, 255) : Theme.Accent);
                    txt = Color.FromArgb(9, 17, 30);
                    break;
                case BtnKind.Ghost:
                    fill = down ? Theme.Surface3 : (hover ? Theme.Surface3 : Theme.Surface2);
                    border = hover ? Theme.Mix(Theme.Border, Theme.Accent, 0.35f) : Theme.Border;
                    break;
                case BtnKind.Subtle:
                    fill = hover ? Theme.Surface2 : Color.Transparent;
                    txt = hover ? Theme.Text : Theme.Muted;
                    break;
                case BtnKind.Danger:
                    fill = hover ? Color.FromArgb(52, 27, 30) : Color.Transparent;
                    border = hover ? Color.FromArgb(96, 46, 50) : Color.Transparent;
                    txt = Theme.Red;
                    break;
            }

            if (!Enabled)
            {
                txt = Theme.Faint;
                if (fill != Color.Transparent) fill = Color.FromArgb(70, fill);
                if (border != Color.Transparent) border = Color.FromArgb(70, border);
            }

            Theme.FillRound(g, r, rad, fill);
            Theme.StrokeRound(g, r, rad, border);
            Theme.DrawText(g, Text, PaintFont, r, txt,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);
        }
    }

    internal class TabStrip : Control
    {
        public string[] Items = new string[0];
        private int selected;
        private int hover = -1;
        private readonly List<Rectangle> rects = new List<Rectangle>();

        public event EventHandler SelectedIndexChanged;

        public TabStrip()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
            BackColor = Theme.Surface;
            Font = Theme.UiSemi;
        }

        public int Selected
        {
            get { return selected; }
            set
            {
                if (value < 0 || value >= Items.Length || value == selected) return;
                selected = value;
                Invalidate();
                if (SelectedIndexChanged != null) SelectedIndexChanged(this, EventArgs.Empty);
            }
        }

        protected override void OnMouseMove(MouseEventArgs e)
        {
            base.OnMouseMove(e);
            int h = HitTest(e.X, e.Y);
            if (h != hover)
            {
                hover = h;
                Cursor = h >= 0 ? Cursors.Hand : Cursors.Default;
                Invalidate();
            }
        }

        protected override void OnMouseLeave(EventArgs e)
        {
            base.OnMouseLeave(e);
            if (hover != -1)
            {
                hover = -1;
                Invalidate();
            }
        }

        protected override void OnMouseDown(MouseEventArgs e)
        {
            base.OnMouseDown(e);
            int h = HitTest(e.X, e.Y);
            if (h >= 0) Selected = h;
        }

        private int HitTest(int x, int y)
        {
            for (int i = 0; i < rects.Count; i++)
                if (rects[i].Contains(x, y)) return i;
            return -1;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.Clear(Theme.Surface);
            Theme.Line(g, 0, Height - 1, Width, Height - 1, Theme.Border);

            rects.Clear();
            int x = Theme.S(10);
            for (int i = 0; i < Items.Length; i++)
            {
                Size sz = TextRenderer.MeasureText(Items[i], Theme.UiSemi, new Size(int.MaxValue, int.MaxValue),
                    TextFormatFlags.NoPadding | TextFormatFlags.SingleLine);
                int w = sz.Width + Theme.S(28);
                Rectangle r = new Rectangle(x, 0, w, Height - 1);
                rects.Add(r);

                bool sel = i == selected;
                Color c = sel ? Theme.Text : (i == hover ? Theme.Text : Theme.Muted);
                Theme.DrawText(g, Items[i], Theme.UiSemi, r, c,
                    TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);

                if (sel)
                {
                    int uw = Math.Min(w - Theme.S(12), sz.Width + Theme.S(2));
                    int ux = r.X + (r.Width - uw) / 2;
                    Theme.FillRound(g, new Rectangle(ux, Height - Theme.S(3), uw, Theme.S(2)), 1, Theme.Accent);
                }
                x += w;
            }
        }
    }

    internal sealed class ListRow
    {
        public string Text;
        public string Sub;
        public string Left;
        public string Badge;
        public Color BadgeColor;
        public bool IsHeader;
        public object Tag;
        public string Tooltip;
    }

    internal class DarkList : Control
    {
        private readonly List<ListRow> rows = new List<ListRow>();
        private int sel = -1;
        private int hover = -1;
        private int scroll;
        private int rowH;
        private int headH;
        private bool dragging;
        private int dragOffset;

        public string EmptyText = "Nothing here";
        public bool ShowScrollbar = true;
        public event EventHandler SelectionChanged;
        public event EventHandler ItemActivated;
        public event MouseEventHandler RowRightClick;

        public DarkList()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.Selectable, true);
            BackColor = Theme.Surface;
            TabStop = true;
            rowH = Theme.S(30);
            headH = Theme.S(28);
        }

        public List<ListRow> Rows { get { return rows; } }

        public ListRow SelectedRow
        {
            get { return sel >= 0 && sel < rows.Count ? rows[sel] : null; }
        }

        public int SelectedIndex
        {
            get { return sel; }
            set
            {
                int v = value;
                if (v >= 0 && v < rows.Count && rows[v].IsHeader) v = NextSelectable(v, 1);
                if (v < 0 || v >= rows.Count) v = -1;
                if (v == sel) return;
                sel = v;
                EnsureVisible();
                Invalidate();
                if (SelectionChanged != null) SelectionChanged(this, EventArgs.Empty);
            }
        }

        public void ClearSelection()
        {
            if (sel != -1)
            {
                sel = -1;
                Invalidate();
                if (SelectionChanged != null) SelectionChanged(this, EventArgs.Empty);
            }
        }

        public void SetRows(List<ListRow> newRows)
        {
            object oldTag = SelectedRow != null ? SelectedRow.Tag : null;
            string oldKey = oldTag == null && SelectedRow != null ? SelectedRow.Text : null;
            rows.Clear();
            rows.AddRange(newRows);
            sel = -1;
            scroll = 0;
            if (oldTag != null || oldKey != null)
            {
                for (int i = 0; i < rows.Count; i++)
                {
                    if (rows[i].IsHeader) continue;
                    if (oldTag != null && object.Equals(rows[i].Tag, oldTag)) { sel = i; break; }
                    if (oldTag == null && rows[i].Text == oldKey) { sel = i; break; }
                }
            }
            ClampScroll();
            Invalidate();
        }

        public void SetRowHeight(int h)
        {
            rowH = Theme.S(h);
            Invalidate();
        }

        private int ContentHeight
        {
            get
            {
                int h = 0;
                for (int i = 0; i < rows.Count; i++) h += rows[i].IsHeader ? headH : rowH;
                return h;
            }
        }

        private int MaxScroll
        {
            get { return Math.Max(0, ContentHeight - Height + Theme.S(6)); }
        }

        private void ClampScroll()
        {
            if (scroll > MaxScroll) scroll = MaxScroll;
            if (scroll < 0) scroll = 0;
        }

        private int NextSelectable(int from, int dir)
        {
            int i = from;
            while (i >= 0 && i < rows.Count)
            {
                if (!rows[i].IsHeader) return i;
                i += dir;
            }
            return -1;
        }

        private void EnsureVisible()
        {
            if (sel < 0 || Height <= 0) return;
            int y = 0;
            for (int i = 0; i < sel; i++) y += rows[i].IsHeader ? headH : rowH;
            int h = rows[sel].IsHeader ? headH : rowH;
            if (y < scroll) scroll = y;
            if (y + h > scroll + Height) scroll = y + h - Height;
            ClampScroll();
        }

        private int HitTest(int x, int y)
        {
            if (x > Width - (ShowScrollbar ? Theme.S(10) : 0)) return -1;
            int cy = -scroll;
            for (int i = 0; i < rows.Count; i++)
            {
                int h = rows[i].IsHeader ? headH : rowH;
                if (y >= cy && y < cy + h) return i;
                cy += h;
            }
            return -1;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.Clear(BackColor);

            if (rows.Count == 0)
            {
                Theme.DrawText(g, EmptyText, Theme.Ui, ClientRectangle, Theme.Faint,
                    TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.WordBreak);
                return;
            }

            int cy = -scroll;
            int scrollbarW = ShowScrollbar ? Theme.S(10) : 0;
            int textRight = Width - scrollbarW - Theme.S(14);

            for (int i = 0; i < rows.Count; i++)
            {
                ListRow row = rows[i];
                int h = row.IsHeader ? headH : rowH;
                if (cy + h >= 0 && cy <= Height)
                {
                    Rectangle rr = new Rectangle(0, cy, Width - scrollbarW, h);
                    if (row.IsHeader)
                    {
                        Rectangle tr = new Rectangle(Theme.S(16), cy, Width - Theme.S(30), h);
                        Theme.DrawText(g, row.Text.ToUpperInvariant(), Theme.UiSemiSmall, tr, Theme.Faint,
                            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);
                    }
                    else
                    {
                        bool selected = i == sel;
                        if (selected)
                        {
                            Theme.FillRound(g, new Rectangle(Theme.S(5), cy + Theme.S(1), Width - scrollbarW - Theme.S(10), h - Theme.S(2)),
                                Theme.S(5), Color.FromArgb(46, 52, 63));
                        }
                        else if (i == hover)
                        {
                            Theme.FillRound(g, new Rectangle(Theme.S(5), cy + Theme.S(1), Width - scrollbarW - Theme.S(10), h - Theme.S(2)),
                                Theme.S(5), Theme.Surface2);
                        }

                        int x = Theme.S(14);
                        if (!string.IsNullOrEmpty(row.Left))
                        {
                            Rectangle lr = new Rectangle(x, cy, Theme.S(66), h);
                            Theme.DrawText(g, row.Left, Theme.MonoSmall, lr, Theme.Accent,
                                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);
                            x += Theme.S(70);
                        }
                        else if (!string.IsNullOrEmpty(row.Badge))
                        {
                            Rectangle chip = new Rectangle(x, cy + (h - Theme.S(18)) / 2, Theme.S(18), Theme.S(18));
                            Color bc = row.BadgeColor.A == 0 ? Theme.Muted : row.BadgeColor;
                            Theme.FillRound(g, chip, Theme.S(4), Color.FromArgb(34, bc));
                            Theme.DrawText(g, row.Badge, Theme.UiSemiSmall, chip, bc,
                                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);
                            x += Theme.S(26);
                        }

                        int subW = 0;
                        if (!string.IsNullOrEmpty(row.Sub))
                        {
                            Size subSize = TextRenderer.MeasureText(row.Sub, Theme.UiSmall, new Size(int.MaxValue, int.MaxValue),
                                TextFormatFlags.NoPadding | TextFormatFlags.SingleLine);
                            subW = subSize.Width + Theme.S(16);
                            Rectangle sr = new Rectangle(textRight - subSize.Width, cy, subSize.Width, h);
                            Theme.DrawText(g, row.Sub, Theme.UiSmall, sr, Theme.Faint,
                                TextFormatFlags.Right | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);
                        }

                        Rectangle tr = new Rectangle(x, cy, Math.Max(Theme.S(20), textRight - subW - x), h);
                        Theme.DrawText(g, row.Text, Theme.Ui, tr, selected ? Theme.Text : Theme.Text,
                            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.EndEllipsis);
                    }
                }
                cy += h;
            }

            if (ShowScrollbar && ContentHeight > Height)
            {
                int trackTop = Theme.S(4);
                int trackH = Height - Theme.S(8);
                int thumbH = Math.Max(Theme.S(30), (int)((long)trackH * Height / Math.Max(1, ContentHeight)));
                int maxS = MaxScroll;
                int thumbY = trackTop + (maxS == 0 ? 0 : (int)((long)(trackH - thumbH) * scroll / maxS));
                Theme.FillRound(g, new Rectangle(Width - Theme.S(8), thumbY, Theme.S(4), thumbH), Theme.S(2),
                    dragging ? Theme.Mix(Theme.Border, Theme.Text, 0.35f) : Theme.Border);
            }
        }

        protected override void OnMouseMove(MouseEventArgs e)
        {
            base.OnMouseMove(e);
            if (dragging)
            {
                int trackH = Height - Theme.S(8);
                int maxS = MaxScroll;
                int thumbH = Math.Max(Theme.S(30), (int)((long)trackH * Height / Math.Max(1, ContentHeight)));
                int span = Math.Max(1, trackH - thumbH);
                int y = e.Y - Theme.S(4) - dragOffset;
                if (y < 0) y = 0;
                if (y > span) y = span;
                scroll = maxS * y / span;
                ClampScroll();
                Invalidate();
                return;
            }
            int h = HitTest(e.X, e.Y);
            if (h != hover)
            {
                hover = h;
                Cursor = (h >= 0 && !rows[h].IsHeader) ? Cursors.Hand : Cursors.Default;
                Invalidate();
            }
        }

        protected override void OnMouseLeave(EventArgs e)
        {
            base.OnMouseLeave(e);
            if (hover != -1)
            {
                hover = -1;
                Invalidate();
            }
        }

        protected override void OnMouseDown(MouseEventArgs e)
        {
            base.OnMouseDown(e);
            Focus();
            if (e.Button == MouseButtons.Left && ShowScrollbar && e.X >= Width - Theme.S(10) && ContentHeight > Height)
            {
                dragging = true;
                dragOffset = e.Y - Theme.S(4);
                Invalidate();
                return;
            }
            int idx = HitTest(e.X, e.Y);
            if (idx < 0 || rows[idx].IsHeader) return;
            SelectedIndex = idx;
            if (e.Button == MouseButtons.Right)
            {
                if (RowRightClick != null) RowRightClick(this, e);
            }
            else if (e.Clicks >= 2)
            {
                if (ItemActivated != null) ItemActivated(this, EventArgs.Empty);
            }
        }

        protected override void OnMouseUp(MouseEventArgs e)
        {
            base.OnMouseUp(e);
            if (dragging)
            {
                dragging = false;
                Invalidate();
            }
        }

        protected override void OnResize(EventArgs e)
        {
            base.OnResize(e);
            ClampScroll();
            Invalidate();
        }

        protected override void OnMouseWheel(MouseEventArgs e)
        {
            base.OnMouseWheel(e);
            scroll -= (e.Delta / 120) * rowH * 3;
            ClampScroll();
            Invalidate();
        }

        protected override bool IsInputKey(Keys keyData)
        {
            switch (keyData & Keys.KeyCode)
            {
                case Keys.Up:
                case Keys.Down:
                case Keys.PageUp:
                case Keys.PageDown:
                case Keys.Home:
                case Keys.End:
                case Keys.Enter:
                    return true;
            }
            return base.IsInputKey(keyData);
        }

        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (e.KeyCode == Keys.Down)
            {
                int n = NextSelectable(sel + 1, 1);
                if (n >= 0) SelectedIndex = n;
                e.Handled = true;
            }
            else if (e.KeyCode == Keys.Up)
            {
                int n = NextSelectable(sel - 1, -1);
                if (n >= 0) SelectedIndex = n;
                e.Handled = true;
            }
            else if (e.KeyCode == Keys.PageDown)
            {
                for (int k = 0; k < 8; k++)
                {
                    int n = NextSelectable(sel + 1, 1);
                    if (n < 0) break;
                    sel = n;
                }
                EnsureVisible();
                Invalidate();
                if (SelectionChanged != null) SelectionChanged(this, EventArgs.Empty);
            }
            else if (e.KeyCode == Keys.PageUp)
            {
                for (int k = 0; k < 8; k++)
                {
                    int n = NextSelectable(sel - 1, -1);
                    if (n < 0) break;
                    sel = n;
                }
                EnsureVisible();
                Invalidate();
                if (SelectionChanged != null) SelectionChanged(this, EventArgs.Empty);
            }
            else if (e.KeyCode == Keys.Home)
            {
                SelectedIndex = NextSelectable(0, 1);
            }
            else if (e.KeyCode == Keys.End)
            {
                SelectedIndex = NextSelectable(rows.Count - 1, -1);
            }
            else if (e.KeyCode == Keys.Enter)
            {
                if (ItemActivated != null) ItemActivated(this, EventArgs.Empty);
                e.Handled = true;
            }
        }
    }

    internal class DarkTextBox : Control
    {
        public readonly TextBox Inner;
        private readonly Label placeholderLabel;
        private bool focused;
        private string placeholder = "";

        public DarkTextBox(bool multiline)
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
            BackColor = Theme.Surface2;
            Padding = new Padding(Theme.S(9), Theme.S(7), Theme.S(9), Theme.S(7));

            Inner = new TextBox();
            Inner.BorderStyle = BorderStyle.None;
            Inner.BackColor = Theme.Surface2;
            Inner.ForeColor = Theme.Text;
            Inner.Font = Theme.Ui;
            Inner.Multiline = multiline;
            Inner.AcceptsReturn = multiline;
            Inner.AcceptsTab = false;
            if (multiline)
            {
                Inner.ScrollBars = ScrollBars.None;
                Inner.Font = new Font("Segoe UI", 9.75f);
            }
            Inner.GotFocus += delegate { focused = true; UpdatePlaceholder(); Invalidate(); };
            Inner.LostFocus += delegate { focused = false; UpdatePlaceholder(); Invalidate(); };
            Inner.TextChanged += delegate { UpdatePlaceholder(); OnTextChanged(EventArgs.Empty); };
            Controls.Add(Inner);
            Inner.Dock = DockStyle.Fill;

            placeholderLabel = new Label();
            placeholderLabel.AutoSize = false;
            placeholderLabel.BackColor = Theme.Surface2;
            placeholderLabel.ForeColor = Theme.Faint;
            placeholderLabel.Font = Inner.Font;
            placeholderLabel.TextAlign = multiline ? ContentAlignment.TopLeft : ContentAlignment.MiddleLeft;
            placeholderLabel.Cursor = Cursors.IBeam;
            placeholderLabel.Visible = false;
            placeholderLabel.Click += delegate { Inner.Focus(); };
            Controls.Add(placeholderLabel);
            placeholderLabel.BringToFront();
        }

        public override string Text
        {
            get { return Inner.Text; }
            set { Inner.Text = value; }
        }

        public string Placeholder
        {
            set
            {
                placeholder = value ?? "";
                placeholderLabel.Text = placeholder;
                UpdatePlaceholder();
            }
        }

        private void UpdatePlaceholder()
        {
            if (placeholderLabel == null) return;
            placeholderLabel.Visible = placeholder.Length > 0 && !focused && Inner.TextLength == 0;
        }

        protected override void OnLayout(LayoutEventArgs levent)
        {
            base.OnLayout(levent);
            if (placeholderLabel != null && Inner != null)
            {
                placeholderLabel.SetBounds(Inner.Left, Inner.Top, Math.Max(1, Inner.Width), Math.Max(1, Inner.Height));
            }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Color bg = focused ? Theme.Mix(Theme.Surface2, Theme.Accent, 0.05f) : Theme.Surface2;
            Theme.FillRound(g, new Rectangle(0, 0, Width, Height), Theme.S(6), bg);
            Theme.StrokeRound(g, new Rectangle(0, 0, Width, Height), Theme.S(6), focused ? Theme.Accent : Theme.Border);
        }
    }

    internal class FlatCheck : Control
    {
        private bool checkd;
        private bool hover;

        public event EventHandler CheckedChanged;

        public FlatCheck()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
            Font = Theme.Ui;
            Cursor = Cursors.Hand;
            Height = Theme.S(22);
        }

        public bool Checked
        {
            get { return checkd; }
            set
            {
                if (checkd == value) return;
                checkd = value;
                Invalidate();
                if (CheckedChanged != null) CheckedChanged(this, EventArgs.Empty);
            }
        }

        public override Size GetPreferredSize(Size proposedSize)
        {
            Size sz = TextRenderer.MeasureText(Text, Theme.Ui, new Size(int.MaxValue, int.MaxValue),
                TextFormatFlags.NoPadding | TextFormatFlags.SingleLine);
            return new Size(Theme.S(24) + sz.Width + Theme.S(6), Theme.S(22));
        }

        protected override void OnMouseEnter(EventArgs e)
        {
            base.OnMouseEnter(e);
            hover = true;
            Invalidate();
        }

        protected override void OnMouseLeave(EventArgs e)
        {
            base.OnMouseLeave(e);
            hover = false;
            Invalidate();
        }

        protected override void OnMouseDown(MouseEventArgs e)
        {
            base.OnMouseDown(e);
            Checked = !Checked;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Rectangle box = new Rectangle(0, (Height - Theme.S(15)) / 2, Theme.S(15), Theme.S(15));
            Theme.FillRound(g, box, Theme.S(3), checkd ? Theme.Accent : (hover ? Theme.Surface3 : Theme.Surface2));
            Theme.StrokeRound(g, box, Theme.S(3), checkd ? Theme.Accent : Theme.Border);
            if (checkd)
            {
                using (Pen p = new Pen(Color.FromArgb(10, 18, 32), Theme.Sf(1.8f)))
                {
                    p.StartCap = LineCap.Round;
                    p.EndCap = LineCap.Round;
                    g.DrawLines(p, new Point[]
                    {
                        new Point(box.X + Theme.S(4), box.Y + Theme.S(8)),
                        new Point(box.X + Theme.S(7), box.Y + Theme.S(11)),
                        new Point(box.X + Theme.S(12), box.Y + Theme.S(4))
                    });
                }
            }
            Rectangle tr = new Rectangle(Theme.S(22), 0, Width - Theme.S(22), Height);
            Theme.DrawText(g, Text, Theme.Ui, tr, hover ? Theme.Text : Theme.Muted,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine);
        }
    }

    internal class DarkMenuRenderer : ToolStripProfessionalRenderer
    {
        public DarkMenuRenderer() : base(new DarkColorTable()) { }

        protected override void OnRenderToolStripBackground(ToolStripRenderEventArgs e)
        {
            e.Graphics.Clear(Theme.Surface2);
        }

        protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e)
        {
            using (Pen p = new Pen(Theme.Border))
            {
                Rectangle r = new Rectangle(0, 0, e.ToolStrip.Width - 1, e.ToolStrip.Height - 1);
                e.Graphics.DrawRectangle(p, r);
            }
        }

        protected override void OnRenderMenuItemBackground(ToolStripItemRenderEventArgs e)
        {
            if (!e.Item.Selected || !e.Item.Enabled) return;
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Rectangle r = new Rectangle(Theme.S(3), 1, e.Item.Width - Theme.S(6), e.Item.Height - 2);
            Theme.FillRound(g, r, Theme.S(4), Theme.Surface3);
        }

        protected override void OnRenderItemText(ToolStripItemTextRenderEventArgs e)
        {
            e.TextColor = e.Item.Enabled ? Theme.Text : Theme.Faint;
            base.OnRenderItemText(e);
        }

        protected override void OnRenderSeparator(ToolStripSeparatorRenderEventArgs e)
        {
            int y = e.Item.Height / 2;
            Theme.Line(e.Graphics, Theme.S(8), y, e.Item.Width - Theme.S(8), y, Theme.Border);
        }

        protected override void OnRenderArrow(ToolStripArrowRenderEventArgs e)
        {
            e.ArrowColor = Theme.Muted;
            base.OnRenderArrow(e);
        }

        private sealed class DarkColorTable : ProfessionalColorTable
        {
            public override Color ToolStripDropDownBackground { get { return Theme.Surface2; } }
            public override Color ImageMarginGradientBegin { get { return Theme.Surface2; } }
            public override Color ImageMarginGradientMiddle { get { return Theme.Surface2; } }
            public override Color ImageMarginGradientEnd { get { return Theme.Surface2; } }
            public override Color MenuBorder { get { return Theme.Border; } }
            public override Color MenuItemBorder { get { return Theme.Surface3; } }
            public override Color MenuItemSelected { get { return Theme.Surface3; } }
            public override Color SeparatorDark { get { return Theme.Border; } }
            public override Color SeparatorLight { get { return Theme.Border; } }
            public override Color CheckBackground { get { return Theme.Accent; } }
            public override Color CheckSelectedBackground { get { return Theme.Accent; } }
        }
    }

    internal sealed class DarkMenu : ContextMenuStrip
    {
        public DarkMenu()
        {
            Renderer = new DarkMenuRenderer();
            BackColor = Theme.Surface2;
            ForeColor = Theme.Text;
            Font = Theme.Ui;
            ShowImageMargin = false;
            ShowCheckMargin = false;
            Padding = new Padding(Theme.S(3), Theme.S(5), Theme.S(3), Theme.S(5));
            DropShadowEnabled = true;
        }

        public ToolStripMenuItem AddItem(string text, EventHandler onClick)
        {
            ToolStripMenuItem it = new ToolStripMenuItem(text);
            it.ForeColor = Theme.Text;
            it.Padding = new Padding(Theme.S(6), Theme.S(2), Theme.S(10), Theme.S(2));
            if (onClick != null) it.Click += onClick;
            Items.Add(it);
            return it;
        }

        public ToolStripMenuItem AddItem(string text, bool isChecked, EventHandler onClick)
        {
            ToolStripMenuItem it = AddItem((isChecked ? "\u2713  " : "    ") + text, onClick);
            it.Tag = isChecked;
            return it;
        }

        public void AddSeparator()
        {
            ToolStripSeparator sp = new ToolStripSeparator();
            sp.Paint += delegate(object s, PaintEventArgs e)
            {
                Theme.Line(e.Graphics, 0, e.ClipRectangle.Height / 2, sp.Width, e.ClipRectangle.Height / 2, Theme.Border);
            };
            Items.Add(sp);
        }
    }

    internal class CardPanel : Panel
    {
        public CardPanel()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
            BackColor = Theme.Bg;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Rectangle r = new Rectangle(0, 0, Width, Height);
            Theme.FillRound(g, r, Theme.S(14), Theme.Surface);
            Theme.StrokeRound(g, r, Theme.S(14), Theme.Border);
        }
    }

    internal class LogoBox : Control
    {
        private static Bitmap logo;

        public LogoBox()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
        }

        private static Bitmap Logo()
        {
            if (logo != null) return logo;
            try
            {
                IntPtr[] icons = new IntPtr[1];
                uint[] ids = new uint[1];
                uint n = Native.PrivateExtractIcons(Application.ExecutablePath, 0, 256, 256, icons, ids, 1, 0);
                if (n > 0 && icons[0] != IntPtr.Zero)
                {
                    using (Icon ic = Icon.FromHandle(icons[0]))
                    using (Bitmap b = ic.ToBitmap())
                    {
                        logo = new Bitmap(b);
                    }
                    Native.DestroyIcon(icons[0]);
                }
            }
            catch { }
            if (logo == null) logo = new Bitmap(1, 1);
            return logo;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Bitmap img = Logo();
            Rectangle r = new Rectangle(0, 0, Width - 1, Height - 1);
            using (GraphicsPath path = Theme.Round(r, Theme.S(8)))
            {
                Region old = g.Clip;
                g.SetClip(path);
                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                g.DrawImage(img, r);
                g.Clip = old;
            }
            Theme.StrokeRound(g, r, Theme.S(8), Theme.BorderSoft);
        }
    }

    internal static class Native
    {
        [System.Runtime.InteropServices.DllImport("user32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
        private static extern IntPtr SendMessage(IntPtr hWnd, int msg, IntPtr wParam, string lParam);

        [System.Runtime.InteropServices.DllImport("user32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
        public static extern uint PrivateExtractIcons(string file, int index, int cx, int cy,
            IntPtr[] icons, uint[] ids, uint count, uint flags);

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        public static extern bool DestroyIcon(IntPtr handle);

        public const int EM_SETCUEBANNER = 0x1501;

        public static void CueBanner(IntPtr handle, string text)
        {
            if (handle == IntPtr.Zero) return;
            SendMessage(handle, EM_SETCUEBANNER, (IntPtr)1, text);
        }
    }
}
