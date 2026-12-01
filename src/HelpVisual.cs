using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

namespace EchoGit2
{
    internal enum HelpVisualKind
    {
        SaveGame, FourPlaces, Loop, Badges, Staging, Timeline,
        Branches, Conflict, Remote, Rewind, Console, Keys, Question, Shield,
        Command, CommandIndex
    }

    /// <summary>
    /// Small, scalable pictures for the guide. They are drawn with GDI+ instead of
    /// being bitmaps so every label stays sharp and can switch language.
    /// </summary>
    internal sealed class HelpVisual : Control
    {
        public HelpVisualKind Kind;
        public bool Russian;

        private Graphics g;

        public HelpVisual()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Theme.Bg;
        }

        private string L(string en, string ru)
        {
            return Russian ? ru : en;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = System.Drawing.Text.TextRenderingHint.ClearTypeGridFit;
            g.Clear(BackColor);

            float sc = Math.Min((Width - 8f) / 320f, (Height - 8f) / 400f);
            if (sc <= 0.01f) return;
            g.TranslateTransform((Width - 320f * sc) / 2f, (Height - 400f * sc) / 2f);
            g.ScaleTransform(sc, sc);

            switch (Kind)
            {
                case HelpVisualKind.SaveGame: DrawSaveGame(); break;
                case HelpVisualKind.FourPlaces: DrawFourPlaces(); break;
                case HelpVisualKind.Loop: DrawLoop(); break;
                case HelpVisualKind.Badges: DrawBadges(); break;
                case HelpVisualKind.Staging: DrawStaging(); break;
                case HelpVisualKind.Timeline: DrawTimeline(); break;
                case HelpVisualKind.Branches: DrawBranches(); break;
                case HelpVisualKind.Conflict: DrawConflict(); break;
                case HelpVisualKind.Remote: DrawRemote(); break;
                case HelpVisualKind.Rewind: DrawRewind(); break;
                case HelpVisualKind.Console: DrawConsole(); break;
                case HelpVisualKind.Keys: DrawKeys(); break;
                case HelpVisualKind.Question: DrawQuestion(); break;
                case HelpVisualKind.Shield: DrawShield(); break;
                case HelpVisualKind.Command: DrawCommand(); break;
                case HelpVisualKind.CommandIndex: DrawCommandIndex(); break;
            }
        }

        private Rectangle R(float x, float y, float w, float h)
        {
            return new Rectangle((int)x, (int)y, (int)w, (int)h);
        }

        private void Txt(string text, Font font, float x, float y, float w, float h, Color color, StringAlignment align)
        {
            if (string.IsNullOrEmpty(text)) return;
            using (StringFormat sf = new StringFormat())
            {
                sf.Alignment = align;
                sf.LineAlignment = StringAlignment.Center;
                sf.Trimming = StringTrimming.EllipsisWord;
                using (SolidBrush brush = new SolidBrush(color))
                    g.DrawString(text, font, brush, new RectangleF(x, y, w, h), sf);
            }
        }

        private void Box(float x, float y, float w, float h, string title, string sub, Color accent)
        {
            Theme.FillRound(g, R(x, y, w, h), 10, Theme.Surface2);
            Theme.StrokeRound(g, R(x, y, w, h), 10, accent);
            if (string.IsNullOrEmpty(sub))
            {
                Txt(title, Theme.UiSemi, x + 5, y + 4, w - 10, h - 8, Theme.Text, StringAlignment.Center);
            }
            else
            {
                Txt(title, Theme.UiSemi, x + 5, y + 7, w - 10, 22, Theme.Text, StringAlignment.Center);
                Txt(sub, Theme.UiSmall, x + 6, y + 29, w - 12, h - 34, Theme.Muted, StringAlignment.Center);
            }
        }

        private void Dot(float x, float y, Color c)
        {
            using (SolidBrush b = new SolidBrush(c))
                g.FillEllipse(b, x - 6, y - 6, 12, 12);
        }

        private void Arrow(float x1, float y1, float x2, float y2, Color c)
        {
            using (Pen p = new Pen(c, 2f))
                g.DrawLine(p, x1, y1, x2, y2);
            float a = (float)Math.Atan2(y2 - y1, x2 - x1);
            float size = 8f;
            PointF p1 = new PointF(x2 - size * (float)Math.Cos(a - 0.55), y2 - size * (float)Math.Sin(a - 0.55));
            PointF p2 = new PointF(x2 - size * (float)Math.Cos(a + 0.55), y2 - size * (float)Math.Sin(a + 0.55));
            using (SolidBrush b = new SolidBrush(c))
                g.FillPolygon(b, new PointF[] { new PointF(x2, y2), p1, p2 });
        }

