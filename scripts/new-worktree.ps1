<#
.SYNOPSIS
Creates an isolated git worktree and feature branch for a Kestrel agent task.
.EXAMPLE
.\scripts\new-worktree.ps1 M1-02 sqlite-store
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$TaskId,

    [Parameter(Mandatory = $true)]
    [string]$Slug,

    [string]$BaseBranch = "main"
)

$ErrorActionPreference = "Stop"

$repoRoot = (git rev-parse --show-toplevel).Trim()
$parentDir = Split-Path -Parent $repoRoot
$taskLower = $TaskId.ToLower()
$branchName = "feat/$taskLower-$Slug"
$worktreePath = Join-Path $parentDir "kestrel-wt-$TaskId"

if (Test-Path $worktreePath) {
    Write-Error "Worktree path already exists: $worktreePath"
    exit 1
}

git fetch origin --prune 2>$null | Out-Null

$baseRef = $BaseBranch
git rev-parse --verify "origin/$BaseBranch" 2>$null | Out-Null
if ($LASTEXITCODE -eq 0) {
    $baseRef = "origin/$BaseBranch"
}

Write-Host "Creating worktree '$worktreePath' on branch '$branchName' from '$baseRef'..." -ForegroundColor Cyan
git worktree add -b $branchName $worktreePath $baseRef

Write-Host ""
Write-Host "Worktree ready!" -ForegroundColor Green
Write-Host "  Path:   $worktreePath"
Write-Host "  Branch: $branchName"
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  Claude Code:  Set-Location `"$worktreePath`"; claude"
Write-Host "                then run: /kestrel-work $TaskId"
Write-Host "  Antigravity:  Open `"$worktreePath`" directly as workspace root and say: Build $TaskId"
