# Build the Windows package: a zip holding studyfrog.exe, the icon, the licences, the changelog and the
# release notes. The zip is unzipped and run; no installer is written (an MSI needs the owner's decision,
# see docs/planning/issues/epics/EPIC-092-*.md). Run on Windows PowerShell 5.1 or PowerShell 7.
#
#   powershell -ExecutionPolicy Bypass -File scripts/package-windows.ps1 -Binary target\release\studyfrog.exe -Version 1.0.0
#
# Inputs: the release binary (built by the caller), the version (from the workspace package) and the
# approved icon artwork in packaging/ (scripts/package-icons.py writes the .ico).
# Output: target\package\StudyFrog-<version>-windows-x86_64.zip and a .sha256 beside it.
# The binary is not signed: signing needs the owner's code-signing certificate. Release notes must say so.
param(
    [Parameter(Mandatory = $true)][string]$Binary,
    [Parameter(Mandatory = $true)][string]$Version,
    [string]$Out = 'target/package',
    [string]$Arch = 'x86_64'
)
$ErrorActionPreference = 'Stop'
# Resolve the binary against the caller's directory, before moving to the repository root.
if (-not (Test-Path -LiteralPath $Binary -PathType Leaf)) { throw "package-windows: $Binary is not a file" }
$Binary = (Resolve-Path -LiteralPath $Binary).Path
Set-Location (Join-Path $PSScriptRoot '..')

# Pick the first interpreter that runs; python3 is a Store stub on some Windows machines, and its
# error output must not end the probe (PowerShell 5.1 turns native stderr into an error under Stop).
$Py = $null
$Strict = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
foreach ($candidate in 'python3', 'python') {
    & $candidate -c 'import sys' *> $null
    if ($LASTEXITCODE -eq 0) { $Py = $candidate; break }
}
$ErrorActionPreference = $Strict
if (-not $Py) { throw 'package-windows: no working Python interpreter (tried python3, python)' }

$name = "StudyFrog-$Version-windows-$Arch"
$stage = Join-Path $Out $name
$zip = Join-Path $Out "$name.zip"
Write-Host "==> assembling $stage"
Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $stage, $zip, "$zip.sha256"
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item -LiteralPath $Binary -Destination (Join-Path $stage 'studyfrog.exe')
& $Py scripts/package-icons.py ico packaging (Join-Path $stage 'studyfrog.ico')
if ($LASTEXITCODE -ne 0) { throw 'package-windows: the icon file could not be written' }
Copy-Item README.md, LICENSE-APACHE, LICENSE-MIT, CHANGELOG.md -Destination $stage
$notes = "docs/RELEASE_NOTES_$Version.md"
if (Test-Path -LiteralPath $notes) { Copy-Item -LiteralPath $notes -Destination (Join-Path $stage 'RELEASE_NOTES.md') }

Write-Host "==> packing $zip"
Add-Type -AssemblyName System.IO.Compression.FileSystem
# CreateFromDirectory writes forward slashes, which Windows Explorer and unzip both read correctly.
[System.IO.Compression.ZipFile]::CreateFromDirectory((Resolve-Path $stage).Path, (Join-Path (Resolve-Path $Out).Path "$name.zip"))
Remove-Item -Recurse -Force $stage

$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash.ToLower()
"$hash  $(Split-Path -Leaf $zip)" | Set-Content -Encoding ascii -LiteralPath "$zip.sha256"
Write-Host "package: ok ($zip, checksum beside it)"