        private void DrawSaveGame()
        {
            Txt(L("Git is a save button", "Git — это кнопка сохранения"),
                Theme.UiSemi, 10, 4, 300, 28, Theme.Text, StringAlignment.Center);

            Rectangle folder = R(10, 150, 108, 86);
            Theme.FillRound(g, folder, 8, Theme.Surface2);
            Theme.StrokeRound(g, folder, 8, Theme.Yellow);
            Theme.FillRound(g, R(10, 134, 54, 22), 5, Theme.Surface2);
            Theme.StrokeRound(g, R(10, 134, 54, 22), 5, Theme.Yellow);
            Txt(L("FILES", "ФАЙЛЫ"), Theme.UiSemi, 10, 158, 108, 30, Theme.Yellow, StringAlignment.Center);
            Txt(L("your folder", "ваша папка"), Theme.UiSmall, 10, 190, 108, 22, Theme.Muted, StringAlignment.Center);

            Arrow(120, 186, 172, 186, Theme.Accent);
            Txt(L("commit", "коммит"), Theme.UiSmall, 112, 152, 68, 22, Theme.Accent, StringAlignment.Center);

            for (int i = 0; i < 3; i++)
            {
                float y = 58 + i * 78;
                Box(180, y, 128, 64, L("SAVE " + (i + 1), "СОХР. " + (i + 1)), null, Theme.Green);
            }
            Txt(L("history", "история"), Theme.UiSmall, 180, 298, 128, 22, Theme.Muted, StringAlignment.Center);

            Txt(L("A commit is a photo of the folder.",
                  "Коммит — это фотография папки."),
                Theme.Ui, 14, 330, 292, 46, Theme.Text, StringAlignment.Center);
        }

        private void DrawFourPlaces()
        {
            string[] titles = new string[]
            {
                L("Working folder", "Рабочая папка"),
                L("Staging", "Индекс"),
                L("Local history", "Локальная история"),
                L("Remote (GitHub)", "Удалённый (GitHub)")
            };
            string[] subs = new string[]
            {
                L("files you edit", "файлы, которые вы правите"),
                L("waiting room", "комната ожидания"),
                L("photo album on your PC", "фотоальбом на вашем ПК"),
                L("copy in the cloud", "копия в облаке")
            };
            Color[] colors = new Color[] { Theme.Accent, Theme.Yellow, Theme.Green, Theme.Purple };
            for (int i = 0; i < 4; i++)
            {
                float y = 8 + i * 94;
                Box(32, y, 256, 66, titles[i], subs[i], colors[i]);
                if (i < 3) Arrow(160, y + 66, 160, y + 94, Theme.Border);
            }
        }

        private void DrawLoop()
        {
            string[] steps = new string[]
            {
                L("Pull", "Pull"),
                L("Change files", "Изменить файлы"),
                L("Look at the diff", "Посмотреть diff"),
                L("Stage all", "Stage all"),
                L("Commit, then Push", "Commit, затем Push")
            };
            for (int i = 0; i < steps.Length; i++)
            {
                float y = 8 + i * 76;
                Theme.FillRound(g, R(22, y + 10, 30, 30), 15, Theme.AccentDeep);
                Txt((i + 1).ToString(), Theme.UiSemi, 22, y + 10, 30, 30, Theme.Text, StringAlignment.Center);
                Box(62, y, 204, 50, steps[i], null, i == 4 ? Theme.Accent : Theme.Border);
                if (i < steps.Length - 1) Arrow(164, y + 50, 164, y + 76, Theme.Border);
            }
            float last = 8 + 4 * 76 + 25;
            using (Pen p = new Pen(Theme.Border, 2f))
            {
                g.DrawLine(p, 268, last, 298, last);
                g.DrawLine(p, 298, last, 298, 33);
            }
            Arrow(298, 33, 268, 33, Theme.Border);
            Txt(L("repeat", "повтор"), Theme.UiSmall, 240, 40, 54, 20, Theme.Faint, StringAlignment.Near);
        }

