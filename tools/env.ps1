# GA 移植项目 —— 开发环境变量（PowerShell）
# 用法：在 PowerShell 里   . .\tools\env.ps1
#
# 为什么需要这个文件：
#   1. rustup 装到了 %USERPROFILE%\.cargo，但 PATH 里没有，必须显式加。
#   2. 开发代理（DSH）运行在 Low 完整性级别，只能写 D:\ga_remake，
#      因此 CARGO_HOME 必须重定向到工作区内，否则 cargo 无法建缓存。
#   详见 docs/01-路线与决策.md §3。

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot

# Rust 工具链：优先用 PATH 里的，没有就退回 rustup 默认位置
$rustBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path (Join-Path $rustBin 'cargo.exe')) {
    $env:PATH = "$rustBin;$env:PATH"
}

# 把 cargo 的缓存/registry 锁在工作区内（沙箱只允许写这里）
$env:CARGO_HOME = Join-Path $repoRoot '.cargohome'
if (-not (Test-Path $env:CARGO_HOME)) {
    New-Item -ItemType Directory -Path $env:CARGO_HOME -Force | Out-Null
}

# 编译产物也留在工作区
$env:CARGO_TARGET_DIR = Join-Path $repoRoot 'target'

# cargo 子命令（cargo-ndk 等）装在这里：cargo install 不能写 vendor 配置的
# .cargohome，所以单独用 .cargohome-install 作为安装用 HOME。
# 两者都要进 PATH，否则 `cargo ndk` 会报 "no such command"。
$installBin = Join-Path $repoRoot '.cargohome-install\bin'
if (Test-Path $installBin) {
    $env:PATH = "$installBin;$env:PATH"
}

# git 必须用 OpenSSL 后端：沙箱下 Schannel 拿不到凭据（见 docs 同节）
$env:GIT_SSL_BACKEND = 'openssl'

Write-Host "GA 移植环境已就绪" -ForegroundColor Green
Write-Host "  CARGO_HOME        = $env:CARGO_HOME"
Write-Host "  CARGO_TARGET_DIR  = $env:CARGO_TARGET_DIR"
Write-Host "  GIT_SSL_BACKEND   = $env:GIT_SSL_BACKEND"
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host "  cargo             = $(cargo --version)" -ForegroundColor Cyan
}
if (Test-Path (Join-Path $installBin 'cargo-ndk.exe')) {
    Write-Host "  cargo-ndk         = 已安装" -ForegroundColor Cyan
}
if ($env:ANDROID_NDK_HOME) {
    Write-Host "  ANDROID_NDK_HOME  = $env:ANDROID_NDK_HOME" -ForegroundColor Cyan
} else {
    Write-Host "  ANDROID_NDK_HOME  = 未设置（Android 构建需要，见 docs/15）" -ForegroundColor DarkYellow
}
