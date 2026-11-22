# 从单张方形 PNG 生成 Tauri 2 需要的图标集合（Windows / Linux 打包够用）
# 用法：pwsh -File .\tools\make-icons.ps1 -Source "D:\dev\oa-icon-set\app-icon-180.png"
param(
  [Parameter(Mandatory = $true)][string]$Source,
  [string]$OutDir = (Join-Path $PSScriptRoot "..\src-tauri\icons")
)

Add-Type -AssemblyName System.Drawing
$OutDir = [System.IO.Path]::GetFullPath($OutDir)
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

function Save-ResizedPng([string]$src, [int]$size, [string]$dst) {
  $img = [System.Drawing.Image]::FromFile($src)
  $bmp = New-Object System.Drawing.Bitmap $size, $size
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
  $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
  $g.Clear([System.Drawing.Color]::Transparent)
  $g.DrawImage($img, 0, 0, $size, $size)
  $g.Dispose()
  $bmp.Save($dst, [System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose(); $img.Dispose()
}

# 1) 常规 PNG（Linux / macOS 兜底与托盘使用）
Save-ResizedPng $Source 32  (Join-Path $OutDir "32x32.png")
Save-ResizedPng $Source 128 (Join-Path $OutDir "128x128.png")
Save-ResizedPng $Source 256 (Join-Path $OutDir "128x128@2x.png")
Save-ResizedPng $Source 512 (Join-Path $OutDir "icon.png")

# 2) Windows .ico（多尺寸，内含 PNG 帧，Vista 以上原生支持）
$frames = @(16, 24, 32, 48, 64, 128, 256)
$pngData = @()
foreach ($s in $frames) {
  $tmp = Join-Path $env:TEMP "icon_frame_$s.png"
  Save-ResizedPng $Source $s $tmp
  $pngData += , [System.IO.File]::ReadAllBytes($tmp)
  Remove-Item -LiteralPath $tmp -Force
}

$icoPath = Join-Path $OutDir "icon.ico"
$ms = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter($ms)
$bw.Write([uint16]0); $bw.Write([uint16]1); $bw.Write([uint16]$frames.Count)
$offset = 6 + 16 * $frames.Count
for ($i = 0; $i -lt $frames.Count; $i++) {
  $s = $frames[$i]
  $dim = if ($s -ge 256) { 0 } else { $s }
  $bw.Write([byte]$dim); $bw.Write([byte]$dim)
  $bw.Write([byte]0); $bw.Write([byte]0)
  $bw.Write([uint16]1); $bw.Write([uint16]32)
  $bw.Write([uint32]$pngData[$i].Length); $bw.Write([uint32]$offset)
  $offset += $pngData[$i].Length
}
foreach ($d in $pngData) { $bw.Write($d) }
$bw.Flush()
[System.IO.File]::WriteAllBytes($icoPath, $ms.ToArray())
$bw.Dispose(); $ms.Dispose()

Get-ChildItem -LiteralPath $OutDir -Filter "*" | Select-Object Name, Length | Format-Table -AutoSize | Out-String
Write-Output "图标已生成到 $OutDir"