        private void DrawBadges()
        {
            string[] letters = new string[] { "M", "A", "D", "R", "U", "?" };
            string[] labels = new string[]
            {
                L("modified", "изменён"),
                L("added", "добавлен"),
                L("deleted", "удалён"),
                L("renamed", "переименован"),
                L("conflict", "конфликт"),
                L("new / untracked", "новый / не отслеживается")
            };
            Color[] colors = new Color[]
            {
                Theme.Yellow, Theme.Green, Theme.Red, Theme.Purple, Theme.Red, Theme.Accent
            };
            for (int i = 0; i < 6; i++)
            {
                float y = 8 + i * 62;
                Color c = colors[i];
                Theme.FillRound(g, R(18, y, 46, 40), 8, Color.FromArgb(38, c));
                Theme.StrokeRound(g, R(18, y, 46, 40), 8, c);
                Txt(letters[i], Theme.UiSemi, 18, y, 46, 40, c, StringAlignment.Center);
                Txt(labels[i], Theme.Ui, 78, y, 224, 40, Theme.Text, StringAlignment.Near);
            }
        }

        private void DrawStaging()
        {
            Box(42, 8, 236, 76, L("Working folder", "Рабочая папка"), L("your files", "ваши файлы"), Theme.Accent);
            Arrow(160, 84, 160, 122, Theme.Yellow);
            Txt(L("Stage", "Stage"), Theme.UiSmall, 170, 90, 80, 22, Theme.Yellow, StringAlignment.Near);

            Box(42, 126, 236, 84, L("Staging: waiting room", "Индекс: комната ожидания"),
                L("what the next commit will contain", "то, что попадёт в следующий коммит"), Theme.Yellow);
            Arrow(160, 210, 160, 252, Theme.Green);
            Txt(L("Commit", "Commit"), Theme.UiSmall, 170, 218, 80, 22, Theme.Green, StringAlignment.Near);

            Box(42, 256, 236, 76, L("History", "История"), L("saved photos", "сохранённые фотографии"), Theme.Green);
            Arrow(120, 250, 120, 218, Theme.Faint);
            Txt(L("Unstage", "Unstage"), Theme.UiSmall, 18, 224, 90, 22, Theme.Faint, StringAlignment.Near);
        }

        private void DrawTimeline()
        {
            Txt(L("save points", "точки сохранения"), Theme.UiSemi, 10, 4, 300, 24, Theme.Text, StringAlignment.Center);
            using (Pen p = new Pen(Theme.Border, 2f))
                g.DrawLine(p, 24, 200, 296, 200);
            string[] marks = new string[] { "1", "2", "3", "4" };
            string[] msgs = new string[]
            {
                L("Start", "Начало"),
                L("Fix bug", "Исправить"),
                L("Add page", "Добавить"),
                L("Now", "Сейчас")
            };
            for (int i = 0; i < 4; i++)
            {
                float x = 46 + i * 78;
                Dot(x, 200, i == 3 ? Theme.Green : Theme.Accent);
                Txt(L("Save ", "Сохр. ") + marks[i], Theme.UiSmall, x - 34, 160, 68, 24, Theme.Muted, StringAlignment.Center);
                Txt(msgs[i], Theme.Ui, x - 40, 214, 80, 40, Theme.Text, StringAlignment.Center);
            }
            Txt(L("HEAD", "HEAD"), Theme.UiSmall, 262, 22, 54, 22, Theme.Green, StringAlignment.Center);
            using (Pen headPen = new Pen(Theme.Green, 2f))
                g.DrawLine(headPen, 308, 46, 308, 184);
            Arrow(308, 184, 292, 196, Theme.Green);
            Txt(L("Older saves are always kept.", "Старые сохранения всегда остаются."),
                Theme.UiSmall, 20, 290, 280, 30, Theme.Faint, StringAlignment.Center);
        }

