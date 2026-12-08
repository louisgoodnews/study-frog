# Full local gate for Windows, the PowerShell counterpart of scripts/check.sh. Same steps, same order.
# Run from anywhere:  powershell -ExecutionPolicy Bypass -File scripts/check.ps1
# The shared build directory is docs/decisions/DEC-0026 (used only when CARGO_TARGET_DIR is unset).
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
if (-not $env:RUST_MIN_STACK) { $env:RUST_MIN_STACK = '16777216' }
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = 'C:/Users/LouisGoodnews/cargo-target-studyfrog' }

# Pick the first interpreter that runs. python3 is a Store stub on some Windows machines.
$Py = $null
$Strict = $ErrorActionPreference
$ErrorActionPreference = 'Continue'  # native stderr must not end the probe (PowerShell 5.1 Stop behaviour)
foreach ($candidate in 'python3', 'python') {
    & $candidate -c 'import sys' *> $null
    if ($LASTEXITCODE -eq 0) { $Py = $candidate; break }
}
$ErrorActionPreference = $Strict
if (-not $Py) { throw 'no working Python interpreter found (tried python3, python)' }

function Step([string]$Message) { Write-Host "`n==> $Message" }

# Run a native command and stop the gate when it fails, as `set -e` does in check.sh.
function Invoke-Gate([string]$File, [string[]]$Arguments) {
    & $File @Arguments
    if ($LASTEXITCODE -ne 0) { throw "failed: $File $($Arguments -join ' ') (exit $LASTEXITCODE)" }
}

# `cargo fmt` passes every target root on one command line, which exceeds the Windows limit (os error 206)
# for studyfrog-ui (305 roots). Run rustfmt on the roots in batches; rustfmt follows `mod` declarations itself.
function Invoke-FmtWorkspace {
    $metadata = (cargo metadata --no-deps --format-version 1) | ConvertFrom-Json
    foreach ($package in $metadata.packages) {
        $roots = @($package.targets | ForEach-Object { $_.src_path } | Sort-Object -Unique)
        for ($i = 0; $i -lt $roots.Count; $i += 50) {
            $batch = $roots[$i..([Math]::Min($i + 49, $roots.Count - 1))]
            Invoke-Gate rustfmt (@('--check', '--edition', $package.edition) + $batch)
        }
    }
}

# The bash scripts run under Git Bash. A bare `bash` can resolve to the WSL launcher on Windows, so use Git Bash's path first.
$Bash = 'bash'
foreach ($gitBash in "$env:ProgramFiles\Git\bin\bash.exe", "${env:ProgramFiles(x86)}\Git\bin\bash.exe") {
    if (Test-Path $gitBash) { $Bash = $gitBash; break }
}

$Tool = 'tools/repo-lint/Cargo.toml'

Step 'cargo fmt --check';              Invoke-FmtWorkspace
Step 'repo-lint fmt + clippy';         Invoke-Gate cargo @('fmt', '--manifest-path', $Tool, '--check')
Invoke-Gate cargo @('clippy', '-q', '--manifest-path', $Tool, '--', '-D', 'warnings')
Step 'repo-lint tests';                Invoke-Gate cargo @('test', '-q', '--manifest-path', $Tool)
Step 'cargo clippy -D warnings';       Invoke-Gate cargo @('clippy', '--workspace', '--all-targets', '--', '-D', 'warnings')
Step 'cargo test';                     Invoke-Gate cargo @('test', '--workspace')
Step 'dependency direction';           Invoke-Gate $Bash @('scripts/check-deps.sh')
Step 'no inherent impl blocks';        Invoke-Gate $Bash @('scripts/check-impls.sh')
Step 'planning items + views';         Invoke-Gate $Py @('scripts/planning/planning.py', 'check')
Invoke-Gate $Py @('-m', 'unittest', 'discover', '-s', 'scripts/planning', '-p', 'test_*.py')
Step 'source: 150 lines, docs, pages'; Invoke-Gate $Py @('scripts/source/check_source.py')
Invoke-Gate $Py @('-m', 'unittest', 'discover', '-s', 'scripts/source', '-p', 'test_*.py')
Step 'agent forum + scripts';          Invoke-Gate $Py @('scripts/agents/forum.py', 'lint')
Invoke-Gate $Py @('-m', 'unittest', 'discover', '-s', 'scripts/agents', '-p', 'test_*.py')

Write-Host "`ncheck: all gates passed"
