<#
.SYNOPSIS
  Перевіряє, які саме дії BOOST справді спрацьовують для вашої гри (наприклад, чи вдається підняти пріоритет TslGame.exe).
.DESCRIPTION
  Запустіть гру, потім цей скрипт. Він: 1) показує ПЛАН (нічого не змінює), 2) після Enter вмикає BOOST і виводить звіт
  (рядки про відмови дивіться в ньому), 3) після другого Enter вимикає BOOST і повертає все назад.
  Увесь вивід зберігається у файл BoostCheck-<час>.txt на робочому столі: його можна надіслати для розбору.
.PARAMETER Game
  Назва exe гри (типово TslGame.exe, тобто PUBG).
.PARAMETER Mode
  Режим BOOST: max або social.
.EXAMPLE
  .\Check-BoostOnGame.ps1 -Game cs2.exe -Mode social
#>
param(
    [string]$Game = 'TslGame.exe',
    [ValidateSet('max', 'social', 'ultra')][string]$Mode = 'max'
)
$ErrorActionPreference = 'Stop'

$exe = @('C:\RustOS\rustos_boost.exe', 'C:\RustOS\Bin\rustos_boost.exe', (Join-Path $PSScriptRoot 'rustos_boost.exe')) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $exe) { throw 'Не знайдено rustos_boost.exe (шукав у C:\RustOS, C:\RustOS\Bin і поруч зі скриптом).' }

$name = $Game -replace '\.exe$', ''
if (-not (Get-Process -Name $name -ErrorAction SilentlyContinue)) {
    Write-Warning "Гру $Game не запущено: пріоритет гри не перевірити."
    [void](Read-Host 'Запустіть гру й натисніть Enter (або Enter, щоб продовжити без неї)')
}

$log = Join-Path ([Environment]::GetFolderPath('Desktop')) ("BoostCheck-{0}.txt" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
Start-Transcript -Path $log | Out-Null
try {
    Write-Host "=== ПЛАН (нічого не змінено), режим $Mode, гра $Game ===" -ForegroundColor Cyan
    & $exe plan --mode $Mode --game $Game
    [void](Read-Host 'Enter: увімкнути BOOST (наступним кроком його буде вимкнено)')
    Write-Host '=== УВІМКНЕННЯ ===' -ForegroundColor Cyan
    & $exe on --mode $Mode --game $Game
    Write-Host '=== СТАН ===' -ForegroundColor Cyan
    & $exe status
    [void](Read-Host 'Enter: вимкнути BOOST і повернути все як було')
}
finally {
    Write-Host '=== ВИМКНЕННЯ ===' -ForegroundColor Cyan
    & $exe off
    Stop-Transcript | Out-Null
    Write-Host "Готово. Звіт: $log" -ForegroundColor Green
}
