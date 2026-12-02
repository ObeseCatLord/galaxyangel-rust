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

Add-Type @'
using System;
using System.Runtime.InteropServices;

public class WinCap {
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
# 上面那张含标题栏，坐标会整体偏移，做像素核对时容易误判。
# 这里用 GetClientRect + ClientToScreen 精确算出客户区，裁出来。
$crect = New-Object WinCap+RECT
[void][WinCap]::GetClientRect($handle, [ref]$crect)
$origin = New-Object WinCap+POINT
[void][WinCap]::ClientToScreen($handle, [ref]$origin)

$cw = $crect.Right - $crect.Left
$ch = $crect.Bottom - $crect.Top
$clientOut = [System.IO.Path]::ChangeExtension($Out, '.client.png')
$client = New-Object System.Drawing.Bitmap $cw, $ch
$cg = [System.Drawing.Graphics]::FromImage($client)
$cg.DrawImage($bmp, (New-Object System.Drawing.Rectangle 0, 0, $cw, $ch),
    (New-Object System.Drawing.Rectangle ($origin.X - $rect.Left), ($origin.Y - $rect.Top), $cw, $ch),
    [System.Drawing.GraphicsUnit]::Pixel)
$cg.Dispose()
$client.Save($clientOut, [System.Drawing.Imaging.ImageFormat]::Png)
$client.Dispose()

Write-Host "已保存: $Out"
Write-Host "已保存（纯客户区）: $clientOut  ($cw x $ch)"
Write-Host "客户区在含框截图里的偏移: ($($origin.X - $rect.Left), $($origin.Y - $rect.Top))"

$bmp.Dispose()
$gfx.Dispose()
