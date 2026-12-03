# 截取 winit 窗口的截图（只读操作：不改动任何资源）。
#
# 用法：.\tools\screenshot.ps1 -Title "GA — ADV 界面" -Out "target\shot.png"
#
# 为什么要用 Win32：
#   winit 的窗口没有标题栏句柄之外的接口，PowerShell 只能通过 FindWindow
#   + PrintWindow/BitBlt 拿像素。wgpu 走的是 DXGI 交换链，
#   PrintWindow 常常返回全黑，所以这里准备了两条路：
#     1. PrintWindow (PW_RENDERFULLCONTENT)  —— 窗口被遮挡也行
#     2. 把窗口前置后 BitBlt 屏幕区域       —— 实在不行就抓屏
#   哪条拿到非全黑图就用哪条。

param(
    [Parameter(Mandatory = $true)][string]$Title,
    [Parameter(Mandatory = $true)][string]$Out
)

$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing

# ⚠️ 必须最先执行：之后所有尺寸才是物理像素。
# 理由见下面 `WinCap::SetProcessDpiAwarenessContext` 的注释（这一条曾经
# 让「正文不显示」的假象骗了整整一轮排查）。
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class DpiBoot {
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
    [DllImport("user32.dll")]
    public static extern IntPtr GetDC(IntPtr h);
    [DllImport("gdi32.dll")]
    public static extern int GetDeviceCaps(IntPtr dc, int index);
}
'@
$dpiOk = [DpiBoot]::SetProcessDpiAwarenessContext([IntPtr](-4))
$savedDc = [DpiBoot]::GetDC([IntPtr]::Zero)
$dpi = [DpiBoot]::GetDeviceCaps($savedDc, 88)   # LOGPIXELSX
Write-Host "DPI awareness: $dpiOk, LOGPIXELSX=$dpi$(if ($dpi -ne 96) { "（$(100*$dpi/96)%，截图必须是物理像素）" })"

Add-Type @'
using System;
using System.Runtime.InteropServices;

public class WinCap {
    // ⚠️ 必须在**任何**取尺寸的调用之前执行，否则整套坐标都是错的。
    //
    // # 为什么这是硬性要求（踩过的坑）
    //
    // PowerShell 默认是 **DPI-unaware** 的。在 125% 缩放的机器上（本机 DPI=120），
    // 一个物理 800×600 的客户区，`GetClientRect` 会返回**逻辑** 640×480，
    // 而 `PrintWindow` 渲染的是**物理** 800×600 的像素。
    //
    // 后果：脚本按 640×480 建 Bitmap，PrintWindow 只能画进左上那块，
    // **右下 160×120 被直接裁掉**。而 ADV 的正文区正好在 y=384~452、x=144~431
    // —— 于是「文字没显示」这个假象骗了整整一轮排查（去查了上传、混合、
    // sRGB、预乘 alpha，全是错的方向，真正的 bug 是截图裁掉了）。
    //
    // -4 = DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr value);

    [DllImport("user32.dll")]
    public static extern IntPtr GetDC(IntPtr h);

    [DllImport("gdi32.dll")]
    public static extern int GetDeviceCaps(IntPtr dc, int index);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindow(string cls, string title);

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr h, out RECT r);

    // 客户区（去掉标题栏与边框）—— 截图必须按这个裁，否则坐标全偏
    [DllImport("user32.dll")]
    public static extern bool GetClientRect(IntPtr h, out RECT r);

    [DllImport("user32.dll")]
    public static extern bool ClientToScreen(IntPtr h, ref POINT p);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr h);

    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr h, int cmd);

    [DllImport("user32.dll")]
    public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);

    [DllImport("user32.dll")]
    public static extern bool IsWindow(IntPtr h);

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    public struct POINT { public int X, Y; }
}
'@

# 标题含全角字符/括号，FindWindow 需要精确匹配，所以先枚举再比对
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public class WinEnum {
    delegate bool EnumProc(IntPtr h, IntPtr p);

    [DllImport("user32.dll")]
    static extern bool EnumWindows(EnumProc cb, IntPtr p);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);

    [DllImport("user32.dll")]
    static extern bool IsWindowVisible(IntPtr h);

    public static List<string> Titles() {
        var list = new List<string>();
        EnumWindows((h, p) => {
            if (!IsWindowVisible(h)) return true;
            var sb = new StringBuilder(512);
            GetWindowTextW(h, sb, 512);
            if (sb.Length > 0) list.Add(h.ToInt64() + "|" + sb.ToString());
            return true;
        }, IntPtr.Zero);
        return list;
    }
}
'@

$handle = [IntPtr]::Zero
foreach ($row in [WinEnum]::Titles()) {
    $parts = $row.Split('|', 2)
    if ($parts[1].Contains($Title)) {
        $handle = [IntPtr][long]$parts[0]
        Write-Host "找到窗口: $($parts[1]) (hwnd=$($parts[0]))"
        break
    }
}
if ($handle -eq [IntPtr]::Zero) {
    throw "找不到标题含 '$Title' 的可见窗口"
}

$rect = New-Object WinCap+RECT
[void][WinCap]::GetWindowRect($handle, [ref]$rect)
$w = $rect.Right - $rect.Left
$h = $rect.Bottom - $rect.Top
Write-Host "窗口区域: $w x $h @ ($($rect.Left),$($rect.Top))"

$bmp = New-Object System.Drawing.Bitmap $w, $h
$gfx = [System.Drawing.Graphics]::FromImage($bmp)

