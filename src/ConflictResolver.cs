using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Text;
using System.Windows.Forms;

namespace EchoGit2
{
    internal enum ConflictChoice { Current, Incoming, Both }

    /// <summary>
    /// One unresolved conflict block: the marker lines plus the sides between them.
    /// </summary>
    internal sealed class ConflictRegion
    {
        public int StartLine;     // <<<<<<< line
        public int SepLine;       // ======= line
        public int EndLine;       // >>>>>>> line
        public int BaseLine;      // ||||||| line, -1 for a plain 2-way conflict
        public string CurrentLabel = "";
        public string IncomingLabel = "";
        public bool Malformed;

        public ConflictRegion(int startLine, int sepLine, int endLine, int baseLine)
        {
            StartLine = startLine;
            SepLine = sepLine;
            EndLine = endLine;
            BaseLine = baseLine;
        }

        public int FirstTintedLine { get { return BaseLine >= 0 ? BaseLine : StartLine; } }
    }

    internal enum ConflictDocMode { Text, Binary, Deleted }

    /// <summary>
    /// The conflicted file: its lines, the conflict blocks inside it and the decisions
    /// made so far. Resolving works by rewriting the text with the chosen side spliced
    /// in - the same thing as editing the markers away by hand.
    /// </summary>
    internal sealed class ConflictDoc
    {
        public const int MaxColorLines = 120000;

        private List<string> lines = new List<string>();
        private List<ConflictRegion> regions = new List<ConflictRegion>();
        private string originalText = "";
        private Encoding encoding = new UTF8Encoding(false);
        private bool hadBom;
        private string lineEnd = "\r\n";
        private bool trailingNewline;

        public string PathRel = "";
        public string PathFull = "";
        public ConflictDocMode Mode = ConflictDocMode.Text;
        public bool FileExists = true;
        public bool CurrentSideExists = true;
        public bool IncomingSideExists = true;
        public string CurrentBranch = "";
        public string IncomingName = "Incoming change";
        public string CurrentBlob = "";
        public string IncomingBlob = "";
        public bool Binary = false;
        public bool Synthetic = false;   // conflict rebuilt from index stages (delete/modify)

        public List<string> Lines { get { return lines; } }
        public List<ConflictRegion> Regions { get { return regions; } }
        public int Remaining { get { return regions.Count; } }

        public static bool LooksBinary(string text)
        {
            int n = Math.Min(text.Length, 8000);
            for (int i = 0; i < n; i++)
            {
                char c = text[i];
                if (c == '\0') return true;
                if (c < '\t' && c != '\r' && c != '\n' && c != '\f') return true;
            }
            return false;
        }

        public void LoadFromText(string text)
        {
            originalText = text ?? "";
            string s = originalText;
            hadBom = s.Length > 0 && s[0] == '\uFEFF';
            if (hadBom) s = s.Substring(1);
            encoding = new UTF8Encoding(false);
            if (s.Length == 0) lineEnd = Environment.NewLine;
            else if (s.IndexOf("\r\n") >= 0) lineEnd = "\r\n";
            else lineEnd = "\n";
            BuildLines(s);
            Binary = LooksBinary(s);
            Parse();
        }

        public bool Load(GitClient git, string repoRoot, string relPath)
        {
            PathRel = relPath;
            PathFull = Path.Combine(repoRoot, relPath.Replace('/', Path.DirectorySeparatorChar));
            FileExists = File.Exists(PathFull);
            try
            {
                if (FileExists)
                {
                    byte[] raw = File.ReadAllBytes(PathFull);
                    string text = DecodeAuto(raw);
                    LoadFromText(text);
                }
                else
                {
                    LoadFromText("");
                }
            }
            catch
            {
                LoadFromText("");
            }

            List<int> stages = git.StageInfo(relPath);
            CurrentSideExists = stages.Contains(2);
            IncomingSideExists = stages.Contains(3);
            bool ok;
            if (CurrentSideExists)
            {
                CurrentBlob = git.StageBlob(relPath, 2, out ok);
                if (!ok) CurrentBlob = "";
            }
            if (IncomingSideExists)
            {
                IncomingBlob = git.StageBlob(relPath, 3, out ok);
                if (!ok) IncomingBlob = "";
            }

            CurrentBranch = git.CurrentBranch();
            if (string.IsNullOrEmpty(CurrentBranch)) CurrentBranch = "HEAD";
            IncomingName = "Incoming change";

            if (Binary || LooksBinary(CurrentBlob) || LooksBinary(IncomingBlob))
                Mode = ConflictDocMode.Binary;
            else if (!FileExists)
                Mode = ConflictDocMode.Deleted;
            else
                Mode = ConflictDocMode.Text;

            // A file that exists in the index as conflicted but has no markers in the
            // worktree (or was deleted): rebuild both sides straight from the index.
            if (Mode == ConflictDocMode.Text && regions.Count == 0 &&
                (CurrentSideExists || IncomingSideExists))
                BuildSyntheticRegion();

            return regions.Count > 0 || Mode != ConflictDocMode.Text;
        }

