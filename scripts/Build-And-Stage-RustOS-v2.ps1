#Requires -Version 5.1
param(
    [string]$ProjectRoot = (Get-Location).Path,
    [string]$StageDir = '',
    [int]$BarHeight = 34,
    [int]$ScreenWidth = 1920,
    [int]$ScreenHeight = 1080,
    [switch]$CopyToSystemRustOS
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Write-Host '=== RustWinShell v2: Автоматична збірка та підготовка теки RustOS (підсилена версія) ===' -ForegroundColor Cyan

function Copy-DirSafe {
    param(
        [Parameter(Mandatory = $true)][string]$FromDir,
        [Parameter(Mandatory = $true)][string]$ToDir
    )
    if (-not (Test-Path -Path $FromDir -PathType Container)) {
        return
    }
    New-Item -Path $ToDir -ItemType Directory -Force | Out-Null
    $entries = Get-ChildItem -Path $FromDir -Force -ErrorAction SilentlyContinue
    if (-not $entries -or @($entries).Count -eq 0) {
        return
    }
    foreach ($entry in $entries) {
        Copy-Item -Path $entry.FullName -Destination $ToDir -Recurse -Force
    }
}

# Close running RustOS tools (hotkey daemon etc.) so exe files can be overwritten.
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'rustos_*' -or $_.Name -eq 'rust_win_shell' } | ForEach-Object { try { $_.Kill(); $_.WaitForExit(3000) | Out-Null } catch {} }

if ([string]::IsNullOrWhiteSpace($ProjectRoot) -or -not (Test-Path -Path $ProjectRoot -PathType Container)) {
    throw "Каталог проєкту не знайдено: $ProjectRoot"
}
$ProjectRoot = (Resolve-Path -Path $ProjectRoot).Path

$cargoToml = Join-Path -Path $ProjectRoot -ChildPath 'Cargo.toml'
if (-not (Test-Path -Path $cargoToml -PathType Leaf)) {
    throw "Не знайдено Cargo.toml у каталозі: $ProjectRoot"
}

Push-Location -Path $ProjectRoot
try {
    Write-Host 'Виконую cargo build --release --bins...' -ForegroundColor Yellow
    cargo build --release --bins
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release --bins завершився з кодом виходу $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}

$releaseDir = Join-Path -Path $ProjectRoot -ChildPath 'target\release'
$shellExe = Join-Path -Path $releaseDir -ChildPath 'rust_win_shell.exe'
$boostExe = Join-Path -Path $releaseDir -ChildPath 'rust_game_boost.exe'

if (-not (Test-Path -Path $shellExe -PathType Leaf)) {
    throw "Не знайдено зібраний бінарник: $shellExe"
}

if ([string]::IsNullOrWhiteSpace($StageDir)) {
    $StageDir = Join-Path -Path $ProjectRoot -ChildPath 'RustOS'
}

$subDirs = @(
    $StageDir,
    (Join-Path -Path $StageDir -ChildPath 'fonts'),
    (Join-Path -Path $StageDir -ChildPath 'Apps'),
    (Join-Path -Path $StageDir -ChildPath 'Scripts')
)
foreach ($d in $subDirs) {
    New-Item -Path $d -ItemType Directory -Force | Out-Null
}

Copy-Item -Path $shellExe -Destination (Join-Path -Path $StageDir -ChildPath 'rust_win_shell.exe') -Force
if (Test-Path -Path $boostExe -PathType Leaf) {
    Copy-Item -Path $boostExe -Destination (Join-Path -Path $StageDir -ChildPath 'rust_game_boost.exe') -Force
}

$initExe = Join-Path -Path $releaseDir -ChildPath 'rustos_init.exe'
if (Test-Path -Path $initExe -PathType Leaf) {
    Copy-Item -Path $initExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_init.exe') -Force
}

$rbExe = Join-Path -Path $releaseDir -ChildPath 'rustos_boost.exe'
if (Test-Path -Path $rbExe -PathType Leaf) {
    Copy-Item -Path $rbExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_boost.exe') -Force
}

$rgExe = Join-Path -Path $releaseDir -ChildPath 'rustos_games.exe'
if (Test-Path -Path $rgExe -PathType Leaf) {
    Copy-Item -Path $rgExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_games.exe') -Force
}

$rdExe = Join-Path -Path $releaseDir -ChildPath 'rustos_diag.exe'
if (Test-Path -Path $rdExe -PathType Leaf) {
    Copy-Item -Path $rdExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_diag.exe') -Force
}

