# 把窗口强制改成指定客户区尺寸后截图（只读操作，不改仓库文件）。
#
# 用法：.\tools\shot_resized.ps1 -Title "GA — " -ClientW 1920 -ClientH 1080 -Out xxx.png
#
# # 为什么绕这一圈
#
# 全屏（Borderless）下 DXGI flip 交换链的内容在 Windows 上抓不到：
# `CopyFromScreen` / `PrintWindow(0|2)` / `BitBlt(windowDC)` 四种方式
# 实测拿到的是同一块与游戏无关的合成伪影（见 tools/probe_capture.ps1）。
#
# 但**窗口模式**能抓到真画面。于是要验证「非 640×480 表面下画面怎么摆」，
# 就把窗口的客户区直接改成目标尺寸（例如 1920×1080），
# 这样走的是同一条 `Renderer::resize` → `ViewTransform::letterbox` 路径，
# 渲染结果与全屏时**逐像素同一个函数算出来的**，只是少了「无边框」这层壳。

param(
    [Parameter(Mandatory = $true)][string]$Title,
    [Parameter(Mandatory = $true)][int]$ClientW,
    [Parameter(Mandatory = $true)][int]$ClientH,
    [Parameter(Mandatory = $true)][string]$Out,
    [int]$WaitMs = 1500
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Collections.Generic;

public class ResizeShot {
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool AdjustWindowRectEx(ref RECT r, uint style, bool menu, uint exStyle);
    [DllImport("user32.dll")] public static extern uint GetWindowLongW(IntPtr h, int idx);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr p);
    public delegate bool EnumProc(IntPtr h, IntPtr p);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }

    public static IntPtr Find(string title) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h,p) => {
            if (!IsWindowVisible(h)) return true;
            var sb = new StringBuilder(512);
            GetWindowTextW(h, sb, 512);
            if (sb.ToString().Contains(title)) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
'@

[void][ResizeShot]::SetProcessDpiAwarenessContext([IntPtr](-4))
$h = [ResizeShot]::Find($Title)
if ($h -eq [IntPtr]::Zero) { throw "找不到窗口 '$Title'" }

# 先算「客户区 = WxH」需要的整窗尺寸（含边框标题栏）
$style = [ResizeShot]::GetWindowLongW($h, -16)          # GWL_STYLE
$exStyle = [ResizeShot]::GetWindowLongW($h, -20)        # GWL_EXSTYLE
$r = New-Object ResizeShot+RECT
$r.Left = 0; $r.Top = 0; $r.Right = $ClientW; $r.Bottom = $ClientH
[void][ResizeShot]::AdjustWindowRectEx([ref]$r, $style, $false, $exStyle)
$winW = $r.Right - $r.Left
$winH = $r.Bottom - $r.Top
Write-Host "目标客户区 ${ClientW}x${ClientH} → 整窗 ${winW}x${winH}"

# SWP_NOMOVE(0x2) | SWP_NOZORDER(0x4) | SWP_NOACTIVATE(0x10)
[void][ResizeShot]::SetWindowPos($h, [IntPtr]::Zero, 0, 0, $winW, $winH, 0x16)
[void][ResizeShot]::SetForegroundWindow($h)
Start-Sleep -Milliseconds $WaitMs

$cr = New-Object ResizeShot+RECT
[void][ResizeShot]::GetClientRect($h, [ref]$cr)
$cw = $cr.Right - $cr.Left
$ch = $cr.Bottom - $cr.Top
Write-Host "实际客户区: ${cw} x ${ch}"
if ($cw -ne $ClientW -or $ch -ne $ClientH) {
    Write-Host "⚠ 客户区没到位（可能被屏幕边界夹住），按实际的 ${cw}x${ch} 继续"
}

# # 必须先抓整窗、再裁客户区
#
# `PrintWindow` 画的是**整个窗口**（含标题栏与边框），但它按你给的位图
# 尺寸去画 —— 直接给客户区大小会得到「画面被左上对齐、右下被裁」的图，
# 拿去量黑边就会得到完全错误的数字（实测 1920x1080 量出 1681 宽，真值 1440）。
# 所以：位图 = 整窗尺寸，画完再按「客户区在窗口里的偏移」裁出来。
$wr = New-Object ResizeShot+RECT
[void][ResizeShot]::GetWindowRect($h, [ref]$wr)
$ww = $wr.Right - $wr.Left
$wh = $wr.Bottom - $wr.Top
Write-Host "整窗尺寸: ${ww} x ${wh}"

$full = New-Object System.Drawing.Bitmap $ww, $wh
$g = [System.Drawing.Graphics]::FromImage($full)
$dc = $g.GetHdc()
$ok = [ResizeShot]::PrintWindow($h, $dc, 2)
$g.ReleaseHdc($dc)
$g.Dispose()
Write-Host "PrintWindow: ok=$ok"

# 客户区左上角在整窗坐标里的位置（非客户区宽度 = (整窗宽 - 客户宽)/2 只对左右对称成立，
# 所以直接用 WindowRect 与 ClientRect 的尺寸差反推上下左右：先取「整窗-客户」的差值，
# 左边框 = (ww - cw) / 2（左右对称），标题栏高度 = wh - ch - 底边框(≈左边框)）
$borderX = [int](($ww - $cw) / 2)
$borderY = $wh - $ch - $borderX
if ($borderY -lt 0) { $borderY = 0 }
Write-Host "边框推断: 左右各 $borderX px, 上 $borderY px"

$bmp = New-Object System.Drawing.Bitmap $cw, $ch
$g2 = [System.Drawing.Graphics]::FromImage($bmp)
$dstRect = New-Object System.Drawing.Rectangle 0, 0, $cw, $ch
$srcRect = New-Object System.Drawing.Rectangle $borderX, $borderY, $cw, $ch
$g2.DrawImage($full, $dstRect, $srcRect, [System.Drawing.GraphicsUnit]::Pixel)
$g2.Dispose()
$full.Dispose()

$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
Write-Host "已保存: $Out ($($bmp.Width) x $($bmp.Height))"

# ---- 量画面矩形：扫描中线上的第一列/最后一列非背景像素 ----
# 期望：width = 4/3 * height，左右黑边相等
$midY = [int]($ch / 2)
$left = -1; $right = -1
for ($x = 0; $x -lt $cw; $x++) {
    $p = $bmp.GetPixel($x, $midY)
    if ($p.R -gt 24 -or $p.G -gt 24 -or $p.B -gt 24) {
        if ($left -lt 0) { $left = $x }
        $right = $x
    }
}
$midX = [int]($cw / 2)
$top = -1; $bottom = -1
for ($y = 0; $y -lt $ch; $y++) {
    $p = $bmp.GetPixel($midX, $y)
    if ($p.R -gt 24 -or $p.G -gt 24 -or $p.B -gt 24) {
        if ($top -lt 0) { $top = $y }
        $bottom = $y
    }
}
$w = $right - $left + 1
$hh = $bottom - $top + 1
Write-Host "画面矩形: x=$left..$right (w=$w)  y=$top..$bottom (h=$hh)"
Write-Host "黑边: 左 $left px, 右 $($cw - 1 - $right) px, 上 $top px, 下 $($ch - 1 - $bottom) px"
Write-Host ("期望 4:3 → 宽度应为 {0:N1}，实测 {1}；左右黑边应各 {2:N1}，实测 {3} / {4}" -f `
    ($hh * 4 / 3), $w, (($cw - $hh * 4 / 3) / 2), $left, ($cw - 1 - $right))
Write-Host ("画面宽高比 = {0:N4}（4:3 = 1.3333）" -f ($w / $hh))

$bmp.Dispose()