        private static string DecodeAuto(byte[] raw)
        {
            if (raw.Length >= 3 && raw[0] == 0xEF && raw[1] == 0xBB && raw[2] == 0xBF)
                return new UTF8Encoding(false).GetString(raw, 3, raw.Length - 3);
            if (raw.Length >= 2 && raw[0] == 0xFF && raw[1] == 0xFE)
                return Encoding.Unicode.GetString(raw);
            if (raw.Length >= 2 && raw[0] == 0xFE && raw[1] == 0xFF)
                return Encoding.BigEndianUnicode.GetString(raw);
            string utf8 = new UTF8Encoding(false, true).TryGetStringSafe(raw);
            if (utf8 != null) return utf8;
            return Encoding.Default.GetString(raw);
        }

        private void BuildLines(string s)
        {
            lines.Clear();
            int start = 0;
            for (int i = 0; i < s.Length; i++)
            {
                char c = s[i];
                if (c == '\n')
                {
                    int end = i;
                    if (end > start && s[end - 1] == '\r') end--;
                    lines.Add(s.Substring(start, end - start));
                    start = i + 1;
                }
            }
            if (start < s.Length) lines.Add(s.Substring(start));
            trailingNewline = s.Length > 0 && s[s.Length - 1] == '\n';
        }

        private void BuildSyntheticRegion()
        {
            Synthetic = true;
            List<string> synth = new List<string>();
            synth.Add("<<<<<<< " + CurrentBranch);
            if (CurrentSideExists) synth.AddRange(Split(CurrentBlob));
            synth.Add("=======");
            if (IncomingSideExists) synth.AddRange(Split(IncomingBlob));
            synth.Add(">>>>>>> " + IncomingName);
            lines = synth;
            originalText = string.Join(lineEnd, lines);
            Parse();
        }

        private static List<string> Split(string text)
        {
            List<string> res = new List<string>();
            if (string.IsNullOrEmpty(text)) return res;
            string s = text.Replace("\r\n", "\n").Replace("\r", "\n");
            if (s.Length > 0 && s[s.Length - 1] == '\n') s = s.Substring(0, s.Length - 1);
            res.AddRange(s.Split('\n'));
            return res;
        }

        private static bool IsMarker(string line, string prefix)
        {
            return line.Length >= 7 && line.StartsWith(prefix);
        }

        /// <summary>
        /// Scans for <<<<<<< / ======= / >>>>>>> blocks, counting nesting depth the way
        /// git does, so malformed or nested-looking text never throws.
        /// </summary>
        public void Parse()
        {
            regions.Clear();
            int depth = 0;
            int start = -1, sep = -1, bas = -1;
            string curLabel = "";
            for (int i = 0; i < lines.Count; i++)
            {
                string ln = lines[i];
                if (IsMarker(ln, "<<<<<<<"))
                {
                    if (depth == 0)
                    {
                        start = i;
                        sep = -1;
                        bas = -1;
                        curLabel = ln.Length > 7 ? ln.Substring(8).Trim() : "";
                    }
                    depth++;
                }
                else if (depth > 0 && IsMarker(ln, "|||||||"))
                {
                    if (bas < 0) bas = i;
                }
                else if (depth == 1 && IsMarker(ln, "======="))
                {
                    if (sep < 0) sep = i;
                }
                else if (IsMarker(ln, ">>>>>>>"))
                {
                    if (depth > 0) depth--;
                    if (depth == 0 && start >= 0)
                    {
                        ConflictRegion r = new ConflictRegion(start, sep >= 0 ? sep : i, i, bas);
                        r.CurrentLabel = curLabel;
                        r.IncomingLabel = ln.Length > 7 ? ln.Substring(8).Trim() : "";
                        r.Malformed = sep < 0;
                        regions.Add(r);
                        start = -1;
                        sep = -1;
                        bas = -1;
                    }
                }
            }
        }

        public bool HasConflictMarkers()
        {
            foreach (string ln in lines)
                if (IsMarker(ln, "<<<<<<<") || IsMarker(ln, "=======") ||
                    IsMarker(ln, ">>>>>>>") || IsMarker(ln, "|||||||"))
                    return true;
            return false;
        }