$rcExe = Join-Path -Path $releaseDir -ChildPath 'rustos_center.exe'
if (Test-Path -Path $rcExe -PathType Leaf) {
    Copy-Item -Path $rcExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_center.exe') -Force
}

$hkExe = Join-Path -Path $releaseDir -ChildPath 'rustos_hotkey.exe'
if (Test-Path -Path $hkExe -PathType Leaf) {
    Copy-Item -Path $hkExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_hotkey.exe') -Force
}

$clExe = Join-Path -Path $releaseDir -ChildPath 'rustos_clean.exe'
if (Test-Path -Path $clExe -PathType Leaf) {
    Copy-Item -Path $clExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_clean.exe') -Force
}

$rtExe = Join-Path -Path $releaseDir -ChildPath 'rustos_tweaks.exe'
if (Test-Path -Path $rtExe -PathType Leaf) {
    Copy-Item -Path $rtExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_tweaks.exe') -Force
}
$stExe = Join-Path -Path $releaseDir -ChildPath 'rustos_startup.exe'
if (Test-Path -Path $stExe -PathType Leaf) {
    Copy-Item -Path $stExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_startup.exe') -Force
}
$pfExe = Join-Path -Path $releaseDir -ChildPath 'rustos_pagefile.exe'
if (Test-Path -Path $pfExe -PathType Leaf) {
    Copy-Item -Path $pfExe -Destination (Join-Path -Path $StageDir -ChildPath 'rustos_pagefile.exe') -Force
}

# Скрипт налаштування системи (викликається з панелі RustOS: кнопка "Система")
$setupSrc = Join-Path -Path $ProjectRoot -ChildPath 'setup\WindowsSetup.ps1'
if (Test-Path -Path $setupSrc -PathType Leaf) {
    $setupDir = Join-Path -Path $StageDir -ChildPath 'Setup'
    New-Item -Path $setupDir -ItemType Directory -Force | Out-Null
    Copy-Item -Path $setupSrc -Destination (Join-Path -Path $setupDir -ChildPath 'WindowsSetup.ps1') -Force
}

# Шрифт ui.ttf
$fontDest = Join-Path -Path $StageDir -ChildPath 'fonts\ui.ttf'
$fontFound = $false
foreach ($fCand in @(
    (Join-Path -Path $ProjectRoot -ChildPath 'fonts\ui.ttf'),
    (Join-Path -Path $ProjectRoot -ChildPath 'assets\fonts\ui.ttf'),
    'C:\RustOS\fonts\ui.ttf'
)) {
    if (-not [string]::IsNullOrWhiteSpace($fCand) -and (Test-Path -Path $fCand -PathType Leaf -ErrorAction SilentlyContinue)) {
        Copy-Item -Path $fCand -Destination $fontDest -Force
        $fontFound = $true
        break
    }
}
if (-not $fontFound) {
    Write-Warning "Шрифт ui.ttf не знайдено. Покладіть шрифт у $fontDest перед запуском оболонки."
}

# widgets.json
$widgetsDest = Join-Path -Path $StageDir -ChildPath 'widgets.json'
$wCopied = $false
foreach ($wCand in @(
    (Join-Path -Path $ProjectRoot -ChildPath 'widgets.json'),
    (Join-Path -Path $ProjectRoot -ChildPath 'assets\widgets.json'),
    'C:\RustOS\widgets.json'
)) {
    if (-not [string]::IsNullOrWhiteSpace($wCand) -and (Test-Path -Path $wCand -PathType Leaf -ErrorAction SilentlyContinue)) {
        Copy-Item -Path $wCand -Destination $widgetsDest -Force
        $wCopied = $true
        break
    }
}
if (-not $wCopied) {
    $minY = [double]($BarHeight + 8)
    $maxXClock = [Math]::Max(0.0, [double]($ScreenWidth - 180))
    $maxXNotes = [Math]::Max(0.0, [double]($ScreenWidth - 260))
    $maxY = [Math]::Max($minY, [double]($ScreenHeight - 70))

    $clockX = [Math]::Min(20.0, $maxXClock)
    $clockY = [Math]::Min([Math]::Max([double]($BarHeight + 16), $minY), $maxY)
    $notesX = [Math]::Min(20.0, $maxXNotes)
    $notesY = [Math]::Min([Math]::Max([double]($BarHeight + 96), $minY), $maxY)

    $defaultWidgets = [ordered]@{
        clock = [ordered]@{
            enabled = $true
            pos_x   = $clockX
            pos_y   = $clockY
            content = '%H:%M · %d.%m.%Y'
        }
        notes = [ordered]@{
            enabled = $true
            pos_x   = $notesX
            pos_y   = $notesY
            content = 'RustOS LTSC · Плоский режим'
        }
    } | ConvertTo-Json -Depth 4
    Set-Content -Path $widgetsDest -Value $defaultWidgets -Encoding UTF8
}