# 客户区尺寸（去掉标题栏/边框）：裁剪要用，先取出来
$crect = New-Object WinCap+RECT
[void][WinCap]::GetClientRect($handle, [ref]$crect)
$origin = New-Object WinCap+POINT
[void][WinCap]::ClientToScreen($handle, [ref]$origin)

# --- 路径 1：PrintWindow（窗口被遮挡也能拿到）---
$hdc = $gfx.GetHdc()
# 0x2 = PW_RENDERFULLCONTENT，D3D/wgpu 交换链需要它
$ok = [WinCap]::PrintWindow($handle, $hdc, 2)
$gfx.ReleaseHdc($hdc)

function Test-Blank($b) {
    # 每 16 像素采一个点，全一样就当空白
    $first = $b.GetPixel(0, 0).ToArgb()
    for ($y = 0; $y -lt $b.Height; $y += 16) {
        for ($x = 0; $x -lt $b.Width; $x += 16) {
            if ($b.GetPixel($x, $y).ToArgb() -ne $first) { return $false }
        }
    }
    return $true
}

$blank1 = Test-Blank $bmp
Write-Host "PrintWindow: ok=$ok blank=$blank1"

if ($blank1) {
    # --- 路径 2：前置窗口后抓屏 ---
    Write-Host "PrintWindow 拿到空白，改抓屏…"
    [void][WinCap]::ShowWindow($handle, 5)   # SW_SHOW
    [void][WinCap]::SetForegroundWindow($handle)
    Start-Sleep -Milliseconds 700

    [void][WinCap]::GetWindowRect($handle, [ref]$rect)
    $w = $rect.Right - $rect.Left
    $h = $rect.Bottom - $rect.Top
    $bmp2 = New-Object System.Drawing.Bitmap $w, $h
    $g2 = [System.Drawing.Graphics]::FromImage($bmp2)
    $g2.CopyFromScreen($rect.Left, $rect.Top, 0, 0, (New-Object System.Drawing.Size $w, $h))
    $g2.Dispose()
    $bmp.Dispose()
    $gfx.Dispose()
    $bmp = $bmp2
    Write-Host "抓屏: $w x $h blank=$(Test-Blank $bmp)"
}

$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)

# --- 另存一份「纯客户区」版本 ---
# 为什么不能直接用 GetClientRect + ClientToScreen：
#   Win10/11 的 DWM 有一圈**不可见的缩放边框**，GetWindowRect 把它算进去了，
#   而 PrintWindow 渲染的是**可见框**。两者差 2~7 px，直接用 API 的偏移
#   裁出来会整体错位（实测 API 说 (7,31)，实际是 (9,38)）。
#
# 所以改成在像素里**实测**。锚点用清屏色 `(13,13,18)`：
#   rt-gfx::end_frame 每帧用 Clear(0.05,0.05,0.07) 清屏，而屏幕四角没有任何
#   窗口覆盖，所以客户区首行/首列一定有这个颜色；标题栏和边框绝不会有。
#   先找「第一条含大量清屏色的行」= 客户区顶，再在该行找第一个清屏色像素 = 客户区左。
# 这样不受窗口是否聚焦、标题栏配色、DWM 边框宽度影响。
$cw = $crect.Right - $crect.Left
$ch = $crect.Bottom - $crect.Top

$clearColor = [System.Drawing.Color]::FromArgb(13, 13, 18)
function IsClearColor($p, $tol = 4) {
    return ([math]::Abs($p.R - $clearColor.R) -le $tol) -and
           ([math]::Abs($p.G - $clearColor.G) -le $tol) -and
           ([math]::Abs($p.B - $clearColor.B) -le $tol)
}

$offY = -1
for ($y = 0; $y -lt $bmp.Height; $y++) {
    $hits = 0
    for ($x = 0; $x -lt $bmp.Width; $x += 4) {
        if (IsClearColor $bmp.GetPixel($x, $y)) { $hits++ }
        if ($hits -ge 4) { break }
    }
    if ($hits -ge 4) { $offY = $y; break }
}

$offX = -1
if ($offY -ge 0) {
    for ($x = 0; $x -lt $bmp.Width; $x++) {
        if (IsClearColor $bmp.GetPixel($x, $offY)) { $offX = $x; break }
    }
}

if ($offX -lt 0 -or $offY -lt 0) {
    # 兜底：退回 API 值（可能偏几像素）
    $offX = $origin.X - $rect.Left
    $offY = $origin.Y - $rect.Top
    Write-Host "清屏色锚点没找到，退回 API 偏移" -ForegroundColor Yellow
}

Write-Host "实测客户区原点: ($offX, $offY)（API 给出 $($origin.X - $rect.Left), $($origin.Y - $rect.Top)）"

$clientOut = [System.IO.Path]::ChangeExtension($Out, '.client.png')
$client = New-Object System.Drawing.Bitmap $cw, $ch
$cg = [System.Drawing.Graphics]::FromImage($client)
$cg.DrawImage($bmp, (New-Object System.Drawing.Rectangle 0, 0, $cw, $ch),
    (New-Object System.Drawing.Rectangle $offX, $offY, $cw, $ch),
    [System.Drawing.GraphicsUnit]::Pixel)
$cg.Dispose()
$client.Save($clientOut, [System.Drawing.Imaging.ImageFormat]::Png)
$client.Dispose()

Write-Host "已保存: $Out"
Write-Host "已保存（纯客户区）: $clientOut  ($cw x $ch)"

$bmp.Dispose()
$gfx.Dispose()
