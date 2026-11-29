using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace EchoGit2
{
    /// <summary>
    /// A thin, dark scrollbar drawn in the same style as DarkList.
    /// </summary>
    internal sealed class ScrollBarEx : Control
    {
        private readonly bool horizontal;
        private int maxPos;
        private int pageSize;
        private int pos;
        private bool dragging;
        private bool hot;
        private int dragOffset;

        public int WheelStep = 48;
        public event EventHandler Scrolled;

        public ScrollBarEx(bool horizontal)
        {
            this.horizontal = horizontal;
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
            Visible = false;
            TabStop = false;
            Cursor = Cursors.Default;
        }

        public int MaxPosition { get { return maxPos; } }
        public int PageSize { get { return pageSize; } }
        public int Value { get { return pos; } }

        public bool Update(int max, int page, int value)
        {
            if (max < 0) max = 0;
            if (page < 0) page = 0;
            if (value < 0) value = 0;
            if (value > max) value = max;
            if (max == maxPos && page == pageSize && value == pos) return false;
            maxPos = max;
            pageSize = page;
            pos = value;
            Invalidate();
            return true;
        }

        private int TrackLength
        {
            get { return Math.Max(0, (horizontal ? Width : Height) - Theme.S(8)); }
        }

        private int ThumbLength
        {
            get
            {
                int track = TrackLength;
                if (track <= 0) return 0;
                long total = (long)pageSize + maxPos;
                if (total <= 0) return track;
                long t = (long)track * pageSize / total;
                if (t < Theme.S(30)) t = Theme.S(30);
                if (t > track) t = track;
                return (int)t;
            }
        }

        private int ThumbStart
        {
            get
            {
                int track = TrackLength;
                int thumb = ThumbLength;
                int span = track - thumb;
                if (span <= 0 || maxPos <= 0) return Theme.S(4);
                return Theme.S(4) + (int)((long)span * pos / maxPos);
            }
        }

        private Rectangle ThumbRect
        {
            get
            {
                if (horizontal)
                    return new Rectangle(ThumbStart, Height - Theme.S(8), ThumbLength, Theme.S(4));
                return new Rectangle(Width - Theme.S(8), ThumbStart, Theme.S(4), ThumbLength);
            }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.Clear(BackColor);
            g.SmoothingMode = SmoothingMode.AntiAlias;
            Rectangle r = ThumbRect;
            if (r.Width <= 0 || r.Height <= 0) return;
            Color c = (dragging || hot) ? Theme.Mix(Theme.Border, Theme.Text, 0.35f) : Theme.Border;
            Theme.FillRound(g, r, Theme.S(2), c);
        }

        private void ScrollTo(int value)
        {
            if (value < 0) value = 0;
            if (value > maxPos) value = maxPos;
            if (value == pos) return;
            pos = value;
            Invalidate();
            if (Scrolled != null) Scrolled(this, EventArgs.Empty);
        }

        protected override void OnMouseDown(MouseEventArgs e)
        {
            base.OnMouseDown(e);
            if (e.Button != MouseButtons.Left) return;
            int p = horizontal ? e.X : e.Y;
            int start = ThumbStart;
            int len = ThumbLength;
            if (p >= start && p < start + len)
            {
                dragging = true;
                dragOffset = p - start;
                Invalidate();
                return;
            }
            if (p < start) ScrollTo(pos - pageSize);
            else ScrollTo(pos + pageSize);
        }

        protected override void OnMouseMove(MouseEventArgs e)
        {
            base.OnMouseMove(e);
            if (dragging)
            {
                int track = TrackLength;
                int thumb = ThumbLength;
                int span = track - thumb;
                if (span <= 0) return;
                int p = (horizontal ? e.X : e.Y) - dragOffset - Theme.S(4);
                if (p < 0) p = 0;
                if (p > span) p = span;
                int value = (int)((long)maxPos * p / span);
                ScrollTo(value);
                return;
            }
            if (!hot)
            {
                hot = true;
                Invalidate();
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

        protected override void OnMouseEnter(EventArgs e)
        {
            base.OnMouseEnter(e);
            if (!hot)
            {
                hot = true;
                Invalidate();
            }
        }

        protected override void OnMouseLeave(EventArgs e)
        {
            base.OnMouseLeave(e);
            if (hot)
            {
                hot = false;
                Invalidate();
            }
        }

        protected override void OnMouseWheel(MouseEventArgs e)
        {
            base.OnMouseWheel(e);
            int steps = e.Delta / 120;
            if (steps == 0) steps = e.Delta > 0 ? 1 : -1;
            ScrollTo(pos - steps * WheelStep);
        }
    }

    /// <summary>
    /// A RichTextBox whose native scrollbars are pushed outside the visible panel area,
    /// with custom dark scrollbars drawn in their place.
    /// </summary>
    internal class RichScroll : Panel
    {
        [StructLayout(LayoutKind.Sequential)]
        private struct POINT
        {
            public int X;
            public int Y;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct SCROLLINFO
        {
            public int cbSize;
            public int fMask;
            public int nMin;
            public int nMax;
            public int nPage;
            public int nPos;
            public int nTrackPos;
        }

        private const int SB_HORZ = 0;
        private const int SB_VERT = 1;
        private const int SIF_ALL = 0x17;
        private const int EM_GETSCROLLPOS = 0x04DD;
        private const int EM_SETSCROLLPOS = 0x04DE;
        private const int EM_SETMARGINS = 0x00D3;
        private const int EC_LEFTMARGIN = 0x0001;
        private const int EC_RIGHTMARGIN = 0x0002;

        [DllImport("user32.dll")]
        private static extern bool GetScrollInfo(IntPtr hWnd, int bar, ref SCROLLINFO info);

        [DllImport("user32.dll")]
        private static extern IntPtr SendMessage(IntPtr hWnd, int msg, IntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern IntPtr SendMessage(IntPtr hWnd, int msg, IntPtr wParam, ref POINT lParam);

        public readonly RichTextBox Box;

        private readonly ScrollBarEx vbar;
        private readonly ScrollBarEx hbar;
        private readonly Timer poll;
        private readonly bool bothAxes;
        private bool sizing;

        public RichScroll(bool bothAxes, bool wordWrap)
        {
            this.bothAxes = bothAxes;
            BackColor = Theme.Surface;
            SetStyle(ControlStyles.OptimizedDoubleBuffer | ControlStyles.AllPaintingInWmPaint, true);

            Box = new RichTextBox();
            Box.BorderStyle = BorderStyle.None;
            Box.WordWrap = wordWrap;
            // The native bars stay enabled (RichEdit only reports a usable scroll range
            // when they are) but are sized out of the panel, see SizeBox.
            Box.ScrollBars = bothAxes ? RichTextBoxScrollBars.Both : RichTextBoxScrollBars.Vertical;
            Box.DetectUrls = false;
            Box.HideSelection = false;
            Box.ShortcutsEnabled = true;
            Box.AcceptsTab = true;
            Box.ZoomFactor = 1f;
            Box.BackColor = Theme.Surface;
            Box.ForeColor = Theme.Text;
            Box.Font = Theme.Mono;
            Box.HandleCreated += delegate { EnsureMargins(); };
            Controls.Add(Box);

            vbar = new ScrollBarEx(false);
            vbar.BackColor = Theme.Surface;
            vbar.Scrolled += delegate { Apply(); };
            vbar.WheelStep = Theme.S(48);
            hbar = new ScrollBarEx(true);
            hbar.BackColor = Theme.Surface;
            hbar.Scrolled += delegate { Apply(); };
            hbar.WheelStep = Theme.S(48);
            Controls.Add(vbar);
            Controls.Add(hbar);

            // The bars must sit above the oversized text surface, which is pushed
            // to the back so its own native bars fall outside the clipped panel.
            Box.SendToBack();
            hbar.BringToFront();
            vbar.BringToFront();

            poll = new Timer();
            poll.Interval = 40;
            poll.Tick += delegate { Sync(); };
            poll.Start();
        }

        public override Color BackColor
        {
            get { return base.BackColor; }
            set
            {
                base.BackColor = value;
                if (Box != null) Box.BackColor = value;
                if (vbar != null) vbar.BackColor = value;
                if (hbar != null) hbar.BackColor = value;
            }
        }

        private POINT Pos()
        {
            POINT p = new POINT();
            SendMessage(Box.Handle, EM_GETSCROLLPOS, IntPtr.Zero, ref p);
            return p;
        }

        private SCROLLINFO Range(int bar)
        {
            SCROLLINFO si = new SCROLLINFO();
            si.cbSize = Marshal.SizeOf(typeof(SCROLLINFO));
            si.fMask = SIF_ALL;
            GetScrollInfo(Box.Handle, bar, ref si);
            // RichEdit keeps reporting the previous range when the text becomes empty,
            // which would leave a scrollbar on an empty view.
            if (Box.TextLength == 0)
            {
                si.nMin = 0;
                si.nMax = 0;
                si.nPage = 0;
                si.nPos = 0;
            }
            return si;
        }

        private static int UsableMax(SCROLLINFO si)
        {
            if (si.nPage <= 0) return 0;
            int m = si.nMax + 1 - si.nPage;
            return m > 0 ? m : 0;
        }

        public bool AtBottom
        {
            get
            {
                if (!Box.IsHandleCreated) return true;
                int max = UsableMax(Range(SB_VERT));
                if (max <= 0) return true;
                return Pos().Y >= max - 2;
            }
        }

        public int ScrollY
        {
            get
            {
                if (!Box.IsHandleCreated) return 0;
                return Pos().Y;
            }
            set
            {
                if (!Box.IsHandleCreated) return;
                POINT p = Pos();
                p.Y = value;
                SendMessage(Box.Handle, EM_SETSCROLLPOS, IntPtr.Zero, ref p);
                Sync();
            }
        }

        public void ScrollToBottom()
        {
            if (!Box.IsHandleCreated) return;
            ScrollY = UsableMax(Range(SB_VERT));
        }

        /// <summary>
        /// Clears the text and leaves the scroll range consistent, so the bars disappear
        /// with it. RichEdit reports a stale range after the text becomes empty.
        /// </summary>
        public void ClearText()
        {
            RichTextBoxScrollBars bars = Box.ScrollBars;
            Box.Clear();
            Box.ScrollBars = RichTextBoxScrollBars.None;
            Box.ScrollBars = bars;
            Sync();
        }

        /// <summary>
        /// Parks the caret on the first visible line. RichEdit scrolls to the caret
        /// whenever the text changes, so when a command streams into a view the user
        /// has scrolled up, the caret has to sit inside the viewport or the view gets
        /// dragged back to the end of the output.
        /// </summary>
        public void AnchorCaretInView()
        {
            if (!Box.IsHandleCreated || Box.Focused) return;
            int idx = Box.GetCharIndexFromPosition(new Point(Theme.S(8), Theme.S(4)));
            if (idx < 0 || idx > Box.TextLength) return;
            Box.SelectionStart = idx;
            Box.SelectionLength = 0;
        }

        public void RefreshBars()
        {
            Sync();
        }

        private void Apply()
        {
            if (!Box.IsHandleCreated) return;
            POINT p = Pos();
            p.X = hbar.Value;
            p.Y = vbar.Value;
            SendMessage(Box.Handle, EM_SETSCROLLPOS, IntPtr.Zero, ref p);
            Sync();
        }

        private void Sync()
        {
            if (Box == null || !Box.IsHandleCreated || IsDisposed) return;
            if (!Visible) return;
            EnsureMargins();

            SCROLLINFO v = Range(SB_VERT);
            int maxV = UsableMax(v);
            POINT cur = Pos();

            int maxH = 0;
            int pageH = 0;
            bool needH = false;
            if (bothAxes)
            {
                SCROLLINFO h = Range(SB_HORZ);
                maxH = UsableMax(h);
                pageH = h.nPage;
                needH = maxH > 0;
            }

            bool needV = maxV > 0;
            bool relayout = false;
            if (vbar.Visible != needV)
            {
                vbar.Visible = needV;
                relayout = true;
            }
            if (hbar.Visible != needH)
            {
                hbar.Visible = needH;
                relayout = true;
            }
            if (relayout) LayoutBars();

            vbar.Update(maxV, v.nPage, Math.Min(cur.Y, maxV));
            hbar.Update(maxH, pageH, Math.Min(cur.X, maxH));
        }

        private void LayoutBars()
        {
            // The vertical bar runs the full height so it also covers the bottom-right
            // corner where the horizontal bar stops short; the horizontal bar stops
            // where the vertical one begins. The vertical bar is on top in z-order.
            int bar = Theme.S(10);
            int vbarW = vbar.Visible ? bar : 0;
            vbar.SetBounds(Width - bar, 0, bar, Height);
            hbar.SetBounds(0, Height - bar, Math.Max(0, Width - vbarW), bar);
            SizeBox();
        }

        private void SizeBox()
        {
            if (sizing) return;
            sizing = true;
            try
            {
                // The text surface keeps its native scrollbars, but they are parked just
                // past the panel's right and bottom edges where the panel clips them away.
                // Reserving the whole bar width/height (instead of trimming the panel)
                // is what keeps the native horizontal bar from being drawn across the
                // strip where the custom bar lives.
                int sbW = SystemInformation.VerticalScrollBarWidth;
                int sbH = bothAxes ? SystemInformation.HorizontalScrollBarHeight : 0;
                Box.SetBounds(0, 0, Width + sbW, Height + sbH);
            }
            finally
            {
                sizing = false;
            }
        }

        private IntPtr marginsAppliedTo = IntPtr.Zero;

        /// <summary>
        /// Keeps a strip of empty space on the right so text never sits under the
        /// custom scrollbar, and re-applies the inset if the text surface is recreated.
        /// </summary>
        private void EnsureMargins()
        {
            if (!Box.IsHandleCreated) return;
            if (marginsAppliedTo == Box.Handle) return;
            marginsAppliedTo = Box.Handle;
            int left = Theme.S(4);
            int right = Theme.S(14);
            int packed = (right << 16) | left;
            SendMessage(Box.Handle, EM_SETMARGINS,
                (IntPtr)(EC_LEFTMARGIN | EC_RIGHTMARGIN), (IntPtr)packed);
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            EnsureMargins();
            LayoutBars();
            Sync();
        }

        protected override void OnResize(EventArgs e)
        {
            base.OnResize(e);
            LayoutBars();
            Sync();
        }

        protected override void OnVisibleChanged(EventArgs e)
        {
            base.OnVisibleChanged(e);
            if (Visible)
            {
                LayoutBars();
                Sync();
            }
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing && poll != null) poll.Dispose();
            base.Dispose(disposing);
        }
    }
}
