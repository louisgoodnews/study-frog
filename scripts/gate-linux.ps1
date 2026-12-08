# The Linux gate, run on GitHub's Ubuntu runners through ci.yml (DEC-0044). Windows cannot run the
# cfg(unix) code or the Unix-only tests, so this dispatches the workflow for a pushed feature branch.
# Usage:  powershell -ExecutionPolicy Bypass -File scripts/gate-linux.ps1 [-Branch <name>] [-DryRun]
# Refuses main (DEC-0044: no push to main without the owner) and a dirty working tree (the run would
# not include the uncommitted changes). Prints the run to check; it does not poll.
param(
    [string]$Branch,
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

if (-not $Branch) { $Branch = (git rev-parse --abbrev-ref HEAD).Trim() }
if ($Branch -eq 'main') { throw 'refusing to dispatch the Linux gate for main (DEC-0044); use a feature branch' }
if ($Branch -eq 'HEAD') { throw 'detached HEAD: pass -Branch <name> of a pushed branch' }
if (git status --porcelain) { throw 'working tree has uncommitted changes: commit them first, the run only sees pushed commits' }

$head = (git rev-parse HEAD).Trim()
$plan = @(
    "git push -u origin $Branch",
    "gh workflow run ci.yml --ref $Branch"
)
if ($DryRun) {
    Write-Host "dry run for $Branch at $head"
    $plan | ForEach-Object { Write-Host "  $_" }
    return
}

git push -u origin $Branch
if ($LASTEXITCODE -ne 0) { throw "push failed for $Branch" }
gh workflow run ci.yml --ref $Branch
if ($LASTEXITCODE -ne 0) { throw "gh workflow run failed for $Branch" }

Write-Host "dispatched ci.yml on $Branch at $head"
Write-Host "check the run once with:"
Write-Host "  gh run list --workflow ci.yml --branch $Branch --limit 1"
Write-Host "a green run counts only for commit $head; a later commit needs its own run"
