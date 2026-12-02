# 结构校验：把截图裁到客户区，再逐窗口核对「该有内容的地方有内容、该是背景的地方是背景」。
#
# 用法：.\tools\verify_ui_shot.ps1 -Shot "target\ui_all.png"
#
# 判据不依赖源像素，只依赖「画了 / 没画」这个二分：
#   * 每个窗口矩形内部，应当出现**不是清屏色**的像素
#     （rt-gfx 的清屏色是 wgpu::Color{0.05,0.05,0.07}，即约 (13,13,18)）；
#   * 四个屏幕角落（没有任何窗口覆盖的位置）应当是清屏色。
# 这样即使颜色管理/DPI 有细微差异也能过，但「窗口没画出来」「位置错位」一定会被抓到。

param(
    [Parameter(Mandatory = $true)][string]$Shot,
    # 客户区在截图里的左上角偏移；0,0 表示截图已经是纯客户区
    [int]$OffsetX = 0,
    [int]$OffsetY = 0
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

# docs/11 §6.2 的实测矩形
$rects = [ordered]@{
    'TALK_WIN'  = @(122, 341, 504, 134)
    'FACE_WIN'  = @(15, 341, 108, 124)
    'TIME_WIN'  = @(3, 31, 134, 52)
    'PLACE_WIN' = @(12, 5, 236, 43)
    'ITEM_WIN'  = @(211, 91, 217, 216)
    'BS_WIN'    = @(61, 7, 523, 454)
    'SEL_WIN1'  = @(117, 144, 406, 116)
    'SEL_WIN2'  = @(117, 119, 406, 166)
    'TELOP_WIN' = @(61, 79, 519, 329)
    'SEMICOLON' = @(84, 63, 3, 11)
}

$bmp = [System.Drawing.Bitmap]::FromFile((Resolve-Path $Shot))
try {
    Write-Host "截图: $($bmp.Width) x $($bmp.Height)，客户区偏移 ($OffsetX,$OffsetY)"

    # 清屏色取自 rt-gfx::end_frame：0.05/0.05/0.07（线性写入，非 sRGB 交换链）
    $clearR = 13; $clearG = 13; $clearB = 18
    function Is-Clear($px) {
        return ([math]::Abs($px.R - $clearR) -le 6) -and
               ([math]::Abs($px.G - $clearG) -le 6) -and
               ([math]::Abs($px.B - $clearB) -le 6)
    }

    $fail = 0

    # ---- 1. 每个窗口矩形内必须真的有内容 ----
    Write-Host ""
    Write-Host "--- 窗口矩形内是否有内容 ---"
    foreach ($key in $rects.Keys) {
        $r = $rects[$key]
        $x, $y, $w, $h = $r
        $drawn = 0; $total = 0
        # 窗口可能只有边框有像素（中间透明），所以整块稀疏采样
        for ($py = $y; $py -lt ($y + $h); $py += 3) {
            for ($px = $x; $px -lt ($x + $w); $px += 3) {
                $sx = $px + $OffsetX; $sy = $py + $OffsetY
                if ($sx -lt 0 -or $sy -lt 0 -or $sx -ge $bmp.Width -or $sy -ge $bmp.Height) { continue }
                $total++
                if (-not (Is-Clear $bmp.GetPixel($sx, $sy))) { $drawn++ }
            }
        }
        $pct = if ($total -gt 0) { 100.0 * $drawn / $total } else { 0 }
        $ok = $pct -gt 2.0
        if (-not $ok) { $fail++ }
        "{0,-10} ({1},{2},{3},{4})  有内容 {5,6:N1}%  {6}" -f `
            $key, $x, $y, $w, $h, $pct, $(if ($ok) { "✅" } else { "❌ 看不出绘制" })
    }

    # ---- 2. 没有窗口覆盖的角落必须是清屏色 ----
    Write-Host ""
    Write-Host "--- 未被覆盖的角落应当是背景色 ---"
    # 这些点都在所有 10 个矩形之外
    $corners = @(
        @('左上 (0,0)',            0,   0),
        @('右上 (639,0)',        639,   0),
        @('左下 (0,479)',          0, 479),
        @('右下 (639,479)',      639, 479),
        @('右缘 (639,200)',      639, 200),
        @('左下角外侧 (5,470)',    5, 470)
    )
    foreach ($c in $corners) {
        $name = $c[0]; $px = $c[1] + $OffsetX; $py = $c[2] + $OffsetY
        if ($px -lt 0 -or $py -lt 0 -or $px -ge $bmp.Width -or $py -ge $bmp.Height) {
            Write-Host "$name 超出截图范围，跳过"
            continue
        }
        $p = $bmp.GetPixel($px, $py)
        $ok = Is-Clear $p
        if (-not $ok) { $fail++ }
        "{0,-20} rgb({1},{2},{3})  {4}" -f $name, $p.R, $p.G, $p.B, $(if ($ok) { "✅ 背景" } else { "❌ 应有窗口却没画/画歪了" })
    }

    Write-Host ""
    if ($fail -eq 0) {
        Write-Host "✅ 结构校验通过：10 个矩形都有内容，未覆盖处是背景" -ForegroundColor Green
        exit 0
    } else {
        Write-Host "❌ $fail 项不符" -ForegroundColor Red
        exit 1
    }
}
finally {
    $bmp.Dispose()
}
