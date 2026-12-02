# GA 移植项目 —— Android 交叉编译一键脚本
# 用法：
#   .\tools\build-android.ps1                  # 默认出 arm64-v8a + armeabi-v7a 的 .so
#   .\tools\build-android.ps1 -Targets arm64-v8a
#   .\tools\build-android.ps1 -Release -CopyToApk
#
# 设计要点（对应 docs/15-Android构建方案.md）：
#   1. 不修改任何 Cargo.toml —— android feature 通过命令行 --features 传入，
#      保证 Windows 构建完全不受影响（硬约束 2）。
#   2. cargo-ndk 装在 .cargohome-install\bin，不在 rustup 的 .cargo\bin，
#      所以脚本自己把两条路径都塞进 PATH。
#   3. 产物默认落到 dist\android\jniLibs，符合 Gradle 的 jniLibs 约定。
#
# 前提：本机已装 Android NDK，且 ANDROID_NDK_HOME 指向它。
#      没有 NDK 时脚本会直接报错退出，不会产生半个产物。

[CmdletBinding()]
param(
    # 目标 ABI，可传多个。当前只支持真机两种。
    [ValidateSet('arm64-v8a', 'armeabi-v7a', 'x86_64', 'x86')]
    [string[]] $Targets = @('arm64-v8a', 'armeabi-v7a'),

    # 编哪个 crate。默认 rt-gfx（纯 Rust 库，出 .so 最好验证）
    [string] $Package = 'rt-gfx',

    # release 还是 debug
    [switch] $Release,

    # 是否把 .so 拷进 apps\android 的 jniLibs（阶段 3 工程建好后才有意义）
    [switch] $CopyToApk,

    # 只做类型检查，不产出 .so
    [switch] $CheckOnly
)

$ErrorActionPreference = 'Stop'

function Write-Step($msg) { Write-Host "`n==> $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "  OK  $msg" -ForegroundColor Green }
function Write-Warn2($msg){ Write-Host "  !!  $msg" -ForegroundColor Yellow }

# ── 1. 载入项目环境（CARGO_HOME / CARGO_TARGET_DIR / PATH）──
$repoRoot = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'env.ps1')

# ── 2. 把 cargo-ndk 所在的 bin 加进 PATH ──
# cargo-ndk 是用「临时 CARGO_HOME」装的，见 docs/15 §6
$ndkToolBin = Join-Path $repoRoot '.cargohome-install\bin'
if (Test-Path $ndkToolBin) {
    $env:PATH = "$ndkToolBin;$env:PATH"
} else {
    Write-Warn2 "未找到 $ndkToolBin —— cargo ndk 可能不可用"
    Write-Warn2 "安装方法见 docs/15 §6：换一个非 vendored 的 CARGO_HOME 执行 cargo install cargo-ndk"
}

if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) {
    throw "cargo-ndk 未安装或不在 PATH。见 docs/15-Android构建方案.md §6。"
}

