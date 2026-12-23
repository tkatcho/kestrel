<#
.SYNOPSIS
Runs all 3 mandatory Kestrel CI quality gates locally.
#>
$ErrorActionPreference = "Stop"

Write-Host "[1/3] Checking rustfmt..." -ForegroundColor Cyan
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "[2/3] Running clippy (-D warnings)..." -ForegroundColor Cyan
cargo clippy --workspace --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "[3/3] Running workspace tests..." -ForegroundColor Cyan
cargo test --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "All Kestrel quality gates passed!" -ForegroundColor Green
