<#
.SYNOPSIS
  RustOS: окреме встановлення програм через winget (не частина WindowsSetup.ps1).

.DESCRIPTION
  Показує список програм за групами, позначає вже встановлені й ставить лише те, що ви вибрали.
  Нічого не змінює в налаштуваннях Windows. Права адміністратора не потрібні (інсталятори самі попросять UAC, якщо треба).

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File Install-Apps.ps1                 # вікно вибору
  powershell -ExecutionPolicy Bypass -File Install-Apps.ps1 -List           # лише показати каталог і що вже встановлено
  powershell -ExecutionPolicy Bypass -File Install-Apps.ps1 -Recommended    # поставити рекомендований набір без питань
  powershell -ExecutionPolicy Bypass -File Install-Apps.ps1 -Only 'Steam','7-Zip' -DryRun
  powershell -ExecutionPolicy Bypass -File Install-Apps.ps1 -Upgrade        # оновити всі встановлені програми

  -Only      імена (частина назви) або Id winget; -DryRun лише показує команди; -NoGui замість вікна дає текстове меню.
#>
param(
    [string[]]$Only,
    [switch]$Recommended,
    [switch]$List,
    [switch]$Upgrade,
    [switch]$DryRun,
    [switch]$NoGui
)
$ErrorActionPreference = 'Continue'
try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch {}

# Каталог: Група, Назва, Id winget, Рекомендовано
$catalog = @(
    @('Система', 'Everything (швидкий пошук файлів)', 'voidtools.Everything', $true)
    @('Система', '7-Zip (архіватор)', '7zip.7zip', $true)
    @('Система', 'WinRAR (архіватор)', 'RARLab.WinRAR', $false)
    @('Система', 'PowerToys', 'Microsoft.PowerToys', $false)
    @('Система', 'Windows Terminal', 'Microsoft.WindowsTerminal', $false)
    @('Система', 'Process Lasso (керування пріоритетами процесів)', 'BitSum.ProcessLasso', $true)
    @('Система', 'Rufus (завантажувальні флешки)', 'Rufus.Rufus', $false)
    @('Система', 'Visual Studio Code (редактор коду)', 'Microsoft.VisualStudioCode', $false)
    @('Браузери', 'Mozilla Firefox', 'Mozilla.Firefox', $false)
    @('Браузери', 'Google Chrome', 'Google.Chrome', $false)
    @('Браузери', 'Brave', 'Brave.Brave', $false)
    @('Медіа та офіс', 'VLC media player', 'VideoLAN.VLC', $true)
    @('Медіа та офіс', 'Notepad++', 'Notepad++.Notepad++', $true)
    @('Медіа та офіс', 'SumatraPDF (перегляд PDF)', 'SumatraPDF.SumatraPDF', $false)
    @('Медіа та офіс', 'OBS Studio (запис екрана)', 'OBSProject.OBSStudio', $false)
    @('Медіа та офіс', 'ShareX (скріншоти)', 'ShareX.ShareX', $false)
    @('Медіа та офіс', 'mpv (легкий відеоплеєр)', 'shinchiro.mpv', $true)
    @('Оформлення', 'JetBrains Mono Nerd Font (шрифт для терміналу й редакторів)', 'DEVCOM.JetBrainsMonoNerdFont', $true)
    @('Розробка', 'Git (система контролю версій)', 'Git.Git', $true)
    @('Rust-інструменти', 'WezTerm (термінал на Rust)', 'wez.wezterm', $true)
    @('Rust-інструменти', 'Starship (мінімалістичний рядок запрошення)', 'Starship.Starship', $true)
    @('Rust-інструменти', 'bottom (системний монітор у терміналі, команда btm)', 'Clement.bottom', $true)
    @('Rust-інструменти', 'ripgrep (швидкий пошук у файлах, rg)', 'BurntSushi.ripgrep.MSVC', $true)
    @('Rust-інструменти', 'fd (швидкий пошук файлів)', 'sharkdp.fd', $true)
    @('Rust-інструменти', 'bat (cat з підсвічуванням синтаксису)', 'sharkdp.bat', $true)
    @('Rust-інструменти', 'eza (сучасний ls з іконками)', 'eza-community.eza', $true)
    @('Rust-інструменти', 'Nushell (оболонка зі структурованими даними)', 'Nushell.Nushell', $false)
    @('Rust-інструменти', 'Yazi (файловий менеджер у терміналі)', 'sxyazi.yazi', $false)
    @('Rust-інструменти', 'Zed (редактор коду на Rust)', 'ZedIndustries.Zed', $false)
    @('Rust-інструменти', 'RustDesk (віддалений доступ, аналог AnyDesk)', 'RustDesk.RustDesk', $false)
    @('Rust-інструменти', 'zoxide (розумний cd, команда z)', 'ajeetdsouza.zoxide', $true)
    @('Rust-інструменти', 'delta (кольоровий git diff)', 'dandavison.delta', $true)
    @('Rust-інструменти', 'dust (наочний аналіз місця на диску)', 'bootandy.dust', $true)
    @('Спілкування', 'Telegram', 'Telegram.TelegramDesktop', $false)
    @('Спілкування', 'Discord', 'Discord.Discord', $false)
    @('Ігри та мережа', 'Steam', 'Valve.Steam', $false)
    @('Ігри та мережа', 'qBittorrent', 'qBittorrent.qBittorrent', $false)
    @('Ігри та мережа', 'AnyDesk (віддалений доступ)', 'AnyDeskSoftwareGmbH.AnyDesk', $false)
    @('Ігри та мережа', 'Epic Games Launcher', 'EpicGames.EpicGamesLauncher', $false)
    @('Ігри та мережа', 'GOG Galaxy', 'GOG.Galaxy', $false)
    @('Безпека', 'Bitwarden (менеджер паролів)', 'Bitwarden.Bitwarden', $false)
    @('Безпека', 'Malwarebytes (сканер за запитом)', 'Malwarebytes.Malwarebytes', $false)
    @('Діагностика', 'HWiNFO (датчики та характеристики)', 'REALiX.HWiNFO', $false)
    @('Діагностика', 'CrystalDiskInfo (стан дисків)', 'CrystalDewWorld.CrystalDiskInfo', $false)
    @('Діагностика', 'TreeSize Free (що займає місце)', 'JAM-Software.TreeSizeFree', $false)
    @('Діагностика', 'GPU-Z (характеристики відеокарти)', 'TechPowerUp.GPU-Z', $false)
    @('Діагностика', 'MSI Afterburner (моніторинг і розгін GPU)', 'Guru3D.Afterburner', $false)
    @('Діагностика', 'Display Driver Uninstaller (чисте видалення драйверів GPU)', 'Wagnardsoft.DisplayDriverUninstaller', $true)
    @('Діагностика', 'Autoruns (керування автозавантаженням)', 'Microsoft.Sysinternals.Autoruns', $true)
    @('Діагностика', 'BCUninstaller (повне видалення програм)', 'Klocman.BulkCrapUninstaller', $false)
    @('Діагностика', 'OCCT (стрес-тест CPU, GPU, ОЗП, блока живлення)', 'OCBase.OCCT.Personal', $false)
    @('Інше', 'Java 21 (Temurin JRE; Minecraft та Java-програми)', 'EclipseAdoptium.Temurin.21.JRE', $false)
)

