#Requires -Version 5.1
<#
 Діагностика ігрових лаунчерів. ТІЛЬКИ ЧИТАЄ дані, нічого не змінює і не надсилає.
 Створює текстовий звіт на Робочому столі: які лаунчери встановлено, де їхні дані і скільки там ігор.
 Звіт містить назви встановлених ігор і шляхи (ім'я користувача замінюється на <USER>).
 Перегляньте його перед тим, як комусь надсилати.
#>
param(
    [string]$OutFile = (Join-Path ([Environment]::GetFolderPath('Desktop')) 'GameLaunchers-Report.txt')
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
function Add-Section { param([string]$Title) Add-Line ''; Add-Line "=== $Title ===" }

function Show-Dir {
    param([string]$Path, [int]$Max = 15)
    if (-not (Test-Path -LiteralPath $Path)) { Add-Line "немає: $Path"; return }
    $items = @(Get-ChildItem -LiteralPath $Path -Force | Select-Object -First $Max)
    $total = @(Get-ChildItem -LiteralPath $Path -Force).Count
    Add-Line "є: $Path (елементів: $total)"
    foreach ($i in $items) { Add-Line "    $($i.Name)" }
}

Add-Line "Звіт створено: $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
$os = Get-CimInstance Win32_OperatingSystem
Add-Line "ОС: $($os.Caption) build $($os.BuildNumber)"

# ---------------- Steam ----------------
Add-Section 'Steam'
$steam = (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Valve\Steam').InstallPath
if (-not $steam) { $steam = (Get-ItemProperty 'HKCU:\Software\Valve\Steam').SteamPath }
if ($steam) {
    $steam = $steam -replace '/', '\'
    Add-Line "Встановлено: $steam"
    $roots = New-Object System.Collections.Generic.List[string]
    [void]$roots.Add($steam)
    $vdf = Join-Path $steam 'steamapps\libraryfolders.vdf'
    if (Test-Path $vdf) {
        foreach ($m in [regex]::Matches((Get-Content -Path $vdf -Raw), '"path"\s+"([^"]+)"')) {
            [void]$roots.Add(($m.Groups[1].Value -replace '\\\\', '\'))
        }
    }
    foreach ($r in ($roots | Select-Object -Unique)) {
        $apps = Join-Path $r 'steamapps'
        $acf = @(Get-ChildItem -Path $apps -Filter 'appmanifest_*.acf' -File)
        Add-Line "Бібліотека: $r (ігор: $($acf.Count))"
        foreach ($f in ($acf | Select-Object -First 10)) {
            $txt = Get-Content -Path $f.FullName -Raw
            $name = [regex]::Match($txt, '"name"\s+"([^"]+)"').Groups[1].Value
            $dir = [regex]::Match($txt, '"installdir"\s+"([^"]+)"').Groups[1].Value
            Add-Line "    $name | $dir | $($f.Name)"
        }
    }
    $cache = Join-Path $steam 'appcache\librarycache'
    if (Test-Path $cache) { Add-Line "Кеш обкладинок: $cache (файлів: $(@(Get-ChildItem $cache -File).Count))" }
} else { Add-Line 'Steam не знайдено' }

# ---------------- Epic ----------------
Add-Section 'Epic Games'
$epicDir = Join-Path $env:ProgramData 'Epic\EpicGamesLauncher\Data\Manifests'
if (Test-Path $epicDir) {
    $items = @(Get-ChildItem -Path $epicDir -Filter '*.item' -File)
    Add-Line "Маніфести: $epicDir (ігор: $($items.Count))"
    foreach ($f in ($items | Select-Object -First 10)) {
        $j = Get-Content -Path $f.FullName -Raw | ConvertFrom-Json
        Add-Line "    $($j.DisplayName) | $($j.InstallLocation) | $($j.LaunchExecutable) | $($j.AppName)"
    }
} else { Add-Line 'Epic не знайдено' }

# ---------------- GOG ----------------
Add-Section 'GOG'
$gog = @(Get-ChildItem 'HKLM:\SOFTWARE\WOW6432Node\GOG.com\Games')
if ($gog.Count -gt 0) {
    Add-Line "Ігор у реєстрі: $($gog.Count)"
    foreach ($g in ($gog | Select-Object -First 10)) {
        $p = Get-ItemProperty -Path $g.PSPath
        Add-Line "    $($p.gameName) | $($p.path) | $($p.exe) | id=$($g.PSChildName)"
    }
} else { Add-Line 'Ігор GOG у реєстрі немає' }
$galaxy = (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\GOG.com\GalaxyClient\paths').client
if ($galaxy) { Add-Line "GOG Galaxy: $galaxy" }

# ---------------- Ubisoft ----------------
Add-Section 'Ubisoft Connect'
$ubi = @(Get-ChildItem 'HKLM:\SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs')
if ($ubi.Count -gt 0) {
    Add-Line "Ігор у реєстрі: $($ubi.Count)"
    foreach ($u in ($ubi | Select-Object -First 10)) {
        Add-Line "    id=$($u.PSChildName) | $((Get-ItemProperty $u.PSPath).InstallDir)"
    }
} else { Add-Line 'Ігор Ubisoft у реєстрі немає' }

# ---------------- EA ----------------
Add-Section 'EA app / Origin'
Show-Dir (Join-Path $env:ProgramData 'EA Desktop') 10
Show-Dir (Join-Path $env:ProgramData 'Origin\LocalContent') 10
$ea = @(Get-ChildItem 'HKLM:\SOFTWARE\WOW6432Node\EA Games')
foreach ($e in ($ea | Select-Object -First 10)) { Add-Line "    реєстр: $($e.PSChildName) | $((Get-ItemProperty $e.PSPath).'Install Dir')" }

# ---------------- Riot ----------------
Add-Section 'Riot Games'
Show-Dir (Join-Path $env:ProgramData 'Riot Games') 15
$riotJson = Join-Path $env:ProgramData 'Riot Games\RiotClientInstalls.json'
if (Test-Path $riotJson) { Add-Line "RiotClientInstalls.json:"; Add-Line ((Get-Content $riotJson -Raw)) }
Show-Dir (Join-Path $env:ProgramData 'Riot Games\Metadata') 10

# ---------------- Battle.net ----------------
Add-Section 'Battle.net'
Show-Dir (Join-Path $env:ProgramData 'Battle.net') 10
$pdb = Join-Path $env:ProgramData 'Battle.net\Agent\product.db'
if (Test-Path $pdb) { Add-Line "product.db: $((Get-Item $pdb).Length) байт" }
foreach ($b in @(Get-ChildItem 'HKLM:\SOFTWARE\WOW6432Node\Blizzard Entertainment')) { Add-Line "    реєстр Blizzard: $($b.PSChildName)" }

# ---------------- Xbox / Game Pass ----------------
Add-Section 'Xbox / Game Pass'
foreach ($d in (Get-PSDrive -PSProvider FileSystem)) {
    $x = Join-Path $d.Root 'XboxGames'
    if (Test-Path $x) { Show-Dir $x 10 }
}
Add-Line ("Служба Gaming Services: " + [string](Get-Service GamingServices).Status)

# ---------------- Загальний запас ----------------
Add-Section 'Загальне: встановлені програми та меню Пуск'
$uninstallPaths = @(
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$all = @($uninstallPaths | ForEach-Object { Get-ItemProperty -Path $_ } | Where-Object { $_.DisplayName })
Add-Line "Усього записів Uninstall: $($all.Count)"
$pub = 'Valve|Epic Games|Ubisoft|Electronic Arts|Blizzard|Riot|GOG|Bethesda|CD PROJEKT|Rockstar|2K|Square Enix|Wargaming|Activision|Paradox|Devolver|Gaijin|Bohemia|Larian'
$games = @($all | Where-Object { $_.Publisher -match $pub } | Sort-Object DisplayName -Unique)
Add-Line "Імовірні ігри за видавцем: $($games.Count)"
foreach ($g in ($games | Select-Object -First 25)) { Add-Line "    $($g.DisplayName) | $($g.Publisher) | $($g.InstallLocation)" }
$sm = @(
    (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'),
    (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs')
)
$lnk = 0
foreach ($s in $sm) { $lnk += @(Get-ChildItem -Path $s -Filter '*.lnk' -Recurse -File).Count }
Add-Line "Ярликів у меню Пуск: $lnk"

Set-Content -Path $OutFile -Value $script:lines -Encoding UTF8
Write-Host ''
Write-Host "Готово. Звіт збережено: $OutFile" -ForegroundColor Green
