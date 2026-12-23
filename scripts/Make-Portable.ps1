<#
.SYNOPSIS
  Робить портативну копію RustOS (для флешки чи окремої теки): програми + Start-RustOS.cmd.
.DESCRIPTION
  Усі програми RustOS беруть теку даних із змінної LOCALAPPDATA\RustOS. Start-RustOS.cmd підміняє її на теку data поруч,
  тож профілі ігор, сеанси, журнали й налаштування лежать разом із програмою й нічого не пишуться в профіль Windows.
  Нічого не встановлює й не змінює систему. Для BOOST і твіків реєстру все одно потрібен звичайний Windows
  (зміни в системі, якщо ви їх вмикаєте, залишаються в системі; журнал відкату лежить у теці data).
.PARAMETER Target
  Куди скласти портативну копію (тека буде створена).
.PARAMETER Source
  Звідки брати програми: типово C:\RustOS (або C:\RustOS\Bin).
.EXAMPLE
  .\Make-Portable.ps1 -Target E:\RustOS-Portable
#>
param(
    [Parameter(Mandatory = $true)][string]$Target,
    [string]$Source = 'C:\RustOS'
)
$ErrorActionPreference = 'Stop'

$dirs = @($Source, (Join-Path $Source 'Bin')) | Where-Object { Test-Path -LiteralPath $_ }
$exes = foreach ($d in $dirs) { Get-ChildItem -LiteralPath $d -Filter '*.exe' -File -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'rustos*' -or $_.Name -like 'rust_win_shell*' } }
if (-not $exes) { throw "У '$Source' не знайдено програм RustOS (rustos_center.exe та інші). Спершу виконайте Stage-RustOS.ps1." }

New-Item -ItemType Directory -Force -Path $Target | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $Target 'data') | Out-Null
$seen = @{}
foreach ($e in $exes) {
    if ($seen.ContainsKey($e.Name)) { continue }
    $seen[$e.Name] = $true
    Copy-Item -LiteralPath $e.FullName -Destination (Join-Path $Target $e.Name) -Force
}

$cmd = @'
@echo off
rem RustOS portable: user data lives in the data folder next to this file.
chcp 65001 >nul
set "LOCALAPPDATA=%~dp0data"
if not exist "%LOCALAPPDATA%" mkdir "%LOCALAPPDATA%"
start "" "%~dp0rustos_center.exe"
'@
Set-Content -LiteralPath (Join-Path $Target 'Start-RustOS.cmd') -Value $cmd -Encoding ASCII

Write-Host "Готово: $($seen.Count) програм скопійовано в $Target" -ForegroundColor Green
Write-Host "Запускайте Start-RustOS.cmd (не rustos_center.exe напряму), тоді дані лишаються в '$Target\data'."