        private void DrawBranches()
        {
            using (Pen mainPen = new Pen(Theme.Accent, 2.5f))
                g.DrawLine(mainPen, 24, 300, 296, 300);
            using (Pen branchPen = new Pen(Theme.Purple, 2.5f))
                g.DrawBezier(branchPen, 100, 300, 128, 180, 190, 180, 226, 300);

            Dot(46, 300, Theme.Accent);
            Dot(100, 300, Theme.Accent);
            Dot(166, 300, Theme.Accent);
            Dot(226, 300, Theme.Accent);
            Dot(292, 300, Theme.Green);
            Dot(150, 223, Theme.Purple);
            Dot(190, 190, Theme.Purple);
            Dot(206, 240, Theme.Purple);

            Txt("main", Theme.UiSemi, 24, 314, 100, 24, Theme.Accent, StringAlignment.Near);
            Txt(L("feature", "ветка"), Theme.UiSemi, 150, 120, 100, 24, Theme.Purple, StringAlignment.Near);
            Txt(L("try something", "попробовать"), Theme.UiSmall, 120, 145, 130, 22, Theme.Muted, StringAlignment.Near);
            Txt(L("merge", "слияние"), Theme.UiSmall, 232, 275, 70, 22, Theme.Green, StringAlignment.Near);
        }

        private void DrawConflict()
        {
            Box(14, 18, 136, 82, L("Your line", "Ваша строка"), L("current", "текущая"), Theme.Accent);
            Box(170, 18, 136, 82, L("Their line", "Их строка"), L("incoming", "входящая"), Theme.Red);
            Arrow(82, 100, 118, 150, Theme.Accent);
            Arrow(238, 100, 202, 150, Theme.Red);
            Box(66, 154, 188, 92, L("CONFLICT", "КОНФЛИКТ"),
                L("Git stops and asks you", "Git останавливается и спрашивает"), Theme.Red);
            Txt("<<<<<<<   =======   >>>>>>>", Theme.MonoSmall, 12, 268, 296, 26, Theme.Yellow, StringAlignment.Center);
            Txt(L("Nobody is in trouble. Choose a side.", "Никто не провинился. Просто выберите сторону."),
                Theme.UiSmall, 12, 308, 296, 46, Theme.Muted, StringAlignment.Center);
        }

        private void DrawRemote()
        {
            Box(14, 116, 108, 104, L("This PC", "Этот ПК"), L("your repo", "ваш репозиторий"), Theme.Accent);
            Cloud(190, 92, 116, 70, Theme.Accent);
            Txt("GitHub", Theme.UiSemi, 190, 62, 116, 24, Theme.Text, StringAlignment.Center);

            Arrow(128, 158, 184, 158, Theme.Green);
            Txt(L("push", "push"), Theme.UiSmall, 130, 128, 56, 22, Theme.Green, StringAlignment.Center);
            Arrow(184, 186, 128, 186, Theme.Yellow);
            Txt(L("pull", "pull"), Theme.UiSmall, 130, 190, 56, 22, Theme.Yellow, StringAlignment.Center);

            Txt(L("Fetch checks. Pull takes. Push sends.", "Fetch проверяет. Pull забирает. Push отправляет."),
                Theme.UiSmall, 12, 268, 296, 46, Theme.Muted, StringAlignment.Center);
        }

        private void Cloud(float x, float y, float w, float h, Color c)
        {
            using (SolidBrush b = new SolidBrush(Theme.Surface2))
            using (Pen p = new Pen(c, 2f))
            {
                g.FillEllipse(b, x + 2, y + 18, w * 0.48f, h * 0.58f);
                g.FillEllipse(b, x + w * 0.24f, y + 2, w * 0.5f, h * 0.76f);
                g.FillEllipse(b, x + w * 0.5f, y + 20, w * 0.48f, h * 0.56f);
                g.FillRectangle(b, x + w * 0.18f, y + h * 0.52f, w * 0.64f, h * 0.34f);
                g.DrawEllipse(p, x + 2, y + 18, w * 0.48f, h * 0.58f);
                g.DrawEllipse(p, x + w * 0.24f, y + 2, w * 0.5f, h * 0.76f);
                g.DrawEllipse(p, x + w * 0.5f, y + 20, w * 0.48f, h * 0.56f);
                g.DrawLine(p, x + w * 0.18f, y + h * 0.86f, x + w * 0.82f, y + h * 0.86f);
            }
        }