# config.json
$configDest = Join-Path -Path $StageDir -ChildPath 'config.json'
$cCopied = $false
foreach ($cCand in @(
    (Join-Path -Path $ProjectRoot -ChildPath 'config.json'),
    (Join-Path -Path $ProjectRoot -ChildPath 'assets\config.json'),
    'C:\RustOS\config.json'
)) {
    if (-not [string]::IsNullOrWhiteSpace($cCand) -and (Test-Path -Path $cCand -PathType Leaf -ErrorAction SilentlyContinue)) {
        Copy-Item -Path $cCand -Destination $configDest -Force
        $cCopied = $true
        break
    }
}
if (-not $cCopied) {
    $defaultConfig = [ordered]@{
        bar_height                  = $BarHeight
        tile_gap                    = 6
        auto_tile_default           = $false
        wallpaper_path              = 'C:\RustOS\wallpaper.jpg'
        custom_games_dir            = 'D:\Games'
        accent_rgb                  = @(255, 56, 110)
        panel_rgb                   = @(20, 22, 28)
        show_desktop_clock          = $true
        show_desktop_notes          = $true
        show_game_hud               = $true
        auto_hide_bar_in_boost      = $true
        enable_ping_hud             = $false
        ping_target_ip              = @(1, 1, 1, 1)
        update_url                  = ''
        ignore_tiling_windows       = @('steam', 'riot client', 'battle.net', 'epic games', 'updater', 'installer')
        throttle_apps_on_game_start = @('chrome.exe', 'msedge.exe', 'firefox.exe', 'brave.exe', 'Discord.exe')
        kill_apps_on_game_start     = @()
    } | ConvertTo-Json -Depth 4
    Set-Content -Path $configDest -Value $defaultConfig -Encoding UTF8
}

Copy-DirSafe -FromDir (Join-Path -Path $ProjectRoot -ChildPath 'Apps') -ToDir (Join-Path -Path $StageDir -ChildPath 'Apps')

# Шпалери (wallpaper.jpg та набір тем)
foreach ($wpCand in @(
    (Join-Path -Path $ProjectRoot -ChildPath 'wallpaper.jpg'),
    (Join-Path -Path $ProjectRoot -ChildPath 'assets\wallpaper.jpg')
)) {
    if (Test-Path -Path $wpCand -PathType Leaf -ErrorAction SilentlyContinue) {
        Copy-Item -Path $wpCand -Destination (Join-Path -Path $StageDir -ChildPath 'wallpaper.jpg') -Force
        break
    }
}
Copy-DirSafe -FromDir (Join-Path -Path $ProjectRoot -ChildPath 'Wallpapers') -ToDir (Join-Path -Path $StageDir -ChildPath 'Wallpapers')

# Скрипти розгортання -> RustOS\Scripts (потрібні для NTLite / SetupComplete)
$stageScripts = Join-Path -Path $StageDir -ChildPath 'Scripts'
$scriptSources = @($PSScriptRoot, (Join-Path -Path $PSScriptRoot -ChildPath '..\ntlite'), (Join-Path -Path $ProjectRoot -ChildPath 'scripts'), (Join-Path -Path $ProjectRoot -ChildPath 'ntlite'))
foreach ($srcDir in ($scriptSources | Where-Object { $_ -and (Test-Path -Path $_ -PathType Container) } | Select-Object -Unique)) {
    foreach ($pattern in @('*.ps1', '*.cmd')) {
        Get-ChildItem -Path $srcDir -Filter $pattern -File -ErrorAction SilentlyContinue | ForEach-Object {
            Copy-Item -Path $_.FullName -Destination $stageScripts -Force
        }
    }
}

Write-Host "Підготовлено структуру теки RustOS у: $StageDir" -ForegroundColor Green

if ($CopyToSystemRustOS) {
    foreach ($sysD in @('C:\RustOS', 'C:\RustOS\fonts', 'C:\RustOS\Apps', 'C:\RustOS\Scripts')) {
        New-Item -Path $sysD -ItemType Directory -Force | Out-Null
    }
    Copy-DirSafe -FromDir $StageDir -ToDir 'C:\RustOS'
    Write-Host 'Скопійовано всі файли у C:\RustOS' -ForegroundColor Green
}
