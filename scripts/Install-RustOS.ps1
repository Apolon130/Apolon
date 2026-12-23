#Requires -Version 5.1
# Install-RustOS.ps1 - installs the RustOS toolkit on a normal Windows 10 (no shell replacement). ASCII only.
# Copies files to the install dir, makes Start Menu shortcuts, registers an uninstall entry
# (Settings > Apps) and, unless -SkipHarden, locks the install dir against writes by normal users.
# Run as Administrator:
#   powershell -ExecutionPolicy Bypass -File .\Install-RustOS.ps1
#   powershell -ExecutionPolicy Bypass -File .\Install-RustOS.ps1 -Source C:\src\rustos\RustOS
param(
    [string]$Source = '',
    [string]$InstallDir = 'C:\RustOS',
    [switch]$Autostart,      # start the RustOS panel at logon (current user)
    [switch]$Hotkey,         # (kept for compatibility: the hotkey autostart is ON by default now)
    [switch]$NoHotkey,       # do not start the BOOST hotkey at logon
    [switch]$CenterAutostart,# open the RustOS Center window at logon (current user)
    [switch]$DesktopShortcut,# put a RustOS Center shortcut on the Desktop (all users)
    [switch]$PresentMon,     # also download PresentMon (FPS in diagnostic reports; needs internet)
    [switch]$SkipHarden,
    [string]$Version = '0.1.0'
)

$ErrorActionPreference = 'Stop'
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) { Write-Host 'ERROR: run PowerShell as Administrator.' -ForegroundColor Red; exit 1 }

$here = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($here)) { $here = Split-Path -Parent $MyInvocation.MyCommand.Path }
$repo = Split-Path -Parent $here

# Where are the files? Prefer a staged folder (Build-And-Stage output), else target\release.
$exes = @('rust_win_shell.exe', 'rustos_init.exe', 'rustos_boost.exe', 'rustos_games.exe', 'rustos_diag.exe', 'rustos_tweaks.exe', 'rustos_center.exe', 'rustos_hotkey.exe', 'rustos_clean.exe', 'rustos_startup.exe', 'rustos_pagefile.exe')
$cands = @()
if ($Source) { $cands += $Source }
$cands += @((Join-Path $repo 'RustOS'), (Join-Path $repo 'target\release'), (Join-Path (Get-Location).Path 'RustOS'))
$Source = ''
foreach ($c in $cands) { if ($c -and (Test-Path -LiteralPath (Join-Path $c 'rustos_boost.exe'))) { $Source = $c; break } }
if (-not $Source) { Write-Host 'ERROR: built files not found. Run Check-Build.ps1 and Build-And-Stage-RustOS-v2.ps1 first, or pass -Source.' -ForegroundColor Red; exit 1 }
Write-Host "Source: $Source"
Write-Host "Install dir: $InstallDir"

# The panel (shell) must be closed by hand: it reserves a strip of the screen.
if (Get-Process -Name 'rust_win_shell' -ErrorAction SilentlyContinue) {
    Write-Host 'ERROR: close the RustOS panel first (Power > Explorer and exit), then run this again.' -ForegroundColor Red
    exit 1
}
# Upgrade over an old install: undo any leftover BOOST changes, then close the tools so files can be replaced.
$oldBoost = Join-Path $InstallDir 'rustos_boost.exe'
if (Test-Path -LiteralPath $oldBoost) { & $oldBoost recover 2>&1 | Out-Null }
foreach ($e in $exes) {
    $n = [IO.Path]::GetFileNameWithoutExtension($e)
    foreach ($proc in @(Get-Process -Name $n -ErrorAction SilentlyContinue)) {
        try { $proc.Kill(); $proc.WaitForExit(5000) | Out-Null; Write-Host "  closed running $e" } catch { }
    }
}
$stillBusy = @()
foreach ($e in $exes) {
    $n = [IO.Path]::GetFileNameWithoutExtension($e)
    if (Get-Process -Name $n -ErrorAction SilentlyContinue) { $stillBusy += $e }
}
if ($stillBusy.Count -gt 0) {
    Write-Host ('ERROR: cannot close: ' + ($stillBusy -join ', ') + '. Close them and run again.') -ForegroundColor Red
    exit 1
}

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
foreach ($e in $exes) {
    $f = Join-Path $Source $e
    if (Test-Path -LiteralPath $f) { Copy-Item -LiteralPath $f -Destination (Join-Path $InstallDir $e) -Force; Write-Host "  copied $e" }
}
# Check that the essential programs really arrived.
$missing = @()
foreach ($e in @('rustos_center.exe', 'rustos_boost.exe', 'rustos_hotkey.exe', 'rustos_diag.exe', 'rustos_games.exe')) {
    if (-not (Test-Path -LiteralPath (Join-Path $InstallDir $e))) { $missing += $e }
}
if ($missing.Count -gt 0) {
    Write-Host ('ERROR: not installed: ' + ($missing -join ', ') + '. Build first (Stage-RustOS.ps1) and run this again.') -ForegroundColor Red
    exit 1
}
foreach ($d in @('fonts', 'Setup')) {
    $sd = Join-Path $Source $d
    if (Test-Path -LiteralPath $sd) {
        Copy-Item -LiteralPath $sd -Destination $InstallDir -Recurse -Force
        Write-Host "  copied $d\"
    }
}
# Setup scripts may live only in the repo.
foreach ($n in @('WindowsSetup.ps1', 'Install-Apps.ps1')) {
    $setupRepo = Join-Path $repo "setup\$n"
    $setupDst = Join-Path $InstallDir "Setup\$n"
    if ((Test-Path -LiteralPath $setupRepo) -and -not (Test-Path -LiteralPath $setupDst)) {
        New-Item -ItemType Directory -Path (Split-Path $setupDst) -Force | Out-Null
        Copy-Item -LiteralPath $setupRepo -Destination $setupDst -Force
        Write-Host "  copied Setup\$n"
    }
}
# Uninstaller + hardening script are installed too, so removal works without the repo.
$scr = Join-Path $InstallDir 'scripts'
New-Item -ItemType Directory -Path $scr -Force | Out-Null
foreach ($s in @('Uninstall-RustOS.ps1', 'Harden-RustOS-Acl.ps1', 'Install-PresentMon.ps1', 'Stop-RustOS.ps1', 'Unlock-RustOS-Folder.ps1', 'Update-Apolon.ps1')) {
    $sp = Join-Path $here $s
    if (Test-Path -LiteralPath $sp) { Copy-Item -LiteralPath $sp -Destination (Join-Path $scr $s) -Force }
}

