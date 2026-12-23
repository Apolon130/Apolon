#Requires -Version 5.1
# Uninstall-RustOS.ps1 - removes the RustOS toolkit. ASCII only. Run as Administrator.
#   -RemoveUserData  also deletes %LOCALAPPDATA%\RustOS (history, diagnostics, configs) of this user
# It does NOT revert system tweaks: use the panel button "Revert" (Undo.ps1) or `rustos_tweaks revert` first.
param(
    [string]$InstallDir = 'C:\RustOS',
    [switch]$RemoveUserData
)

$ErrorActionPreference = 'Continue'
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) { Write-Host 'ERROR: run PowerShell as Administrator.' -ForegroundColor Red; exit 1 }

$k = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\RustOS'
if (Test-Path $k) { $loc = (Get-ItemProperty $k).InstallLocation; if ($loc) { $InstallDir = $loc } }

# Running panel keeps a reserved strip at the top of the screen; ask to close it properly.
if (Get-Process -Name 'rust_win_shell' -ErrorAction SilentlyContinue) {
    Write-Host 'ERROR: close the RustOS panel first (Power > Explorer and exit), then run this again.' -ForegroundColor Red
    exit 1
}
# If BOOST left things changed (crash), restore them first, while the tool still exists.
$boost = Join-Path $InstallDir 'rustos_boost.exe'
if (Test-Path -LiteralPath $boost) { & $boost recover | Out-Null }

# Close the tools (hotkey and Center usually run in the background).
foreach ($n in @('rustos_boost', 'rustos_diag', 'rustos_games', 'rustos_tweaks', 'rustos_init', 'rustos_center', 'rustos_hotkey', 'rustos_clean', 'rustos_startup', 'rustos_pagefile')) {
    foreach ($proc in @(Get-Process -Name $n -ErrorAction SilentlyContinue)) {
        try { $proc.Kill(); $proc.WaitForExit(5000) | Out-Null } catch { }
    }
    if (Get-Process -Name $n -ErrorAction SilentlyContinue) { Write-Host "ERROR: $n.exe cannot be closed; close it first." -ForegroundColor Red; exit 1 }
}

# A changed page file setting is put back to what it was before RustOS touched it.
$pf = Join-Path $InstallDir 'rustos_pagefile.exe'
$pfj = Join-Path $env:LOCALAPPDATA 'RustOS\pagefile-prev.txt'
if ((Test-Path -LiteralPath $pf) -and (Test-Path -LiteralPath $pfj)) {
    Write-Host 'Restoring the previous page file setting (takes effect after a restart)...'
    & $pf revert | Out-Null
}

$tw = Join-Path $InstallDir 'rustos_tweaks.exe'
$jr = Join-Path $env:LOCALAPPDATA 'RustOS\tweaks-journal.txt'
if ((Test-Path -LiteralPath $tw) -and (Test-Path -LiteralPath $jr) -and (Get-Item $jr).Length -gt 0) {
    Write-Host 'NOTE: rustos_tweaks changes are still applied. Reverting them now...'
    & $tw revert
}

Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSPanel' -ErrorAction SilentlyContinue
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSHotkey' -ErrorAction SilentlyContinue
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSCenter' -ErrorAction SilentlyContinue
$desktopDir = [Environment]::GetFolderPath('CommonDesktopDirectory')
$programsDir = [Environment]::GetFolderPath('CommonPrograms')
foreach ($lnk in @((Join-Path $desktopDir 'Apolon-boost.lnk'), (Join-Path $programsDir 'Apolon-boost.lnk'), (Join-Path $desktopDir 'RustOS.lnk'), (Join-Path $programsDir 'RustOS.lnk'), (Join-Path $desktopDir 'RustOS Center.lnk'), (Join-Path $desktopDir 'RustOS Центр керування.lnk'))) {
    if (Test-Path -LiteralPath $lnk) { Remove-Item -LiteralPath $lnk -Force -ErrorAction SilentlyContinue }
}
$menu = Join-Path $programsDir 'RustOS'
if (Test-Path -LiteralPath $menu) { Remove-Item -LiteralPath $menu -Recurse -Force }
if (Test-Path $k) { $loc = (Get-ItemProperty $k).InstallLocation; if ($loc) { $InstallDir = $loc } }

