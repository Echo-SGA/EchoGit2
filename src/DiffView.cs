using System;
using System.Collections.Generic;
using System.Drawing;
using System.Text;
using System.Windows.Forms;

namespace EchoGit2
{
    internal class DiffView : RichScroll
    {
        private const int MaxLines = 6000;

        public DiffView()
            : base(true, false)
        {
            Box.ReadOnly = true;
            Box.BackColor = Theme.Surface;
            Box.ForeColor = Theme.Text;
            Box.Font = Theme.Mono;
            Box.BorderStyle = BorderStyle.None;
            Box.DetectUrls = false;
            Box.HideSelection = false;
            Box.ShortcutsEnabled = true;
            Box.AcceptsTab = true;
            Box.ZoomFactor = 1f;
        }

        public void ShowMessage(string text, Color color)
        {
            Box.Rtf = BuildRtf(new string[] { text }, new int[] { color == Theme.Faint ? 5 : 1 }, 0);
            AfterSetText();
        }

        /// <summary>
        /// Preview of a conflicted worktree file: the conflict blocks tinted blue/red
        /// the same way the resolver dialog shows them.
        /// </summary>
        public void ShowConflictPreview(string fileText)
        {
            if (string.IsNullOrEmpty(fileText))
            {
                ShowMessage("The file is deleted on one side.", Theme.Faint);
                return;
            }
            string[] raw = fileText.Replace("\r\n", "\n").Replace('\r', '\n').Split('\n');
            List<string> lines = new List<string>(raw);
            int[] kind = ConflictPaint.Classify(lines);
            Box.Rtf = ConflictPaint.BuildRtf(lines, kind, MaxLines);
            AfterSetText();
        }

        public void SetDiff(string diff)
        {
            if (string.IsNullOrEmpty(diff) || diff.Trim().Length == 0)
            {
                ShowMessage("No changes to show.", Theme.Faint);
                return;
            }
            string[] raw = diff.Replace("\r\n", "\n").Replace('\r', '\n').Split('\n');
            int n = raw.Length;
            bool truncated = n > MaxLines;
            if (truncated) n = MaxLines;
            string[] lines = new string[n];
            int[] colors = new int[n];
            for (int i = 0; i < n; i++)
            {
                lines[i] = raw[i];
                colors[i] = Classify(raw[i]);
            }
            if (truncated)
            {
                lines[n - 1] = "\u2026 diff truncated, " + (raw.Length - MaxLines) + " more lines";
                colors[n - 1] = 5;
            }
            Box.Rtf = BuildRtf(lines, colors, 0);
            AfterSetText();
        }

        private void AfterSetText()
        {
            Box.Select(0, 0);
            RefreshBars();
        }

        private static int Classify(string line)
        {
            if (line.StartsWith("@@")) return 4;
            if (line.StartsWith("diff --git")) return 6;
            if (line.StartsWith("+++") || line.StartsWith("---")) return 5;
            if (line.StartsWith("+")) return 2;
            if (line.StartsWith("-")) return 3;
            if (line.StartsWith("commit ")) return 6;
            if (line.StartsWith("Author:") || line.StartsWith("AuthorDate:") ||
                line.StartsWith("Commit:") || line.StartsWith("CommitDate:") ||
                line.StartsWith("Date:") || line.StartsWith("index ") ||
                line.StartsWith("new file") || line.StartsWith("deleted file") ||
                line.StartsWith("old mode") || line.StartsWith("new mode") ||
                line.StartsWith("similarity") || line.StartsWith("rename ") ||
                line.StartsWith("copy ") || line.StartsWith("Binary files")) return 5;
            if (line.StartsWith("    ")) return 1;
            return 1;
        }

        private static string BuildRtf(string[] lines, int[] colors, int startColor)
        {
            StringBuilder sb = new StringBuilder(lines.Length * 48 + 512);
            sb.Append(@"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fmodern Consolas;}}");
            sb.Append(@"{\colortbl ;\red230\green233\blue238;\red112\green202\blue132;\red240\green110\blue110;");
            sb.Append(@"\red91\green157\blue255;\red152\green160\blue172;\red226\green184\blue92;");
            sb.Append(@"\red190\green145\blue245;\red108\green116\blue128;}");
            sb.Append(@"\f0\fs20\cf").Append(startColor == 0 ? 1 : startColor).Append(' ');
            for (int i = 0; i < lines.Length; i++)
            {
                int c = colors[i];
                sb.Append(@"\cf").Append(c).Append(' ');
                AppendEscaped(sb, lines[i]);
                if (i < lines.Length - 1) sb.Append(@"\par").Append('\n');
            }
            sb.Append('}');
            return sb.ToString();
        }

        private static void AppendEscaped(StringBuilder sb, string s)
        {
            for (int i = 0; i < s.Length; i++)
            {
                char ch = s[i];
                if (ch == '\\') sb.Append(@"\\");
                else if (ch == '{') sb.Append(@"\{");
                else if (ch == '}') sb.Append(@"\}");
                else if (ch == '\t') sb.Append(@"\tab ");
                else if (ch < 32) sb.Append(' ');
                else if (ch > 127) sb.Append(@"\u").Append((int)ch).Append('?');
                else sb.Append(ch);
            }
        }
    }
}
