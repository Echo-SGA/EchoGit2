Add-Type -AssemblyName System.Drawing

# NOTE: the shipped application icon is the user-supplied file ..\assets\EchoGit.ico,
# which build.ps1 embeds directly and this script must never touch. Its output goes to
# the build scratch folder so it can only ever be a temporary experiment.
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$out = [System.IO.Path]::GetFullPath((Join-Path $here "..\obj\generated-app.ico"))
$protected = [System.IO.Path]::GetFullPath((Join-Path $here "..\assets\EchoGit.ico"))
if ($out -eq $protected) { throw "Refusing to overwrite assets\EchoGit.ico" }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $out) | Out-Null

$sizes = @(16, 24, 32, 48, 64, 128, 256)
$images = New-Object System.Collections.ArrayList

foreach ($s in $sizes) {
    $bmp = [System.Drawing.Bitmap]::new($s, $s, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.Clear([System.Drawing.Color]::Transparent)

    $side = $s - 1
    $rect = [System.Drawing.Rectangle]::new(0, 0, $side, $side)
    $rad = [Math]::Max(2, [int]($s * 0.24))
    $d = $rad * 2
    $path = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $path.AddArc(0, 0, $d, $d, 180, 90)
    $path.AddArc($side - $d, 0, $d, $d, 270, 90)
    $path.AddArc($side - $d, $side - $d, $d, $d, 0, 90)
    $path.AddArc(0, $side - $d, $d, $d, 90, 90)
    $path.CloseFigure()

    $c1 = [System.Drawing.Color]::FromArgb(96, 165, 255)
    $c2 = [System.Drawing.Color]::FromArgb(150, 118, 245)
    $brush = [System.Drawing.Drawing2D.LinearGradientBrush]::new($rect, $c1, $c2, 45.0)
    $g.FillPath($brush, $path)

    $penW = [Math]::Max(1.15, $s * 0.075)
    $pen = [System.Drawing.Pen]::new([System.Drawing.Color]::White, $penW)
    $pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $x1 = $s * 0.365
    $y1 = $s * 0.285
    $y2 = $s * 0.715
    $x2 = $s * 0.695
    $y2b = $s * 0.365
    $g.DrawLine($pen, $x1, $y1, $x1, $y2)
    $g.DrawBezier($pen, $x1, $s * 0.52, $x2, $s * 0.63, $x2, $s * 0.50, $x2, $y2b)

    $dot = [Math]::Max(2.4, $s * 0.165)
    $wb = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::White)
    $g.FillEllipse($wb, $x1 - $dot / 2, $y1 - $dot / 2, $dot, $dot)
    $g.FillEllipse($wb, $x1 - $dot / 2, $y2 - $dot / 2, $dot, $dot)
    $g.FillEllipse($wb, $x2 - $dot / 2, $y2b - $dot / 2, $dot, $dot)

    $ms = [System.IO.MemoryStream]::new()
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    [void]$images.Add($ms.ToArray())

    $ms.Dispose()
    $wb.Dispose()
    $pen.Dispose()
    $brush.Dispose()
    $path.Dispose()
    $g.Dispose()
    $bmp.Dispose()
}

$fs = [System.IO.File]::Create($out)
$bw = [System.IO.BinaryWriter]::new($fs)
$bw.Write([UInt16]0)
$bw.Write([UInt16]1)
$bw.Write([UInt16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $s = $sizes[$i]
    $dim = 0
    if ($s -lt 256) { $dim = $s }
    $bw.Write([Byte]$dim)
    $bw.Write([Byte]$dim)
    $bw.Write([Byte]0)
    $bw.Write([Byte]0)
    $bw.Write([UInt16]1)
    $bw.Write([UInt16]32)
    $bw.Write([UInt32]$images[$i].Length)
    $bw.Write([UInt32]$offset)
    $offset += $images[$i].Length
}
foreach ($img in $images) { $bw.Write($img) }
$bw.Flush()
$bw.Close()
$fs.Close()

Write-Host "Icon written: $out ($((Get-Item $out).Length) bytes)"
