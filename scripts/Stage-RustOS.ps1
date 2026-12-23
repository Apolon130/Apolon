# Stage-RustOS.ps1 - one click: builds everything and copies it to C:\RustOS. ASCII only.
# Run it as a FILE (do not paste its text into the console):
#   powershell -ExecutionPolicy Bypass -File .\Stage-RustOS.ps1
# It finds the project by itself. If it cannot, pass the folder that contains Cargo.toml:
#   powershell -ExecutionPolicy Bypass -File .\Stage-RustOS.ps1 -ProjectRoot C:\path\to\rustos
param([string]$ProjectRoot = '')

$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($here)) { $here = Split-Path -Parent $MyInvocation.MyCommand.Path }

function Is-Project($dir) {
    if (-not $dir) { return $false }
    $c = Join-Path $dir 'Cargo.toml'
    if (-not (Test-Path -LiteralPath $c)) { return $false }
    return [bool](Select-String -LiteralPath $c -Pattern 'rust_win_shell' -Quiet)
}

$root = ''
if ($ProjectRoot) {
    if (Is-Project $ProjectRoot) { $root = (Resolve-Path -LiteralPath $ProjectRoot).Path }
    else { Write-Host "ERROR: $ProjectRoot has no RustOS Cargo.toml (workspace with rust_win_shell)." -ForegroundColor Red; exit 1 }
}
if (-not $root) {
    $cands = @((Split-Path -Parent $here), (Get-Location).Path, 'C:\src\rustos', 'C:\RustOS\home\claude\rustos')
    foreach ($c in $cands) { if (Is-Project $c) { $root = (Resolve-Path -LiteralPath $c).Path; break } }
}
if (-not $root) {
    Write-Host 'Searching for the project under C:\RustOS and C:\src ...' -ForegroundColor Yellow
    foreach ($base in @('C:\RustOS', 'C:\src')) {
        if (-not (Test-Path -LiteralPath $base)) { continue }
        $hit = Get-ChildItem -LiteralPath $base -Filter Cargo.toml -Recurse -Depth 5 -File -ErrorAction SilentlyContinue |
            Where-Object { Select-String -LiteralPath $_.FullName -Pattern 'rust_win_shell' -Quiet } | Select-Object -First 1
        if ($hit) { $root = $hit.DirectoryName; break }
    }
}
if (-not $root) {
    Write-Host 'ERROR: project not found (a folder with Cargo.toml that lists rust_win_shell).' -ForegroundColor Red
    Write-Host 'Run again with: -ProjectRoot <that folder>' -ForegroundColor Red
    exit 1
}

$build = Join-Path $root 'scripts\Build-And-Stage-RustOS-v2.ps1'
if (-not (Test-Path -LiteralPath $build)) { $build = Join-Path $here 'Build-And-Stage-RustOS-v2.ps1' }
if (-not (Test-Path -LiteralPath $build)) { Write-Host 'ERROR: Build-And-Stage-RustOS-v2.ps1 not found.' -ForegroundColor Red; exit 1 }

Write-Host "Project: $root" -ForegroundColor Cyan
Write-Host "Using:   $build" -ForegroundColor Cyan
& powershell.exe -NoProfile -ExecutionPolicy Bypass -File $build -ProjectRoot $root -CopyToSystemRustOS
$code = $LASTEXITCODE
if ($code -eq 0) {
    Write-Host ''
    Write-Host 'Done. Files are in C:\RustOS (rustos_center.exe, rustos_hotkey.exe, ...).' -ForegroundColor Green
} else {
    Write-Host "Build/stage failed with exit code $code. Send me the last 15 lines above." -ForegroundColor Red
}
exit $code