$logDir = Join-Path $env:LOCALAPPDATA 'RustOS'
New-Item -ItemType Directory -Path $logDir -Force | Out-Null
$logFile = Join-Path $logDir 'InstallApps.log'
function Write-Log { param([string]$Text) Add-Content -Path $logFile -Value ("{0:yyyy-MM-dd HH:mm:ss}  {1}" -f (Get-Date), $Text) -ErrorAction SilentlyContinue }

if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
    Write-Host -ForegroundColor Red "winget не знайдено."
    Write-Host "Встановіть «Інсталятор застосунків» (App Installer) з Microsoft Store і запустіть скрипт знову."
    Write-Host "Windows 10 потребує версії 1809 або новішої."
    Start-Sleep 5
    exit 1
}

# Що вже встановлено: один виклик winget list.
Write-Host "Перевіряю, що вже встановлено (кілька секунд)..."
$listText = ''
try { $listText = (& winget list --accept-source-agreements 2>$null | Out-String) } catch {}
function Test-Installed { param([string]$Id) return [bool]($listText -match ('(?i)(?<![\w.])' + [regex]::Escape($Id) + '(?![\w.+\-])')) }

$items = @()
foreach ($c in $catalog) {
    $items += [pscustomobject]@{ Group = $c[0]; Name = $c[1]; Id = $c[2]; Default = [bool]$c[3]; Installed = (Test-Installed $c[2]); Checked = $false }
}