# Running panel keeps a reserved strip at the top of the screen; ask to close it properly.
if (Get-Process -Name 'rust_win_shell' -ErrorAction SilentlyContinue) {
    Write-Host 'ERROR: close the RustOS panel first (Power > Explorer and exit), then run this again.' -ForegroundColor Red
    exit 1
}
# If BOOST left things changed (crash), restore them first, while the tool still exists.
$boost = Join-Path $InstallDir 'rustos_boost.exe'
if (Test-Path -LiteralPath $boost) { & $boost recover | Out-Null }

# Close the tools (hotkey and Center usually run in the background).
foreach ($n in @('rustos_boost', 'rustos_diag', 'rustos_games', 'rustos_tweaks', 'rustos_init', 'rustos_center', 'rustos_hotkey', 'rustos_clean', 'rustos_startup', 'rustos_pagefile')) {
    foreach ($proc in @(Get-Process -Name $n -ErrorAction SilentlyContinue)) {
        try { $proc.Kill(); $proc.WaitForExit(5000) | Out-Null } catch { }
    }
    if (Get-Process -Name $n -ErrorAction SilentlyContinue) { Write-Host "ERROR: $n.exe cannot be closed; close it first." -ForegroundColor Red; exit 1 }
}

# A changed page file setting is put back to what it was before RustOS touched it.
$pf = Join-Path $InstallDir 'rustos_pagefile.exe'
$pfj = Join-Path $env:LOCALAPPDATA 'RustOS\pagefile-prev.txt'
if ((Test-Path -LiteralPath $pf) -and (Test-Path -LiteralPath $pfj)) {
    Write-Host 'Restoring the previous page file setting (takes effect after a restart)...'
    & $pf revert | Out-Null
}

$tw = Join-Path $InstallDir 'rustos_tweaks.exe'
$jr = Join-Path $env:LOCALAPPDATA 'RustOS\tweaks-journal.txt'
if ((Test-Path -LiteralPath $tw) -and (Test-Path -LiteralPath $jr) -and (Get-Item $jr).Length -gt 0) {
    Write-Host 'NOTE: rustos_tweaks changes are still applied. Reverting them now...'
    & $tw revert
}

Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSPanel' -ErrorAction SilentlyContinue
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSHotkey' -ErrorAction SilentlyContinue
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSCenter' -ErrorAction SilentlyContinue
$desk = Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) 'RustOS Центр керування.lnk'
if (Test-Path -LiteralPath $desk) { Remove-Item -LiteralPath $desk -Force -ErrorAction SilentlyContinue }
$deskOld = Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) 'RustOS Center.lnk'
if (Test-Path -LiteralPath $deskOld) { Remove-Item -LiteralPath $deskOld -Force -ErrorAction SilentlyContinue }
$menu = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'RustOS'
if (Test-Path -LiteralPath $menu) { Remove-Item -LiteralPath $menu -Recurse -Force }
if (Test-Path $k) { Remove-Item -Path $k -Recurse -Force }

if (Test-Path -LiteralPath $InstallDir) {
    # Our own script runs from inside $InstallDir\scripts: delete everything else now, the folder after we exit.
    & takeown.exe /F $InstallDir /R /D Y 2>&1 | Out-Null
    & icacls.exe $InstallDir /grant 'Administrators:(OI)(CI)F' /T /C 2>&1 | Out-Null
    Get-ChildItem -LiteralPath $InstallDir -Force | Where-Object { $_.Name -ne 'scripts' } | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    $self = $PSCommandPath
    $cmd = 'ping 127.0.0.1 -n 3 >nul & rmdir /s /q "' + $InstallDir + '"'
    Start-Process -FilePath cmd.exe -ArgumentList '/c', $cmd -WindowStyle Hidden
}

if ($RemoveUserData) {
    $ud = Join-Path $env:LOCALAPPDATA 'RustOS'
    if (Test-Path -LiteralPath $ud) { Remove-Item -LiteralPath $ud -Recurse -Force -ErrorAction SilentlyContinue; Write-Host "Removed user data: $ud" }
} else {
    Write-Host 'Kept your data in %LOCALAPPDATA%\RustOS (use -RemoveUserData to delete it).'
}
Write-Host 'RustOS removed. Setup-script changes (C:\Support\Scripts\Undo.ps1) are NOT reverted automatically.' -ForegroundColor Green
