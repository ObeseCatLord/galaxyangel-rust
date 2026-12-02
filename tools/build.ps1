# 构建 / 检查入口。
# 用法：.\tools\build.ps1 [-Check | -Test | -Clippy | -Fmt]
#
# 所有命令都经由 env.ps1 设置环境，保证 CARGO_HOME 落在工作区内
# （开发代理只能写 D:\ga_remake，详见 docs/01-路线与决策.md §3）。

param(
    [switch]$Check,
    [switch]$Test,
    [switch]$Clippy,
    [switch]$Fmt
)

. (Join-Path $PSScriptRoot 'env.ps1') | Out-Null

Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if ($Fmt) {
        cargo fmt --all -- --check
        exit $LASTEXITCODE
    }
    if ($Clippy) {
        cargo clippy --all-targets --all-features -- -D warnings
        exit $LASTEXITCODE
    }
    if ($Test) {
        cargo test --all
        exit $LASTEXITCODE
    }
    # 默认：编译检查 + 测试
    cargo check --all-targets
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    cargo test --all
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