# ── 3. 检查 NDK ──
Write-Step "检查 Android NDK"
$ndk = $env:ANDROID_NDK_HOME
if (-not $ndk) { $ndk = $env:ANDROID_NDK_ROOT }
if (-not $ndk -and $env:ANDROID_HOME) {
    $candidate = Join-Path $env:ANDROID_HOME 'ndk'
    if (Test-Path $candidate) {
        # 取 ndk 目录下第一个版本
        $first = Get-ChildItem $candidate -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($first) { $ndk = $first.FullName }
    }
}
if (-not $ndk) {
    throw @"
找不到 Android NDK。请先安装并设置环境变量，见 docs/15-Android构建方案.md §7。
    `$env:ANDROID_NDK_HOME = 'D:\Android\Sdk\ndk\27.2.12479018'
"@
}
# NDK 里必须有这套 clang，否则 cargo-ndk 一样会用不了
$clang = Join-Path $ndk 'toolchains\llvm\prebuilt\windows-x86_64\bin\clang.exe'
if (-not (Test-Path $clang)) {
    throw "NDK 目录 $ndk 下找不到 clang.exe，NDK 可能不完整或版本布局不符。"
}
Write-Ok "NDK = $ndk"
# cargo-ndk 优先读这个变量，显式设一下避免多版本歧义
$env:ANDROID_NDK_HOME = $ndk

# ── 4. 检查 Rust target 是否装好 ──
Write-Step "检查 Rust target"
$abiToTriple = @{
    'arm64-v8a'   = 'aarch64-linux-android'
    'armeabi-v7a' = 'armv7-linux-androideabi'
    'x86_64'      = 'x86_64-linux-android'
    'x86'         = 'i686-linux-android'
}
$installed = & rustup target list --installed 2>$null
foreach ($abi in $Targets) {
    $triple = $abiToTriple[$abi]
    if ($installed -notcontains $triple) {
        Write-Warn2 "target $triple 未安装，正在安装..."
        & rustup target add $triple
        if ($LASTEXITCODE -ne 0) { throw "rustup target add $triple 失败。" }
    }
    Write-Ok "$abi -> $triple"
}

# ── 5. 组装 cargo-ndk 参数 ──
Write-Step "开始构建（package: $Package）"

$ndkArgs = @()
foreach ($abi in $Targets) { $ndkArgs += @('-t', $abi) }

# feature 必须显式开：winit 0.30 的 default 不含任何 android-activity 实现，
# 不开会报 "Either game-activity or native-activity must be enabled"。
# 详见 docs/15 §5.1。这是本脚本最关键的一行。
$features = 'winit/android-native-activity'

$cargoArgs = @()
if ($CheckOnly) {
    $cargoArgs += 'check'
} else {
    $cargoArgs += 'build'
    if ($Release) { $cargoArgs += '--release' }
}
$cargoArgs += @('-p', $Package, '--features', $features)

# 输出目录：cargo-ndk 的 -o 会把 .so 按 ABI 分到子目录
if (-not $CheckOnly) {
    $outDir = Join-Path $repoRoot 'dist\android\jniLibs'
    if (-not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
    $ndkArgs += @('-o', $outDir)
}

# --offline：vendor 里有全部 Android 依赖（docs/15 §5.2 已实测），不需要联网
$cargoArgs += '--offline'

$fullCmd = "cargo ndk $($ndkArgs -join ' ') $($cargoArgs -join ' ')"
Write-Host "  $fullCmd" -ForegroundColor DarkGray

$sw = [Diagnostics.Stopwatch]::StartNew()
& cargo ndk @ndkArgs @cargoArgs
$code = $LASTEXITCODE
$sw.Stop()

if ($code -ne 0) {
    throw "构建失败（exit $code）。排障见 docs/15-Android构建方案.md §9。"
}
Write-Ok "构建完成，用时 $([math]::Round($sw.Elapsed.TotalSeconds,1)) 秒"

# ── 6. 产物清点 ──
if (-not $CheckOnly) {
    Write-Step "产物清单"
    foreach ($abi in $Targets) {
        $so = Join-Path $outDir "$abi\lib$Package.so"
        if (Test-Path $so) {
            $size = (Get-Item $so).Length
            Write-Ok ("{0,-14} {1,10:N0} KB  {2}" -f $abi, ($size / 1KB), $so)
        } else {
            Write-Warn2 "$abi 未产出 .so（若是 bin crate 而非 cdylib，这是正常的）"
        }
    }

    # ── 7. 可选：拷进 Android 工程 ──
    if ($CopyToApk) {
        Write-Step "拷贝到 apps\android jniLibs"
        $apkLibs = Join-Path $repoRoot 'apps\android\app\src\main\jniLibs'
        if (-not (Test-Path (Split-Path -Parent $apkLibs))) {
            Write-Warn2 "apps\android 工程还不存在，跳过（阶段 3 再建，见 docs/15 §8）"
        } else {
            foreach ($abi in $Targets) {
                $src = Join-Path $outDir "$abi\lib$Package.so"
                if (Test-Path $src) {
                    $dstDir = Join-Path $apkLibs $abi
                    if (-not (Test-Path $dstDir)) { New-Item -ItemType Directory -Force -Path $dstDir | Out-Null }
                    Copy-Item $src $dstDir -Force
                    Write-Ok "-> $dstDir"
                }
            }
        }
    }
}

Write-Host "`n全部完成。" -ForegroundColor Green
