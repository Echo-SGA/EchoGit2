param(
    [int]$ClickX = -1,
    [int]$ClickY = -1,
    [string]$Out = "W:\EH_EasyGitClient2\desktop.png",
    [int]$WaitMs = 900,
    [int]$PadRight = 420,
    [int]$PadBottom = 420
)

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public struct RECTD { public int Left, Top, Right, Bottom; }
public class WD {
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECTD r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, int dx, int dy, uint d, IntPtr e);
}
"@

$p = Get-Process EchoGit2 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($p -eq $null) { Write-Output "ERROR: EchoGit2 not running"; exit 1 }
$h = $p.MainWindowHandle
[WD]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 400

$r = New-Object RECTD
[WD]::GetWindowRect($h, [ref]$r) | Out-Null

if ($ClickX -ge 0) {
    [WD]::SetCursorPos($r.Left + $ClickX, $r.Top + $ClickY) | Out-Null
    Start-Sleep -Milliseconds 200
    [WD]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 60
    [WD]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds $WaitMs
}

$left = $r.Left
$top = $r.Top
$width = ($r.Right - $r.Left) + $PadRight
$height = ($r.Bottom - $r.Top) + $PadBottom

$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
if ($left + $width -gt $screen.Right) { $width = $screen.Right - $left }
if ($top + $height -gt $screen.Bottom) { $height = $screen.Bottom - $top }

$bmp = [System.Drawing.Bitmap]::new($width, $height)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($left, $top, 0, 0, $bmp.Size)
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose()
$bmp.Dispose()
Write-Output "Captured $width x $height at $left,$top -> $Out"
