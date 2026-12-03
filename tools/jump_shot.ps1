# 给窗口发按键 + 截图，用来验收「标题菜单按下去真的换了场景」。
#
# 用法：
#   # 标题画面原样
#   .\tools\jump_shot.ps1 -Match "ptscr00" -Out target\step0.png -Shot
#   # 下移 2 次（选到「设置」）再回车 → 应出现 poscr01.rat 的设置界面
#   .\tools\jump_shot.ps1 -Match "ptscr00" -Out target\step1.png -Downs 2 -Confirm -Shot
#   # 下移 4 次（选到「退出」）再回车 → 应出现 pdscr00.rat 的退出确认框
#   .\tools\jump_shot.ps1 -Match "ptscr00" -Out target\step2.png -Downs 4 -Confirm -Shot
#
# # 与 tools/screenshot.ps1 的关系
#
# 那个只截图，这个**还要按键**，并且解决了它的一个坑：本机是 120 DPI（125%），
# PowerShell 默认 DPI-unaware，于是 GetWindowRect/GetClientRect 给的是被系统
# 虚拟化过的**逻辑**像素（640x480），而 PrintWindow 渲染的是**物理**像素
# （800x600）。用逻辑坐标裁物理位图，画面会整体放大、右下被切掉。
# 这里先 SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2)，
# 两边就都是物理像素了。实测窗口 818x647、客户区 800x600、裁剪原点 (9,38)。
#
# 两个脚本都没改的原因：screenshot.ps1 被 docs 和别的验收流程引用，
# 改它要连带验证一堆不相干的截图；这里另起一个只做本次需要的事。
param(
    [Parameter(Mandatory=$true)][string]$Match,
    [Parameter(Mandatory=$true)][string]$Out,
    [int]$Downs = 0,
    [switch]$Confirm,
    [int]$SettleMs = 1200,
    [switch]$Shot
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public class Cap3 {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
    // 让本进程 DPI 感知：否则 GetWindowRect/GetClientRect 返回的是
    // 被系统按缩放比虚拟化过的**逻辑**像素，而 PrintWindow 渲染的是**物理**像素，
    // 两者差 1.25 倍（本机 120 DPI），裁出来就会整体放大、右下被切掉。
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X,Y; }
    public static IntPtr Found = IntPtr.Zero;
    public static string Want = "";
    public static List<string> Titles = new List<string>();
    public static bool Cb(IntPtr h, IntPtr l) {
        var sb = new StringBuilder(512);
        GetWindowTextW(h, sb, 512);
        string t = sb.ToString();
        if (t.Length > 0) Titles.Add((IsWindowVisible(h)?"V":"H") + "|" + t);
        if (Found == IntPtr.Zero && t.Contains(Want)) Found = h;
        return true;
    }
    public static IntPtr Find(string w) {
        Want = w; Found = IntPtr.Zero; Titles.Clear();
        EnumWindows(Cb, IntPtr.Zero);
        return Found;
    }
}
"@
# DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4
try { [void][Cap3]::SetProcessDpiAwarenessContext([IntPtr](-4)) } catch { }

$h = [Cap3]::Find($Match)
if ($h -eq [IntPtr]::Zero) {
    Write-Host "titles seen:"; [Cap3]::Titles | ForEach-Object { Write-Host "  $_" }
    throw "no window contains: $Match"
}
[void][Cap3]::ShowWindow($h, 5)
[void][Cap3]::ShowWindow($h, 1)
[void][Cap3]::BringWindowToTop($h)
[void][Cap3]::SetForegroundWindow($h)
Start-Sleep -Milliseconds $SettleMs

for ($i=0; $i -lt $Downs; $i++) {
    $lp = [IntPtr](0x01500001)
    [void][Cap3]::PostMessage($h, 0x100, [IntPtr]0x28, $lp)
    Start-Sleep -Milliseconds 80
    [void][Cap3]::PostMessage($h, 0x101, [IntPtr]0x28, [IntPtr](0xC1500001))
    Start-Sleep -Milliseconds 150
}
if ($Confirm) {
    [void][Cap3]::PostMessage($h, 0x100, [IntPtr]0x0D, [IntPtr]1)
    Start-Sleep -Milliseconds 80
    [void][Cap3]::PostMessage($h, 0x101, [IntPtr]0x0D, [IntPtr](0xC0000001))
    Start-Sleep -Milliseconds 1800
}

$wr = New-Object Cap3+RECT
[void][Cap3]::GetWindowRect($h, [ref]$wr)
$ww = $wr.R - $wr.L; $wh = $wr.B - $wr.T
if ($ww -le 0 -or $wh -le 0) { throw "bad window size ${ww}x${wh}" }
$bmp = New-Object System.Drawing.Bitmap $ww, $wh
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
$ok = [Cap3]::PrintWindow($h, $hdc, 2)
$g.ReleaseHdc($hdc); $g.Dispose()

$cr = New-Object Cap3+RECT
[void][Cap3]::GetClientRect($h, [ref]$cr)
$cw = $cr.R - $cr.L; $ch = $cr.B - $cr.T
$org = New-Object Cap3+POINT
[void][Cap3]::ClientToScreen($h, [ref]$org)
$ox = $org.X - $wr.L; $oy = $org.Y - $wr.T
if ($ox -lt 0) { $ox = 0 }
if ($oy -lt 0) { $oy = 0 }
if (($ox + $cw) -gt $ww) { $cw = $ww - $ox }
if (($oy + $ch) -gt $wh) { $ch = $wh - $oy }
if ($cw -le 0 -or $ch -le 0) { throw "bad client ${cw}x${ch}" }

$rect = New-Object System.Drawing.Rectangle $ox, $oy, $cw, $ch
$crop = $bmp.Clone($rect, $bmp.PixelFormat)
$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
if ($Shot) { $crop.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png) }
Write-Host "window ${ww}x${wh} client ${cw}x${ch} at ($ox,$oy) ok=$ok"
Write-Host "OUT=$Out"
if ($Shot) { Write-Host "saved" }
$w = $cw; $ht = $ch
$crop.Dispose(); $bmp.Dispose()
