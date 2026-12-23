#Requires -Version 5.1
<#
 Збирає власний ISO Windows 10 LTSC з вбудованим C:\RustOS без NTLite (DISM + oscdimg).
 Запускати на Windows від імені адміністратора. Потрібні: оригінальний ISO LTSC,
 каталог PayloadDir (результат Build-And-Stage-RustOS-v2.ps1) і oscdimg.exe з Windows ADK
 (Deployment Tools). Файл sources\install.wim має бути WIM (не ESD).
#>
param(
    [Parameter(Mandatory = $true)][string]$SourceIso,
    [Parameter(Mandatory = $true)][string]$PayloadDir,
    [string]$OutputIso = '',
    [int]$ImageIndex = 1,
    [string]$WorkDir = (Join-Path $env:TEMP 'RustOS-ISO-Work'),
    [string]$OscdimgPath = '',
    [switch]$SetWinlogonShell
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) { throw 'Запустіть PowerShell від імені адміністратора.' }
if (-not (Test-Path $SourceIso -PathType Leaf)) { throw "ISO не знайдено: $SourceIso" }
if (-not (Test-Path (Join-Path $PayloadDir 'rust_win_shell.exe') -PathType Leaf)) { throw "У $PayloadDir немає rust_win_shell.exe" }
if ([string]::IsNullOrWhiteSpace($OutputIso)) {
    $OutputIso = Join-Path (Split-Path -Parent (Resolve-Path $SourceIso).Path) 'Win10-LTSC-RustOS.iso'
}

if ([string]::IsNullOrWhiteSpace($OscdimgPath)) {
    $cands = @(
        "${env:ProgramFiles(x86)}\Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe",
        "${env:ProgramFiles}\Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe"
    )
    $OscdimgPath = $cands | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if ([string]::IsNullOrWhiteSpace($OscdimgPath) -or -not (Test-Path $OscdimgPath)) {
    throw 'oscdimg.exe не знайдено. Встановіть Windows ADK (Deployment Tools) або вкажіть -OscdimgPath.'
}

$isoDir = Join-Path $WorkDir 'iso'
$mntDir = Join-Path $WorkDir 'mnt'
if (Test-Path $WorkDir) { Remove-Item $WorkDir -Recurse -Force }
New-Item -ItemType Directory -Path $isoDir, $mntDir -Force | Out-Null

$mounted = $false
$imgMounted = $false
try {
    Write-Host 'Копіюю вміст ISO...' -ForegroundColor Cyan
    $img = Mount-DiskImage -ImagePath (Resolve-Path $SourceIso).Path -PassThru
    $mounted = $true
    $drive = ($img | Get-Volume).DriveLetter + ':\'
    robocopy $drive $isoDir /E /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "robocopy завершився з кодом $LASTEXITCODE" }
    Dismount-DiskImage -ImagePath (Resolve-Path $SourceIso).Path | Out-Null
    $mounted = $false
    Get-ChildItem $isoDir -Recurse -Force | ForEach-Object { $_.Attributes = $_.Attributes -band (-bnot [IO.FileAttributes]::ReadOnly) }

    $wim = Join-Path $isoDir 'sources\install.wim'
    if (-not (Test-Path $wim)) { throw 'sources\install.wim не знайдено (ESD не підтримується).' }

    Write-Host "Монтую образ (індекс $ImageIndex)..." -ForegroundColor Cyan
    & dism.exe /Mount-Image /ImageFile:$wim /Index:$ImageIndex /MountDir:$mntDir
    if ($LASTEXITCODE -ne 0) { throw "DISM Mount-Image: код $LASTEXITCODE" }
    $imgMounted = $true

    Write-Host 'Інтегрую C:\RustOS...' -ForegroundColor Cyan
    $dst = Join-Path $mntDir 'RustOS'
    New-Item -ItemType Directory -Path (Join-Path $dst 'Scripts') -Force | Out-Null
    robocopy (Resolve-Path $PayloadDir).Path $dst /E /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "robocopy payload: код $LASTEXITCODE" }
    foreach ($f in @('Install-RustWinShell-Auto.ps1', 'Invoke-RustOS-NTLite-PostSetup.ps1', 'Run-RustOS-NTLite.cmd', 'Revert-To-Explorer-v2.ps1', 'Test-RustOS-VM-v2.ps1')) {
        $found = Get-ChildItem -Path @($PayloadDir, $PSScriptRoot, (Join-Path $PSScriptRoot '..\ntlite')) -Filter $f -File -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($found) { Copy-Item $found.FullName (Join-Path $dst 'Scripts') -Force }
        else { Write-Warning "Не знайдено $f" }
    }

    Write-Host 'Створюю SetupComplete.cmd...' -ForegroundColor Cyan
    $scriptsDir = Join-Path $mntDir 'Windows\Setup\Scripts'
    New-Item -ItemType Directory -Path $scriptsDir -Force | Out-Null
    $extra = ''
    if ($SetWinlogonShell) { $extra = ' -SetWinlogonShell' }
    $cmd = "@echo off`r`n`"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe`" -NoProfile -ExecutionPolicy Bypass -File `"C:\RustOS\Scripts\Invoke-RustOS-NTLite-PostSetup.ps1`" -PayloadRoot `"C:\RustOS`"$extra >> `"C:\RustOS\Scripts\setupcomplete.log`" 2>&1`r`n"
    $setupComplete = Join-Path $scriptsDir 'SetupComplete.cmd'
    if (Test-Path $setupComplete) {
        Add-Content -Path $setupComplete -Value $cmd -Encoding ASCII
    }
    else {
        Set-Content -Path $setupComplete -Value $cmd -Encoding ASCII
    }

    Write-Host 'Зберігаю зміни в WIM...' -ForegroundColor Cyan
    & dism.exe /Unmount-Image /MountDir:$mntDir /Commit
    if ($LASTEXITCODE -ne 0) { throw "DISM Unmount-Image: код $LASTEXITCODE" }
    $imgMounted = $false

    Write-Host 'Збираю ISO (BIOS+UEFI)...' -ForegroundColor Cyan
    $etfs = Join-Path $isoDir 'boot\etfsboot.com'
    $efi = Join-Path $isoDir 'efi\microsoft\boot\efisys.bin'
    if (-not ((Test-Path $etfs) -and (Test-Path $efi))) { throw 'Не знайдено boot\etfsboot.com або efi\microsoft\boot\efisys.bin.' }
    $bootdata = "2#p0,e,b`"$etfs`"#pEF,e,b`"$efi`""
    & $OscdimgPath -m -o -u2 -udfver102 "-bootdata:$bootdata" -l"RUSTOS_LTSC" $isoDir $OutputIso
    if ($LASTEXITCODE -ne 0) { throw "oscdimg: код $LASTEXITCODE" }
    Write-Host "Готово: $OutputIso" -ForegroundColor Green
}
finally {
    if ($imgMounted) { & dism.exe /Unmount-Image /MountDir:$mntDir /Discard | Out-Null }
    if ($mounted) { Dismount-DiskImage -ImagePath (Resolve-Path $SourceIso).Path | Out-Null }
}
