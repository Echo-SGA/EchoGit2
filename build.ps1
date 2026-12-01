$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path

$csc = "C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
if (-not (Test-Path $csc)) { $csc = "C:\Windows\Microsoft.NET\Framework\v4.0.30319\csc.exe" }
if (-not (Test-Path $csc)) {
    $found = Get-ChildItem "C:\Windows\Microsoft.NET" -Recurse -Filter csc.exe -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1
    if ($found) { $csc = $found.FullName }
}
if (-not (Test-Path $csc)) { throw "Could not find csc.exe (.NET Framework 4.x is required)." }

$outDir = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$sources = @(Get-ChildItem (Join-Path $root "src\*.cs") | ForEach-Object { $_.FullName })
if ($sources.Count -eq 0) { throw "No source files found in src\" }

$icon = Join-Path $root "assets\EchoGit.ico"
$manifest = Join-Path $root "src\app.manifest"

# The source icon is a single 256x256 frame. Build a proper multi-size icon so
# the title bar, taskbar and Explorer get crisp small sizes. The source file is
# never modified.
function New-MultiSizeIcon([string]$Source, [string]$Target) {
    Add-Type -AssemblyName System.Drawing
    $src = New-Object System.Drawing.Icon($Source)
    $srcBmp = $src.ToBitmap()
    $sizes = @(16, 24, 32, 48, 64, 128, 256)
    $images = New-Object System.Collections.ArrayList
    foreach ($sz in $sizes) {
        $bmp = New-Object System.Drawing.Bitmap($sz, $sz, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
        $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
        $g.Clear([System.Drawing.Color]::Transparent)
        $g.DrawImage($srcBmp, 0, 0, $sz, $sz)
        $g.Dispose()
        $ms = New-Object System.IO.MemoryStream
        $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        [void]$images.Add($ms.ToArray())
        $ms.Dispose()
    }
    $srcBmp.Dispose()
    $src.Dispose()

    $out = New-Object System.IO.MemoryStream
    $bw = New-Object System.IO.BinaryWriter($out)
    $bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]$sizes.Count)
    $offset = 6 + 16 * $sizes.Count
    for ($i = 0; $i -lt $sizes.Count; $i++) {
        $sz = $sizes[$i]
        $bytes = $images[$i]
        $dim = if ($sz -ge 256) { 0 } else { $sz }
        $bw.Write([Byte]$dim); $bw.Write([Byte]$dim)
        $bw.Write([Byte]0); $bw.Write([Byte]0)
        $bw.Write([UInt16]1); $bw.Write([UInt16]32)
        $bw.Write([UInt32]$bytes.Length); $bw.Write([UInt32]$offset)
        $offset += $bytes.Length
    }
    foreach ($bytes in $images) { $bw.Write($bytes) }
    $bw.Flush()
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Target) | Out-Null
    [System.IO.File]::WriteAllBytes($Target, $out.ToArray())
    $bw.Dispose()
    $out.Dispose()
}

$iconForBuild = $icon
if (Test-Path $icon) {
    try {
        $generated = Join-Path $root "obj\app.ico"
        New-MultiSizeIcon $icon $generated
        $iconForBuild = $generated
    }
    catch {
        Write-Host "Icon resize skipped: $($_.Exception.Message)" -ForegroundColor Yellow
    }
}

$cscArgs = @(
    "/nologo",
    "/target:winexe",
    "/optimize+",
    "/platform:anycpu",
    "/utf8output",
    "/codepage:65001",
    "/win32manifest:$manifest",
    "/out:$(Join-Path $outDir 'EchoGit2.exe')",
    "/reference:System.dll",
    "/reference:System.Core.dll",
    "/reference:System.Drawing.dll",
    "/reference:System.Windows.Forms.dll"
)
if (Test-Path $iconForBuild) { $cscArgs += "/win32icon:$iconForBuild" }
$cscArgs += $sources

Write-Host "Compiling with $csc ..."
& $csc $cscArgs
if ($LASTEXITCODE -ne 0) { throw "Build failed with exit code $LASTEXITCODE" }

$exe = Join-Path $outDir "EchoGit2.exe"
$size = [math]::Round((Get-Item $exe).Length / 1KB, 0)
Write-Host ""
Write-Host "Built: $exe  ($size KB)" -ForegroundColor Green