function Install-Selected {
    param($Selected)
    $Selected = @($Selected)
    if ($Selected.Count -eq 0) { Write-Host "Нічого не вибрано."; return }
    $ok = 0; $fail = @()
    $i = 0
    foreach ($a in $Selected) {
        $i++
        Write-Progress -Activity 'Встановлення програм' -Status "$i з $($Selected.Count): $($a.Name)" -PercentComplete (100 * ($i - 1) / $Selected.Count)
        $argList = @('install', '--id', $a.Id, '-e', '--silent', '--accept-package-agreements', '--accept-source-agreements')
        Write-Host -ForegroundColor Cyan "[$i/$($Selected.Count)] $($a.Name)"
        if ($DryRun) { Write-Host "  (перегляд) winget $($argList -join ' ')"; continue }
        & winget @argList
        $code = $LASTEXITCODE
        Write-Log "$($a.Id) -> код $code"
        if ($code -in 0, 3010, -1978335189, -1978335135) { $ok++ }
        else { $fail += "$($a.Name) (код $code)"; Write-Warning "$($a.Name): winget повернув код $code" }
    }
    Write-Progress -Activity 'Встановлення програм' -Completed
    Write-Host ""
    if ($DryRun) { Write-Host "Режим перегляду: нічого не встановлено."; return }
    Write-Host -ForegroundColor Green "Готово. Успішно: $ok з $($Selected.Count)."
    if ($fail.Count -gt 0) { Write-Host -ForegroundColor Yellow "Не вдалося: $($fail -join '; ')"; Write-Host "Журнал: $logFile" }
}

# --- режими без вікна ---
if ($Upgrade) {
    Write-Host "Оновлення встановлених програм через winget..."
    if ($DryRun) { winget upgrade } else { winget upgrade --all --silent --accept-package-agreements --accept-source-agreements }
    exit 0
}
if ($List) {
    foreach ($g in ($items | Group-Object Group)) {
        Write-Host -ForegroundColor Cyan $g.Name
        foreach ($a in $g.Group) { Write-Host ("  {0}{1}" -f $a.Name, $(if ($a.Installed) { '  [встановлено]' } else { '' })) }
    }
    exit 0
}
if ($Only) {
    $sel = @()
    foreach ($o in $Only) {
        $hit = @($items | Where-Object { $_.Id -ieq $o -or $_.Name -like "*$o*" })
        if ($hit.Count -eq 0) { Write-Warning "Не знайдено в каталозі: $o" }
        $sel += $hit
    }
    Install-Selected (@($sel | Where-Object { -not $_.Installed } | Sort-Object Id -Unique))
    exit 0
}
if ($Recommended) {
    Install-Selected @($items | Where-Object { $_.Default -and -not $_.Installed })
    exit 0
}

# --- текстове меню ---
function Show-TextMenu {
    $n = 0
    foreach ($g in ($items | Group-Object Group)) {
        Write-Host -ForegroundColor Cyan $g.Name
        foreach ($a in $g.Group) { $n++; Add-Member -InputObject $a -NotePropertyName No -NotePropertyValue $n -Force; Write-Host ("  {0,3}. {1}{2}" -f $n, $a.Name, $(if ($a.Installed) { '  [встановлено]' } else { '' })) }
    }
    Write-Host ""
    Write-Host "Введіть номери через кому або діапазон (1,3,5-8), r - рекомендовані, a - усі, Enter - вийти."
    $ans = (Read-Host "Ваш вибір").Trim()
    if (-not $ans) { return @() }
    if ($ans -eq 'r') { return @($items | Where-Object { $_.Default -and -not $_.Installed }) }
    if ($ans -eq 'a') { return @($items | Where-Object { -not $_.Installed }) }
    $nums = @()
    foreach ($part in ($ans -split '[,\s]+' | Where-Object { $_ })) {
        if ($part -match '^(\d+)-(\d+)$') { $nums += (([int]$Matches[1])..([int]$Matches[2])) }
        elseif ($part -match '^\d+$') { $nums += [int]$part }
    }
    return @($items | Where-Object { $nums -contains $_.No -and -not $_.Installed })
}

