# Build-Setup.ps1 - builds ONE installer file: RustOS-Setup.exe (all programs are embedded in it). ASCII only.
# Run it as a FILE:
#   powershell -ExecutionPolicy Bypass -File .\scripts\Build-Setup.ps1 -ProjectRoot C:\src\rustos
# It first builds and stages everything (Stage-RustOS.ps1), then builds the installer.
# Use -SkipStage if the programs were already built and staged a moment ago.
# Result: <project>\dist\RustOS-Setup.exe
param([string]$ProjectRoot = '', [switch]$SkipStage)

$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($here)) { $here = Split-Path -Parent $MyInvocation.MyCommand.Path }
if (-not $ProjectRoot) { $ProjectRoot = Split-Path -Parent $here }
$root = (Resolve-Path -LiteralPath $ProjectRoot).Path
if (-not (Test-Path -LiteralPath (Join-Path $root 'Cargo.toml'))) {
    Write-Host "ERROR: no Cargo.toml in $root. Use -ProjectRoot <folder>." -ForegroundColor Red
    exit 1
}

if (-not $SkipStage) {
    Write-Host 'Step 1/2: build and stage all programs...' -ForegroundColor Cyan
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $here 'Stage-RustOS.ps1') -ProjectRoot $root
    if ($LASTEXITCODE -ne 0) { Write-Host 'Stage failed. Fix that first.' -ForegroundColor Red; exit $LASTEXITCODE }
}

$stage = Join-Path $root 'RustOS'
if (-not (Test-Path -LiteralPath (Join-Path $stage 'rustos_center.exe'))) {
    Write-Host "ERROR: $stage has no rustos_center.exe. Run without -SkipStage." -ForegroundColor Red
    exit 1
}

Write-Host 'Step 2/2: build the installer...' -ForegroundColor Cyan
$env:RUSTOS_PAYLOAD_DIR = $root
Push-Location $root
try {
    & cargo build --release -p rustos-setup
    $code = $LASTEXITCODE
} finally {
    Pop-Location
    Remove-Item Env:\RUSTOS_PAYLOAD_DIR -ErrorAction SilentlyContinue
}
if ($code -ne 0) { Write-Host "Installer build failed (code $code). Send me the last 15 lines above." -ForegroundColor Red; exit $code }

$built = Join-Path $root 'target\release\RustOS-Setup.exe'
if (-not (Test-Path -LiteralPath $built)) { Write-Host "ERROR: $built not found." -ForegroundColor Red; exit 1 }
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Path $dist -Force | Out-Null
Copy-Item -LiteralPath $built -Destination (Join-Path $dist 'RustOS-Setup.exe') -Force
$mb = [math]::Round((Get-Item -LiteralPath (Join-Path $dist 'RustOS-Setup.exe')).Length / 1MB, 1)
Write-Host ''
Write-Host "Done: $dist\RustOS-Setup.exe ($mb MB). Copy this one file to any PC and run it." -ForegroundColor Green
exit 0
