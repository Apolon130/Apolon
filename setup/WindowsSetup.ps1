<#
Цей скрипт не рекомендується запускати без вивчення коду.
Усе, що ви робите, ви робите на власний ризик. Будь-які зміни в системі можуть викликати проблеми.

Детально вивчіть код, щоб розуміти, що він виконує.
Запускати від імені адміністратора.

==================== ІНСТРУКЦІЯ ====================

ЩО ЦЕ
  Скрипт початкового налаштування Windows 10/11: вимикає телеметрію та рекламу,
  прибирає зайві застосунки, посилює безпеку, налаштовує живлення й зручність,
  а також (за вашим вибором) встановлює корисні програми.

ПЕРЕД ЗАПУСКОМ
  1. Потрібне підключення до інтернету (завантаження O&O ShutUp10 і програм).
  2. Збережіть важливі дані. Скрипт створить точку відновлення, але це не повний відкат.
  3. Якщо це НОУТБУК: знайдіть блоки "Налаштовуємо план живлення" та "Вимикаємо гібернацію"
     і закоментуйте їх. Інакше сон на батареї й гібернація будуть вимкнені.
  4. Якщо в мережі є NAS, старі принтери чи сканери: закоментуйте блок "SMB підпис",
     інакше вони можуть втратити доступ до цього ПК.
  5. За бажанням змініть режим вибору програм: змінна $AppsMode (розділ
     "Встановлення корисних програм"), $TelemetryMode (повне вимкнення телеметрії),
     $GamingMode (ігрові оптимізації) та $AutostartMode (перегляд автозавантаження), $RuntimesMode (бібліотеки: DirectX, Visual C++, .NET), $NetworkMode і $NetworkDns (оптимізація мережі та DNS), $MemoryMode (ризикові зміни пам'яті), $PagefileMode (файл підкачки), $UiMode, $StyleMode (оформлення Windows), $SecurityMode, $VbsMode, $MaintenanceMode, $BiosReportMode, $BrowserMode, $BackupMode, $GamePrefsMode, $StabilityReportMode, $PowerReportMode, $DefenderGamesMode (нові розділи нижче), $DefenderMode (антивірус Defender), $CleanupMode (очищення від сміття).

ЯК ЗАПУСТИТИ
  1. Збережіть файл, наприклад, як C:\Temp\WindowsSetup.ps1.
  2. Натисніть Пуск, введіть "PowerShell", клацніть правою кнопкою на
     "Windows PowerShell" і виберіть "Запуск від імені адміністратора".
  3. Виконайте:
       powershell -ExecutionPolicy Bypass -File C:\Temp\WindowsSetup.ps1
     Якщо запустити без прав адміністратора, скрипт сам зупиниться з попередженням.

ЩО БУДЕ ПІД ЧАС РОБОТИ
  - Скрипт створить точку відновлення "До застосування скрипта" і вмикає захист системи на диску C:.
  - Далі йдуть налаштування, видалення застосунків і служби. Вони виконуються без питань.
    Червоні повідомлення про відсутні служби чи пакунки AppX в основному безпечні.
  - У розділі встановлення програм з'явиться меню. Варіанти відповіді:
      Enter або d  - рекомендований набір
      a            - усі програми
      n            - нічого не ставити
      1,3,5-8      - конкретні номери або діапазони
    Потім скрипт покаже список обраного й попросить підтвердити:
      Enter або y - встановити, r - обрати знову, n - скасувати.
  - Скрипт запитає, чи вимкнути телеметрію максимально (y/n). На Home/Pro нуль неможливий:
    лишається мінімальний рівень «Обов'язкові дані». Хмарний захист Defender за замовчуванням не чіпається
    (змінна $TelemetryDefenderCloud).
  - Потім скрипт запитає про ігрові оптимізації: b - базові (безпечні), a - базові + спірні,
    n або Enter - пропустити. На ноутбуці енергетичні твіки (план живлення тощо) пропускаються.
  - Після програм з'явиться друге меню з бібліотеками (DirectX, Visual C++ 2005-2022, .NET Desktop Runtime, WebView2, Java):
    ті самі відповіді, Enter - рекомендований набір. Вони потрібні, коли гра чи програма не запускається через відсутній .dll.
  - Далі - оптимізація мережі: b - базова (безпечна), a - базова + спірна, n або Enter - пропустити; потім вибір DNS
    (c - Cloudflare, g - Google, q - Quad9, a - найшвидший за вимірюванням, Enter - не змінювати). Попередні налаштування зберігаються в C:\Support\Logs\NetworkBefore.txt.
  - Потім - ризиковані оптимізації пам'яті: s - об'єднання процесів svchost, c - вимкнення стиснення пам'яті (лише при ОЗП від 16 ГБ),
    b - обидва, n або Enter - пропустити; потрібне окреме підтвердження. Повернення: C:\Support\Scripts\Memory-Restore.ps1.
  - Нові розділи: інтерфейс і продуктивність (b/p/n), додаткова безпека (b/n), ризиковане вимкнення VBS (y/n),
    обслуговування диска й системи (q/f/n: TRIM, SMART, SFC/DISM), звіт BIOS (XMP, TPM, Secure Boot; лише читання),
    резервна копія налаштувань (b/f/n; у C:\Support\Backup), налаштування ігор (GPU, пріоритет), звіт про стабільність (BSOD, диски, збої),
    звіти про живлення (батарея, енергоаудит; C:\Support\Reports), керування автозавантаженням (m: вимкнути обрані, оборотно),
    стан дисків (знос, температура, помилки, TRIM; лише перегляд), дублікати ігор Steam (лише перегляд), пакет для підтримки (zip у C:\Support),
    політики Edge/Chrome (b/n; браузер покаже «Керується вашою організацією»). У звіті в кінці є порівняння до/після (ОЗП, процеси, пінг, DNS).
  - Потім скрипт запитає про Defender: l - зменшити навантаження (рекомендовано), o - вимкнути захист у реальному часі
    (потрібно заздалегідь вимкнути «Захист від підробки» в Безпеці Windows), n або Enter - пропустити.
    Для повернення захисту після варіанта o запустіть C:\Support\Scripts\Defender-Restore.ps1.
  - Далі скрипт запропонує очищення від сміття: s - безпечне (тимчасові файли, кеші, дампи, кошик), d - плюс глибоке
    (Windows.old, WinSxS, журнали подій; незворотне), n або Enter - пропустити. Наприкінці покаже, скільки місця звільнено.
  - Далі можна переглянути автозавантаження (y/n). Це лише перегляд, нічого не вимикається.
  - Наприкінці скрипт запропонує перезавантажити ПК (y - так, n - пізніше).
    Перезавантаження потрібне, щоб усі зміни набули чинності.

ПРОФІЛІ, ПЕРЕГЛЯД І ВІДКАТ
  - На початку відкривається вікно вибору: профіль (Gaming/Office/Minimal), режим кожного розділу й прапорець режиму перегляду.
    Значення Ask означає «питати в консолі». Без вікна (консольні питання): -NoGui. Якщо вікно недоступне, скрипт перейде в консоль сам.
  - Власні профілі: у вікні кнопки «Зберегти...» і «Завантажити...» (JSON). Запуск без вікна: -ConfigFile C:\шлях\profile.json.
  - Під час роботи відкривається невелике вікно прогресу: поточний розділ, смуга прогресу, час, кольоровий лог усього, що виводиться в консоль.
    Коли скрипт чекає відповіді (меню, питання y/n), вікно підсвічує питання: відповідати потрібно в консолі. Кнопки: «Копіювати лог», «Відкрити лог-файл», «Закрити» (активна після завершення).
    Усі запитання скрипта (меню з кнопками, y/n, номери, шляхи) показуються діалогами, вибір програм - списком з прапорцями; відповідати в консолі не потрібно.
    «Пауза» зупиняє скрипт перед наступним розділом. «Стоп після розділу» завершує поточний розділ, пропускає решту (крім підсумку й Undo.ps1) і формує звіт.
    Наприкінці вікно показує підсумок і кнопки «Відкрити звіт», «Тека C:\Support», «Відкотити зміни» (запускає Undo.ps1 після підтвердження).
    З -NoGui, а також якщо WinForms недоступний, скрипт працює лише в консолі (запитання - в консолі).
  - Профілі: у консолі пропонується g (Gaming), o (Office), m (Minimal) або Enter (питати про кожен розділ).
    Профіль заздалегідь відповідає на майже всі питання. Без питань: -SetupProfile Gaming (також Office, Minimal, Custom).
  - Режим перегляду: -DryRun (або відповідь y на питання на початку). Скрипт лише показує, що змінив би. Читання виконується як звичайно.
      powershell -ExecutionPolicy Bypass -File C:\Temp\WindowsSetup.ps1 -SetupProfile Gaming -DryRun
  - Відкат: C:\Support\Scripts\Undo.ps1 повертає реєстр, служби, завдання й ключові команди за журналом C:\Support\Logs\UndoJournal.jsonl.
    Не відкочує видалені застосунки AppX, встановлені програми, O&O ShutUp10, SMBv1. Для повного відкату є точка відновлення.
  - Підсумковий звіт у кінці: C:\Support\Logs\WindowsSetupReport.txt (режими, місце на диску, пакети, попередження).

ЯК НАЛАШТУВАТИ ПІД СЕБЕ
  - Вибір програм: у вікні кнопка «Програми...» (або режим Custom) відкриває список з прапорцями; вибір зберігається в JSON (поле Apps).
    Програми з позначкою Always (RustyFiles, RustWTM) ставляться автоматично, коли вибір не робився вручну (режими None і Default,
    профіль Minimal); якщо програми обрано вручну, береться саме ваш вибір. Вимкнути автоматичну установку: $InstallAlwaysApps = $false.
  - Розділ програм: каталог $AppCatalog. Щоб додати програму, скопіюйте будь-який рядок
    і змініть ID (перевірте його командою: winget search назва). Default = $true
    додає програму до рекомендованого набору.
  - Режими $AppsMode: 'Ask' (меню), 'Default', 'All', 'None', 'List' (лише показати каталог).
  - Режими $TelemetryMode: 'Ask', 'Full', 'Aggressive' (Full + блокування доменів телеметрії у hosts, хмарний захист Defender, активності, пропозиції, додаткові завдання), 'None'.
  - Режими $GamingMode: 'Ask', 'Basic', 'Advanced', 'None'. Режими $AutostartMode: 'Ask', 'Show', 'None'.
  - Режими $RuntimesMode: 'Ask', 'Default', 'All', 'None', 'List'. Каталог бібліотек: $RuntimeCatalog (той самий формат).
  - Режими $NetworkMode: 'Ask', 'Basic', 'Advanced', 'None'. Режими $NetworkDns: 'Ask', 'Auto' (виміряти й вибрати найшвидший), 'Cloudflare', 'Google', 'Quad9', 'Keep'.
  - Режими $MemoryMode: 'Ask', 'Svchost', 'Compression', 'Both', 'None'. Змінна $MemoryAllowLowRam дозволяє вимкнути стиснення й при ОЗП < 16 ГБ.
  - Нові розділи: $UpdateMode 'Ask','Security','Default','None' (режим оновлень Windows; повністю вимикати оновлення скрипт не вміє);
    $ComponentsMode 'Ask','Sandbox','Wsl','Hyperv','All','None'; $UpgradeMode 'Ask','All','None' (winget upgrade --all);
    $FixesMode 'Ask','Update','Network','Both','None' (скидання кешу Windows Update й мережі); $MiscMode 'Ask','Basic','None'; $Win11Mode 'Ask','Basic','None' (лише Windows 11: Copilot, Recall, віджети, реклама).
  - Режими $PagefileMode: 'Ask', 'Auto' (розмір визначає Windows), 'Smart' (фіксований розмір за ОЗП), 'Custom' (розмір $PagefileSizeMb), 'None'.
    Диск задає $PagefileDrive (порожньо = системний). Зміна діє після перезавантаження, відкочується через Undo.ps1.
  - Режими нових розділів: $UiMode 'Ask','Basic','Performance','None'; $SecurityMode 'Ask','Basic','None';
    $VbsMode 'Ask','Off','None'; $MaintenanceMode 'Ask','Quick','Full','None'; $StyleMode 'Ask','Dark','None'.
  - Режими $DefenderMode: 'Ask', 'Light', 'Off', 'None'. Для 'Light' можна задати виключення: $DefenderExcludePaths і $DefenderExcludeProcesses.
  - Режими $CleanupMode: 'Ask', 'Safe', 'Deep', 'None'.
  - Служби й застосунки: списки $services та $Bloatware. Рядок із # на початку не діє.
  - Не потрібний блок можна закоментувати або видалити цілком.

ДЕ ЛОГИ І ТОЧКИ ВІДНОВЛЕННЯ
  - Лог роботи: C:\Support\Logs\WindowsSetupLog.txt
  - Якщо щось пішло не так: Пуск -> "Створення точки відновлення" -> "Відновлення"
    і виберіть точку "До застосування скрипта".
  - Скрипт також створює завдання "Щотижнева точка відновлення" (неділя, 11:11).

ЩО ВАРТО ЗНАТИ
  - Драйвери через Windows Update після скрипта не надходитимуть: ставте їх із сайту виробника.
  - Видалені застосунки AppX можна повернути з Microsoft Store.
  - Аналіз: у підсумковому звіті є огляд системи (Windows, ОЗП, диск, автозавантаження, Defender, VBS тощо), порівняння з налаштуваннями
    скрипта (файл Analysis.csv) і поради, який профіль і розділи варто використати. Уже застосовані налаштування пропускаються.
  - Повторний запуск безпечний: більшість налаштувань просто виставляються знову.
#>
# Параметри запуску (необов'язкові):
#   -SetupProfile Gaming|Office|Minimal   - заздалегідь відповісти на більшість питань (без нього скрипт запитає)
#   -DryRun (або -Analyze)                - режим перегляду й аналізу (порівнює систему з тим, що застосує скрипт; уже застосоване пропускається): показати, що буде змінено, нічого не застосовуючи
#   -NoGui                                - не показувати вікно вибору й вікно прогресу, питати в консолі
#   -InstallApps Auto|Yes|No             - Auto: як у профілі; No: програми не ставити зовсім; Yes: хоча б рекомендований набір
#   -WithRustApps                        - ставити ще RustyFiles і RustWTM автоматично (RustWTM замінює Диспетчер завдань)
#   -ConfigFile C:\шлях\profile.json      - власний профіль, збережений із вікна вибору (кнопка «Зберегти»)
param(
    [ValidateSet('Ask', 'Gaming', 'Office', 'Minimal', 'Custom')][string]$SetupProfile = 'Ask',
    [Alias('Analyze')][switch]$DryRun,
    [switch]$NoGui,
    [string]$ConfigFile,
    [ValidateSet('Auto', 'Yes', 'No')][string]$InstallApps = 'Auto',
    [switch]$WithRustApps
)
# Перевірка прав адміністратора
if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Warning "Запустіть скрипт від імені адміністратора."
    Start-Sleep 5
    exit 1
}

# Створення тек для логів і скриптів
New-Item -Path "C:\Support\Logs", "C:\Support\Scripts" -ItemType Directory -Force | Out-Null

# Створення LOG-файлу для зневадження
Start-Transcript -Append "C:\Support\Logs\WindowsSetupLog.txt"

# ==================== Службова інфраструктура: журнал відкату, звіт, профілі, режим перегляду ====================
$script:StartTime = Get-Date
$script:DiskStart = (Get-PSDrive -Name ($env:SystemDrive.TrimEnd(':')) -ErrorAction SilentlyContinue).Free
$script:Warnings = [System.Collections.Generic.List[string]]::new()
$script:PkgOk = [System.Collections.Generic.List[string]]::new()
$script:PkgFailed = [System.Collections.Generic.List[string]]::new()
$script:DryRemoved = 0
$script:DryEventLogs = 0

# Збираємо попередження для підсумкового звіту (виводяться як зазвичай)
function Write-Warning {
    [CmdletBinding()]
    param([Parameter(Position = 0, ValueFromPipeline = $true)][string]$Message)
    process {
        $script:Warnings.Add($Message)
        Send-Ui 'log' ("ПОПЕРЕДЖЕННЯ: $Message") 'Yellow'
        Microsoft.PowerShell.Utility\Write-Warning $Message
    }
}

# ==================== Мінімальний інтерфейс: вікно прогресу, діалоги, пауза, підсумок ====================
# Вікно прогресу працює в окремому потоці (STA), основний скрипт лише годує його повідомленнями через чергу.
#   - Дублюються Write-Host і Write-Warning.
#   - Запити Read-Host показуються діалогами (меню з кнопками, y/n, поле для номерів і шляхів); вибір програм - списком з прапорцями.
#     Якщо діалог не вдалося показати, запит іде в консоль, як раніше.
#   - Кнопки «Пауза» (зупиняє перед наступним розділом) і «Стоп після розділу» (решту розділів пропускає, але підсумок
#     і Undo.ps1 формуються як завжди).
#   - Наприкінці: підсумок, кнопки «Відкрити звіт», «Тека C:\Support», «Відкотити зміни».
# Не показується з -NoGui; якщо WinForms недоступний, скрипт працює лише в консолі.
$script:UiQueue = $null
$script:UiState = $null
$script:UiHandle = $null
$script:UiPs = $null
$script:UiSectionIndex = 0
$script:UiSectionTotal = 30
$script:UiWaitAtEnd = $false
$script:UiDialogs = $false
$script:UiRecent = [System.Collections.Generic.List[string]]::new()

function Send-Ui {
    param([string]$Type, [string]$Text = '', [string]$Color = '', [int]$Index = 0)
    if ($script:UiQueue -and $script:UiState -and -not $script:UiState.Closed) {
        try { $script:UiQueue.Enqueue([pscustomobject]@{ Type = $Type; Text = $Text; Color = $Color; Index = $Index }) } catch {}
    }
}

# Користувач натиснув «Стоп після розділу»: усі наступні режими вважаються 'None' (див. Get-ProfileValue)
function Test-UiStop {
    return [bool]($script:UiState -and $script:UiState.Stop)
}

# Дублюємо виведення в консоль у вікно прогресу; сама поведінка Write-Host не змінюється
function Write-Host {
    [CmdletBinding()]
    param(
        [Parameter(Position = 0, ValueFromRemainingArguments = $true)][object[]]$Object,
        [switch]$NoNewline,
        [object]$Separator = ' ',
        [System.ConsoleColor]$ForegroundColor,
        [System.ConsoleColor]$BackgroundColor
    )
    if ($script:UiQueue) {
        try {
            $uiText = (@($Object) | ForEach-Object { [string]$_ }) -join [string]$Separator
            $uiColor = ''
            if ($PSBoundParameters.ContainsKey('ForegroundColor')) { $uiColor = [string]$ForegroundColor }
            Send-Ui 'log' $uiText $uiColor
            $script:UiRecent.Add($uiText)
            if ($script:UiRecent.Count -gt 150) { $script:UiRecent.RemoveRange(0, 50) }
        } catch {}
    }
    Microsoft.PowerShell.Utility\Write-Host @PSBoundParameters
}

# Діалог замість запиту в консолі. Контекст - рядки меню, виведені перед запитом (після останнього порожнього рядка).
# Кнопки швидкої відповіді розпізнаються за шаблоном «x - опис» (наприклад, «b - базові», «n або Enter - пропустити»)
# та за «(y/n)». Порожня відповідь = Enter. Закриття вікна = «n», якщо така відповідь є в меню, інакше порожня.
function Show-AskDialog {
    param([string]$Prompt, [string[]]$Context)

    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing

    $flat = @(((@($Context) -join "`n") -split "`r?`n"))
    $start = 0
    for ($i = $flat.Count - 1; $i -ge 0; $i--) {
        if ([string]::IsNullOrWhiteSpace($flat[$i])) { $start = $i + 1; break }
    }
    if ($start -ge $flat.Count) { $start = [Math]::Max(0, $flat.Count - 30) }
    $menu = @($flat[$start..($flat.Count - 1)])
    if ($menu.Count -gt 80) { $menu = @($menu[($menu.Count - 80)..($menu.Count - 1)]) }

    $yesNo = $Prompt -match '\(y/n\)\s*$'
    $quick = [ordered]@{}
    if ($yesNo) {
        $quick['y'] = 'Так'
        $quick['n'] = 'Ні'
    } else {
        $scan = (@($menu | Select-Object -Last 15) -join "`n") + "`n" + $Prompt
        foreach ($m in [regex]::Matches($scan, "(?<![\w'])([a-z])(?:\s+або\s+Enter)?\s+-\s+([^,;\n\(]+)")) {
            $k = $m.Groups[1].Value
            if (-not $quick.Contains($k)) { $quick[$k] = $m.Groups[2].Value.Trim() }
        }
    }

    $dlg = New-Object System.Windows.Forms.Form
    $dlg.Text = 'WindowsSetup: потрібна відповідь'
    $dlg.StartPosition = 'CenterScreen'
    $dlg.FormBorderStyle = 'FixedDialog'
    $dlg.MaximizeBox = $false
    $dlg.MinimizeBox = $false
    $dlg.TopMost = $true
    $dlg.Font = New-Object System.Drawing.Font('Segoe UI', 9)

    $y = 12
    $menuText = ($menu -join "`r`n").Trim()
    if ($menuText) {
        $h = [int][Math]::Min(340, [Math]::Max(60, 17 * [Math]::Min($menu.Count, 20) + 12))
        $tb = New-Object System.Windows.Forms.TextBox
        $tb.Multiline = $true
        $tb.ReadOnly = $true
        $tb.WordWrap = $true
        $tb.ScrollBars = 'Vertical'
        $tb.Font = New-Object System.Drawing.Font('Consolas', 9)
        $tb.BackColor = [System.Drawing.SystemColors]::Window
        $tb.Location = New-Object System.Drawing.Point(14, $y)
        $tb.Size = New-Object System.Drawing.Size(612, $h)
        $tb.Text = $menuText
        $dlg.Controls.Add($tb)
        $y += $h + 10
    }

    $ph = [int][Math]::Min(120, 20 * [Math]::Ceiling($Prompt.Length / 75.0) + 4)
    $lblPrompt = New-Object System.Windows.Forms.Label
    $lblPrompt.Font = New-Object System.Drawing.Font('Segoe UI Semibold', 9.5)
    $lblPrompt.Location = New-Object System.Drawing.Point(14, $y)
    $lblPrompt.Size = New-Object System.Drawing.Size(612, $ph)
    $lblPrompt.Text = $Prompt
    $dlg.Controls.Add($lblPrompt)
    $y += $ph + 6

    $res = @{ Value = $null }
    $perRow = 3
    $bw = 196
    $bh = 30
    $n = 0
    foreach ($k in @($quick.Keys)) {
        $label = [string]$quick[$k]
        if ($label.Length -gt 30) { $label = $label.Substring(0, 29) + '…' }
        $btnText = if ($yesNo) { $label } else { "$k - $label" }
        $bx = [int](14 + ($n % $perRow) * ($bw + 6))
        $by = [int]($y + [Math]::Floor($n / $perRow) * ($bh + 6))
        $btn = New-Object System.Windows.Forms.Button
        $btn.Text = $btnText
        $btn.Tag = $k
        $btn.Location = New-Object System.Drawing.Point($bx, $by)
        $btn.Size = New-Object System.Drawing.Size($bw, $bh)
        $btn.Add_Click({
            param($s, $e)
            $res.Value = [string]$s.Tag
            $dlg.DialogResult = [System.Windows.Forms.DialogResult]::OK
        }.GetNewClosure())
        $dlg.Controls.Add($btn)
        $n++
    }
    if ($n -gt 0) { $y += [int]([Math]::Ceiling($n / $perRow) * ($bh + 6) + 6) }

    $tbIn = $null
    if (-not $yesNo) {
        $lblIn = New-Object System.Windows.Forms.Label
        $lblIn.Text = 'Або введіть власну відповідь (номери, шлях тощо; порожньо = Enter):'
        $lblIn.Location = New-Object System.Drawing.Point(14, $y)
        $lblIn.Size = New-Object System.Drawing.Size(612, 20)
        $dlg.Controls.Add($lblIn)
        $y += 22
        $tbIn = New-Object System.Windows.Forms.TextBox
        $tbIn.Location = New-Object System.Drawing.Point(14, $y)
        $tbIn.Size = New-Object System.Drawing.Size(500, 23)
        $dlg.Controls.Add($tbIn)
        $btnOk = New-Object System.Windows.Forms.Button
        $btnOk.Text = 'Далі'
        $btnOk.Location = New-Object System.Drawing.Point(522, ($y - 2))
        $btnOk.Size = New-Object System.Drawing.Size(104, 27)
        $btnOk.Add_Click({
            $res.Value = $tbIn.Text.Trim()
            $dlg.DialogResult = [System.Windows.Forms.DialogResult]::OK
        }.GetNewClosure())
        $dlg.Controls.Add($btnOk)
        $dlg.AcceptButton = $btnOk
        $dlg.ActiveControl = $tbIn
        $y += 38
    }

    $btnCancel = New-Object System.Windows.Forms.Button
    $btnCancel.DialogResult = [System.Windows.Forms.DialogResult]::Cancel
    $dlg.CancelButton = $btnCancel
    $dlg.ClientSize = New-Object System.Drawing.Size(640, ($y + 6))

    $result = $dlg.ShowDialog()
    $dlg.Dispose()
    if ($result -eq [System.Windows.Forms.DialogResult]::OK -and $null -ne $res.Value) { return [string]$res.Value }
    if ($quick.Contains('n')) { return 'n' }
    return ''
}

# Запити: діалог (якщо вікно інтерфейсу активне), інакше консоль. Вікно прогресу показує питання й відповідь.
function Read-Host {
    [CmdletBinding()]
    param(
        [Parameter(Position = 0)][object]$Prompt,
        [switch]$AsSecureString
    )
    $promptText = [string]$Prompt
    if ($script:UiDialogs -and -not $AsSecureString) {
        Send-Ui 'wait' $promptText 'dialog'
        $dialogAnswer = $null
        try {
            $dialogAnswer = @(Show-AskDialog -Prompt $promptText -Context @($script:UiRecent)) | Select-Object -Last 1
        } catch {
            $script:UiDialogs = $false
            Microsoft.PowerShell.Utility\Write-Host "Діалог недоступний ($($_.Exception.Message)). Далі запити в консолі."
        }
        if ($null -ne $dialogAnswer) {
            $script:UiRecent.Clear()
            Send-Ui 'resume' ([string]$dialogAnswer)
            Microsoft.PowerShell.Utility\Write-Host "$promptText -> $dialogAnswer (відповідь у діалозі)"
            return [string]$dialogAnswer
        }
    }
    Send-Ui 'wait' $promptText
    $answer = Microsoft.PowerShell.Utility\Read-Host @PSBoundParameters
    $script:UiRecent.Clear()
    if ($AsSecureString) { Send-Ui 'resume' '' } else { Send-Ui 'resume' ([string]$answer) }
    return $answer
}

# Початок нового розділу: пауза (якщо вимкнули у вікні), заголовок і смуга прогресу
function Set-UiSection {
    param([string]$Name)
    $script:UiSectionIndex++
    if ($script:UiState -and $script:UiQueue) {
        if ($script:UiState.Pause -and -not $script:UiState.Stop -and -not $script:UiState.Closed) {
            Send-Ui 'paused' $Name
            while ($script:UiState.Pause -and -not $script:UiState.Stop -and -not $script:UiState.Closed) { Start-Sleep -Milliseconds 300 }
            Send-Ui 'unpaused'
        }
        if ($script:UiState.Stop) { $Name += ' (пропуск за запитом)' }
    }
    Send-Ui 'section' $Name '' $script:UiSectionIndex
}

# Код вікна (виконується в окремому runspace)
$script:UiWindowScript = {
    param($Queue, $State, $Total, $Title)
    try {
        Add-Type -AssemblyName System.Windows.Forms
        Add-Type -AssemblyName System.Drawing
        [System.Windows.Forms.Application]::EnableVisualStyles()

        $ui = @{ Section = 'Підготовка...'; Index = 0; Done = $false }
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $normalColor = [System.Drawing.SystemColors]::ControlText
        $waitColor = [System.Drawing.Color]::FromArgb(200, 100, 0)
        $doneColor = [System.Drawing.Color]::FromArgb(30, 130, 60)
        $defaultColor = [System.Drawing.Color]::FromArgb(212, 212, 212)
        $palette = @{
            Cyan        = [System.Drawing.Color]::FromArgb(86, 200, 220)
            DarkCyan    = [System.Drawing.Color]::FromArgb(80, 170, 190)
            Green       = [System.Drawing.Color]::FromArgb(120, 210, 120)
            DarkGreen   = [System.Drawing.Color]::FromArgb(100, 180, 100)
            Yellow      = [System.Drawing.Color]::FromArgb(235, 200, 90)
            DarkYellow  = [System.Drawing.Color]::FromArgb(220, 170, 70)
            Red         = [System.Drawing.Color]::FromArgb(245, 105, 105)
            DarkRed     = [System.Drawing.Color]::FromArgb(225, 95, 95)
            Magenta     = [System.Drawing.Color]::FromArgb(240, 130, 240)
            DarkMagenta = [System.Drawing.Color]::FromArgb(198, 160, 246)
            Blue        = [System.Drawing.Color]::FromArgb(120, 160, 250)
            DarkBlue    = [System.Drawing.Color]::FromArgb(110, 140, 220)
            Gray        = [System.Drawing.Color]::FromArgb(180, 180, 180)
            DarkGray    = [System.Drawing.Color]::FromArgb(140, 140, 140)
            White       = [System.Drawing.Color]::FromArgb(255, 255, 255)
        }

        $form = New-Object System.Windows.Forms.Form
        $form.Text = $Title
        $form.Size = New-Object System.Drawing.Size(540, 580)
        $form.MinimumSize = New-Object System.Drawing.Size(460, 420)
        $form.StartPosition = 'Manual'
        $wa = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
        $posX = [Math]::Max($wa.Left, $wa.Right - 552)
        $posY = $wa.Top + 12
        $form.Location = New-Object System.Drawing.Point($posX, $posY)
        $form.Font = New-Object System.Drawing.Font('Segoe UI', 9)
        $cw = $form.ClientSize.Width
        $ch = $form.ClientSize.Height

        $lblSection = New-Object System.Windows.Forms.Label
        $lblSection.Font = New-Object System.Drawing.Font('Segoe UI Semibold', 11)
        $lblSection.Location = New-Object System.Drawing.Point(14, 12)
        $lblSection.Size = New-Object System.Drawing.Size(($cw - 28), 24)
        $lblSection.Anchor = 'Top, Left, Right'
        $lblSection.AutoEllipsis = $true
        $lblSection.Text = $ui.Section
        $form.Controls.Add($lblSection)

        $lblStatus = New-Object System.Windows.Forms.Label
        $lblStatus.Location = New-Object System.Drawing.Point(14, 38)
        $lblStatus.Size = New-Object System.Drawing.Size(($cw - 28), 18)
        $lblStatus.Anchor = 'Top, Left, Right'
        $lblStatus.AutoEllipsis = $true
        $lblStatus.ForeColor = [System.Drawing.Color]::DimGray
        $form.Controls.Add($lblStatus)

        $bar = New-Object System.Windows.Forms.ProgressBar
        $bar.Location = New-Object System.Drawing.Point(14, 62)
        $bar.Size = New-Object System.Drawing.Size(($cw - 28), 16)
        $bar.Anchor = 'Top, Left, Right'
        $bar.Minimum = 0
        $bar.Maximum = [Math]::Max(1, [int]$Total)
        $form.Controls.Add($bar)

        $lblCount = New-Object System.Windows.Forms.Label
        $lblCount.Location = New-Object System.Drawing.Point(14, 83)
        $lblCount.Size = New-Object System.Drawing.Size(($cw - 28 - 226), 18)
        $lblCount.Anchor = 'Top, Left, Right'
        $lblCount.ForeColor = [System.Drawing.Color]::DimGray
        $form.Controls.Add($lblCount)

        $btnStop = New-Object System.Windows.Forms.Button
        $btnStop.Text = 'Стоп після розділу'
        $btnStop.Location = New-Object System.Drawing.Point(($cw - 14 - 130), 80)
        $btnStop.Size = New-Object System.Drawing.Size(130, 24)
        $btnStop.Anchor = 'Top, Right'
        $form.Controls.Add($btnStop)

        $btnPause = New-Object System.Windows.Forms.Button
        $btnPause.Text = 'Пауза'
        $btnPause.Location = New-Object System.Drawing.Point(($cw - 14 - 130 - 6 - 90), 80)
        $btnPause.Size = New-Object System.Drawing.Size(90, 24)
        $btnPause.Anchor = 'Top, Right'
        $form.Controls.Add($btnPause)

        $pnlSummary = New-Object System.Windows.Forms.Panel
        $pnlSummary.Location = New-Object System.Drawing.Point(14, 110)
        $pnlSummary.Size = New-Object System.Drawing.Size(($cw - 28), 62)
        $pnlSummary.Anchor = 'Top, Left, Right'
        $pnlSummary.Visible = $false
        $form.Controls.Add($pnlSummary)

        $lblSummary = New-Object System.Windows.Forms.Label
        $lblSummary.Font = New-Object System.Drawing.Font('Segoe UI Semibold', 9)
        $lblSummary.Location = New-Object System.Drawing.Point(0, 0)
        $lblSummary.Size = New-Object System.Drawing.Size(($cw - 28), 22)
        $lblSummary.Anchor = 'Top, Left, Right'
        $lblSummary.AutoEllipsis = $true
        $pnlSummary.Controls.Add($lblSummary)

        $btnReport = New-Object System.Windows.Forms.Button
        $btnReport.Text = 'Відкрити звіт'
        $btnReport.Location = New-Object System.Drawing.Point(0, 30)
        $btnReport.Size = New-Object System.Drawing.Size(110, 28)
        $pnlSummary.Controls.Add($btnReport)

        $btnFolder = New-Object System.Windows.Forms.Button
        $btnFolder.Text = 'Тека C:\Support'
        $btnFolder.Location = New-Object System.Drawing.Point(116, 30)
        $btnFolder.Size = New-Object System.Drawing.Size(120, 28)
        $pnlSummary.Controls.Add($btnFolder)

        $btnUndo = New-Object System.Windows.Forms.Button
        $btnUndo.Text = 'Відкотити зміни...'
        $btnUndo.Location = New-Object System.Drawing.Point(242, 30)
        $btnUndo.Size = New-Object System.Drawing.Size(140, 28)
        $btnUndo.Visible = (-not $State.Dry)
        $pnlSummary.Controls.Add($btnUndo)

        $rtb = New-Object System.Windows.Forms.RichTextBox
        $rtb.Location = New-Object System.Drawing.Point(14, 110)
        $rtb.Size = New-Object System.Drawing.Size(($cw - 28), ($ch - 110 - 52))
        $rtb.Anchor = 'Top, Bottom, Left, Right'
        $rtb.ReadOnly = $true
        $rtb.HideSelection = $false
        $rtb.DetectUrls = $false
        $rtb.WordWrap = $true
        $rtb.ScrollBars = 'Vertical'
        $rtb.BackColor = [System.Drawing.Color]::FromArgb(30, 30, 30)
        $rtb.ForeColor = $defaultColor
        $rtb.BorderStyle = 'None'
        $rtb.Font = New-Object System.Drawing.Font('Consolas', 9)
        $form.Controls.Add($rtb)

        $btnCopy = New-Object System.Windows.Forms.Button
        $btnCopy.Text = 'Копіювати лог'
        $btnCopy.Location = New-Object System.Drawing.Point(14, ($ch - 40))
        $btnCopy.Size = New-Object System.Drawing.Size(120, 30)
        $btnCopy.Anchor = 'Bottom, Left'
        $form.Controls.Add($btnCopy)

        $btnLog = New-Object System.Windows.Forms.Button
        $btnLog.Text = 'Відкрити лог-файл'
        $btnLog.Location = New-Object System.Drawing.Point(142, ($ch - 40))
        $btnLog.Size = New-Object System.Drawing.Size(140, 30)
        $btnLog.Anchor = 'Bottom, Left'
        $form.Controls.Add($btnLog)

        $btnClose = New-Object System.Windows.Forms.Button
        $btnClose.Text = 'Закрити'
        $btnClose.Location = New-Object System.Drawing.Point(($cw - 14 - 100), ($ch - 40))
        $btnClose.Size = New-Object System.Drawing.Size(100, 30)
        $btnClose.Anchor = 'Bottom, Right'
        $btnClose.Enabled = $false
        $form.Controls.Add($btnClose)

        $addLine = {
            param([string]$Text, $Color)
            $rtb.SelectionStart = $rtb.TextLength
            $rtb.SelectionLength = 0
            $rtb.SelectionColor = $Color
            $rtb.AppendText($Text + "`n")
        }.GetNewClosure()

        $drain = {
            $item = $null
            $n = 0
            while ($n -lt 400 -and $Queue.TryDequeue([ref]$item)) {
                $n++
                $type = [string]$item.Type
                if ($type -eq 'log') {
                    $c = $defaultColor
                    if ($item.Color -and $palette.ContainsKey([string]$item.Color)) { $c = $palette[[string]$item.Color] }
                    & $addLine ([string]$item.Text) $c
                    $first = ([string]$item.Text -split "`r?`n")[0]
                    if ($first.Trim() -and $lblSection.ForeColor -ne $waitColor) { $lblStatus.Text = $first }
                } elseif ($type -eq 'section') {
                    $ui.Section = [string]$item.Text
                    $ui.Index = [int]$item.Index
                    $lblSection.Text = $ui.Section
                    $lblSection.ForeColor = $normalColor
                    $lblStatus.Text = ''
                    $bar.Value = [Math]::Min($bar.Maximum, [Math]::Max(0, $ui.Index - 1))
                    & $addLine '' $defaultColor
                    & $addLine ('=== ' + $ui.Section + ' ===') $palette['Cyan']
                } elseif ($type -eq 'wait') {
                    $lblSection.Text = if ($item.Color -eq 'dialog') { 'Потрібна відповідь у діалозі' } else { 'Потрібна відповідь у консолі' }
                    $lblSection.ForeColor = $waitColor
                    $lblStatus.Text = ([string]$item.Text -split "`r?`n")[0]
                    & $addLine ('? ' + [string]$item.Text) $palette['Yellow']
                } elseif ($type -eq 'resume') {
                    $lblSection.Text = $ui.Section
                    $lblSection.ForeColor = $normalColor
                    if ($item.Text) { & $addLine ('   -> ' + [string]$item.Text) $palette['Gray'] }
                } elseif ($type -eq 'paused') {
                    $lblSection.Text = 'Пауза перед розділом: ' + [string]$item.Text
                    $lblSection.ForeColor = $waitColor
                    & $addLine ('[Пауза] перед розділом: ' + [string]$item.Text + '. Натисніть «Продовжити».') $palette['Yellow']
                } elseif ($type -eq 'unpaused') {
                    $lblSection.ForeColor = $normalColor
                    & $addLine '[Продовжено]' $palette['Gray']
                } elseif ($type -eq 'summary') {
                    $lblSummary.Text = [string]$item.Text
                    $pnlSummary.Visible = $true
                    $rtb.Top = 110 + 66
                    $rtb.Height = $rtb.Height - 66
                } elseif ($type -eq 'done') {
                    $ui.Done = $true
                    $State.Done = $true
                    $State.Pause = $false
                    $sw.Stop()
                    $bar.Value = $bar.Maximum
                    $lblSection.Text = [string]$item.Text
                    $lblSection.ForeColor = $doneColor
                    $lblStatus.Text = ''
                    $btnClose.Enabled = $true
                    $btnPause.Enabled = $false
                    $btnStop.Enabled = $false
                    & $addLine '' $defaultColor
                    & $addLine ([string]$item.Text) $palette['Green']
                }
            }
            if ($n -gt 0) {
                if ($rtb.TextLength -gt 400000) { $rtb.Select(0, 150000); $rtb.SelectedText = '' }
                $rtb.SelectionStart = $rtb.TextLength
                $rtb.ScrollToCaret()
            }
            $lblCount.Text = ('Розділ {0} з {1}   ·   {2}' -f [Math]::Min($ui.Index, $bar.Maximum), $bar.Maximum, $sw.Elapsed.ToString('hh\:mm\:ss'))
        }.GetNewClosure()

        $btnPause.Add_Click({
            if ($ui.Done) { return }
            $State.Pause = -not [bool]$State.Pause
            if ($State.Pause) {
                $btnPause.Text = 'Продовжити'
                & $addLine '[Пауза] скрипт зупиниться на початку наступного розділу.' $palette['Yellow']
            } else {
                $btnPause.Text = 'Пауза'
                & $addLine '[Пауза знята]' $palette['Gray']
            }
        }.GetNewClosure())
        $btnStop.Add_Click({
            if ($ui.Done) { return }
            $msg = "Пропустити всі розділи, що ще не почалися?`n`nПоточний розділ буде завершено, після цього скрипт сформує підсумковий звіт і Undo.ps1."
            $r = [System.Windows.Forms.MessageBox]::Show($form, $msg, $Title, 'YesNo', 'Question')
            if ($r -eq 'Yes') {
                $State.Stop = $true
                $State.Pause = $false
                $btnStop.Enabled = $false
                $btnPause.Enabled = $false
                $btnStop.Text = 'Зупинка...'
                & $addLine '[Стоп] решту розділів буде пропущено після поточного.' $palette['Yellow']
            }
        }.GetNewClosure())

        $btnReport.Add_Click({
            try { Start-Process -FilePath 'notepad.exe' -ArgumentList 'C:\Support\Logs\WindowsSetupReport.txt' } catch {}
        }.GetNewClosure())
        $btnFolder.Add_Click({
            try { Start-Process -FilePath 'explorer.exe' -ArgumentList 'C:\Support' } catch {}
        }.GetNewClosure())
        $btnUndo.Add_Click({
            $undoPath = 'C:\Support\Scripts\Undo.ps1'
            if (-not (Test-Path $undoPath)) {
                [void][System.Windows.Forms.MessageBox]::Show($form, "Файл $undoPath не знайдено.", $Title)
                return
            }
            $msg = "Відкотити зміни за журналом?`n`nБуде запущено $undoPath. Видалені застосунки, встановлені програми, O&O ShutUp10 і SMBv1 не відкочуються."
            $r = [System.Windows.Forms.MessageBox]::Show($form, $msg, $Title, 'YesNo', 'Warning')
            if ($r -eq 'Yes') {
                try { Start-Process -FilePath 'powershell.exe' -ArgumentList @('-NoExit', '-ExecutionPolicy', 'Bypass', '-File', $undoPath) } catch {}
            }
        }.GetNewClosure())
        $btnCopy.Add_Click({
            try { [System.Windows.Forms.Clipboard]::SetText($rtb.Text) } catch {}
        }.GetNewClosure())
        $btnLog.Add_Click({
            try { Start-Process -FilePath 'notepad.exe' -ArgumentList 'C:\Support\Logs\WindowsSetupLog.txt' } catch {}
        }.GetNewClosure())
        $btnClose.Add_Click({ $form.Close() }.GetNewClosure())
        $form.Add_FormClosing({
            param($s, $e)
            if (-not $ui.Done -and $e.CloseReason -eq 'UserClosing') {
                $r = [System.Windows.Forms.MessageBox]::Show($form, 'Закрити вікно? Скрипт продовжить працювати в консолі.', $Title, 'YesNo', 'Question')
                if ($r -ne 'Yes') { $e.Cancel = $true }
            }
        }.GetNewClosure())
        $form.Add_FormClosed({
            $State.Pause = $false
            $State.Closed = $true
        }.GetNewClosure())
        $form.Add_Shown({ $State.Ready = $true }.GetNewClosure())

        $timer = New-Object System.Windows.Forms.Timer
        $timer.Interval = 150
        $timer.Add_Tick($drain)
        $timer.Start()
        try {
            [System.Windows.Forms.Application]::Run($form)
        } finally {
            $timer.Stop()
            $timer.Dispose()
            $form.Dispose()
        }
    } catch {
        $State.Error = $_.Exception.Message
    } finally {
        $State.Pause = $false
        $State.Closed = $true
    }
}

function Start-ProgressUi {
    param([bool]$Dry = $false)
    try {
        $total = 0
        try {
            if ($PSCommandPath) { $total = [regex]::Matches([System.IO.File]::ReadAllText($PSCommandPath), '(?m)^Set-UiSection ').Count }
        } catch {}
        if ($total -lt 1) { $total = 30 }
        $script:UiSectionTotal = $total

        $queue = [System.Collections.Concurrent.ConcurrentQueue[object]]::new()
        $state = [hashtable]::Synchronized(@{ Ready = $false; Closed = $false; Done = $false; Error = $null; Pause = $false; Stop = $false; Dry = $Dry })
        $rs = [runspacefactory]::CreateRunspace()
        $rs.ApartmentState = [System.Threading.ApartmentState]::STA
        $rs.ThreadOptions = [System.Management.Automation.Runspaces.PSThreadOptions]::ReuseThread
        $rs.Open()
        $ps = [powershell]::Create()
        $ps.Runspace = $rs
        $title = 'WindowsSetup: виконання'
        if ($Dry) { $title += ' (режим перегляду)' }
        [void]$ps.AddScript($script:UiWindowScript.ToString()).AddArgument($queue).AddArgument($state).AddArgument($total).AddArgument($title)
        $handle = $ps.BeginInvoke()

        $t0 = Get-Date
        while (-not $state.Ready -and -not $state.Closed -and -not $handle.IsCompleted -and ((Get-Date) - $t0).TotalSeconds -lt 10) { Start-Sleep -Milliseconds 100 }
        if ($state.Ready) {
            $script:UiPs = $ps
            $script:UiHandle = $handle
            $script:UiState = $state
            $script:UiQueue = $queue
            $script:UiDialogs = $true
        } else {
            $why = if ($state.Error) { $state.Error } else { 'не вдалося створити вікно' }
            try { $ps.Stop() } catch {}
            Microsoft.PowerShell.Utility\Write-Host "Вікно прогресу недоступне ($why). Продовжуємо в консолі."
        }
    } catch {
        $script:UiQueue = $null
        Microsoft.PowerShell.Utility\Write-Host "Вікно прогресу недоступне ($($_.Exception.Message)). Продовжуємо в консолі."
    }
}

# Кінець роботи: підсумок у вікні, смуга на 100%, кнопка «Закрити» стає активною
function Complete-ProgressUi {
    param([string]$Text = 'Готово')
    try {
        $parts = [System.Collections.Generic.List[string]]::new()
        $parts.Add("Попереджень: $(@($script:Warnings | Select-Object -Unique).Count)")
        if ($script:PkgOk.Count + $script:PkgFailed.Count -gt 0) {
            $parts.Add("пакетів: $($script:PkgOk.Count) успішно, $($script:PkgFailed.Count) помилок")
        }
        $freeNow = (Get-PSDrive -Name ($env:SystemDrive.TrimEnd(':')) -ErrorAction SilentlyContinue).Free
        if ($script:DiskStart -and $freeNow) {
            $deltaMb = [math]::Round(($freeNow - $script:DiskStart) / 1MB)
            $parts.Add("диск: $(if ($deltaMb -ge 0) { '+' })$deltaMb МБ")
        }
        if ($DryRun) { $parts.Add("уже застосовано: $($script:SkippedApplied)") }
        else { $parts.Add("записів у журналі відкату: $($script:JournalNew)") }
        if (Test-UiStop) { $parts.Add('зупинено за запитом') }
        Send-Ui 'summary' ($parts -join '  ·  ')
    } catch {}
    Send-Ui 'done' $Text
}

# Після завершення (і відповіді про перезавантаження) чекаємо, поки користувач закриє вікно, щоб воно не зникло одразу
function Wait-ProgressUi {
    if (-not $script:UiWaitAtEnd -or -not $script:UiState -or -not $script:UiHandle) { return }
    if ($script:UiState.Closed) { return }
    Microsoft.PowerShell.Utility\Write-Host -ForegroundColor DarkGray "Закрийте вікно прогресу, щоб завершити роботу скрипта."
    while (-not $script:UiState.Closed -and -not $script:UiHandle.IsCompleted) { Start-Sleep -Milliseconds 300 }
}

# Журнал відкату: кожна зміна реєстру, служби, завдання й ключові команди записуються з попереднім станом.
# Повторний запуск не перезаписує вже збережений початковий стан. Відкат: C:\Support\Scripts\Undo.ps1
$script:UndoJournal = "C:\Support\Logs\UndoJournal.jsonl"
$script:JournalKeys = [System.Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
$script:JournalNew = 0
if (Test-Path $script:UndoJournal) {
    Get-Content -Path $script:UndoJournal -Encoding UTF8 -ErrorAction SilentlyContinue | Where-Object { $_.Trim() } | ForEach-Object {
        try { [void]$script:JournalKeys.Add(($_ | ConvertFrom-Json).key) } catch {}
    }
}

function Write-Journal {
    param($Entry)
    try {
        if ($script:JournalKeys.Add([string]$Entry.key)) {
            ($Entry | ConvertTo-Json -Compress -Depth 5) | Add-Content -Path $script:UndoJournal -Encoding UTF8
            $script:JournalNew++
        }
    } catch {}
}

# Реєструє команду, яка скасує зміну (виконується в Undo.ps1 у зворотному порядку)
function Add-Undo {
    param([string]$Command)
    Write-Journal ([ordered]@{ key = "cmd|$Command"; type = 'cmd'; text = $Command })
}

# Аналіз стану системи: кожне налаштування реєстру, служби й завдання порівнюється з тим, що збирається застосувати скрипт.
# Те, що вже застосовано, пропускається (у журнал відкату не потрапляє); результат збирається для звіту й файлу Analysis.csv.
$script:Analysis = [System.Collections.Generic.List[object]]::new()
$script:SkippedApplied = 0
$script:SectionMap = $null
$script:FirstSectionLine = 0

# Назва розділу скрипта, з якого викликано зміну (за номером рядка в стеку викликів і заголовками «####### ...»)
function Get-CallerSection {
    try {
        if (-not $PSCommandPath) { return 'Інше' }
        if ($null -eq $script:SectionMap) {
            $map = [System.Collections.Generic.List[object]]::new()
            $n = 0
            foreach ($line in [System.IO.File]::ReadLines($PSCommandPath)) {
                $n++
                if ($line.StartsWith('####### ')) {
                    $title = ($line.Substring(8) -replace '\s*#+\s*$', '' -replace '\s*\((опціонально|лише читання)[^)]*\)?\s*$', '').Trim()
                    $map.Add(@{ Line = $n; Name = $title })
                }
            }
            $script:SectionMap = $map
            if ($map.Count -gt 0) { $script:FirstSectionLine = $map[0].Line }
        }
        # Беремо найзовнішній кадр скрипта: це рядок основного потоку, з якого почався виклик (навіть якщо зміна йде через допоміжну функцію)
        $top = $null
        foreach ($f in (Get-PSCallStack)) { if ($f.ScriptName -eq $PSCommandPath) { $top = $f } }
        if ($top) {
            $name = 'Базові налаштування'
            foreach ($s in $script:SectionMap) { if ($s.Line -le $top.ScriptLineNumber) { $name = $s.Name } else { break } }
            return $name
        }
    } catch {}
    return 'Базові налаштування'
}

# Status: 'Вже' - уже застосовано (пропускаємо), 'Зміна' - значення відрізняється, 'Нове' - значення ще немає, 'Немає' - служби/завдання немає
function Add-Analysis {
    param([string]$Kind, [string]$Item, $Old, $New, [string]$Status)
    $script:Analysis.Add([pscustomobject]@{ Section = (Get-CallerSection); Kind = $Kind; Item = $Item; Old = (@($Old) -join ','); New = (@($New) -join ','); Status = $Status })
    if ($Status -eq 'Вже') { $script:SkippedApplied++ }
}

# Порівнює поточне значення реєстру з цільовим: Same - уже так, Diff - відрізняється (або інший тип), Missing - значення немає
function Get-RegState {
    param([string]$Path, [string]$Name, $Value, [string]$Type = 'DWord')
    try {
        if (-not (Test-Path -LiteralPath $Path)) { return @{ State = 'Missing'; Old = $null } }
        $item = Get-Item -LiteralPath $Path -ErrorAction Stop
        if ($item.GetValueNames() -notcontains $Name) { return @{ State = 'Missing'; Old = $null } }
        $old = $item.GetValue($Name, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $kind = $item.GetValueKind($Name).ToString()
        if ($kind -ne $Type) { return @{ State = 'Diff'; Old = $old } }
        $same = switch ($Type) {
            'DWord'       { [uint32]([int64]$old -band 0xFFFFFFFFL) -eq [uint32]([int64]$Value -band 0xFFFFFFFFL) }
            'QWord'       { [int64]$old -eq [int64]$Value }
            'Binary'      { (@($old) -join ',') -eq (@($Value | ForEach-Object { [int]$_ }) -join ',') }
            'MultiString' { (@($old) -join "`n") -ceq (@($Value) -join "`n") }
            default       { [string]$old -ieq [string]$Value }
        }
        return @{ State = $(if ($same) { 'Same' } else { 'Diff' }); Old = $old }
    } catch { return @{ State = 'Diff'; Old = $null } }
}

# Поточний тип запуску служби у вигляді Automatic / Manual / Disabled ($null - служби немає)
function Get-ServiceMode {
    param([string]$Name)
    $s = Get-Service -Name $Name -ErrorAction SilentlyContinue
    if (-not $s) { return $null }
    return [string]$s.StartType
}

# Допоміжна функція: створює розділ реєстру, якщо його немає, і записує значення. Попереднє значення йде до журналу відкату.
function Set-Reg {
    param(
        [string]$Path,
        [string]$Name,
        $Value,
        [string]$Type = 'DWord'
    )
    # Уже застосовано - пропускаємо (журнал відкату й реєстр не чіпаємо)
    $regState = Get-RegState -Path $Path -Name $Name -Value $Value -Type $Type
    if ($regState.State -eq 'Same') { Add-Analysis 'Реєстр' "$Path\$Name" $regState.Old $Value 'Вже'; return }
    Add-Analysis 'Реєстр' "$Path\$Name" $regState.Old $Value $(if ($regState.State -eq 'Missing') { 'Нове' } else { 'Зміна' })
    try {
        $jkey = "reg|$Path|$Name"
        if (-not $script:JournalKeys.Contains($jkey)) {
            $existed = $false; $kind = $null; $old = $null
            if (Test-Path $Path) {
                $item = Get-Item -Path $Path -ErrorAction SilentlyContinue
                if ($item -and ($item.GetValueNames() -contains $Name)) {
                    $existed = $true
                    $kind = $item.GetValueKind($Name).ToString()
                    $old = $item.GetValue($Name, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
                }
            }
            Write-Journal ([ordered]@{ key = $jkey; type = 'reg'; path = $Path; name = $Name; existed = $existed; kind = $kind; value = $old })
        }
    } catch {}
    if (!(Test-Path $Path)) { New-Item -Path $Path -Force | Out-Null }
    Set-ItemProperty -Path $Path -Name $Name -Value $Value -Type $Type -ErrorAction SilentlyContinue
}

# Службу, перш ніж змінити тип запуску, запам'ятовуємо (Set-Service далі працює як звичайно)
function Set-Service {
    [CmdletBinding()]
    param(
        [Parameter(Position = 0, ValueFromPipelineByPropertyName = $true)][string]$Name,
        [string]$StartupType
    )
    process {
        if ($StartupType) {
            $curMode = Get-ServiceMode $Name
            if ($null -eq $curMode) { Add-Analysis 'Служба' $Name '' $StartupType 'Немає' }
            elseif ($curMode -eq $StartupType) { Add-Analysis 'Служба' $Name $curMode $StartupType 'Вже'; return }
            else { Add-Analysis 'Служба' $Name $curMode $StartupType 'Зміна' }
            try {
                $jkey = "svc|$Name"
                if (-not $script:JournalKeys.Contains($jkey)) {
                    $w = Get-CimInstance Win32_Service -Filter "Name='$Name'" -ErrorAction SilentlyContinue
                    if ($w) {
                        $mode = switch ($w.StartMode) { 'Auto' { 'Automatic' } 'Manual' { 'Manual' } 'Disabled' { 'Disabled' } default { $null } }
                        if ($mode) { Write-Journal ([ordered]@{ key = $jkey; type = 'svc'; name = $Name; startType = $mode }) }
                    }
                }
            } catch {}
        }
        Microsoft.PowerShell.Management\Set-Service @PSBoundParameters
    }
}

# Завдання планувальника: шлях і ім'я розділяються (якщо передано повний шлях), початковий стан іде до журналу
function Disable-ScheduledTask {
    [CmdletBinding()]
    param(
        [Parameter(Position = 0, ValueFromPipelineByPropertyName = $true)][string]$TaskName,
        [Parameter(ValueFromPipelineByPropertyName = $true)][string]$TaskPath
    )
    process {
        $n = $TaskName; $p = $TaskPath
        if (-not $p -and $n -match '^(.*\\)([^\\]+)$') { $p = $Matches[1]; $n = $Matches[2] }
        if (-not $p) { $p = '\' }
        try {
            $t = Get-ScheduledTask -TaskPath $p -TaskName $n -ErrorAction SilentlyContinue
            if (-not $t) { Add-Analysis 'Завдання' "$p$n" '' 'Disabled' 'Немає'; return }
            if ($t.State -eq 'Disabled') { Add-Analysis 'Завдання' "$p$n" 'Disabled' 'Disabled' 'Вже'; return }
            Add-Analysis 'Завдання' "$p$n" ([string]$t.State) 'Disabled' 'Зміна'
            if ($t -and $t.State -ne 'Disabled') { Write-Journal ([ordered]@{ key = "task|$p|$n"; type = 'task'; path = $p; name = $n }) }
        } catch {}
        ScheduledTasks\Disable-ScheduledTask -TaskPath $p -TaskName $n -ErrorAction SilentlyContinue
    }
}

# Змінна середовища для всієї системи (зі збереженням попереднього значення)
function Set-MachineEnv {
    param([string]$Name, [string]$Value)
    $old = [Environment]::GetEnvironmentVariable($Name, 'Machine')
    $oldText = if ($null -eq $old) { '$null' } else { "'" + $old.Replace("'", "''") + "'" }
    Add-Undo "[Environment]::SetEnvironmentVariable('$Name', $oldText, 'Machine')"
    [Environment]::SetEnvironmentVariable($Name, $Value, 'Machine')
}

# Профілі: заздалегідь задають режими розділів нижче. Окремі змінні в розділах діють, лише якщо профіль їх не задає.
$script:Profiles = @{
    Gaming = @{
        AppsMode = 'None'; RuntimesMode = 'Default'; TelemetryMode = 'Full'; GamingMode = 'Basic'
        NetworkMode = 'Basic'; NetworkDns = 'Auto'; UiMode = 'Performance'; StyleMode = 'Dark'; SecurityMode = 'Basic'
        MemoryMode = 'None'; PagefileMode = 'None'; UpdateMode = 'None'; ComponentsMode = 'None'; UpgradeMode = 'None'; FixesMode = 'None'; MiscMode = 'Basic'; Win11Mode = 'Basic'; VbsMode = 'None'; BiosReportMode = 'Show'; BrowserMode = 'Basic'; DefenderMode = 'Light'; MaintenanceMode = 'Quick'; CleanupMode = 'Safe'; AutostartMode = 'Show'
        BackupMode = 'Basic'; GamePrefsMode = 'Auto'; DefenderGamesMode = 'Yes'; StabilityReportMode = 'Show'; PowerReportMode = 'Basic'
        DiskHealthMode = 'Show'; DupGamesMode = 'Show'; SupportBundleMode = 'None'
    }
    Office = @{
        AppsMode = 'None'; RuntimesMode = 'Default'; TelemetryMode = 'Full'; GamingMode = 'None'
        NetworkMode = 'Basic'; NetworkDns = 'Keep'; UiMode = 'Basic'; StyleMode = 'Dark'; SecurityMode = 'Basic'
        MemoryMode = 'None'; PagefileMode = 'None'; UpdateMode = 'None'; ComponentsMode = 'None'; UpgradeMode = 'None'; FixesMode = 'None'; MiscMode = 'Basic'; Win11Mode = 'Basic'; VbsMode = 'None'; BiosReportMode = 'Show'; BrowserMode = 'Basic'; DefenderMode = 'None'; MaintenanceMode = 'Quick'; CleanupMode = 'Safe'; AutostartMode = 'Show'
        BackupMode = 'Basic'; GamePrefsMode = 'None'; DefenderGamesMode = 'No'; StabilityReportMode = 'Show'; PowerReportMode = 'Basic'
        DiskHealthMode = 'Show'; DupGamesMode = 'None'; SupportBundleMode = 'None'
    }
    Minimal = @{
        AppsMode = 'None'; RuntimesMode = 'Default'; TelemetryMode = 'None'; GamingMode = 'None'
        NetworkMode = 'None'; NetworkDns = 'Keep'; UiMode = 'None'; StyleMode = 'None'; SecurityMode = 'None'
        MemoryMode = 'None'; PagefileMode = 'None'; UpdateMode = 'None'; ComponentsMode = 'None'; UpgradeMode = 'None'; FixesMode = 'None'; MiscMode = 'None'; Win11Mode = 'None'; VbsMode = 'None'; BiosReportMode = 'None'; BrowserMode = 'None'; DefenderMode = 'None'; MaintenanceMode = 'None'; CleanupMode = 'Safe'; AutostartMode = 'None'
        BackupMode = 'None'; GamePrefsMode = 'None'; DefenderGamesMode = 'No'; StabilityReportMode = 'None'; PowerReportMode = 'None'
        DiskHealthMode = 'None'; DupGamesMode = 'None'; SupportBundleMode = 'None'
    }
}
$script:ActiveProfile = $null
$script:GuiChoices = $null
$script:GuiApps = $null   # імена програм, обраних у вікні або в файлі налаштувань (режим AppsMode = 'Custom')

# Каталог програм. Щоб додати свою, скопіюйте будь-який рядок і змініть ID.
#   Winget  - ID пакета у winget (перевірити: winget search назва)
#   Choco   - ID у Chocolatey (запасний варіант, якщо winget недоступний)
#   GitHub  - власник/репозиторій: якщо пакета немає у winget, скрипт бере останній реліз з GitHub (MSI, інсталятор або ZIP)
#   Default - $true означає, що програма входить до рекомендованого набору
#   Always  - $true означає, що програма встановлюється автоматично, коли вибір не робився вручну (режими 'None' і 'Default'); якщо обрати програми вручну, береться саме ваш вибір; вимкнути: $InstallAlwaysApps = $false
# Рядки мають бути згруповані за полем Group, щоб меню виглядало охайно.
# Програми з позначкою Always встановлюються автоматично, коли вибір не робився вручну (режими 'None' і 'Default'). $false - прибрати цю поведінку.
$InstallAlwaysApps = [bool]$WithRustApps

$AppCatalog = @(
    @{ Group = 'Система';        Name = 'Everything (швидкий пошук файлів)'; Winget = 'voidtools.Everything';          Choco = 'everything';              Default = $true  }
    @{ Group = 'Система';        Name = '7-Zip (архіватор)';                 Winget = '7zip.7zip';                      Choco = '7zip';                    Default = $true  }
    @{ Group = 'Система';        Name = 'WinRAR (архіватор)';                Winget = 'RARLab.WinRAR';                  Choco = 'winrar';                  Default = $false }
    @{ Group = 'Система';        Name = 'PowerToys';                         Winget = 'Microsoft.PowerToys';            Choco = 'powertoys';               Default = $false }
    @{ Group = 'Система';        Name = 'Windows Terminal';                  Winget = 'Microsoft.WindowsTerminal';      Choco = 'microsoft-windows-terminal'; Default = $false }
    @{ Group = 'Система';        Name = 'Process Lasso (керування пріоритетами процесів)'; Winget = 'BitSum.ProcessLasso'; Choco = 'plasso'; Default = $true  }
    @{ Group = 'Система'; Name = 'Rufus (завантажувальні флешки)'; Winget = 'Rufus.Rufus'; Choco = 'rufus'; Default = $false }
    @{ Group = 'Система'; Name = 'Visual Studio Code (редактор коду)'; Winget = 'Microsoft.VisualStudioCode'; Choco = 'vscode'; Default = $false }
    @{ Group = 'Система'; Name = 'RustyFiles (файловий менеджер на Rust, вкладки й дві панелі)'; Winget = ''; Choco = ''; GitHub = 'gelenmedya/rustyfiles'; Kind = 'zip'; Asset = '^rustyfiles-win-Portable\.zip$'; AssetArm = '^rustyfiles-win-arm64-Portable\.zip$'; Dir = 'RustyFiles'; Exe = 'rusty'; Default = $true; Always = $true
        PostInstall = {
            Write-Host -ForegroundColor Yellow "RustyFiles: щоб замінити Провідник, відкрийте RustyFiles > Settings > Advanced і увімкніть 'Set as default file manager' (з командного рядка це не вмикається). Скасувати можна тим самим перемикачем."
        } }
    @{ Group = 'Система'; Name = 'RustWTM (диспетчер завдань і обмежувач ресурсів, служба)'; Winget = ''; Choco = ''; GitHub = 'RustWTM/RustWTM'; Kind = 'msi'; Asset = '^RustWTM-[\d.]+-x64\.msi$'; Default = $true; Always = $true
        PostInstall = {
            # Заміна Диспетчера завдань (Ctrl+Shift+Esc): потрібні права адміністратора та встановлена копія в Program Files.
            $wtm = Join-Path $env:ProgramFiles 'RustWTM\wtm.exe'
            if (-not (Test-Path $wtm)) { Write-Warning "RustWTM: не знайдено $wtm, заміну Диспетчера завдань не ввімкнено."; return }
            & $wtm task-manager --enable | Out-Host
            if ($LASTEXITCODE -eq 0) {
                Add-Undo "& `"$wtm`" task-manager --restore"
                Write-Host -ForegroundColor Green "RustWTM тепер відкривається замість Диспетчера завдань (відкат: wtm task-manager --restore)."
            } else {
                Write-Warning "RustWTM: 'wtm task-manager --enable' завершилась з кодом $LASTEXITCODE (потрібен запуск від адміністратора)."
            }
        } }
    @{ Group = 'Браузери';       Name = 'Mozilla Firefox';                   Winget = 'Mozilla.Firefox';                Choco = 'firefox';                 Default = $false }
    @{ Group = 'Браузери';       Name = 'Google Chrome';                     Winget = 'Google.Chrome';                  Choco = 'googlechrome';            Default = $false }
    @{ Group = 'Браузери';       Name = 'Brave';                             Winget = 'Brave.Brave';                    Choco = 'brave';                   Default = $false }
    @{ Group = 'Медіа та офіс';  Name = 'VLC media player';                  Winget = 'VideoLAN.VLC';                   Choco = 'vlc';                     Default = $true  }
    @{ Group = 'Медіа та офіс';  Name = 'Notepad++';                         Winget = 'Notepad++.Notepad++';            Choco = 'notepadplusplus';         Default = $true  }
    @{ Group = 'Медіа та офіс';  Name = 'SumatraPDF (перегляд PDF)';         Winget = 'SumatraPDF.SumatraPDF';          Choco = 'sumatrapdf';              Default = $false }
    @{ Group = 'Медіа та офіс';  Name = 'OBS Studio (запис екрана)';         Winget = 'OBSProject.OBSStudio';           Choco = 'obs-studio';              Default = $false }
    @{ Group = 'Медіа та офіс';  Name = 'ShareX (скріншоти)';                Winget = 'ShareX.ShareX';                  Choco = 'sharex';                  Default = $false }
    @{ Group = 'Медіа та офіс'; Name = 'ytm-rs (клієнт YouTube Music)'; Winget = ''; Choco = ''; GitHub = 'grapedjuice/ytm-rs'; Kind = 'zip'; Asset = '^ytm-rs-portable-[\d.]+\.zip$'; AssetArm = '^ytm-rs-portable-[\d.]+-arm64\.zip$'; Dir = 'ytm-rs'; Exe = 'ytm'; Default = $false }
    @{ Group = 'Медіа та офіс'; Name = 'mpv (легкий відеоплеєр)'; Winget = 'shinchiro.mpv'; Choco = 'mpv.install'; Default = $true
        PostInstall = {
            # Мінімальна конфігурація; наявну не перезаписуємо.
            $conf = Join-Path $env:APPDATA 'mpv\mpv.conf'
            if (Test-Path $conf) { Write-Host "mpv: $conf вже існує, не змінюю."; return }
            New-Item -ItemType Directory -Path (Split-Path $conf) -Force | Out-Null
            $text = @('hwdec=auto-safe', 'keep-open=yes', 'save-position-on-quit=yes') -join "`n"
            [System.IO.File]::WriteAllText($conf, $text + "`n", (New-Object System.Text.UTF8Encoding($false)))
            Add-Undo "Remove-Item -Path '$conf' -Force -ErrorAction SilentlyContinue"
            Write-Host "mpv: створено $conf (апаратне декодування, пауза на останньому кадрі, пам'ять позиції)."
        } }
    @{ Group = 'Оформлення';     Name = 'JetBrains Mono Nerd Font (шрифт для терміналу й редакторів)'; Winget = 'DEVCOM.JetBrainsMonoNerdFont'; Choco = 'JetBrainsMonoNF'; Default = $true }
    @{ Group = 'Розробка'; Name = 'Git (система контролю версій)'; Winget = 'Git.Git'; Choco = 'git'; Default = $true; PostInstall = { Set-GitDeltaConfig } }
    @{ Group = 'Rust-інструменти'; Name = 'WezTerm (термінал на Rust)'; Winget = 'wez.wezterm'; Choco = 'wezterm'; Default = $true
        PostInstall = {
            # Мінімальна темна конфігурація; наявну не перезаписуємо.
            $lua = Join-Path $env:USERPROFILE '.wezterm.lua'
            if (Test-Path $lua) { Write-Host "WezTerm: $lua вже існує, не змінюю."; return }
            $text = @(
                "local wezterm = require 'wezterm'",
                "local config = wezterm.config_builder()",
                "config.default_prog = { 'powershell.exe', '-NoLogo' }",
                "config.font = wezterm.font_with_fallback { 'JetBrainsMono Nerd Font', 'Cascadia Mono' }",
                "config.font_size = 11.0",
                "config.colors = { foreground = '#d4d4d4', background = '#1e1e1e', cursor_bg = '#d4d4d4', cursor_fg = '#1e1e1e', selection_bg = '#3a3d41' }",
                "config.window_decorations = 'RESIZE'",
                "config.hide_tab_bar_if_only_one_tab = true",
                "config.window_padding = { left = 12, right = 12, top = 12, bottom = 12 }",
                "config.audible_bell = 'Disabled'",
                "return config"
            ) -join "`n"
            [System.IO.File]::WriteAllText($lua, $text + "`n", (New-Object System.Text.UTF8Encoding($false)))
            Add-Undo "Remove-Item -Path '$lua' -Force -ErrorAction SilentlyContinue"
            Write-Host "WezTerm: створено темну конфігурацію $lua"
        } }
    @{ Group = 'Rust-інструменти'; Name = 'Starship (мінімалістичний рядок запрошення)'; Winget = 'Starship.Starship'; Choco = 'starship'; Default = $true
        PostInstall = {
            # Підключення до профілю PowerShell + мінімальна конфігурація (наявну не перезаписуємо).
            Initialize-ProfileExecution
            Set-ProfileBlock -Id 'starship' -Body 'if (Get-Command starship -ErrorAction SilentlyContinue) { Invoke-Expression (& starship init powershell) }'
            $cfg = Join-Path $env:USERPROFILE '.config\starship.toml'
            if (-not (Test-Path $cfg)) {
                New-Item -ItemType Directory -Path (Split-Path $cfg) -Force | Out-Null
                $text = @(
                    'add_newline = false',
                    'format = "$directory$git_branch$git_status$character"',
                    '',
                    '[character]',
                    'success_symbol = "[>](bright-black)"',
                    'error_symbol = "[>](red)"',
                    '',
                    '[directory]',
                    'truncation_length = 2',
                    'style = "white"',
                    '',
                    '[git_branch]',
                    'format = "[$branch]($style) "',
                    'style = "bright-black"'
                ) -join "`n"
                [System.IO.File]::WriteAllText($cfg, $text + "`n", (New-Object System.Text.UTF8Encoding($false)))
                Add-Undo "Remove-Item -Path '$cfg' -Force -ErrorAction SilentlyContinue"
            }
            Write-Host "Starship підключено до профілю PowerShell (діє в нових вікнах терміналу)."
        } }
    @{ Group = 'Rust-інструменти'; Name = 'bottom (системний монітор у терміналі, команда btm)'; Winget = 'Clement.bottom'; Choco = 'bottom'; Default = $true; PostInstall = { Set-RustToolsProfile } }
    @{ Group = 'Rust-інструменти'; Name = 'ripgrep (швидкий пошук у файлах, rg)'; Winget = 'BurntSushi.ripgrep.MSVC'; Choco = 'ripgrep'; Default = $true }
    @{ Group = 'Rust-інструменти'; Name = 'fd (швидкий пошук файлів)'; Winget = 'sharkdp.fd'; Choco = 'fd'; Default = $true }
    @{ Group = 'Rust-інструменти'; Name = 'bat (cat з підсвічуванням синтаксису)'; Winget = 'sharkdp.bat'; Choco = 'bat'; Default = $true; PostInstall = { Set-RustToolsProfile } }
    @{ Group = 'Rust-інструменти'; Name = 'eza (сучасний ls з іконками)'; Winget = 'eza-community.eza'; Choco = 'eza'; Default = $true; PostInstall = { Set-RustToolsProfile } }
    @{ Group = 'Rust-інструменти'; Name = 'Nushell (оболонка зі структурованими даними)'; Winget = 'Nushell.Nushell'; Choco = 'nushell'; Default = $false }
    @{ Group = 'Rust-інструменти'; Name = 'Yazi (файловий менеджер у терміналі)'; Winget = 'sxyazi.yazi'; Choco = 'yazi'; Default = $false }
    @{ Group = 'Rust-інструменти'; Name = 'Zed (редактор коду на Rust)'; Winget = 'ZedIndustries.Zed'; Choco = ''; Default = $false
        PostInstall = {
            # Темна тема, шрифт, без телеметрії; наявні налаштування не перезаписуємо.
            $cfg = Join-Path $env:APPDATA 'Zed\settings.json'
            if (Test-Path $cfg) { Write-Host "Zed: $cfg вже існує, не змінюю."; return }
            New-Item -ItemType Directory -Path (Split-Path $cfg) -Force | Out-Null
            $text = @(
                '{',
                '  "theme": "One Dark",',
                '  "buffer_font_family": "JetBrainsMono Nerd Font",',
                '  "buffer_font_size": 14,',
                '  "telemetry": { "diagnostics": false, "metrics": false }',
                '}'
            ) -join "`n"
            [System.IO.File]::WriteAllText($cfg, $text + "`n", (New-Object System.Text.UTF8Encoding($false)))
            Add-Undo "Remove-Item -Path '$cfg' -Force -ErrorAction SilentlyContinue"
            Write-Host "Zed: створено налаштування $cfg"
        } }
    @{ Group = 'Rust-інструменти'; Name = 'RustDesk (віддалений доступ, аналог AnyDesk)'; Winget = 'RustDesk.RustDesk'; Choco = 'rustdesk'; Default = $false }
    @{ Group = 'Rust-інструменти'; Name = 'zoxide (розумний cd, команда z)'; Winget = 'ajeetdsouza.zoxide'; Choco = 'zoxide'; Default = $true
        PostInstall = {
            Initialize-ProfileExecution
            Set-ProfileBlock -Id 'zoxide' -Body 'if (Get-Command zoxide -ErrorAction SilentlyContinue) { Invoke-Expression (& { (zoxide init powershell | Out-String) }) }'
            Write-Host "zoxide підключено до профілю PowerShell: у нових вікнах працює команда 'z <частина назви папки>'."
        } }
    @{ Group = 'Rust-інструменти'; Name = 'delta (кольоровий git diff)'; Winget = 'dandavison.delta'; Choco = 'delta'; Default = $true; PostInstall = { Set-GitDeltaConfig } }
    @{ Group = 'Rust-інструменти'; Name = 'dust (наочний аналіз місця на диску)'; Winget = 'bootandy.dust'; Choco = 'dust'; Default = $true }
    @{ Group = 'Спілкування';    Name = 'Telegram';                          Winget = 'Telegram.TelegramDesktop';       Choco = 'telegram';                Default = $false }
    @{ Group = 'Спілкування';    Name = 'Discord';                           Winget = 'Discord.Discord';                Choco = 'discord';                 Default = $false }
    @{ Group = 'Ігри та мережа'; Name = 'Steam';                             Winget = 'Valve.Steam';                    Choco = 'steam';                   Default = $false }
    @{ Group = 'Ігри та мережа'; Name = 'qBittorrent';                       Winget = 'qBittorrent.qBittorrent';        Choco = 'qbittorrent';             Default = $false }
    @{ Group = 'Ігри та мережа'; Name = 'AnyDesk (віддалений доступ)';       Winget = 'AnyDeskSoftwareGmbH.AnyDesk';    Choco = 'anydesk';                 Default = $false }
    @{ Group = 'Ігри та мережа'; Name = 'Epic Games Launcher'; Winget = 'EpicGames.EpicGamesLauncher'; Choco = 'epicgameslauncher'; Default = $false }
    @{ Group = 'Ігри та мережа'; Name = 'GOG Galaxy'; Winget = 'GOG.Galaxy'; Choco = 'goggalaxy'; Default = $false }
    @{ Group = 'Безпека';        Name = 'Bitwarden (менеджер паролів)';      Winget = 'Bitwarden.Bitwarden';            Choco = 'bitwarden';               Default = $false }
    @{ Group = 'Безпека'; Name = 'Malwarebytes (сканер за запитом)'; Winget = 'Malwarebytes.Malwarebytes'; Choco = 'malwarebytes'; Default = $false }
    @{ Group = 'Діагностика';    Name = 'HWiNFO (датчики та характеристики)'; Winget = 'REALiX.HWiNFO';                 Choco = 'hwinfo';                  Default = $false }
    @{ Group = 'Діагностика';    Name = 'CrystalDiskInfo (стан дисків)';     Winget = 'CrystalDewWorld.CrystalDiskInfo'; Choco = 'crystaldiskinfo';        Default = $false }
    @{ Group = 'Діагностика';    Name = 'TreeSize Free (що займає місце)';   Winget = 'JAM-Software.TreeSizeFree';      Choco = 'treesizefree';            Default = $false }
    @{ Group = 'Діагностика'; Name = 'CPU-Z (характеристики процесора й пам''яті)'; Winget = 'CPUID.CPU-Z'; Choco = 'cpu-z'; Default = $true }
    @{ Group = 'Діагностика'; Name = 'GPU-Z (характеристики відеокарти)'; Winget = 'TechPowerUp.GPU-Z'; Choco = 'gpu-z'; Default = $false }
    @{ Group = 'Діагностика'; Name = 'MSI Afterburner (моніторинг і розгін GPU)'; Winget = 'Guru3D.Afterburner'; Choco = 'msiafterburner'; Default = $false }
    @{ Group = 'Діагностика'; Name = 'Display Driver Uninstaller (чисте видалення драйверів GPU)'; Winget = 'Wagnardsoft.DisplayDriverUninstaller'; Choco = 'ddu'; Default = $true }
    @{ Group = 'Діагностика'; Name = 'Autoruns (керування автозавантаженням)'; Winget = 'Microsoft.Sysinternals.Autoruns'; Choco = 'autoruns'; Default = $true }
    @{ Group = 'Діагностика'; Name = 'BCUninstaller (повне видалення програм)'; Winget = 'Klocman.BulkCrapUninstaller'; Choco = 'bulk-crap-uninstaller'; Default = $false }
    @{ Group = 'Діагностика'; Name = 'OCCT (стрес-тест CPU, GPU, ОЗП, блока живлення)'; Winget = 'OCBase.OCCT.Personal'; Choco = 'occt'; Default = $false }
)


function Get-ProfileValue {
    param([string]$Key, [string]$Default = 'Ask')
    if (Test-UiStop) {
        if ($Key -eq 'NetworkDns') { return 'Keep' }
        if ($Key -eq 'DefenderGamesMode') { return 'No' }
        return 'None'
    }
    if ($script:GuiChoices -and $script:GuiChoices.ContainsKey($Key)) { return $script:GuiChoices[$Key] }
    if ($script:ActiveProfile -and $script:Profiles[$script:ActiveProfile].ContainsKey($Key)) { return $script:Profiles[$script:ActiveProfile][$Key] }
    return $Default
}

# Допустимі значення режимів (для вікна вибору та перевірки файлу власного профілю)
$script:ModeValues = @{
    BackupMode = @('Ask', 'Basic', 'Full', 'None')
    AppsMode = @('Ask', 'Default', 'All', 'None', 'Custom')
    RuntimesMode = @('Ask', 'Default', 'All', 'None')
    TelemetryMode = @('Ask', 'Full', 'Aggressive', 'None')
    GamingMode = @('Ask', 'Basic', 'Advanced', 'None')
    GamePrefsMode = @('Ask', 'Auto', 'None')
    NetworkMode = @('Ask', 'Basic', 'Advanced', 'None')
    NetworkDns = @('Ask', 'Auto', 'Cloudflare', 'Google', 'Quad9', 'Keep')
    UiMode = @('Ask', 'Basic', 'Performance', 'None')
    StyleMode = @('Ask', 'Dark', 'None')
    PagefileMode = @('Ask', 'Auto', 'Smart', 'Custom', 'None')
    SecurityMode = @('Ask', 'Basic', 'None')
    BrowserMode = @('Ask', 'Basic', 'None')
    BiosReportMode = @('Ask', 'Show', 'None')
    StabilityReportMode = @('Ask', 'Show', 'None')
    PowerReportMode = @('Ask', 'Basic', 'Full', 'None')
    MaintenanceMode = @('Ask', 'Quick', 'Full', 'None')
    CleanupMode = @('Ask', 'Safe', 'Deep', 'None')
    AutostartMode = @('Ask', 'Show', 'Manage', 'None')
    DefenderMode = @('Ask', 'Light', 'Off', 'None')
    DefenderGamesMode = @('Ask', 'Yes', 'No')
    MemoryMode = @('Ask', 'Svchost', 'Compression', 'Both', 'None')
    VbsMode = @('Ask', 'Off', 'None')
    UpdateMode = @('Ask', 'Security', 'Default', 'None')
    ComponentsMode = @('Ask', 'Sandbox', 'Wsl', 'Hyperv', 'All', 'None')
    UpgradeMode = @('Ask', 'All', 'None')
    FixesMode = @('Ask', 'Update', 'Network', 'Both', 'None')
    MiscMode = @('Ask', 'Basic', 'None')
    Win11Mode = @('Ask', 'Basic', 'None')
    DiskHealthMode = @('Ask', 'Show', 'None')
    DupGamesMode = @('Ask', 'Show', 'None')
    SupportBundleMode = @('Ask', 'Make', 'None')
}

# Розбирає рядок на кшталт "1,3,5-8" у список номерів (у межах 1..$Max)
function ConvertTo-IndexList {
    param([string]$Text, [int]$Max)
    $set = [System.Collections.Generic.SortedSet[int]]::new()
    foreach ($token in ($Text -split '[,;\s]+' | Where-Object { $_ })) {
        if ($token -match '^(\d+)-(\d+)$') {
            foreach ($n in [int]$Matches[1]..[int]$Matches[2]) { if ($n -ge 1 -and $n -le $Max) { [void]$set.Add($n) } }
        } elseif ($token -match '^\d+$') {
            if ([int]$token -ge 1 -and [int]$token -le $Max) { [void]$set.Add([int]$token) }
        } else {
            Write-Warning "Пропускаю незрозумілий елемент: '$token'"
        }
    }
    return @($set)
}

# Теки встановлених ігор: бібліотеки Steam (steamapps\common), Epic Games, GOG. Повертає лише існуючі теки.
function Get-GameLibraryPaths {
    $paths = [System.Collections.Generic.List[string]]::new()
    try {
        $steam = (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Valve\Steam' -ErrorAction SilentlyContinue).InstallPath
        if (-not $steam) { $steam = (Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue).SteamPath }
        if ($steam) {
            $steam = $steam -replace '/', '\'
            $roots = [System.Collections.Generic.List[string]]::new()
            $roots.Add($steam)
            $vdf = Join-Path $steam 'steamapps\libraryfolders.vdf'
            if (Test-Path $vdf) {
                foreach ($m in [regex]::Matches((Get-Content -Path $vdf -Raw -ErrorAction SilentlyContinue), '"path"\s+"([^"]+)"')) { $roots.Add(($m.Groups[1].Value -replace '\\\\', '\')) }
            }
            foreach ($r in ($roots | Select-Object -Unique)) {
                $common = Join-Path $r 'steamapps\common'
                if (Test-Path $common) { $paths.Add($common) }
            }
        }
    } catch {}
    try {
        $dat = "$env:ProgramData\Epic\UnrealEngineLauncher\LauncherInstalled.dat"
        if (Test-Path $dat) {
            foreach ($app in @((Get-Content -Path $dat -Raw | ConvertFrom-Json).InstallationList)) {
                if ($app.InstallLocation -and (Test-Path $app.InstallLocation)) { $paths.Add([string]$app.InstallLocation) }
            }
        }
    } catch {}
    try {
        foreach ($g in @(Get-ChildItem 'HKLM:\SOFTWARE\WOW6432Node\GOG.com\Games' -ErrorAction SilentlyContinue)) {
            $gp = (Get-ItemProperty -Path $g.PSPath -ErrorAction SilentlyContinue).path
            if ($gp -and (Test-Path $gp)) { $paths.Add([string]$gp) }
        }
    } catch {}
    return @($paths | Select-Object -Unique)
}

# Читає власний профіль з JSON: { "Profile": "Gaming", "DryRun": false, "Choices": { "AppsMode": "Default", ... } }
# Недопустимі значення пропускаються з попередженням, відсутні розділи беруться з профілю або питаються в консолі.
function Import-SetupConfig {
    param([string]$Path)
    $json = Get-Content -Path $Path -Raw -Encoding UTF8 | ConvertFrom-Json
    $src = if ($json.Choices) { $json.Choices } else { $json }
    $choices = @{}
    foreach ($prop in $src.PSObject.Properties) {
        if ($script:ModeValues.ContainsKey($prop.Name)) {
            if ($script:ModeValues[$prop.Name] -contains [string]$prop.Value) { $choices[$prop.Name] = [string]$prop.Value }
            else { Write-Warning "Файл налаштувань: недопустиме значення '$($prop.Value)' для $($prop.Name), пропускаємо." }
        }
    }
    $apps = $null
    if ($json.PSObject.Properties.Name -contains 'Apps' -and $null -ne $json.Apps) {
        $known = @($AppCatalog | ForEach-Object { $_.Name })
        $apps = @()
        foreach ($n in @($json.Apps)) {
            if ($known -contains [string]$n) { $apps += [string]$n } else { Write-Warning "Файл налаштувань: невідома програма '$n', пропускаємо." }
        }
    }
    return @{ Choices = $choices; Profile = [string]$json.Profile; DryRun = [bool]$json.DryRun; Apps = $apps }
}

# Вікно вибору програм: список із групами й прапорцями. Повертає масив імен обраних програм або $null, якщо вікно скасовано.
# $Selected - імена, які відмічені на старті ($null - рекомендований набір і програми Always).
function Show-AppPicker {
    param($Catalog, $Selected)

    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing

    $dlg = New-Object System.Windows.Forms.Form
    $dlg.Text = 'Оберіть програми'
    $dlg.ClientSize = New-Object System.Drawing.Size(520, 600)
    $dlg.StartPosition = 'CenterParent'
    $dlg.FormBorderStyle = 'FixedDialog'
    $dlg.MaximizeBox = $false
    $dlg.MinimizeBox = $false
    $dlg.Font = New-Object System.Drawing.Font('Segoe UI', 9)

    $lblTop = New-Object System.Windows.Forms.Label
    $lblTop.Text = 'Відмітьте програми, які потрібно встановити.'
    $lblTop.Location = New-Object System.Drawing.Point(12, 10)
    $lblTop.AutoSize = $true
    $dlg.Controls.Add($lblTop)

    $lv = New-Object System.Windows.Forms.ListView
    $lv.View = 'Details'
    $lv.CheckBoxes = $true
    $lv.FullRowSelect = $true
    $lv.HeaderStyle = 'None'
    $lv.ShowGroups = $true
    $lv.Location = New-Object System.Drawing.Point(12, 34)
    $lv.Size = New-Object System.Drawing.Size(496, 470)
    [void]$lv.Columns.Add('Програма', 470)
    $dlg.Controls.Add($lv)

    $groups = @{}
    $lv.BeginUpdate()
    foreach ($app in $Catalog) {
        if (-not $groups.ContainsKey($app.Group)) {
            $g = New-Object System.Windows.Forms.ListViewGroup($app.Group, $app.Group)
            [void]$lv.Groups.Add($g)
            $groups[$app.Group] = $g
        }
        $text = $app.Name
        if ($app.Always) { $text += '  (зазвичай ставиться автоматично)' } elseif ($app.Default) { $text += '  (рекомендовано)' }
        $item = New-Object System.Windows.Forms.ListViewItem($text)
        $item.Tag = $app.Name
        $item.Group = $groups[$app.Group]
        $item.Checked = if ($null -ne $Selected) { $Selected -contains $app.Name } else { [bool]($app.Default -or $app.Always) }
        [void]$lv.Items.Add($item)
    }
    $lv.EndUpdate()

    $lblCount = New-Object System.Windows.Forms.Label
    $lblCount.Location = New-Object System.Drawing.Point(12, 512)
    $lblCount.AutoSize = $true
    $dlg.Controls.Add($lblCount)
    $updateCount = { $lblCount.Text = "Обрано: $($lv.CheckedItems.Count) з $($lv.Items.Count)" }.GetNewClosure()
    & $updateCount
    $lv.Add_ItemChecked($updateCount)

    $mkBtn = {
        param($text, $x, $w)
        $b = New-Object System.Windows.Forms.Button
        $b.Text = $text
        $b.Location = New-Object System.Drawing.Point($x, 536)
        $b.Size = New-Object System.Drawing.Size($w, 28)
        $dlg.Controls.Add($b)
        $b
    }
    $btnDef  = & $mkBtn 'Рекомендовані' 12 120
    $btnAll  = & $mkBtn 'Усі' 140 60
    $btnNone = & $mkBtn 'Жодної' 208 70
    $btnOk   = & $mkBtn 'Готово' 316 90
    $btnCancel = & $mkBtn 'Скасувати' 414 94
    $btnOk.DialogResult = [System.Windows.Forms.DialogResult]::OK
    $btnCancel.DialogResult = [System.Windows.Forms.DialogResult]::Cancel
    $dlg.AcceptButton = $btnOk
    $dlg.CancelButton = $btnCancel

    $setChecks = {
        param($rule)
        $lv.BeginUpdate()
        foreach ($it in $lv.Items) {
            $a = $Catalog | Where-Object { $_.Name -eq $it.Tag } | Select-Object -First 1
            $it.Checked = [bool](& $rule $a)
        }
        $lv.EndUpdate()
        & $updateCount
    }.GetNewClosure()
    $btnDef.Add_Click({ & $setChecks { param($a) $a.Default -or $a.Always } }.GetNewClosure())
    $btnAll.Add_Click({ & $setChecks { param($a) $true } }.GetNewClosure())
    $btnNone.Add_Click({ & $setChecks { param($a) $false } }.GetNewClosure())

    $result = $null
    if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
        $result = @($lv.CheckedItems | ForEach-Object { [string]$_.Tag })
    }
    $dlg.Dispose()
    if ($null -eq $result) { return $null }
    return ,$result
}

# Вікно вибору: профіль, режим кожного розділу й режим перегляду. Повертає @{ Choices; Profile; DryRun } або $null, якщо натиснуто «Скасувати».
# «Ask» у списку означає «питати в консолі під час роботи».
function Show-SetupGui {
    param($Profiles)

    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    [System.Windows.Forms.Application]::EnableVisualStyles()

    $sections = @(
        @{ Key = 'BackupMode'; Title = 'Резервна копія перед змінами'; Values = $script:ModeValues['BackupMode']; Tip = "Basic - списки програм, служб, мережі; Full - плюс драйвери й копія особистих тек (питатиме шлях)" }
        @{ Key = 'AppsMode'; Title = 'Програми'; Values = $script:ModeValues['AppsMode']; Tip = "Default - рекомендований набір, All - усе, None - нічого, Custom - обрати програми зі списку (кнопка «Програми...»)" }
        @{ Key = 'RuntimesMode'; Title = 'Бібліотеки (DirectX, VC++, .NET)'; Values = $script:ModeValues['RuntimesMode']; Tip = "Default - рекомендований набір, All - усе, None - нічого" }
        @{ Key = 'TelemetryMode'; Title = 'Телеметрія'; Values = $script:ModeValues['TelemetryMode']; Tip = "Full - вимкнути максимально; Aggressive - ще й hosts, хмара Defender, активності, пропозиції; None - пропустити" }
        @{ Key = 'GamingMode'; Title = 'Ігрові оптимізації'; Values = $script:ModeValues['GamingMode']; Tip = "Basic - безпечні, Advanced - плюс спірні твіки" }
        @{ Key = 'GamePrefsMode'; Title = 'Ігри: GPU і пріоритет'; Values = $script:ModeValues['GamePrefsMode']; Tip = "Auto - знайти ігри (CS2, PUBG), закріпити дискретний GPU й високий пріоритет. Античити можуть реагувати на зміни IFEO" }
        @{ Key = 'NetworkMode'; Title = 'Мережа'; Values = $script:ModeValues['NetworkMode']; Tip = "Basic - безпечні налаштування TCP/QoS, Advanced - плюс EEE, Teredo, скидання Winsock" }
        @{ Key = 'NetworkDns'; Title = 'DNS'; Values = $script:ModeValues['NetworkDns']; Tip = "Auto - виміряти й вибрати найшвидший, Keep - не змінювати" }
        @{ Key = 'UiMode'; Title = 'Інтерфейс і продуктивність'; Values = $script:ModeValues['UiMode']; Tip = "Basic - зручність, Performance - плюс без анімацій і прозорості, HAGS" }
        @{ Key = 'StyleMode'; Title = 'Оформлення Windows'; Values = $script:ModeValues['StyleMode']; Tip = "Dark - темний мінімалізм: тема, панель завдань, «Пуск», шпалери, іконки" }
        @{ Key = 'SecurityMode'; Title = 'Додаткова безпека'; Values = $script:ModeValues['SecurityMode']; Tip = "Basic - SMBv1, LLMNR, WPAD, автозапуск, брандмауер, звіт про порти" }
        @{ Key = 'BrowserMode'; Title = 'Політики Edge/Chrome'; Values = $script:ModeValues['BrowserMode']; Tip = "Basic - вимкнути телеметрію (браузер покаже «Керується вашою організацією»)" }
        @{ Key = 'BiosReportMode'; Title = 'Звіт про BIOS/UEFI'; Values = $script:ModeValues['BiosReportMode']; Tip = "Show - лише перегляд, нічого не змінює" }
        @{ Key = 'StabilityReportMode'; Title = 'Звіт про стабільність (BSOD, диски)'; Values = $script:ModeValues['StabilityReportMode']; Tip = "Show - події за 30 днів, лише перегляд" }
        @{ Key = 'PowerReportMode'; Title = 'Звіти про живлення (батарея)'; Values = $script:ModeValues['PowerReportMode']; Tip = "Basic - знос батареї, Full - плюс енергоаудит (30 с)" }
        @{ Key = 'DiskHealthMode'; Title = "Здоров'я дисків (SSD/HDD)"; Values = $script:ModeValues['DiskHealthMode']; Tip = "Show - знос, температура, помилки, вільне місце, TRIM; лише перегляд" }
        @{ Key = 'DupGamesMode'; Title = 'Дублікати ігор Steam'; Values = $script:ModeValues['DupGamesMode']; Tip = "Show - знайти ігри, що лежать у двох бібліотеках (C: і D:); нічого не видаляє" }
        @{ Key = 'SupportBundleMode'; Title = 'Пакет для підтримки'; Values = $script:ModeValues['SupportBundleMode']; Tip = "Make - zip з логами й звітами в C:\Support (нікуди не надсилається; містить ім'я ПК)" }
        @{ Key = 'MaintenanceMode'; Title = 'Обслуговування диска'; Values = $script:ModeValues['MaintenanceMode']; Tip = "Quick - SMART, TRIM/дефрагментація, Full - плюс SFC, DISM, chkdsk (до 40 хв)" }
        @{ Key = 'CleanupMode'; Title = 'Очищення від сміття'; Values = $script:ModeValues['CleanupMode']; Tip = "Safe - кеші й тимчасові файли, Deep - плюс Windows.old, WinSxS, журнали подій (незворотно)" }
        @{ Key = 'AutostartMode'; Title = 'Автозавантаження'; Values = $script:ModeValues['AutostartMode']; Tip = "Show - лише показати, Manage - обрати, що вимкнути (оборотно)" }
        @{ Key = 'DefenderMode'; Title = 'Defender (Off - ризик)'; Values = $script:ModeValues['DefenderMode']; Tip = "Light - менше навантаження, Off - ВИМКНУТИ захист у реальному часі"; Risk = $true }
        @{ Key = 'DefenderGamesMode'; Title = 'Defender Light: теки ігор у виключення'; Values = $script:ModeValues['DefenderGamesMode']; Tip = "Yes - додати знайдені бібліотеки Steam/Epic/GOG у виключення (ці теки не скануватимуться)" }
        @{ Key = 'MemoryMode'; Title = "Пам'ять: svchost/стиснення (ризик)"; Values = $script:ModeValues['MemoryMode']; Tip = "Ризикові зміни, діють після перезавантаження"; Risk = $true }
        @{ Key = 'PagefileMode'; Title = 'Файл підкачки'; Values = $script:ModeValues['PagefileMode']; Tip = "Auto - Windows; Smart - фіксований розмір за ОЗП; Custom - `$PagefileSizeMb. Діє після перезавантаження" }
        @{ Key = 'VbsMode'; Title = 'VBS / Ізоляція ядра (ризик)'; Values = $script:ModeValues['VbsMode']; Tip = "Off - вимкнути VBS: більше FPS, слабший захист ядра"; Risk = $true }
        @{ Key = 'UpdateMode'; Title = 'Оновлення Windows'; Values = $script:ModeValues['UpdateMode']; Tip = "Security - відкласти оновлення функцій на 365 днів, безпеки на 4; Default - стандарт" }
        @{ Key = 'ComponentsMode'; Title = 'Компоненти: Sandbox, WSL, Hyper-V'; Values = $script:ModeValues['ComponentsMode']; Tip = "Sandbox/Hyper-V потребують Pro; Hyper-V може заважати іграм з античітом" }
        @{ Key = 'UpgradeMode'; Title = 'Оновити програми (winget)'; Values = $script:ModeValues['UpgradeMode']; Tip = "All - оновити всі встановлені програми" }
        @{ Key = 'FixesMode'; Title = 'Виправлення: Windows Update, мережа'; Values = $script:ModeValues['FixesMode']; Tip = "Update - скинути кеш оновлень, Network - Winsock/DNS/ARP, лише коли є проблеми" }
        @{ Key = 'MiscMode'; Title = 'Дрібні налаштування зручності'; Values = $script:ModeValues['MiscMode']; Tip = "Basic - без залипання клавіш, Alt+Tab лише вікна, без Storage Sense, без ШІ в Блокноті й Paint" }
        @{ Key = 'Win11Mode'; Title = 'Windows 11: ШІ, віджети, реклама'; Values = $script:ModeValues['Win11Mode']; Tip = "Basic - вимкнути Copilot, Recall і аналіз даних ШІ, віджети й чат на панелі завдань, рекламні пропозиції. Лише для Windows 11; на Windows 10 пропускається" }
    )

    $form = New-Object System.Windows.Forms.Form
    $form.Text = 'WindowsSetup: налаштування'
    $form.ClientSize = New-Object System.Drawing.Size(560, 640)
    $form.StartPosition = 'CenterScreen'
    $form.FormBorderStyle = 'FixedDialog'
    $form.MaximizeBox = $false
    $form.MinimizeBox = $false
    $form.TopMost = $true
    $form.Font = New-Object System.Drawing.Font('Segoe UI', 9)
    $tip = New-Object System.Windows.Forms.ToolTip
    # Обрані програми (режим Custom) і копії функцій/даних для обробників подій: сюди вони не завжди бачать функції скрипта
    $state = @{ Apps = $null }
    $fnPick = ${function:Show-AppPicker}
    $fnImport = ${function:Import-SetupConfig}
    $catalog = $AppCatalog

    $lblProfile = New-Object System.Windows.Forms.Label
    $lblProfile.Text = 'Профіль:'
    $lblProfile.Location = New-Object System.Drawing.Point(16, 18)
    $lblProfile.AutoSize = $true
    $form.Controls.Add($lblProfile)

    $cbProfile = New-Object System.Windows.Forms.ComboBox
    $cbProfile.DropDownStyle = 'DropDownList'
    $cbProfile.Location = New-Object System.Drawing.Point(100, 14)
    $cbProfile.Width = 220
    [void]$cbProfile.Items.AddRange(@('Вибір по розділах', 'Gaming', 'Office', 'Minimal'))
    $form.Controls.Add($cbProfile)
    $tip.SetToolTip($cbProfile, "Gaming - ігри, Office - робочий ПК, Minimal - лише бібліотеки й очищення. Нижче можна змінити будь-який розділ.")

    $lblHint = New-Object System.Windows.Forms.Label
    $lblHint.Text = "Ask = питати в консолі під час роботи. Червоні пункти ризиковані."
    $lblHint.Location = New-Object System.Drawing.Point(16, 48)
    $lblHint.AutoSize = $true
    $form.Controls.Add($lblHint)

    $panel = New-Object System.Windows.Forms.Panel
    $panel.Location = New-Object System.Drawing.Point(12, 72)
    $panel.Size = New-Object System.Drawing.Size(536, 466)
    $panel.AutoScroll = $true
    $panel.BorderStyle = 'FixedSingle'
    $form.Controls.Add($panel)

    $combos = @{}
    $y = 10
    foreach ($sec in $sections) {
        $lbl = New-Object System.Windows.Forms.Label
        $lbl.Text = $sec.Title
        $lbl.Location = New-Object System.Drawing.Point(10, ($y + 4))
        $lbl.Size = New-Object System.Drawing.Size(290, 20)
        if ($sec.Risk) { $lbl.ForeColor = [System.Drawing.Color]::Firebrick }
        $panel.Controls.Add($lbl)

        $cb = New-Object System.Windows.Forms.ComboBox
        $cb.DropDownStyle = 'DropDownList'
        $cb.Location = New-Object System.Drawing.Point(310, $y)
        $cb.Width = 190
        [void]$cb.Items.AddRange([object[]]$sec.Values)
        $cb.SelectedItem = 'Ask'
        $panel.Controls.Add($cb)
        $tip.SetToolTip($cb, $sec.Tip)
        $tip.SetToolTip($lbl, $sec.Tip)
        $combos[$sec.Key] = $cb
        $y += 32
    }

    $chkDry = New-Object System.Windows.Forms.CheckBox
    $chkDry.Text = 'Режим перегляду й аналізу (показати зміни, нічого не застосовувати)'
    $chkDry.Location = New-Object System.Drawing.Point(16, 548)
    $chkDry.AutoSize = $true
    $form.Controls.Add($chkDry)

    $btnSave = New-Object System.Windows.Forms.Button
    $btnSave.Text = 'Зберегти...'
    $btnSave.Location = New-Object System.Drawing.Point(16, 592)
    $btnSave.Size = New-Object System.Drawing.Size(110, 32)
    $form.Controls.Add($btnSave)
    $tip.SetToolTip($btnSave, "Зберегти поточний вибір у файл JSON (власний профіль)")

    $btnLoad = New-Object System.Windows.Forms.Button
    $btnLoad.Text = 'Завантажити...'
    $btnLoad.Location = New-Object System.Drawing.Point(134, 592)
    $btnLoad.Size = New-Object System.Drawing.Size(120, 32)
    $form.Controls.Add($btnLoad)
    $tip.SetToolTip($btnLoad, "Завантажити вибір із файлу JSON")

    $btnApps = New-Object System.Windows.Forms.Button
    $btnApps.Text = 'Програми...'
    $btnApps.Location = New-Object System.Drawing.Point(262, 592)
    $btnApps.Size = New-Object System.Drawing.Size(76, 32)
    $form.Controls.Add($btnApps)
    $tip.SetToolTip($btnApps, "Обрати програми для встановлення зі списку (вмикає режим Custom для розділу «Програми»)")

    $btnOk = New-Object System.Windows.Forms.Button
    $btnOk.Text = 'Запустити'
    $btnOk.Location = New-Object System.Drawing.Point(344, 592)
    $btnOk.Size = New-Object System.Drawing.Size(100, 32)
    $form.Controls.Add($btnOk)

    $btnCancel = New-Object System.Windows.Forms.Button
    $btnCancel.Text = 'Скасувати'
    $btnCancel.Location = New-Object System.Drawing.Point(452, 592)
    $btnCancel.Size = New-Object System.Drawing.Size(96, 32)
    $btnCancel.DialogResult = [System.Windows.Forms.DialogResult]::Cancel
    $form.Controls.Add($btnCancel)
    $form.CancelButton = $btnCancel

    # Вибір профілю заповнює списки значеннями профілю («Вибір по розділах» ставить Ask скрізь)
    $cbProfile.Add_SelectedIndexChanged({
        $name = [string]$cbProfile.SelectedItem
        foreach ($sec in $sections) {
            $val = 'Ask'
            if ($Profiles.ContainsKey($name) -and $Profiles[$name].ContainsKey($sec.Key)) { $val = $Profiles[$name][$sec.Key] }
            if ($combos[$sec.Key].Items.Contains($val)) { $combos[$sec.Key].SelectedItem = $val } else { $combos[$sec.Key].SelectedItem = 'Ask' }
        }
    }.GetNewClosure())
    $cbProfile.SelectedIndex = 0

    # Вибір програм: кнопка і режим Custom відкривають вікно зі списком
    $btnApps.Add_Click({
        $sel = & $fnPick -Catalog $catalog -Selected $state.Apps
        if ($null -ne $sel) {
            $state.Apps = @($sel)
            $btnApps.Text = "Програми ($($state.Apps.Count))..."
            $combos['AppsMode'].SelectedItem = 'Custom'
        }
    }.GetNewClosure())
    $combos['AppsMode'].Add_SelectedIndexChanged({
        if ([string]$combos['AppsMode'].SelectedItem -eq 'Custom' -and $null -eq $state.Apps) {
            $sel = & $fnPick -Catalog $catalog -Selected $null
            if ($null -eq $sel) { $combos['AppsMode'].SelectedItem = 'Ask' }
            else { $state.Apps = @($sel); $btnApps.Text = "Програми ($($state.Apps.Count))..." }
        }
    }.GetNewClosure())

    # Власні профілі: збереження й завантаження вибору (JSON)
    $btnSave.Add_Click({
        $dlg = New-Object System.Windows.Forms.SaveFileDialog
        $dlg.Filter = 'Профіль (*.json)|*.json'
        $dlg.FileName = 'WindowsSetup-profile.json'
        if ($dlg.ShowDialog($form) -eq [System.Windows.Forms.DialogResult]::OK) {
            $c = [ordered]@{}
            foreach ($sec in $sections) { $c[$sec.Key] = [string]$combos[$sec.Key].SelectedItem }
            $obj = [ordered]@{ Profile = [string]$cbProfile.SelectedItem; DryRun = [bool]$chkDry.Checked; Choices = $c }
            if ([string]$combos['AppsMode'].SelectedItem -eq 'Custom' -and $null -ne $state.Apps) { $obj['Apps'] = @($state.Apps) }
            ($obj | ConvertTo-Json -Depth 4) | Set-Content -Path $dlg.FileName -Encoding UTF8
            [void][System.Windows.Forms.MessageBox]::Show($form, "Збережено: $($dlg.FileName)`nЗапуск без вікна: -ConfigFile `"$($dlg.FileName)`"", 'Профіль збережено')
        }
    }.GetNewClosure())

    $btnLoad.Add_Click({
        $dlg = New-Object System.Windows.Forms.OpenFileDialog
        $dlg.Filter = 'Профіль (*.json)|*.json'
        if ($dlg.ShowDialog($form) -eq [System.Windows.Forms.DialogResult]::OK) {
            try {
                $cfg = & $fnImport -Path $dlg.FileName
                if ($cfg.Profile -and $cbProfile.Items.Contains($cfg.Profile)) { $cbProfile.SelectedItem = $cfg.Profile }
                if ($null -ne $cfg.Apps) { $state.Apps = @($cfg.Apps); $btnApps.Text = "Програми ($($state.Apps.Count))..." }
                foreach ($sec in $sections) {
                    if ($cfg.Choices.ContainsKey($sec.Key)) { $combos[$sec.Key].SelectedItem = $cfg.Choices[$sec.Key] }
                }
                $chkDry.Checked = $cfg.DryRun
            } catch {
                [void][System.Windows.Forms.MessageBox]::Show($form, "Не вдалося прочитати файл: $($_.Exception.Message)", 'Помилка')
            }
        }
    }.GetNewClosure())

    # Підтвердження ризикованих і незворотних пунктів
    $btnOk.Add_Click({
        $risky = @()
        if ($combos['DefenderMode'].SelectedItem -eq 'Off') { $risky += 'Defender: ВИМКНУТИ захист у реальному часі' }
        if ($combos['MemoryMode'].SelectedItem -in @('Svchost', 'Compression', 'Both')) { $risky += "Пам'ять: svchost / стиснення пам'яті" }
        if ($combos['VbsMode'].SelectedItem -eq 'Off') { $risky += 'VBS: вимкнення ізоляції ядра' }
        if ($combos['ComponentsMode'].SelectedItem -in @('Hyperv', 'All')) { $risky += 'Hyper-V: гіпервізор може заважати іграм з античітом' }
        if ($combos['FixesMode'].SelectedItem -in @('Network', 'Both')) { $risky += 'Скидання Winsock: деякі VPN доведеться перевстановити' }
        if ($combos['CleanupMode'].SelectedItem -eq 'Deep') { $risky += 'Очищення: глибоке (Windows.old, WinSxS), незворотне' }
        if ($risky.Count -gt 0) {
            $answer = [System.Windows.Forms.MessageBox]::Show($form, "Обрано ризиковані пункти:`n`n" + ($risky -join "`n") + "`n`nПродовжити?", 'Підтвердження', 'YesNo', 'Warning')
            if ($answer -ne 'Yes') { return }
        }
        $form.DialogResult = [System.Windows.Forms.DialogResult]::OK
        $form.Close()
    }.GetNewClosure())

    $result = $form.ShowDialog()
    $out = $null
    if ($result -eq [System.Windows.Forms.DialogResult]::OK) {
        $choices = @{}
        foreach ($sec in $sections) { $choices[$sec.Key] = [string]$combos[$sec.Key].SelectedItem }
        $apps = if ($choices['AppsMode'] -eq 'Custom') { $state.Apps } else { $null }
        $out = @{ Choices = $choices; Profile = [string]$cbProfile.SelectedItem; DryRun = [bool]$chkDry.Checked; Apps = $apps }
    }
    $form.Dispose()
    return $out
}

if ($ConfigFile) {
    try {
        $cfg = Import-SetupConfig -Path $ConfigFile
        $script:GuiChoices = $cfg.Choices
        $script:GuiApps = $cfg.Apps
        $script:ActiveProfile = if ($script:Profiles.ContainsKey($cfg.Profile)) { $cfg.Profile } else { $null }
        if ($cfg.DryRun) { $DryRun = [switch]$true }
        $script:ConfigName = Split-Path -Leaf $ConfigFile
    } catch {
        Write-Warning "Не вдалося прочитати файл налаштувань '$ConfigFile': $($_.Exception.Message)"
        Stop-Transcript | Out-Null
        exit 1
    }
} elseif ($SetupProfile -in 'Gaming', 'Office', 'Minimal') {
    $script:ActiveProfile = $SetupProfile
} elseif ($SetupProfile -eq 'Ask') {
    # Графічне вікно вибору; якщо воно недоступне (Server Core, немає WinForms) або вказано -NoGui, питаємо в консолі
    $gui = $null
    $guiShown = $false
    if (-not $NoGui) {
        try {
            $gui = Show-SetupGui -Profiles $script:Profiles
            $guiShown = $true
        } catch {
            Write-Host "Вікно вибору недоступне ($($_.Exception.Message)). Продовжуємо в консолі."
        }
        if ($guiShown -and -not $gui) {
            Write-Host -ForegroundColor Yellow "Скасовано. Нічого не змінено."
            Stop-Transcript | Out-Null
            exit 0
        }
    }
    if ($gui) {
        $script:GuiChoices = $gui.Choices
        $script:GuiApps = $gui.Apps
        $script:ActiveProfile = if ($script:Profiles.ContainsKey($gui.Profile)) { $gui.Profile } else { $null }
        if ($gui.DryRun) { $DryRun = [switch]$true }
    } else {
        Write-Host ""
        Write-Host -ForegroundColor Cyan "Профіль налаштування (заздалегідь відповідає на більшість питань нижче):"
        Write-Host "  g - Gaming: ігрові оптимізації, DNS Cloudflare, Defender з меншим навантаженням, повний набір бібліотек"
        Write-Host "  o - Office: без ігрових твіків і зміни DNS/Defender, безпека й обслуговування"
        Write-Host "  m - Minimal: лише бібліотеки та безпечне очищення"
        Write-Host "  Enter - обирати кожен розділ окремо"
        $pp = (Read-Host "Ваш вибір").Trim()
        $script:ActiveProfile = switch -Regex ($pp) {
            '^(g|п)$' { 'Gaming' }
            '^(o|щ)$' { 'Office' }
            '^(m|ь)$' { 'Minimal' }
            default   { $null }
        }
        $dr = (Read-Host "Лише показати, що буде змінено, без застосування (режим перегляду)? (y/n)").Trim()
        if ($dr -match '^(y|т|д)') { $DryRun = [switch]$true }
    }
}
$script:ProfileLabel = if ($script:GuiChoices) {
    if ($script:ActiveProfile) {
        $changed = @($script:GuiChoices.Keys | Where-Object { $script:Profiles[$script:ActiveProfile].ContainsKey($_) -and $script:Profiles[$script:ActiveProfile][$_] -ne $script:GuiChoices[$_] })
        if ($changed.Count -gt 0) { "$($script:ActiveProfile) (змінено вручну)" } else { $script:ActiveProfile }
    } elseif ($script:ConfigName) { "файл $($script:ConfigName)" } else { 'вибір у вікні' }
} elseif ($script:ActiveProfile) { $script:ActiveProfile } else { 'вибір по розділах' }
# Вікно прогресу й логу (не показується з -NoGui)
$script:UiWaitAtEnd = ($SetupProfile -eq 'Ask' -and -not $ConfigFile)
if (-not $NoGui) { Start-ProgressUi -Dry ([bool]$DryRun) }
Write-Host -ForegroundColor Yellow "Профіль: $($script:ProfileLabel)"

# Режим перегляду: команди, що змінюють систему, замінюються заглушками, які лише друкують дію. Читання виконується як звичайно.
if ($DryRun) {
    Write-Host -ForegroundColor Yellow "РЕЖИМ ПЕРЕГЛЯДУ: нічого не змінюється, нижче лише список дій. Інформаційні команди виконуються."

    function Show-Dry { param([string]$Text) Write-Host -ForegroundColor DarkYellow "  [ПЕРЕГЛЯД] $Text" }
    function Write-Journal { param($Entry) }
    function Set-Reg {
        param([string]$Path, [string]$Name, $Value, [string]$Type = 'DWord')
        $st = Get-RegState -Path $Path -Name $Name -Value $Value -Type $Type
        if ($st.State -eq 'Same') { Add-Analysis 'Реєстр' "$Path\$Name" $st.Old $Value 'Вже'; Show-Dry "реєстр: $Path\$Name = $Value (вже застосовано, буде пропущено)"; return }
        Add-Analysis 'Реєстр' "$Path\$Name" $st.Old $Value $(if ($st.State -eq 'Missing') { 'Нове' } else { 'Зміна' })
        Show-Dry "реєстр: $Path\$Name = $Value$(if ($st.State -eq 'Missing') { ' (значення ще немає)' } else { " (зараз: $(@($st.Old) -join ',')" + ')' })"
    }
    function Set-MachineEnv { param([string]$Name, [string]$Value) Show-Dry "змінна середовища $Name = $Value" }
    function Set-Service {
        [CmdletBinding()] param([Parameter(Position = 0, ValueFromPipelineByPropertyName = $true)][string]$Name, [string]$StartupType)
        process {
            if (-not $StartupType) { Show-Dry "служба $Name"; return }
            $cur = Get-ServiceMode $Name
            if ($null -eq $cur) { Add-Analysis 'Служба' $Name '' $StartupType 'Немає'; Show-Dry "служба $Name -> $StartupType (такої служби немає)" }
            elseif ($cur -eq $StartupType) { Add-Analysis 'Служба' $Name $cur $StartupType 'Вже'; Show-Dry "служба $Name -> $StartupType (вже так, буде пропущено)" }
            else { Add-Analysis 'Служба' $Name $cur $StartupType 'Зміна'; Show-Dry "служба $Name -> $StartupType (зараз: $cur)" }
        }
    }
    function Stop-Service {
        [CmdletBinding()] param([Parameter(Position = 0, ValueFromPipelineByPropertyName = $true)][string]$Name, [switch]$Force)
        process { Show-Dry "зупинити службу $Name" }
    }
    function Start-Service {
        [CmdletBinding()] param([Parameter(Position = 0, ValueFromPipelineByPropertyName = $true)][string]$Name)
        process { Show-Dry "запустити службу $Name" }
    }
    function Disable-ScheduledTask {
        [CmdletBinding()]
        param([Parameter(Position = 0, ValueFromPipelineByPropertyName = $true)][string]$TaskName, [Parameter(ValueFromPipelineByPropertyName = $true)][string]$TaskPath)
        process {
            $n = $TaskName; $p = $TaskPath
            if (-not $p -and $n -match '^(.*\\)([^\\]+)$') { $p = $Matches[1]; $n = $Matches[2] }
            if (-not $p) { $p = '\' }
            $t = Get-ScheduledTask -TaskPath $p -TaskName $n -ErrorAction SilentlyContinue
            if (-not $t) { Add-Analysis 'Завдання' "$p$n" '' 'Disabled' 'Немає'; Show-Dry "вимкнути завдання $p$n (такого завдання немає)" }
            elseif ($t.State -eq 'Disabled') { Add-Analysis 'Завдання' "$p$n" 'Disabled' 'Disabled' 'Вже'; Show-Dry "вимкнути завдання $p$n (вже вимкнено, буде пропущено)" }
            else { Add-Analysis 'Завдання' "$p$n" ([string]$t.State) 'Disabled' 'Зміна'; Show-Dry "вимкнути завдання $p$n" }
        }
    }
    function Remove-Item {
        $n = @($input).Count
        if ($n -gt 0) { $script:DryRemoved += $n } else { Show-Dry ("Remove-Item " + ($args -join ' ')) }
    }
    function Remove-AppxPackage {
        @($input) | ForEach-Object { Add-Analysis 'Застосунок' $_.Name 'встановлено' 'видалити' 'Зміна'; Show-Dry "видалити застосунок $($_.Name)" }
    }
    function Remove-AppxProvisionedPackage {
        @($input) | ForEach-Object { Show-Dry "видалити заготовку застосунку $($_.DisplayName)" }
    }
    function wevtutil.exe { $script:DryEventLogs++ }

    # Зворотні виклики native-команд: читання (show, /list тощо) виконується, зміни лише друкуються
    function Invoke-DryNative {
        param([string]$Name, $Arguments)
        $joined = ($Arguments | ForEach-Object { "$_" }) -join ' '
        if ($joined -match '(^|\s)(show|/list|-list|/getactivescheme|/query|/all)(\s|$)') {
            $app = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($app) { & $app.Source @Arguments; return }
        }
        Show-Dry "$Name $joined"
    }
    foreach ($nativeCmd in @('netsh', 'bcdedit', 'powercfg', 'powercfg.exe', 'reg', 'vssadmin', 'net', 'icacls', 'takeown', 'ipconfig', 'Dism.exe', 'sfc', 'chkdsk', 'pnputil', 'winget', 'robocopy')) {
        Set-Item -Path "Function:\$nativeCmd" -Value ([scriptblock]::Create("Invoke-DryNative '$nativeCmd' `$args"))
    }

    # Запис у файли: друкуємо лише шлях
    foreach ($fileCmd in @('Set-Content', 'Add-Content', 'Out-File', 'Export-Csv')) {
        Set-Item -Path "Function:\$fileCmd" -Value ([scriptblock]::Create("`$null = @(`$input); Show-Dry ('$fileCmd ' + (`$args | Where-Object { `$_ -is [string] -and `$_ -match '^[A-Za-z]:\\' } | Select-Object -First 1))"))
    }

    # Решта команд, що змінюють систему, просто друкуються
    foreach ($mutCmd in @('Set-ItemProperty', 'Remove-ItemProperty', 'New-Item', 'Set-MpPreference', 'Add-MpPreference',
            'Disable-MMAgent', 'Enable-MMAgent', 'Rename-Item', 'Register-ScheduledTask', 'Set-DnsClientServerAddress', 'Add-DnsClientDohServerAddress',
            'Set-NetAdapterAdvancedProperty', 'Set-SmbServerConfiguration', 'Set-NetFirewallProfile', 'Disable-WindowsOptionalFeature',
            'Enable-WindowsOptionalFeature', 'Optimize-Volume', 'Clear-RecycleBin', 'Checkpoint-Computer', 'Enable-ComputerRestore',
            'Restart-Computer', 'Export-WindowsDriver', 'Start-Process', 'Invoke-WebRequest', 'Invoke-Expression', 'Set-ExecutionPolicy', 'Stop-Process')) {
        Set-Item -Path "Function:\$mutCmd" -Value ([scriptblock]::Create("Show-Dry ('$mutCmd ' + (`$args -join ' '))"))
    }
}


# Вимірювання для порівняння «до / після»: ОЗП, кількість процесів і служб, затримка мережі, швидкість DNS. Лише читання.
function Get-SystemMetrics {
    $m = [ordered]@{}
    try {
        $os = Get-CimInstance Win32_OperatingSystem -ErrorAction Stop
        $m['Зайнята ОЗП, %'] = [math]::Round(100 * ($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / $os.TotalVisibleMemorySize)
    } catch {}
    try { $m['Процесів'] = @(Get-Process -ErrorAction Stop).Count } catch {}
    try { $m['Служб запущено'] = @(Get-Service -ErrorAction Stop | Where-Object { $_.Status -eq 'Running' }).Count } catch {}
    try {
        $ping = [System.Net.NetworkInformation.Ping]::new()
        $times = @()
        foreach ($i in 1..4) {
            $r = $ping.Send('1.1.1.1', 1500)
            if ($r.Status -eq 'Success') { $times += $r.RoundtripTime }
        }
        if ($times.Count -gt 0) { $m['Пінг до 1.1.1.1, мс'] = [math]::Round(($times | Measure-Object -Average).Average, 1) }
    } catch {}
    try {
        Clear-DnsClientCache -ErrorAction SilentlyContinue
        $times = @()
        foreach ($n in @('google.com', 'microsoft.com', 'wikipedia.org', 'github.com', 'cloudflare.com')) {
            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            $r = Resolve-DnsName -Name $n -Type A -DnsOnly -NoHostsFile -QuickTimeout -ErrorAction SilentlyContinue
            $sw.Stop()
            if ($r) { $times += $sw.Elapsed.TotalMilliseconds }
        }
        if ($times.Count -gt 0) { $m['DNS-запит (середнє), мс'] = [math]::Round(($times | Measure-Object -Average).Average) }
    } catch {}
    return $m
}

# Вимірює швидкість відповіді публічних DNS (за 2 проходи по 5 імен) і повертає найшвидший: 'Cloudflare', 'Google', 'Quad9' або 'Keep' (якщо виміряти не вдалося)
function Get-FastestDns {
    $cands = [ordered]@{ Cloudflare = '1.1.1.1'; Google = '8.8.8.8'; Quad9 = '9.9.9.9' }
    $names = @('google.com', 'microsoft.com', 'wikipedia.org', 'github.com', 'cloudflare.com')
    Write-Host "Вимірюємо швидкість DNS-серверів..."
    $rows = foreach ($k in $cands.Keys) {
        $total = 0.0; $count = 0; $fails = 0
        foreach ($round in 1..2) {
            foreach ($n in $names) {
                $sw = [System.Diagnostics.Stopwatch]::StartNew()
                $r = Resolve-DnsName -Name $n -Type A -Server $cands[$k] -DnsOnly -NoHostsFile -QuickTimeout -ErrorAction SilentlyContinue
                $sw.Stop()
                if ($r) { $total += $sw.Elapsed.TotalMilliseconds; $count++ } else { $fails++ }
            }
        }
        [pscustomobject]@{ DNS = $k; 'Середнє, мс' = $(if ($count -gt 0) { [math]::Round($total / $count) } else { $null }); Помилок = $fails }
    }
    $rows | Format-Table -AutoSize | Out-Host
    $best = $rows | Where-Object { $null -ne $_.'Середнє, мс' } | Sort-Object Помилок, 'Середнє, мс' | Select-Object -First 1
    if ($best) { Write-Host "Найшвидший: $($best.DNS)"; return [string]$best.DNS }
    Write-Warning "Не вдалося виміряти DNS (немає зв'язку?). DNS не змінюємо."
    return 'Keep'
}

# Початкові вимірювання (до змін)
Write-Host "Вимірюємо початковий стан системи (ОЗП, процеси, мережа)..."
$script:MetricsBefore = Get-SystemMetrics

Set-UiSection 'Резервна копія, точка відновлення, базові налаштування'
####### Резервна копія перед змінами (опціонально) ###########
# Режим: 'Ask' - запитати; 'Basic' - списки програм (winget і реєстр), служб, автозавантаження, мережевих параметрів (кілька КБ);
#        'Full' - Basic + драйвери сторонніх виробників (Export-WindowsDriver) і копія Робочого столу, Документів, Зображень у $BackupUserFoldersTo; 'None' - пропустити.
# Куди копіювати особисті теки (за потреби): наприклад 'E:\Backup'. Порожньо - питати в консолі (лише в режимі Full).
$BackupMode = Get-ProfileValue 'BackupMode' 'Ask'
$BackupUserFoldersTo = ''

if ($BackupMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Резервна копія перед змінами."
    Write-Host "  b - списки програм, служб, автозавантаження й мережевих параметрів (кілька КБ, для швидкої переінсталяції)"
    Write-Host "  f - плюс драйвери сторонніх виробників і копія Робочого столу/Документів/Зображень у обрану теку (може бути великою)"
    Write-Host "  n або Enter - пропустити"
    $bk = (Read-Host "Ваш вибір").Trim()
    $BackupMode = switch -Regex ($bk) {
        '^(b|и)$' { 'Basic' }
        '^(f|а)$' { 'Full' }
        default   { 'None' }
    }
}

if ($BackupMode -in 'Basic', 'Full') {
    $backupDir = "C:\Support\Backup\$(Get-Date -Format 'yyyy-MM-dd_HHmm')"
    Write-Host -ForegroundColor DarkMagenta "Створюємо резервну копію налаштувань: $backupDir"
    New-Item -Path $backupDir -ItemType Directory -Force | Out-Null

    # Список програм: winget export (для переінсталяції) і перелік із реєстру
    if (Get-Command winget.exe -ErrorAction SilentlyContinue) {
        winget export -o "$backupDir\winget-apps.json" --accept-source-agreements | Out-Null
    }
    @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*') |
        ForEach-Object { Get-ItemProperty -Path $_ -ErrorAction SilentlyContinue } |
        Where-Object { $_.DisplayName } | Select-Object DisplayName, DisplayVersion, Publisher | Sort-Object DisplayName -Unique |
        Export-Csv -Path "$backupDir\installed-programs.csv" -NoTypeInformation -Encoding UTF8

    # Служби, автозавантаження, мережа
    Get-CimInstance Win32_Service -ErrorAction SilentlyContinue | Select-Object Name, DisplayName, StartMode, State | Export-Csv -Path "$backupDir\services.csv" -NoTypeInformation -Encoding UTF8
    Get-CimInstance Win32_StartupCommand -ErrorAction SilentlyContinue | Select-Object Name, Command, Location, User | Export-Csv -Path "$backupDir\startup.csv" -NoTypeInformation -Encoding UTF8
    (ipconfig /all) + @('', '=== netsh int tcp show global ===') + (netsh int tcp show global) | Out-File -FilePath "$backupDir\network.txt" -Encoding UTF8
    Write-Host "Збережено: списки програм, служб, автозавантаження, мережі."

    if ($BackupMode -eq 'Full') {
        Write-Host "Експорт драйверів сторонніх виробників (може тривати кілька хвилин)..."
        Export-WindowsDriver -Online -Destination "$backupDir\drivers" -ErrorAction SilentlyContinue | Out-Null

        $dest = $BackupUserFoldersTo
        if (-not $dest -and -not $DryRun) { $dest = (Read-Host "Куди копіювати Робочий стіл, Документи, Зображення? Шлях на іншому диску (наприклад E:\Backup) або Enter - пропустити").Trim() }
        if ($dest) {
            $dest = Join-Path $dest "UserFolders_$(Get-Date -Format 'yyyy-MM-dd')"
            foreach ($pair in @(@('Desktop', 'Desktop'), @('MyDocuments', 'Documents'), @('MyPictures', 'Pictures'))) {
                $src = [Environment]::GetFolderPath($pair[0])
                if (-not $src -or -not (Test-Path $src)) { continue }
                if ($dest.StartsWith($src, [StringComparison]::OrdinalIgnoreCase)) { Write-Warning "Тека призначення всередині '$src': пропускаємо."; continue }
                Write-Host "Копіюємо $src -> $dest\$($pair[1])"
                robocopy $src "$dest\$($pair[1])" /E /XJ /R:1 /W:1 /MT:8 /NFL /NDL /NJH /NJS /NP | Out-Null
                if ($LASTEXITCODE -ge 8) { Write-Warning "robocopy для '$src' завершився з кодом $LASTEXITCODE (є помилки копіювання)." }
            }
        } else {
            Write-Host "Особисті теки не копіюємо (тека призначення не задана)."
        }
    }
}


# Ініціюємо змінні для роботи скрипта
$cortanaPath = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search"
$isWin11 = [Environment]::OSVersion.Version.Build -ge 22000

# Додаємо F8 для завантаження у безпечний режим. Дає змогу, якщо Windows перестане завантажуватись, перейти у безпечний режим натисканням F8 під час запуску Windows, як у старіших версіях.
Write-Host -ForegroundColor DarkMagenta "Виставляємо меню завантаження у legacy"
bcdedit /set "{current}" bootmenupolicy legacy
Add-Undo 'bcdedit /set "{current}" bootmenupolicy standard'

# Вмикаємо відновлення системи на C:\
Write-Host -ForegroundColor DarkMagenta "Вмикаємо відновлення системи на C:\"
Enable-ComputerRestore -Drive "$env:SystemDrive\"

# Виставляємо ліміт для точок відновлення у 5% від обсягу диска
Write-Host -ForegroundColor DarkMagenta "Виставляємо ліміт для точок відновлення у 5%"
vssadmin resize shadowstorage /for=C: /on=C: /maxsize=5%

# Примусове створення точок відновлення за запитом
REG ADD "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore" /V "SystemRestorePointCreationFrequency" /T REG_DWORD /D 0 /F

# Створення точки відновлення перед застосуванням скрипта
Checkpoint-Computer -Description "До застосування скрипта" -RestorePointType "MODIFY_SETTINGS"

# Налаштовуємо план живлення. Гібернацію та режим сну вимикаю (0 - це вимкнути), для монітора даємо 30 хвилин від мережі та 20 хвилин від батареї до вимкнення.
Write-Host -ForegroundColor DarkMagenta "Налаштовуємо план живлення"
powercfg.exe -change -monitor-timeout-ac 30
powercfg.exe -change -monitor-timeout-dc 20
powercfg.exe -change -disk-timeout-ac 0
powercfg.exe -change -disk-timeout-dc 0
powercfg.exe -change -standby-timeout-ac 0
powercfg.exe -change -standby-timeout-dc 0
powercfg.exe -change -hibernate-timeout-ac 0
powercfg.exe -change -hibernate-timeout-dc 0

<#
# Вмикаємо старі версії .NET Framework. Для тих, хто користується дуже старими застосунками чи іграми
Write-Host -ForegroundColor DarkMagenta "Вмикаємо .NET Framework 3.5"
Enable-WindowsOptionalFeature -Online -FeatureName NetFx3 -All
#>

# Вимкнення NBT-NS
# NBT-NS є старою, але все ще корисною технологією для розв'язання імен у локальних мережах, особливо для сумісності із застарілими системами.
# Якщо у вашій мережі немає застарілих систем, то задля безпеки NBT-NS краще вимкнути.
Write-Host -ForegroundColor DarkMagenta "Вимкнення NBT-NS"
$regkey = "HKLM:\SYSTEM\CurrentControlSet\services\NetBT\Parameters\Interfaces"
Get-ChildItem $regkey | ForEach-Object { Set-Reg "$regkey\$($_.PSChildName)" "NetbiosOptions" 2 }

# Увімкнення SMB підпису як 'always'. Збільшує витрати на обробку даних усередині мережі та не дає змоги під'єднатися старим пристроям, які не підтримують підпис SMB.
# З іншого боку, SMB підпис із параметром "always" забезпечує вищий рівень безпеки: захищає від атак типу MITM і гарантує цілісність даних.
# Якщо не користуєтесь локальними мережами або для вас безпека в мережі важливіша за невелику втрату швидкості, то цей пункт краще увімкнути.
Write-Host -ForegroundColor DarkMagenta "Увімкнення SMB підпису як 'always'"
$Parameters = @{
    RequireSecuritySignature = $True
    EnableSecuritySignature  = $True
    Confirm                  = $false
}
Set-SmbServerConfiguration @Parameters

# Блокування облікового запису на 30 хвилин після 5 неправильно введених паролів.
# Це ускладнить підбір пароля методом BruteForce.
Write-Host -ForegroundColor DarkMagenta "Встановлюємо правила безпеки облікового запису:"
Write-Host -ForegroundColor DarkMagenta "Заблокувати введення пароля на 30 хвилин `nпісля 5 невдалих спроб:"
net accounts /lockoutthreshold:5
# Тривалість блокування, хв.
net accounts /lockoutduration:30
# Час, після якого лічильник невдалих спроб скидається, хв.
net accounts /lockoutwindow:30

########## Прості доповнення ##########

# Якщо у вас досить потужний процесор і швидкий SSD, то є сенс прибрати затримку при завантаженні системи, щоб усе, що має завантажитись у пам'ять при автозавантаженні, робило це одночасно.
# Це робить трохи довшим запуск системи та створює більше навантаження при запуску.
# Якщо ви побачили робочий стіл, значить система повністю готова до роботи, нічого у фоні не підвантажується.
# Не рекомендується для слабких ПК або для людей, яким 10-15 секунд у швидкості завантаження системи важливіші за зручність.
Write-Host -ForegroundColor DarkMagenta "Вмикаємо запуск усього одночасно при вході користувача"
REG ADD "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize" /V "Startupdelayinmsec" /T REG_DWORD /D 0 /F

Set-UiSection 'Встановлення корисних програм'
####### Встановлення корисних програм ###########
# Режим вибору:
#   'Ask'     - показати список і запитати, що саме ставити (за замовчуванням)
#   'Default' - поставити рекомендований набір без питань
#   'All'     - поставити все з каталогу
#   'None'    - нічого не ставити
#   'List'    - лише показати каталог, нічого не ставити (перегляд)
#   'Custom'  - список, обраний у вікні (кнопка «Програми...») або в JSON-файлі налаштувань (поле Apps)
$AppsMode = Get-ProfileValue 'AppsMode' 'Ask'
if ($InstallApps -eq 'No') { $AppsMode = 'None'; $InstallAlwaysApps = $false }
elseif ($InstallApps -eq 'Yes' -and $AppsMode -in 'None', 'Ask') { $AppsMode = 'Default' }

# Каталог програм (змінні $InstallAlwaysApps і $AppCatalog) винесено вище, перед вікном вибору: його список програм береться звідти.

Set-UiSection 'Інтеграція програм: профіль PowerShell та політика виконання'
####### Інтеграція програм: профіль PowerShell та політика виконання ###########
# Блок у профілі PowerShell (Windows PowerShell і PowerShell 7) між маркерами. Повторний виклик замінює блок, а не дублює його.
# Видалення блоку записується в журнал відкату (Undo.ps1).
function Get-PowerShellProfilePaths {
    $docs = [Environment]::GetFolderPath('MyDocuments')
    return @((Join-Path $docs 'WindowsPowerShell\profile.ps1'), (Join-Path $docs 'PowerShell\profile.ps1'))
}

# За замовчуванням Windows (політика Restricted) не завантажує профіль PowerShell: дозволяємо локальні скрипти лише для поточного користувача.
function Initialize-ProfileExecution {
    try {
        $cu = [string](Get-ExecutionPolicy -Scope CurrentUser)
        $lm = [string](Get-ExecutionPolicy -Scope LocalMachine)
        $current = if ($cu -ne 'Undefined') { $cu } else { $lm }
        if ($current -in 'Restricted', 'AllSigned', 'Undefined') {
            Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned -Force
            Add-Undo "Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy $cu -Force"
        }
    } catch {
        Write-Warning "Не вдалося дозволити профіль PowerShell (політика виконання): $($_.Exception.Message)"
    }
}

function Set-ProfileBlock {
    param([string]$Id, [string]$Body)
    $begin = "# >>> WindowsSetup:$Id >>>"
    $end   = "# <<< WindowsSetup:$Id <<<"
    foreach ($file in (Get-PowerShellProfilePaths)) {
        try {
            New-Item -ItemType Directory -Path (Split-Path $file) -Force | Out-Null
            $text = ''
            if (Test-Path $file) { $text = [string](Get-Content -Path $file -Raw -Encoding UTF8) }
            $pattern = "(?s)\r?\n?" + [regex]::Escape($begin) + ".*?" + [regex]::Escape($end) + "\r?\n?"
            $text = [regex]::Replace($text, $pattern, '').TrimEnd()
            $text = ($text + "`r`n`r`n$begin`r`n$($Body.Trim())`r`n$end`r`n").TrimStart()
            [System.IO.File]::WriteAllText($file, $text, (New-Object System.Text.UTF8Encoding($true)))
        } catch {
            Write-Warning "Не вдалося записати блок '$Id' у профіль $file : $($_.Exception.Message)"
        }
    }
    $list = (Get-PowerShellProfilePaths | ForEach-Object { "'" + $_ + "'" }) -join ','
    $rx = "(?s)\r?\n?# >>> WindowsSetup:$Id >>>.*?# <<< WindowsSetup:$Id <<<\r?\n?"
    $tpl = 'foreach ($f in @(__LIST__)) { if (Test-Path $f) { $t = Get-Content -Path $f -Raw; $t = [regex]::Replace($t, "__RX__", ""); Set-Content -Path $f -Value $t -NoNewline -Encoding UTF8 } }'
    Add-Undo ($tpl.Replace('__LIST__', $list).Replace('__RX__', $rx))
}

# Спільний блок для CLI-інструментів (eza, bat, bottom): зручні команди, якщо відповідна програма встановлена.
# Вбудовані ls, cat тощо не перевизначаються.
function Set-RustToolsProfile {
    Initialize-ProfileExecution
    Set-ProfileBlock -Id 'rust-tools' -Body (@(
        'if (Get-Command eza -ErrorAction SilentlyContinue) {',
        '    function ll { eza -l --git --icons=auto @args }',
        '    function la { eza -la --git --icons=auto @args }',
        '    function lt { eza --tree --level=2 --icons=auto @args }',
        '}',
        'if (Get-Command bat -ErrorAction SilentlyContinue) { function bcat { bat --paging=never @args } }',
        'if (Get-Command btm -ErrorAction SilentlyContinue) { Set-Alias -Name top -Value btm }'
    ) -join "`r`n")
    Write-Host "Профіль PowerShell: додано команди ll, la, lt (eza), bcat (bat), top (bottom). Діють у нових вікнах."
}

# Оновлює PATH поточного сеансу після встановлення: winget і Chocolatey змінюють PATH лише для нових процесів.
function Update-SessionPath {
    $current = @($env:Path -split ';' | Where-Object { $_ })
    $fresh = @([Environment]::GetEnvironmentVariable('Path', 'Machine'), [Environment]::GetEnvironmentVariable('Path', 'User'), "$env:LOCALAPPDATA\Microsoft\WinGet\Links") |
        ForEach-Object { $_ -split ';' } | Where-Object { $_ -and ($current -notcontains $_) }
    $env:Path = (($current + @($fresh)) -join ';')
}

# Повертає повний шлях до програми або $null
function Find-Tool {
    param([string]$Name)
    Update-SessionPath
    $cmd = Get-Command $Name -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cmd) { return $cmd.Source }
    return $null
}

# Підключає delta до Git, коли встановлені обидві програми (викликається з PostInstall кожної, тож порядок установки неважливий).
# Наявні користувацькі значення не перезаписуються; кожна зміна потрапляє до журналу відкату.
function Set-GitDeltaConfig {
    $git = Find-Tool 'git'
    if (-not $git) {
        $candidate = Join-Path $env:ProgramFiles 'Git\cmd\git.exe'
        if (Test-Path $candidate) { $git = $candidate }
    }
    $delta = Find-Tool 'delta'
    if (-not $git -or -not $delta) { return }

    $settings = [ordered]@{
        'core.pager'             = 'delta'
        'interactive.diffFilter' = 'delta --color-only'
        'delta.navigate'         = 'true'
        'delta.line-numbers'     = 'true'
        'merge.conflictStyle'    = 'zdiff3'
    }
    foreach ($key in $settings.Keys) {
        $existing = & $git config --global --get $key 2>$null
        if ($existing) { continue }
        & $git config --global $key $settings[$key]
        Add-Undo "& '$git' config --global --unset $key"
    }
    Write-Host "Git: delta підключено як pager для git diff, log і show."
}

# Друкує каталог програм з нумерацією (для перегляду та вибору)
function Show-AppCatalog {
    param($Catalog, [string]$Title = "Корисні програми.")

    Write-Host ""
    Write-Host -ForegroundColor Cyan "$Title Позначка [*] - входить до рекомендованого набору, [+] - ставиться автоматично, якщо не обирати вручну."
    $lastGroup = ''
    for ($i = 0; $i -lt $Catalog.Count; $i++) {
        $app = $Catalog[$i]
        if ($app.Group -ne $lastGroup) {
            Write-Host -ForegroundColor Yellow "`n  $($app.Group)"
            $lastGroup = $app.Group
        }
        $mark = if ($app.Always) { '+' } elseif ($app.Default) { '*' } else { ' ' }
        Write-Host ("    {0,2}. [{1}] {2}" -f ($i + 1), $mark, $app.Name)
    }
}

# Повертає масив обраних програм залежно від режиму ($Mode) або відповіді користувача
function Select-Apps {
    param($Catalog, [string]$Mode, [string]$Title = "Корисні програми.")

    switch ($Mode) {
        'None'    { return @() }
        'List'    { Show-AppCatalog -Catalog $Catalog -Title $Title; return @() }
        'All'     { return @($Catalog) }
        'Default' { return @($Catalog | Where-Object { $_.Default }) }
        'Custom'  {
            # Список із вікна вибору (кнопка «Програми...») або з файлу налаштувань (поле Apps); без списку - рекомендований набір
            if ($null -eq $script:GuiApps) { return @($Catalog | Where-Object { $_.Default }) }
            return @($Catalog | Where-Object { $script:GuiApps -contains $_.Name })
        }
    }

    # Інтерфейс активний: список з прапорцями замість консольного меню (Скасувати = нічого не ставити)
    if ($script:UiDialogs) {
        try {
            $pickedNames = Show-AppPicker -Catalog $Catalog -Selected $null
            if ($null -eq $pickedNames) { return @() }
            return @($Catalog | Where-Object { $pickedNames -contains $_.Name })
        } catch {
            Write-Warning "Список програм недоступний ($($_.Exception.Message)). Вибір у консолі."
        }
    }

    Show-AppCatalog -Catalog $Catalog -Title $Title
    Write-Host ""
    Write-Host "Введіть номери через кому або діапазон (наприклад: 1,3,5-8)."
    Write-Host "  Enter або d - рекомендований набір,  a - усе,  n - нічого не ставити"
    $answer = (Read-Host "Ваш вибір").Trim()

    if ($answer -match '^(|d|д)$') { return @($Catalog | Where-Object { $_.Default }) }
    if ($answer -match '^(a|а)$')  { return @($Catalog) }
    if ($answer -match '^(n|н|0)$') { return @() }

    $indexes = [System.Collections.Generic.SortedSet[int]]::new()
    foreach ($token in ($answer -split '[,;\s]+' | Where-Object { $_ })) {
        if ($token -match '^(\d+)-(\d+)$') {
            foreach ($n in [int]$Matches[1]..[int]$Matches[2]) { [void]$indexes.Add($n) }
        } elseif ($token -match '^\d+$') {
            [void]$indexes.Add([int]$token)
        } else {
            Write-Warning "Пропускаю незрозумілий елемент: '$token'"
        }
    }
    $picked = foreach ($n in $indexes) {
        if ($n -ge 1 -and $n -le $Catalog.Count) { $Catalog[$n - 1] }
        else { Write-Warning "Немає програми з номером $n" }
    }
    return @($picked)
}

# Вибір, перегляд обраного та підтвердження (підтвердження - лише в режимі 'Ask')
function Invoke-AppSelection {
    param($Catalog, [string]$Mode, [string]$Title)
    do {
        $confirmed = $true
        $selected = @(Select-Apps -Catalog $Catalog -Mode $Mode -Title $Title)
        if ($selected.Count -gt 0) {
            Write-Host -ForegroundColor Cyan "`nБуде встановлено ($($selected.Count)):"
            $selected | ForEach-Object { Write-Host "  - $($_.Name)" }
            if ($Mode -eq 'Ask') {
                $confirm = (Read-Host "Підтвердити? Enter або y - так, r - обрати знову, n - скасувати").Trim()
                if ($confirm -match '^(r|р)$') { $confirmed = $false }
                elseif ($confirm -match '^(n|н)$') { $selected = @() }
            }
        }
    } until ($confirmed)
    return @($selected)
}

# Встановлює програму з GitHub Releases (для пакетів, яких немає у winget/Chocolatey).
#   Kind = 'msi' - тиха установка через msiexec (потрібні права адміністратора);
#   Kind = 'zip' - portable-архів розпаковується у %LOCALAPPDATA%\Programs\<Dir>, створюється ярлик у меню «Пуск».
# Asset / AssetArm - регулярні вирази для імені файлу у релізі (x64 / ARM64).
function Install-FromGitHub {
    param($App)

    [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
    $pattern = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -and $App.AssetArm) { $App.AssetArm } else { $App.Asset }
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$($App.GitHub)/releases/latest" -Headers @{ 'User-Agent' = 'WindowsSetup' } -UseBasicParsing
    $asset = $release.assets | Where-Object { $_.name -match $pattern } | Select-Object -First 1
    if (-not $asset) { throw "У релізі $($release.tag_name) немає файлу за шаблоном '$pattern'" }

    $tmp = Join-Path $env:TEMP ('gh_' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $tmp -Force | Out-Null
    try {
        $file = Join-Path $tmp $asset.name
        Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $file -UseBasicParsing

        # GitHub віддає SHA-256 у полі digest ('sha256:...'); якщо воно є - звіряємо.
        if ($asset.digest -match '^sha256:(?<h>[0-9a-fA-F]{64})$') {
            if ((Get-FileHash -Path $file -Algorithm SHA256).Hash -ne $Matches['h']) {
                throw "Контрольна сума SHA-256 не збігається: $($asset.name)"
            }
        }

        if ($App.Kind -eq 'msi') {
            $proc = Start-Process -FilePath msiexec.exe -ArgumentList "/i `"$file`" /qn /norestart" -Wait -PassThru
            return ($proc.ExitCode -in 0, 1641, 3010)
        }

        $dir = Join-Path $env:LOCALAPPDATA "Programs\$($App.Dir)"
        if (Test-Path $dir) { Remove-Item -Path $dir -Recurse -Force }
        Expand-Archive -Path $file -DestinationPath $dir -Force

        # Шукаємо виконуваний файл: спершу за назвою, інакше найбільший .exe в архіві.
        $exes = @(Get-ChildItem -Path $dir -Filter *.exe -Recurse)
        $exe = $exes | Where-Object { $_.Name -match $App.Exe } | Sort-Object Length -Descending | Select-Object -First 1
        if (-not $exe) { $exe = $exes | Sort-Object Length -Descending | Select-Object -First 1 }
        if (-not $exe) { throw "В архіві $($asset.name) немає .exe" }

        $startMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
        $lnk = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $startMenu "$($App.Dir).lnk"))
        $lnk.TargetPath = $exe.FullName
        $lnk.WorkingDirectory = $exe.DirectoryName
        $lnk.Save()
        return $true
    } finally {
        Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue
    }
}


# Встановлення програми з останнього релізу GitHub (коли її немає у winget): MSI (тихо), EXE-інсталятор (інтерактивно) або ZIP (розпаковка + ярлик).
# Контрольну суму перевіряємо за полем digest релізу або за файлом .sha256 / SHA256SUMS, якщо вони є.
function Install-GitHubRelease {
    param([string]$Repo, [string]$Name)

    try {
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'WindowsSetup' } -ErrorAction Stop
        $assets = @($rel.assets | Where-Object { $_.name -notmatch '(?i)arm64|aarch64|linux|macos|darwin|\.sha256$|\.sig$|\.asc$|source|\.txt$' })
        $asset = $null
        foreach ($pattern in @('*x64*.msi', '*.msi', '*x64*setup*.exe', '*setup*.exe', '*install*.exe', '*x64*.zip', '*win*.zip', '*.zip')) {
            $asset = $assets | Where-Object { $_.name -like $pattern } | Select-Object -First 1
            if ($asset) { break }
        }
        if (-not $asset) {
            Write-Warning "$Name ($Repo $($rel.tag_name)): у релізі немає придатного файлу Windows (.msi, .exe, .zip). Файли: $((@($rel.assets) | ForEach-Object { $_.name }) -join ', ')"
            return $false
        }

        $dir = Join-Path $env:TEMP "WindowsSetup_$($Name -replace '[^\w]', '')"
        New-Item -Path $dir -ItemType Directory -Force | Out-Null
        $file = Join-Path $dir $asset.name
        Write-Host "Завантажуємо $($asset.name) ($($rel.tag_name))..."
        Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $file -UseBasicParsing -ErrorAction Stop

        # Контрольна сума
        $expected = $null
        if ($asset.digest -match '^sha256:([0-9a-fA-F]{64})$') {
            $expected = $Matches[1]
        } else {
            $sumAsset = @($rel.assets) | Where-Object { $_.name -eq "$($asset.name).sha256" -or $_.name -match '(?i)sha256sums?(\.txt)?$' } | Select-Object -First 1
            if ($sumAsset) {
                $txt = (Invoke-WebRequest -Uri $sumAsset.browser_download_url -UseBasicParsing -ErrorAction Stop).Content
                if ($txt -is [byte[]]) { $txt = [System.Text.Encoding]::UTF8.GetString($txt) }
                if ($txt -match ("(?im)^([0-9a-f]{64})\s+\*?" + [regex]::Escape($asset.name))) { $expected = $Matches[1] }
                elseif ($sumAsset.name -like '*.sha256' -and $txt -match '(?i)\b([0-9a-f]{64})\b') { $expected = $Matches[1] }
            }
        }
        if ($expected) {
            $actual = (Get-FileHash -Path $file -Algorithm SHA256).Hash
            if ($actual -ne $expected) {
                Write-Warning "${Name}: контрольна сума не збігається (очікувалась $expected, отримано $actual). Файл видалено, встановлення скасовано."
                Remove-Item -Path $file -Force -ErrorAction SilentlyContinue
                return $false
            }
            Write-Host "Контрольну суму SHA-256 перевірено."
        } else {
            Write-Warning "${Name}: контрольну суму перевірити не вдалося (у релізі її немає). Файл завантажено з офіційного репозиторію $Repo."
        }

        switch -Regex ($asset.name) {
            '\.msi$' {
                $p = Start-Process -FilePath 'msiexec.exe' -ArgumentList @('/i', "`"$file`"", '/qn', '/norestart') -Wait -PassThru
                return ($p.ExitCode -in 0, 1641, 3010)
            }
            '\.exe$' {
                Write-Host "Запускаємо інсталятор $($asset.name): завершіть встановлення у вікні інсталятора."
                $p = Start-Process -FilePath $file -Wait -PassThru
                return ($p.ExitCode -eq 0)
            }
            '\.zip$' {
                $target = Join-Path $env:ProgramFiles ($Name -replace '[^\w\-]', '')
                Expand-Archive -Path $file -DestinationPath $target -Force
                $exe = Get-ChildItem -Path $target -Filter *.exe -Recurse -ErrorAction SilentlyContinue | Sort-Object { $_.Name -notlike "*$($Name -replace '[^\w]', '')*" }, { $_.FullName.Length } | Select-Object -First 1
                if ($exe) {
                    $lnk = Join-Path "$env:ProgramData\Microsoft\Windows\Start Menu\Programs" "$Name.lnk"
                    $sc = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
                    $sc.TargetPath = $exe.FullName
                    $sc.WorkingDirectory = $exe.DirectoryName
                    $sc.Save()
                    Write-Host "Розпаковано в $target, ярлик у меню «Пуск»: $Name"
                    return $true
                }
                Write-Warning "${Name}: у архіві не знайдено .exe (розпаковано в $target)."
                return $false
            }
        }
        return $false
    } catch {
        Write-Warning "${Name}: не вдалося встановити з GitHub ($Repo): $($_.Exception.Message)"
        return $false
    } finally {
        if ($dir) { Remove-Item -Path $dir -Recurse -Force -ErrorAction SilentlyContinue }
    }
}

# Встановлює обрані пакети через winget, а якщо його немає - через Chocolatey (пакети з полем GitHub - з релізів GitHub)
function Install-Packages {
    param($Items, [string]$Label = 'програм')

    if ($Items.Count -eq 0) {
        Write-Host -ForegroundColor DarkMagenta "Встановлення ($Label) пропущено"
        return
    }

    if ($DryRun) {
        Show-Dry "встановити ($Label): $((@($Items) | ForEach-Object { $_.Name }) -join '; ')"
        return
    }

    Write-Host -ForegroundColor DarkMagenta "Встановлюємо обране ($Label): $($Items.Count)"
    $choco = "$env:ProgramData\chocolatey\bin\choco.exe"
    $useWinget = [bool](Get-Command winget.exe -ErrorAction SilentlyContinue)
    $needPackageManager = @($Items | Where-Object { -not $_.GitHub }).Count -gt 0

    if ($needPackageManager -and -not $useWinget) {
        # winget входить до «Інсталятора застосунків» (App Installer). Якщо його немає - використовуємо Chocolatey.
        Write-Warning "winget не знайдено. Використовуємо Chocolatey як запасний варіант."
        if (-not (Test-Path $choco)) {
            try {
                Set-ExecutionPolicy Bypass -Scope Process -Force
                [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
                Invoke-Expression ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
            } catch {
                Write-Warning "Не вдалося встановити Chocolatey: $($_.Exception.Message)"
            }
        }
    }

    $noManager = ($needPackageManager -and -not $useWinget -and -not (Test-Path $choco))
    if ($noManager) { Write-Warning "Немає ні winget, ні Chocolatey: пакети без GitHub-релізу пропускаємо." }

    $results = [System.Collections.Generic.List[object]]::new()
    foreach ($app in $Items) {
        if (-not $app.Winget -and -not $app.Choco -and -not $app.GitHub) {
            # Пакета немає в менеджерах пакетів - лише підказка, де завантажити вручну.
            Write-Host -ForegroundColor Yellow "$($app.Name): немає у winget/Chocolatey. Завантажте вручну: $($app.Url)"
            $results.Add([pscustomobject]@{ Пакет = $app.Name; Результат = 'Вручну' })
            continue
        }
        Write-Host -ForegroundColor DarkMagenta "Встановлюємо: $($app.Name)"
        $ok = $false
        try {
            if ($app.GitHub) {
                if ($app.Kind) {
                    # Відомі назви файлів релізу (Kind/Asset/Dir) - точна установка
                    $ok = [bool](Install-FromGitHub -App $app)
                } else {
                    # Загальний варіант: пошук підхожого файлу в останньому релізі + перевірка SHA-256
                    $ok = [bool](Install-GitHubRelease -Repo $app.GitHub -Name $app.Name)
                }
            } elseif ($noManager) {
                Write-Warning "$($app.Name): немає менеджера пакетів, пропущено."
            } elseif ($useWinget -and $app.Winget) {
                # Out-Host потрібен, щоб вивід winget не потрапив у результат і не змішався зі статусом.
                # -1978335189 (0x8A15002B) - програма вже встановлена й оновлення не потрібне.
                winget install --id $app.Winget -e --source winget --silent --accept-package-agreements --accept-source-agreements | Out-Host
                $ok = ($LASTEXITCODE -eq 0 -or $LASTEXITCODE -eq -1978335189)
            } elseif (-not $app.Choco) {
                Write-Warning "$($app.Name): немає пакета для наявного менеджера пакетів, пропущено."
            } else {
                # Пакет лише в Chocolatey (або winget недоступний): за потреби встановлюємо Chocolatey.
                if (-not (Test-Path $choco)) {
                    try {
                        Set-ExecutionPolicy Bypass -Scope Process -Force
                        [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
                        Invoke-Expression ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
                    } catch { Write-Warning "Не вдалося встановити Chocolatey: $($_.Exception.Message)" }
                }
                if (Test-Path $choco) {
                    # 1641 і 3010 означають успіх, але потрібне перезавантаження.
                    & $choco install $app.Choco -y --no-progress | Out-Host
                    $ok = ($LASTEXITCODE -in 0, 1641, 3010)
                } else { Write-Warning "$($app.Name): Chocolatey недоступний, пропущено." }
            }
        } catch {
            Write-Warning "Помилка під час встановлення $($app.Name): $($_.Exception.Message)"
        }
        if ($ok -and $app.PostInstall) {
            try { & $app.PostInstall } catch { Write-Warning "Помилка після встановлення $($app.Name): $($_.Exception.Message)" }
        }
        $results.Add([pscustomobject]@{ Пакет = $app.Name; Результат = $(if ($ok) { 'OK' } else { 'Помилка' }) })
        if ($ok) { $script:PkgOk.Add($app.Name) } else { $script:PkgFailed.Add($app.Name) }
    }
    Write-Host -ForegroundColor DarkMagenta "Підсумок встановлення ($Label):"
    $results | Format-Table -AutoSize | Out-Host
}

$selectedApps = Invoke-AppSelection -Catalog $AppCatalog -Mode $AppsMode -Title "Корисні програми."

# Програми Always додаємо автоматично, коли вибір не робився вручну (режими 'None' і 'Default'). Якщо програми обрано вручну
# (консоль, вікно, файл налаштувань) - виконується саме цей вибір, і Always можна не ставити.
if ($InstallAlwaysApps -and -not (Test-UiStop) -and $AppsMode -in 'None', 'Default') {
    $alwaysApps = @($AppCatalog | Where-Object { $_.Always -and $selectedApps.Name -notcontains $_.Name })
    if ($alwaysApps.Count -gt 0) {
        Write-Host -ForegroundColor Cyan "Автоматично додано (встановлюються завжди): $(($alwaysApps | ForEach-Object { $_.Name }) -join '; ')"
        $selectedApps = @($selectedApps) + $alwaysApps
    }
}
Install-Packages -Items $selectedApps -Label 'програм'

Set-UiSection 'Бібліотеки та середовища виконання (DirectX, Visual C++, .NET тощо)'
####### Бібліотеки та середовища виконання (DirectX, Visual C++, .NET тощо) ###########
# Потрібні іграм і програмам, які без них не запускаються (помилки на кшталт d3dx9_43.dll, msvcp140.dll, MSVCR100.dll).
# Режими: 'Ask' - показати список і запитати; 'Default' - рекомендований набір; 'All' - усе; 'None' - пропустити; 'List' - лише показати.
$RuntimesMode = Get-ProfileValue 'RuntimesMode' 'Ask'

# Формат як у каталозі програм. Рекомендований набір (Default = $true) покриває більшість ігор і програм.
$RuntimeCatalog = @(
    @{ Group = 'DirectX';                  Name = 'DirectX End-User Runtime (D3DX9/10/11, XAudio, XInput; старі ігри)'; Winget = 'Microsoft.DirectX';               Choco = 'directx';                    Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2015-2022 (x64)';  Winget = 'Microsoft.VCRedist.2015+.x64'; Choco = 'vcredist140';              Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2015-2022 (x86)';  Winget = 'Microsoft.VCRedist.2015+.x86'; Choco = 'vcredist140';              Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2013 (x64)';       Winget = 'Microsoft.VCRedist.2013.x64';  Choco = 'vcredist2013';             Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2013 (x86)';       Winget = 'Microsoft.VCRedist.2013.x86';  Choco = 'vcredist2013';             Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2012 (x64)';       Winget = 'Microsoft.VCRedist.2012.x64';  Choco = 'vcredist2012';             Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2012 (x86)';       Winget = 'Microsoft.VCRedist.2012.x86';  Choco = 'vcredist2012';             Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2010 (x64)';       Winget = 'Microsoft.VCRedist.2010.x64';  Choco = 'vcredist2010';             Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2010 (x86)';       Winget = 'Microsoft.VCRedist.2010.x86';  Choco = 'vcredist2010';             Default = $true  }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2008 (x64)';       Winget = 'Microsoft.VCRedist.2008.x64';  Choco = 'vcredist2008';             Default = $false }
    @{ Group = 'Visual C++ Redistributable'; Name = 'Visual C++ 2008 (x86)';       Winget = 'Microsoft.VCRedist.2008.x86';  Choco = 'vcredist2008';             Default = $false }
    @{ Group = '.NET і веб-компоненти';    Name = '.NET Desktop Runtime 8 (LTS)';  Winget = 'Microsoft.DotNet.DesktopRuntime.8';  Choco = 'dotnet-8.0-desktopruntime';  Default = $true  }
    @{ Group = '.NET і веб-компоненти';    Name = '.NET Desktop Runtime 10 (LTS)'; Winget = 'Microsoft.DotNet.DesktopRuntime.10'; Choco = 'dotnet-desktopruntime';      Default = $true  }
    @{ Group = '.NET і веб-компоненти';    Name = 'Microsoft Edge WebView2 Runtime'; Winget = 'Microsoft.EdgeWebView2Runtime';     Choco = 'webview2-runtime';           Default = $true  }
    @{ Group = 'Інше';                     Name = 'Java 21 (Temurin JRE; Minecraft та Java-програми)'; Winget = 'EclipseAdoptium.Temurin.21.JRE'; Choco = 'temurin21jre'; Default = $false }
)

$selectedRuntimes = Invoke-AppSelection -Catalog $RuntimeCatalog -Mode $RuntimesMode -Title "Бібліотеки та середовища виконання."
Install-Packages -Items $selectedRuntimes -Label 'бібліотек'

Set-UiSection 'Базові налаштування: телеметрія, служби, застосунки, зручність'
if (-not (Test-UiStop)) {

# Попередження про червоні помилки, що можуть бути далі
Write-Warning "Помилки на наступних етапах можуть бути з двох причин:`n1. Сервіс уже в ручному режимі чи його не існує`n2. Пакунок AppX не встановлено"
Start-Sleep 15

Write-Host -ForegroundColor DarkMagenta "Запускаємо O&O ShutUp10, щоб вимкнути телеметрію, Copilot, Recall"
# Щоб не завантажувати файл конфігурації окремо, я записую його прямо з цього скрипта у файл. Тоді достатньо завантажити лише O&O ShutUp10. І файл конфігурації, і O&O ShutUp10 видаляються після завершення роботи.
$configText = @"
P001	+	# Disable sharing of handwriting data (Category: Privacy)
P002	+	# Disable sharing of handwriting error reports (Category: Privacy)
P003	+	# Disable Inventory Collector (Category: Privacy)
P004	-	# Disable camera in logon screen (Category: Privacy)
P005	+	# Disable and reset Advertising ID and info for the machine (Category: Privacy)
P006	+	# Disable and reset Advertising ID and info (Category: Privacy)
P008	+	# Disable transmission of typing information (Category: Privacy)
P026	+	# Disable advertisements via Bluetooth (Category: Privacy)
P027	+	# Disable the Windows Customer Experience Improvement Program (Category: Privacy)
P028	+	# Disable backup of text messages into the cloud (Category: Privacy)
P064	+	# Disable suggestions in the timeline (Category: Privacy)
P065	+	# Disable suggestions in Start (Category: Privacy)
P066	+	# Disable tips, tricks, and suggestions when using Windows (Category: Privacy)
P067	+	# Disable showing suggested content in the Settings app (Category: Privacy)
P070	+	# Disable the possibility of suggesting to finish the setup of the device (Category: Privacy)
P069	-	# Disable Windows Error Reporting (Category: Privacy)
P009	-	# Disable biometrical features (Category: Privacy)
P010	-	# Disable app notifications (Category: Privacy)
P015	-	# Disable access to local language for browsers (Category: Privacy)
P068	-	# Disable text suggestions when typing on the software keyboard (Category: Privacy)
P016	-	# Disable sending URLs from apps to Windows Store (Category: Privacy)
A001	+	# Disable recordings of user activity (Category: Activity History and Clipboard)
A002	+	# Disable storing users' activity history (Category: Activity History and Clipboard)
A003	+	# Disable the submission of user activities to Microsoft (Category: Activity History and Clipboard)
A004	+	# Disable storage of clipboard history for whole machine (Category: Activity History and Clipboard)
A006	+	# Disable storage of clipboard history (Category: Activity History and Clipboard)
A005	+	# Disable the transfer of the clipboard to other devices via the cloud (Category: Activity History and Clipboard)
P007	+	# Disable app access to user account information (Category: App Privacy)
P036	+	# Disable app access to user account information (Category: App Privacy)
P025	+	# Disable Windows tracking of app starts (Category: App Privacy)
P033	+	# Disable app access to diagnostics information (Category: App Privacy)
P023	+	# Disable app access to diagnostics information (Category: App Privacy)
P056	-	# Disable app access to device location (Category: App Privacy)
P057	-	# Disable app access to device location (Category: App Privacy)
P012	-	# Disable app access to camera (Category: App Privacy)
P034	-	# Disable app access to camera (Category: App Privacy)
P013	-	# Disable app access to microphone (Category: App Privacy)
P035	-	# Disable app access to microphone (Category: App Privacy)
P062	-	# Disable app access to use voice activation (Category: App Privacy)
P063	-	# Disable app access to use voice activation when device is locked (Category: App Privacy)
P081	-	# Disable the standard app for the headset button (Category: App Privacy)
P047	-	# Disable app access to notifications (Category: App Privacy)
P019	-	# Disable app access to notifications (Category: App Privacy)
P048	-	# Disable app access to motion (Category: App Privacy)
P049	-	# Disable app access to movements (Category: App Privacy)
P020	-	# Disable app access to contacts (Category: App Privacy)
P037	-	# Disable app access to contacts (Category: App Privacy)
P011	-	# Disable app access to calendar (Category: App Privacy)
P038	-	# Disable app access to calendar (Category: App Privacy)
P050	-	# Disable app access to phone calls (Category: App Privacy)
P051	-	# Disable app access to phone calls (Category: App Privacy)
P018	-	# Disable app access to call history (Category: App Privacy)
P039	-	# Disable app access to call history (Category: App Privacy)
P021	-	# Disable app access to email (Category: App Privacy)
P040	-	# Disable app access to email (Category: App Privacy)
P022	-	# Disable app access to tasks (Category: App Privacy)
P041	-	# Disable app access to tasks (Category: App Privacy)
P014	-	# Disable app access to messages (Category: App Privacy)
P042	-	# Disable app access to messages (Category: App Privacy)
P052	-	# Disable app access to radios (Category: App Privacy)
P053	-	# Disable app access to radios (Category: App Privacy)
P054	-	# Disable app access to unpaired devices (Category: App Privacy)
P055	-	# Disable app access to unpaired devices (Category: App Privacy)
P029	-	# Disable app access to documents (Category: App Privacy)
P043	-	# Disable app access to documents (Category: App Privacy)
P030	-	# Disable app access to images (Category: App Privacy)
P044	-	# Disable app access to images (Category: App Privacy)
P031	-	# Disable app access to videos (Category: App Privacy)
P045	-	# Disable app access to videos (Category: App Privacy)
P032	-	# Disable app access to the file system (Category: App Privacy)
P046	-	# Disable app access to the file system (Category: App Privacy)
P058	-	# Disable app access to unpaired devices (Category: App Privacy)
P059	-	# Disable app access to unpaired devices (Category: App Privacy)
P060	-	# Disable app access to eye tracking (Category: App Privacy)
P061	-	# Disable app access to eye tracking (Category: App Privacy)
P071	-	# Disable the ability for apps to take screenshots (Category: App Privacy)
P072	-	# Disable the ability for apps to take screenshots (Category: App Privacy)
P073	-	# Disable the ability for desktop apps to take screenshots (Category: App Privacy)
P074	-	# Disable the ability for apps to take screenshots without borders (Category: App Privacy)
P075	-	# Disable the ability for apps to take screenshots without borders (Category: App Privacy)
P076	-	# Disable the ability for desktop apps to take screenshots without margins (Category: App Privacy)
P077	-	# Disable app access to music libraries (Category: App Privacy)
P078	-	# Disable app access to music libraries (Category: App Privacy)
P079	-	# Disable app access to downloads folder (Category: App Privacy)
P080	-	# Disable app access to downloads folder (Category: App Privacy)
P024	-	# Prohibit apps from running in the background (Category: App Privacy)
S001	-	# Disable password reveal button (Category: Security)
S002	+	# Disable user steps recorder (Category: Security)
S003	+	# Disable telemetry (Category: Security)
S008	-	# Disable Internet access of Windows Media Digital Rights Management (DRM) (Category: Security)
E101	+	# Disable tracking in the web (Category: Microsoft Edge (new version based on Chromium))
E201	+	# Disable tracking in the web (Category: Microsoft Edge (new version based on Chromium))
E115	+	# Disable check for saved payment methods by sites (Category: Microsoft Edge (new version based on Chromium))
E215	+	# Disable check for saved payment methods by sites (Category: Microsoft Edge (new version based on Chromium))
E118	+	# Disable personalizing advertising, search, news and other services (Category: Microsoft Edge (new version based on Chromium))
E218	+	# Disable personalizing advertising, search, news and other services (Category: Microsoft Edge (new version based on Chromium))
E107	+	# Disable automatic completion of web addresses in address bar (Category: Microsoft Edge (new version based on Chromium))
E207	+	# Disable automatic completion of web addresses in address bar (Category: Microsoft Edge (new version based on Chromium))
E111	+	# Disable user feedback in toolbar (Category: Microsoft Edge (new version based on Chromium))
E211	+	# Disable user feedback in toolbar (Category: Microsoft Edge (new version based on Chromium))
E112	+	# Disable storing and autocompleting of credit card data on websites (Category: Microsoft Edge (new version based on Chromium))
E212	+	# Disable storing and autocompleting of credit card data on websites (Category: Microsoft Edge (new version based on Chromium))
E109	+	# Disable form suggestions (Category: Microsoft Edge (new version based on Chromium))
E209	+	# Disable form suggestions (Category: Microsoft Edge (new version based on Chromium))
E121	+	# Disable suggestions from local providers (Category: Microsoft Edge (new version based on Chromium))
E221	-	# Disable suggestions from local providers (Category: Microsoft Edge (new version based on Chromium))
E103	+	# Disable search and website suggestions (Category: Microsoft Edge (new version based on Chromium))
E203	-	# Disable search and website suggestions (Category: Microsoft Edge (new version based on Chromium))
E123	+	# Disable shopping assistant in Microsoft Edge (Category: Microsoft Edge (new version based on Chromium))
E223	+	# Disable shopping assistant in Microsoft Edge (Category: Microsoft Edge (new version based on Chromium))
E124	-	# Disable Edge bar (Category: Microsoft Edge (new version based on Chromium))
E224	+	# Disable Edge bar (Category: Microsoft Edge (new version based on Chromium))
E128	-	# Disable Sidebar in Microsoft Edge (Category: Microsoft Edge (new version based on Chromium))
E228	-	# Disable Sidebar in Microsoft Edge (Category: Microsoft Edge (new version based on Chromium))
E119	-	# Disable use of web service to resolve navigation errors (Category: Microsoft Edge (new version based on Chromium))
E219	-	# Disable use of web service to resolve navigation errors (Category: Microsoft Edge (new version based on Chromium))
E120	-	# Disable suggestion of similar sites when website cannot be found (Category: Microsoft Edge (new version based on Chromium))
E220	-	# Disable suggestion of similar sites when website cannot be found (Category: Microsoft Edge (new version based on Chromium))
E122	-	# Disable preload of pages for faster browsing and searching (Category: Microsoft Edge (new version based on Chromium))
E222	-	# Disable preload of pages for faster browsing and searching (Category: Microsoft Edge (new version based on Chromium))
E125	-	# Disable saving passwords for websites (Category: Microsoft Edge (new version based on Chromium))
E225	-	# Disable saving passwords for websites (Category: Microsoft Edge (new version based on Chromium))
E126	-	# Disable site safety services for more information about a visited website (Category: Microsoft Edge (new version based on Chromium))
E226	-	# Disable site safety services for more information about a visited website (Category: Microsoft Edge (new version based on Chromium))
E106	-	# Disable SmartScreen Filter (Category: Microsoft Edge (new version based on Chromium))
E206	-	# Disable SmartScreen Filter (Category: Microsoft Edge (new version based on Chromium))
E127	-	# Disable typosquatting checker for site addresses (Category: Microsoft Edge (new version based on Chromium))
E227	-	# Disable typosquatting checker for site addresses (Category: Microsoft Edge (new version based on Chromium))
E001	+	# Disable tracking in the web (Category: Microsoft Edge (legacy version))
E002	+	# Disable page prediction (Category: Microsoft Edge (legacy version))
E003	+	# Disable search and website suggestions (Category: Microsoft Edge (legacy version))
E008	+	# Disable Cortana in Microsoft Edge (Category: Microsoft Edge (legacy version))
E007	+	# Disable automatic completion of web addresses in address bar (Category: Microsoft Edge (legacy version))
E010	+	# Disable showing search history (Category: Microsoft Edge (legacy version))
E011	+	# Disable user feedback in toolbar (Category: Microsoft Edge (legacy version))
E012	+	# Disable storing and autocompleting of credit card data on websites (Category: Microsoft Edge (legacy version))
E009	-	# Disable form suggestions (Category: Microsoft Edge (legacy version))
E004	-	# Disable sites saving protected media licenses on my device (Category: Microsoft Edge (legacy version))
E005	-	# Do not optimize web search results on the task bar for screen reader (Category: Microsoft Edge (legacy version))
E013	+	# Disable Microsoft Edge launch in the background (Category: Microsoft Edge (legacy version))
E014	+	# Disable loading the start and new tab pages in the background (Category: Microsoft Edge (legacy version))
E006	-	# Disable SmartScreen Filter (Category: Microsoft Edge (legacy version))
F002	+	# Disable telemetry for Microsoft Office (Category: Microsoft Office)
F014	+	# Disable diagnostic data submission (Category: Microsoft Office)
F015	+	# Disable participation in the Customer Experience Improvement Program (Category: Microsoft Office)
F016	+	# Disable the display of LinkedIn information (Category: Microsoft Office)
F001	+	# Disable inline text prediction in mails (Category: Microsoft Office)
F003	+	# Disable logging for Microsoft Office Telemetry Agent (Category: Microsoft Office)
F004	+	# Disable upload of data for Microsoft Office Telemetry Agent (Category: Microsoft Office)
F005	+	# Obfuscate file names when uploading telemetry data (Category: Microsoft Office)
F007	+	# Disable Microsoft Office surveys (Category: Microsoft Office)
F008	+	# Disable feedback to Microsoft (Category: Microsoft Office)
F009	+	# Disable Microsoft's feedback tracking (Category: Microsoft Office)
F006	-	# Disable automatic receipt of updates (Category: Microsoft Office)
F010	-	# Disable connected experiences in Office (Category: Microsoft Office)
F011	-	# Disable connected experiences with content analytics (Category: Microsoft Office)
F012	-	# Disable online content downloading for connected experiences (Category: Microsoft Office)
F013	-	# Disable optional connected experiences in Office (Category: Microsoft Office)
Y001	-	# Disable synchronization of all settings (Category: Synchronization of Windows Settings)
Y002	-	# Disable synchronization of design settings (Category: Synchronization of Windows Settings)
Y003	-	# Disable synchronization of browser settings (Category: Synchronization of Windows Settings)
Y004	-	# Disable synchronization of credentials (passwords) (Category: Synchronization of Windows Settings)
Y005	-	# Disable synchronization of language settings (Category: Synchronization of Windows Settings)
Y006	-	# Disable synchronization of accessibility settings (Category: Synchronization of Windows Settings)
Y007	-	# Disable synchronization of advanced Windows settings (Category: Synchronization of Windows Settings)
C012	+	# Disable and reset Cortana (Category: Cortana (Personal Assistant))
C002	+	# Disable Input Personalization (Category: Cortana (Personal Assistant))
C013	+	# Disable online speech recognition (Category: Cortana (Personal Assistant))
C007	+	# Cortana and search are disallowed to use location (Category: Cortana (Personal Assistant))
C008	+	# Disable web search from Windows Desktop Search (Category: Cortana (Personal Assistant))
C009	+	# Disable display web results in Search (Category: Cortana (Personal Assistant))
C010	+	# Disable download and updates of speech recognition and speech synthesis models (Category: Cortana (Personal Assistant))
C011	+	# Disable cloud search (Category: Cortana (Personal Assistant))
C014	+	# Disable Cortana above lock screen (Category: Cortana (Personal Assistant))
C015	+	# Disable the search highlights in the taskbar (Category: Cortana (Personal Assistant))
C101	+	# Disable the Windows Copilot (Category: Windows Copilot)
C201	+	# Disable the Windows Copilot (Category: Windows Copilot)
C102	+	# Disable the Copilot button from the taskbar (Category: Windows Copilot)
C103	+	# Disable Windows Copilot+ Recall (Category: Windows Copilot)
C203	+	# Disable Windows Copilot+ Recall (Category: Windows Copilot)
L001	-	# Disable functionality to locate the system (Category: Location Services)
L003	-	# Disable scripting functionality to locate the system (Category: Location Services)
L004	-	# Disable sensors for locating the system and its orientation (Category: Location Services)
L005	-	# Disable Windows Geolocation Service (Category: Location Services)
U001	+	# Disable application telemetry (Category: User Behavior)
U004	+	# Disable diagnostic data from customizing user experiences for whole machine (Category: User Behavior)
U005	+	# Disable the use of diagnostic data for a tailor-made user experience (Category: User Behavior)
U006	-	# Disable diagnostic log collection (Category: User Behavior)
U007	-	# Disable downloading of OneSettings configuration settings (Category: User Behavior)
W001	+	# Disable Windows Update via peer-to-peer (Category: Windows Update)
W011	+	# Disable updates to the speech recognition and speech synthesis modules. (Category: Windows Update)
W004	-	# Activate deferring of upgrades (Category: Windows Update)
W005	-	# Disable automatic downloading manufacturers' apps and icons for devices (Category: Windows Update)
W010	-	# Disable automatic driver updates through Windows Update (Category: Windows Update)
W009	-	# Disable automatic app updates through Windows Update (Category: Windows Update)
P017	-	# Disable Windows dynamic configuration and update rollouts (Category: Windows Update)
W006	-	# Disable automatic Windows Updates (Category: Windows Update)
W008	-	# Disable Windows Updates for other products (e.g. Microsoft Office) (Category: Windows Update)
M006	+	# Disable occassionally showing app suggestions in Start menu (Category: Windows Explorer)
M011	+	# Do not show recently opened items in Jump Lists on "Start" or the taskbar (Category: Windows Explorer)
M010	+	# Disable ads in Windows Explorer/OneDrive (Category: Windows Explorer)
O003	-	# Disable OneDrive access to network before login (Category: Windows Explorer)
O001	-	# Disable Microsoft OneDrive (Category: Windows Explorer)
S012	-	# Disable Microsoft SpyNet membership (Category: Microsoft Defender and Microsoft SpyNet)
S013	-	# Disable submitting data samples to Microsoft (Category: Microsoft Defender and Microsoft SpyNet)
S014	-	# Disable reporting of malware infection information (Category: Microsoft Defender and Microsoft SpyNet)
K001	+	# Disable Windows Spotlight (Category: Lock Screen)
K002	+	# Disable fun facts, tips, tricks, and more on your lock screen (Category: Lock Screen)
K005	+	# Disable notifications on lock screen (Category: Lock Screen)
M025	+	# Disable search with AI in search box (Category: Search)
M003	+	# Disable extension of Windows search with Bing (Category: Search)
M015	+	# Disable People icon in the taskbar (Category: Taskbar)
M016	+	# Disable search box in task bar (Category: Taskbar)
M017	+	# Disable "Meet now" in the task bar (Category: Taskbar)
M018	+	# Disable "Meet now" in the task bar (Category: Taskbar)
M019	+	# Disable news and interests in the task bar (Category: Taskbar)
M020	+	# Disable news and interests in the task bar (Category: Taskbar)
M021	+	# Disable widgets in Windows Explorer (Category: Taskbar)
M022	+	# Disable feedback reminders (Category: Miscellaneous)
M001	+	# Disable feedback reminders (Category: Miscellaneous)
M004	+	# Disable automatic installation of recommended Windows Store Apps (Category: Miscellaneous)
M005	+	# Disable tips, tricks, and suggestions while using Windows (Category: Miscellaneous)
M024	-	# Disable Windows Media Player Diagnostics (Category: Miscellaneous)
M026	+	# Disable remote assistance connections to this computer (Category: Miscellaneous)
M027	-	# Disable remote connections to this computer (Category: Miscellaneous)
M012	-	# Disable Key Management Service Online Activation (Category: Miscellaneous)
M013	+	# Disable automatic download and update of map data (Category: Miscellaneous)
M014	+	# Disable unsolicited network traffic on the offline maps settings page (Category: Miscellaneous)
N001	-	# Disable Network Connectivity Status Indicator (Category: Miscellaneous)
"@

# Зберегти до файлу конфігурації весь текст вище
$configFilePath = "C:\Support\Scripts\ooshutup10.cfg"
$oosuPath = "C:\Support\Scripts\OOSU10.exe"
$configText | Out-File -FilePath $configFilePath -Encoding UTF8

# Завантаження та запуск O&O ShutUp10
try {
    Invoke-WebRequest -Uri "https://dl5.oo-software.com/files/ooshutup10/OOSU10.exe" -OutFile $oosuPath -ErrorAction Stop
    Start-Process -FilePath $oosuPath -ArgumentList "`"$configFilePath`"", "/quiet" -Wait
} catch {
    Write-Warning "Не вдалося завантажити чи запустити O&O ShutUp10: $($_.Exception.Message)"
}
Remove-Item $configFilePath, $oosuPath -Force -ErrorAction SilentlyContinue

Write-Host -ForegroundColor DarkMagenta "Вимикаємо телеметрію та завдання збору даних у планувальнику"
Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection" "AllowTelemetry" 0
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection" "AllowTelemetry" 0
$telemetryTasks = @(
    "\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser",
    "\Microsoft\Windows\Application Experience\ProgramDataUpdater",
    "\Microsoft\Windows\Autochk\Proxy",
    "\Microsoft\Windows\Customer Experience Improvement Program\Consolidator",
    "\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip",
    "\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector"
)
foreach ($t in $telemetryTasks) {
    Disable-ScheduledTask -TaskName $t -ErrorAction SilentlyContinue | Out-Null
}

Write-Host -ForegroundColor DarkMagenta "Вимикаємо пропозиції застосунків..."
$cdm = "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager"
foreach ($n in @("ContentDeliveryAllowed", "OemPreInstalledAppsEnabled", "PreInstalledAppsEnabled", "PreInstalledAppsEverEnabled", "SilentInstalledAppsEnabled",
                 "SubscribedContent-338387Enabled", "SubscribedContent-338388Enabled", "SubscribedContent-338389Enabled", "SubscribedContent-353698Enabled", "SystemPaneSuggestionsEnabled")) {
    Set-Reg $cdm $n 0
}
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" "DisableWindowsConsumerFeatures" 1

Write-Host -ForegroundColor DarkMagenta "Вимикаємо історію активності..."
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\System" "EnableActivityFeed" 0
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\System" "PublishUserActivities" 0
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\System" "UploadUserActivities" 0

# Цю частину лишаю закоментованою (тобто вона не виконується), бо вона вимикає відстеження локації ПК, а це потрібно для мап тощо.
# Також закоментовано код, що вимикає звітування про помилки Windows. Код залишаю, якщо комусь потрібно це вимкнути.
# (У конфігурації O&O ShutUp10 вище відповідні пункти L001, L003, P069 теж вимкнені.)
<#
Write-Host -ForegroundColor DarkMagenta "Вимикаємо відстеження локації..."
Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location" "Value" "Deny" "String"
Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Sensor\Overrides\{BFA794E4-F964-4FDB-90F6-51056BFE4B44}" "SensorPermissionState" 0
Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Services\lfsvc\Service\Configuration" "Status" 0
Write-Host -ForegroundColor DarkMagenta "Вимикаємо автоматичні оновлення мап..."
Set-Reg "HKLM:\SYSTEM\Maps" "AutoUpdateEnabled" 0
Write-Host -ForegroundColor DarkMagenta "Вимикаємо запити відгуків..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Siuf\Rules" "NumberOfSIUFInPeriod" 0
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection" "DoNotShowFeedbackNotifications" 1
Disable-ScheduledTask -TaskName "\Microsoft\Windows\Feedback\Siuf\DmClient" -ErrorAction SilentlyContinue | Out-Null
Disable-ScheduledTask -TaskName "\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload" -ErrorAction SilentlyContinue | Out-Null
Write-Host -ForegroundColor DarkMagenta "Вимикаємо персоналізовані пропозиції..."
Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" "DisableTailoredExperiencesWithDiagnosticData" 1
Write-Host -ForegroundColor DarkMagenta "Вимикаємо рекламний ідентифікатор..."
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo" "DisabledByGroupPolicy" 1
Write-Host -ForegroundColor DarkMagenta "Вимикаємо звітування про помилки..."
Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting" "Disabled" 1
Disable-ScheduledTask -TaskName "\Microsoft\Windows\Windows Error Reporting\QueueReporting" -ErrorAction SilentlyContinue | Out-Null
#>

Write-Host -ForegroundColor DarkMagenta "Дозволяємо Windows Update P2P тільки всередині локальної мережі..."
Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\DeliveryOptimization\Config" "DODownloadMode" 1

Write-Host -ForegroundColor DarkMagenta "Зупиняємо та вимикаємо Diagnostics Tracking Service..."
Stop-Service "DiagTrack" -WarningAction SilentlyContinue -ErrorAction SilentlyContinue
Set-Service "DiagTrack" -StartupType Disabled -ErrorAction SilentlyContinue

# WAP Push Service використовується в різних контекстах, наприклад:
#   Оновлення програмного забезпечення: відправка посилань на завантаження оновлень для мобільних застосунків або операційної системи.
#   Маркетингові кампанії: відправка посилань на спеціальні пропозиції або нові продукти.
#   Банківські та фінансові послуги: відправка повідомлень про транзакції або важливу інформацію про рахунок.
#   Конфігурація пристрою: відправка налаштувань для служб, таких як MMS або мобільний інтернет.
# За допомогою повідомлень через WAP Push можна отримати фішингові повідомлення або повідомлення, що завантажують шкідливий код. Проте їх вимкнення не дасть вам змоги отримувати повідомлення про важливі оновлення тощо. Нехай працює, якщо ви не людина, що клікає на всі повідомлення про спортлото.
<#
Write-Host -ForegroundColor DarkMagenta "Зупиняємо та вимикаємо WAP Push Service..."
Stop-Service "dmwappushservice" -WarningAction SilentlyContinue
Set-Service "dmwappushservice" -StartupType Disabled
#>

# Починаючи з Windows 10 версії 1803 Microsoft припинила підтримку домашніх груп. Цей сервіс потрібен лише для обміну файлами чи принтерами всередині мережі зі старими версіями Windows. На нових системах цих служб немає, тому помилки приховано.
Write-Host -ForegroundColor DarkMagenta "Зупиняємо та вимикаємо сервіс домашніх груп"
foreach ($s in @("HomeGroupListener", "HomeGroupProvider")) {
    Stop-Service $s -WarningAction SilentlyContinue -ErrorAction SilentlyContinue
    Set-Service $s -StartupType Disabled -ErrorAction SilentlyContinue
}

# Remote Assistance у Windows є потужним інструментом для надання допомоги на відстані, особливо в корпоративному середовищі. Для домашнього користування віддають перевагу стороннім застосункам, таким як AnyDesk. Тож його можна вимкнути.
Write-Host -ForegroundColor DarkMagenta "Вимикаємо Remote Assistance..."
Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\Remote Assistance" "fAllowToGetHelp" 0

# Гібернація - це енергозберігаючий стан, який зберігає стан комп'ютера на диску, а потім повністю вимикає систему. На стаціонарному ПК не бачу в цьому сенсу. Для ноутбуків же краще видалити (або закоментувати) рядки, що вимикають гібернацію, бо там ця функція стане в пригоді.
Write-Host -ForegroundColor DarkMagenta "Вимикаємо гібернацію..."
powercfg.exe /hibernate off
Add-Undo 'powercfg.exe /hibernate on'
Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power" "HibernateEnabled" 0
Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\FlyoutMenuSettings" "ShowHibernateOption" 0

# Показ деталей операцій з файлами
Write-Host -ForegroundColor DarkMagenta "Показуємо деталі операцій з файлами..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\OperationStatusManager" "EnthusiastMode" 1

# Приховування кнопки Task View
Write-Host -ForegroundColor DarkMagenta "Приховуємо кнопку TaskView..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced" "ShowTaskViewButton" 0

# Приховуємо значок «Люди» з панелі завдань
Write-Host -ForegroundColor DarkMagenta "Приховуємо значок «Люди», якщо він є..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced\People" "PeopleBand" 0

# Увімкнення Num Lock при запуску - зручна конфігурація, яка дозволяє одразу користуватися числовою клавіатурою після завантаження системи. Особливо корисно для тих, хто часто вводить цифри або паролі з цифрами.
Write-Host -ForegroundColor DarkMagenta "Вмикаємо NumLock при запуску..."
if (!(Test-Path "HKU:")) {
    New-PSDrive -Name HKU -PSProvider Registry -Root HKEY_USERS | Out-Null
}
Set-Reg "HKU:\.DEFAULT\Control Panel\Keyboard" "InitialKeyboardIndicators" "2147483650" "String"
Add-Type -AssemblyName System.Windows.Forms
if (!$DryRun -and !([System.Windows.Forms.Control]::IsKeyLocked('NumLock'))) {
    $wsh = New-Object -ComObject WScript.Shell
    $wsh.SendKeys('{NUMLOCK}')
}

Write-Host -ForegroundColor DarkMagenta "Змінюємо стартове вікно Провідника на «Цей ПК»..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced" "LaunchTo" 1

Write-Host -ForegroundColor DarkMagenta "Приховуємо піктограму «Об'єкти 3D» у «Цей ПК»..."
Remove-Item -Path "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\MyComputer\NameSpace\{0DB7E03F-FC29-4DC6-9020-FF41B59E513A}" -Recurse -ErrorAction SilentlyContinue

# Зазвичай параметр IRPStackSize встановлюється для збільшення стека IRP в системі, що дозволяє краще керувати мережевими операціями та зменшити ймовірність помилок, пов'язаних із перевищенням розміру стека. Це особливо важливо для великих мережевих середовищ або за високого навантаження на сервер.
Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters" "IRPStackSize" 20

# Є відчуття ностальгії? Можемо встановити Windows Media Player
<#
Write-Host -ForegroundColor DarkMagenta "Встановлюємо класичний Windows Media Player..."
Enable-WindowsOptionalFeature -Online -FeatureName "WindowsMediaPlayer" -NoRestart -WarningAction SilentlyContinue | Out-Null
#>

Write-Host -ForegroundColor DarkMagenta "Вимикаємо «Новини та інтереси»..."
Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds" "EnableFeeds" 0
# Видаляємо «Новини та інтереси» з панелі завдань
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Feeds" "ShellFeedsTaskbarViewMode" 2

# Видаляємо кнопку «Зустрітись зараз» (Meet Now) з панелі завдань, якщо вона є
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer" "HideSCAMeetNow" 1

# Autologger - файл, у який пишеться дуже багато телеметрії Microsoft, а потім відправляється на опрацювання. Якщо ви також не хочете, щоб про вас збирали й відправляли якісь дані, то вимикаємо це все та забороняємо системі створювати нові файли в тій теці.
Write-Host -ForegroundColor DarkMagenta "Видаляємо файл AutoLogger та забороняємо доступ до його теки..."
$autoLoggerDir = "$env:PROGRAMDATA\Microsoft\Diagnosis\ETLLogs\AutoLogger"
if (Test-Path "$autoLoggerDir\AutoLogger-Diagtrack-Listener.etl") {
    Remove-Item "$autoLoggerDir\AutoLogger-Diagtrack-Listener.etl" -Force -ErrorAction SilentlyContinue
}
if (Test-Path $autoLoggerDir) {
    icacls $autoLoggerDir /deny "SYSTEM:(OI)(CI)F" | Out-Null
}

# Дуже важливо для безпеки системи, щоб користувач бачив, що ніхто не замаскував небезпечний скрипт під інший файл. Якщо ви бачите розширення файлів, такий фокус із вами не пройде.
Write-Host -ForegroundColor DarkMagenta "Вмикаємо показ відомих файлових розширень..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced" "HideFileExt" 0

# Перемикаємо сервіси в ручний режим (Manual). Якщо система матиме запит до сервісу в ручному режимі, його буде запущено - на відміну від скриптів, що вимикають сервіси назавжди (тоді при запиті буде помилка).
# Служби, що мають # на початку, не змінюються - вони просто перелічені для довідки, якщо захочете змінити їх у себе.
# Змінюю тільки ті служби, які негативно впливають на безпеку або приватність. Більшість сервісів не впливають на продуктивність, хоча їх вимкнення може додати проблем.
# Служби з пошуковим символом (*) мають у назві випадковий суфікс, який різний на кожному ПК.
# DiagTrack тут не наведено: його вже вимкнено повністю вище.

$services = @(
    "diagnosticshub.standardcollector.service"     # Microsoft (R) Diagnostics Hub Standard Collector Service - служба в операційній системі Windows, яка відповідає за збирання та обробку діагностичних даних. Нічого корисного для нас не робить.
	
	
    #"DPS"										   #(Diagnostic Policy Service) у Windows відповідає за виявлення та усунення проблем в операційній системі. Та сама, що намагається виправити проблему, але ніколи її не виправляє. Актор без оскара.
	
    #"dmwappushservice"                            # (Device Management Wireless Application Protocol (WAP) Push message Routing Service) — це служба в операційній системі Windows, яка відповідає за обробку WAP Push повідомлень. Потрібна для обробки повідомлень автоматичних налаштувань інтернету, коли підключаєш модем. Але її вимкнення може понести додаткові проблеми. Нехай собі працює.
	
    #"lfsvc"                                       # Geolocation Service. Вимикати геолокацію - це не зручно. Але якщо прямо сильно шифруєшся, то вимикай. Але по IP все одно зможуть вичислити, якщо що.
	
    "MapsBroker"                                   # Downloaded Maps Manager. Загалом потрібна тільки якщо використовуєш застосунки із завантаженими мапами на систему, щоб накладати на них поточну геолокацію. Для домашнього ПК можна вимкнути.
    #"NetTcpPortSharing"                           # Net.Tcp Port Sharing Service є важливим компонентом для забезпечення спільного використання TCP-портів декількома службами в операційній системі Windows. Він сприяє ефективному використанню мережевих ресурсів і інтеграції додатків, що використовують Windows Communication Foundation. Вимикаючи збільшимо безпеку системи, бо для кожного з'єднання буде відкриватись окремий порт. Проте збільшимо навантаження на мережу.
	
    "RemoteAccess"                                 # Routing and Remote Access. Віддалений доступ до ПК стандартними засобами Windows. Люди використовують для цього TeamViewer чи AnyDesk. RDP з'єднання після вимкнення продовжить чудово працювати.
	
    "RemoteRegistry"                               # Remote Registry. Служба віддаленого реєстру. Для домашнього ПК не має сенсу.
	
    #"SharedAccess"                                # Internet Connection Sharing (ICS) Служба SharedAccess в операційній системі Windows відповідає за управління мережевими правилами та функціями обмеження доступу через мережевий міст (Network Bridge). Працює у парі з Файєрволом. І нехай працює.
	
    #"TrkWks"                                       # Distributed Link Tracking — це служба в операційній системі Windows, яка відповідає за відстеження посилань на файлові об'єкти в розподілених обчислювальних середовищах. Вона спрощує доступ до розподілених файлових ресурсів і забезпечує синхронізацію інформації про посилання між різними комп'ютерами у мережі.
	
    #"WbioSrvc"                                     # Windows Biometric Service - служба, що керує засобами біометрії. Якщо у тебе на ПК є вхід по відбитку пальця чи камері Windows Hello, службу треба лишити. 
	
    #"WlanSvc"                                      # WLAN AutoConfig. Автоматичне налаштування мережі WiFi. Вимкнення негативно впливає на стабільність підключення по WiFi. Якщо ж у тебе дротове з'єднання з інтернетом, то можна вимкнути.
	
    "WMPNetworkSvc"                                # Windows Media Player Network Sharing Service - це служба в операційній системі Windows, яка відповідає за мережеву спільнодію мультимедійних файлів і пристроїв через Windows Media Player.Якщо у тебе немає WMP, то і служба не потрібна.
	
    #"wscsvc"                                      # Windows Security Center Service - служба, що моніторить стан усіх безпекових застосунків та сповіщая, якщо щось не так.
	
    "WSearch"                                      # Windows Search. Служба, що відповідає за індексування та пошук в системі Windows. Працює хиленько, можна вимкнути та використовувати пошуковик по типу Everything
	
	#Служби Xbox необхідні для роботи ігор від Microsoft та деяких інших ігор. Якщо не граєте в ігри, то можна вимкнути наступні 5 сервісів.
    #"XblAuthManager"                               # Xbox Live Auth Manager
    #"XblGameSave"                                  # Xbox Live Game Save Service
    #"XboxNetApiSvc"                                # Xbox Live Networking Service
    #"XboxGipSvc"                                   # Xbox Accessory Management Service
	#"CaptureService*"                       #Служба, що потрібна для роботи Windows.Graphics.Capture API, який є частиною Xbox GameBar.  
	
	"BcastDVRUserService*"					#використовується для забезпечення функцій трансляції та запису ігрового процесу. Це корисно для геймерів, які хочуть транслювати свої ігри на платформах для стримінгу або записувати їх для подальшого перегляду і редагування. Є сенс вимикати, якщо користуєтесь сторонніми засобами.
	
    #"ndu"                                          # Windows Network Data Usage Monitor є важливим компонентом для моніторингу та управління мережевим трафіком в операційній системі Windows. Він дозволяє користувачам і адміністраторам контролювати, як програми використовують мережу і забезпечувати ефективне використання доступного інтернет-трафіку. Якщо слідкувати за тим скільки витрачено трафіку у мережі не потрібно, сервіс можна вимкнути.
	
    #"WerSvc"                                      #Відповідає за звітування про помилки. Ось це, я вважаю, можна і залишити. Про помилки в системі Microsoft варто знати.
	
    #"Spooler"                                      #Вимикає всі твої принтери. Якщо принтерів нема й не буде, то службу принтерів можна вимикати.
	
    "Fax"                                          #Вимкнути факс. Якщо ти навіть не знаєш, що таке факс, то навряд тобі ця служба стане у пригоді. Можна точно вимикати.
	
    "fhsvc"      # Служба «Історія файлів» (File History). Потрібна для резервного копіювання файлів в «Історію файлів» - якщо не користуєтесь, можна вимкнути.
	
    #"gupdate"                                      #вимкнути оновлення всіх застосунків від Google (не рекомендується, якщо активно користуєшся сервісами від Google)
	
    #"gupdatem"                                     #Вимкнути ще один сервіс оновлення Google
	
    #"stisvc"                                       #Вимикає Windows Image Acquisition (WIA), це сервіс, що впливає на взаємодію зі сканером чи камерою (будь-яким пристроєм), що передають зображення у Windows напряму. Якщо таких пристроїв немає, сервіс можна вимкнути.
	
    #"AJRouter"                                     #Ця служба важлива для роботи пристроїв, що використовують AllJoyn для зв'язку та взаємодії. Якщо у вас є пристрої IoT, які використовують цей протокол, робота служби AJRouter дозволить їм коректно взаємодіяти один з одним. У іншому випадку можна вимикати.
	
    #"MSDTC"                                       # Distributed Transaction Coordinator - не рекомендую вимикати службу. Хоч вона здебільшого створювалася для координації розподілених транзакцій на серверних системах, проте також допомагає зберігати файли цілісними при копіюванні чи переміщенні.
	
    #"WpcMonSvc"                                    #Служба батьківського контролю на ПК. Якщо не використовуєте батьківський контроль для дітей, то і служба вам не потрібна.
	
    #"PhoneSvc"                                     #Вимикаючи Phone Service ви вимкнете можливості телефонії та пересилання SMS на комп'ютері за допомогою підключених пристроїв (саме через мобільні мережі). Якщо ви не телефонуєте з комп'ютера через мобільні мережі, службу можна вимкнути.
	
    #"PrintNotify"                                  #служба Windows, яка відповідає за оповіщення користувачів про стан друку. Вона забезпечує функціональність повідомлень про друк, таких як спливаючі повідомлення про завдання друку, стан друку, помилки тощо. Якщо не користуєшся принтером, то і службу можна вимкнути.
	
    #"PcaSvc"                                       #служба, яка допомагає користувачам запускати старі програми, що можуть мати проблеми з сумісністю на новіших версіях операційної системи Windows. Якщо не користуєшся застарілими програмами, службу можна вимкнути.
	
    #"WPDBusEnum"                                   #служба, яка керує підключенням і взаємодією з портативними пристроями, такими як цифрові камери, медіаплеєри, смартфони та інші пристрої, що використовують протокол MTP (Media Transfer Protocol) або PTP (Picture Transfer Protocol). Якщо підключаєш до ПК смартфон чи фотоапарат, служба має працювати. 
	
    #"LicenseManager"                               #вимкнення LicenseManager зламає роботу магазина Windows. Якщо магазин Windows тебе не цікавить - можна вимикати.
	
    #"seclogon"                                     #Вимикає інші облікові записи та повторний вхід. Якщо плануєш мати лише один обліковий запис на ПК, службу можна вимкнути.
	
    #"SysMain"                                      #Найдивніший вчинок, який можна зробити - це вимкнути Sysmain, він же SuperFetch, що кешує файли та застосунки для прискорення системи. Єдиний сценарій, де можна вимкнути, це коли 4 та менше Гб ОЗП та система стоїть на HDD. 
	
    #"lmhosts"                                      #Вимикаємо помічника для застарілої технології TCP/IP NetBIOS. Якщо у вашій мережі немає пристроїв на старих версіях ОС (нижче Windows 10), то службу можна і треба вимикати заради безпеки. 
	
    #"wisvc"                                        #Вимикає Windows Insider program. Програма тестування нових версій Windows до їх релізу не буде доступна. 
	
    #"FontCache"                                    #(Windows Font Cache Service)є важливою частиною системи Windows для забезпечення ефективності використання шрифтів у різноманітних програмах і інтерфейсі системи. Вона сприяє збереженню ресурсів комп'ютера та покращує загальну продуктивність шляхом оптимізації роботи з шрифтами. Нуль сенсу вимикати.
	
    "RetailDemo"                                   #функція Windows, яка надає спеціальний режим демонстрації для використання в роздрібних магазинах. У цьому режимі комп'ютер налаштовується таким чином, щоб демонструвати функції та можливості операційної системи Windows і встановлених застосунків, часто в циклічному режимі, щоб залучити потенційних покупців. Так як комп'ютер вже куплений, можна вимикати.
	
    #"ALG"                                          # Вимикає Application Layer Gateway Service що створена для забезпечення коректної роботи мережевих застосунків, що використовують специфічні протоколи, особливо в середовищах з NAT і брандмауерами. Вона допомагає обходити обмеження мережевих трансляторів і забезпечує належний рівень безпеки мережевого трафіку. Вимикати не рекомендується.

    #"BFE"                                         #Base Filtering Engine (BFE) (сервіс, що керує файєрволом та Internet Protocol Security). Вимикати не рекомендується.
	
    #"BrokerInfrastructure"                         #служба Windows infrastructure допомагає оптимізувати використання ресурсів та підтримувати стабільність системи, що є ключовим для багатозадачної роботи операційної системи. Не вимикати.
	
    "SCardSvr"                                      #Служба, що відповідає за авторизацію через Windows smart card. Не впевнений, що є великий шанс зустріти застосунки, що використовують SmartCard. Можна вимкнути.
	
    "EntAppSvc"                                     #Служба для корпоративного керування застосунками. На домашньому ПК їй робити нічого.
	
    #"BthAvctpSvc"                                   #служба, яка забезпечує підтримку аудіо- та відеопрофілів Bluetooth, зокрема, профілів Advanced Audio Distribution Profile (A2DP) і Audio/Video Remote Control Profile (AVRCP). Якщо використовуєте Bluetooth-пристрої для аудіо, вимикати не потрібно.
	
    #"FrameServer"                                   #служба Windows Camera Frame Server дає змогу багатьом застосункам використовувати камеру одночасно. Якщо вимкнути службу, то при запиті від іншого застосунка писатиме, що камера зайнята.
	
    #"BthAvctpSvc"                                   #AVCTP сервіс відповідає за підтримку аудіо- і відеопрофілів через Bluetooth, зокрема профілів, які використовують Audio/Video Control Transport Protocol (AVCTP).Якщо користуєтесь Bluetooth аудіо вимикати не треба.
	
    "BDESVC"     # Служба шифрування BitLocker. Це засіб безпеки для шифрування даних на ПК, що робить неможливим доступ до даних при викраденні комп'ютера чи диска. Вимикати можна, тільки якщо до цього нічого ним не шифрували. На ноутбуках із шифруванням пристрою краще не чіпати.
    #"iphlpsvc"                                      #Вимкнути ipv6. Хоч більшість мереж працюють на базі протоколу ipv4, вимкнення цієї служби ніяк не вплине на безпеку чи продуктивність. Нехай собі буде увімкнена.     
	
	#Три сервіси оновлення Edge. Якщо не користуєтесь Edge, є сенс вимкнути.
    #"edgeupdate"                                    
    #"MicrosoftEdgeElevationService"                 
   # "edgeupdatem"                                   
	
    "SEMgrSvc"                                      #Сервіс підтримки NFC та платежів через NFC. Якщо на ПК немає NFC, можна вимикати.
	
    #"PNRPsvc"                                      # Peer Name Resolution Protocol зазвичай використовується в сценаріях, де потрібна функціональність однорангових мереж. Наприклад, в однорангових додатках або при створенні домашніх груп для спільного використання файлів і принтерів в домашній мережі. Він дозволяє цим додаткам працювати без необхідності централізованого сервера для розв'язання імен. Вимкнення може наробити біди при роботі з мережею. На швидкодію не впливає.
	
    #"p2psvc"    # Peer Networking Grouping - служба для роботи домашніх груп. Вимкнення може наробити біди при роботі у мережі. На швидкодію ніяк не впливає.
	
    #"p2pimsvc"                                     # служба Peer Networking Identity Manager створена для роботи домашніх груп. Вимкнення може наробити біди при роботі у мережі. На швидкодію ніяк не впливає.
	
    #"PerfHost"                                      #зазвичай використовується для забезпечення роботи лічильників продуктивності, які збирають і обробляють дані про продуктивність системи. Сервіс забезпечує ізольоване середовище для виконання DLL, що зменшує ризик впливу помилок цих DLL на стабільність системи. На швидкодію ніяк не впливає, вимикати немає ніякого сенсу.
	
    #"cbdhsvc*"                               #Clipboard User Service - служба буферу обміну. Якщо вимкнеш копіювання та вставка не працюватимуть. Вимикати рекомендується тільки дуже дивним людям.
	
    #"BluetoothUserService*"                  #вимикає BluetoothUserService* сервіс, що потрібен для функціонування Bluetooth. Користуєшся BlueTooth - не чіпай.
	
    #"WpnService"                                    #Вимикає WpnService (служба повідомлень Windows). Всі сповіщення перестануть працювати.
	
    #"StorSvc"                                       #сервіс для розпізнавання зовнішніх накопичувачів (флешок, жорстких дисків). Якщо вимкнеш - розпізнаватись не будуть. Ідеально для параноїків.
	
    #"RtkBtManServ"                                  #Вимикає Realtek Bluetooth Device Manager Service. Це сервіс потрібен для роботи Bluetooth пристроїв від Realtek.
	
    #"QWAVE"                                         #сервіс Quality Windows Audio Video Experience допомагає покращити якість потокового мультимедіа, знижуючи затримки і втрати пакетів, і оптимізуючи використання мережевих ресурсів. Немає сенсу вимикати.
	
     #Сервіси від HP. Якщо не користуєшся ними на ПК від HP, можна вимикати.
    #"HPAppHelperCap"
    #"HPDiagsCap"
    #"HPNetworkCap"
    #"HPSysInfoCap"
    #"HpTouchpointAnalyticsService"
    
	#Сервіси віртуалізації hyper-v. Потрібні для адекватної роботи віртуальних машин. Якщо не користуєшся віртуальними машинами, можна вимкнути, це трошки (зовсім) додасть швидкодії.
    # "HvHost"                          
    #"vmickvpexchange"
    #"vmicguestinterface"
    #"vmicshutdown"
    #"vmicheartbeat"
    #"vmicvmsession"
    #"vmicrdv"
    #"vmictimesync" 
	
    # Цей сервіс просто не чіпай ніколи. Він допомагає забезпечити безпеку системи, аналізуючи мережевий трафік та виявляючи потенційно небезпечні дії. Може миттєво перетворити твою систему в картоплину.
    #"WdNisSvc"
)

foreach ($service in $services) {
    # При помилках тихо продовжуємо: якщо нічого міняти не треба або сервіс не існує
    Write-Host -ForegroundColor DarkMagenta "Встановлюємо запуск $service вручну"
    Get-Service -Name $service -ErrorAction SilentlyContinue | Set-Service -StartupType Manual -ErrorAction SilentlyContinue
}

Write-Host -ForegroundColor DarkMagenta "Вимикаємо пошук Bing у меню «Пуск»..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Search" "BingSearchEnabled" 0
Write-Host -ForegroundColor DarkMagenta "Вимикаємо Cortana..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Search" "CortanaConsent" 0
Set-Reg $cortanaPath "AllowCortana" 0
Write-Host -ForegroundColor DarkMagenta "Приховуємо панель/кнопку пошуку..."
Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Search" "SearchboxTaskbarMode" 0

# Розкладка меню «Пуск» через LockedStartLayout працює лише у Windows 10, тому у Windows 11 цей блок пропускаємо.
if (-not $isWin11) {
    Write-Host -ForegroundColor DarkMagenta "Видаляємо плитки у меню «Пуск»..."

    $defaultLayoutsDir = 'C:\Users\Default\AppData\Local\Microsoft\Windows\Shell'
    New-Item -Path $defaultLayoutsDir -ItemType Directory -Force | Out-Null
    $defaultLayoutsXml = @"
<LayoutModificationTemplate xmlns:defaultlayout="http://schemas.microsoft.com/Start/2014/FullDefaultLayout" xmlns:start="http://schemas.microsoft.com/Start/2014/StartLayout" xmlns:taskbar="http://schemas.microsoft.com/Start/2014/TaskbarLayout" Version="1" xmlns="http://schemas.microsoft.com/Start/2014/LayoutModification">
  <LayoutOptions StartTileGroupCellWidth="6" />
  <DefaultLayoutOverride>
    <StartLayoutCollection>
      <defaultlayout:StartLayout GroupCellWidth="6" />
    </StartLayoutCollection>
  </DefaultLayoutOverride>
  <CustomTaskbarLayoutCollection>
    <defaultlayout:TaskbarLayout>
      <taskbar:TaskbarPinList>
        <taskbar:UWA AppUserModelID="Microsoft.MicrosoftEdge_8wekyb3d8bbwe!MicrosoftEdge" />
        <taskbar:DesktopApp DesktopApplicationLinkPath="%APPDATA%\Microsoft\Windows\Start Menu\Programs\System Tools\File Explorer.lnk" />
      </taskbar:TaskbarPinList>
    </defaultlayout:TaskbarLayout>
  </CustomTaskbarLayoutCollection>
</LayoutModificationTemplate>
"@
    $defaultLayoutsXml | Out-File "$defaultLayoutsDir\DefaultLayouts.xml" -Encoding UTF8

    $START_MENU_LAYOUT = @"
<LayoutModificationTemplate xmlns:defaultlayout="http://schemas.microsoft.com/Start/2014/FullDefaultLayout" xmlns:start="http://schemas.microsoft.com/Start/2014/StartLayout" Version="1" xmlns:taskbar="http://schemas.microsoft.com/Start/2014/TaskbarLayout" xmlns="http://schemas.microsoft.com/Start/2014/LayoutModification">
    <LayoutOptions StartTileGroupCellWidth="6" />
    <DefaultLayoutOverride>
        <StartLayoutCollection>
            <defaultlayout:StartLayout GroupCellWidth="6" />
        </StartLayoutCollection>
    </DefaultLayoutOverride>
</LayoutModificationTemplate>
"@

    $layoutFile = "C:\Windows\StartMenuLayout.xml"

    # Видаляємо файл розкладки меню «Пуск», якщо він існує
    if (Test-Path $layoutFile) {
        Remove-Item $layoutFile -Force
    }

    # Створюємо порожній файл розкладки меню «Пуск»
    $START_MENU_LAYOUT | Out-File $layoutFile -Encoding ASCII

    $regAliases = @("HKLM", "HKCU")

    # Призначаємо початкову розкладку й примусово застосовуємо її за допомогою "LockedStartLayout" як на рівні машини, так і на рівні користувача
    foreach ($regAlias in $regAliases) {
        $keyPath = $regAlias + ":\SOFTWARE\Policies\Microsoft\Windows\Explorer"
        Set-Reg $keyPath "LockedStartLayout" 1
        Set-Reg $keyPath "StartLayoutFile" $layoutFile "String"
    }

    # Перезапускаємо Explorer, відкриваємо меню «Пуск» (важливо, щоб завантажити нову розкладку) і даємо кілька секунд на опрацювання
    Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
    Start-Sleep -s 5
    if (-not $DryRun) {
        $wshell = New-Object -ComObject wscript.shell
        $wshell.SendKeys('^{ESCAPE}')
    }
    Start-Sleep -s 5

    # Знову вмикаємо можливість закріплювати значки, вимкнувши "LockedStartLayout"
    foreach ($regAlias in $regAliases) {
        $keyPath = $regAlias + ":\SOFTWARE\Policies\Microsoft\Windows\Explorer"
        Set-Reg $keyPath "LockedStartLayout" 0
    }

    Write-Host -ForegroundColor DarkMagenta "Налаштування пошуку та меню «Пуск» завершено"
}

# Видалення сміттєвих застосунків.
# Рядки з # на початку не видаляються. Приклад: "Microsoft.ScreenSketch" ("Ножиці/Snip & Sketch") лишено, бо це потрібний інструмент.
$Bloatware = @(
    # Неважливі AppX застосунки у Windows
    "Microsoft.3DBuilder"
    "Microsoft.Microsoft3DViewer"
    "Microsoft.AppConnector"
    "Microsoft.BingFinance"
    "Microsoft.BingNews"
    "Microsoft.BingSports"
    "Microsoft.BingTranslator"
    "Microsoft.BingWeather"
    "Microsoft.BingFoodAndDrink"
    "Microsoft.BingHealthAndFitness"
    "Microsoft.BingTravel"
    "Microsoft.MinecraftUWP"
    #"Microsoft.GamingServices"
    "Microsoft.WindowsReadingList"
    #"Microsoft.GetHelp"
    "Microsoft.Getstarted"
    "Microsoft.Messaging"
    "Microsoft.MicrosoftSolitaireCollection"
    "Microsoft.NetworkSpeedTest"
    "Microsoft.News"
    "Microsoft.Office.Lens"
    "Microsoft.Office.Sway"
    "Microsoft.Office.OneNote"
    "Microsoft.OneConnect"
    "Microsoft.People"
    "Microsoft.Print3D"
    "Microsoft.SkypeApp"
    "Microsoft.Wallet"
    "Microsoft.Whiteboard"
    "Microsoft.WindowsAlarms"
    "microsoft.windowscommunicationsapps"
    "Microsoft.WindowsFeedbackHub"
    "Microsoft.WindowsMaps"
    "Microsoft.WindowsPhone"
    "Microsoft.WindowsSoundRecorder"
    #"Microsoft.XboxApp"
    "Microsoft.ConnectivityStore"
    "Microsoft.CommsPhone"
    #"Microsoft.ScreenSketch"
    #"Microsoft.Xbox.TCUI"
    #"Microsoft.XboxGameOverlay"
    #"Microsoft.XboxGameCallableUI"
    "Microsoft.XboxSpeechToTextOverlay"
    "Microsoft.MixedReality.Portal"
    #"Microsoft.XboxIdentityProvider"
    "Microsoft.ZuneMusic"
    "Microsoft.ZuneVideo"
    "Microsoft.YourPhone"
    "Microsoft.MicrosoftOfficeHub"
    "SpotifyAB.SpotifyMusic"            # Spotify
    "*Disney*"                          # Disney+
    #"Xbox"
    "BytedancePte.Ltd.TikTok"           # TikTok
    "FACEBOOK.317180B0BB486"            # Messenger
    "FACEBOOK.FACEBOOK"                 # Facebook
    "Facebook.Instagram*"               # Instagram / Beta
    "*Twitter*"                         # Twitter
    "*Viber*"
    "Clipchamp.Clipchamp"               # Clipchamp - Video Editor
    "Microsoft.OutlookForWindows"       # Microsoft Outlook (нова версія)
    "MicrosoftTeams"                    # Microsoft Teams
    "MicrosoftWindows.Client.WebExperience"  # Віджети на панелі завдань

    # Спонсорські AppX застосунки у Windows
    # Можна додати будь-які застосунки у форматі "*Назва застосунка*" (без пробілів)
    "*EclipseManager*"
    "*ActiproSoftwareLLC*"
    "*AdobePhotoshopExpress*"           # Adobe Photoshop Express
    "*Duolingo-LearnLanguagesforFree*"  # Duolingo
    "*PandoraMediaInc*"
    "*CandyCrush*"                      # Candy Crush
    "*BubbleWitch3Saga*"                # Bubble Witch 3 Saga
    "*Wunderlist*"
    "*Flipboard*"                       # Flipboard
    "*Facebook*"
    "*RoyalRevolt*"                     # Royal Revolt
    "*Sway*"
    "*SpeedTest*"
    #"*Dolby*"                          # Dolby (потрібен для Atmos), тому не видаляємо
    "*ACGMediaPlayer*"
    "*Netflix*"                         # Netflix
    "*OneCalendar*"
    "*LinkedIn*"
    "*HiddenCity*"
    "*Hulu*"
    "*HotspotShieldFreeVPN*"
    "Amazon.com.Amazon"                 # Amazon Shop
    "*Asphalt8Airborne*"                # Asphalt 8 Airborne
    "*AutodeskSketchBook*"
    "*CaesarsSlotsFreeCasino*"
    "*COOKINGFEVER*"
    "*CyberLinkMediaSuiteEssentials*"
    "*DisneyMagicKingdoms*"
    "*DrawboardPDF*"
    "*FarmVille2CountryEscape*"
    "*FitbitCoach*"
    #"*Keeper*"                         # Менеджер паролів Keeper - можна видалити, якщо не користуєтесь
    "*MarchofEmpires*"
    "*NYTCrossword*"
    "*PhototasticCollage*"
    "*PicsArt-PhotoStudio*"
    "*PolarrPhotoEditorAcademicEdition*"
    "*Shazam*"
    "*Sidia.LiveWallpaper*"             # Live Wallpaper
    "*WinZipUniversal*"
    "*XING*"
    "AmazonVideo.PrimeVideo"            # Amazon Prime Video
    "*iHeartRadio*"
    #"*Plex*"                           # Plex - можна видалити, якщо не користуєтесь
    "*SlingTV*"
    "*TuneInRadio*"

    # Опціонально: немає сенсу видаляти, але якщо тобі треба з якоїсь причини - розкоментуй.
    #"*Microsoft.Advertising.Xaml*"
    #"*Microsoft.MSPaint*"
    #"*Microsoft.MicrosoftStickyNotes*"
    #"*Microsoft.Windows.Photos*"
    #"*Microsoft.WindowsCalculator*"
    #"*Microsoft.WindowsStore*"
)

Write-Host -ForegroundColor DarkMagenta "Видаляємо сміття"

foreach ($Bloat in $Bloatware) {
    Write-Host -ForegroundColor DarkMagenta "Намагаємося видалити $Bloat."
    Get-AppxPackage -AllUsers -Name $Bloat -ErrorAction SilentlyContinue | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue
    Get-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Where-Object DisplayName -like $Bloat | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null
}

Write-Host -ForegroundColor DarkMagenta "Видалення сміттєвих застосунків завершено"

# Налаштовуємо Windows Update.
# УВАГА: драйвери через Windows Update більше не надходитимуть. Їх треба буде ставити з сайту виробника.
Write-Host -ForegroundColor DarkMagenta "Вимикаємо постачання драйверів через Windows Update..."
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Device Metadata" "PreventDeviceMetadataFromNetwork" 1
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\DriverSearching" "DontPromptForWindowsUpdate" 1
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\DriverSearching" "DontSearchWindowsUpdate" 1
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\DriverSearching" "DriverUpdateWizardWuSearchEnabled" 0
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate" "ExcludeWUDriversInQualityUpdate" 1
Write-Host -ForegroundColor DarkMagenta "Вимикаємо автоматичне перезавантаження Windows Update, коли користувач увійшов у систему..."
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU" "NoAutoRebootWithLoggedOnUsers" 1
Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU" "AUPowerManagement" 0
Write-Host -ForegroundColor DarkMagenta "Постачання драйверів через Windows Update вимкнено"


}
Set-UiSection 'Повне вимкнення телеметрії'
####### Повне вимкнення телеметрії (опціонально) ###########
# Додатково до O&O ShutUp10 і базових налаштувань вище: політики, служби, завдання, автологери, Office, .NET і PowerShell.
# Режим: 'Ask' - запитати; 'Full' - вимкнути максимально; 'None' - пропустити.
$TelemetryMode = Get-ProfileValue 'TelemetryMode' 'Ask'

# Хмарний захист Defender (MAPS) і відправлення зразків файлів у Microsoft теж є передачею даних, але вони підвищують безпеку.
# За замовчуванням їх лишаємо ввімкненими. Поставте $true, щоб вимкнути й їх.
$TelemetryDefenderCloud = $false

if ($TelemetryMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Повне вимкнення телеметрії (Windows, Office, .NET, PowerShell)."
    Write-Host "  Увага: на Windows Home/Pro мінімальний рівень - «Обов'язкові діагностичні дані» (нуль працює лише на Enterprise/Education)."
    Write-Host "  Тому скрипт вимикає все, що можна вимкнути політиками, службами й завданнями, але гарантувати 100% неможливо."
    $t = (Read-Host "Вимкнути телеметрію максимально? (y/n)").Trim()
    $TelemetryMode = if ($t -match '^(y|т|д)') { 'Full' } else { 'None' }
}

# Вимикає одне завдання планувальника: шлях і ім'я передаються окремо (-TaskPath має закінчуватися на \)
function Disable-TelemetryTask {
    param([string]$Path, [string]$Name)
    $task = Get-ScheduledTask -TaskPath $Path -TaskName $Name -ErrorAction SilentlyContinue
    if ($task) { $task | Disable-ScheduledTask -ErrorAction SilentlyContinue | Out-Null }
}

if ($TelemetryMode -in 'Full', 'Aggressive') {
    Write-Host -ForegroundColor DarkMagenta "Вимикаємо телеметрію максимально"

    $edition = (Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion" -ErrorAction SilentlyContinue).EditionID
    if ($edition -notmatch 'Enterprise|Education') {
        Write-Warning "Редакція Windows: '$edition'. Рівень діагностики 0 тут працює як 1 («Обов'язкові дані»); усі інші обмеження застосовуються."
    }

    # Політики збору даних
    $dc = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection"
    Set-Reg $dc "AllowTelemetry" 0
    Set-Reg $dc "AllowDeviceNameInTelemetry" 0
    Set-Reg $dc "DoNotShowFeedbackNotifications" 1
    Set-Reg $dc "LimitDiagnosticLogCollection" 1
    Set-Reg $dc "LimitDumpCollection" 1
    Set-Reg $dc "LimitEnhancedDiagnosticDataWindowsAnalytics" 1
    Set-Reg $dc "DisableOneSettingsDownloads" 1
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\PreviewBuilds" "AllowBuildPreview" 0

    # Application Impact Telemetry, інвентаризація програм, Steps Recorder
    $ac = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\AppCompat"
    Set-Reg $ac "AITEnable" 0
    Set-Reg $ac "DisableInventory" 1
    Set-Reg $ac "DisableUAR" 1

    # Програма вдосконалення (CEIP)
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\SQMClient\Windows" "CEIPEnable" 0

    # Звітування про помилки Windows
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Error Reporting" "Disabled" 1
    Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting" "Disabled" 1

    # Реклама, персоналізовані пропозиції, запити відгуків
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo" "DisabledByGroupPolicy" 1
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo" "Enabled" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Privacy" "TailoredExperiencesWithDiagnosticDataEnabled" 0
    Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" "DisableTailoredExperiencesWithDiagnosticData" 1
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Siuf\Rules" "NumberOfSIUFInPeriod" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Siuf\Rules" "PeriodInNanoSeconds" 0

    # Рукописне й текстове введення, розпізнавання мовлення онлайн
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\TabletPC" "PreventHandwritingDataSharing" 1
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\HandwritingErrorReports" "PreventHandwritingErrorReports" 1
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\InputPersonalization" "AllowInputPersonalization" 0
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\TextInput" "AllowLinguisticDataCollection" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy" "HasAccepted" 0

    # Автологери діагностики: не запускати разом із системою (ключі змінюємо лише якщо вони існують)
    foreach ($logger in @("AutoLogger-Diagtrack-Listener", "SQMLogger")) {
        $lp = "HKLM:\SYSTEM\CurrentControlSet\Control\WMI\Autologger\$logger"
        if (Test-Path $lp) { Set-Reg $lp "Start" 0 }
    }

    # Служби. NvTelemetryContainer є лише на ПК з драйвером NVIDIA, на інших система його просто не знайде.
    foreach ($s in @("DiagTrack", "dmwappushservice", "diagnosticshub.standardcollector.service", "WerSvc", "NvTelemetryContainer")) {
        if (Get-Service -Name $s -ErrorAction SilentlyContinue) {
            Stop-Service $s -Force -WarningAction SilentlyContinue -ErrorAction SilentlyContinue
            Set-Service $s -StartupType Disabled -ErrorAction SilentlyContinue
        }
    }

    # Завдання планувальника (шлях і ім'я окремо). Відсутні завдання пропускаються.
    $telemetryTasks = @(
        @{ Path = '\Microsoft\Windows\Application Experience\';                Name = 'Microsoft Compatibility Appraiser' }
        @{ Path = '\Microsoft\Windows\Application Experience\';                Name = 'ProgramDataUpdater' }
        @{ Path = '\Microsoft\Windows\Application Experience\';                Name = 'StartupAppTask' }
        @{ Path = '\Microsoft\Windows\Autochk\';                               Name = 'Proxy' }
        @{ Path = '\Microsoft\Windows\Customer Experience Improvement Program\'; Name = 'Consolidator' }
        @{ Path = '\Microsoft\Windows\Customer Experience Improvement Program\'; Name = 'UsbCeip' }
        @{ Path = '\Microsoft\Windows\Customer Experience Improvement Program\'; Name = 'KernelCeipTask' }
        @{ Path = '\Microsoft\Windows\Customer Experience Improvement Program\'; Name = 'BthSQM' }
        @{ Path = '\Microsoft\Windows\DiskDiagnostic\';                        Name = 'Microsoft-Windows-DiskDiagnosticDataCollector' }
        @{ Path = '\Microsoft\Windows\Feedback\Siuf\';                         Name = 'DmClient' }
        @{ Path = '\Microsoft\Windows\Feedback\Siuf\';                         Name = 'DmClientOnScenarioDownload' }
        @{ Path = '\Microsoft\Windows\Windows Error Reporting\';               Name = 'QueueReporting' }
        @{ Path = '\Microsoft\Windows\Device Information\';                    Name = 'Device' }
        @{ Path = '\Microsoft\Windows\Device Information\';                    Name = 'Device User' }
        @{ Path = '\Microsoft\Windows\NetTrace\';                              Name = 'GatherNetworkInfo' }
    )
    foreach ($tt in $telemetryTasks) { Disable-TelemetryTask -Path $tt.Path -Name $tt.Name }

    # Microsoft Office 2016/2019/2021/365 (ключі безпечні, якщо Office не встановлено)
    Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Office\Common\ClientTelemetry" "DisableTelemetry" 1
    Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Office\16.0\Common" "QMEnable" 0
    Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Office\16.0\Common\Feedback" "Enabled" 0
    Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Office\16.0\OSM" "Enablelogging" 0
    Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Office\16.0\OSM" "EnableUpload" 0

    # Телеметрія інструментів розробника (змінні середовища для всієї системи)
    Set-MachineEnv "DOTNET_CLI_TELEMETRY_OPTOUT" "1"
    Set-MachineEnv "POWERSHELL_TELEMETRY_OPTOUT" "1"

    if ($TelemetryDefenderCloud) {
        try {
            Set-MpPreference -MAPSReporting Disabled -SubmitSamplesConsent NeverSend -ErrorAction Stop
        } catch {
            Write-Warning "Не вдалося змінити хмарний захист Defender (можливо, увімкнено Tamper Protection): $($_.Exception.Message)"
        }
    }

    if ($TelemetryMode -eq 'Aggressive') {
        Write-Host -ForegroundColor DarkMagenta "Агресивний режим: додаткові політики, завдання, hosts і хмара Defender"

        # Журнал активності, міжпристроєва синхронізація, геолокація
        $sysPol = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\System"
        Set-Reg $sysPol "EnableActivityFeed" 0
        Set-Reg $sysPol "PublishUserActivities" 0
        Set-Reg $sysPol "UploadUserActivities" 0
        Set-Reg $sysPol "AllowCrossDeviceClipboard" 0
        Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors" "DisableLocation" 1

        # Пошук: без Bing, Cortana і веб-результатів
        $sp = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search"
        Set-Reg $sp "AllowCortana" 0
        Set-Reg $sp "DisableWebSearch" 1
        Set-Reg $sp "ConnectedSearchUseWeb" 0
        Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Search" "BingSearchEnabled" 0
        Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Search" "CortanaConsent" 0

        # Пропозиції, рекламні додатки, відстеження запуску програм
        Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" "DisableWindowsConsumerFeatures" 1
        Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" "DisableSoftLanding" 1
        $cdm = "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager"
        foreach ($n in @("SilentInstalledAppsEnabled", "SystemPaneSuggestionsEnabled", "SoftLandingEnabled", "RotatingLockScreenOverlayEnabled", "SubscribedContent-310093Enabled", "SubscribedContent-338387Enabled", "SubscribedContent-338388Enabled", "SubscribedContent-338389Enabled", "SubscribedContent-338393Enabled", "SubscribedContent-353694Enabled", "SubscribedContent-353696Enabled", "SubscribedContent-353698Enabled")) {
            Set-Reg $cdm $n 0
        }
        Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced" "Start_TrackProgs" 0

        # Додаткові завдання планувальника (відсутні пропускаються)
        $moreTasks = @(
            @{ Path = '\Microsoft\Windows\Application Experience\';                  Name = 'PcaPatchDbTask' }
            @{ Path = '\Microsoft\Windows\Application Experience\';                  Name = 'MareBackup' }
            @{ Path = '\Microsoft\Windows\Customer Experience Improvement Program\'; Name = 'HypervisorFlightingTask' }
            @{ Path = '\Microsoft\Windows\DiskFootprint\';                           Name = 'Diagnostics' }
            @{ Path = '\Microsoft\Windows\PI\';                                      Name = 'Sqm-Tasks' }
            @{ Path = '\Microsoft\Windows\Power Efficiency Diagnostics\';            Name = 'AnalyzeSystem' }
            @{ Path = '\Microsoft\Windows\Shell\';                                   Name = 'FamilySafetyMonitor' }
            @{ Path = '\Microsoft\Windows\Shell\';                                   Name = 'FamilySafetyRefreshTask' }
        )
        foreach ($tt in $moreTasks) { Disable-TelemetryTask -Path $tt.Path -Name $tt.Name }

        # Хмарний захист Defender і відправлення зразків (знижує безпеку: у цьому режимі вимикаємо свідомо)
        if (-not $DryRun) {
            try { Set-MpPreference -MAPSReporting Disabled -SubmitSamplesConsent NeverSend -ErrorAction Stop }
            catch { Write-Warning "Не вдалося змінити хмарний захист Defender (можливо, увімкнено Tamper Protection): $($_.Exception.Message)" }
        } else {
            Add-Analysis 'Defender' 'MAPSReporting, SubmitSamplesConsent' '' 'Disabled' 'Зміна'
        }

        # Домени телеметрії в hosts (позначений блок; відкат видаляє його). Домени оновлень і Магазину не чіпаємо.
        $hostsPath = Join-Path $env:SystemRoot 'System32\drivers\etc\hosts'
        $hostsBegin = '# RustOS-telemetry-begin'
        $hostsEnd = '# RustOS-telemetry-end'
        $telemetryHosts = @('vortex.data.microsoft.com', 'vortex-win.data.microsoft.com', 'telemetry.microsoft.com', 'watson.telemetry.microsoft.com', 'watson.microsoft.com', 'oca.telemetry.microsoft.com', 'sqm.telemetry.microsoft.com', 'v10.events.data.microsoft.com', 'v20.events.data.microsoft.com', 'settings-win.data.microsoft.com', 'self.events.data.microsoft.com', 'functional.events.data.microsoft.com', 'browser.pipe.aria.microsoft.com', 'telecommand.telemetry.microsoft.com', 'diagnostics.support.microsoft.com')
        try {
            $hostsText = if (Test-Path $hostsPath) { [System.IO.File]::ReadAllText($hostsPath) } else { '' }
            if ($hostsText -match [regex]::Escape($hostsBegin)) {
                Add-Analysis 'hosts' $hostsPath 'блок є' 'блок є' 'Вже'
            } else {
                Add-Analysis 'hosts' $hostsPath '' ("блок: {0} доменів" -f $telemetryHosts.Count) 'Зміна'
                if (-not $DryRun) {
                    $block = "`r`n$hostsBegin`r`n" + (($telemetryHosts | ForEach-Object { "0.0.0.0 $_" }) -join "`r`n") + "`r`n$hostsEnd`r`n"
                    [System.IO.File]::AppendAllText($hostsPath, $block)
                    Add-Undo '$p = Join-Path $env:SystemRoot ''System32\drivers\etc\hosts''; $t = [System.IO.File]::ReadAllText($p); [System.IO.File]::WriteAllText($p, [regex]::Replace($t, ''(?s)\r?\n?# RustOS-telemetry-begin.*?# RustOS-telemetry-end\r?\n?'', "`r`n"))'
                    Start-Process -FilePath ipconfig.exe -ArgumentList '/flushdns' -WindowStyle Hidden -ErrorAction SilentlyContinue
                }
            }
        } catch { Write-Warning "Не вдалося змінити hosts: $($_.Exception.Message)" }
    }

    Write-Host -ForegroundColor DarkMagenta "Телеметрію вимкнено. Нові збірки Windows можуть повернути частину параметрів, тому після великих оновлень скрипт варто запустити знову."
}

Set-UiSection 'Ігрові оптимізації'
####### Ігрові оптимізації (опціонально) ###########
# Орієнтир: CS2 / PUBG. Зібрано з optimize_registry.reg та optimize_cmd.bat, сумнівні пункти прибрано або винесено в 'Advanced'.
# Режим: 'Ask' - запитати; 'Basic' - безпечний набір; 'Advanced' - безпечний + спірні твіки; 'None' - пропустити.
$GamingMode = Get-ProfileValue 'GamingMode' 'Ask'

if ($GamingMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Ігрові оптимізації (CS2, PUBG тощо)."
    Write-Host "  b - базові (безпечні): пріоритети ігор, вимкнення GameDVR і акселерації миші, SysMain на SSD, очищення Temp"
    Write-Host "  a - базові + додаткові (спірні): Power Throttling, disabledynamictick, повноекранні оптимізації, TCP ACK"
    Write-Host "  n або Enter - пропустити"
    $g = (Read-Host "Ваш вибір").Trim()
    $GamingMode = switch -Regex ($g) {
        '^(b|и)$' { 'Basic' }
        '^(a|ф)$' { 'Advanced' }
        default   { 'None' }
    }
}

# Чи системний диск є SSD. Якщо тип не вдалося визначити, повертає $false (нічого не вимикаємо)
function Test-SystemDriveIsSsd {
    try {
        $disk = Get-Partition -DriveLetter $env:SystemDrive.TrimEnd(':') -ErrorAction Stop | Get-Disk -ErrorAction Stop
        $pd = Get-PhysicalDisk -ErrorAction Stop | Where-Object { "$($_.DeviceId)" -eq "$($disk.Number)" }
        return ($pd.MediaType -eq 'SSD')
    } catch {
        return $false
    }
}

if ($GamingMode -in 'Basic', 'Advanced') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо ігрові оптимізації ($GamingMode)"

    # Ноутбук визначаємо за типом корпусу або наявністю батареї. На ноутбуках енергетичні твіки пропускаємо.
    $chassis = @((Get-CimInstance Win32_SystemEnclosure -ErrorAction SilentlyContinue).ChassisTypes)
    $isLaptop = (@($chassis | Where-Object { $_ -in 8, 9, 10, 14, 30, 31, 32 }).Count -gt 0) -or [bool](Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue)
    if ($isLaptop) { Write-Warning "Схоже на ноутбук: план живлення «Висока продуктивність» та енергетичні твіки пропускаємо." }

    # Пріоритет мультимедіа та ігор. -1 для DWord це 0xFFFFFFFF.
    $mm = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile"
    Set-Reg $mm "SystemResponsiveness" 0
    Set-Reg $mm "NetworkThrottlingIndex" (-1)
    Set-Reg "$mm\Tasks\Games" "GPU Priority" 8
    Set-Reg "$mm\Tasks\Games" "Priority" 6
    Set-Reg "$mm\Tasks\Games" "Scheduling Category" "High" "String"
    Set-Reg "$mm\Tasks\Games" "SFIO Priority" "High" "String"

    # Пріоритет foreground-процесів. У .reg значення було dword:26 (шістнадцяткове) = 38 десяткове, тут вказано десяткове.
    Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\PriorityControl" "Win32PrioritySeparation" 38

    # Глобальний таймер: повертає поведінку, коли запит високої точності таймера діє на всю систему (Windows 11 / Server 2022; на інших збірках значення ігнорується)
    Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\kernel" "GlobalTimerResolutionRequests" 1

    # Вимикаємо запис GameDVR (фонове навантаження) і лишаємо увімкненим Game Mode
    Set-Reg "HKCU:\System\GameConfigStore" "GameDVR_Enabled" 0
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR" "AllowGameDVR" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\GameBar" "AllowAutoGameMode" 1
    Set-Reg "HKCU:\SOFTWARE\Microsoft\GameBar" "AutoGameModeEnabled" 1

    # Миша: вимикаємо «Підвищену точність покажчика» (акселерацію). Криві SmoothMouse*Curve не чіпаємо.
    # Зміни миші набувають чинності після виходу з облікового запису або перезавантаження.
    $mouse = "HKCU:\Control Panel\Mouse"
    Set-Reg $mouse "MouseSpeed" "0" "String"
    Set-Reg $mouse "MouseThreshold1" "0" "String"
    Set-Reg $mouse "MouseThreshold2" "0" "String"
    Set-Reg $mouse "MouseSensitivity" "10" "String"

    # Повертаємо таймер до стандартного (прибираємо примусовий HPET, якщо він був). Якщо значення немає, bcdedit лише повідомить про це.
    bcdedit /deletevalue useplatformclock 2>$null | Out-Null

    # Високу продуктивність вмикаємо лише на стаціонарному ПК. На деяких системах цього плану немає, тоді пробуємо створити.
    if (-not $isLaptop) {
        $highPerf = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'
        if ((powercfg /list | Out-String) -notmatch $highPerf) {
            $dup = powercfg -duplicatescheme $highPerf | Out-String
            if ($dup -match '([0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12})') { $highPerf = $Matches[1] }
        }
        $prevScheme = (powercfg /getactivescheme | Out-String)
        if ($prevScheme -match '([0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12})') { Add-Undo "powercfg /setactive $($Matches[1])" }
        powercfg /setactive $highPerf
        if ($LASTEXITCODE -ne 0) { Write-Warning "Не вдалося увімкнути план «Висока продуктивність» (на цій системі його може не бути)." }
    }

    # SysMain (Superfetch) вимикаємо лише на SSD. На HDD він прискорює запуск програм.
    if (Test-SystemDriveIsSsd) {
        Write-Host -ForegroundColor DarkMagenta "Системний диск SSD: вимикаємо SysMain"
        Stop-Service "SysMain" -WarningAction SilentlyContinue -ErrorAction SilentlyContinue
        Set-Service "SysMain" -StartupType Disabled -ErrorAction SilentlyContinue
    } else {
        Write-Host "Системний диск не SSD (або тип не визначено): SysMain залишаємо."
    }

    # Очищення тимчасових файлів (лише старші за 1 день, файли в роботі пропускаються)
    Write-Host -ForegroundColor DarkMagenta "Очищаємо тимчасові файли"
    $cutoff = (Get-Date).AddDays(-1)
    foreach ($dir in @($env:TEMP, "$env:SystemRoot\Temp")) {
        Get-ChildItem -Path $dir -Force -ErrorAction SilentlyContinue |
            Where-Object { $_.LastWriteTime -lt $cutoff } |
            Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }

    if ($GamingMode -eq 'Advanced') {
        Write-Host -ForegroundColor DarkMagenta "Застосовуємо додаткові (спірні) ігрові твіки"

        if (-not $isLaptop) {
            # Power Throttling: CPU не занижує частоти фоновим процесам (збільшує споживання)
            Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling" "PowerThrottlingOff" 1
            # Вимкнення динамічного тіку: може трохи знизити затримки, але збільшує споживання
            bcdedit /set disabledynamictick yes
            Add-Undo 'bcdedit /deletevalue disabledynamictick'
        }

        # Вимкнення повноекранних оптимізацій для всієї системи. У частині ігор може прибрати VRR у віконному режимі та Auto HDR.
        Set-Reg "HKCU:\System\GameConfigStore" "GameDVR_FSEBehaviorMode" 2
        Set-Reg "HKCU:\System\GameConfigStore" "GameDVR_HonorUserFSEBehaviorMode" 1
        Set-Reg "HKCU:\System\GameConfigStore" "GameDVR_DXGIHonorFSEWindowsCompatible" 1

        # TCP ACK / NoDelay для кожного мережевого інтерфейсу. CS2 і PUBG працюють по UDP, тож ефект лише для TCP-застосунків.
        Get-ChildItem "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces" -ErrorAction SilentlyContinue | ForEach-Object {
            Set-Reg $_.PSPath "TcpAckFrequency" 1
            Set-Reg $_.PSPath "TCPNoDelay" 1
        }
    }
    Write-Host -ForegroundColor DarkMagenta "Ігрові оптимізації застосовано. Для повного ефекту потрібне перезавантаження."
}

Set-UiSection 'Налаштування для конкретних ігор'
####### Налаштування для конкретних ігор (опціонально) ###########
# Режим: 'Ask' - запитати; 'Auto' - знайти ігри з $GamePriorityList у бібліотеках Steam/Epic/GOG, закріпити дискретну відеокарту
#        (якщо їх кілька) і поставити високий пріоритет процесу; 'None' - пропустити.
# УВАГА: пріоритет ставиться через Image File Execution Options (PerfOptions). Це штатний механізм Windows, але деякі античити
# можуть реагувати на зміни в цьому розділі реєстру, тому для онлайн-ігор з жорстким античитом застосовуйте на власний ризик.
$GamePrefsMode = Get-ProfileValue 'GamePrefsMode' 'Ask'
$GamePriorityList = @('cs2.exe', 'TslGame.exe')   # імена процесів ігор
$GameExtraExecutables = @()                       # повні шляхи до .exe, яким теж закріпити дискретний GPU, наприклад 'D:\Games\Game\game.exe'

if ($GamePrefsMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Налаштування для ігор ($($GamePriorityList -join ', '))."
    Write-Host "  a - знайти ігри в бібліотеках, закріпити дискретну відеокарту (якщо їх кілька) і виставити високий пріоритет"
    Write-Host "  n або Enter - пропустити"
    $gp = (Read-Host "Ваш вибір").Trim()
    $GamePrefsMode = if ($gp -match '^(a|ф)$') { 'Auto' } else { 'None' }
}

if ($GamePrefsMode -eq 'Auto') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо налаштування для ігор"

    # Пріоритет процесу (CpuPriorityClass: 3 = високий)
    foreach ($proc in $GamePriorityList) {
        Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\$proc\PerfOptions" "CpuPriorityClass" 3
        Write-Host "Високий пріоритет процесу: $proc"
    }

    # Закріплення дискретної відеокарти (має сенс, якщо в системі їх кілька, наприклад на ноутбуці)
    $gpuCount = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Where-Object { $_.Name -notmatch 'Microsoft|Remote|Virtual|Parsec|Basic' }).Count
    if ($gpuCount -gt 1) {
        $exes = [System.Collections.Generic.List[string]]::new()
        foreach ($e in $GameExtraExecutables) { if ($e -and (Test-Path $e)) { $exes.Add([string]$e) } }
        foreach ($dir in @(Get-GameLibraryPaths)) {
            foreach ($proc in $GamePriorityList) {
                Get-ChildItem -Path $dir -Filter $proc -Recurse -Depth 6 -ErrorAction SilentlyContinue | Where-Object { -not $_.PSIsContainer } | ForEach-Object { $exes.Add($_.FullName) }
            }
        }
        $exes = @($exes | Select-Object -Unique)
        foreach ($exe in $exes) {
            Set-Reg "HKCU:\Software\Microsoft\DirectX\UserGpuPreferences" $exe "GpuPreference=2;" "String"
            Write-Host "Дискретна відеокарта закріплена за: $exe"
        }
        if ($exes.Count -eq 0) { Write-Host "Ігри з переліку в бібліотеках не знайдено. Додайте шляхи в `$GameExtraExecutables." }
    } else {
        Write-Host "Відеокарта одна: закріплення дискретного GPU не потрібне."
    }
}

Set-UiSection 'Оптимізація мережі'
####### Оптимізація мережі (опціонально) ###########
# Режим: 'Ask' - запитати; 'Basic' - безпечні налаштування; 'Advanced' - базові + додаткові (спірні); 'None' - пропустити.
$NetworkMode = Get-ProfileValue 'NetworkMode' 'Ask'

# DNS: 'Ask' - запитати; 'Cloudflare', 'Google', 'Quad9' - встановити (з шифруванням DoH, якщо Windows його підтримує); 'Keep' - не змінювати.
# DNS змінюється лише на активних фізичних адаптерах (Ethernet, Wi-Fi). Повернути автоматичний DNS: Set-DnsClientServerAddress -InterfaceAlias "Ім'я адаптера" -ResetServerAddresses
$NetworkDns = Get-ProfileValue 'NetworkDns' 'Ask'

if ($NetworkMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Оптимізація мережі."
    Write-Host "  b - базова (безпечна): автоналаштування TCP, RSS, QoS-резерв, вимкнення сну мережевої карти (на ПК), скидання кешу DNS"
    Write-Host "  a - базова + додаткова (спірна): вимкнення енергозбереження Ethernet (EEE), Teredo, скидання Winsock і IP-стека"
    Write-Host "  n або Enter - пропустити"
    $nm = (Read-Host "Ваш вибір").Trim()
    $NetworkMode = switch -Regex ($nm) {
        '^(b|и)$' { 'Basic' }
        '^(a|ф)$' { 'Advanced' }
        default   { 'None' }
    }
}

if ($NetworkMode -ne 'None' -and $NetworkDns -eq 'Ask') {
    Write-Host ""
    Write-Host "DNS-сервер (швидший і приватніший, ніж DNS провайдера):"
    Write-Host "  c - Cloudflare (1.1.1.1),  g - Google (8.8.8.8),  q - Quad9 (9.9.9.9, блокує шкідливі сайти)"
    Write-Host "  a - автоматично: виміряти швидкість усіх трьох і вибрати найшвидший"
    Write-Host "  Enter - не змінювати"
    $nd = (Read-Host "Ваш вибір").Trim()
    $NetworkDns = switch -Regex ($nd) {
        '^(c|с)$' { 'Cloudflare' }
        '^(g|п)$' { 'Google' }
        '^(q|й)$' { 'Quad9' }
        '^(a|ф)$' { 'Auto' }
        default   { 'Keep' }
    }
}
if ($NetworkDns -eq 'Auto') { $NetworkDns = Get-FastestDns }

if ($NetworkMode -in 'Basic', 'Advanced' -or $NetworkDns -in 'Cloudflare', 'Google', 'Quad9') {
    Write-Host -ForegroundColor DarkMagenta "Оптимізуємо мережу ($NetworkMode, DNS: $NetworkDns)"

    # Поточні налаштування зберігаємо в лог, щоб було з чим порівняти або що повернути
    $netBackup = "C:\Support\Logs\NetworkBefore.txt"
    try {
        $netInfo = @("=== netsh int tcp show global ===") + (netsh int tcp show global) + @("", "=== DNS-сервери ===") +
                   (Get-DnsClientServerAddress -ErrorAction SilentlyContinue | Where-Object { $_.ServerAddresses } |
                    ForEach-Object { "{0} (IPv{1}): {2}" -f $_.InterfaceAlias, $(if ($_.AddressFamily -eq 2) { 4 } else { 6 }), ($_.ServerAddresses -join ', ') })
        Set-Content -Path $netBackup -Value $netInfo -Encoding UTF8
        Write-Host "Попередні мережеві налаштування збережено: $netBackup"
    } catch {
        Write-Warning "Не вдалося зберегти поточні налаштування: $($_.Exception.Message)"
    }

    $physAdapters = @(Get-NetAdapter -Physical -ErrorAction SilentlyContinue)
    $netChassis = @((Get-CimInstance Win32_SystemEnclosure -ErrorAction SilentlyContinue).ChassisTypes)
    $netIsLaptop = (@($netChassis | Where-Object { $_ -in 8, 9, 10, 14, 30, 31, 32 }).Count -gt 0) -or [bool](Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue)
}

if ($NetworkMode -in 'Basic', 'Advanced') {
    # Автоналаштування вікна прийому TCP: нормальний режим дає найкращу швидкість на швидких каналах.
    # Евристики вимикаємо, щоб Windows сама не знижувала автоналаштування. RSS розподіляє мережеве навантаження по ядрах.
    netsh int tcp set global autotuninglevel=normal | Out-Null
    netsh int tcp set heuristics disabled | Out-Null
    netsh int tcp set global rss=enabled | Out-Null

    # QoS резервує до 20% каналу для певного службового трафіку. Знімаємо резерв.
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Psched" "NonBestEffortLimit" 0

    # Мережева карта не повинна «засинати» для економії енергії (лише на стаціонарному ПК; PnPCapabilities=24 вимикає дозвіл на вимкнення пристрою).
    if (-not $netIsLaptop) {
        $classPath = "HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}"
        foreach ($nic in $physAdapters) {
            Get-ChildItem $classPath -ErrorAction SilentlyContinue | Where-Object {
                (Get-ItemProperty -Path $_.PSPath -Name NetCfgInstanceId -ErrorAction SilentlyContinue).NetCfgInstanceId -eq $nic.InterfaceGuid
            } | ForEach-Object { Set-Reg $_.PSPath "PnPCapabilities" 24 }
        }
    } else {
        Write-Host "Схоже на ноутбук: вимкнення сну мережевої карти пропускаємо (щоб не витрачати батарею)."
    }

    ipconfig /flushdns | Out-Null
}

if ($NetworkMode -eq 'Advanced') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо додаткові (спірні) мережеві налаштування"

    # Енергозбереження дротових адаптерів (Energy-Efficient Ethernet, Green Ethernet) іноді спричиняє короткі розриви й затримки.
    # Назви параметрів залежать від драйвера; відсутні пропускаються.
    foreach ($nic in ($physAdapters | Where-Object { $_.PhysicalMediaType -match '802\.3|Ethernet' })) {
        foreach ($prop in @('Energy-Efficient Ethernet', 'Energy Efficient Ethernet', 'Green Ethernet', 'Advanced EEE', 'Gigabit Lite', 'Power Saving Mode')) {
            Set-NetAdapterAdvancedProperty -Name $nic.Name -DisplayName $prop -DisplayValue 'Disabled' -ErrorAction SilentlyContinue
        }
    }

    # Teredo - тунель IPv6 через IPv4. Зайвий для більшості, але потрібний частині Xbox/UWP-ігор для мультиплеєра.
    netsh interface teredo set state disabled | Out-Null
    Add-Undo 'netsh interface teredo set state default'

    # Скидання Winsock і IP-стека. Лікує «зламану» мережу, але скидає проксі Winsock, LSP-компоненти VPN і статичні IP-налаштування. Діє після перезавантаження.
    netsh winsock reset | Out-Null
    netsh int ip reset | Out-Null
}

if ($NetworkDns -in 'Cloudflare', 'Google', 'Quad9') {
    $dnsSets = @{
        Cloudflare = @{ Servers = @('1.1.1.1', '1.0.0.1');         Doh = 'https://cloudflare-dns.com/dns-query' }
        Google     = @{ Servers = @('8.8.8.8', '8.8.4.4');         Doh = 'https://dns.google/dns-query' }
        Quad9      = @{ Servers = @('9.9.9.9', '149.112.112.112'); Doh = 'https://dns.quad9.net/dns-query' }
    }
    $dns = $dnsSets[$NetworkDns]

    # Шифрований DNS (DoH): доступний у Windows 11 і новіших збірках Windows 10. Якщо команди немає, DNS працюватиме без шифрування.
    if (Get-Command Add-DnsClientDohServerAddress -ErrorAction SilentlyContinue) {
        foreach ($srv in $dns.Servers) {
            Add-DnsClientDohServerAddress -ServerAddress $srv -DohTemplate $dns.Doh -AllowFallbackToUdp $true -AutoUpgrade $true -ErrorAction SilentlyContinue | Out-Null
        }
    } else {
        Write-Warning "Ця збірка Windows не підтримує DoH: DNS $NetworkDns працюватиме без шифрування."
    }

    foreach ($nic in ($physAdapters | Where-Object { $_.Status -eq 'Up' })) {
        try {
            Add-Undo "Set-DnsClientServerAddress -InterfaceAlias '$($nic.Name.Replace("'", "''"))' -ResetServerAddresses"
            Set-DnsClientServerAddress -InterfaceIndex $nic.ifIndex -ServerAddresses $dns.Servers -ErrorAction Stop
            Write-Host "DNS $NetworkDns встановлено на адаптері: $($nic.Name)"
        } catch {
            Write-Warning "Не вдалося змінити DNS на '$($nic.Name)': $($_.Exception.Message)"
        }
    }
    ipconfig /flushdns | Out-Null
}

if ($NetworkMode -in 'Basic', 'Advanced') {
    Write-Host -ForegroundColor Yellow "Мережу оптимізовано. Частина змін (сон мережевої карти, Winsock, Teredo) набуває чинності після перезавантаження."
}

Set-UiSection 'Ризикові оптимізації пам''яті: svchost і стиснення пам''яті'
####### Ризикові оптимізації пам'яті: svchost і стиснення пам'яті (опціонально) ###########
# УВАГА: це спірні зміни з реальним ризиком. Виграш зазвичай невеликий, а ціною може бути стабільність і безпека.
# Режим: 'Ask' - запитати; 'Svchost' - лише об'єднання процесів svchost; 'Compression' - лише вимкнення стиснення пам'яті;
#        'Both' - обидві зміни; 'None' - пропустити.
$MemoryMode = Get-ProfileValue 'MemoryMode' 'Ask'

# Вимкнення стиснення пам'яті на ПК з ОЗП менше 16 ГБ зазвичай шкодить (більше звернень до диска).
# За замовчуванням у цьому випадку скрипт його не вимикає. Поставте $true, щоб вимкнути попри це.
$MemoryAllowLowRam = $false

if ($MemoryMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Red "Ризиковані оптимізації пам'яті."
    Write-Host "  s - об'єднати процеси svchost (економія ~100-300 МБ; збій одного сервісу може зачепити інші, слабша ізоляція сервісів)"
    Write-Host "  c - вимкнути стиснення пам'яті (трохи менше навантаження на CPU; на ПК з ОЗП < 16 ГБ може уповільнити систему)"
    Write-Host "  b - обидва пункти"
    Write-Host "  n або Enter - пропустити"
    $mm1 = (Read-Host "Ваш вибір").Trim()
    $MemoryMode = switch -Regex ($mm1) {
        '^(s|і|ы)$' { 'Svchost' }
        '^(c|с)$'   { 'Compression' }
        '^(b|и)$'   { 'Both' }
        default     { 'None' }
    }
    if ($MemoryMode -ne 'None') {
        $mc = (Read-Host "Ви розумієте ризики й готові їх прийняти? (y/n)").Trim()
        if ($mc -notmatch '^(y|т|д)') { $MemoryMode = 'None' }
    }
}

if ($MemoryMode -ne 'None') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо ризиковані оптимізації пам'яті ($MemoryMode)"
    $ramBytes = (Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue).TotalPhysicalMemory
    $ramGb = if ($ramBytes) { [math]::Round($ramBytes / 1GB, 1) } else { 0 }
    Write-Host "Обсяг ОЗП: $ramGb ГБ"

    # Скрипт для повернення змін: C:\Support\Scripts\Memory-Restore.ps1
    $memRestore = @'
# Повертає стандартні налаштування svchost і стиснення пам'яті. Запускати від імені адміністратора, потім перезавантажити ПК.
Remove-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control" -Name SvcHostSplitThresholdInKB -ErrorAction SilentlyContinue
Enable-MMAgent -MemoryCompression -ErrorAction SilentlyContinue
Write-Host "Стандартні налаштування повернено. Перезавантажте ПК."
'@
    Set-Content -Path "C:\Support\Scripts\Memory-Restore.ps1" -Value $memRestore -Encoding UTF8
    Write-Host "Скрипт для повернення змін збережено: C:\Support\Scripts\Memory-Restore.ps1"

    if ($MemoryMode -in 'Svchost', 'Both') {
        if ($ramGb -le 3.5) {
            Write-Warning "ОЗП $ramGb ГБ: за такого обсягу Windows і так не розділяє svchost. Пункт пропускаємо."
        } else {
            # Поріг має бути не меншим за обсяг ОЗП (у КБ), тоді сервіси знову групуються. Значення за замовчуванням: 3670016 (3,5 ГБ).
            $thresholdKb = [int][math]::Min([double]([int64]($ramBytes / 1KB) + 1048576), [double][int]::MaxValue)
            Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control" "SvcHostSplitThresholdInKB" $thresholdKb
            Write-Host "SvcHostSplitThresholdInKB = $thresholdKb. Зміна діє після перезавантаження."
        }
    }

    if ($MemoryMode -in 'Compression', 'Both') {
        $agent = Get-MMAgent -ErrorAction SilentlyContinue
        if (-not $agent) {
            Write-Warning "Не вдалося прочитати стан стиснення пам'яті. Пункт пропускаємо."
        } elseif (-not $agent.MemoryCompression) {
            Write-Host "Стиснення пам'яті вже вимкнено."
        } elseif ($ramGb -lt 16 -and -not $MemoryAllowLowRam) {
            Write-Warning "ОЗП $ramGb ГБ (< 16 ГБ): стиснення пам'яті залишаємо ввімкненим. Щоб вимкнути попри це, поставте `$MemoryAllowLowRam = `$true."
        } else {
            try {
                Disable-MMAgent -MemoryCompression -ErrorAction Stop
                Add-Undo 'Enable-MMAgent -MemoryCompression'
                Write-Host "Стиснення пам'яті вимкнено. Зміна діє після перезавантаження."
            } catch {
                Write-Warning "Не вдалося вимкнути стиснення пам'яті: $($_.Exception.Message)"
            }
        }
    }
}

Set-UiSection 'Файл підкачки (pagefile)'
####### Файл підкачки (pagefile) (опціонально) ###########
# Режим: 'Ask' - запитати; 'Auto' - розмір визначає Windows (стандартна поведінка, найбезпечніший варіант);
#        'Smart' - фіксований розмір (початковий = максимальний), розрахований за обсягом ОЗП: менше фрагментації й перерахунків;
#        'Custom' - розмір із змінної $PagefileSizeMb; 'None' - нічого не змінювати.
# Диск: $PagefileDrive ('' = системний; наприклад 'D:' - швидкий SSD). Якщо файл підкачки не на системному диску,
# на системному лишається невеликий (1-2 ГБ), щоб Windows могла записати дамп збою.
# Змінюється значення PagingFiles у реєстрі (потрапляє до журналу відкату), зміна діє після перезавантаження.
# Повністю вимикати файл підкачки не рекомендується: частина ігор і програм аварійно завершується, а дамп збою не записується.
$PagefileMode = Get-ProfileValue 'PagefileMode' 'Ask'
$PagefileDrive = ''
$PagefileSizeMb = 0     # для режиму 'Custom': розмір у МБ (початковий = максимальний)

# Розмір для режиму 'Smart' (МБ) за обсягом ОЗП
function Get-SmartPagefileMb {
    param([double]$RamGb)
    $ramMb = $RamGb * 1024
    $mb = if ($RamGb -le 8) { $ramMb * 1.5 }
          elseif ($RamGb -le 16) { $ramMb }
          else { 16384 }
    return [int]([math]::Max(2048, [math]::Round($mb / 256) * 256))
}

if ($PagefileMode -ne 'None') {
    $pfRamBytes = (Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue).TotalPhysicalMemory
    $pfRamGb = if ($pfRamBytes) { [math]::Round($pfRamBytes / 1GB, 1) } else { 0 }
    $pfSysDrive = $env:SystemDrive
    $pfDisks = @(Get-CimInstance Win32_LogicalDisk -Filter "DriveType=3" -ErrorAction SilentlyContinue)

    if ($PagefileMode -eq 'Ask' -or $PagefileMode -ne 'Auto') {
        Write-Host ""
        Write-Host -ForegroundColor Cyan "Файл підкачки (pagefile). ОЗП: $pfRamGb ГБ."
        $cur = @(Get-CimInstance Win32_PageFileUsage -ErrorAction SilentlyContinue)
        if ($cur.Count -gt 0) {
            foreach ($u in $cur) { Write-Host "  Зараз: $($u.Name), виділено $($u.AllocatedBaseSize) МБ, використано $($u.CurrentUsage) МБ" }
        } else {
            Write-Host "  Зараз: файл підкачки не знайдено (вимкнений?)"
        }
    }

    if ($PagefileMode -eq 'Ask') {
        Write-Host "  a - Auto: розмір визначає Windows (стандарт, найбезпечніше)"
        Write-Host "  s - Smart: фіксований розмір за обсягом ОЗП ($(Get-SmartPagefileMb $pfRamGb) МБ), без зміни розміру на льоту"
        Write-Host "  c - Custom: вказати розмір самостійно"
        Write-Host "  n або Enter - не змінювати"
        $pf1 = (Read-Host "Ваш вибір").Trim()
        $PagefileMode = switch -Regex ($pf1) {
            '^(a|ф)$' { 'Auto' }
            '^(s|і|ы)$' { 'Smart' }
            '^(c|с)$' { 'Custom' }
            default { 'None' }
        }
        if ($PagefileMode -in 'Smart', 'Custom') {
            foreach ($d in $pfDisks) { Write-Host ("  {0}  вільно {1} ГБ" -f $d.DeviceID, [math]::Round($d.FreeSpace / 1GB, 1)) }
            $dr = (Read-Host "Диск для файлу підкачки (Enter = системний $pfSysDrive)").Trim()
            if ($dr) { $PagefileDrive = $dr }
        }
        if ($PagefileMode -eq 'Custom') {
            $szText = (Read-Host "Розмір у МБ (наприклад, 8192)").Trim()
            $szVal = 0
            if ([int]::TryParse($szText, [ref]$szVal) -and $szVal -gt 0) { $PagefileSizeMb = $szVal } else {
                Write-Warning "Некоректний розмір '$szText'. Файл підкачки не змінюємо."
                $PagefileMode = 'None'
            }
        }
    }
}

if ($PagefileMode -ne 'None') {
    Write-Host -ForegroundColor DarkMagenta "Налаштовуємо файл підкачки ($PagefileMode)"
    $pfKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management"

    if ($PagefileMode -eq 'Auto') {
        Set-Reg $pfKey 'PagingFiles' ([string[]]@('?:\pagefile.sys')) 'MultiString'
        Write-Host "Файл підкачки: розмір визначає Windows. Зміна діє після перезавантаження."
    } else {
        # Цільовий диск: лише фіксований локальний диск
        $target = if ($PagefileDrive) { ($PagefileDrive.Trim().TrimEnd('\').TrimEnd(':') + ':').ToUpper() } else { $pfSysDrive.ToUpper() }
        $disk = $pfDisks | Where-Object { $_.DeviceID -eq $target } | Select-Object -First 1
        if (-not $disk) {
            Write-Warning "Диск '$target' не знайдено серед фіксованих локальних дисків. Використовуємо системний $pfSysDrive."
            $target = $pfSysDrive.ToUpper()
            $disk = $pfDisks | Where-Object { $_.DeviceID -eq $target } | Select-Object -First 1
        }
        $sizeMb = if ($PagefileMode -eq 'Custom') { [int]$PagefileSizeMb } else { Get-SmartPagefileMb $pfRamGb }
        if ($sizeMb -le 0) {
            Write-Warning "Для режиму 'Custom' задайте `$PagefileSizeMb (розмір у МБ). Файл підкачки не змінюємо."
            $disk = $null
        }
        $freeMb = if ($disk) { [int][math]::Min([int]::MaxValue, [math]::Floor($disk.FreeSpace / 1MB)) } else { 0 }
        # Залишаємо не менше 10 ГБ вільного місця на диску
        $maxAllowed = $freeMb - 10240
        if ($disk -and $sizeMb -gt $maxAllowed) {
            Write-Warning "На $target вільно $([math]::Round($freeMb / 1024, 1)) ГБ: зменшуємо файл підкачки з $sizeMb МБ до $maxAllowed МБ (залишаємо 10 ГБ вільними)."
            $sizeMb = $maxAllowed
        }
        if (-not $disk) {
            # попередження вже виведено
        } elseif ($sizeMb -lt 512) {
            Write-Warning "Недостатньо місця для файлу підкачки на $target. Налаштування файлу підкачки пропущено."
        } else {
            $entries = @("$target\pagefile.sys $sizeMb $sizeMb")
            if ($target -ne $pfSysDrive.ToUpper()) {
                # Для запису дампу збою на системному диску лишаємо невеликий файл підкачки
                $entries += "$($pfSysDrive.ToUpper())\pagefile.sys 1024 2048"
            }
            Set-Reg $pfKey 'PagingFiles' ([string[]]$entries) 'MultiString'
            Write-Host "Файл підкачки: $($entries -join '; ') (МБ). Зміна діє після перезавантаження."
        }
    }
}

Set-UiSection 'Інтерфейс і продуктивність Windows'
####### Інтерфейс і продуктивність Windows (опціонально) ###########
# Режим: 'Ask' - запитати; 'Basic' - зручність (приховані файли, класичне контекстне меню Win11, вимкнення швидкого запуску);
#        'Performance' - Basic + менше анімацій і прозорості, апаратне планування GPU; 'None' - пропустити.
$UiMode = Get-ProfileValue 'UiMode' 'Ask'

if ($UiMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Інтерфейс і продуктивність."
    Write-Host "  b - базове: показ прихованих файлів, класичне контекстне меню (Win11), вимкнення «швидкого запуску» Windows"
    Write-Host "  p - базове + продуктивність: без анімацій і прозорості, апаратне планування GPU (HAGS)"
    Write-Host "  n або Enter - пропустити"
    $ui = (Read-Host "Ваш вибір").Trim()
    $UiMode = switch -Regex ($ui) {
        '^(b|и)$' { 'Basic' }
        '^(p|з)$' { 'Performance' }
        default   { 'None' }
    }
}

if ($UiMode -in 'Basic', 'Performance') {
    Write-Host -ForegroundColor DarkMagenta "Налаштовуємо інтерфейс ($UiMode)"
    $adv = "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced"

    # Показувати приховані файли й папки
    Set-Reg $adv "Hidden" 1

    # Швидкий запуск інколи залишає систему в «напівспящому» стані й спричиняє дивні помилки після вимкнення
    Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power" "HiberbootEnabled" 0

    # Класичне контекстне меню (Windows 11): повертає повне меню без «Показати додаткові параметри». Діє після перезапуску Провідника.
    if ($isWin11) {
        $ctx = "HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32"
        if (-not (Test-Path $ctx)) {
            Add-Undo "Remove-Item -Path 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}' -Recurse -Force -ErrorAction SilentlyContinue"
            New-Item -Path $ctx -Force | Out-Null
            Set-ItemProperty -Path $ctx -Name '(default)' -Value '' -ErrorAction SilentlyContinue
        }
    }

    if ($UiMode -eq 'Performance') {
        # Прозорість і анімації
        Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize" "EnableTransparency" 0
        Set-Reg $adv "TaskbarAnimations" 0
        Set-Reg "HKCU:\Control Panel\Desktop\WindowMetrics" "MinAnimate" "0" "String"
        Set-Reg "HKCU:\Control Panel\Desktop" "MenuShowDelay" "50" "String"
        Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects" "VisualFXSetting" 3

        # Апаратне планування GPU (HAGS): потрібна підтримка відеокартою й драйвером, діє після перезавантаження
        Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" "HwSchMode" 2
    }

    Write-Host "Частина змін інтерфейсу набуде чинності після повторного входу або перезавантаження."
}

Set-UiSection 'Оформлення Windows: темний мінімалізм'
####### Оформлення Windows: темний мінімалізм (опціонально) ###########
# Режим: 'Ask' - запитати; 'Dark' - темна тема без кольорових акцентів, мінімалістичні панель завдань і «Пуск»,
#        однотонні шпалери, чистий робочий стіл, без стрілок на ярликах, ClearType; 'None' - пропустити.
# Усі зміни реєстру потрапляють до журналу відкату (Undo.ps1). Шрифт інтерфейсу Windows не замінюється (це ризиковано);
# шрифт для терміналу й редакторів можна обрати у каталозі програм (група «Оформлення»).
$StyleMode = Get-ProfileValue 'StyleMode' 'Ask'

if ($StyleMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Оформлення Windows."
    Write-Host "  d - темний мінімалізм: темна тема, панель завдань ліворуч, чистий «Пуск», однотонні шпалери,"
    Write-Host "      порожній робочий стіл, без стрілок на ярликах"
    Write-Host "  n або Enter - пропустити"
    $style = (Read-Host "Ваш вибір").Trim()
    $StyleMode = if ($style -match '^(d|в)$') { 'Dark' } else { 'None' }
}

if ($StyleMode -eq 'Dark') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо оформлення (темний мінімалізм)"
    $pers = "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize"
    $adv  = "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced"

    # Темна тема для системи й застосунків, без прозорості та без кольору акценту на панелі завдань і в заголовках вікон
    Set-Reg $pers "AppsUseLightTheme" 0
    Set-Reg $pers "SystemUsesLightTheme" 0
    Set-Reg $pers "EnableTransparency" 0
    Set-Reg $pers "ColorPrevalence" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\DWM" "ColorPrevalence" 0

    # «Пуск»: без нещодавніх програм і файлів
    Set-Reg $adv "Start_TrackProgs" 0

    if ($isWin11) {
        # Панель завдань ліворуч (щоб повернути по центру: TaskbarAl = 1), без Copilot і «Чату»
        Set-Reg $adv "TaskbarAl" 0
        Set-Reg $adv "ShowCopilotButton" 0
        Set-Reg $adv "TaskbarMn" 0
        # «Пуск»: більше закріплених, без рекомендацій, реклами й нещодавніх документів
        Set-Reg $adv "Start_Layout" 1
        Set-Reg $adv "Start_IrisRecommendations" 0
        Set-Reg $adv "Start_AccountNotifications" 0
        Set-Reg $adv "Start_TrackDocs" 0

        # Класичне контекстне меню (якщо ще не ввімкнене розділом «Інтерфейс»)
        $ctx = "HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32"
        if (-not (Test-Path $ctx)) {
            Add-Undo "Remove-Item -Path 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}' -Recurse -Force -ErrorAction SilentlyContinue"
            New-Item -Path $ctx -Force | Out-Null
            Set-ItemProperty -Path $ctx -Name '(default)' -Value '' -ErrorAction SilentlyContinue
        }
    }

    # Чистий робочий стіл: без значків і з однотонними шпалерами (колір #1E1E1E)
    Set-Reg $adv "HideIcons" 1
    Set-Reg "HKCU:\Control Panel\Colors" "Background" "30 30 30" "String"
    Set-Reg "HKCU:\Control Panel\Desktop" "WallPaper" "" "String"
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers" "BackgroundType" 1

    # Згладжування шрифтів ClearType
    Set-Reg "HKCU:\Control Panel\Desktop" "FontSmoothing" "2" "String"
    Set-Reg "HKCU:\Control Panel\Desktop" "FontSmoothingType" 2

    # Без стрілок на ярликах: замість значка стрілки підставляється прозорий .ico
    # (відкат: видалити значення «29» у HKLM\...\Explorer\Shell Icons - потрапляє до журналу відкату)
    $blankIco = "C:\Support\blank.ico"
    if (-not $DryRun) {
        New-Item -Path (Split-Path $blankIco) -ItemType Directory -Force | Out-Null
        [System.IO.File]::WriteAllBytes($blankIco, [Convert]::FromBase64String('AAABAAEAEBAAAAEAIABoBAAAFgAAACgAAAAQAAAAIAAAAAEAIAAAAAAAQAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=='))
    }
    Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons" "29" "$blankIco,0" "String"

    if (-not $DryRun) {
        # Негайно застосовуємо однотонний фон і перезапускаємо Провідник, щоб панель завдань і значки оновилися
        try {
            Add-Type -Namespace StyleWin -Name Native -ErrorAction Stop -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] public static extern bool SystemParametersInfo(int uiAction, int uiParam, string pvParam, int fWinIni);
[DllImport("user32.dll")] public static extern bool SetSysColors(int cElements, int[] lpaElements, int[] lpaRgbValues);
'@
            [void][StyleWin.Native]::SystemParametersInfo(20, 0, '', 3)
            [void][StyleWin.Native]::SetSysColors(1, [int[]]@(1), [int[]]@(0x1E1E1E))
        } catch {
            Write-Warning "Не вдалося одразу застосувати шпалери: $($_.Exception.Message). Вони з'являться після повторного входу."
        }
        & ie4uinit.exe -show 2>$null
        Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
    }
    Write-Host "Оформлення застосовано. Частина змін (стрілки на ярликах, темні заголовки) може з'явитися після повторного входу."
}

Set-UiSection 'Додаткова безпека'
####### Додаткова безпека (опціонально) ###########
# Режим: 'Ask' - запитати; 'Basic' - вимкнути SMBv1, LLMNR, WPAD, автозапуск носіїв, увімкнути брандмауер + звіт про відкриті порти; 'None' - пропустити.
# Віддалена допомога вже вимкнена вище, SMB-підпис налаштовано вище.
$SecurityMode = Get-ProfileValue 'SecurityMode' 'Ask'

if ($SecurityMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Додаткова безпека."
    Write-Host "  b - базова: вимкнути SMBv1 (старі NAS/принтери можуть втратити доступ), LLMNR, WPAD, автозапуск з носіїв; увімкнути брандмауер; показати відкриті порти"
    Write-Host "  n або Enter - пропустити"
    $sc = (Read-Host "Ваш вибір").Trim()
    $SecurityMode = if ($sc -match '^(b|и)$') { 'Basic' } else { 'None' }
}

if ($SecurityMode -eq 'Basic') {
    Write-Host -ForegroundColor DarkMagenta "Посилюємо безпеку"

    # SMBv1 - застарілий протокол із відомими вразливостями (WannaCry тощо)
    Set-SmbServerConfiguration -EnableSMB1Protocol $false -Confirm:$false -ErrorAction SilentlyContinue
    Disable-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -NoRestart -ErrorAction SilentlyContinue | Out-Null

    # LLMNR і WPAD дозволяють підміняти імена у локальній мережі (атаки типу «людина посередині»)
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient" "EnableMulticast" 0
    Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Internet Settings\WinHttp" "DisableWpad" 1

    # Автозапуск з флешок і дисків вимкнено для всіх типів носіїв
    Set-Reg "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer" "NoDriveTypeAutoRun" 255

    # Брандмауер має бути ввімкнений у всіх профілях
    $fwOff = @(Get-NetFirewallProfile -ErrorAction SilentlyContinue | Where-Object { -not $_.Enabled })
    if ($fwOff.Count -gt 0) { Write-Warning "Брандмауер був вимкнений у профілях: $(($fwOff.Name) -join ', '). Вмикаємо." }
    Set-NetFirewallProfile -Profile Domain, Public, Private -Enabled True -ErrorAction SilentlyContinue

    # Віддалений робочий стіл: лише попередження, вимикати не будемо (багато хто ним користується)
    if ((Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Control\Terminal Server" -ErrorAction SilentlyContinue).fDenyTSConnections -eq 0) {
        Write-Warning "Віддалений робочий стіл (RDP) увімкнений. Якщо ним не користуєтесь, вимкніть: Параметри -> Система -> Віддалений робочий стіл."
    }

    # Що слухає мережеві порти (крім локальних)
    Write-Host "Відкриті для мережі порти (TCP):"
    Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue | Where-Object { $_.LocalAddress -notin '127.0.0.1', '::1' } | ForEach-Object {
        [pscustomobject]@{ Порт = $_.LocalPort; Процес = (Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue).ProcessName }
    } | Sort-Object Порт -Unique | Format-Table -AutoSize | Out-Host
}

Set-UiSection 'Політики браузерів: телеметрія й зайве'
####### Політики браузерів: телеметрія й зайве (опціонально) ###########
# Edge і Chrome: вимкнення збору даних, персоналізованої реклами, бічної панелі з Copilot, фонового режиму.
# Chrome також отримує увімкнений «Економія пам'яті». УВАГА: політики показують у браузері напис «Керується вашою організацією».
# Firefox і Brave через реєстр не налаштовуються (потрібен policies.json), їх скрипт не чіпає.
# Режим: 'Ask' - запитати; 'Basic' - застосувати; 'None' - пропустити.
$BrowserMode = Get-ProfileValue 'BrowserMode' 'Ask'

if ($BrowserMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Політики браузерів (Edge, Chrome)."
    Write-Host "  b - вимкнути телеметрію, рекламні пропозиції, Copilot в Edge, фоновий режим (браузер покаже «Керується вашою організацією»)"
    Write-Host "  n або Enter - пропустити"
    $br = (Read-Host "Ваш вибір").Trim()
    $BrowserMode = if ($br -match '^(b|и)$') { 'Basic' } else { 'None' }
}

if ($BrowserMode -eq 'Basic') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо політики браузерів"

    $edge = "HKLM:\SOFTWARE\Policies\Microsoft\Edge"
    foreach ($n in @('MetricsReportingEnabled', 'PersonalizationReportingEnabled', 'UserFeedbackAllowed', 'SendSiteInfoToImproveServices',
                     'SpotlightExperiencesAndRecommendationsEnabled', 'ShowRecommendationsEnabled', 'EdgeShoppingAssistantEnabled',
                     'HubsSidebarEnabled', 'Microsoft365CopilotChatIconEnabled', 'EdgeFollowEnabled', 'ShowMicrosoftRewards',
                     'StartupBoostEnabled', 'BackgroundModeEnabled')) {
        Set-Reg $edge $n 0
    }
    Set-Reg $edge "DiagnosticData" 0

    $chrome = "HKLM:\SOFTWARE\Policies\Google\Chrome"
    foreach ($n in @('MetricsReportingEnabled', 'UserFeedbackAllowed', 'UrlKeyedAnonymizedDataCollectionEnabled', 'SafeBrowsingExtendedReportingEnabled',
                     'PromotionalTabsEnabled', 'ShoppingListEnabled', 'BackgroundModeEnabled')) {
        Set-Reg $chrome $n 0
    }
    Set-Reg $chrome "HighEfficiencyModeEnabled" 1

    Write-Host "Політики набувають чинності після перезапуску браузера. Перевірити: edge://policy і chrome://policy"
}

Set-UiSection 'РИЗИКОВАНО: вимкнення VBS / Ізоляції ядра'
####### РИЗИКОВАНО: вимкнення VBS / Ізоляції ядра (опціонально) ###########
# Дає кілька відсотків FPS в іграх, але послаблює захист ядра від експлойтів і шкідливих драйверів.
# Hyper-V, WSL2 і Docker не вимикаються. Повернення: Undo.ps1 або Параметри Windows -> Безпека -> Ізоляція ядра.
# Режим: 'Ask' - запитати; 'Off' - вимкнути VBS і цілісність пам'яті; 'None' - пропустити.
$VbsMode = Get-ProfileValue 'VbsMode' 'Ask'

if ($VbsMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Red "Ризиковано: вимкнення VBS / Ізоляції ядра (цілісність пам'яті)."
    Write-Host "  Плюс: трохи більше FPS і менше навантаження на CPU. Мінус: слабший захист від експлойтів на рівні ядра."
    $vb = (Read-Host "Вимкнути? (y/n)").Trim()
    $VbsMode = if ($vb -match '^(y|т|д)') { 'Off' } else { 'None' }
}

if ($VbsMode -eq 'Off') {
    $dg = Get-CimInstance -ClassName Win32_DeviceGuard -Namespace root\Microsoft\Windows\DeviceGuard -ErrorAction SilentlyContinue
    if ($dg -and $dg.VirtualizationBasedSecurityStatus -eq 0) {
        Write-Host "VBS уже вимкнено."
    } else {
        Write-Host -ForegroundColor DarkMagenta "Вимикаємо VBS та цілісність пам'яті"
        Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard" "EnableVirtualizationBasedSecurity" 0
        Set-Reg "HKLM:\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity" "Enabled" 0
        Write-Host "Зміна діє після перезавантаження. Якщо VBS ввімкнено політикою організації або UEFI, Windows може увімкнути його знову."
    }
}

Set-UiSection 'Microsoft Defender: менше навантаження або вимкнення'
####### Microsoft Defender: менше навантаження або вимкнення (опціонально) ###########
# Режим: 'Ask' - запитати; 'Light' - зменшити навантаження (захист лишається); 'Off' - вимкнути захист у реальному часі; 'None' - пропустити.
$DefenderMode = Get-ProfileValue 'DefenderMode' 'Ask'

# Режим Light: чи додавати знайдені теки ігор (Steam, Epic, GOG) у виключення Defender. 'Ask' - запитати; 'Yes'; 'No'.
$DefenderGamesMode = Get-ProfileValue 'DefenderGamesMode' 'Ask'

# Для режиму Light: папки й процеси, які Defender не скануватиме (наприклад, ігри, збірки проєктів).
# Приклад: $DefenderExcludePaths = @('D:\Games', 'C:\Dev'); $DefenderExcludeProcesses = @('cs2.exe', 'TslGame.exe')
# Виключення знижують безпеку: додавайте лише те, чому довіряєте.
$DefenderExcludePaths = @()
$DefenderExcludeProcesses = @()

if ($DefenderMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Microsoft Defender (антивірус Windows)."
    Write-Host "  l - зменшити навантаження (рекомендовано): сканування з низьким пріоритетом і лише в простої, захист лишається"
    Write-Host "  o - ВИМКНУТИ захист у реальному часі (ПК стає вразливим; потрібен вимкнений «Захист від підробки»)"
    Write-Host "  n або Enter - пропустити"
    $d = (Read-Host "Ваш вибір").Trim()
    $DefenderMode = switch -Regex ($d) {
        '^(l|д)$' { 'Light' }
        '^(o|щ)$' { 'Off' }
        default   { 'None' }
    }
    if ($DefenderMode -eq 'Off') {
        Write-Warning "Без антивіруса ПК вразливий до вірусів і шифрувальників. Робіть це лише якщо розумієте ризик (або ставите інший антивірус)."
        $c = (Read-Host "Точно вимкнути Defender? (y/n)").Trim()
        if ($c -notmatch '^(y|т|д)') { $DefenderMode = 'None' }
    }
}

# Чи доступний Defender і чи ввімкнено «Захист від підробки» (Tamper Protection), який блокує зміну налаштувань зі скрипта
function Get-DefenderState {
    try { return Get-MpComputerStatus -ErrorAction Stop } catch { return $null }
}

if ($DefenderMode -in 'Light', 'Off') {
    $mp = Get-DefenderState
    if (-not $mp) {
        Write-Warning "Defender недоступний (службу вимкнено або встановлено сторонній антивірус). Розділ пропускаємо."
        $DefenderMode = 'None'
    }
}

if ($DefenderMode -eq 'Light') {
    Write-Host -ForegroundColor DarkMagenta "Зменшуємо навантаження Defender"
    try {
        # Сканування: нижчий пріоритет, ліміт CPU 20% (за замовчуванням 50%), лише коли ПК простоює
        Add-Undo 'Set-MpPreference -ScanAvgCPULoadFactor 50 -EnableLowCpuPriority $false -ScanOnlyIfIdleEnabled $true -DisableCatchupFullScan $false -DisableCatchupQuickScan $false -ScanScheduleDay 0 -DisableScanningNetworkFiles $false -DisableArchiveScanning $false -ErrorAction SilentlyContinue'
        Set-MpPreference -EnableLowCpuPriority $true -ErrorAction Stop
        Set-MpPreference -ScanAvgCPULoadFactor 20 -ErrorAction Stop
        Set-MpPreference -ScanOnlyIfIdleEnabled $true -ErrorAction Stop
        # Планове сканування й «наздоганяючі» скани після простою вимкнено (лишаються постійний захист і ручний запуск)
        Set-MpPreference -DisableCatchupFullScan $true -DisableCatchupQuickScan $true -ErrorAction Stop
        Set-MpPreference -ScanScheduleDay 8 -ErrorAction Stop   # 8 = ніколи (планове повне сканування)
        # Не сканувати мережеві файли й архіви (менше навантаження на диск і CPU)
        Set-MpPreference -DisableScanningNetworkFiles $true -DisableArchiveScanning $true -ErrorAction Stop
        Write-Host "Параметри сканування знижено: низький пріоритет, ліміт CPU 20%, лише в простої, без планового повного сканування."
    } catch {
        Write-Warning "Не вдалося змінити частину параметрів Defender (ймовірно, увімкнено «Захист від підробки»): $($_.Exception.Message)"
    }

    foreach ($p in $DefenderExcludePaths)     { if ($p) { try { Add-MpPreference -ExclusionPath $p -ErrorAction Stop; Write-Host "Виключення (папка): $p" } catch { Write-Warning "Не вдалося додати виключення '$p': $($_.Exception.Message)" } } }
    foreach ($p in $DefenderExcludeProcesses) { if ($p) { try { Add-MpPreference -ExclusionProcess $p -ErrorAction Stop; Write-Host "Виключення (процес): $p" } catch { Write-Warning "Не вдалося додати виключення '$p': $($_.Exception.Message)" } } }

    # Автоматичні виключення для тек з іграми (знижують навантаження під час гри; ці теки не скануватимуться)
    if ($DefenderGamesMode -ne 'No') {
        $gameDirs = @(Get-GameLibraryPaths)
        if ($gameDirs.Count -gt 0) {
            Write-Host "Знайдено теки ігор:"
            $gameDirs | ForEach-Object { Write-Host "  $_" }
            $addGames = ($DefenderGamesMode -eq 'Yes')
            if ($DefenderGamesMode -eq 'Ask') {
                $ge = (Read-Host "Додати їх у виключення Defender? Це знижує навантаження в іграх, але теки не скануватимуться. (y/n)").Trim()
                $addGames = ($ge -match '^(y|т|д)')
            }
            if ($addGames) {
                $already = @((Get-MpPreference -ErrorAction SilentlyContinue).ExclusionPath)
                foreach ($g in $gameDirs) {
                    if ($already -contains $g) { continue }
                    try {
                        Add-Undo "Remove-MpPreference -ExclusionPath '$($g.Replace("'", "''"))' -ErrorAction SilentlyContinue"
                        Add-MpPreference -ExclusionPath $g -ErrorAction Stop
                        Write-Host "Виключення (гра): $g"
                    } catch {
                        Write-Warning "Не вдалося додати виключення '$g': $($_.Exception.Message)"
                    }
                }
            }
        } else {
            Write-Host "Теки ігор Steam/Epic/GOG не знайдено."
        }
    }

    Write-Host "Щоб повернути стандартні значення: Set-MpPreference -ScanAvgCPULoadFactor 50 -EnableLowCpuPriority `$false -ScanOnlyIfIdleEnabled `$true -DisableCatchupFullScan `$false -DisableCatchupQuickScan `$false -ScanScheduleDay 0 -DisableScanningNetworkFiles `$false -DisableArchiveScanning `$false"
}

if ($DefenderMode -eq 'Off') {
    Write-Host -ForegroundColor DarkMagenta "Вимикаємо захист Defender у реальному часі"

    if ($mp.IsTamperProtected) {
        Write-Warning "Увімкнено «Захист від підробки» (Tamper Protection): Windows ігноруватиме зміни зі скрипта."
        Write-Host "  Вимкніть його вручну: Безпека Windows -> Захист від вірусів і загроз -> Керування параметрами -> Захист від підробки -> Вимк."
        Write-Host "  Потім запустіть скрипт ще раз і виберіть цей режим."
    }

    # Скрипт для повернення захисту: C:\Support\Scripts\Defender-Restore.ps1
    $restore = @'
# Повертає захист Microsoft Defender. Запускати від імені адміністратора.
$rt = "HKLM:\SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection"
if (Test-Path $rt) { Remove-Item $rt -Recurse -Force -ErrorAction SilentlyContinue }
Remove-ItemProperty "HKLM:\SOFTWARE\Policies\Microsoft\Windows Defender" -Name DisableAntiSpyware -ErrorAction SilentlyContinue
Set-MpPreference -DisableRealtimeMonitoring $false -DisableBehaviorMonitoring $false -DisableIOAVProtection $false -DisableScriptScanning $false -DisableBlockAtFirstSeen $false -ErrorAction SilentlyContinue
Write-Host "Захист Defender повернено. Увімкніть «Захист від підробки» у Безпеці Windows."
'@
    Set-Content -Path "C:\Support\Scripts\Defender-Restore.ps1" -Value $restore -Encoding UTF8
    Add-Undo "& 'C:\Support\Scripts\Defender-Restore.ps1'"
    Write-Host "Скрипт для повернення захисту збережено: C:\Support\Scripts\Defender-Restore.ps1"

    # Політики (працюють, коли Tamper Protection вимкнено)
    $wd = "HKLM:\SOFTWARE\Policies\Microsoft\Windows Defender"
    $rtp = "$wd\Real-Time Protection"
    Set-Reg $wd "DisableAntiSpyware" 1
    Set-Reg $rtp "DisableRealtimeMonitoring" 1
    Set-Reg $rtp "DisableBehaviorMonitoring" 1
    Set-Reg $rtp "DisableIOAVProtection" 1
    Set-Reg $rtp "DisableOnAccessProtection" 1
    Set-Reg $rtp "DisableScriptScanning" 1

    # Пряма зміна налаштувань
    try {
        Set-MpPreference -DisableRealtimeMonitoring $true -DisableBehaviorMonitoring $true -DisableIOAVProtection $true -DisableScriptScanning $true -DisableBlockAtFirstSeen $true -ErrorAction Stop
    } catch {
        Write-Warning "Не вдалося вимкнути захист через Set-MpPreference: $($_.Exception.Message)"
    }

    # Планове сканування й фонові завдання Defender
    foreach ($t in @('Windows Defender Cache Maintenance', 'Windows Defender Cleanup', 'Windows Defender Scheduled Scan', 'Windows Defender Verification')) {
        Disable-TelemetryTask -Path '\Microsoft\Windows\Windows Defender\' -Name $t
    }

    Start-Sleep -Seconds 2
    $after = Get-DefenderState
    if ($after -and -not $after.RealTimeProtectionEnabled) {
        Write-Host -ForegroundColor Yellow "Захист у реальному часі вимкнено. Windows може сам увімкнути його знову після оновлень; для повернення запустіть C:\Support\Scripts\Defender-Restore.ps1."
    } else {
        Write-Warning "Захист у реальному часі все ще активний (Tamper Protection). Після ручного вимкнення Tamper Protection запустіть скрипт ще раз."
    }
}

Set-UiSection 'Windows Update: режим оновлень'
####### Windows Update: режим оновлень (опціонально) ###########
# Режим: 'Ask' - запитати; 'Security' - рекомендований: оновлення функцій відкладаються на 365 днів, виправлення безпеки на 4 дні
#        (менше «сюрпризів» після великих оновлень, захист не страждає); 'Default' - стандартна поведінка Windows (скасувати відкладення);
#        'None' - не чіпати. Повністю вимикати оновлення скрипт не вміє навмисно: це ризик для безпеки.
# Параметри записуються в політику HKLM\...\WindowsUpdate (потрапляють до журналу відкату).
$UpdateMode = Get-ProfileValue 'UpdateMode' 'Ask'

if ($UpdateMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Оновлення Windows."
    Write-Host "  s - Security: оновлення функцій відкласти на 365 днів, виправлення безпеки - на 4 дні (рекомендовано)"
    Write-Host "  d - Default: стандартна поведінка Windows (прибрати відкладення)"
    Write-Host "  n або Enter - не змінювати"
    $um = (Read-Host "Ваш вибір").Trim()
    $UpdateMode = switch -Regex ($um) { '^(s|і|ы)$' { 'Security' } '^(d|в)$' { 'Default' } default { 'None' } }
}

if ($UpdateMode -in 'Security', 'Default') {
    Write-Host -ForegroundColor DarkMagenta "Налаштовуємо оновлення Windows ($UpdateMode)"
    $wuPol = "HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate"
    if ($UpdateMode -eq 'Security') {
        Set-Reg $wuPol "DeferFeatureUpdates" 1
        Set-Reg $wuPol "DeferFeatureUpdatesPeriodInDays" 365
        Set-Reg $wuPol "DeferQualityUpdates" 1
        Set-Reg $wuPol "DeferQualityUpdatesPeriodInDays" 4
        Write-Host "Оновлення функцій відкладено на 365 днів, виправлення безпеки - на 4 дні."
    } else {
        Set-Reg $wuPol "DeferFeatureUpdates" 0
        Set-Reg $wuPol "DeferFeatureUpdatesPeriodInDays" 0
        Set-Reg $wuPol "DeferQualityUpdates" 0
        Set-Reg $wuPol "DeferQualityUpdatesPeriodInDays" 0
        Write-Host "Відкладення оновлень скасовано."
    }
}

Set-UiSection 'Компоненти Windows: Sandbox, WSL, Hyper-V'
####### Компоненти Windows: Sandbox, WSL, Hyper-V (опціонально) ###########
# Режим: 'Ask' - запитати; 'Sandbox' - Windows Sandbox (одноразове ізольоване середовище); 'Wsl' - підсистема Windows для Linux
#        (WSL 2 + платформа віртуальних машин); 'Hyperv' - Hyper-V; 'All' - усе перелічене; 'None' - пропустити.
# Sandbox і Hyper-V потребують Windows Pro/Enterprise/Education та віртуалізації в BIOS/UEFI. Зміни діють після перезавантаження.
# Hyper-V вмикає гіпервізор під Windows: у частині ігор з античітом і в старих емуляторах це може заважати (у ПК для ігор краще не вмикати).
$ComponentsMode = Get-ProfileValue 'ComponentsMode' 'Ask'

if ($ComponentsMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Компоненти Windows."
    Write-Host "  s - Windows Sandbox (потрібна редакція Pro і вище)"
    Write-Host "  w - WSL 2 (Linux у Windows; дистрибутив потім: wsl --install -d Ubuntu)"
    Write-Host "  h - Hyper-V (Pro і вище; може заважати деяким іграм з античітом)"
    Write-Host "  a - усе перелічене"
    Write-Host "  n або Enter - пропустити"
    $cm = (Read-Host "Ваш вибір").Trim()
    $ComponentsMode = switch -Regex ($cm) {
        '^(s|і|ы)$' { 'Sandbox' } '^(w|ц)$' { 'Wsl' } '^(h|р)$' { 'Hyperv' } '^(a|ф)$' { 'All' } default { 'None' }
    }
}

# Вмикає один компонент Windows; true - якщо потрібне перезавантаження
function Enable-WinFeature {
    param([string]$Feature, [string]$Title)
    $f = Get-WindowsOptionalFeature -Online -FeatureName $Feature -ErrorAction SilentlyContinue
    if (-not $f) { Write-Warning "${Title}: компонент $Feature недоступний у цій редакції Windows."; return $false }
    if ($f.State -eq 'Enabled') { Write-Host "${Title}: уже ввімкнено."; return $false }
    try {
        Enable-WindowsOptionalFeature -Online -FeatureName $Feature -All -NoRestart -ErrorAction Stop | Out-Null
        Add-Undo "Disable-WindowsOptionalFeature -Online -FeatureName $Feature -NoRestart"
        Write-Host "${Title}: ввімкнено, потрібне перезавантаження."
        return $true
    } catch {
        Write-Warning "${Title}: не вдалося ввімкнути: $($_.Exception.Message)"
        return $false
    }
}

if ($ComponentsMode -ne 'None') {
    Write-Host -ForegroundColor DarkMagenta "Вмикаємо компоненти Windows ($ComponentsMode)"
    $osSku = (Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue).OperatingSystemSKU
    $isHomeEdition = $osSku -in 98, 99, 100, 101
    $cs = Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue
    $cpu = Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $cs.HypervisorPresent -and $cpu -and $cpu.VirtualizationFirmwareEnabled -eq $false) {
        Write-Warning "Віртуалізація вимкнена в BIOS/UEFI (Intel VT-x / AMD SVM). Увімкніть її, інакше WSL 2, Sandbox і Hyper-V не запустяться."
    }
    $needReboot = $false
    if ($ComponentsMode -in 'Wsl', 'All') {
        $r1 = Enable-WinFeature 'Microsoft-Windows-Subsystem-Linux' 'WSL'
        $r2 = Enable-WinFeature 'VirtualMachinePlatform' 'Платформа віртуальних машин (WSL 2)'
        $needReboot = $needReboot -or $r1 -or $r2
        Write-Host "Після перезавантаження встановіть дистрибутив: wsl --install -d Ubuntu"
    }
    if ($ComponentsMode -in 'Sandbox', 'All') {
        if ($isHomeEdition) { Write-Warning "Windows Sandbox недоступний у редакції Home. Пропускаємо." }
        else { $needReboot = (Enable-WinFeature 'Containers-DisposableClientVM' 'Windows Sandbox') -or $needReboot }
    }
    if ($ComponentsMode -in 'Hyperv', 'All') {
        if ($isHomeEdition) { Write-Warning "Hyper-V недоступний у редакції Home. Пропускаємо." }
        else { $needReboot = (Enable-WinFeature 'Microsoft-Hyper-V-All' 'Hyper-V') -or $needReboot }
    }
    if ($needReboot) { Write-Host -ForegroundColor Yellow "Зміни компонентів Windows застосуються після перезавантаження." }
}

Set-UiSection 'Оновлення встановлених програм через winget'
####### Оновлення встановлених програм через winget (опціонально) ###########
# Режим: 'Ask' - запитати; 'All' - оновити всі програми, для яких є нова версія (тихо); 'None' - пропустити.
$UpgradeMode = Get-ProfileValue 'UpgradeMode' 'Ask'

if ($UpgradeMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Оновлення встановлених програм (winget)."
    if (Get-Command winget.exe -ErrorAction SilentlyContinue) {
        Write-Host "  Доступні оновлення:"
        winget upgrade --source winget | Out-Host
    }
    $ug = (Read-Host "Оновити всі програми зараз? (y/n)").Trim()
    $UpgradeMode = if ($ug -match '^(y|т|д)') { 'All' } else { 'None' }
}

if ($UpgradeMode -eq 'All') {
    if (-not (Get-Command winget.exe -ErrorAction SilentlyContinue)) {
        Write-Warning "winget не знайдено: оновлення програм пропущено."
    } else {
        Write-Host -ForegroundColor DarkMagenta "Оновлюємо програми через winget"
        winget upgrade --all --source winget --silent --accept-package-agreements --accept-source-agreements --disable-interactivity | Out-Host
        if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne -1978335189) {
            Write-Warning "winget upgrade завершився з кодом ${LASTEXITCODE}: частину програм могло не бути оновлено (запущені програми, потрібні права користувача)."
        }
    }
}

Set-UiSection 'Виправлення: скидання Windows Update і мережі'
####### Виправлення: скидання Windows Update і мережі (опціонально) ###########
# Режим: 'Ask' - запитати; 'Update' - скинути кеш Windows Update (папки SoftwareDistribution і catroot2 перейменовуються в .bak-<дата>);
#        'Network' - скинути Winsock, очистити кеш DNS і ARP; 'Both' - обидва пункти; 'None' - пропустити.
# Застосовувати, лише коли є проблеми (оновлення «зависають» або не встановлюються, пропав інтернет). Скидання Winsock може вимагати
# перевстановлення деяких VPN, і діє після перезавантаження. Налаштування TCP (розділ «Мережа») не скидаються.
$FixesMode = Get-ProfileValue 'FixesMode' 'Ask'

if ($FixesMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Виправлення проблем."
    Write-Host "  u - скинути кеш Windows Update (якщо оновлення не встановлюються)"
    Write-Host "  w - скинути мережу: Winsock, кеш DNS і ARP (якщо пропав інтернет; деякі VPN доведеться перевстановити)"
    Write-Host "  b - обидва пункти"
    Write-Host "  n або Enter - пропустити"
    $fx = (Read-Host "Ваш вибір").Trim()
    $FixesMode = switch -Regex ($fx) { '^(u|г)$' { 'Update' } '^(w|ц)$' { 'Network' } '^(b|и)$' { 'Both' } default { 'None' } }
}

if ($FixesMode -in 'Update', 'Both') {
    Write-Host -ForegroundColor DarkMagenta "Скидаємо кеш Windows Update"
    $fixStamp = Get-Date -Format 'yyyyMMdd-HHmm'
    foreach ($svc in 'wuauserv', 'bits', 'cryptsvc', 'msiserver') { Stop-Service -Name $svc -Force -ErrorAction SilentlyContinue }
    foreach ($dir in "$env:SystemRoot\SoftwareDistribution", "$env:SystemRoot\System32\catroot2") {
        if (Test-Path $dir) {
            $bak = "$(Split-Path $dir -Leaf).bak-$fixStamp"
            try {
                Rename-Item -Path $dir -NewName $bak -ErrorAction Stop
                Write-Host "  $dir -> $bak (стару копію можна видалити пізніше)"
            } catch {
                Write-Warning "Не вдалося перейменувати ${dir}: $($_.Exception.Message)"
            }
        }
    }
    foreach ($svc in 'cryptsvc', 'bits', 'wuauserv') { Start-Service -Name $svc -ErrorAction SilentlyContinue }
    Write-Host "Кеш Windows Update скинуто. Перевірте оновлення: Параметри -> Windows Update."
}

if ($FixesMode -in 'Network', 'Both') {
    Write-Host -ForegroundColor DarkMagenta "Скидаємо мережу (Winsock, DNS, ARP)"
    netsh winsock reset | Out-Host
    ipconfig /flushdns | Out-Host
    netsh interface ip delete arpcache | Out-Host
    Write-Host "Мережу скинуто. Зміни діють після перезавантаження."
}

Set-UiSection 'Додаткові налаштування зручності'
####### Додаткові налаштування зручності (опціонально) ###########
# Режим: 'Ask' - запитати; 'Basic' - вимкнути запити залипання клавіш (5 разів Shift і т.п.), показувати в Alt+Tab лише вікна
#        (без вкладок Edge), вимкнути Storage Sense (автоочищення), вимкнути ШІ-функції Блокнота й Paint; 'None' - пропустити.
$MiscMode = Get-ProfileValue 'MiscMode' 'Ask'

if ($MiscMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Додаткові налаштування зручності."
    Write-Host "  b - базові: без вікна залипання клавіш, Alt+Tab лише з вікнами, без Storage Sense, без ШІ в Блокноті й Paint"
    Write-Host "  n або Enter - пропустити"
    $ms = (Read-Host "Ваш вибір").Trim()
    $MiscMode = if ($ms -match '^(b|и)$') { 'Basic' } else { 'None' }
}

if ($MiscMode -eq 'Basic') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо додаткові налаштування"
    # Скорочення залипання клавіш, фільтрації вводу й перемикання клавіш більше не викликають вікно (особливо дошкуляє в іграх)
    Set-Reg "HKCU:\Control Panel\Accessibility\StickyKeys" "Flags" "506" "String"
    Set-Reg "HKCU:\Control Panel\Accessibility\Keyboard Response" "Flags" "122" "String"
    Set-Reg "HKCU:\Control Panel\Accessibility\ToggleKeys" "Flags" "58" "String"
    # Alt+Tab: лише відкриті вікна, без вкладок Edge (3 = вікна; 0 = усі вкладки)
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced" "MultiTaskingAltTabFilter" 3
    # Storage Sense: автоматичне очищення диска вимкнено (чищення робить цей скрипт за вашою командою)
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy" "01" 0
    # ШІ-функції у вбудованих програмах (політики; на старих збірках Windows ігноруються)
    Set-Reg "HKLM:\SOFTWARE\Policies\WindowsNotepad" "DisableAIFeatures" 1
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Paint" "DisableCocreator" 1
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Paint" "DisableGenerativeFill" 1
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Paint" "DisableImageCreator" 1
    Write-Host "Готово. Зміни для поточного користувача набудуть чинності після повторного входу в систему."
}

Set-UiSection 'Windows 11: ШІ, віджети, реклама'
####### Windows 11 (опціонально) ###########
# Режим: 'Ask' - запитати; 'Basic' - вимкнути Copilot, Recall, аналіз даних ШІ, віджети й чат на панелі завдань, пропозиції в «Пуску»;
#        'None' - пропустити. Усе записується в журнал відкату. На Windows 10 розділ пропускається (там цих функцій немає).
$Win11Mode = Get-ProfileValue 'Win11Mode' 'Ask'

if (-not $isWin11) {
    if ($Win11Mode -ne 'None') { Write-Host "Windows 11 не виявлено: розділ пропущено." }
    $Win11Mode = 'None'
}
elseif ($Win11Mode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Windows 11: ШІ, віджети, реклама."
    Write-Host "  b - вимкнути Copilot, Recall, віджети, чат на панелі завдань, рекламні пропозиції"
    Write-Host "  n або Enter - пропустити"
    $w11 = (Read-Host "Ваш вибір").Trim()
    $Win11Mode = if ($w11 -match '^(b|и)$') { 'Basic' } else { 'None' }
}

if ($Win11Mode -eq 'Basic') {
    Write-Host -ForegroundColor DarkMagenta "Застосовуємо налаштування Windows 11"
    # Copilot і Recall (політики; на збірках без цих функцій значення ігноруються). Видалення застосунку Copilot потребує свіжого оновлення Windows.
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot" "TurnOffWindowsCopilot" 1
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI" "AllowRecallEnablement" 0
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI" "DisableAIDataAnalysis" 1
    Set-Reg "HKCU:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI" "DisableAIDataAnalysis" 1
    # Віджети (новини й інтереси) і чат на панелі завдань
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Dsh" "AllowNewsAndInterests" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced" "TaskbarDa" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced" "TaskbarMn" 0
    # Пошукові ілюстрації й рекламні пропозиції
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\SearchSettings" "IsDynamicSearchBoxEnabled" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager" "SubscribedContent-338388Enabled" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager" "SubscribedContent-338389Enabled" 0
    Set-Reg "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager" "SystemPaneSuggestionsEnabled" 0
    Set-Reg "HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent" "DisableWindowsConsumerFeatures" 1
    Write-Host "Готово. Зміни для поточного користувача набудуть чинності після повторного входу в систему."
}

Set-UiSection 'Очищення системи від сміття'
####### Очищення системи від сміття (опціонально) ###########
# Режим: 'Ask' - запитати; 'Safe' - безпечне очищення (кеші, тимчасові файли, кошик);
# 'Deep' - Safe + глибоке (стара Windows.old, кеш компонентів WinSxS, журнали подій); 'None' - пропустити.
# Документи, фото, програми, паролі й cookies браузерів не видаляються.
$CleanupMode = Get-ProfileValue 'CleanupMode' 'Ask'

if ($CleanupMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Очищення системи від сміття."
    Write-Host "  s - безпечне: тимчасові файли, кеш Windows Update, мініатюр, шейдерів, браузерів (без cookies і паролів), дампи, кошик"
    Write-Host "  d - безпечне + глибоке: Windows.old (після цього неможливо відкотити версію Windows), очищення WinSxS (оновлення більше не вдасться видалити), журнали подій"
    Write-Host "  n або Enter - пропустити"
    $cl = (Read-Host "Ваш вибір").Trim()
    $CleanupMode = switch -Regex ($cl) {
        '^(s|і|ы)$' { 'Safe' }
        '^(d|в)$'   { 'Deep' }
        default     { 'None' }
    }
    if ($CleanupMode -eq 'Deep') {
        $cc = (Read-Host "Глибоке очищення незворотне. Продовжити? (y/n)").Trim()
        if ($cc -notmatch '^(y|т|д)') { $CleanupMode = 'Safe' }
    }
}

# Видаляє вміст за шляхом (підтримує маски). Файли в роботі та недоступні елементи пропускаються.
function Remove-Junk {
    param([string]$Path)
    Get-ChildItem -Path $Path -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
}

if ($CleanupMode -in 'Safe', 'Deep') {
    Write-Host -ForegroundColor DarkMagenta "Очищаємо систему ($CleanupMode)"
    $freeBefore = (Get-PSDrive -Name $env:SystemDrive.TrimEnd(':')).Free

    # Тимчасові файли (користувач і система)
    Remove-Junk "$env:TEMP\*"
    Remove-Junk "$env:SystemRoot\Temp\*"
    Remove-Junk "$env:LOCALAPPDATA\Temp\*"

    # Кеш завантажених оновлень Windows Update і Delivery Optimization. Служби зупиняємо й повертаємо в попередній стан.
    $svcWasRunning = @()
    foreach ($s in @('wuauserv', 'bits', 'dosvc')) {
        $svc = Get-Service -Name $s -ErrorAction SilentlyContinue
        if ($svc -and $svc.Status -eq 'Running') {
            $svcWasRunning += $s
            Stop-Service $s -Force -WarningAction SilentlyContinue -ErrorAction SilentlyContinue
        }
    }
    Remove-Junk "$env:SystemRoot\SoftwareDistribution\Download\*"
    Remove-Junk "$env:SystemRoot\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache\*"
    foreach ($s in $svcWasRunning) { Start-Service $s -ErrorAction SilentlyContinue }

    # Мініатюри, кеш іконок, кеш шейдерів DirectX/NVIDIA/AMD, кеш інтернету
    Remove-Junk "$env:LOCALAPPDATA\Microsoft\Windows\Explorer\thumbcache_*.db"
    Remove-Junk "$env:LOCALAPPDATA\Microsoft\Windows\Explorer\iconcache_*.db"
    Remove-Junk "$env:LOCALAPPDATA\D3DSCache\*"
    Remove-Junk "$env:LOCALAPPDATA\NVIDIA\DXCache\*"
    Remove-Junk "$env:LOCALAPPDATA\NVIDIA\GLCache\*"
    Remove-Junk "$env:LOCALAPPDATA\AMD\DxCache\*"
    Remove-Junk "$env:LOCALAPPDATA\Microsoft\Windows\INetCache\*"

    # Дампи пам'яті, звіти про збої, мінідампи
    Remove-Junk "$env:SystemRoot\Minidump\*"
    Remove-Junk "$env:SystemRoot\LiveKernelReports\*"
    Remove-Junk "$env:ProgramData\Microsoft\Windows\WER\ReportQueue\*"
    Remove-Junk "$env:ProgramData\Microsoft\Windows\WER\ReportArchive\*"
    Remove-Junk "$env:LOCALAPPDATA\CrashDumps\*"
    if (Test-Path "$env:SystemRoot\MEMORY.DMP") { Remove-Item "$env:SystemRoot\MEMORY.DMP" -Force -ErrorAction SilentlyContinue }

    # Кеш браузерів (лише кеш: історія, паролі й cookies не чіпаються). Відкриті браузери краще закрити.
    $browserCaches = @(
        "$env:LOCALAPPDATA\Google\Chrome\User Data\*\Cache\*",
        "$env:LOCALAPPDATA\Google\Chrome\User Data\*\Code Cache\*",
        "$env:LOCALAPPDATA\Google\Chrome\User Data\*\GPUCache\*",
        "$env:LOCALAPPDATA\Microsoft\Edge\User Data\*\Cache\*",
        "$env:LOCALAPPDATA\Microsoft\Edge\User Data\*\Code Cache\*",
        "$env:LOCALAPPDATA\Microsoft\Edge\User Data\*\GPUCache\*",
        "$env:LOCALAPPDATA\BraveSoftware\Brave-Browser\User Data\*\Cache\*",
        "$env:LOCALAPPDATA\Mozilla\Firefox\Profiles\*\cache2\*"
    )
    foreach ($bc in $browserCaches) { Remove-Junk $bc }

    # Кошик і кеш DNS
    Clear-RecycleBin -Force -ErrorAction SilentlyContinue
    ipconfig /flushdns | Out-Null

    if ($CleanupMode -eq 'Deep') {
        Write-Host -ForegroundColor DarkMagenta "Глибоке очищення"

        # Стара Windows.old, тимчасові файли встановлення, кеш оновлень: через вбудоване очищення диска (cleanmgr, профіль 99)
        $vc = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VolumeCaches"
        foreach ($n in @('Previous Installations', 'Temporary Setup Files', 'Update Cleanup', 'Windows Upgrade Log Files',
                         'Windows Error Reporting Files', 'Device Driver Packages', 'Downloaded Program Files', 'Delivery Optimization Files')) {
            if (Test-Path "$vc\$n") { Set-ItemProperty -Path "$vc\$n" -Name StateFlags0099 -Value 2 -Type DWord -ErrorAction SilentlyContinue }
        }
        Start-Process -FilePath "$env:SystemRoot\System32\cleanmgr.exe" -ArgumentList '/sagerun:99' -Wait -ErrorAction SilentlyContinue

        # Запасний варіант видалення Windows.old, якщо cleanmgr його не прибрав
        if (Test-Path "$env:SystemDrive\Windows.old") {
            takeown /F "$env:SystemDrive\Windows.old" /R /A /D Y 2>&1 | Out-Null
            icacls "$env:SystemDrive\Windows.old" /grant "*S-1-5-32-544:F" /T /C /Q 2>&1 | Out-Null
            Remove-Item "$env:SystemDrive\Windows.old" -Recurse -Force -ErrorAction SilentlyContinue
        }

        # Кеш компонентів WinSxS: старі версії оновлень. /ResetBase робить поточні оновлення невидалюваними.
        Write-Host "Очищаємо WinSxS (може тривати кілька хвилин)..."
        Dism.exe /Online /Cleanup-Image /StartComponentCleanup /ResetBase | Out-Null

        # Журнали подій Windows
        Get-WinEvent -ListLog * -ErrorAction SilentlyContinue | Where-Object { $_.RecordCount -gt 0 } | ForEach-Object {
            wevtutil.exe cl $_.LogName 2>$null
        }
    }

    $freeAfter = (Get-PSDrive -Name $env:SystemDrive.TrimEnd(':')).Free
    $freedMb = [math]::Round(($freeAfter - $freeBefore) / 1MB)
    Write-Host -ForegroundColor Yellow "Очищення завершено. Звільнено приблизно: $freedMb МБ (вільно зараз: $([math]::Round($freeAfter / 1GB, 1)) ГБ)."
}

Set-UiSection 'Звіт про налаштування BIOS/UEFI'
####### Звіт про налаштування BIOS/UEFI (лише читання, нічого не змінює) ###########
# Показує, що варто перевірити в BIOS: XMP/EXPO, канали пам'яті, віртуалізація, TPM, Secure Boot, BitLocker, вік BIOS.
# Режим: 'Ask' - запитати; 'Show' - показати; 'None' - пропустити.
$BiosReportMode = Get-ProfileValue 'BiosReportMode' 'Ask'

if ($BiosReportMode -eq 'Ask') {
    $bq = (Read-Host "Показати звіт про налаштування BIOS/UEFI (XMP, TPM, Secure Boot, BitLocker; лише перегляд)? (y/n)").Trim()
    $BiosReportMode = if ($bq -match '^(y|т|д)') { 'Show' } else { 'None' }
}

if ($BiosReportMode -eq 'Show') {
    Write-Host -ForegroundColor DarkMagenta "Звіт про BIOS/UEFI"
    $biosRows = [System.Collections.Generic.List[object]]::new()
    function Add-BiosRow { param([string]$Item, [string]$Value, [string]$Status = 'OK') $biosRows.Add([pscustomobject]@{ Параметр = $Item; Значення = $Value; Стан = $Status }) }

    $biosChassis = @((Get-CimInstance Win32_SystemEnclosure -ErrorAction SilentlyContinue).ChassisTypes)
    $isLaptopBios = (@($biosChassis | Where-Object { $_ -in 8, 9, 10, 14, 30, 31, 32 }).Count -gt 0) -or [bool](Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue)

    # Пам'ять: тип, частота, канали
    $mods = @(Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue)
    if ($mods.Count -gt 0) {
        $typeMap = @{ 20 = 'DDR'; 21 = 'DDR2'; 24 = 'DDR3'; 26 = 'DDR4'; 34 = 'DDR5' }
        $ramType = if ($typeMap.ContainsKey([int]$mods[0].SMBIOSMemoryType)) { $typeMap[[int]$mods[0].SMBIOSMemoryType] } else { 'невідомо' }
        $rated = ($mods | Measure-Object -Property Speed -Maximum).Maximum
        $conf = ($mods | Measure-Object -Property ConfiguredClockSpeed -Minimum).Minimum
        $slots = (Get-CimInstance Win32_PhysicalMemoryArray -ErrorAction SilentlyContinue | Measure-Object -Property MemoryDevices -Sum).Sum
        Add-BiosRow "Пам'ять" "$ramType, модулів: $($mods.Count)$(if ($slots) { " із $slots слотів" }), $([math]::Round(($mods | Measure-Object -Property Capacity -Sum).Sum / 1GB)) ГБ"
        if ($rated -and $conf -and $conf -lt $rated) {
            Add-BiosRow "Частота пам'яті" "працює $conf МГц, заявлено $rated МГц" 'УВАГА'
            Write-Warning "Пам'ять працює на $conf МГц замість $rated МГц: увімкніть XMP/EXPO/DOCP у BIOS."
        } elseif ($rated -and $conf) {
            Add-BiosRow "Частота пам'яті" "$conf МГц (заявлено $rated МГц)"
        }
        if ($mods.Count -eq 1 -and $slots -gt 1 -and -not $isLaptopBios) {
            Add-BiosRow "Канали пам'яті" "один модуль: одноканальний режим" 'УВАГА'
            Write-Warning "Встановлено один модуль пам'яті. Два модулі (двоканальний режим) помітно підвищують FPS і швидкість роботи."
        }
    }

    # Прошивка, віртуалізація, Secure Boot, TPM
    $fw = $env:firmware_type
    Add-BiosRow "Режим прошивки" $(if ($fw) { $fw } else { 'невідомо' }) $(if ($fw -eq 'Legacy') { 'УВАГА' } else { 'OK' })
    try { $sb = Confirm-SecureBootUEFI -ErrorAction Stop; Add-BiosRow "Secure Boot" $(if ($sb) { 'увімкнено' } else { 'вимкнено' }) $(if ($sb) { 'OK' } else { 'УВАГА' }) }
    catch { Add-BiosRow "Secure Boot" 'недоступно (Legacy BIOS або немає підтримки)' 'УВАГА' }
    try { $tpm = Get-Tpm -ErrorAction Stop; Add-BiosRow "TPM" "наявний: $($tpm.TpmPresent), готовий: $($tpm.TpmReady)" $(if ($tpm.TpmPresent -and $tpm.TpmReady) { 'OK' } else { 'УВАГА' }) }
    catch { Add-BiosRow "TPM" 'недоступно' 'УВАГА' }
    $cpu = Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cpu) {
        Add-BiosRow "Віртуалізація (VT-x/SVM)" $(if ($cpu.VirtualizationFirmwareEnabled) { 'увімкнена' } else { 'вимкнена в BIOS (потрібна для WSL2, Docker, емуляторів)' }) $(if ($cpu.VirtualizationFirmwareEnabled) { 'OK' } else { 'УВАГА' })
    }

    # BitLocker (на Windows Home може бути недоступний)
    if (Get-Command Get-BitLockerVolume -ErrorAction SilentlyContinue) {
        $bl = Get-BitLockerVolume -MountPoint $env:SystemDrive -ErrorAction SilentlyContinue
        if ($bl) { Add-BiosRow "BitLocker ($env:SystemDrive)" "$($bl.ProtectionStatus)" $(if ("$($bl.ProtectionStatus)" -eq 'On') { 'OK' } else { 'УВАГА' }) }
        else { Add-BiosRow "BitLocker" 'стан не визначено' 'УВАГА' }
    } else {
        Add-BiosRow "BitLocker" 'недоступний (редакція Windows)' 'ІНФО'
    }

    # Вік BIOS
    $bios = Get-CimInstance Win32_BIOS -ErrorAction SilentlyContinue
    if ($bios -and $bios.ReleaseDate) {
        $ageYears = [math]::Round(((Get-Date) - $bios.ReleaseDate).TotalDays / 365, 1)
        Add-BiosRow "BIOS" "$($bios.SMBIOSBIOSVersion), від $($bios.ReleaseDate.ToString('yyyy-MM-dd')) ($ageYears р.)" $(if ($ageYears -gt 3) { 'ІНФО' } else { 'OK' })
        if ($ageYears -gt 3) { Write-Host "BIOS старший за 3 роки: перегляньте оновлення на сайті виробника плати (оновлюйте обережно, лише за потреби)." }
    }

    $biosRows | Format-Table -AutoSize -Wrap | Out-Host
    Write-Host "Resizable BAR Windows не показує: перевірте його в GPU-Z (рядок Resizable BAR) або в BIOS (Above 4G Decoding + Re-Size BAR Support)."
}

Set-UiSection 'Звіт про стабільність системи'
####### Звіт про стабільність системи (лише читання) ###########
# За 30 днів: синій екран (BSOD), неочікувані вимкнення, апаратні помилки (WHEA), помилки дисків, збої драйвера GPU, аварії програм.
# Режим: 'Ask' - запитати; 'Show' - показати; 'None' - пропустити.
$StabilityReportMode = Get-ProfileValue 'StabilityReportMode' 'Ask'

if ($StabilityReportMode -eq 'Ask') {
    $sq = (Read-Host "Показати звіт про стабільність системи за 30 днів (BSOD, помилки дисків, збої; лише перегляд)? (y/n)").Trim()
    $StabilityReportMode = if ($sq -match '^(y|т|д)') { 'Show' } else { 'None' }
}

# Події за фільтром; відсутність подій (звичайна справа) не вважається помилкою
function Get-EventList {
    param([hashtable]$Filter)
    try { return @(Get-WinEvent -FilterHashtable $Filter -ErrorAction Stop) } catch { return @() }
}

if ($StabilityReportMode -eq 'Show') {
    Write-Host -ForegroundColor DarkMagenta "Звіт про стабільність (30 днів)"
    $since = (Get-Date).AddDays(-30)
    $stab = @(
        @{ Name = 'Синій екран (BugCheck)';           Filter = @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WER-SystemErrorReporting'; Id = 1001; StartTime = $since }; Warn = 1; Advice = 'див. коди нижче; перевірте драйвери, пам''ять (MemTest), розгін' }
        @{ Name = 'Неочікуване вимкнення (Kernel-Power 41)'; Filter = @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-Kernel-Power'; Id = 41; StartTime = $since }; Warn = 3; Advice = 'блок живлення, перегрів, розгін, нестабільна пам''ять (XMP)' }
        @{ Name = 'Апаратні помилки (WHEA)';          Filter = @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WHEA-Logger'; StartTime = $since }; Warn = 1; Advice = 'процесор/пам''ять/PCIe: приберіть розгін, перевірте охолодження' }
        @{ Name = 'Помилки дисків (disk 7/11/51/153)'; Filter = @{ LogName = 'System'; ProviderName = 'disk'; Id = 7, 11, 51, 153; StartTime = $since }; Warn = 1; Advice = 'кабель/порт, стан SMART, резервна копія даних' }
        @{ Name = 'Помилки файлової системи (NTFS)';  Filter = @{ LogName = 'System'; ProviderName = 'Ntfs'; Id = 55, 98, 140; StartTime = $since }; Warn = 1; Advice = 'запустіть chkdsk /scan, перевірте диск' }
        @{ Name = 'Збій драйвера відеокарти (TDR)';   Filter = @{ LogName = 'System'; ProviderName = 'Display'; Id = 4101; StartTime = $since }; Warn = 2; Advice = 'драйвер GPU (чиста установка через DDU), температура, розгін' }
    )
    $stabRows = foreach ($c in $stab) {
        $ev = Get-EventList -Filter $c.Filter
        if ($ev.Count -ge $c.Warn) { Write-Warning "$($c.Name): $($ev.Count) за 30 днів. $($c.Advice)." }
        [pscustomobject]@{ Категорія = $c.Name; Подій = $ev.Count; Остання = $(if ($ev.Count -gt 0) { ($ev | Sort-Object TimeCreated -Descending | Select-Object -First 1).TimeCreated.ToString('yyyy-MM-dd HH:mm') } else { '-' }) }
    }
    $stabRows | Format-Table -AutoSize | Out-Host

    # Коди синіх екранів
    $bug = Get-EventList -Filter @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WER-SystemErrorReporting'; Id = 1001; StartTime = $since }
    $codes = @($bug | ForEach-Object { if ($_.Message -match '0x[0-9a-fA-F]{8}') { $Matches[0] } } | Group-Object | Sort-Object Count -Descending)
    if ($codes.Count -gt 0) { Write-Host ("Коди BugCheck: " + (($codes | ForEach-Object { "$($_.Name) x$($_.Count)" }) -join ', ') + ". Пошук за кодом допоможе знайти причину.") }

    # Найчастіші аварії програм
    $crash = Get-EventList -Filter @{ LogName = 'Application'; ProviderName = 'Application Error'; Id = 1000; StartTime = $since }
    if ($crash.Count -gt 0) {
        Write-Host "Найчастіші аварії програм:"
        $crash | Group-Object { $_.Properties[0].Value } | Sort-Object Count -Descending | Select-Object -First 5 |
            ForEach-Object { Write-Host ("  {0,-30} {1}" -f $_.Name, $_.Count) }
    } else {
        Write-Host "Аварій програм за 30 днів не зафіксовано."
    }

    $dumps = @(Get-ChildItem "$env:SystemRoot\Minidump" -Filter *.dmp -ErrorAction SilentlyContinue)
    if ($dumps.Count -gt 0) { Write-Host "Файлів мінідампів: $($dumps.Count) (остання: $((($dumps | Sort-Object LastWriteTime -Descending | Select-Object -First 1).LastWriteTime).ToString('yyyy-MM-dd')))" }
}

Set-UiSection 'Звіти про живлення'
####### Звіти про живлення (опціонально) ###########
# Режим: 'Ask' - запитати; 'Basic' - звіт про батарею (лише ноутбук) із розрахунком зносу; 'Full' - Basic + енергоаудит системи (30 с); 'None' - пропустити.
# Звіти зберігаються як HTML у C:\Support\Reports.
$PowerReportMode = Get-ProfileValue 'PowerReportMode' 'Ask'

if ($PowerReportMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Звіти про живлення."
    Write-Host "  b - звіт про батарею (знос, ємність, історія)"
    Write-Host "  f - плюс енергоаудит системи (powercfg /energy, ~30 с)"
    Write-Host "  n або Enter - пропустити"
    $pw = (Read-Host "Ваш вибір").Trim()
    $PowerReportMode = switch -Regex ($pw) {
        '^(b|и)$' { 'Basic' }
        '^(f|а)$' { 'Full' }
        default   { 'None' }
    }
}

if ($PowerReportMode -in 'Basic', 'Full') {
    Write-Host -ForegroundColor DarkMagenta "Формуємо звіти про живлення ($PowerReportMode)"
    $reportsDir = "C:\Support\Reports"
    New-Item -Path $reportsDir -ItemType Directory -Force | Out-Null

    if (Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue) {
        powercfg /batteryreport /output "$reportsDir\battery-report.html" | Out-Null
        Write-Host "Звіт про батарею: $reportsDir\battery-report.html"
        $design = (Get-CimInstance -Namespace root\wmi -ClassName BatteryStaticData -ErrorAction SilentlyContinue | Select-Object -First 1).DesignedCapacity
        $full = (Get-CimInstance -Namespace root\wmi -ClassName BatteryFullChargedCapacity -ErrorAction SilentlyContinue | Select-Object -First 1).FullChargedCapacity
        if ($design -and $full) {
            $wear = [math]::Round(100 - 100 * $full / $design, 1)
            Write-Host "Знос батареї: $wear% (повна ємність $full з проєктних $design мВт·год)"
            if ($wear -ge 30) { Write-Warning "Знос батареї $wear%: ємність помітно впала, розгляньте заміну." }
        }
    } else {
        Write-Host "Батареї не знайдено: звіт про батарею пропускаємо."
    }

    if ($PowerReportMode -eq 'Full') {
        Write-Host "Енергоаудит системи (близько 30 секунд, нічого не торкайтеся)..."
        powercfg /energy /output "$reportsDir\energy-report.html" /duration 30 | Out-Null
        Write-Host "Енергоаудит: $reportsDir\energy-report.html"
    }
}

Set-UiSection 'Обслуговування диска й системи'
####### Обслуговування диска й системи (опціонально) ###########
# Режим: 'Ask' - запитати; 'Quick' - стан дисків, TRIM для SSD, дефрагментація HDD; 'Full' - Quick + перевірка файлів Windows (SFC, DISM, chkdsk, 10-40 хв); 'None' - пропустити.
$MaintenanceMode = Get-ProfileValue 'MaintenanceMode' 'Ask'

if ($MaintenanceMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Обслуговування диска й системи."
    Write-Host "  q - швидке: стан дисків (SMART), TRIM для SSD, дефрагментація HDD"
    Write-Host "  f - повне: швидке + SFC, DISM /RestoreHealth, chkdsk /scan (може тривати 10-40 хвилин)"
    Write-Host "  n або Enter - пропустити"
    $mt = (Read-Host "Ваш вибір").Trim()
    $MaintenanceMode = switch -Regex ($mt) {
        '^(q|й)$' { 'Quick' }
        '^(f|а)$' { 'Full' }
        default   { 'None' }
    }
}

# Тип носія для літери диска: 'SSD', 'HDD' або 'Unknown'
function Get-DriveMedia {
    param([string]$Letter)
    try {
        $disk = Get-Partition -DriveLetter $Letter -ErrorAction Stop | Get-Disk -ErrorAction Stop
        $pd = Get-PhysicalDisk -ErrorAction Stop | Where-Object { "$($_.DeviceId)" -eq "$($disk.Number)" }
        if ($pd.MediaType -in 'SSD', 'HDD') { return [string]$pd.MediaType }
    } catch {}
    return 'Unknown'
}

if ($MaintenanceMode -in 'Quick', 'Full') {
    Write-Host -ForegroundColor DarkMagenta "Обслуговуємо диски й систему ($MaintenanceMode)"

    # Стан дисків
    $disks = @(Get-PhysicalDisk -ErrorAction SilentlyContinue)
    $disks | Select-Object FriendlyName, MediaType, HealthStatus, OperationalStatus, @{ N = 'Розмір, ГБ'; E = { [math]::Round($_.Size / 1GB) } } | Format-Table -AutoSize | Out-Host
    foreach ($d1 in $disks) {
        if ($d1.HealthStatus -ne 'Healthy') { Write-Warning "Диск '$($d1.FriendlyName)': стан $($d1.HealthStatus). Негайно зробіть резервну копію даних." }
        $rel = $d1 | Get-StorageReliabilityCounter -ErrorAction SilentlyContinue
        if ($rel) {
            Write-Host ("  {0}: температура {1} °C, знос {2}%, помилки читання/запису {3}/{4}, годин роботи {5}" -f $d1.FriendlyName, $rel.Temperature, $rel.Wear, $rel.ReadErrorsTotal, $rel.WriteErrorsTotal, $rel.PowerOnHours)
            if ($rel.Wear -ge 80) { Write-Warning "Диск '$($d1.FriendlyName)': знос SSD $($rel.Wear)%. Плануйте заміну." }
        }
    }

    # TRIM для SSD та дефрагментація HDD (інші носії, наприклад USB, пропускаємо)
    foreach ($vol in @(Get-Volume -ErrorAction SilentlyContinue | Where-Object { $_.DriveType -eq 'Fixed' -and $_.DriveLetter -and $_.FileSystem -in 'NTFS', 'ReFS' })) {
        $letter = [string]$vol.DriveLetter
        switch (Get-DriveMedia -Letter $letter) {
            'SSD' { Write-Host "Диск ${letter}: SSD, виконуємо TRIM"; Optimize-Volume -DriveLetter $letter -ReTrim -ErrorAction SilentlyContinue | Out-Null }
            'HDD' { Write-Host "Диск ${letter}: HDD, виконуємо дефрагментацію (може тривати довго)"; Optimize-Volume -DriveLetter $letter -Defrag -ErrorAction SilentlyContinue | Out-Null }
            default { Write-Host "Диск ${letter}: тип носія не визначено, пропускаємо" }
        }
    }

    if ($MaintenanceMode -eq 'Full') {
        Write-Host "Перевірка файлової системи (chkdsk /scan, без перезавантаження)..."
        chkdsk "$env:SystemDrive" /scan | Out-Host
        Write-Host "Перевірка системних файлів (SFC)..."
        sfc /scannow | Out-Null
        Write-Host "Деталі SFC: $env:SystemRoot\Logs\CBS\CBS.log"
        Write-Host "Відновлення образу Windows (DISM)..."
        Dism.exe /Online /Cleanup-Image /RestoreHealth | Out-Host
        if ($LASTEXITCODE -ne 0) { Write-Warning "DISM завершився з кодом $LASTEXITCODE. Деталі: $env:SystemRoot\Logs\DISM\dism.log" }
    }
}

Set-UiSection 'Перегляд автозавантаження'
####### Перегляд автозавантаження ###########
# Режим: 'Ask' - запитати; 'Show' - лише показати; 'Manage' - показати й дозволити вимкнути обрані елементи (оборотно); 'None' - пропустити.
$AutostartMode = Get-ProfileValue 'AutostartMode' 'Ask'

if ($AutostartMode -eq 'Ask') {
    Write-Host ""
    Write-Host -ForegroundColor Cyan "Автозавантаження."
    Write-Host "  s - лише показати, що стартує разом із Windows"
    Write-Host "  m - показати й обрати, що вимкнути (оборотно, як у Диспетчері завдань)"
    Write-Host "  n або Enter - пропустити"
    $a = (Read-Host "Ваш вибір").Trim()
    $AutostartMode = switch -Regex ($a) {
        '^(s|і|ы)$' { 'Show' }
        '^(m|ь)$'   { 'Manage' }
        default     { 'None' }
    }
}

if ($AutostartMode -in 'Show', 'Manage') {
    Write-Host -ForegroundColor DarkMagenta "Автозавантаження"
    $psProps = 'PSPath', 'PSParentPath', 'PSChildName', 'PSDrive', 'PSProvider'
    $runKeys = @(
        @{ Title = 'Реєстр, поточний користувач';              Path = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' }
        @{ Title = 'Реєстр, усі користувачі';                  Path = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run' }
        @{ Title = 'Реєстр, усі користувачі (32-бітні програми)'; Path = 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run' }
    )
    foreach ($k in $runKeys) {
        Write-Host -ForegroundColor Yellow "`n$($k.Title)"
        $props = Get-ItemProperty -Path $k.Path -ErrorAction SilentlyContinue
        $entries = if ($props) { @($props.PSObject.Properties | Where-Object { $_.Name -notin $psProps }) } else { @() }
        if ($entries.Count -gt 0) {
            $entries | ForEach-Object { Write-Host ("  {0}  ->  {1}" -f $_.Name, $_.Value) }
        } else {
            Write-Host "  (порожньо)"
        }
    }

    foreach ($dir in @("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Startup", "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Startup")) {
        Write-Host -ForegroundColor Yellow "`nТека автозапуску: $dir"
        $items = @(Get-ChildItem -Path $dir -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -ne 'desktop.ini' })
        if ($items.Count -gt 0) { $items | ForEach-Object { Write-Host "  $($_.Name)" } } else { Write-Host "  (порожньо)" }
    }

    # Замість застарілого wmic (його вилучено з нових збірок Windows 11)
    Write-Host -ForegroundColor Yellow "`nДетально (WMI, з командою запуску):"
    Get-CimInstance Win32_StartupCommand -ErrorAction SilentlyContinue |
        Select-Object Name, Command, Location, User | Format-Table -AutoSize -Wrap | Out-Host

    Write-Host -ForegroundColor Yellow "`nЗавдання планувальника, що запускаються при вході (не Microsoft):"
    Get-ScheduledTask -ErrorAction SilentlyContinue | Where-Object {
        $_.State -ne 'Disabled' -and $_.TaskPath -notlike '\Microsoft\*' -and
        ($_.Triggers | Where-Object { $_.CimClass.CimClassName -eq 'MSFT_TaskLogonTrigger' })
    } | Select-Object TaskName, TaskPath | Format-Table -AutoSize | Out-Host

    Write-Host "`nПорада: для вимкнення зайвого відкрийте Диспетчер завдань > вкладка «Автозавантаження»"
    Write-Host "і вимкніть усе, крім антивіруса, драйверів звуку/GPU та системних службових процесів."
}

# Вибіркове вимкнення автозавантаження (як у Диспетчері завдань: через StartupApproved, оборотно, записується в журнал відкату)
if ($AutostartMode -eq 'Manage') {
    Write-Host -ForegroundColor DarkMagenta "Керування автозавантаженням"
    $saBase = 'SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved'
    $psSkip = 'PSPath', 'PSParentPath', 'PSChildName', 'PSDrive', 'PSProvider'
    $startupItems = [System.Collections.Generic.List[object]]::new()

    foreach ($src in @(
            @{ Title = 'HKCU Run';           Key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run';                  Approved = "HKCU:\$saBase\Run" }
            @{ Title = 'HKLM Run';           Key = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run';                  Approved = "HKLM:\$saBase\Run" }
            @{ Title = 'HKLM Run (32-біт)';  Key = 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run';       Approved = "HKLM:\$saBase\Run32" }
        )) {
        $props = Get-ItemProperty -Path $src.Key -ErrorAction SilentlyContinue
        if ($props) {
            foreach ($p in @($props.PSObject.Properties | Where-Object { $_.Name -notin $psSkip })) {
                $startupItems.Add([pscustomobject]@{ Name = $p.Name; Command = [string]$p.Value; Source = $src.Title; Approved = $src.Approved })
            }
        }
    }
    foreach ($src in @(
            @{ Title = 'Тека (користувач)'; Path = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Startup";     Approved = "HKCU:\$saBase\StartupFolder" }
            @{ Title = 'Тека (усі)';        Path = "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Startup"; Approved = "HKLM:\$saBase\StartupFolder" }
        )) {
        foreach ($f in @(Get-ChildItem -Path $src.Path -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -ne 'desktop.ini' })) {
            $startupItems.Add([pscustomobject]@{ Name = $f.Name; Command = $f.FullName; Source = $src.Title; Approved = $src.Approved })
        }
    }

    # Системні складники й драйвери (звук, відеокарта, тачпад, безпека) краще не вимикати
    $criticalPattern = '(?i)security|defender|sidebar|realtek|nvidia|nvcpl|nvbackend|intel|igfx|amd|radeon|audio|touchpad|synaptics|elan|bluetooth|ctfmon'
    if ($startupItems.Count -eq 0) {
        Write-Host "Елементів автозавантаження не знайдено."
    } else {
        for ($i = 0; $i -lt $startupItems.Count; $i++) {
            $it = $startupItems[$i]
            $state = (Get-Item -Path $it.Approved -ErrorAction SilentlyContinue).GetValue($it.Name)
            $disabled = ($state -is [byte[]] -and ($state[0] -band 1) -eq 1)
            $mark = if (("$($it.Name) $($it.Command)") -match $criticalPattern) { '[!]' } else { '   ' }
            Write-Host ("  {0,2}. {1} {2}{3}  ({4})  {5}" -f ($i + 1), $mark, $it.Name, $(if ($disabled) { ' [вимкнено]' } else { '' }), $it.Source, $it.Command)
        }
        Write-Host "  [!] - схоже на драйвер або безпеку, вимикайте обережно."
        $ans = (Read-Host "Номери для вимкнення (1,3,5-8), 'e' + номери для повторного ввімкнення (наприклад e2,4), Enter - нічого").Trim()
        if ($ans) {
            $enable = $ans -match '^(e|у)'
            $nums = ConvertTo-IndexList -Text ($ans -replace '^(e|у)', '') -Max $startupItems.Count
            foreach ($n in $nums) {
                $it = $startupItems[$n - 1]
                if (-not $enable -and ("$($it.Name) $($it.Command)") -match $criticalPattern) {
                    $c2 = (Read-Host "'$($it.Name)' схоже на драйвер або безпеку. Вимкнути? (y/n)").Trim()
                    if ($c2 -notmatch '^(y|т|д)') { continue }
                }
                # Перший байт: 2 - увімкнено, 3 - вимкнено (формат Диспетчера завдань)
                $flag = if ($enable) { [byte[]](2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0) } else { [byte[]](3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0) }
                Set-Reg $it.Approved $it.Name $flag 'Binary'
                Write-Host "$(if ($enable) { 'Увімкнено' } else { 'Вимкнено' }): $($it.Name)"
            }
            Write-Host "Зміни відображаються в Диспетчері завдань (вкладка «Автозавантаження») і повертаються через Undo.ps1."
        }
    }
}


# Створюємо завдання на щотижневу точку відновлення
$taskName = "Щотижнева точка відновлення"
$taskDescription = "Створення щотижневої точки відновлення в неділю об 11:11"
$triggerTime = "11:11"
$checkpointDescription = "Щотижнева точка відновлення"

$action = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-ExecutionPolicy Bypass -Command `"Checkpoint-Computer -Description '$checkpointDescription' -RestorePointType 'MODIFY_SETTINGS'`""
# Щонеділі об 11:11
$trigger = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Sunday -At $triggerTime
$principal = New-ScheduledTaskPrincipal -UserId "NT AUTHORITY\SYSTEM" -LogonType ServiceAccount -RunLevel Highest
$task = New-ScheduledTask -Action $action -Trigger $trigger -Principal $principal -Description $taskDescription
Register-ScheduledTask -TaskName $taskName -InputObject $task -Force | Out-Null

Write-Host -ForegroundColor DarkMagenta "Завдання '$taskName' було успішно створено."

Set-UiSection 'Здоров''я дисків'
####### Здоров'я дисків (лише читання, нічого не змінює) ###########
# Стан SSD/HDD: загальний стан, знос, температура, години роботи, невиправлені помилки, вільне місце, TRIM.
# Режим: 'Ask' - запитати; 'Show' - показати; 'None' - пропустити.
$DiskHealthMode = Get-ProfileValue 'DiskHealthMode' 'Ask'

if ($DiskHealthMode -eq 'Ask') {
    $dq = (Read-Host "Показати стан дисків (SSD/HDD: знос, температура, помилки, вільне місце; лише перегляд)? (y/n)").Trim()
    $DiskHealthMode = if ($dq -match '^(y|т|д)') { 'Show' } else { 'None' }
}

if ($DiskHealthMode -eq 'Show') {
    Write-Host -ForegroundColor DarkMagenta "Здоров'я дисків"
    $dhRows = [System.Collections.Generic.List[object]]::new()
    $physDisks = @(Get-PhysicalDisk -ErrorAction SilentlyContinue)
    if ($physDisks.Count -eq 0) {
        Write-Host "Дані про фізичні диски недоступні."
    }
    foreach ($pd in $physDisks) {
        $rel = $null
        try { $rel = $pd | Get-StorageReliabilityCounter -ErrorAction Stop } catch {}
        $issues = [System.Collections.Generic.List[string]]::new()
        if ("$($pd.HealthStatus)" -ne 'Healthy') { $issues.Add("стан: $($pd.HealthStatus)") }
        $wearText = 'н/д'; $tempText = 'н/д'; $hoursText = 'н/д'
        if ($rel) {
            if ($null -ne $rel.Wear) {
                $wearText = "$($rel.Wear)%"
                if ([int]$rel.Wear -ge 80) { $issues.Add("знос $($rel.Wear)%") }
            }
            if ($null -ne $rel.Temperature -and [int]$rel.Temperature -gt 0) {
                $tempText = "$($rel.Temperature) °C"
                if ([int]$rel.Temperature -ge 70) { $issues.Add("температура $($rel.Temperature) °C") }
            }
            if ($null -ne $rel.PowerOnHours) { $hoursText = "$($rel.PowerOnHours) год" }
            $unc = [int64]($rel.ReadErrorsUncorrected) + [int64]($rel.WriteErrorsUncorrected)
            if ($unc -gt 0) { $issues.Add("невиправлені помилки: $unc") }
        }
        $dhRows.Add([pscustomobject]@{
            Диск    = $pd.FriendlyName
            Тип     = "$($pd.MediaType)/$($pd.BusType)"
            'ГБ'    = [math]::Round($pd.Size / 1GB)
            Знос    = $wearText
            Темп    = $tempText
            Години  = $hoursText
            Стан    = $(if ($issues.Count -gt 0) { 'УВАГА: ' + ($issues -join '; ') } else { 'OK' })
        })
        if ($issues.Count -gt 0) {
            Write-Warning "Диск $($pd.FriendlyName): $($issues -join '; '). Зробіть резервну копію важливих даних."
        }
    }
    if ($dhRows.Count -gt 0) { $dhRows | Format-Table -AutoSize -Wrap | Out-Host }
    if ($physDisks.Count -gt 0 -and -not @($dhRows | Where-Object { $_.Знос -ne 'н/д' }).Count) {
        Write-Host "Знос SSD цей диск/контролер не повідомляє: для деталей скористайтеся CrystalDiskInfo."
    }

    # Вільне місце на локальних томах
    foreach ($vol in @(Get-Volume -ErrorAction SilentlyContinue | Where-Object { $_.DriveType -eq 'Fixed' -and $_.DriveLetter -and $_.Size -gt 0 })) {
        $freePct = [math]::Round(100 * $vol.SizeRemaining / $vol.Size)
        $line = "Том $($vol.DriveLetter): вільно $([math]::Round($vol.SizeRemaining / 1GB)) ГБ із $([math]::Round($vol.Size / 1GB)) ГБ ($freePct%)"
        if ($freePct -lt 15) { Write-Warning "$line. Менше 15% вільного місця: SSD працює повільніше, а оновлення Windows можуть не встановитися." }
        else { Write-Host $line }
    }

    # TRIM
    try {
        $trim = (fsutil behavior query DisableDeleteNotify 2>$null | Out-String)
        if ($trim -match 'DisableDeleteNotify\s*=\s*(\d)') {
            if ($Matches[1] -eq '0') { Write-Host "TRIM для NTFS: увімкнено." }
            else { Write-Warning "TRIM для NTFS вимкнено: SSD з часом повільнішає. Увімкнути: fsutil behavior set DisableDeleteNotify 0 (від адміністратора)." }
        }
    } catch {}
}

Set-UiSection 'Дублікати ігор Steam'
####### Дублікати ігор Steam (лише читання, нічого не видаляє) ###########
# Шукає гру з однаковою текою в кількох бібліотеках Steam (наприклад на C: і на D:) і показує, яка копія зареєстрована в Steam.
# Копія без файлу appmanifest у своїй бібліотеці Steam не бачить: це зайві гігабайти. Видаляйте вручну й лише після перевірки.
# Режим: 'Ask' - запитати; 'Show' - показати; 'None' - пропустити.
$DupGamesMode = Get-ProfileValue 'DupGamesMode' 'Ask'

if ($DupGamesMode -eq 'Ask') {
    $gq = (Read-Host "Знайти дублікати ігор у бібліотеках Steam (лише перегляд, нічого не видаляє)? (y/n)").Trim()
    $DupGamesMode = if ($gq -match '^(y|т|д)') { 'Show' } else { 'None' }
}

if ($DupGamesMode -eq 'Show') {
    Write-Host -ForegroundColor DarkMagenta "Дублікати ігор Steam"
    $steamCommons = @(Get-GameLibraryPaths | Where-Object { $_ -match '\\steamapps\\common$' })
    if ($steamCommons.Count -lt 2) {
        Write-Host "Знайдено бібліотек Steam: $($steamCommons.Count). Для пошуку дублікатів потрібно щонайменше дві."
    } else {
        $byName = @{}
        foreach ($common in $steamCommons) {
            $lib = Split-Path (Split-Path $common -Parent) -Parent
            $installed = @()
            foreach ($acf in @(Get-ChildItem -Path (Join-Path $lib 'steamapps') -Filter 'appmanifest_*.acf' -ErrorAction SilentlyContinue)) {
                $m = [regex]::Match((Get-Content -Path $acf.FullName -Raw -ErrorAction SilentlyContinue), '"installdir"\s+"([^"]+)"')
                if ($m.Success) { $installed += $m.Groups[1].Value.ToLowerInvariant() }
            }
            foreach ($dir in @(Get-ChildItem -Path $common -Directory -ErrorAction SilentlyContinue)) {
                $key = $dir.Name.ToLowerInvariant()
                if (-not $byName.ContainsKey($key)) { $byName[$key] = [System.Collections.Generic.List[object]]::new() }
                $byName[$key].Add([pscustomobject]@{ Name = $dir.Name; Path = $dir.FullName; Registered = ($installed -contains $key) })
            }
        }
        $dups = @($byName.GetEnumerator() | Where-Object { $_.Value.Count -gt 1 } | Sort-Object Key)
        if ($dups.Count -eq 0) {
            Write-Host "Дублікатів не знайдено."
        } else {
            $wasteBytes = [int64]0
            foreach ($d in $dups) {
                Write-Host ""
                Write-Host -ForegroundColor Cyan $d.Value[0].Name
                foreach ($c in $d.Value) {
                    $bytes = [int64](Get-ChildItem -Path $c.Path -Recurse -File -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
                    $gb = [math]::Round($bytes / 1GB, 1)
                    if ($c.Registered) { Write-Host "  $($c.Path): $gb ГБ, зареєстрована в Steam" }
                    else { Write-Host -ForegroundColor Yellow "  $($c.Path): $gb ГБ, Steam цю копію не бачить"; $wasteBytes += $bytes }
                }
            }
            Write-Host ""
            if ($wasteBytes -gt 0) {
                Write-Warning "Копії, яких Steam не бачить, займають близько $([math]::Round($wasteBytes / 1GB, 1)) ГБ. Скрипт нічого не видаляє: перевірте, що гра запускається зі зареєстрованої копії, і лише потім видаліть зайву теку вручну."
            } else {
                Write-Host "Усі копії зареєстровані в різних бібліотеках Steam: вирішіть самі, яку залишити (видалення через Steam: Керувати → Видалити локальний вміст)."
            }
        }
    }
}

Set-UiSection 'Пакет для підтримки'
####### Пакет для підтримки (zip з логами й звітами; нікуди не надсилається) ###########
# Збирає в один архів звіти WindowsSetup, журнал відкату, звіти й налаштування RustOS (без великих файлів) і короткий опис системи.
# У архіві є ім'я комп'ютера і список програм: надсилайте його лише тим, кому довіряєте.
# Режим: 'Ask' - запитати; 'Make' - створити архів C:\Support\RustOS-support-<дата>.zip; 'None' - пропустити.
$SupportBundleMode = Get-ProfileValue 'SupportBundleMode' 'Ask'

if ($SupportBundleMode -eq 'Ask') {
    $zq = (Read-Host "Зібрати пакет для підтримки (zip з логами й звітами, нікуди не надсилається)? (y/n)").Trim()
    $SupportBundleMode = if ($zq -match '^(y|т|д)') { 'Make' } else { 'None' }
}

if ($SupportBundleMode -eq 'Make' -and $DryRun) {
    Write-Host "Режим перегляду: пакет для підтримки не створюємо."
}
elseif ($SupportBundleMode -eq 'Make') {
    Write-Host -ForegroundColor DarkMagenta "Пакет для підтримки"
    try {
        $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
        $stage = Join-Path $env:TEMP "RustOS-support-$stamp"
        New-Item -Path $stage -ItemType Directory -Force | Out-Null
        $copyTree = {
            param([string]$From, [string]$To, [int]$MaxFiles)
            if (-not (Test-Path $From)) { return }
            New-Item -Path $To -ItemType Directory -Force | Out-Null
            Get-ChildItem -Path $From -File -ErrorAction SilentlyContinue |
                Where-Object { $_.Length -lt 2MB -and $_.Extension -in '.txt', '.log', '.cfg', '.csv', '.json', '.jsonl', '.html' } |
                Sort-Object LastWriteTime -Descending | Select-Object -First $MaxFiles |
                ForEach-Object { Copy-Item -Path $_.FullName -Destination $To -Force -ErrorAction SilentlyContinue }
        }
        & $copyTree 'C:\Support\Reports' (Join-Path $stage 'Reports') 40
        & $copyTree 'C:\Support\Logs' (Join-Path $stage 'Logs') 40
        $rustosData = Join-Path $env:LOCALAPPDATA 'RustOS'
        & $copyTree $rustosData (Join-Path $stage 'RustOS') 60
        $diagRoot = Join-Path $rustosData 'diag'
        if (Test-Path $diagRoot) {
            foreach ($sess in @(Get-ChildItem -Path $diagRoot -Directory -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 5)) {
                & $copyTree $sess.FullName (Join-Path $stage "RustOS\diag\$($sess.Name)") 10
            }
        }
        $os = Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue
        $cpuInfo = Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1
        $gpuInfo = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Name) (драйвер $($_.DriverVersion))" })
        $ramInfo = @(Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue | ForEach-Object { "$([math]::Round($_.Capacity / 1GB)) ГБ, $($_.Speed) МГц ($($_.ConfiguredClockSpeed) працює)" })
        @(
            "Пакет для підтримки Apolon-boost, $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
            "Windows: $($os.Caption) $($os.Version), збірка $($os.BuildNumber)"
            "Процесор: $($cpuInfo.Name) ($($cpuInfo.NumberOfCores) ядер, $($cpuInfo.NumberOfLogicalProcessors) потоків)"
            "Відеокарта: $($gpuInfo -join '; ')"
            "Пам'ять: $([math]::Round($os.TotalVisibleMemorySize / 1MB, 1)) ГБ; модулі: $($ramInfo -join ' | ')"
            "Профіль WindowsSetup: $($script:ProfileLabel)"
        ) | Set-Content -Path (Join-Path $stage 'system.txt') -Encoding UTF8
        New-Item -Path 'C:\Support' -ItemType Directory -Force | Out-Null
        $zip = "C:\Support\RustOS-support-$stamp.zip"
        Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -Force
        Remove-Item -Path $stage -Recurse -Force -ErrorAction SilentlyContinue
        Write-Host "Пакет для підтримки: $zip ($([math]::Round((Get-Item $zip).Length / 1KB)) КБ). Нікуди не надсилався."
    } catch {
        Write-Warning "Не вдалося створити пакет для підтримки: $($_.Exception.Message)"
    }
}

Set-UiSection 'Скрипт відкату та підсумковий звіт'
# ==================== Скрипт відкату та підсумковий звіт ====================
# Undo.ps1 відкочує зміни реєстру, типи запуску служб, вимкнені завдання й ключові команди за журналом C:\Support\Logs\UndoJournal.jsonl.
# Не відкочуються: видалені застосунки AppX (є в Microsoft Store), встановлені програми, налаштування O&O ShutUp10, план живлення (крім активного плану),
# SMBv1 (повторне ввімкнення небезпечне). Для повного відкату використовуйте точку відновлення «До застосування скрипта».
if (-not $DryRun) {
    $undoScript = @'
# Відкат змін скрипта WindowsSetup за журналом. Запускати від імені адміністратора, після виконання перезавантажити ПК.
$journal = "C:\Support\Logs\UndoJournal.jsonl"
if (-not (Test-Path $journal)) { Write-Warning "Журнал відкату не знайдено: $journal"; exit 1 }
$entries = @(Get-Content -Path $journal -Encoding UTF8 | Where-Object { $_.Trim() } | ForEach-Object { $_ | ConvertFrom-Json })
[array]::Reverse($entries)
$ok = 0; $fail = 0
foreach ($e in $entries) {
    try {
        switch ($e.type) {
            'reg' {
                if ($e.existed) {
                    $v = $e.value
                    switch ($e.kind) {
                        'Binary'      { $v = [byte[]]@($v) }
                        'MultiString' { $v = [string[]]@($v) }
                        'DWord'       { $v = [int]$v }
                        'QWord'       { $v = [int64]$v }
                    }
                    if (-not (Test-Path $e.path)) { New-Item -Path $e.path -Force | Out-Null }
                    Set-ItemProperty -Path $e.path -Name $e.name -Value $v -Type $e.kind -ErrorAction Stop
                } else {
                    Remove-ItemProperty -Path $e.path -Name $e.name -ErrorAction SilentlyContinue
                }
            }
            'svc'  { Set-Service -Name $e.name -StartupType $e.startType -ErrorAction Stop }
            'task' { Enable-ScheduledTask -TaskPath $e.path -TaskName $e.name -ErrorAction Stop | Out-Null }
            'cmd'  { Invoke-Expression $e.text }
        }
        $ok++
    } catch {
        $fail++
        Write-Warning "Не вдалося відкотити ($($e.type)): $($e.key): $($_.Exception.Message)"
    }
}
Write-Host "Відкат завершено. Успішно: $ok, помилок: $fail. Перезавантажте ПК."
'@
    Set-Content -Path "C:\Support\Scripts\Undo.ps1" -Value $undoScript -Encoding UTF8
}

# Підсумковий звіт
$modeRows = @(
    @('Резервна копія', 'BackupMode'), @('Програми', 'AppsMode'), @('Бібліотеки', 'RuntimesMode'), @('Телеметрія', 'TelemetryMode'),
    @('Ігрові оптимізації', 'GamingMode'), @('Ігри: GPU і пріоритет', 'GamePrefsMode'), @('Мережа', 'NetworkMode'), @('DNS', 'NetworkDns'), @('Інтерфейс', 'UiMode'), @('Оформлення', 'StyleMode'),
    @('Безпека', 'SecurityMode'), @('Політики браузерів', 'BrowserMode'), @('Звіт BIOS', 'BiosReportMode'), @('Звіт про стабільність', 'StabilityReportMode'), @('Звіти про живлення', 'PowerReportMode'), @("Здоров'я дисків", 'DiskHealthMode'), @('Дублікати Steam', 'DupGamesMode'), @('Пакет для підтримки', 'SupportBundleMode'), @("Пам'ять (ризик)", 'MemoryMode'), @('Файл підкачки', 'PagefileMode'), @('Оновлення Windows', 'UpdateMode'), @('Компоненти Windows', 'ComponentsMode'), @('Оновлення програм', 'UpgradeMode'), @('Виправлення', 'FixesMode'), @('Дрібні налаштування', 'MiscMode'), @('VBS (ризик)', 'VbsMode'), @('Defender', 'DefenderMode'), @('Defender: теки ігор', 'DefenderGamesMode'),
    @('Обслуговування', 'MaintenanceMode'), @('Очищення', 'CleanupMode'), @('Автозавантаження', 'AutostartMode')
)
$report = [System.Collections.Generic.List[string]]::new()
$report.Add("Звіт WindowsSetup, $(Get-Date -Format 'yyyy-MM-dd HH:mm')" + $(if ($DryRun) { ' (РЕЖИМ ПЕРЕГЛЯДУ, зміни не застосовано)' } else { '' }))
$report.Add("Профіль: $($script:ProfileLabel)")
$report.Add("Тривалість: $(((Get-Date) - $script:StartTime).ToString('hh\:mm\:ss'))")
$report.Add("")
$report.Add("Розділи та обрані режими:")
foreach ($row in $modeRows) {
    $val = Get-Variable -Name $row[1] -ValueOnly -ErrorAction SilentlyContinue
    $report.Add(("  {0,-22} {1}" -f $row[0], $(if ($val) { $val } else { '-' })))
}
if ($script:Analysis.Count -gt 0) {
    $an = @($script:Analysis)
    $nAlready = @($an | Where-Object { $_.Status -eq 'Вже' }).Count
    $nNew = @($an | Where-Object { $_.Status -eq 'Нове' }).Count
    $nDiff = @($an | Where-Object { $_.Status -eq 'Зміна' }).Count
    $nMissing = @($an | Where-Object { $_.Status -eq 'Немає' }).Count
    $nChecked = $an.Count - $nMissing
    $pct = if ($nChecked -gt 0) { [math]::Round(100 * $nAlready / $nChecked) } else { 0 }
    $nReg = @($an | Where-Object { $_.Kind -eq 'Реєстр' -and $_.Status -ne 'Немає' }).Count
    $nSvc = @($an | Where-Object { $_.Kind -eq 'Служба' -and $_.Status -ne 'Немає' }).Count
    $nTask = @($an | Where-Object { $_.Kind -eq 'Завдання' -and $_.Status -ne 'Немає' }).Count
    $report.Add("")
    $report.Add("Аналіз системи: перевірено $nChecked налаштувань (реєстр $nReg, служби $nSvc, завдання $nTask)")
    $report.Add("  Уже застосовано$(if ($DryRun) { ' (буде пропущено)' } else { ' (пропущено)' }): $nAlready ($pct%)")
    $report.Add("  $(if ($DryRun) { 'Буде змінено' } else { 'Змінено' }): $($nDiff + $nNew) (з них нових значень: $nNew)")
    if ($nMissing -gt 0) { $report.Add("  Немає в цій системі (служби, завдання): $nMissing") }
    $report.Add(("  {0,-46} {1,8} {2,8}" -f 'Розділ', 'Вже', 'Зміни'))
    foreach ($g in ($an | Where-Object { $_.Status -ne 'Немає' } | Group-Object Section)) {
        $a = @($g.Group | Where-Object { $_.Status -eq 'Вже' }).Count
        $secName = if ($g.Name.Length -gt 46) { $g.Name.Substring(0, 45) + '…' } else { $g.Name }
        $report.Add(("  {0,-46} {1,8} {2,8}" -f $secName, $a, ($g.Count - $a)))
    }
    try {
        $csvLines = $an | Select-Object Section, Kind, Item, Old, New, Status | ConvertTo-Csv -NoTypeInformation -Delimiter ';'
        [System.IO.File]::WriteAllLines('C:\Support\Logs\Analysis.csv', [string[]]$csvLines, (New-Object System.Text.UTF8Encoding($true)))
        $report.Add("  Докладний список: C:\Support\Logs\Analysis.csv")
    } catch {}
}
# Огляд системи й поради за її станом (лише читання, нічого не змінює). Повертає @{ Lines = рядки огляду; Facts = факти для порад }
function Get-SystemOverview {
    $lines = [System.Collections.Generic.List[string]]::new()
    $f = @{}
    try {
        $os = Get-CimInstance Win32_OperatingSystem -ErrorAction Stop
        $f.Build = [int]$os.BuildNumber
        $up = (Get-Date) - $os.LastBootUpTime
        $f.UptimeDays = [math]::Floor($up.TotalDays)
        $lines.Add("  Windows: $($os.Caption) (збірка $($os.BuildNumber)), $($os.OSArchitecture)")
        $lines.Add("  Працює без перезавантаження: $($f.UptimeDays) дн. $($up.Hours) год.")
    } catch {}
    try {
        $cpu = Get-CimInstance Win32_Processor -ErrorAction Stop | Select-Object -First 1
        $lines.Add("  Процесор: $(($cpu.Name -replace '\s+', ' ').Trim()) ($($cpu.NumberOfCores) ядер, $($cpu.NumberOfLogicalProcessors) потоків)")
    } catch {}
    try {
        $cs = Get-CimInstance Win32_ComputerSystem -ErrorAction Stop
        $f.RamGb = [math]::Round($cs.TotalPhysicalMemory / 1GB, 1)
        $f.Hypervisor = [bool]$cs.HypervisorPresent
        $freeRam = $null
        try { $freeRam = [math]::Round((Get-CimInstance Win32_OperatingSystem -ErrorAction Stop).FreePhysicalMemory / 1MB, 1) } catch {}
        $lines.Add("  ОЗП: $($f.RamGb) ГБ$(if ($null -ne $freeRam) { ", вільно зараз $freeRam ГБ" })")
        $pf = @(Get-CimInstance Win32_PageFileUsage -ErrorAction SilentlyContinue)
        if ($pf.Count -gt 0) {
            $lines.Add("  Файл підкачки: $(($pf | ForEach-Object { "$($_.Name) $($_.AllocatedBaseSize) МБ" }) -join '; ')$(if ($cs.AutomaticManagedPagefile) { ' (розмір визначає Windows)' } else { ' (розмір задано вручну)' })")
        } else { $lines.Add("  Файл підкачки: не знайдено") }
    } catch {}
    try {
        $gpus = @(Get-CimInstance Win32_VideoController -ErrorAction Stop | Where-Object { $_.Name -notmatch 'Basic|Remote|Virtual|Mirror' } | ForEach-Object { $_.Name })
        $f.Gpu = ($gpus -join '; ')
        if ($gpus.Count -gt 0) { $lines.Add("  Відеокарта: $($f.Gpu)") }
    } catch {}
    try {
        $f.Battery = [bool](Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue)
        $lines.Add("  Тип пристрою: $(if ($f.Battery) { 'ноутбук (є батарея)' } else { 'стаціонарний ПК (батареї немає)' })")
    } catch {}
    try {
        $letter = $env:SystemDrive.TrimEnd(':')
        $drv = Get-PSDrive -Name $letter -ErrorAction Stop
        $total = $drv.Used + $drv.Free
        $f.FreePct = if ($total -gt 0) { [math]::Round(100 * $drv.Free / $total) } else { $null }
        $media = $null
        try {
            $disk = Get-Partition -DriveLetter $letter -ErrorAction Stop | Get-Disk -ErrorAction Stop
            $media = (Get-PhysicalDisk -ErrorAction Stop | Where-Object { "$($_.DeviceId)" -eq "$($disk.Number)" } | Select-Object -First 1).MediaType
        } catch {}
        $f.Media = [string]$media
        $lines.Add("  Системний диск ($($env:SystemDrive)): $(if ($media -and $media -ne 'Unspecified') { "$media, " })вільно $([math]::Round($drv.Free / 1GB, 1)) ГБ з $([math]::Round($total / 1GB, 1)) ГБ ($($f.FreePct)%)")
    } catch {}
    try {
        $plan = (powercfg /getactivescheme) -join ' '
        if ($plan -match '\(([^)]+)\)') { $f.Plan = $Matches[1]; $lines.Add("  План живлення: $($f.Plan)") }
    } catch {}
    try {
        $svc = @(Get-Service -ErrorAction Stop)
        $f.Procs = @(Get-Process -ErrorAction SilentlyContinue).Count
        $lines.Add("  Служб: $($svc.Count), запущено $(@($svc | Where-Object { $_.Status -eq 'Running' }).Count); процесів: $($f.Procs)")
        $top = @(Get-Process -ErrorAction SilentlyContinue | Sort-Object WorkingSet64 -Descending | Select-Object -First 3 | ForEach-Object { "$($_.ProcessName) $([math]::Round($_.WorkingSet64 / 1MB)) МБ" })
        if ($top.Count -gt 0) { $lines.Add("  Найбільше пам'яті займають: $($top -join '; ')") }
    } catch {}
    try {
        $f.Startup = @(Get-CimInstance Win32_StartupCommand -ErrorAction Stop).Count
        $lines.Add("  Записів в автозавантаженні: $($f.Startup)")
    } catch {}
    try {
        $mp = Get-MpComputerStatus -ErrorAction Stop
        $f.DefenderRT = [bool]$mp.RealTimeProtectionEnabled
        $lines.Add("  Defender: захист у реальному часі $(if ($f.DefenderRT) { 'увімкнено' } else { 'вимкнено' })")
    } catch {}
    try {
        $dg = Get-CimInstance -Namespace 'root\Microsoft\Windows\DeviceGuard' -ClassName Win32_DeviceGuard -ErrorAction Stop
        $f.Vbs = ($dg.VirtualizationBasedSecurityStatus -eq 2)
        $lines.Add("  VBS (ізоляція ядра): $(if ($f.Vbs) { 'працює' } else { 'не працює' })")
    } catch {}
    try {
        $f.SecureBoot = [bool](Confirm-SecureBootUEFI -ErrorAction Stop)
        $lines.Add("  Secure Boot: $(if ($f.SecureBoot) { 'увімкнено' } else { 'вимкнено' })")
    } catch {}
    $f.PendingReboot = (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending') -or
                       (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired')
    $lines.Add("  Очікує перезавантаження: $(if ($f.PendingReboot) { 'так' } else { 'ні' })")
    return @{ Lines = $lines; Facts = $f }
}

# Поради за станом системи: що в цьому скрипті варто увімкнути або чого уникати. Повертає @{ Profile; Reasons; Tips }
function Get-SystemAdvice {
    param($Facts, [string]$ActiveProfile, [string]$GamingModeValue)
    $tips = [System.Collections.Generic.List[string]]::new()
    $f = $Facts

    # Який профіль найбільше підходить
    $discrete = $f.Gpu -match 'NVIDIA|GeForce|RTX|GTX|Radeon (RX|Pro|R[5-9])|Arc'
    $profile = 'Office'; $why = 'немає окремої ігрової відеокарти'
    if ($f.RamGb -and $f.RamGb -lt 6) { $profile = 'Minimal'; $why = "мало ОЗП ($($f.RamGb) ГБ)" }
    elseif ($discrete) { $profile = 'Gaming'; $why = "є окрема відеокарта ($($f.Gpu))" }

    if ($f.RamGb -and $f.RamGb -lt 8) { $tips.Add("Мало ОЗП ($($f.RamGb) ГБ): не вимикайте стиснення пам'яті (MemoryMode), закрийте зайве в автозавантаженні (AutostartMode = Manage); файл підкачки лишайте під керуванням Windows (PagefileMode = Auto).") }
    if ($f.Media -eq 'HDD') { $tips.Add("Системний диск - HDD: перехід на SSD дасть найбільший приріст швидкості. Фіксований файл підкачки на HDD краще не задавати, а для обслуговування використовуйте дефрагментацію замість TRIM.") }
    if ($null -ne $f.FreePct -and $f.FreePct -lt 15) { $tips.Add("Мало вільного місця на системному диску ($($f.FreePct)%): запустіть очищення (CleanupMode = Safe, за потреби Deep).") }
    if ($f.Startup -gt 15) { $tips.Add("В автозавантаженні $($f.Startup) записів: перегляньте їх і вимкніть зайве (AutostartMode = Manage).") }
    if ($f.Procs -gt 220) { $tips.Add("Запущено $($f.Procs) процесів: перевірте автозавантаження й фонові програми, частину можна вимкнути.") }
    if ($f.UptimeDays -ge 14) { $tips.Add("Комп'ютер не перезавантажувався $($f.UptimeDays) дн.: перезавантажте його, зокрема перед застосуванням налаштувань.") }
    if ($f.PendingReboot) { $tips.Add("Windows очікує перезавантаження (після оновлень або встановлення): перезавантажте до запуску налаштувань.") }
    if ($f.Build -and $f.Build -lt 22000) { $tips.Add("Це Windows 10: безкоштовні оновлення безпеки для неї завершилися, подумайте про Windows 11 або програму розширених оновлень (ESU). Частина налаштувань скрипта (Copilot, віджети, Windows 11 UI) тут не діє.") }
    if ($f.Plan -match 'Збалансован|Balanced|Економ|Power saver' -and -not $f.Battery -and $discrete) { $tips.Add("Активний план живлення «$($f.Plan)» на стаціонарному ПК з ігровою відеокартою: ігрові оптимізації (GamingMode) перемкнуть його на «Висока продуктивність».") }
    if ($f.Vbs -and ($ActiveProfile -eq 'Gaming' -or $GamingModeValue -in 'Basic', 'Advanced')) { $tips.Add("VBS (ізоляція ядра) працює: у частині ігор це знижує FPS на кілька відсотків. Вимкнути можна в розділі VBS (VbsMode = Off), але це ослаблює захист.") }
    if ($f.SecureBoot -eq $false -and $discrete) { $tips.Add("Secure Boot вимкнено: деякі античіти (наприклад, Valorant/Vanguard, FACEIT) вимагають його.") }
    if ($f.DefenderRT -eq $false) { $tips.Add("Захист Defender у реальному часі вимкнено: переконайтеся, що встановлено інший антивірус.") }
    if ($f.Gpu -match '\b(GT|GTX)\s?[4-7]\d{2}(\s?Ti)?\b') { $tips.Add("Стара відеокарта NVIDIA ($($f.Gpu)): для серій GeForce 400-700 останній драйвер - гілка 470, новіші драйвери їх не підтримують. Не оновлюйте драйвер до «найновішого» і не ставте його програмами-оновлювачами. Ігри на ній працюють у DirectX 11; у самих іграх зазвичай допомагає зниження якості текстур, бо відеопам'яті мало (2 ГБ).") }
    if ($f.Build -and $f.Build -ge 22000 -and ($ActiveProfile -eq 'Gaming' -or $GamingModeValue -in 'Basic', 'Advanced')) { $tips.Add("Windows 11: у «Параметри - Система - Живлення» перевірте режим енергоспоживання («Найкраща продуктивність» для ПК) і в «Параметри - Ігри» увімкніть Ігровий режим. Режим ефективності в диспетчері завдань для ігрових процесів вмикати не слід.") }
    if ($f.Battery) { $tips.Add("Це ноутбук: «Висока продуктивність» і вимкнення енергозбереження скорочують час роботи від батареї; для звіту про батарею є PowerReportMode.") }
    return @{ Profile = $profile; Reasons = $why; Tips = $tips }
}

try {
    $sysOv = Get-SystemOverview
    $report.Add("")
    $report.Add("Огляд системи:")
    foreach ($l in $sysOv.Lines) { $report.Add($l) }
    $sysAdvice = Get-SystemAdvice -Facts $sysOv.Facts -ActiveProfile $script:ActiveProfile -GamingModeValue $GamingMode
    $report.Add("")
    $report.Add("Поради за станом системи:")
    $report.Add("  Найбільш підходящий профіль: $($sysAdvice.Profile) ($($sysAdvice.Reasons))")
    foreach ($tp in $sysAdvice.Tips) { $report.Add("  - $tp") }
    if ($sysAdvice.Tips.Count -eq 0) { $report.Add("  Помітних проблем не виявлено.") }
} catch {
    $report.Add("")
    $report.Add("Огляд системи недоступний: $($_.Exception.Message)")
}
$freeEnd = (Get-PSDrive -Name ($env:SystemDrive.TrimEnd(':')) -ErrorAction SilentlyContinue).Free
if (-not $DryRun) { $script:MetricsAfter = Get-SystemMetrics }
if ($script:MetricsBefore -and $script:MetricsBefore.Count -gt 0) {
    $report.Add("")
    $report.Add("Порівняння до / після (виміряно одразу, до перезавантаження: ефект частини змін проявиться лише після нього):")
    foreach ($k in $script:MetricsBefore.Keys) {
        $after = if ($script:MetricsAfter -and $script:MetricsAfter.Contains($k)) { $script:MetricsAfter[$k] } else { '-' }
        $report.Add(("  {0,-26} {1,8} -> {2}" -f $k, $script:MetricsBefore[$k], $after))
    }
}
if ($script:DiskStart -and $freeEnd) {
    $report.Add("")
    $report.Add(("Вільне місце на диску {0} було {1} ГБ, стало {2} ГБ (різниця {3} МБ)" -f $env:SystemDrive, [math]::Round($script:DiskStart / 1GB, 1), [math]::Round($freeEnd / 1GB, 1), [math]::Round(($freeEnd - $script:DiskStart) / 1MB)))
}
if ($script:PkgOk.Count + $script:PkgFailed.Count -gt 0) {
    $report.Add("")
    $report.Add("Встановлення пакетів: успішно $($script:PkgOk.Count), помилок $($script:PkgFailed.Count)")
    foreach ($f in $script:PkgFailed) { $report.Add("  не вдалося: $f") }
}
if ($DryRun) {
    $report.Add("")
    $report.Add("Було б видалено елементів з кешів і тимчасових папок: $($script:DryRemoved); журналів подій очищено: $($script:DryEventLogs)")
} else {
    $report.Add("")
    $report.Add("Журнал відкату: нових записів $($script:JournalNew), усього $($script:JournalKeys.Count). Відкат: C:\Support\Scripts\Undo.ps1")
}
$uniqueWarnings = @($script:Warnings | Select-Object -Unique)
$report.Add("")
$report.Add("Попереджень: $($script:Warnings.Count)")
foreach ($w in ($uniqueWarnings | Select-Object -First 15)) { $report.Add("  - $w") }
if ($uniqueWarnings.Count -gt 15) { $report.Add("  ... і ще $($uniqueWarnings.Count - 15) (див. C:\Support\Logs\WindowsSetupLog.txt)") }

Write-Host ""
Write-Host -ForegroundColor Cyan "==================== ПІДСУМОК ===================="
$report | ForEach-Object { Write-Host $_ }
Set-Content -Path "C:\Support\Logs\WindowsSetupReport.txt" -Value $report -Encoding UTF8
if (-not $DryRun) { Write-Host "Звіт збережено: C:\Support\Logs\WindowsSetupReport.txt" }

# Зупиняємо створення логу скрипта.
Stop-Transcript

Write-Host -ForegroundColor Magenta "Налаштування Windows завершено"
Complete-ProgressUi ($(if ($DryRun) { 'Готово: режим перегляду завершено, нічого не змінено' } else { 'Готово: налаштування Windows завершено' }))
if ($DryRun) {
    Write-Host -ForegroundColor Yellow "Це був режим перегляду й аналізу: нічого не змінено. Щоб застосувати, запустіть скрипт без -DryRun (налаштування, які вже застосовані, будуть пропущені)."
} else {
    $answer = Read-Host "Щоб зміни повністю застосувались, потрібне перезавантаження. Перезавантажити зараз? (y/n)"
    if ($answer -match '^(y|т|д)') {
        Write-Host -ForegroundColor DarkYellow "Комп'ютер перезавантажиться через 10 секунд"
        Start-Sleep -s 10
        Restart-Computer
    }
}

Wait-ProgressUi