# --- вікно вибору ---
function Show-Picker {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    $form = New-Object System.Windows.Forms.Form
    $form.Text = 'RustOS: встановлення програм'
    $form.StartPosition = 'CenterScreen'
    $form.Size = New-Object System.Drawing.Size(780, 660)
    $form.MinimumSize = New-Object System.Drawing.Size(620, 480)
    $form.Font = New-Object System.Drawing.Font('Segoe UI', 9.5)

    $lblSearch = New-Object System.Windows.Forms.Label
    $lblSearch.Text = 'Пошук:'; $lblSearch.Location = New-Object System.Drawing.Point(14, 16); $lblSearch.AutoSize = $true
    $txt = New-Object System.Windows.Forms.TextBox
    $txt.Location = New-Object System.Drawing.Point(70, 12); $txt.Width = 300

    $btnRec = New-Object System.Windows.Forms.Button; $btnRec.Text = 'Рекомендовані'; $btnRec.Width = 130
    $btnNone = New-Object System.Windows.Forms.Button; $btnNone.Text = 'Зняти все'; $btnNone.Width = 100
    $btnRec.Location = New-Object System.Drawing.Point(390, 10); $btnNone.Location = New-Object System.Drawing.Point(530, 10)

    $lv = New-Object System.Windows.Forms.ListView
    $lv.View = 'Details'; $lv.CheckBoxes = $true; $lv.FullRowSelect = $true; $lv.ShowGroups = $true; $lv.HideSelection = $false
    $lv.Location = New-Object System.Drawing.Point(12, 46); $lv.Size = New-Object System.Drawing.Size(740, 490)
    $lv.Anchor = 'Top,Bottom,Left,Right'
    [void]$lv.Columns.Add('Програма', 560); [void]$lv.Columns.Add('Стан', 140)

    $lblCount = New-Object System.Windows.Forms.Label
    $lblCount.Location = New-Object System.Drawing.Point(14, 548); $lblCount.AutoSize = $true; $lblCount.Anchor = 'Bottom,Left'
    $btnGo = New-Object System.Windows.Forms.Button; $btnGo.Text = 'Встановити вибране'; $btnGo.Width = 190; $btnGo.Height = 34
    $btnGo.Location = New-Object System.Drawing.Point(380, 544); $btnGo.Anchor = 'Bottom,Right'
    $btnClose = New-Object System.Windows.Forms.Button; $btnClose.Text = 'Закрити'; $btnClose.Width = 110; $btnClose.Height = 34
    $btnClose.Location = New-Object System.Drawing.Point(582, 544); $btnClose.Anchor = 'Bottom,Right'
    $form.Controls.AddRange(@($lblSearch, $txt, $btnRec, $btnNone, $lv, $lblCount, $btnGo, $btnClose))

    $state = @{ Rebuilding = $false; Result = $null }
    $updateCount = {
        $n = @($items | Where-Object { $_.Checked }).Count
        $lblCount.Text = "Вибрано: $n"
        $btnGo.Enabled = ($n -gt 0)
    }
    $rebuild = {
        $state.Rebuilding = $true
        $lv.BeginUpdate()
        $lv.Items.Clear(); $lv.Groups.Clear()
        $q = $txt.Text.Trim()
        $groups = @{}
        foreach ($a in $items) {
            if ($q -and ($a.Name -notlike "*$q*") -and ($a.Id -notlike "*$q*") -and ($a.Group -notlike "*$q*")) { continue }
            if (-not $groups.ContainsKey($a.Group)) { $g = New-Object System.Windows.Forms.ListViewGroup($a.Group, $a.Group); [void]$lv.Groups.Add($g); $groups[$a.Group] = $g }
            $li = New-Object System.Windows.Forms.ListViewItem($a.Name)
            [void]$li.SubItems.Add($(if ($a.Installed) { 'встановлено' } elseif ($a.Default) { 'рекомендовано' } else { '' }))
            $li.Group = $groups[$a.Group]
            $li.Tag = $a
            if ($a.Installed) { $li.ForeColor = [System.Drawing.Color]::Gray }
            $li.Checked = [bool]$a.Checked
            [void]$lv.Items.Add($li)
        }
        $lv.EndUpdate()
        $state.Rebuilding = $false
        & $updateCount
    }
    $lv.Add_ItemCheck({
        param($s, $e)
        if ($state.Rebuilding) { return }
        $a = $lv.Items[$e.Index].Tag
        if ($a.Installed -and $e.NewValue -eq 'Checked') { $e.NewValue = $e.CurrentValue; return }
        $a.Checked = ($e.NewValue -eq 'Checked')
        & $updateCount
    })
    $txt.Add_TextChanged({ & $rebuild })
    $btnRec.Add_Click({ foreach ($a in $items) { $a.Checked = ($a.Default -and -not $a.Installed) }; & $rebuild })
    $btnNone.Add_Click({ foreach ($a in $items) { $a.Checked = $false }; & $rebuild })
    $btnGo.Add_Click({ $state.Result = @($items | Where-Object { $_.Checked -and -not $_.Installed }); $form.Close() })
    $btnClose.Add_Click({ $form.Close() })
    & $rebuild
    [void]$form.ShowDialog()
    return $state.Result
}

$chosen = $null
if ($NoGui) { $chosen = Show-TextMenu }
else {
    try { $chosen = Show-Picker }
    catch { Write-Warning "Вікно вибору не запустилося ($($_.Exception.Message)). Переходжу до текстового меню."; $chosen = Show-TextMenu }
}
if ($chosen) { Install-Selected $chosen } else { Write-Host "Нічого не вибрано." }
if (-not $DryRun) { Write-Host ""; Read-Host "Натисніть Enter, щоб закрити" | Out-Null }
