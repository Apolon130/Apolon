#Requires -Version 5.1
param(
    [string]$SourceDir = '',
    [string]$LibraryDir = '',
    [string]$LibraryInstallerFile = '',
    [string]$LibraryInstallerArgs = '',
    [switch]$SkipSilentApps,
    [switch]$SetWinlogonShell,
    [switch]$KeepInstallersInApps,
    [switch]$SkipHarden,
    [int]$InstallerTimeoutSec = 600
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

Write-Host '=== RustWinShell Auto: Автоматичне розгортання C:\RustOS та встановлення rustwtm і rusfiles ===' -ForegroundColor Cyan

function Test-SamePath {
    param([string]$A, [string]$B)
    try {
        $ra = [System.IO.Path]::GetFullPath($A).TrimEnd('\')
        $rb = [System.IO.Path]::GetFullPath($B).TrimEnd('\')
        return ($ra -ieq $rb)
    }
    catch { return $false }
}

function Copy-DirectoryContentsSafe {
    param(
        [Parameter(Mandatory = $true)][string]$FromDir,
        [Parameter(Mandatory = $true)][string]$ToDir
    )
    if (-not (Test-Path -Path $FromDir -PathType Container)) {
        return
    }
    if (Test-SamePath $FromDir $ToDir) {
        return
    }
    New-Item -Path $ToDir -ItemType Directory -Force | Out-Null
    $items = Get-ChildItem -Path $FromDir -Force -ErrorAction SilentlyContinue
    if (-not $items -or @($items).Count -eq 0) {
        return
    }
    foreach ($item in $items) {
        Copy-Item -Path $item.FullName -Destination $ToDir -Recurse -Force
    }
}

function Invoke-InstallerSafe {
    param(
        [Parameter(Mandatory = $true)][string]$Label,
        [Parameter(Mandatory = $true)][string]$FilePath,
        [string]$ExeArgs = '/S',
        [string]$MsiArgs = '/qn /norestart'
    )
    if (-not (Test-Path -Path $FilePath -PathType Leaf)) {
        Write-Warning "[$Label] Файл не знайдено: $FilePath"
        return
    }

    $extLower = [System.IO.Path]::GetExtension($FilePath).ToLowerInvariant()
    Write-Host "Автоматичний запуск [$Label] -> $([System.IO.Path]::GetFileName($FilePath))..." -ForegroundColor Yellow

    try {
        if ($extLower -eq '.msi') {
            $argList = @('/i', "`"$FilePath`"")
            if (-not [string]::IsNullOrWhiteSpace($MsiArgs)) {
                $argList += ($MsiArgs -split '\s+' | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
            }
            $proc = Start-Process -FilePath 'msiexec.exe' -ArgumentList $argList -PassThru
        }
        else {
            $argList = @()
            if (-not [string]::IsNullOrWhiteSpace($ExeArgs)) {
                $argList = @($ExeArgs -split '\s+' | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
            }
            if (@($argList).Count -gt 0) {
                $proc = Start-Process -FilePath $FilePath -ArgumentList $argList -PassThru
            }
            else {
                $proc = Start-Process -FilePath $FilePath -PassThru
            }
        }

        # Відомий нюанс PowerShell 5.1: без кешування дескриптора ExitCode може повернути $null (тоді [int] дає 0 = «успіх»).
        $null = $proc.Handle
        if (-not $proc.WaitForExit($InstallerTimeoutSec * 1000)) {
            Write-Warning "[$Label] перевищено таймаут $InstallerTimeoutSec с - процес зупинено (інсталятор, ймовірно, не підтримує тихий режим)."
            try { $proc.Kill() } catch { }
            return
        }

        $code = [int]$proc.ExitCode
        if ($code -eq 0 -or $code -eq 3010) {
            Write-Host "Завершено [$Label] з кодом виходу: $code" -ForegroundColor Green
        }
        else {
            Write-Warning "[$Label] завершився з ненульовим кодом виходу: $code (перевірте ключі тихої установки)."
        }
    }
    catch {
        Write-Warning "Помилка під час запуску [$Label] ($FilePath): $($_.Exception.Message)"
    }
}

# 1. Надійний пошук каталогу джерела без падіння на недоступних дисках
if ([string]::IsNullOrWhiteSpace($SourceDir)) {
    foreach ($drv in (Get-PSDrive -PSProvider FileSystem -ErrorAction SilentlyContinue)) {
        try {
            if ([string]::IsNullOrWhiteSpace($drv.Root)) { continue }
            $cand = Join-Path -Path $drv.Root -ChildPath 'RustOS'
            if (Test-Path -Path (Join-Path -Path $cand -ChildPath 'rust_win_shell.exe') -PathType Leaf -ErrorAction SilentlyContinue) {
                $SourceDir = $cand
                break
            }
        }
        catch {
            continue
        }
    }

    if ([string]::IsNullOrWhiteSpace($SourceDir)) {
        $searchBases = @((Get-Location).Path)
        if (-not [string]::IsNullOrWhiteSpace($PSScriptRoot)) {
            $searchBases += $PSScriptRoot
        }
        foreach ($base in ($searchBases | Select-Object -Unique)) {
            $c1 = Join-Path -Path $base -ChildPath 'rust_win_shell.exe'
            $c2 = Join-Path -Path $base -ChildPath 'RustOS\rust_win_shell.exe'
            if (Test-Path -Path $c1 -PathType Leaf -ErrorAction SilentlyContinue) {
                $SourceDir = (Resolve-Path -Path $base).Path
                break
            }
            if (Test-Path -Path $c2 -PathType Leaf -ErrorAction SilentlyContinue) {
                $SourceDir = (Resolve-Path -Path (Join-Path -Path $base -ChildPath 'RustOS')).Path
                break
            }
        }
    }
}

if ([string]::IsNullOrWhiteSpace($SourceDir) -or -not (Test-Path -Path (Join-Path -Path $SourceDir -ChildPath 'rust_win_shell.exe') -PathType Leaf)) {
    throw "Не знайдено каталогу з rust_win_shell.exe. Вкажіть параметр -SourceDir <шлях>."
}

$SourceDir = (Resolve-Path -Path $SourceDir).Path
Write-Host "Джерело розгортання: $SourceDir" -ForegroundColor Cyan

# 2. Підготовка структури C:\RustOS
foreach ($d in @('C:\RustOS', 'C:\RustOS\fonts', 'C:\RustOS\Apps', 'C:\RustOS\Scripts')) {
    New-Item -Path $d -ItemType Directory -Force | Out-Null
}

foreach ($fileName in @('rust_win_shell.exe', 'rustos_init.exe', 'rust_game_boost.exe', 'widgets.json', 'config.json', 'wallpaper.jpg')) {
    $srcFile = Join-Path -Path $SourceDir -ChildPath $fileName
    $dstFile = Join-Path -Path 'C:\RustOS' -ChildPath $fileName
    if ((Test-Path -Path $srcFile -PathType Leaf) -and -not (Test-SamePath $srcFile $dstFile)) {
        Copy-Item -Path $srcFile -Destination (Join-Path -Path 'C:\RustOS' -ChildPath $fileName) -Force
    }
}

$srcFont = Join-Path -Path $SourceDir -ChildPath 'fonts\ui.ttf'
if ((Test-Path -Path $srcFont -PathType Leaf) -and -not (Test-SamePath $srcFont 'C:\RustOS\fonts\ui.ttf')) {
    Copy-Item -Path $srcFont -Destination 'C:\RustOS\fonts\ui.ttf' -Force
}

Copy-DirectoryContentsSafe -FromDir (Join-Path -Path $SourceDir -ChildPath 'Apps') -ToDir 'C:\RustOS\Apps'

# 3. Автоматичне завантаження програмної бібліотеки у C:\RustOS\Apps
$libCandidates = @()
if (-not [string]::IsNullOrWhiteSpace($LibraryDir)) {
    $libCandidates += $LibraryDir
}
$libCandidates += @(
    (Join-Path -Path $SourceDir -ChildPath 'Library'),
    (Join-Path -Path $SourceDir -ChildPath 'ProgramLibrary'),
    (Join-Path -Path $SourceDir -ChildPath 'AppsLibrary')
)

foreach ($libCand in ($libCandidates | Select-Object -Unique)) {
    if (-not [string]::IsNullOrWhiteSpace($libCand) -and (Test-Path -Path $libCand -PathType Container)) {
        Write-Host "Автоматичне завантаження програмної бібліотеки з: $libCand -> C:\RustOS\Apps" -ForegroundColor Cyan
        Copy-DirectoryContentsSafe -FromDir $libCand -ToDir 'C:\RustOS\Apps'
    }
}

# 4. Автоматичний тихий запуск інсталятора бібліотеки та цільових програм rustwtm і rusfiles
if (-not $SkipSilentApps) {
    $libSearchRoots = @()
    if (-not [string]::IsNullOrWhiteSpace($LibraryDir)) {
        $libSearchRoots += $LibraryDir
    }
    $libSearchRoots += @(
        (Join-Path -Path $SourceDir -ChildPath 'Library'),
        (Join-Path -Path $SourceDir -ChildPath 'ProgramLibrary'),
        (Join-Path -Path $SourceDir -ChildPath 'AppsLibrary'),
        'C:\RustOS\Apps'
    )

    $specificInstaller = $null
    if (-not [string]::IsNullOrWhiteSpace($LibraryInstallerFile)) {
        foreach ($rootCand in ($libSearchRoots | Select-Object -Unique)) {
            if (-not [string]::IsNullOrWhiteSpace($rootCand) -and (Test-Path -Path $rootCand -PathType Container)) {
                $candExact = Join-Path -Path $rootCand -ChildPath $LibraryInstallerFile
                if (Test-Path -Path $candExact -PathType Leaf -ErrorAction SilentlyContinue) {
                    $specificInstaller = Get-Item -Path $candExact
                    break
                }
                $candWild = Get-ChildItem -Path $rootCand -Filter $LibraryInstallerFile -File -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
                if ($candWild) {
                    $specificInstaller = $candWild
                    break
                }
            }
        }
    }
    else {
        $defaultLibPatterns = @('dxwebsetup.exe', 'DXSETUP.exe', '*directx*.exe', '*directx*.msi', '*redist*.exe', '*library*.exe', '*library*.msi')
        foreach ($rootCand in ($libSearchRoots | Select-Object -Unique)) {
            if (-not [string]::IsNullOrWhiteSpace($rootCand) -and (Test-Path -Path $rootCand -PathType Container)) {
                foreach ($pat in $defaultLibPatterns) {
                    $found = Get-ChildItem -Path $rootCand -Filter $pat -File -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
                    if ($found) {
                        $specificInstaller = $found
                        break
                    }
                }
            }
            if ($specificInstaller) { break }
        }
    }

    if ($specificInstaller) {
        $ext = $specificInstaller.Extension.ToLowerInvariant()
        $resolvedArgs = $LibraryInstallerArgs
        if ([string]::IsNullOrWhiteSpace($resolvedArgs)) {
            $nameLower = $specificInstaller.Name.ToLowerInvariant()
            if ($ext -eq '.msi') {
                $resolvedArgs = '/qn /norestart'
            }
            elseif ($nameLower -like '*dxwebsetup*') {
                $resolvedArgs = '/Q'
            }
            elseif ($nameLower -like '*dxsetup*') {
                $resolvedArgs = '/silent'
            }
            else {
                $resolvedArgs = '/S'
            }
        }

        Invoke-InstallerSafe -Label "Library:$($specificInstaller.Name)" -FilePath $specificInstaller.FullName -ExeArgs $resolvedArgs -MsiArgs $resolvedArgs
    }
    elseif (-not [string]::IsNullOrWhiteSpace($LibraryInstallerFile)) {
        Write-Warning "Вказаний інсталятор бібліотеки '$LibraryInstallerFile' не знайдено."
    }

    $appsDir = 'C:\RustOS\Apps'
    $stagedInstallersDir = 'C:\RustOS\Scripts\_installers'
    New-Item -Path $stagedInstallersDir -ItemType Directory -Force | Out-Null

    $targetApps = @(
        @{ Name = 'rustwtm';  Patterns = @('rustwtm*.exe', 'rustwtm*.msi');  ArgsExe = '/S'; ArgsMsi = '/qn /norestart' }
        @{ Name = 'rusfiles'; Patterns = @('rusfiles*.exe', 'rusfiles*.msi'); ArgsExe = '/S'; ArgsMsi = '/qn /norestart' }
    )

    foreach ($app in $targetApps) {
        $foundFile = $null
        foreach ($pat in $app.Patterns) {
            $match = Get-ChildItem -Path $appsDir -Filter $pat -File -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($match) {
                $foundFile = $match
                break
            }
        }

        if (-not $foundFile) {
            Write-Host "Пропущено [$($app.Name)]: інсталятор/бінарник не знайдено у $appsDir." -ForegroundColor DarkGray
            continue
        }

        $workPath = $foundFile.FullName
        if (-not $KeepInstallersInApps) {
            $movedPath = Join-Path -Path $stagedInstallersDir -ChildPath $foundFile.Name
            Move-Item -Path $foundFile.FullName -Destination $movedPath -Force
            $workPath = $movedPath
        }

        Invoke-InstallerSafe -Label $app.Name -FilePath $workPath -ExeArgs $app.ArgsExe -MsiArgs $app.ArgsMsi
    }
}

# 5. Опційне призначення оболонки у Winlogon (з перевіркою та резервною копією)
if ($SetWinlogonShell) {
    $isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if (-not $isAdmin) {
        throw "Для зміни HKLM\...\Winlogon\Shell запустіть PowerShell від імені адміністратора."
    }
    # Якщо є наглядач rustos_init, ставимо його як Shell: він перезапускає оболонку і повертає Explorer після збоїв.
    $shellExe = 'C:\RustOS\rust_win_shell.exe'
    if (Test-Path -Path 'C:\RustOS\rustos_init.exe' -PathType Leaf) { $shellExe = 'C:\RustOS\rustos_init.exe' }
    if (-not (Test-Path -Path $shellExe -PathType Leaf)) {
        throw "Оболонку не змінено: $shellExe відсутній (інакше після входу буде чорний екран)."
    }
    $winlogonPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'
    $prev = (Get-ItemProperty -Path $winlogonPath -Name 'Shell' -ErrorAction SilentlyContinue).Shell
    if ([string]::IsNullOrWhiteSpace($prev)) { $prev = 'explorer.exe' }
    $backup = 'C:\RustOS\Scripts\shell-backup.txt'
    if ((-not (Test-Path -Path $backup)) -and ($prev -ne $shellExe)) {
        Set-Content -Path $backup -Value $prev -Encoding ASCII
    }
    Set-ItemProperty -Path $winlogonPath -Name 'Shell' -Value $shellExe
    Write-Host "Встановлено HKLM\...\Winlogon\Shell = $shellExe (попереднє значення: $prev)" -ForegroundColor Green
}
else {
    Write-Host 'Примітка: Winlogon\Shell не змінено (додайте -SetWinlogonShell для призначення оболонки).' -ForegroundColor Yellow
}

# 6. Захист C:\RustOS: писати можуть лише SYSTEM і адміністратори (налаштування користувача: %LOCALAPPDATA%\RustOS)
if (-not $SkipHarden) {
    $hardenScript = Join-Path -Path $PSScriptRoot -ChildPath 'Harden-RustOS-Acl.ps1'
    if (-not (Test-Path -Path $hardenScript -PathType Leaf)) {
        $hardenScript = 'C:\RustOS\Scripts\Harden-RustOS-Acl.ps1'
    }
    if (Test-Path -Path $hardenScript -PathType Leaf) {
        try {
            & $hardenScript
        }
        catch {
            Write-Warning "Не вдалося закрити права на C:\RustOS: $($_.Exception.Message)"
        }
    }
    else {
        Write-Warning 'Harden-RustOS-Acl.ps1 не знайдено: права на C:\RustOS не змінено (запустіть його вручну від адміністратора).'
    }
}

