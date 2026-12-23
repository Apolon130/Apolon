#Requires -Version 5.1
# Harden-RustOS-Acl.ps1 - ASCII only on purpose (survives any editor/messenger).
# Makes C:\RustOS (and optionally other folders) writable ONLY by SYSTEM and Administrators.
# Standard users get read+execute. Per-user data lives in %LOCALAPPDATA%\RustOS.
#   powershell -ExecutionPolicy Bypass -File scripts\Harden-RustOS-Acl.ps1 -Check
#   powershell -ExecutionPolicy Bypass -File scripts\Harden-RustOS-Acl.ps1
param(
    [string[]]$Path = @('C:\RustOS'),
    [switch]$Check
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) { throw 'Run PowerShell as Administrator.' }

# SIDs that are allowed to write: SYSTEM, Administrators, TrustedInstaller, CREATOR OWNER
$trusted = @('S-1-5-18', 'S-1-5-32-544', 'S-1-3-0', 'S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464')
# CreateFiles, AppendData, WriteExtendedAttributes, WriteAttributes, DeleteSubdirectoriesAndFiles, Delete, ChangePermissions, TakeOwnership, WriteData
$writeMask = 0x2 -bor 0x4 -bor 0x10 -bor 0x100 -bor 0x40 -bor 0x10000 -bor 0x40000 -bor 0x80000
# Generic write/all rights
$writeMask = $writeMask -bor 0x40000000 -bor 0x10000000

function Get-WritableByOthers {
    param([string]$Target)
    $bad = @()
    $items = @(Get-Item -LiteralPath $Target -Force)
    $items += @(Get-ChildItem -LiteralPath $Target -Recurse -Force -ErrorAction SilentlyContinue)
    foreach ($it in $items) {
        $acl = $null
        try { $acl = Get-Acl -LiteralPath $it.FullName } catch { continue }
        foreach ($ace in $acl.Access) {
            if ($ace.AccessControlType -ne 'Allow') { continue }
            $sid = $null
            try { $sid = $ace.IdentityReference.Translate([Security.Principal.SecurityIdentifier]).Value } catch { $sid = [string]$ace.IdentityReference }
            if ($trusted -contains $sid) { continue }
            if (([int64]$ace.FileSystemRights -band $writeMask) -ne 0) {
                $bad += ('{0} : {1} has {2}' -f $it.FullName, $ace.IdentityReference, $ace.FileSystemRights)
            }
        }
    }
    return $bad
}

$failed = $false
foreach ($p in $Path) {
    if (-not (Test-Path -LiteralPath $p -PathType Container)) {
        Write-Host ("Skip (not found): {0}" -f $p) -ForegroundColor Yellow
        continue
    }
    Write-Host ("=== {0} ===" -f $p) -ForegroundColor Cyan

    if (-not $Check) {
        # 1. Owner -> Administrators (a standard user who created the folder is its owner and could change ACLs)
        & icacls.exe $p /setowner '*S-1-5-32-544' /T /C /Q | Out-Null
        # 2. Cut inheritance from the drive root (it grants Authenticated Users modify rights)
        & icacls.exe $p /inheritance:r | Out-Null
        # 3. Explicit rules: SYSTEM and Administrators full, Users read+execute
        & icacls.exe $p /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-32-545:(OI)(CI)RX' | Out-Null
        # 4. Children inherit from the folder again (drops old explicit write rules)
        Get-ChildItem -LiteralPath $p -Force -ErrorAction SilentlyContinue | ForEach-Object {
            & icacls.exe $_.FullName /reset /T /C /Q | Out-Null
        }
        Write-Host 'ACL applied.' -ForegroundColor Green
    }

    $bad = @(Get-WritableByOthers -Target $p)
    if ($bad.Count -eq 0) {
        Write-Host 'OK: only SYSTEM/Administrators can write.' -ForegroundColor Green
    }
    else {
        $failed = $true
        Write-Host ('PROBLEM: {0} entries allow write for other accounts:' -f $bad.Count) -ForegroundColor Red
        $bad | Select-Object -First 20 | ForEach-Object { Write-Host ('  ' + $_) }
    }
}

if ($failed) { exit 1 }
