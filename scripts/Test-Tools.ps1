# Test-Tools.ps1 - safe checks of rustos_games, rustos_diag and rustos_boost (plan only).
# ASCII only on purpose. Nothing here changes system settings.
# Run from any folder:
#   powershell -ExecutionPolicy Bypass -File Test-Tools.ps1 -Game Hades.exe
# Parameters:
#   -Game   exe name of the game for the BOOST plan (optional)
#   -Bin    folder with the built .exe files (default: ..\target\release next to this script)
param(
    [string]$Game = '',
    [string]$Bin = ''
)

$ErrorActionPreference = 'Continue'
# The tools print UTF-8; without this PowerShell 5.1 shows Ukrainian text as garbage.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
# Find the folder with the built .exe files.
$candidates = @()
if (-not [string]::IsNullOrWhiteSpace($Bin)) { $candidates += $Bin }
$here = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($here) -and $MyInvocation.MyCommand.Path) { $here = Split-Path -Parent $MyInvocation.MyCommand.Path }
if (-not [string]::IsNullOrWhiteSpace($here)) { $candidates += (Join-Path (Split-Path -Parent $here) 'target\release') }
$candidates += @('C:\src\rustos\target\release', 'C:\src\rustos21\target\release', (Join-Path (Get-Location).Path 'target\release'), (Get-Location).Path)
$Bin = ''
foreach ($c in $candidates) {
    if ($c -and (Test-Path -LiteralPath (Join-Path $c 'rustos_games.exe'))) { $Bin = $c; break }
}
Write-Host ("Script folder: [{0}]" -f $here)
Write-Host ("Tools folder:  [{0}]" -f $Bin)
if ([string]::IsNullOrWhiteSpace($Bin)) {
    Write-Host 'ERROR: cannot find rustos_games.exe. Build first (Check-Build.ps1) or pass -Bin <folder>.' -ForegroundColor Red
    Write-Host 'Also make sure you RUN this file (powershell -ExecutionPolicy Bypass -File Test-Tools.ps1), not paste its text into the console.' -ForegroundColor Red
    exit 1
}

$report = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustOS-tools-report.txt'
"RustOS tools check $(Get-Date)" | Out-File $report -Encoding utf8
"Bin: $Bin" | Out-File $report -Append -Encoding utf8
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
"Admin: $isAdmin" | Out-File $report -Append -Encoding utf8

function Section($title) {
    Write-Host ''
    Write-Host "=== $title ===" -ForegroundColor Cyan
    "`r`n=== $title ===" | Out-File $report -Append -Encoding utf8
}

function Emit($line) {
    Write-Host $line
    Add-Content -LiteralPath $report -Value $line -Encoding UTF8
}

function RunTool($exe, [string[]]$toolArgs) {
    $path = Join-Path $Bin $exe
    if (-not (Test-Path -LiteralPath $path)) {
        Emit "MISSING: $path"
        return
    }
    Emit "> $exe $($toolArgs -join ' ')"
    $lines = & $path @toolArgs 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE
    foreach ($l in $lines) { Emit $l }
    Emit "exit code: $code"
}

Section '1. Games: scan'
RunTool 'rustos_games.exe' @('scan')
Section '1. Games: list'
RunTool 'rustos_games.exe' @('list')

Section '2. Diagnostics (about 10 seconds)'
Write-Host 'Recording starts now. Press F9 once (a fake freeze mark), wait 3-5 seconds, then press F10.' -ForegroundColor Yellow
RunTool 'rustos_diag.exe' @('record')

Section '3. BOOST plan (nothing is changed)'
if (-not $isAdmin) {
    Write-Host 'Not running as Administrator: the service part of the plan may be incomplete.' -ForegroundColor Yellow
    'NOTE: not admin' | Out-File $report -Append -Encoding utf8
}
if ([string]::IsNullOrWhiteSpace($Game)) {
    RunTool 'rustos_boost.exe' @('plan', '--mode', 'social')
} else {
    RunTool 'rustos_boost.exe' @('plan', '--mode', 'social', '--game', $Game)
}

Write-Host ''
Write-Host "Done. Report on your Desktop: $report" -ForegroundColor Green
Write-Host 'Send me that file.' -ForegroundColor Green
