using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace EchoGit2
{
    internal static class Theme
    {
        public static readonly Color Bg = Color.FromArgb(22, 24, 28);
        public static readonly Color Surface = Color.FromArgb(28, 31, 36);
        public static readonly Color Surface2 = Color.FromArgb(34, 38, 45);
        public static readonly Color Surface3 = Color.FromArgb(43, 48, 56);
        public static readonly Color Border = Color.FromArgb(51, 57, 66);
        public static readonly Color BorderSoft = Color.FromArgb(41, 46, 54);
        public static readonly Color Text = Color.FromArgb(230, 233, 238);
        public static readonly Color Muted = Color.FromArgb(152, 160, 172);
        public static readonly Color Faint = Color.FromArgb(108, 116, 128);
        public static readonly Color Accent = Color.FromArgb(91, 157, 255);
        public static readonly Color AccentDeep = Color.FromArgb(47, 104, 191);
        public static readonly Color Green = Color.FromArgb(112, 202, 132);
        public static readonly Color Red = Color.FromArgb(240, 110, 110);
        public static readonly Color Yellow = Color.FromArgb(226, 184, 92);
        public static readonly Color Purple = Color.FromArgb(190, 145, 245);
        public static readonly Color ConsoleBg = Color.FromArgb(16, 18, 21);

        public static float Scale = 1f;
        public static int S(int v) { return (int)Math.Round(v * Scale); }
        public static float Sf(float v) { return v * Scale; }

        public static readonly Font Ui = new Font("Segoe UI", 9.5f);
        public static readonly Font UiSmall = new Font("Segoe UI", 8.25f);
        public static readonly Font UiSemi = new Font("Segoe UI Semibold", 9f);
        public static readonly Font UiSemiSmall = new Font("Segoe UI Semibold", 8.25f);
        public static readonly Font UiTitle = new Font("Segoe UI Semibold", 12f);
        public static readonly Font Mono = new Font("Consolas", 9.75f);
        public static readonly Font MonoSmall = new Font("Consolas", 9f);

        public static void Init()
        {
            using (Graphics g = Graphics.FromHwnd(IntPtr.Zero))
            {
                Scale = g.DpiX / 96f;
            }
        }

        public static Color Mix(Color a, Color b, float t)
        {
            if (t < 0f) t = 0f;
            if (t > 1f) t = 1f;
            return Color.FromArgb(
                (int)Math.Round(a.R + (b.R - a.R) * t),
                (int)Math.Round(a.G + (b.G - a.G) * t),
                (int)Math.Round(a.B + (b.B - a.B) * t));
        }

        public static GraphicsPath Round(Rectangle r, int radius)
        {
            GraphicsPath p = new GraphicsPath();
            if (radius <= 0 || r.Width <= 0 || r.Height <= 0)
            {
                p.AddRectangle(r);
                return p;
            }
            int d = radius * 2;
            if (d > r.Width) d = r.Width;
            if (d > r.Height) d = r.Height;
            p.AddArc(r.X, r.Y, d, d, 180, 90);
            p.AddArc(r.Right - d, r.Y, d, d, 270, 90);
            p.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
            p.AddArc(r.X, r.Bottom - d, d, d, 90, 90);
            p.CloseFigure();
            return p;
        }

        public static void FillRound(Graphics g, Rectangle r, int radius, Color c)
        {
            if (c.A == 0) return;
            using (GraphicsPath p = Round(r, radius))
            using (SolidBrush b = new SolidBrush(c))
            {
                g.FillPath(b, p);
            }
        }

        public static void StrokeRound(Graphics g, Rectangle r, int radius, Color c)
        {
            if (c.A == 0) return;
            Rectangle rr = new Rectangle(r.X, r.Y, Math.Max(1, r.Width - 1), Math.Max(1, r.Height - 1));
            using (GraphicsPath p = Round(rr, radius))
            using (Pen pen = new Pen(c))
            {
                g.DrawPath(pen, p);
            }
        }

        public static void DrawText(Graphics g, string s, Font f, Rectangle r, Color c, TextFormatFlags flags)
        {
            TextRenderer.DrawText(g, s, f, r, c, TextFormatFlags.NoPadding | flags);
        }

        public static void DrawText(Graphics g, string s, Font f, Point p, Color c)
        {
            TextRenderer.DrawText(g, s, f, p, c, TextFormatFlags.NoPadding | TextFormatFlags.SingleLine);
        }

        public static void Line(Graphics g, int x1, int y1, int x2, int y2, Color c)
        {
            using (Pen p = new Pen(c))
            {
                g.DrawLine(p, x1, y1, x2, y2);
            }
        }

        [DllImport("dwmapi.dll", PreserveSig = true)]
        private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

        public static void DarkTitleBar(Form f)
        {
            try
            {
                int on = 1;
                DwmSetWindowAttribute(f.Handle, 20, ref on, sizeof(int));
                DwmSetWindowAttribute(f.Handle, 19, ref on, sizeof(int));
            }
            catch
            {
            }
        }
    }
}
