#Requires -Version 5.1
# Unlock-RustOS-Folder.ps1 - gives the current user full access to the RustOS folder again. ASCII only.
# Undoes Harden-RustOS-Acl.ps1 (which makes the folder writable only by SYSTEM and Administrators).
# Run as Administrator:
#   powershell -ExecutionPolicy Bypass -File .\Unlock-RustOS-Folder.ps1
#   powershell -ExecutionPolicy Bypass -File .\Unlock-RustOS-Folder.ps1 -Path D:\RustOS
param(
    [string]$Path = ''
)

$ErrorActionPreference = 'Stop'
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) { Write-Host 'ERROR: run PowerShell as Administrator.' -ForegroundColor Red; exit 1 }

if ([string]::IsNullOrWhiteSpace($Path)) {
    # Where is RustOS installed? Ask the Settings > Apps record first, then the default folder.
    $k = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\RustOS'
    $loc = $null
    if (Test-Path -LiteralPath $k) { $loc = (Get-ItemProperty -LiteralPath $k).InstallLocation }
    if ($loc -and (Test-Path -LiteralPath $loc)) { $Path = $loc } else { $Path = 'C:\RustOS' }
}
if (-not (Test-Path -LiteralPath $Path -PathType Container)) { Write-Host "ERROR: folder not found: $Path" -ForegroundColor Red; exit 1 }

$me = [Security.Principal.WindowsIdentity]::GetCurrent().Name
Write-Host "Folder: $Path"
Write-Host "User:   $me"

# 1. Owner -> Administrators, then give the current user full control, keep SYSTEM and Administrators.
& takeown.exe /F $Path /R /D Y | Out-Null
& icacls.exe $Path /inheritance:e /T /C /Q | Out-Null
& icacls.exe $Path /grant:r "*S-1-5-18:(OI)(CI)F" "*S-1-5-32-544:(OI)(CI)F" "*S-1-5-32-545:(OI)(CI)M" "${me}:(OI)(CI)F" /T /C /Q | Out-Null

Write-Host 'Done. The folder is open for you again.' -ForegroundColor Green
Write-Host 'To lock it again later: scripts\Harden-RustOS-Acl.ps1 (optional).'
