<#
  从一张方图/圆角图生成"圆角更明显"的图标母版，供 npx tauri icon 使用。
  用法：
    pwsh -File .\tools\round-icon.ps1 -Source 'D:\dev\oa-electron\build\icons\icon-1024.png' -Out '.\tools\icon-rounded-1024.png'
  参数：
    -RadiusRatio 圆角半径占边长的比例（默认 0.26，约 iOS 图标观感）
    -MarginRatio 四周留白比例（默认 0.02，避免抗锯齿边缘贴边）
#>
param(
  [Parameter(Mandatory = $true)][string]$Source,
  [Parameter(Mandatory = $true)][string]$Out,
  [double]$RadiusRatio = 0.26,
  [double]$MarginRatio = 0.02
)

Add-Type -AssemblyName System.Drawing
# pwsh 7 里 System.Drawing 是拆分的，编译 C# 帮助类要把 Related 程序集一起引上
$drawingDir = Split-Path ([System.Drawing.Bitmap].Assembly.Location)
$refs = Get-ChildItem $drawingDir -Filter '*.dll' | Where-Object {
  $_.Name -match 'System.Drawing|System.Private.Windows|System.Runtime.dll|System.Runtime.InteropServices.dll'
} | ForEach-Object { $_.FullName }
Add-Type -TypeDefinition @"
using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class RoundIcon {
    public static void Apply(string src, string dst, double radiusRatio, double marginRatio) {
        using (var bmp = new Bitmap(src)) {
            int w = bmp.Width, h = bmp.Height;
            int margin = (int)Math.Round(Math.Min(w, h) * marginRatio);
            int radius = (int)Math.Round(Math.Min(w, h) * radiusRatio);

            using (var mask = new Bitmap(w, h, PixelFormat.Format32bppArgb))
            using (var g = Graphics.FromImage(mask)) {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(Color.Transparent);
                var rect = new Rectangle(margin, margin, w - margin * 2, h - margin * 2);
                using (var path = new GraphicsPath()) {
                    int d = radius * 2;
                    path.AddArc(rect.X, rect.Y, d, d, 180, 90);
                    path.AddArc(rect.Right - d, rect.Y, d, d, 270, 90);
                    path.AddArc(rect.Right - d, rect.Bottom - d, d, d, 0, 90);
                    path.AddArc(rect.X, rect.Bottom - d, d, d, 90, 90);
                    path.CloseFigure();
                    g.FillPath(Brushes.White, path);
                }

                var dataA = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
                var dataB = mask.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
                try {
                    int len = Math.Abs(dataA.Stride) * h;
                    var pa = new byte[len];
                    var pb = new byte[len];
                    Marshal.Copy(dataA.Scan0, pa, 0, len);
                    Marshal.Copy(dataB.Scan0, pb, 0, len);
                    // BGRA 排列：alpha 在每像素第 4 字节，取两者较小的值
                    for (int i = 3; i < len; i += 4) {
                        if (pb[i] < pa[i]) pa[i] = pb[i];
                    }
                    Marshal.Copy(pa, 0, dataA.Scan0, len);
                } finally {
                    bmp.UnlockBits(dataA);
                    mask.UnlockBits(dataB);
                }
            }

            bmp.Save(dst, ImageFormat.Png);
        }
    }
}
"@ -ReferencedAssemblies $refs -ErrorAction Stop

[RoundIcon]::Apply((Resolve-Path $Source).Path, $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out), $RadiusRatio, $MarginRatio)
"已生成圆角母版：$Out"
