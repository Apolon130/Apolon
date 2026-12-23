#Requires -Version 5.1
param(
    [string]$ProjectRoot = '',
    [string]$SourceDir = '',
    [string]$LibraryDir = '',
    [string]$LibraryInstallerFile = '',
    [string]$LibraryInstallerArgs = '',
    [switch]$Build,
    [switch]$SkipSilentApps,
    [switch]$SetWinlogonShell,
    [switch]$RunChecks
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Write-Host '=== RustWinShell All-In-One Auto: Повна автоматизація (підсилена версія) ===' -ForegroundColor Cyan

function Resolve-ScriptSafe {
    param(
        [Parameter(Mandatory = $true)][string]$ScriptName,
        [string[]]$SearchDirs
    )
    foreach ($dir in ($SearchDirs | Where-Object { -not [string]::IsNullOrWhiteSpace($_) } | Select-Object -Unique)) {
        try {
            $cand = Join-Path -Path $dir -ChildPath $ScriptName
            if (Test-Path -Path $cand -PathType Leaf -ErrorAction SilentlyContinue) {
                return (Resolve-Path -Path $cand).Path
            }
        }
        catch {
            continue
        }
    }
    return $null
}

$scriptSearchDirs = @((Get-Location).Path)
if (-not [string]::IsNullOrWhiteSpace($PSScriptRoot)) {
    $scriptSearchDirs = @($PSScriptRoot) + $scriptSearchDirs
}
if (-not [string]::IsNullOrWhiteSpace($ProjectRoot)) {
    $scriptSearchDirs += @($ProjectRoot, (Join-Path -Path $ProjectRoot -ChildPath 'Scripts'))
}

if ($Build) {
    if ([string]::IsNullOrWhiteSpace($ProjectRoot)) {
        $ProjectRoot = (Get-Location).Path
    }
    if (-not (Test-Path -Path $ProjectRoot -PathType Container)) {
        throw "Каталог проєкту не знайдено: $ProjectRoot"
    }

    $stagedTemp = Join-Path -Path $ProjectRoot -ChildPath 'RustOS'
    $buildScript = Resolve-ScriptSafe -ScriptName 'Build-And-Stage-RustOS-v2.ps1' -SearchDirs $scriptSearchDirs
    if (-not $buildScript) {
        throw "Не знайдено Build-And-Stage-RustOS-v2.ps1."
    }

    Write-Host "Запуск збірки через: $buildScript" -ForegroundColor Yellow
    & $buildScript -ProjectRoot $ProjectRoot -StageDir $stagedTemp

    if ([string]::IsNullOrWhiteSpace($SourceDir)) {
        $SourceDir = $stagedTemp
    }
}

$installScript = Resolve-ScriptSafe -ScriptName 'Install-RustWinShell-Auto.ps1' -SearchDirs $scriptSearchDirs
if (-not $installScript) {
    $installScript = Resolve-ScriptSafe -ScriptName 'Install-RustWinShell-v3.ps1' -SearchDirs $scriptSearchDirs
}
if (-not $installScript) {
    throw "Не знайдено Install-RustWinShell-Auto.ps1 поруч зі скриптом."
}

$installParams = @{}
if (-not [string]::IsNullOrWhiteSpace($SourceDir)) {
    $installParams['SourceDir'] = $SourceDir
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
if ($SkipSilentApps) {
    $installParams['SkipSilentApps'] = $true
}
if ($SetWinlogonShell) {
    $installParams['SetWinlogonShell'] = $true
}

Write-Host "Запуск розгортання через: $installScript" -ForegroundColor Yellow
& $installScript @installParams

if ($RunChecks) {
    $testScript = Resolve-ScriptSafe -ScriptName 'Test-RustOS-VM-v2.ps1' -SearchDirs $scriptSearchDirs
    if ($testScript) {
        Write-Host "Запуск перевірок через: $testScript" -ForegroundColor Cyan
        try {
            & $testScript
        }
        catch {
            Write-Warning "Перевірка Test-RustOS-VM-v2.ps1 завершилася з попередженням: $($_.Exception.Message)"
        }
    }
    else {
        Write-Warning "Test-RustOS-VM-v2.ps1 не знайдено — перевірку пропущено."
    }
}
