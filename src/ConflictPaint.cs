using System;
using System.Collections.Generic;
using System.Drawing;
using System.Text;
using System.Windows.Forms;

namespace EchoGit2
{
    /// <summary>
    /// Shared coloring for conflicted files: classifies every line as plain, current
    /// side, common base, incoming side or a marker line, and renders it as RTF with
    /// tinted backgrounds - the blue/red bands VS Code uses.
    ///
    /// kind codes: 0 plain, 1 current, 2 base, 3 incoming,
    /// 4 open marker, 5 base marker, 6 sep marker, 7 close marker, 8 info line.
    /// </summary>
    internal static class ConflictPaint
    {
        public static int[] Classify(List<string> lines)
        {
            int n = lines.Count;
            int[] kind = new int[n];
            bool[] sepSeen = new bool[128];
            bool[] baseSeen = new bool[128];
            int depth = 0;

            for (int i = 0; i < n; i++)
            {
                string ln = lines[i];
                bool open = ln.Length >= 7 && ln.StartsWith("<<<<<<<");
                bool close = ln.Length >= 7 && ln.StartsWith(">>>>>>>");
                bool baseMark = depth > 0 && ln.Length >= 7 && ln.StartsWith("|||||||");
                bool sep = depth > 0 && ln.Length >= 7 && ln.StartsWith("=======");

                if (open)
                {
                    if (depth < sepSeen.Length) { sepSeen[depth] = false; baseSeen[depth] = false; }
                    kind[i] = 4;
                    depth++;
                }
                else if (close && depth > 0)
                {
                    depth--;
                    kind[i] = 7;
                }
                else if (baseMark && depth > 0 && !baseSeen[Math.Min(depth, baseSeen.Length - 1)])
                {
                    baseSeen[Math.Min(depth, baseSeen.Length - 1)] = true;
                    kind[i] = 5;
                }
                else if (sep && depth > 0 && !sepSeen[Math.Min(depth, sepSeen.Length - 1)])
                {
                    sepSeen[Math.Min(depth, sepSeen.Length - 1)] = true;
                    kind[i] = 6;
                }
                else if (depth > 0)
                {
                    int d = Math.Min(depth, sepSeen.Length - 1);
                    kind[i] = sepSeen[d] ? 3 : (baseSeen[d] ? 2 : 1);
                }
                else kind[i] = 0;
            }
            return kind;
        }

        public static string BuildRtf(List<string> lines, int[] kind, int maxLines)
        {
            int n = lines.Count;
            bool truncated = n > maxLines;
            if (truncated) n = maxLines;

            StringBuilder sb = new StringBuilder(n * 52 + 640);
            sb.Append(@"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fmodern Consolas;}}");
            sb.Append(@"{\colortbl ;\red230\green233\blue238;\red112\green202\blue132;\red240\green110\blue110;");
            sb.Append(@"\red91\green157\blue255;\red152\green160\blue172;\red226\green184\blue92;");
            sb.Append(@"\red190\green145\blue245;\red108\green116\blue128;");
            sb.Append(@"\red37\green49\blue67;\red62\green44\blue48;\red37\green41\blue48;}");
            sb.Append(@"\f0\fs20 ");

            for (int i = 0; i < n; i++)
            {
                int k = i < kind.Length ? kind[i] : 0;
                int cf = 1, bg = 0;
                switch (k)
                {
                    case 1: cf = 1; bg = 9; break;
                    case 2: cf = 5; bg = 11; break;
                    case 3: cf = 1; bg = 10; break;
                    case 4: cf = 8; bg = 9; break;
                    case 5: cf = 8; bg = 11; break;
                    case 6: cf = 8; bg = 10; break;
                    case 7: cf = 8; bg = 10; break;
                    case 8: cf = 5; bg = 0; break;
                    default: cf = 1; bg = 0; break;
                }
                sb.Append(@"\cf").Append(cf).Append(@"\chcbpat").Append(bg).Append(' ');
                AppendEscaped(sb, lines[i]);
                if (i < n - 1) sb.Append(@"\par").Append('\n');
            }
            if (truncated)
            {
                sb.Append(@"\par").Append('\n');
                sb.Append(@"\cf5\chcbpat0 ");
                AppendEscaped(sb, "\u2026 file truncated for display, " + (lines.Count - n) +
                    " more lines below");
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
