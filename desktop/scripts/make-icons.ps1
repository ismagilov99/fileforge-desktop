$ErrorActionPreference = 'Stop'
$desk = Split-Path $PSScriptRoot -Parent
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Force -Path "$desk\app\icons" | Out-Null

function Draw-Logo([int]$size, [string]$path) {
$bmp = New-Object System.Drawing.Bitmap($size, $size)
try {
$g = [System.Drawing.Graphics]::FromImage($bmp)
try {
$g.SmoothingMode = 'AntiAlias'
$s = $size / 64.0
$rect = New-Object System.Drawing.RectangleF(0, 0, $size, $size)
$gp = New-Object System.Drawing.Drawing2D.GraphicsPath
try {
$r = 15 * $s
$gp.AddArc(0, 0, 2*$r, 2*$r, 180, 90)
$gp.AddArc($size-2*$r, 0, 2*$r, 2*$r, 270, 90)
$gp.AddArc($size-2*$r, $size-2*$r, 2*$r, 2*$r, 0, 90)
$gp.AddArc(0, $size-2*$r, 2*$r, 2*$r, 90, 90)
$gp.CloseFigure()
$bg = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect, [System.Drawing.Color]::FromArgb(23,41,63), [System.Drawing.Color]::FromArgb(9,20,37), 45)
try { $g.FillPath($bg, $gp) } finally { $bg.Dispose() }
} finally { $gp.Dispose() }
foreach ($orb in @(@(-20,[System.Drawing.Color]::FromArgb(87,202,236)), @(24,[System.Drawing.Color]::FromArgb(239,196,102)))) {
$st = $g.Save()
try {
$g.TranslateTransform(32*$s, 33*$s)
$g.RotateTransform($orb[0])
$pen = New-Object System.Drawing.Pen($orb[1], [single](2.6*$s))
try { $g.DrawEllipse($pen, [single](-26*$s), [single](-10*$s), [single](52*$s), [single](20*$s)) } finally { $pen.Dispose() }
} finally { $g.Restore($st) }
}
$pts = @( @(23,13),@(44,13),@(44,20.5),@(31.5,20.5),@(31.5,28),@(42,28),@(42,35.5),@(31.5,35.5),@(31.5,51),@(23,51) ) |
ForEach-Object { New-Object System.Drawing.PointF([single]($_[0]*$s), [single]($_[1]*$s)) }
$fg = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect, [System.Drawing.Color]::FromArgb(244,250,255), [System.Drawing.Color]::FromArgb(147,188,216), 90)
try { $g.FillPolygon($fg, $pts) } finally { $fg.Dispose() }
$hi = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(140,255,255,255))
try { $g.FillRectangle($hi, [single](23*$s), [single](13*$s), [single](21*$s), [single](2*$s)) } finally { $hi.Dispose() }
$n1 = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(87,202,236))
$n2 = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(239,196,102))
try {
$g.FillEllipse($n1, [single](6.4*$s), [single](24.4*$s), [single](5.2*$s), [single](5.2*$s))
$g.FillEllipse($n2, [single](52.4*$s), [single](38.4*$s), [single](5.2*$s), [single](5.2*$s))
} finally { $n1.Dispose(); $n2.Dispose() }
} finally { $g.Dispose() }
$bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
} finally { $bmp.Dispose() }
}

foreach ($sz in @(32,128,256,512)) { Draw-Logo $sz "$desk\app\icons\$sz`x$sz.png" }
Copy-Item "$desk\app\icons\256x256.png" "$desk\app\icons\128x128@2x.png" -Force
Draw-Logo 16 "$desk\app\icons\16.png"
Draw-Logo 48 "$desk\app\icons\48.png"

$sizes = @(16,32,48,256)
$icoSources = @(
"$desk\app\icons\16.png",
"$desk\app\icons\32x32.png",
"$desk\app\icons\48.png",
"$desk\app\icons\256x256.png"
)
$blobs = @()
for ($i = 0; $i -lt $icoSources.Count; $i++) {
if (-not (Test-Path -LiteralPath $icoSources[$i])) { throw "ICO source missing: $($icoSources[$i])" }
$image = [System.Drawing.Image]::FromFile($icoSources[$i])
try {
if ($image.Width -ne $sizes[$i] -or $image.Height -ne $sizes[$i]) {
throw "Wrong icon dimensions: $($icoSources[$i])"
}
} finally { $image.Dispose() }
$blobs += ,([System.IO.File]::ReadAllBytes($icoSources[$i]))
}
$ms = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter($ms)
try {
$bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
$w = if ($sizes[$i] -ge 256) { 0 } else { $sizes[$i] }
$bw.Write([Byte]$w); $bw.Write([Byte]$w); $bw.Write([Byte]0); $bw.Write([Byte]0)
$bw.Write([UInt16]1); $bw.Write([UInt16]32)
$bw.Write([UInt32]$blobs[$i].Length); $bw.Write([UInt32]$offset)
$offset += $blobs[$i].Length
}
foreach ($blob in $blobs) { $bw.Write($blob) }
$bw.Flush()
[System.IO.File]::WriteAllBytes("$desk\app\icons\icon.ico", $ms.ToArray())
} finally { $bw.Dispose(); $ms.Dispose() }
Remove-Item "$desk\app\icons\16.png", "$desk\app\icons\48.png" -Force
Write-Host 'icons OK: 32/128/128@2x/256/512 PNG + ICO (16/32/48/256)' -ForegroundColor Green