        private void DrawRewind()
        {
            Txt(L("the time machine", "машина времени"), Theme.UiSemi, 10, 4, 300, 24, Theme.Text, StringAlignment.Center);
            Arrow(278, 52, 52, 52, Theme.Yellow);
            Txt(L("reflog", "reflog"), Theme.UiSmall, 120, 20, 80, 22, Theme.Yellow, StringAlignment.Center);

            Box(14, 96, 86, 106, L("Save 1", "Сохр. 1"), L("old", "старое"), Theme.Border);
            Box(116, 96, 86, 106, L("Save 2", "Сохр. 2"), L("older", "старее"), Theme.Border);
            Box(218, 96, 86, 106, L("Save 3", "Сохр. 3"), L("current", "текущее"), Theme.Green);

            Arrow(206, 232, 206, 268, Theme.Red);
            Txt(L("Discard = shred", "Discard = уничтожить"), Theme.UiSmall, 120, 270, 180, 22, Theme.Red, StringAlignment.Center);
            Txt(L("Unstage is safe.", "Unstage безопасен."), Theme.UiSmall, 20, 304, 280, 22, Theme.Muted, StringAlignment.Center);
        }

        private void DrawConsole()
        {
            Theme.FillRound(g, R(14, 18, 292, 330), 10, Theme.ConsoleBg);
            Theme.StrokeRound(g, R(14, 18, 292, 330), 10, Theme.Border);
            using (SolidBrush b = new SolidBrush(Theme.Red)) g.FillEllipse(b, 30, 34, 10, 10);
            using (SolidBrush b = new SolidBrush(Theme.Yellow)) g.FillEllipse(b, 46, 34, 10, 10);
            using (SolidBrush b = new SolidBrush(Theme.Green)) g.FillEllipse(b, 62, 34, 10, 10);

            Txt("$ git status", Theme.MonoSmall, 28, 66, 264, 22, Theme.Green, StringAlignment.Near);
            Txt(L("On branch main", "On branch main"), Theme.MonoSmall, 28, 94, 264, 22, Theme.Muted, StringAlignment.Near);
            Txt(L("nothing to commit", "nothing to commit"), Theme.MonoSmall, 28, 118, 264, 22, Theme.Muted, StringAlignment.Near);
            Txt("$ git log --oneline", Theme.MonoSmall, 28, 154, 264, 22, Theme.Green, StringAlignment.Near);
            Txt("a1b2c3d  Add page", Theme.MonoSmall, 28, 182, 264, 22, Theme.Text, StringAlignment.Near);
            Txt("e4f5g6h  Fix bug", Theme.MonoSmall, 28, 206, 264, 22, Theme.Text, StringAlignment.Near);
            Txt("$ _", Theme.MonoSmall, 28, 248, 264, 22, Theme.Green, StringAlignment.Near);
            Txt(L("Copy commands here. Read them first.", "Копируйте команды сюда. Но сначала читайте."),
                Theme.UiSmall, 24, 292, 272, 38, Theme.Muted, StringAlignment.Center);
        }

        private void DrawKeys()
        {
            Box(16, 18, 136, 104, "F1", L("this guide", "эта справка"), Theme.Accent);
            Box(168, 18, 136, 104, "F5", L("refresh", "обновить"), Theme.Green);
            Box(16, 142, 136, 104, "Ctrl+Enter", L("commit", "коммит"), Theme.Yellow);
            Box(168, 142, 136, 104, "Ctrl+O", L("open a repo", "открыть репо"), Theme.Purple);
            Txt(L("You do not need more.", "Больше не нужно."), Theme.UiSmall, 20, 272, 280, 30, Theme.Muted, StringAlignment.Center);
        }

        private void DrawQuestion()
        {
            Theme.FillRound(g, R(34, 24, 252, 142), 26, Theme.Surface2);
            Theme.StrokeRound(g, R(34, 24, 252, 142), 26, Theme.Accent);
            using (Font big = new Font("Segoe UI Semibold", 58f))
                Txt("?", big, 34, 24, 252, 142, Theme.Accent, StringAlignment.Center);
            using (SolidBrush b = new SolidBrush(Theme.Surface2))
                g.FillPolygon(b, new PointF[] { new PointF(120, 164), new PointF(174, 164), new PointF(142, 214) });
            Txt(L("Read first. Click later.", "Сначала прочитайте. Потом нажимайте."),
                Theme.Ui, 16, 222, 288, 30, Theme.Muted, StringAlignment.Center);
            Box(14, 278, 90, 62, L("Why?", "Почему?"), null, Theme.Border);
            Box(114, 278, 90, 62, L("Where?", "Где?"), null, Theme.Border);
            Box(214, 278, 90, 62, L("What now?", "Что делать?"), null, Theme.Border);
        }

