#!/usr/bin/env pwsh
# 项目门禁：任一环节失败即返回非零。对应 优化方案-2026-12-13.md 的 P1。
# 用法: pwsh -File .\检查.ps1            （跳过前端: -SkipFrontend）
param([switch]$SkipFrontend)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
$失败 = @()

function 跑($名称, [scriptblock]$命令) {
    Write-Host ""
    Write-Host "== $名称 ==" -ForegroundColor Cyan
    & $命令
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[失败] $名称" -ForegroundColor Red
        $script:失败 += $名称
    } else {
        Write-Host "[通过] $名称" -ForegroundColor Green
    }
}

# 1 格式（不自动修，只判定）
跑 "cargo fmt --check" { cargo fmt --check }

# 2 clippy：只对本仓 crate 严格；--no-deps 避免把共享底层库的既有警告当成本仓失败
Write-Host "   （输出里 overlay/覆盖层渲染 的警告属共享底层库，不计入本仓门禁）" -ForegroundColor DarkGray
跑 "cargo clippy (-D warnings)" { cargo clippy --offline --workspace --all-targets --no-deps -- -D warnings }

# 3 单测（会一并编译 examples —— 2026-12-13 之前正是这里坏了却没人发现）
跑 "cargo test" { cargo test --offline --workspace }

# 4 全目标编译（含 7 个 examples）
跑 "cargo check --all-targets" { cargo check --offline --workspace --all-targets }

# 5/6 前端
if (-not $SkipFrontend) {
    $前端 = Join-Path $root "L4_前端可视层"
    if (Test-Path (Join-Path $前端 "node_modules")) {
        跑 "frontend build (tsc + vite)" { Push-Location $前端; npm run build; $code = $LASTEXITCODE; Pop-Location; $LASTEXITCODE = $code }
    } else {
        Write-Host ""
        Write-Host "[跳过] 前端未安装依赖（缺 node_modules）" -ForegroundColor Yellow
    }
}

Pop-Location
Write-Host ""
if ($失败.Count -gt 0) {
    Write-Host ("门禁失败 " + $失败.Count + " 项: " + ($失败 -join ", ")) -ForegroundColor Red
    exit 1
}
Write-Host "门禁全部通过" -ForegroundColor Green
exit 0
