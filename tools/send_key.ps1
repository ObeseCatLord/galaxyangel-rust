# 给指定窗口发一次按键（默认 F11），用来验证运行期全屏切换。
#
# 用法：.\tools\send_key.ps1 -TitleContains "GA" -Vk 0x7A
#
# # 为什么用 EnumWindows 而不是 FindWindow
#
# 窗口标题是 `GA — ptscr00.rat`，中间是 U+2014 EM DASH。`FindWindowW`
# 要求整串精确匹配，从 PowerShell 传这个字符时很容易在编码层丢字节，
# 实测拿到 hwnd=0（静默失败，看起来像"窗口不存在"）。
# 按前缀枚举再自己比对就绕过了这个问题。

param(
    [Parameter(Mandatory = $true)][string]$TitleContains,
    [int]$Vk = 0x7A,          # F11
    [int]$HoldMs = 120,
    [int]$SettleMs = 2500
)

$ErrorActionPreference = 'Stop'

Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Collections.Generic;

public class KeySender {
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr p);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    public delegate bool EnumProc(IntPtr h, IntPtr p);

    public static IntPtr FindContains(string needle) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, p) => {
            if (!IsWindowVisible(h)) return true;
            var sb = new StringBuilder(512);
            GetWindowTextW(h, sb, 512);
            if (sb.ToString().Contains(needle)) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
'@

[void][KeySender]::SetProcessDpiAwarenessContext([IntPtr](-4))
$h = [KeySender]::FindContains($TitleContains)
if ($h -eq [IntPtr]::Zero) { throw "找不到标题含 '$TitleContains' 的可见窗口" }
Write-Host "目标窗口 hwnd=$($h.ToInt64())"

[void][KeySender]::SetForegroundWindow($h)
Start-Sleep -Milliseconds 700

# 0 = KEYEVENTF_KEYUP 缺省（按下），2 = KEYEVENTF_KEYUP
[KeySender]::keybd_event([byte]$Vk, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds $HoldMs
[KeySender]::keybd_event([byte]$Vk, 0, 2, [UIntPtr]::Zero)
Write-Host "已发送 VK=0x$('{0:X2}' -f $Vk)"

Start-Sleep -Milliseconds $SettleMs
