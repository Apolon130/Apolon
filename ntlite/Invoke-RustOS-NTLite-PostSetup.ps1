#Requires -Version 5.1
param(
    [string]$PayloadRoot = '',
    [string]$LibraryDir = '',
    [string]$LibraryInstallerFile = '',
    [string]$LibraryInstallerArgs = '',
    [switch]$SetWinlogonShell
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$logDir = 'C:\RustOS\Scripts'
New-Item -Path $logDir -ItemType Directory -Force | Out-Null
$logPath = Join-Path -Path $logDir -ChildPath 'ntlite-postsetup.log'

function Write-Log {
    param([string]$Message)
    $line = "[{0}] {1}" -f (Get-Date -Format 'yyyy-MM-dd HH:mm:ss'), $Message
    Write-Host $line
    Add-Content -Path $logPath -Value $line -Encoding UTF8
}

Write-Log "Початок пост-інсталяції RustWinShell (NTLite Post-Setup)..."

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if ([string]::IsNullOrWhiteSpace($PayloadRoot)) {
    $candidates = @()
    if (-not [string]::IsNullOrWhiteSpace($scriptDir)) {
        $candidates += @($scriptDir, (Split-Path -Parent $scriptDir))
    }
    $candidates += @('C:\RustOS', (Get-Location).Path)

    foreach ($cand in ($candidates | Select-Object -Unique)) {
        if (-not [string]::IsNullOrWhiteSpace($cand) -and (Test-Path -Path (Join-Path -Path $cand -ChildPath 'rust_win_shell.exe') -PathType Leaf -ErrorAction SilentlyContinue)) {
            $PayloadRoot = (Resolve-Path -Path $cand).Path
            break
        }
    }
}

if ([string]::IsNullOrWhiteSpace($PayloadRoot) -or -not (Test-Path -Path (Join-Path -Path $PayloadRoot -ChildPath 'rust_win_shell.exe') -PathType Leaf)) {
    throw "Не знайдено каталогу з rust_win_shell.exe для пост-інсталяції NTLite."
}

$installScript = Join-Path -Path $scriptDir -ChildPath 'Install-RustWinShell-Auto.ps1'
if (-not (Test-Path -Path $installScript -PathType Leaf)) {
    $installScript = 'C:\RustOS\Scripts\Install-RustWinShell-Auto.ps1'
}
if (-not (Test-Path -Path $installScript -PathType Leaf)) {
    throw "Не знайдено Install-RustWinShell-Auto.ps1."
}

$installParams = @{
    SourceDir = $PayloadRoot
}
if (-not [string]::IsNullOrWhiteSpace($LibraryDir)) {
    $installParams['LibraryDir'] = $LibraryDir
}
if (-not [string]::IsNullOrWhiteSpace($LibraryInstallerFile)) {
    $installParams['LibraryInstallerFile'] = $LibraryInstallerFile
}
if (-not [string]::IsNullOrWhiteSpace($LibraryInstallerArgs)) {
    $installParams['LibraryInstallerArgs'] = $LibraryInstallerArgs
}
if ($SetWinlogonShell) {
    $installParams['SetWinlogonShell'] = $true
}

Write-Log "Виклик $installScript..."
& $installScript @installParams
Write-Log "Пост-інсталяцію RustWinShell завершено."
