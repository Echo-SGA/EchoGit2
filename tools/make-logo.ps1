# Generates the size-specific copies of the app logo used by the UI.
#
# The source (echo.png) is only 256 px and is very detailed; letting the GPU
# minify it straight to 28/38/56 px produces heavy aliasing that reads as a
# "low resolution" smudge. These copies are pre-downscaled and lightly
# sharpened so each one is crisp at its display size.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$source = Join-Path $root 'assets\echo.png'

function Resize-Logo([string]$srcPath, [int]$sz, [string]$outPath, [double]$amount) {
    $src = [System.Drawing.Bitmap]::FromFile($srcPath)
    $small = [System.Drawing.Bitmap]::new($sz, $sz)
    $g = [System.Drawing.Graphics]::FromImage($small)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.DrawImage($src, 0, 0, $sz, $sz)
    $g.Dispose()
    $src.Dispose()

    $kernel = @(@(1, 2, 1), @(2, 4, 2), @(1, 2, 1))
    $outBmp = [System.Drawing.Bitmap]::new($sz, $sz)
    for ($y = 0; $y -lt $sz; $y++) {
        for ($x = 0; $x -lt $sz; $x++) {
            $ar = 0; $ag = 0; $ab = 0; $wsum = 0
            for ($ky = -1; $ky -le 1; $ky++) {
                for ($kx = -1; $kx -le 1; $kx++) {
                    $px = [Math]::Min([Math]::Max($x + $kx, 0), $sz - 1)
                    $py = [Math]::Min([Math]::Max($y + $ky, 0), $sz - 1)
                    $c = $small.GetPixel($px, $py)
                    $w = $kernel[$ky + 1][$kx + 1]
                    $ar += $c.R * $w; $ag += $c.G * $w; $ab += $c.B * $w; $wsum += $w
                }
            }
            $br = [int][Math]::Round($ar / $wsum)
            $bg = [int][Math]::Round($ag / $wsum)
            $bb = [int][Math]::Round($ab / $wsum)
            $o = $small.GetPixel($x, $y)
            $nr = [int][Math]::Min(255, [Math]::Max(0, $o.R + $amount * ($o.R - $br)))
            $ng = [int][Math]::Min(255, [Math]::Max(0, $o.G + $amount * ($o.G - $bg)))
            $nb = [int][Math]::Min(255, [Math]::Max(0, $o.B + $amount * ($o.B - $bb)))
            $outBmp.SetPixel($x, $y, [System.Drawing.Color]::FromArgb(255, $nr, $ng, $nb))
        }
    }
    $small.Dispose()
    $outBmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
    $outBmp.Dispose()
}

$sizes = @{ 28 = 0.7; 38 = 0.6; 56 = 0.5; 76 = 0.45; 112 = 0.4 }
foreach ($sz in $sizes.Keys) {
    Resize-Logo $source $sz (Join-Path $root "assets\echo-$sz.png") $sizes[$sz]
    Write-Host "wrote assets\echo-$sz.png"
}