        private void DrawShield()
        {
            PointF[] pts = new PointF[]
            {
                new PointF(160, 18), new PointF(262, 58), new PointF(246, 210),
                new PointF(160, 292), new PointF(74, 210), new PointF(58, 58)
            };
            using (GraphicsPath p = new GraphicsPath())
            {
                p.AddPolygon(pts);
                using (SolidBrush b = new SolidBrush(Theme.Surface2))
                    g.FillPath(b, p);
                using (Pen pen = new Pen(Theme.Green, 3f))
                    g.DrawPath(pen, p);
            }
            using (Pen check = new Pen(Theme.Green, 9f))
            {
                check.StartCap = LineCap.Round;
                check.EndCap = LineCap.Round;
                g.DrawLines(check, new PointF[]
                {
                    new PointF(112, 148), new PointF(146, 184), new PointF(212, 102)
                });
            }
            Txt(L("commit often", "коммитьте часто"), Theme.UiSmall, 50, 304, 220, 22, Theme.Green, StringAlignment.Center);
            Txt(L("pull before push", "pull перед push"), Theme.UiSmall, 50, 328, 220, 22, Theme.Muted, StringAlignment.Center);
            Txt(L("no force push", "без force push"), Theme.UiSmall, 50, 352, 220, 22, Theme.Muted, StringAlignment.Center);
        }

        private void DrawCommand()
        {
            Theme.FillRound(g, R(14, 18, 292, 330), 10, Theme.ConsoleBg);
            Theme.StrokeRound(g, R(14, 18, 292, 330), 10, Theme.Border);
            using (SolidBrush b = new SolidBrush(Theme.Red)) g.FillEllipse(b, 30, 34, 10, 10);
            using (SolidBrush b = new SolidBrush(Theme.Yellow)) g.FillEllipse(b, 46, 34, 10, 10);
            using (SolidBrush b = new SolidBrush(Theme.Green)) g.FillEllipse(b, 62, 34, 10, 10);

            Txt("$ git help -a", Theme.MonoSmall, 28, 60, 264, 22, Theme.Green, StringAlignment.Near);
            Txt(L("everyday commands", "каждодневные команды"), Theme.UiSmall, 28, 88, 264, 22, Theme.Muted, StringAlignment.Near);

            string[] cmds = new string[]
            {
                "status", "add -A", "commit -m", "log --oneline",
                "switch -c", "pull --rebase", "push"
            };
            for (int i = 0; i < cmds.Length; i++)
            {
                float y = 118 + i * 28;
                Txt("git " + cmds[i], Theme.MonoSmall, 36, y, 244, 22, Theme.Text, StringAlignment.Near);
            }

            Txt(L("Read first. Then press Enter.", "Сначала прочитайте. Потом Enter."),
                Theme.UiSmall, 24, 316, 272, 26, Theme.Faint, StringAlignment.Center);
        }

        private void DrawCommandIndex()
        {
            Txt(L("a few of the commands", "несколько команд"), Theme.UiSmall,
                16, 12, 288, 22, Theme.Muted, StringAlignment.Center);

            string[] chips = new string[]
            {
                "status", "add", "commit",
                "log", "diff", "switch",
                "merge", "fetch", "pull",
                "push", "reset", "stash"
            };
            Color[] colors = new Color[]
            {
                Theme.Accent, Theme.Green, Theme.Yellow,
                Theme.Purple, Theme.Accent, Theme.Yellow,
                Theme.Purple, Theme.Green, Theme.Yellow,
                Theme.Accent, Theme.Red, Theme.Purple
            };
            for (int i = 0; i < chips.Length; i++)
            {
                int col = i % 3;
                int row = i / 3;
                float x = 16 + col * 96;
                float y = 48 + row * 60;
                Color c = colors[i];
                Theme.FillRound(g, R(x, y, 88, 42), 8, Color.FromArgb(30, c));
                Theme.StrokeRound(g, R(x, y, 88, 42), 8, c);
                Txt("git " + chips[i], Theme.MonoSmall, x + 4, y + 4, 80, 34, c, StringAlignment.Center);
            }

            Txt(L("git help -a lists every command.", "git help -a покажет все команды."),
                Theme.UiSmall, 16, 306, 288, 30, Theme.Faint, StringAlignment.Center);
        }
    }
}