# One shortcut only: on the Desktop (-DesktopShortcut) or, otherwise, in the Start Menu.
# BOOST, diagnostics and the rest are inside the Center; uninstall is in Settings > Apps.
$ce = Join-Path $InstallDir 'rustos_center.exe'
$hk = Join-Path $InstallDir 'rustos_hotkey.exe'
$sh = Join-Path $InstallDir 'rust_win_shell.exe'
$bo = Join-Path $InstallDir 'rustos_boost.exe'
$icoDst = Join-Path $InstallDir 'apolon.ico'
foreach ($ic in @((Join-Path $Source 'apolon.ico'), (Join-Path $repo 'assets\apolon.ico'))) {
    if (Test-Path -LiteralPath $ic) { Copy-Item -LiteralPath $ic -Destination $icoDst -Force; break }
}
$linkName = 'Apolon-boost.lnk'
$desktopDir = [Environment]::GetFolderPath('CommonDesktopDirectory')
$programsDir = [Environment]::GetFolderPath('CommonPrograms')
# On update: remove shortcuts left by older versions (a Start Menu folder and desktop links).
$oldMenu = Join-Path $programsDir 'RustOS'
if (Test-Path -LiteralPath $oldMenu) { Remove-Item -LiteralPath $oldMenu -Recurse -Force -ErrorAction SilentlyContinue }
foreach ($old in @((Join-Path $desktopDir 'RustOS Center.lnk'), (Join-Path $desktopDir 'RustOS Центр керування.lnk'), (Join-Path $desktopDir $linkName), (Join-Path $programsDir $linkName), (Join-Path $desktopDir 'RustOS.lnk'), (Join-Path $programsDir 'RustOS.lnk'))) {
    if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -Force -ErrorAction SilentlyContinue }
}
$menu = if ($DesktopShortcut) { $desktopDir } else { $programsDir }
if (Test-Path -LiteralPath $ce) {
    $ws = New-Object -ComObject WScript.Shell
    $lnk = $ws.CreateShortcut((Join-Path $menu $linkName))
    $lnk.TargetPath = $ce
    $lnk.WorkingDirectory = $InstallDir
    $lnk.Description = 'Центр керування Apolon-boost'
    if (Test-Path -LiteralPath $icoDst) { $lnk.IconLocation = $icoDst }
    $lnk.Save()
}
Write-Host "  shortcut: $(Join-Path $menu $linkName)"

# Uninstall entry (Settings > Apps)
$k = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\RustOS'
New-Item -Path $k -Force | Out-Null
$un = 'powershell.exe -ExecutionPolicy Bypass -File "' + (Join-Path $scr 'Uninstall-RustOS.ps1') + '"'
Set-ItemProperty -Path $k -Name DisplayName -Value 'Apolon-boost'
Set-ItemProperty -Path $k -Name DisplayVersion -Value $Version
Set-ItemProperty -Path $k -Name Publisher -Value 'Apolon-boost'
Set-ItemProperty -Path $k -Name InstallLocation -Value $InstallDir
Set-ItemProperty -Path $k -Name UninstallString -Value $un
Set-ItemProperty -Path $k -Name NoModify -Type DWord -Value 1
Set-ItemProperty -Path $k -Name NoRepair -Type DWord -Value 1

if ($Autostart -and (Test-Path -LiteralPath $sh)) {
    Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSPanel' -Value ('"' + $sh + '"')
    Write-Host '  autostart: panel starts at logon'
}

if ((-not $NoHotkey) -and (Test-Path -LiteralPath $hk)) {
    Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSHotkey' -Value ('"' + $hk + '"')
    Write-Host '  autostart: BOOST hotkey starts at logon (use -NoHotkey to skip)'
}

if ($CenterAutostart -and (Test-Path -LiteralPath $ce)) {
    Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'RustOSCenter' -Value ('"' + $ce + '"')
    Write-Host '  autostart: Apolon-boost Center opens at logon'
}

if ($PresentMon) {
    $pm = Join-Path $scr 'Install-PresentMon.ps1'
    if (Test-Path -LiteralPath $pm) { & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $pm } else { Write-Host '  PresentMon installer script not found.' -ForegroundColor Yellow }
}

if (-not $SkipHarden) {
    $h = Join-Path $scr 'Harden-RustOS-Acl.ps1'
    if (Test-Path -LiteralPath $h) {
        Write-Host 'Locking install dir for normal users...'
        & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $h -Path $InstallDir
    }
}

# Start the hotkey right away so Ctrl+Alt+G works without a re-login.
if ((-not $NoHotkey) -and (Test-Path -LiteralPath $hk)) {
    Start-Process -FilePath $hk -WorkingDirectory $InstallDir
    Write-Host '  started the BOOST hotkey (Ctrl+Alt+G)'
}

Write-Host ''
Write-Host 'Done. Find "Apolon-boost" on the Desktop or in the Start menu. Remove it any time in Settings > Apps.' -ForegroundColor Green
