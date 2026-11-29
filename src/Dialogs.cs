using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace EchoGit2
{
    internal static class Dialogs
    {
        public static void Info(IWin32Window owner, string title, string message)
        {
            ShowDialog(owner, title, message, null, "OK", "Cancel", false, false, null);
        }

        public static void Error(IWin32Window owner, string title, string message, string details)
        {
            ShowDialog(owner, title, message, null, "Close", null, true, false, details);
        }

        public static bool Confirm(IWin32Window owner, string title, string message, string okText, bool danger)
        {
            return ShowDialog(owner, title, message, null, okText, "Cancel", danger, false, null);
        }

        public static string Prompt(IWin32Window owner, string title, string label, string initial)
        {
            using (DialogForm f = new DialogForm(title, label, initial, "OK", "Cancel", false, true, null))
            {
                if (f.ShowDialog(owner) != DialogResult.OK) return null;
                return f.Value;
            }
        }

        private static bool ShowDialog(IWin32Window owner, string title, string message, string initial,
            string okText, string cancelText, bool danger, bool prompt, string details)
        {
            using (DialogForm f = new DialogForm(title, message, initial, okText, cancelText, danger, prompt, details))
            {
                return f.ShowDialog(owner) == DialogResult.OK;
            }
        }

        private sealed class DialogForm : Form
        {
            private readonly DarkTextBox box;
            public string Value
            {
                get { return box == null ? null : box.Text; }
            }

            public DialogForm(string title, string message, string initial, string okText, string cancelText,
                bool danger, bool prompt, string details)
            {
                Text = title;
                FormBorderStyle = FormBorderStyle.FixedDialog;
                MaximizeBox = false;
                MinimizeBox = false;
                ShowInTaskbar = false;
                StartPosition = FormStartPosition.CenterParent;
                BackColor = Theme.Bg;
                ForeColor = Theme.Text;
                Font = Theme.Ui;
                AutoScaleMode = AutoScaleMode.None;
                ClientSize = new Size(Theme.S(470), Theme.S(10));
                KeyPreview = true;

                int pad = Theme.S(24);
                int width = ClientSize.Width - pad * 2;
                int y = pad;

                Label head = new Label();
                head.Text = title;
                head.Font = new Font("Segoe UI Semibold", 12f);
                head.ForeColor = Theme.Text;
                head.BackColor = Theme.Bg;
                head.AutoSize = false;
                head.SetBounds(pad, y, width, Theme.S(26));
                Controls.Add(head);
                y += Theme.S(34);

                Size ms = TextRenderer.MeasureText(message ?? "", Theme.Ui, new Size(width, int.MaxValue),
                    TextFormatFlags.WordBreak | TextFormatFlags.NoPadding);
                int mh = Math.Max(Theme.S(20), ms.Height + Theme.S(4));
                Label body = new Label();
                body.Text = message ?? "";
                body.Font = Theme.Ui;
                body.ForeColor = Theme.Muted;
                body.BackColor = Theme.Bg;
                body.AutoSize = false;
                body.SetBounds(pad, y, width, mh);
                Controls.Add(body);
                y += mh + Theme.S(14);

                if (prompt)
                {
                    box = new DarkTextBox(false);
                    box.Text = initial ?? "";
                    box.SetBounds(pad, y, width, Theme.S(36));
                    box.Inner.KeyDown += delegate(object s, KeyEventArgs e)
                    {
                        if (e.KeyCode == Keys.Enter)
                        {
                            e.SuppressKeyPress = true;
                            DialogResult = DialogResult.OK;
                            Close();
                        }
                    };
                    Controls.Add(box);
                    y += Theme.S(36) + Theme.S(14);
                }

                if (!string.IsNullOrEmpty(details))
                {
                    RichScroll det = new RichScroll(false, true);
                    det.BackColor = Theme.ConsoleBg;
                    det.Box.ReadOnly = true;
                    det.Box.ForeColor = Theme.Muted;
                    det.Box.Font = Theme.MonoSmall;
                    det.Box.Text = details;
                    det.SetBounds(pad, y, width, Theme.S(130));
                    Panel frame = new Panel();
                    frame.BackColor = Theme.Border;
                    frame.SetBounds(pad - 1, y - 1, width + 2, Theme.S(132));
                    Controls.Add(frame);
                    Controls.Add(det);
                    det.BringToFront();
                    y += Theme.S(140);
                }

                int by = y + Theme.S(4);
                int bh = Theme.S(34);
                int okW = Theme.S(96);
                FlatButton ok = new FlatButton(okText, danger ? BtnKind.Danger : BtnKind.Primary);
                ok.SetBounds(ClientSize.Width - pad - okW, by, okW, bh);
                ok.Click += delegate { DialogResult = DialogResult.OK; Close(); };
                Controls.Add(ok);

                if (cancelText != null)
                {
                    int cw = Theme.S(90);
                    FlatButton cancel = new FlatButton(cancelText, BtnKind.Ghost);
                    cancel.SetBounds(ok.Left - Theme.S(10) - cw, by, cw, bh);
                    cancel.Click += delegate { DialogResult = DialogResult.Cancel; Close(); };
                    Controls.Add(cancel);
                }

                ClientSize = new Size(ClientSize.Width, by + bh + pad);

                KeyDown += delegate(object s, KeyEventArgs e)
                {
                    if (e.KeyCode == Keys.Escape)
                    {
                        DialogResult = DialogResult.Cancel;
                        Close();
                    }
                    else if (e.KeyCode == Keys.Enter && !prompt)
                    {
                        DialogResult = DialogResult.OK;
                        Close();
                    }
                };

                Shown += delegate
                {
                    Theme.DarkTitleBar(this);
                    if (prompt && box != null)
                    {
                        box.Inner.Focus();
                        box.Inner.SelectAll();
                    }
                    else ok.Focus();
                };
            }

            protected override void OnHandleCreated(EventArgs e)
            {
                base.OnHandleCreated(e);
                Theme.DarkTitleBar(this);
            }
        }
    }

    internal static class FolderPicker
    {
        private const uint FOS_PICKFOLDERS = 0x00000020;
        private const uint FOS_FORCEFILESYSTEM = 0x00000040;
        private const uint FOS_PATHMUSTEXIST = 0x00000800;
        private const uint SIGDN_FILESYSPATH = 0x80058000;

        public static string Pick(IWin32Window owner, string title, string initialDir)
        {
            try
            {
                IFileOpenDialog dlg = (IFileOpenDialog)new FileOpenDialogRCW();
                uint opts;
                dlg.GetOptions(out opts);
                dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST);
                dlg.SetTitle(title);
                if (!string.IsNullOrEmpty(initialDir))
                {
                    try
                    {
                        IShellItem start;
                        Guid iid = typeof(IShellItem).GUID;
                        SHCreateItemFromParsingName(initialDir, IntPtr.Zero, ref iid, out start);
                        if (start != null) dlg.SetFolder(start);
                    }
                    catch { }
                }
                int hr = dlg.Show(owner == null ? IntPtr.Zero : owner.Handle);
                if (hr != 0) return null;
                IShellItem item;
                dlg.GetResult(out item);
                if (item == null) return null;
                string path;
                item.GetDisplayName(SIGDN_FILESYSPATH, out path);
                Marshal.ReleaseComObject(item);
                Marshal.ReleaseComObject(dlg);
                return path;
            }
            catch
            {
                using (FolderBrowserDialog fb = new FolderBrowserDialog())
                {
                    fb.Description = title;
                    if (fb.ShowDialog(owner) == DialogResult.OK) return fb.SelectedPath;
                }
                return null;
            }
        }

        [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = false)]
        private static extern void SHCreateItemFromParsingName(string path, IntPtr pbc, ref Guid riid,
            [MarshalAs(UnmanagedType.Interface)] out IShellItem shellItem);

        [ComImport, Guid("DC1C5A9C-E88A-4DDE-A5A1-60F82A20AEF7")]
        private class FileOpenDialogRCW { }

        [ComImport, Guid("42F85136-DB7E-439C-85F1-E4075D135FC8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IFileOpenDialog
        {
            [PreserveSig] int Show(IntPtr parent);
            void SetFileTypes(uint cFileTypes, IntPtr rgFilterSpec);
            void SetFileTypeIndex(uint iFileType);
            void GetFileTypeIndex(out uint piFileType);
            void Advise(IntPtr pfde, out uint pdwCookie);
            void Unadvise(uint dwCookie);
            void SetOptions(uint fos);
            void GetOptions(out uint pfos);
            void SetDefaultFolder(IShellItem psi);
            void SetFolder(IShellItem psi);
            void GetFolder(out IShellItem ppsi);
            void GetCurrentSelection(out IShellItem ppsi);
            void SetFileName([MarshalAs(UnmanagedType.LPWStr)] string pszName);
            void GetFileName([MarshalAs(UnmanagedType.LPWStr)] out string pszName);
            void SetTitle([MarshalAs(UnmanagedType.LPWStr)] string pszTitle);
            void SetOkButtonLabel([MarshalAs(UnmanagedType.LPWStr)] string pszText);
            void SetFileNameLabel([MarshalAs(UnmanagedType.LPWStr)] string pszLabel);
            void GetResult(out IShellItem ppsi);
            void AddPlace(IShellItem psi, int fdap);
            void SetDefaultExtension([MarshalAs(UnmanagedType.LPWStr)] string pszDefaultExtension);
            void Close(int hr);
            void SetClientGuid(ref Guid guid);
            void ClearClientData();
            void SetFilter(IntPtr pFilter);
            void GetResults(out IntPtr ppenum);
            void GetSelectedItems(out IntPtr ppsai);
        }

        [ComImport, Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IShellItem
        {
            void BindToHandler(IntPtr pbc, ref Guid bhid, ref Guid riid, out IntPtr ppv);
            void GetParent(out IShellItem ppsi);
            void GetDisplayName(uint sigdnName, [MarshalAs(UnmanagedType.LPWStr)] out string ppszName);
            void GetAttributes(uint sfgaoMask, out uint psfgaoAttribs);
            void Compare(IShellItem psi, uint hint, out int piOrder);
        }
    }
}
