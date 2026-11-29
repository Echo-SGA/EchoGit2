param(
    [string]$Exe = "W:\EH_EasyGitClient2\dist\EchoGit2.exe",
    [string]$Repo = "C:\Users\mww\AppData\Local\Temp\opencode\easygit-demo",
    [string]$Out = "W:\EH_EasyGitClient2\shot.png",
    [int]$Wait = 4,
    [int]$ClickX = -1,
    [int]$ClickY = -1,
    [int]$Click2X = -1,
    [int]$Click2Y = -1,
    [string]$Keys = "",
    [switch]$Reuse
)

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public struct RECT { public int Left, Top, Right, Bottom; }
public class Win32 {
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, int dx, int dy, uint d, IntPtr e);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
}
"@

$proc = $null
if ($Reuse) {
    $proc = Get-Process EchoGit2 -ErrorAction SilentlyContinue | Select-Object -First 1
} else {
    Get-Process EchoGit2 -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 400
    $proc = Start-Process -FilePath $Exe -ArgumentList "`"$Repo`"" -PassThru
    Start-Sleep -Seconds $Wait
}
if ($proc -eq $null) { Write-Output "ERROR: no process"; exit 1 }
$proc.Refresh()
$h = $proc.MainWindowHandle
if ($h -eq [IntPtr]::Zero) {
    Start-Sleep -Seconds 3
    $proc.Refresh()
    $h = $proc.MainWindowHandle
}
if ($h -eq [IntPtr]::Zero) { Write-Output "ERROR: no window"; exit 1 }

[Win32]::ShowWindow($h, 9) | Out-Null
[Win32]::SetWindowPos($h, [IntPtr]::Zero, 40, 40, 0, 0, 0x0001) | Out-Null
[Win32]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 700

$r = New-Object RECT
[Win32]::GetWindowRect($h, [ref]$r) | Out-Null

function ClickAt([int]$x, [int]$y) {
    [Win32]::SetCursorPos($r.Left + $x, $r.Top + $y) | Out-Null
    Start-Sleep -Milliseconds 200
    [Win32]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 60
    [Win32]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 500
}

if ($ClickX -ge 0) { ClickAt $ClickX $ClickY }
if ($Click2X -ge 0) { ClickAt $Click2X $Click2Y }
if ($Keys -ne "") {
    [System.Windows.Forms.SendKeys]::SendWait($Keys)
    Start-Sleep -Milliseconds 1200
}

$w = $r.Right - $r.Left
$hh = $r.Bottom - $r.Top
Write-Output "Window: $w x $hh at $($r.Left),$($r.Top) pid=$($proc.Id)"

$bmp = [System.Drawing.Bitmap]::new($w, $hh)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
$ok = [Win32]::PrintWindow($h, $hdc, 2)
$g.ReleaseHdc($hdc)
$g.Dispose()
if (-not $ok) {
    Write-Output "PrintWindow failed, falling back to screen capture"
    $g2 = [System.Drawing.Graphics]::FromImage($bmp)
    $g2.CopyFromScreen($r.Left, $r.Top, 0, 0, $bmp.Size)
    $g2.Dispose()
}
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
Write-Output "Saved $Out"
