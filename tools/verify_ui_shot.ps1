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
    # 截图里客户区的左上角偏移；0,0 表示截图已是纯客户区
    [int]$OffsetX = 0,
    [int]$OffsetY = 0,
    # 开了 --hide 藏起来的窗口（逗号分隔）：它们不该在画面上留内容
    [string[]]$Hide = @()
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
    # 先把「可见矩形」全收集好再逐个判定：隐藏窗的「露出区域」要对照
    # **完整的**可见集合，不能依赖遍历顺序（否则排在前面的隐藏窗会拿不到
    # 后面那些窗口的覆盖信息，导致误报「仍在绘制」）。
    $visible = @{}
    foreach ($key in $rects.Keys) {
        if ($Hide -notcontains $key) { $visible[$key] = $rects[$key] }
    }

    Write-Host ""
    Write-Host "--- 窗口矩形内是否有内容 ---"
    foreach ($key in $rects.Keys) {
        $r = $rects[$key]
        $x, $y, $w, $h = $r

        # 被 --hide 藏掉的窗口：验「它露在外面的那部分（不被其它可见窗口覆盖）是背景」
        if ($Hide -contains $key) {
            $drawn = 0; $total = 0
            for ($py = $y; $py -lt ($y + $h); $py += 2) {
                for ($px = $x; $px -lt ($x + $w); $px += 2) {
                    # 只统计没有被其它可见窗口压住的像素
                    $covered = $false
                    foreach ($vk in $visible.Keys) {
                        $r2 = $visible[$vk]
                        if ($px -ge $r2[0] -and $px -lt ($r2[0] + $r2[2]) -and
                            $py -ge $r2[1] -and $py -lt ($r2[1] + $r2[3])) { $covered = $true; break }
                    }
                    if ($covered) { continue }
                    $sx = $px + $OffsetX; $sy = $py + $OffsetY
                    if ($sx -lt 0 -or $sy -lt 0 -or $sx -ge $bmp.Width -or $sy -ge $bmp.Height) { continue }
                    $total++
                    if (-not (Is-Clear $bmp.GetPixel($sx, $sy))) { $drawn++ }
                }
            }
            $pct = if ($total -gt 0) { 100.0 * $drawn / $total } else { 0 }
            # 露出的地方有一点非背景就算没藏住（阈值 1%，留抗锯齿余量）
            $okHide = $pct -lt 1.0
            if (-not $okHide) { $fail++ }
            "{0,-10} 已隐藏：露出的 {1} 像素里非背景 {2:N2}%  {3}" -f `
                $key, $total, $pct, $(if ($okHide) { "✅ 确实没画" } else { "❌ 仍在绘制" })
            continue
        }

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

    # ---- 1b. 所有可见矩形的**并集之外**必须是背景 ----
    # 这是「位置正确」的硬证据：画歪 1px 都会在并集外留下内容。
    Write-Host ""
    Write-Host "--- 可见矩形并集之外应当是背景（位置校验）---"
    $outsideDrawn = 0; $outsideTotal = 0
    for ($py = 0; $py -lt $bmp.Height; $py++) {
        for ($px = 0; $px -lt $bmp.Width; $px++) {
            # 该点是否落在任一可见矩形内？
            $inside = $false
            foreach ($key in $visible.Keys) {
                $r = $visible[$key]
                $cx = $px - $OffsetX; $cy = $py - $OffsetY
                if ($cx -ge $r[0] -and $cx -lt ($r[0] + $r[2]) -and
                    $cy -ge $r[1] -and $cy -lt ($r[1] + $r[3])) { $inside = $true; break }
            }
            if ($inside) { continue }
            $outsideTotal++
            if (-not (Is-Clear $bmp.GetPixel($px, $py))) { $outsideDrawn++ }
        }
    }
    $outsidePct = if ($outsideTotal -gt 0) { 100.0 * $outsideDrawn / $outsideTotal } else { 0 }
    $okOutside = $outsidePct -lt 0.5
    if (-not $okOutside) { $fail++ }
    "矩形并集外共 {0} 像素，其中非背景 {1} 个（{2:N2}%）  {3}" -f `
        $outsideTotal, $outsideDrawn, $outsidePct, $(if ($okOutside) { "✅ 没有画到框外" } else { "❌ 有内容溢出矩形" })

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
