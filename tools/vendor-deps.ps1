# 给「正常权限终端」用的 vendor 脚本
#
# 开发代理（DSH）运行在 Low 完整性级别，Schannel 拿不到凭据，
# 因此 fopen HTTPS、cargo 拉依赖全部失败。本脚本必须由**人**在
# 普通 PowerShell 窗口里执行，不能用 AI 工具代跑。
#
# 执行完一次之后，项目就可以在代理里离线构建了。

$ErrorActionPreference = 'Stop'

Set-Location $PSScriptRoot\..

Write-Host '=== 1/4 准备 vendor 种子 crate ===' -ForegroundColor Cyan
$gfx = 'crates\rt-gfx'
if (-not (Test-Path $gfx)) {
    New-Item -ItemType Directory -Path "$gfx\src" -Force | Out-Null
}
Copy-Item 'tools\vendor-seed\Cargo.toml' "$gfx\Cargo.toml" -Force
if (-not (Test-Path "$gfx\src\lib.rs")) {
    '// 图形层占位，vendor 后填充实现。' | Set-Content "$gfx\src\lib.rs" -Encoding utf8
}

# 临时把 rt-gfx 加进 workspace，让 cargo 能解析依赖
$rootToml = Get-Content 'Cargo.toml' -Raw
if ($rootToml -notmatch 'crates/rt-gfx') {
    $rootToml = $rootToml -replace '(\s+"crates/fmt-hub",)', "`$1`n    `"crates/rt-gfx`","
    Set-Content 'Cargo.toml' $rootToml -Encoding utf8 -NoNewline
    Write-Host '  已把 crates/rt-gfx 加入 workspace' -ForegroundColor DarkGray
}

Write-Host '=== 2/4 拉取并 vendor 依赖 ===' -ForegroundColor Cyan
Write-Host '  这可能要几分钟，会下载约 100 MB。' -ForegroundColor DarkGray
cargo vendor --versioned-dirs vendor
if ($LASTEXITCODE -ne 0) {
    Write-Host 'cargo vendor 失败。常见原因：网络，或需要更新 rustup。' -ForegroundColor Red
    exit 1
}

Write-Host '=== 3/4 写入 .cargohome\config.toml ===' -ForegroundColor Cyan
$cfg = @'
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"

[net]
git-fetch-with-cli = true
'@
New-Item -ItemType Directory -Path '.cargohome' -Force | Out-Null
Set-Content '.cargohome\config.toml' $cfg -Encoding utf8

Write-Host '=== 4/4 验证离线构建 ===' -ForegroundColor Cyan
$env:CARGO_HOME = Join-Path (Get-Location) '.cargohome'
$env:CARGO_TARGET_DIR = Join-Path (Get-Location) 'target'
cargo build --offline -p rt-gfx
if ($LASTEXITCODE -eq 0) {
    Write-Host ''
    Write-Host '成功！现在 AI 代理可以离线构建了。' -ForegroundColor Green
    Write-Host 'vendor 目录约几百 MB，已在 .gitignore 中排除，不进库。' -ForegroundColor DarkGray
} else {
    Write-Host '离线构建失败，请把上面的报错发给负责人。' -ForegroundColor Red
    exit 1
}
