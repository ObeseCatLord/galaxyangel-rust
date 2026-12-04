# 给指定窗口批量发同一个键。
#
# 为什么需要它
# ============
# `tools/send_key.ps1` 每次调用都要起一个 PowerShell 进程、枚举窗口、
# 打印两行日志。发 140 次要两分多钟，而且日志会把真正的输出淹掉。
#
# 验证 `\RatShow` 这类「脚本第 195 行才出现」的指令时，必须能连按上百次
# 回车才能推到那一屏 —— 单次发键工具在这个场景下不可用。
#
# 用法
# ====
#   .\tools\send_key_burst.ps1 -TitleContains "GA" -Vk 0x0D -Count 140 -IntervalMs 90
#   .\tools\send_key_burst.ps1 -TitleContains "GA" -Vk 0x0D -Count 60 -IntervalMs 50 -Quiet
#
# 参数
# ====
#   -Vk          虚拟键码。0x0D = 回车，0x1B = Esc，0x41 = 'A'
#   -Count       发多少次
#   -IntervalMs  两次之间等多久。**默认 90ms** —— 打字机效果每字约 30-50ms，
#                600ms 一屏 3 行，间隔太小会让「跳过打字」和「推进」挤在一起，
#                反而推不动。
#   -Quiet       不打印每次的结果，只在最后汇总
#
# # 为什么用 PostMessage 而不是 SendInput / SendKeys
#
# `SendKeys` 要求窗口有前台焦点；我们的截图脚本会让窗口保持在前台，
# 但连续发键时焦点可能被抢。
#
# `PostMessage` 直接把 `WM_KEYDOWN`/`WM_KEYUP` 投进该窗口的消息队列，
# **不需要焦点**，也不移动真实光标。对 winit 这类标准 Win32 窗口有效。

param(
    [Parameter(Mandatory = $true)][string]$TitleContains,
    [int]$Vk = 0x0D,
    [int]$Count = 1,
    [int]$IntervalMs = 90,
    [switch]$Quiet
)

Add-Type -AssemblyName System.Windows.Forms -ErrorAction SilentlyContinue

$sig = @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public class WinBurst {
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr hWnd, StringBuilder text, int count);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);

    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);

    public static IntPtr Find(string contains) {
        IntPtr found = IntPtr.Zero;
        EnumWindows(delegate(IntPtr h, IntPtr p) {
            if (!IsWindowVisible(h)) return true;
            var sb = new StringBuilder(512);
            GetWindowTextW(h, sb, 512);
            string t = sb.ToString();
            if (t.Length > 0 && t.IndexOf(contains, StringComparison.OrdinalIgnoreCase) >= 0) {
                found = h;
                return false;
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    // 一次「按下 + 抬起」。
    //
    // # 为什么用 keybd_event 而不是 PostMessage
    //
    // `PostMessage(WM_KEYDOWN)` 对 winit 这类框架**不一定生效** ——
    // winit 的 Windows 后端走 `PeekMessage` 循环，理论上能收到，
    // 但实测（2026-12，640×480 ADV 窗口）推进不动。
    //
    // `keybd_event` 走的是系统输入队列，等价于真实按键，
    // 是 `tools/send_key.ps1` 已经验证有效的那条路。
    // 代价是它作用于**当前前台窗口**，所以调用前必须 SetForegroundWindow。
    public static void Tap(IntPtr h, int vk) {
        SetForegroundWindow(h);
        keybd_event((byte)vk, 0, 0, UIntPtr.Zero);              // 按下
        keybd_event((byte)vk, 0, 2, UIntPtr.Zero);              // 抬起（KEYEVENTF_KEYUP=2）
    }
}
'@

if (-not ("WinBurst" -as [type])) { Add-Type -TypeDefinition $sig }

# 必须先声明 DPI 感知，否则窗口枚举与焦点切换会受 125% 缩放影响。
# ⚠ 这行**必须在 `Add-Type` 之后** —— 它是 `WinBurst` 类上的静态方法，
# 类型还没定义时调用会得到 "找不到类型 [WinBurst]"。
[void][WinBurst]::SetProcessDpiAwarenessContext([IntPtr](-4))

$hwnd = [WinBurst]::Find($TitleContains)
if ($hwnd -eq [IntPtr]::Zero) {
    # 窗口可能还没建好（`--adv` 要加载脚本/表/字体，实测 6~9 秒），
    # 所以重试而不是直接失败 —— 否则这个工具必须在进程启动后手工等够时间才能用。
    $deadline = (Get-Date).AddSeconds(20)
    while ($hwnd -eq [IntPtr]::Zero -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 400
        $hwnd = [WinBurst]::Find($TitleContains)
    }
    if ($hwnd -eq [IntPtr]::Zero) {
        Write-Error "等了 20 秒仍找不到标题含 '$TitleContains' 的可见窗口"
        exit 1
    }
}

# 置前一次，`keybd_event` 作用于前台窗口，不置前会打到别的窗口上
[void][WinBurst]::SetForegroundWindow($hwnd)
Start-Sleep -Milliseconds 700

if (-not $Quiet) { Write-Host "  目标窗口 hwnd=$hwnd，发 VK=0x$('{0:X2}' -f $Vk) × $Count，间隔 ${IntervalMs}ms" }

for ($i = 0; $i -lt $Count; $i++) {
    [WinBurst]::Tap($hwnd, $Vk)
    Start-Sleep -Milliseconds $IntervalMs
    if (-not $Quiet -and ($i % 20 -eq 19)) { Write-Host "  已发 $($i + 1) / $Count" }
}
Write-Host "  ✅ 已发完 $Count 次"