        /// <summary>
        /// Replaces one conflict block with the chosen side, removing the markers.
        /// Regions are resolved bottom-up so earlier line numbers stay valid.
        /// </summary>
        public bool ResolveConflict(int regionIndex, ConflictChoice choice)
        {
            if (regionIndex < 0 || regionIndex >= regions.Count) return false;
            ConflictRegion r = regions[regionIndex];
            int from = r.StartLine + 1;
            int to = r.EndLine - 1;
            if (to < from) to = from;

            List<string> keep = new List<string>();
            if (r.Malformed)
            {
                // No ======= line: treat everything between the markers as the current side.
                if (choice != ConflictChoice.Incoming)
                    for (int i = from; i <= to; i++) keep.Add(lines[i]);
            }
            else if (choice == ConflictChoice.Current)
            {
                int curEnd = r.SepLine;
                if (r.BaseLine >= 0) curEnd = r.BaseLine;
                for (int i = from; i < curEnd; i++) keep.Add(lines[i]);
            }
            else if (choice == ConflictChoice.Incoming)
            {
                int incStart = r.SepLine + 1;
                for (int i = incStart; i <= to; i++) keep.Add(lines[i]);
            }
            else
            {
                int curEnd = r.SepLine;
                if (r.BaseLine >= 0) curEnd = r.BaseLine;
                for (int i = from; i < curEnd; i++) keep.Add(lines[i]);
                int incStart = r.SepLine + 1;
                for (int i = incStart; i <= to; i++) keep.Add(lines[i]);
            }

            lines.RemoveRange(r.StartLine, r.EndLine - r.StartLine + 1);
            lines.InsertRange(r.StartLine, keep);
            regions.RemoveAt(regionIndex);
            return true;
        }

        public int AcceptAll(ConflictChoice choice)
        {
            int n = regions.Count;
            for (int i = regions.Count - 1; i >= 0; i--) ResolveConflict(i, choice);
            return n;
        }

        public void RestoreOriginal()
        {
            BuildLines(originalText);
            Parse();
        }

        /// <summary>
        /// Replaces the whole content with what the editor now shows and re-scans
        /// for conflict blocks.
        /// </summary>
        public void ReplaceLines(List<string> newLines)
        {
            lines = new List<string>(newLines);
            Parse();
        }

        public string FinalText()
        {
            string t = string.Join(lineEnd, lines.ToArray());
            if (trailingNewline && lines.Count > 0) t += lineEnd;
            return t;
        }

        public bool Dirty()
        {
            return FinalText() != originalText;
        }

        public Encoding EncodingOut { get { return encoding; } }
        public bool HadBom { get { return hadBom; } }
        public string LineEndOut { get { return lineEnd; } }

        public void SetEncoding(string name)
        {
            if (name == "UTF-8 (BOM)") encoding = new UTF8Encoding(true);
            else if (name == "UTF-16") encoding = new UnicodeEncoding(false, true);
            else if (name == "ANSI") encoding = Encoding.Default;
            else encoding = new UTF8Encoding(false);
        }

        public void SetLineEnding(string name)
        {
            lineEnd = name == "LF" ? "\n" : "\r\n";
        }

        public List<string> EncodingNames()
        {
            List<string> names = new List<string>();
            if (encoding is UTF8Encoding && ((UTF8Encoding)encoding).GetPreamble().Length > 0) names.Add("UTF-8 (BOM)");
            else if (encoding is UnicodeEncoding) names.Add("UTF-16");
            else if (!(encoding is UTF8Encoding)) names.Add("ANSI");
            else names.Add("UTF-8");
            if (!names.Contains("UTF-8")) names.Add("UTF-8");
            if (!names.Contains("UTF-8 (BOM)")) names.Add("UTF-8 (BOM)");
            if (!names.Contains("UTF-16")) names.Add("UTF-16");
            if (!names.Contains("ANSI")) names.Add("ANSI");
            return names;
        }

        public void Save()
        {
            string text = FinalText();
            byte[] body = encoding.GetBytes(text);
            byte[] pre = encoding.GetPreamble();
            using (FileStream fs = new FileStream(PathFull, FileMode.Create, FileAccess.Write))
            {
                if (pre.Length > 0) fs.Write(pre, 0, pre.Length);
                fs.Write(body, 0, body.Length);
            }
            originalText = text;
        }
    }

    internal static class Utf8Try
    {
        public static string TryGetStringSafe(this UTF8Encoding enc, byte[] raw)
        {
            try { return enc.GetString(raw); }
            catch { return null; }
        }
    }
}
