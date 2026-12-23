#Requires -Version 5.1
<#
 Безпечний скрипт: ТІЛЬКИ ЧИТАЄ. Показує структуру кешу обкладинок Steam
 та перевіряє, чи встановлено інструменти для збірки Rust-проєкту.
 Звіт зберігається на Робочому столі: SteamCovers-Report.txt
#>
param(
    [string]$OutFile = (Join-Path ([Environment]::GetFolderPath('Desktop')) 'SteamCovers-Report.txt')
)

$ErrorActionPreference = 'SilentlyContinue'
$script:lines = New-Object System.Collections.Generic.List[string]

function Add-Line {
    param([string]$Text)
    $t = $Text
    if ($env:USERNAME) { $t = $t -replace [regex]::Escape($env:USERNAME), '<USER>' }
    [void]$script:lines.Add($t)
    Write-Host $t
}

Add-Line "=== Кеш обкладинок Steam ==="
$steam = (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Valve\Steam').InstallPath
if (-not $steam) { $steam = 'C:\Program Files (x86)\Steam' }
$cache = Join-Path $steam 'appcache\librarycache'
Add-Line "Каталог: $cache"

if (Test-Path -LiteralPath $cache) {
    $all = @(Get-ChildItem -LiteralPath $cache -Force)
    $dirs = @($all | Where-Object { $_.PSIsContainer })
    $files = @($all | Where-Object { -not $_.PSIsContainer })
    Add-Line "Елементів: $($all.Count) (тек: $($dirs.Count), файлів: $($files.Count))"
    foreach ($f in ($files | Select-Object -First 10)) { Add-Line "  файл: $($f.Name) | $($f.Length) байт" }
    foreach ($d in ($dirs | Select-Object -First 10)) { Add-Line "  тека: $($d.Name)" }

    $p730 = Join-Path $cache '730'
    if (Test-Path -LiteralPath $p730) {
        Add-Line "Вміст теки 730 (Counter-Strike 2):"
        foreach ($f in (Get-ChildItem -LiteralPath $p730 -Recurse -Force | Select-Object -First 40)) {
            $rel = $f.FullName
            if ($rel.Length -gt $cache.Length) { $rel = $rel.Substring($cache.Length) }
            Add-Line "   $rel | $($f.Length)"
        }
    }
    else {
        Add-Line "Теки 730 немає. Шукаю файли з 730 у назві:"
        foreach ($f in (Get-ChildItem -LiteralPath $cache -Recurse -Force -Filter '*730*' | Select-Object -First 20)) {
            Add-Line "   $($f.FullName) | $($f.Length)"
        }
    }
}
else {
    Add-Line "Каталог не знайдено"
}

Add-Line ""
Add-Line "=== Інструменти збірки ==="
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
foreach ($name in @('rustc', 'cargo', 'rustup', 'git')) {
    $exe = $null
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if ($cmd) { $exe = $cmd.Source }
    elseif (Test-Path (Join-Path $cargoBin "$name.exe")) { $exe = Join-Path $cargoBin "$name.exe" }
    if ($exe) {
        $v = (& $exe --version 2>&1 | Select-Object -First 1)
        Add-Line "${name}: $v"
    }
    else {
        Add-Line "${name}: не знайдено"
    }
}
$rustup = Join-Path $cargoBin 'rustup.exe'
if (Test-Path $rustup) {
    Add-Line ("Активний toolchain: " + (& $rustup show active-toolchain 2>&1 | Select-Object -First 1))
}
$vsw = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path $vsw) {
    $inst = & $vsw -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($inst) { Add-Line "MSVC (компонент C++): знайдено: $inst" }
    else { Add-Line "MSVC (компонент C++): НЕ знайдено (потрібен для збірки)" }
}
else {
    Add-Line "vswhere не знайдено: Visual Studio / Build Tools, імовірно, не встановлені"
}

Set-Content -Path $OutFile -Value $script:lines -Encoding UTF8
Write-Host ''
Write-Host "Готово. Звіт збережено: $OutFile" -ForegroundColor Green
