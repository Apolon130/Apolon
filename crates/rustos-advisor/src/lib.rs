//! Радник RustOS: з фактів про ПК робить рекомендації для налаштування Windows і вибору програм.
//! Нічого не змінює в системі: лише повертає списки з поясненням «чому» і впливом.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Purpose {
    Gaming,
    Office,
    Minimal,
}

impl Purpose {
    pub fn label(self) -> &'static str {
        match self {
            Purpose::Gaming => "Ігровий ПК",
            Purpose::Office => "Робочий / домашній ПК",
            Purpose::Minimal => "Мінімум змін",
        }
    }
    pub fn profile(self) -> &'static str {
        match self {
            Purpose::Gaming => "Gaming",
            Purpose::Office => "Office",
            Purpose::Minimal => "Minimal",
        }
    }
    fn bit(self) -> u8 {
        match self {
            Purpose::Gaming => 1,
            Purpose::Office => 2,
            Purpose::Minimal => 4,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Risk {
    Safe,
    Medium,
    High,
}

impl Risk {
    pub fn label(self) -> &'static str {
        match self {
            Risk::Safe => "безпечно",
            Risk::Medium => "помірно",
            Risk::High => "ризик",
        }
    }
}

/// Факти про ПК (збирає read-only PowerShell у Центрі).
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub cpu: String,
    pub cores: u32,
    pub threads: u32,
    pub ram_mb: u64,
    pub gpu: String,
    pub os: String,
    pub build: u32,
    pub ssd: bool,
    pub free_gb: u64,
    pub total_gb: u64,
    pub laptop: bool,
    pub vbs_on: bool,
    pub defender_on: bool,
    pub pagefile_mb: u64,
    pub startup_count: u32,
    pub winget: bool,
    pub apps: Vec<String>,
}

/// Розбирає текст `key=value` (по рядку). Невідомі й зламані рядки пропускає.
pub fn parse_facts(text: &str) -> Facts {
    let mut f = Facts::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let num = || v.parse::<u64>().unwrap_or(0);
        let flag = || matches!(v, "1" | "true" | "True" | "yes");
        match k {
            "cpu" => f.cpu = v.to_string(),
            "cores" => f.cores = num() as u32,
            "threads" => f.threads = num() as u32,
            "ram_mb" => f.ram_mb = num(),
            "gpu" => f.gpu = v.to_string(),
            "os" => f.os = v.to_string(),
            "build" => f.build = num() as u32,
            "ssd" => f.ssd = flag(),
            "free_gb" => f.free_gb = num(),
            "total_gb" => f.total_gb = num(),
            "laptop" => f.laptop = flag(),
            "vbs" => f.vbs_on = flag(),
            "defender" => f.defender_on = flag(),
            "pagefile_mb" => f.pagefile_mb = num(),
            "startup" => f.startup_count = num() as u32,
            "winget" => f.winget = flag(),
            "app" => {
                if !v.is_empty() {
                    f.apps.push(v.to_lowercase())
                }
            }
            _ => {}
        }
    }
    f
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vendor {
    Amd,
    Nvidia,
    Intel,
    Unknown,
}

impl Facts {
    pub fn gpu_vendor(&self) -> Vendor {
        let g = self.gpu.to_lowercase();
        if g.contains("nvidia") || g.contains("geforce") || g.contains("rtx") || g.contains("gtx") {
            Vendor::Nvidia
        } else if g.contains("amd") || g.contains("radeon") {
            Vendor::Amd
        } else if g.contains("intel") {
            Vendor::Intel
        } else {
            Vendor::Unknown
        }
    }
    pub fn ram_gb(&self) -> u64 {
        (self.ram_mb + 512) / 1024
    }
    pub fn low_ram(&self) -> bool {
        self.ram_mb > 0 && self.ram_mb <= 8300
    }
    pub fn has_app(&self, keywords: &[&str]) -> bool {
        self.apps
            .iter()
            .any(|a| keywords.iter().any(|k| a.contains(&k.to_lowercase())))
    }
}

// ---------- Налаштування Windows ----------

pub struct Def {
    pub key: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    pub what: &'static str,
    /// (значення для WindowsSetup.ps1, підпис)
    pub opts: &'static [(&'static str, &'static str)],
}

const SKIP: (&str, &str) = ("None", "Пропустити");

pub const DEFS: &[Def] = &[
    Def { key: "BackupMode", title: "Резервна копія перед змінами", group: "Безпека", what: "Зберігає списки програм, служб і мережі, щоб можна було повернути.", opts: &[("Basic", "Базова"), ("Full", "Повна (з драйверами)"), SKIP] },
    Def { key: "SecurityMode", title: "Додаткова безпека", group: "Безпека", what: "Вимикає старі небезпечні протоколи (SMBv1, LLMNR, WPAD), автозапуск зі змінних носіїв.", opts: &[("Basic", "Увімкнути"), SKIP] },
    Def { key: "DefenderMode", title: "Захисник Windows", group: "Безпека", what: "Light — менше навантаження; Off — повністю вимикає захист у реальному часі.", opts: &[("Light", "Легкий режим"), ("Off", "Вимкнути захист"), SKIP] },
    Def { key: "DefenderGamesMode", title: "Теки ігор у виключення Захисника", group: "Безпека", what: "Захисник не скануватиме теки Steam/Epic/GOG: менше фризів, але ці теки без перевірки.", opts: &[("Yes", "Додати"), ("No", "Ні")] },
    Def { key: "VbsMode", title: "Ізоляція ядра (VBS)", group: "Безпека", what: "Вимкнення дає трохи більше FPS на слабкому CPU, але послаблює захист ядра.", opts: &[("Off", "Вимкнути"), SKIP] },
    Def { key: "UpdateMode", title: "Оновлення Windows", group: "Безпека", what: "Security відкладає великі оновлення на рік, але ставить виправлення безпеки.", opts: &[("Security", "Лише безпека"), ("Default", "Стандартно"), SKIP] },
    Def { key: "TelemetryMode", title: "Телеметрія", group: "Приватність", what: "Full: політики, служби, завдання, реклама. Aggressive: ще й домени телеметрії в hosts, хмара Defender, журнал активності, пошук Bing, пропозиції.", opts: &[("Full", "Вимкнути максимально"), ("Aggressive", "Агресивно"), SKIP] },
    Def { key: "BrowserMode", title: "Політики Edge/Chrome", group: "Приватність", what: "Вимикає телеметрію браузерів; браузер покаже «Керується організацією».", opts: &[("Basic", "Застосувати"), SKIP] },
    Def { key: "GamingMode", title: "Ігрові оптимізації", group: "Продуктивність", what: "Режим гри, планувальник, фонові записи Xbox. Advanced додає спірні твіки.", opts: &[("Basic", "Безпечні"), ("Advanced", "Розширені"), SKIP] },
    Def { key: "GamePrefsMode", title: "Налаштування ігор (GPU, пріоритет)", group: "Продуктивність", what: "Прописує дискретний GPU і пріоритет для знайдених ігор.", opts: &[("Auto", "Авто"), SKIP] },
    Def { key: "UiMode", title: "Інтерфейс Windows", group: "Продуктивність", what: "Performance вимикає анімації та прозорість: легше слабкому ПК.", opts: &[("Basic", "Зручність"), ("Performance", "Швидкодія"), SKIP] },
    Def { key: "MemoryMode", title: "Пам'ять: svchost / стиснення", group: "Продуктивність", what: "Зменшує число служб і вимикає стиснення пам'яті. Діє після перезавантаження.", opts: &[("Svchost", "svchost"), ("Compression", "Стиснення"), ("Both", "Обидва"), SKIP] },
    Def { key: "PagefileMode", title: "Файл підкачки", group: "Продуктивність", what: "Фіксований розмір за обсягом ОЗП. Діє після перезавантаження.", opts: &[("Auto", "Windows сама"), ("Smart", "Розумний"), SKIP] },
    Def { key: "NetworkMode", title: "Мережа (TCP/QoS)", group: "Мережа", what: "Безпечні параметри TCP; Advanced додає скидання Winsock, вимкнення EEE/Teredo.", opts: &[("Basic", "Безпечні"), ("Advanced", "Розширені"), SKIP] },
    Def { key: "NetworkDns", title: "DNS", group: "Мережа", what: "Auto вимірює й обирає найшвидший DNS.", opts: &[("Auto", "Авто"), ("Cloudflare", "Cloudflare"), ("Google", "Google"), ("Quad9", "Quad9"), ("Keep", "Не міняти")] },
    Def { key: "RuntimesMode", title: "Бібліотеки (DirectX, VC++, .NET)", group: "Система", what: "Потрібні більшості ігор і програм.", opts: &[("Default", "Рекомендований набір"), ("All", "Усе"), SKIP] },
    Def { key: "CleanupMode", title: "Очищення від сміття", group: "Обслуговування", what: "Safe — кеші й тимчасові файли; Deep — ще Windows.old і журнали (незворотно).", opts: &[("Safe", "Безпечно"), ("Deep", "Глибоко"), SKIP] },
    Def { key: "MaintenanceMode", title: "Обслуговування диска", group: "Обслуговування", what: "Quick — перевірка диска й TRIM; Full — ще SFC/DISM/chkdsk (до 40 хв).", opts: &[("Quick", "Швидке"), ("Full", "Повне"), SKIP] },
    Def { key: "AutostartMode", title: "Автозавантаження", group: "Обслуговування", what: "Manage дає обрати, що вимкнути (оборотно).", opts: &[("Show", "Лише показати"), ("Manage", "Обрати"), SKIP] },
    Def { key: "StyleMode", title: "Оформлення Windows", group: "Вигляд", what: "Темна тема, панель завдань, шпалери — справа смаку.", opts: &[("Dark", "Темний мінімалізм"), SKIP] },
    Def { key: "MiscMode", title: "Дрібна зручність", group: "Вигляд", what: "Без залипання клавіш, Alt+Tab лише вікна, без ШІ у пошуку.", opts: &[("Basic", "Застосувати"), SKIP] },
    Def { key: "Win11Mode", title: "Windows 11: ШІ, віджети, реклама", group: "Вигляд", what: "Вимикає Copilot, Recall, аналіз даних ШІ, віджети, чат на панелі завдань і рекламні пропозиції. Лише для Windows 11.", opts: &[("Basic", "Вимкнути"), SKIP] },
    Def { key: "BiosReportMode", title: "Звіт про BIOS/UEFI", group: "Звіти", what: "Лише перегляд (XMP, Secure Boot, версія).", opts: &[("Show", "Показати"), SKIP] },
    Def { key: "StabilityReportMode", title: "Звіт про стабільність", group: "Звіти", what: "Збої й помилки диска за 30 днів. Лише перегляд.", opts: &[("Show", "Показати"), SKIP] },
    Def { key: "DiskHealthMode", title: "Здоров'я дисків", group: "Звіти", what: "Знос, температура, TRIM, вільне місце. Лише перегляд.", opts: &[("Show", "Показати"), SKIP] },
    Def { key: "PowerReportMode", title: "Звіт про живлення", group: "Звіти", what: "Знос батареї ноутбука.", opts: &[("Basic", "Базовий"), SKIP] },
    Def { key: "DupGamesMode", title: "Дублікати ігор Steam", group: "Звіти", what: "Знаходить ігри у двох бібліотеках. Нічого не видаляє.", opts: &[("Show", "Показати"), SKIP] },
    Def { key: "ComponentsMode", title: "Sandbox, WSL, Hyper-V", group: "Система", what: "Hyper-V може заважати іграм з античітом.", opts: &[("Sandbox", "Sandbox"), ("Wsl", "WSL"), SKIP] },
    Def { key: "FixesMode", title: "Виправлення Windows Update / мережі", group: "Система", what: "Лише коли є проблеми.", opts: &[("Update", "Update"), ("Network", "Мережа"), ("Both", "Обидва"), SKIP] },
    Def { key: "UpgradeMode", title: "Оновити встановлені програми", group: "Система", what: "winget оновить усе встановлене.", opts: &[("All", "Усе"), SKIP] },
];

pub fn def(key: &str) -> Option<&'static Def> {
    DEFS.iter().find(|d| d.key == key)
}

/// Ризик конкретного значення.
pub fn risk(key: &str, value: &str) -> Risk {
    match (key, value) {
        (_, "None") | (_, "Keep") | (_, "No") => Risk::Safe,
        ("DefenderMode", "Off") | ("VbsMode", "Off") => Risk::High,
        ("DefenderMode", _) | ("MemoryMode", _) | ("PagefileMode", _) | ("DefenderGamesMode", _) => Risk::High,
        ("ComponentsMode", _) | ("GamingMode", "Advanced") | ("NetworkMode", "Advanced") => Risk::Medium,
        ("CleanupMode", "Deep") | ("MaintenanceMode", "Full") | ("UpdateMode", _) => Risk::Medium,
        ("TelemetryMode", "Aggressive") => Risk::High,
        ("Win11Mode", _) => Risk::Medium,
        ("TelemetryMode", _) | ("BrowserMode", _) | ("UiMode", "Performance") | ("AutostartMode", "Manage") => Risk::Medium,
        ("GamePrefsMode", _) | ("FixesMode", _) | ("UpgradeMode", _) | ("NetworkDns", _) => Risk::Medium,
        _ => Risk::Safe,
    }
}

#[derive(Clone, Debug)]
pub struct Rec {
    pub key: &'static str,
    pub value: &'static str,
    pub why: String,
    pub impact: &'static str,
}

fn r(key: &'static str, value: &'static str, why: impl Into<String>, impact: &'static str) -> Rec {
    Rec { key, value, why: why.into(), impact }
}

/// Рекомендації для всіх налаштувань. Значення завжди з `DEFS`.
pub fn recommend(f: &Facts, p: Purpose) -> Vec<Rec> {
    let g = p == Purpose::Gaming;
    let min = p == Purpose::Minimal;
    let mut v = Vec::new();
    v.push(r("BackupMode", if min { "Basic" } else { "Basic" }, "Перед будь-якими змінами залишається дорога назад.", "Кілька секунд, нічого не змінює."));
    v.push(r("SecurityMode", if min { "None" } else { "Basic" }, "Закриває старі протоколи, які сучасним програмам не потрібні.", "Помітного впливу на швидкість немає."));
    v.push(r("DefenderMode", "None", "Захист у реальному часі краще лишити: Захисник на сучасному ПК майже не гальмує.", "Без змін."));
    v.push(r("DefenderGamesMode", "No", "Потрібно лише разом із режимом Light; теки ігор краще скануватися.", "Без змін."));
    let vbs = if f.vbs_on { "VBS зараз увімкнено, але вимикати його вручну варто лише свідомо." } else { "VBS не активний, чіпати нічого." };
    v.push(r("VbsMode", "None", vbs, "Без змін."));
    v.push(r("UpdateMode", "None", "Політику оновлень краще не чіпати без потреби.", "Без змін."));
    v.push(r("TelemetryMode", if min { "None" } else { "Aggressive" }, "Ваше правило: вимкнути всю телеметрію. Aggressive додає блокування доменів у hosts і вимкнення хмарного захисту Defender (трохи знижує безпеку), усе відкочується.", "Менше фонових служб і мережевих запитів."));
    v.push(r("BrowserMode", "None", "Політики дають банер «Керується організацією» — домашньому ПК це зайве.", "Без змін."));
    let gaming = if g && !f.laptop { "Basic" } else { "None" };
    let gw = if g && f.laptop { "Ноутбук: агресивні ігрові твіки скорочують автономність і гріють." } else if g { "Безпечні ігрові налаштування Windows. «Розширені» свідомо не пропоную." } else { "ПК не ігровий." };
    v.push(r("GamingMode", gaming, gw, "Трохи стабільніший кадровий час."));
    v.push(r("GamePrefsMode", "None", "Налаштування ігор RustOS не чіпає (ваше правило).", "Без змін."));
    let (ui, uiw) = if min { ("None", "Мінімум змін.".to_string()) } else if g && f.low_ram() { ("Performance", format!("{} ГБ ОЗП: без анімацій і прозорості більше пам'яті й GPU лишається грі.", f.ram_gb())) } else { ("Basic", "Безпечні зручні налаштування.".to_string()) };
    v.push(r("UiMode", ui, uiw, "Легший робочий стіл."));
    let mem_why = if f.low_ram() { format!("{} ГБ ОЗП — варіант є, але він ризиковий, тому лишаю на ваш розсуд.", f.ram_gb()) } else { "ОЗП достатньо, змін не потрібно.".to_string() };
    v.push(r("MemoryMode", "None", mem_why, "Без змін."));
    let pf = if f.pagefile_mb > 0 { format!("Зараз підкачка {} МБ. Змінюємо лише після спільного огляду.", f.pagefile_mb) } else { "Змінюємо лише після спільного огляду.".to_string() };
    v.push(r("PagefileMode", "None", pf, "Без змін."));
    v.push(r("NetworkMode", if g { "Basic" } else { "None" }, if g { "Безпечні параметри TCP для онлайн-ігор." } else { "Мережа працює штатно." }, "Трохи стабільніший пінг."));
    v.push(r("NetworkDns", if g { "Auto" } else { "Keep" }, if g { "Обирається найшвидший DNS саме для вашого провайдера." } else { "DNS не чіпаємо." }, "Швидше відкриваються адреси."));
    v.push(r("RuntimesMode", "Default", "Без DirectX/VC++ частина ігор і програм не запуститься.", "Лише додає бібліотеки."));
    let deep = f.free_gb > 0 && f.free_gb < 20;
    v.push(r("CleanupMode", if deep { "Deep" } else { "Safe" }, if deep { format!("Вільно лише {} ГБ — глибоке очищення дасть місце. Воно незворотне.", f.free_gb) } else { "Прибирає лише кеші й тимчасові файли.".to_string() }, "Звільняє місце."));
    v.push(r("MaintenanceMode", "Quick", if f.ssd { "SSD: перевірка і TRIM, без дефрагментації." } else { "HDD: перевірка й дефрагментація." }, "Кілька хвилин."));
    let many = f.startup_count > 12;
    v.push(r("AutostartMode", if many { "Manage" } else { "Show" }, if many { format!("В автозавантаженні {} програм — є що вимкнути (оборотно).", f.startup_count) } else { "Автозавантаження в нормі — лише покажемо.".to_string() }, "Швидший вхід у Windows."));
    v.push(r("StyleMode", "None", "Оформлення — особистий смак; не змінюю без запиту.", "Без змін."));
    v.push(r("MiscMode", if min { "None" } else { "Basic" }, "Дрібні зручності без впливу на систему.", "Без змін швидкодії."));
    let w11 = f.build >= 22000;
    v.push(r("Win11Mode", if w11 && !min { "Basic" } else { "None" }, if w11 { "Windows 11: прибирає ШІ-функції, віджети й рекламу. Усе повертається відкатом." } else { "Це не Windows 11, розділ не потрібен." }, "Менше фонових процесів і менше розсіювання."));
    v.push(r("BiosReportMode", "Show", "Покаже, чи ввімкнено XMP і Secure Boot. Нічого не змінює.", "Лише звіт."));
    v.push(r("StabilityReportMode", "Show", "Покаже збої та помилки диска за 30 днів.", "Лише звіт."));
    v.push(r("DiskHealthMode", "Show", "Знос і температура дисків. Нічого не змінює.", "Лише звіт."));
    v.push(r("PowerReportMode", if f.laptop { "Basic" } else { "None" }, if f.laptop { "Ноутбук: перевіримо знос батареї." } else { "Стаціонарний ПК — батареї немає." }, "Лише звіт."));
    v.push(r("DupGamesMode", if g { "Show" } else { "None" }, "Знайде ігри, що лежать у двох бібліотеках.", "Лише звіт."));
    v.push(r("ComponentsMode", "None", "Hyper-V і подібне може заважати античітам.", "Без змін."));
    v.push(r("FixesMode", "None", "Виправлення потрібні лише за наявності проблем.", "Без змін."));
    v.push(r("UpgradeMode", "None", "Програми оновлюємо окремо, на вибір.", "Без змін."));
    v
}

/// Загальні поради за залізом (не налаштування й не програми).
pub fn hints(f: &Facts) -> Vec<String> {
    let mut h = Vec::new();
    match f.gpu_vendor() {
        Vendor::Amd => h.push(format!("Відеокарта: {}. Свіжий драйвер — з amd.com (Adrenalin).", f.gpu)),
        Vendor::Nvidia => h.push(format!("Відеокарта: {}. Свіжий драйвер — NVIDIA App.", f.gpu)),
        Vendor::Intel => h.push(format!("Відеокарта: {} (вбудована). Дискретної немає, ігри будуть слабкими.", f.gpu)),
        Vendor::Unknown => {}
    }
    if f.low_ram() {
        h.push(format!("ОЗП {} ГБ: найбільший приріст у іграх дасть друга планка.", f.ram_gb()));
    }
    if !f.ssd && f.total_gb > 0 {
        h.push("Системний диск не SSD: перехід на SSD помітно пришвидшить Windows.".to_string());
    }
    if f.free_gb > 0 && f.free_gb < 20 {
        h.push(format!("На системному диску лише {} ГБ вільно: це гальмує Windows.", f.free_gb));
    }
    if f.build > 0 && f.build < 19045 && f.build >= 10240 {
        h.push("Збірка Windows застаріла, варто оновитись.".to_string());
    }
    if f.build > 0 && f.build < 22000 {
        h.push("Для переходу на Windows 11 потрібні UEFI, Secure Boot і TPM 2.0 (звіт BIOS у майстрі їх покаже) та 4+ ГБ ОЗП; на 8 ГБ вона буде дещо більше завантажена.".to_string());
    }
    if !f.winget {
        h.push("winget не знайдено: встановлення програм може не спрацювати (оновіть «Інсталятор додатків» у Microsoft Store).".to_string());
    }
    h
}

// ---------- Програми ----------

pub struct AppDef {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub what: &'static str,
    /// Для кого рекомендовано (біти Gaming=1, Office=2, Minimal=4).
    pub rec: u8,
    pub why: &'static str,
    /// Ключові слова імені в списку встановлених (нижній регістр).
    pub keys: &'static [&'static str],
}

const G: u8 = 1;
const O: u8 = 2;
const M: u8 = 4;

pub const APPS: &[AppDef] = &[
    AppDef { id: "7zip.7zip", name: "7-Zip", group: "Система", what: "Архіватор, відкриває майже все.", rec: G | O | M, why: "Потрібен кожному, безкоштовний і легкий.", keys: &["7-zip"] },
    AppDef { id: "voidtools.Everything", name: "Everything", group: "Система", what: "Миттєвий пошук файлів.", rec: G | O, why: "Знаходить файл за секунду на будь-якому диску.", keys: &["everything"] },
    AppDef { id: "Microsoft.PowerToys", name: "PowerToys", group: "Система", what: "Набір утиліт від Microsoft.", rec: O, why: "Зручні вікна, масове перейменування, швидкий запуск.", keys: &["powertoys"] },
    AppDef { id: "Microsoft.WindowsTerminal", name: "Windows Terminal", group: "Система", what: "Сучасний термінал.", rec: 0, why: "", keys: &["windows terminal"] },
    AppDef { id: "RARLab.WinRAR", name: "WinRAR", group: "Система", what: "Архіватор RAR.", rec: 0, why: "", keys: &["winrar"] },
    AppDef { id: "Rufus.Rufus", name: "Rufus", group: "Система", what: "Створення завантажувальних флешок.", rec: 0, why: "", keys: &["rufus"] },
    AppDef { id: "BitSum.ProcessLasso", name: "Process Lasso", group: "Система", what: "Керування пріоритетами процесів.", rec: 0, why: "", keys: &["process lasso"] },
    AppDef { id: "Mozilla.Firefox", name: "Firefox", group: "Браузери", what: "Браузер, помірно ставиться до ОЗП.", rec: G | O, why: "Нормальний вибір, коли ОЗП небагато.", keys: &["firefox"] },
    AppDef { id: "Google.Chrome", name: "Chrome", group: "Браузери", what: "Найпоширеніший браузер.", rec: 0, why: "", keys: &["google chrome"] },
    AppDef { id: "Brave.Brave", name: "Brave", group: "Браузери", what: "Chromium з блокуванням реклами.", rec: 0, why: "", keys: &["brave"] },
    AppDef { id: "VideoLAN.VLC", name: "VLC", group: "Медіа та офіс", what: "Програє будь-яке відео й аудіо.", rec: G | O, why: "Відкриє будь-який формат без кодеків.", keys: &["vlc"] },
    AppDef { id: "Notepad++.Notepad++", name: "Notepad++", group: "Медіа та офіс", what: "Зручний текстовий редактор.", rec: O, why: "Легкий редактор для конфігів і нотаток.", keys: &["notepad++"] },
    AppDef { id: "SumatraPDF.SumatraPDF", name: "SumatraPDF", group: "Медіа та офіс", what: "Швидка читалка PDF.", rec: O, why: "Відкриває PDF миттєво, майже без пам'яті.", keys: &["sumatra"] },
    AppDef { id: "OBSProject.OBSStudio", name: "OBS Studio", group: "Медіа та офіс", what: "Запис і стрім екрана.", rec: 0, why: "", keys: &["obs studio"] },
    AppDef { id: "ShareX.ShareX", name: "ShareX", group: "Медіа та офіс", what: "Скріншоти й запис екрана.", rec: 0, why: "", keys: &["sharex"] },
    AppDef { id: "Git.Git", name: "Git", group: "Розробка", what: "Система контролю версій.", rec: 0, why: "", keys: &["git version", "git for windows"] },
    AppDef { id: "Microsoft.VisualStudioCode", name: "VS Code", group: "Розробка", what: "Редактор коду.", rec: 0, why: "", keys: &["visual studio code"] },
    AppDef { id: "Telegram.TelegramDesktop", name: "Telegram", group: "Спілкування", what: "Месенджер.", rec: O, why: "Звичний месенджер для листування.", keys: &["telegram"] },
    AppDef { id: "Discord.Discord", name: "Discord", group: "Спілкування", what: "Голосовий чат для ігор.", rec: G, why: "Голосовий зв'язок з командою.", keys: &["discord"] },
    AppDef { id: "Valve.Steam", name: "Steam", group: "Ігри", what: "Магазин і бібліотека ігор.", rec: G, why: "Основний ігровий лаунчер.", keys: &["steam"] },
    AppDef { id: "EpicGames.EpicGamesLauncher", name: "Epic Games", group: "Ігри", what: "Лаунчер Epic.", rec: 0, why: "", keys: &["epic games"] },
    AppDef { id: "GOG.Galaxy", name: "GOG Galaxy", group: "Ігри", what: "Лаунчер GOG.", rec: 0, why: "", keys: &["gog galaxy"] },
    AppDef { id: "qBittorrent.qBittorrent", name: "qBittorrent", group: "Ігри", what: "Торент-клієнт.", rec: 0, why: "", keys: &["qbittorrent"] },
    AppDef { id: "Guru3D.Afterburner", name: "MSI Afterburner", group: "Діагностика", what: "Моніторинг і розгін відеокарти.", rec: G, why: "Показує температуру й навантаження GPU в грі.", keys: &["afterburner"] },
    AppDef { id: "REALiX.HWiNFO", name: "HWiNFO", group: "Діагностика", what: "Точні датчики всього заліза.", rec: G | O, why: "Побачите температури й частоти, якщо щось гріється.", keys: &["hwinfo"] },
    AppDef { id: "CrystalDewWorld.CrystalDiskInfo", name: "CrystalDiskInfo", group: "Діагностика", what: "Здоров'я дисків (SMART).", rec: G | O, why: "Попередить, що диск виходить з ладу.", keys: &["crystaldiskinfo"] },
    AppDef { id: "TechPowerUp.GPU-Z", name: "GPU-Z", group: "Діагностика", what: "Відомості про відеокарту.", rec: 0, why: "", keys: &["gpu-z"] },
    AppDef { id: "JAM-Software.TreeSizeFree", name: "TreeSize Free", group: "Діагностика", what: "Що займає місце на диску.", rec: O, why: "Швидко покаже, куди зникло місце.", keys: &["treesize"] },
    AppDef { id: "Microsoft.Sysinternals.Autoruns", name: "Autoruns", group: "Діагностика", what: "Усе, що запускається з Windows.", rec: 0, why: "", keys: &["autoruns"] },
    AppDef { id: "Klocman.BulkCrapUninstaller", name: "Bulk Crap Uninstaller", group: "Діагностика", what: "Масове видалення програм.", rec: 0, why: "", keys: &["bulk crap"] },
    AppDef { id: "OCBase.OCCT.Personal", name: "OCCT", group: "Діагностика", what: "Стрес-тест CPU, GPU, пам'яті.", rec: 0, why: "", keys: &["occt"] },
    AppDef { id: "Bitwarden.Bitwarden", name: "Bitwarden", group: "Безпека", what: "Менеджер паролів.", rec: G | O, why: "Унікальні паролі без запам'ятовування.", keys: &["bitwarden"] },
    AppDef { id: "Malwarebytes.Malwarebytes", name: "Malwarebytes", group: "Безпека", what: "Додатковий сканер.", rec: 0, why: "", keys: &["malwarebytes"] },
    AppDef { id: "AnyDeskSoftwareGmbH.AnyDesk", name: "AnyDesk", group: "Інше", what: "Віддалений доступ.", rec: 0, why: "", keys: &["anydesk"] },
    AppDef { id: "RustDesk.RustDesk", name: "RustDesk", group: "Інше", what: "Віддалений доступ з відкритим кодом.", rec: 0, why: "", keys: &["rustdesk"] },
];

#[derive(Clone, Debug)]
pub struct AppAdvice {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub what: &'static str,
    pub why: String,
    pub recommended: bool,
    pub installed: bool,
    pub note: Option<&'static str>,
}

/// Програми з рекомендацією, поясненням і відміткою «вже встановлено».
pub fn advise_apps(f: &Facts, p: Purpose) -> Vec<AppAdvice> {
    let browser_present = f.has_app(&["firefox", "google chrome", "brave", "opera", "vivaldi"]);
    APPS.iter()
        .map(|a| {
            let installed = f.has_app(a.keys);
            let mut recommended = a.rec & p.bit() != 0;
            let mut why = a.why.to_string();
            let mut note = None;
            if a.id == "Mozilla.Firefox" && browser_present {
                recommended = false;
                why = "Браузер у вас уже є.".to_string();
            }
            if a.id == "Google.Chrome" {
                note = Some("Витрачає багато ОЗП");
            }
            if a.id == "BitSum.ProcessLasso" {
                note = Some("Конфліктує з BOOST за пріоритети");
            }
            if a.id == "Guru3D.Afterburner" && f.laptop {
                recommended = false;
            }
            if a.id == "Valve.Steam" && installed {
                why = "Вже встановлено.".to_string();
            }
            if installed {
                recommended = false;
            }
            AppAdvice { id: a.id, name: a.name, group: a.group, what: a.what, why, recommended, installed, note }
        })
        .collect()
}

// ---------- Конфіг для WindowsSetup.ps1 ----------

fn esc(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            c if (c as u32) < 0x20 => vec![' '],
            c => vec![c],
        })
        .collect()
}

/// Перевіряє, що значення допустиме для ключа.
pub fn is_valid(key: &str, value: &str) -> bool {
    def(key).map_or(false, |d| d.opts.iter().any(|(v, _)| *v == value))
}

/// JSON для `-ConfigFile`. Невалідні пари тихо відкидаються; `AppsMode` завжди None.
pub fn to_config_json(profile: Purpose, choices: &[(String, String)], dry_run: bool) -> String {
    let mut parts = vec!["\"AppsMode\":\"None\"".to_string()];
    for (k, v) in choices {
        if k != "AppsMode" && is_valid(k, v) {
            parts.push(format!("\"{}\":\"{}\"", esc(k), esc(v)));
        }
    }
    format!(
        "{{\"Profile\":\"{}\",\"DryRun\":{},\"Choices\":{{{}}}}}",
        profile.profile(),
        dry_run,
        parts.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Facts {
        parse_facts("cpu=Intel i3-9100F\ncores=4\nthreads=4\nram_mb=8142\ngpu=AMD Radeon RX 550\nbuild=19045\nssd=1\nfree_gb=120\nlaptop=0\nvbs=0\npagefile_mb=24576\nstartup=7\nwinget=1\napp=Steam\napp=Discord\napp=MSI Afterburner\napp=Mozilla Firefox\nbad line\n")
    }

    #[test]
    fn parses_facts() {
        let f = sample();
        assert_eq!(f.cores, 4);
        assert_eq!(f.ram_gb(), 8);
        assert!(f.low_ram() && f.ssd && !f.laptop);
        assert_eq!(f.gpu_vendor(), Vendor::Amd);
        assert!(f.has_app(&["steam"]));
        assert_eq!(f.apps.len(), 4);
    }

    #[test]
    fn all_recs_are_valid_and_cover_defs() {
        for p in [Purpose::Gaming, Purpose::Office, Purpose::Minimal] {
            for f in [sample(), Facts::default(), parse_facts("laptop=1\nfree_gb=10\nstartup=30")] {
                let recs = recommend(&f, p);
                for d in DEFS {
                    assert!(recs.iter().any(|r| r.key == d.key), "немає рекомендації для {}", d.key);
                }
                for r in &recs {
                    assert!(is_valid(r.key, r.value), "{}={}", r.key, r.value);
                    assert!(!r.why.is_empty());
                }
            }
        }
    }

    #[test]
    fn user_rules_are_respected() {
        for p in [Purpose::Gaming, Purpose::Office, Purpose::Minimal] {
            let recs = recommend(&sample(), p);
            let get = |k: &str| recs.iter().find(|r| r.key == k).unwrap().value;
            assert_eq!(get("GamePrefsMode"), "None");
            assert_eq!(get("PagefileMode"), "None");
            assert_eq!(get("VbsMode"), "None");
            assert_eq!(get("DefenderMode"), "None");
            assert_eq!(get("MemoryMode"), "None");
            for r in recs.iter().filter(|r| r.key != "TelemetryMode") {
                assert!(risk(r.key, r.value) <= Risk::Medium, "{}={} надто ризиковано", r.key, r.value);
            }
        }
    }

    #[test]
    fn gaming_vs_laptop_and_low_disk() {
        let g = recommend(&sample(), Purpose::Gaming);
        assert_eq!(g.iter().find(|r| r.key == "GamingMode").unwrap().value, "Basic");
        assert_eq!(g.iter().find(|r| r.key == "UiMode").unwrap().value, "Performance");
        let lap = recommend(&parse_facts("laptop=1\nram_mb=16000"), Purpose::Gaming);
        assert_eq!(lap.iter().find(|r| r.key == "GamingMode").unwrap().value, "None");
        assert_eq!(lap.iter().find(|r| r.key == "PowerReportMode").unwrap().value, "Basic");
        let low = recommend(&parse_facts("free_gb=8"), Purpose::Office);
        assert_eq!(low.iter().find(|r| r.key == "CleanupMode").unwrap().value, "Deep");
        let min = recommend(&sample(), Purpose::Minimal);
        assert_eq!(min.iter().find(|r| r.key == "GamingMode").unwrap().value, "None");
    }

    #[test]
    fn apps_advice() {
        let a = advise_apps(&sample(), Purpose::Gaming);
        let get = |id: &str| a.iter().find(|x| x.id == id).unwrap().clone();
        assert!(get("Valve.Steam").installed && !get("Valve.Steam").recommended);
        assert!(!get("Mozilla.Firefox").recommended, "браузер уже є");
        assert!(get("CrystalDewWorld.CrystalDiskInfo").recommended);
        assert!(!get("Google.Chrome").recommended);
        assert!(a.iter().filter(|x| x.recommended).all(|x| !x.why.is_empty()));
        let o = advise_apps(&parse_facts("ram_mb=16000"), Purpose::Office);
        assert!(o.iter().find(|x| x.id == "Mozilla.Firefox").unwrap().recommended);
        assert!(!o.iter().find(|x| x.id == "Discord.Discord").unwrap().recommended);
    }

    #[test]
    fn config_json_only_valid() {
        let c = vec![
            ("GamingMode".to_string(), "Basic".to_string()),
            ("GamingMode".to_string(), "Bogus".to_string()),
            ("Nope".to_string(), "None".to_string()),
            ("AppsMode".to_string(), "All".to_string()),
        ];
        let j = to_config_json(Purpose::Minimal, &c, true);
        assert_eq!(j, "{\"Profile\":\"Minimal\",\"DryRun\":true,\"Choices\":{\"AppsMode\":\"None\",\"GamingMode\":\"Basic\"}}");
    }

    #[test]
    fn options_match_powershell_and_catalog() {
        let ps = std::fs::read_to_string("../../setup/WindowsSetup.ps1").expect("WindowsSetup.ps1");
        for d in DEFS {
            let line = ps
                .lines()
                .find(|l| l.trim_start().starts_with(&format!("{} = @(", d.key)))
                .unwrap_or_else(|| panic!("немає {} у ModeValues", d.key));
            for (v, _) in d.opts {
                assert!(line.contains(&format!("'{}'", v)), "{}: значення {} відсутнє у скрипті", d.key, v);
            }
        }
        let apps = std::fs::read_to_string("../../setup/Install-Apps.ps1").expect("Install-Apps.ps1");
        for a in APPS {
            assert!(apps.contains(a.id), "{} немає у каталозі Install-Apps", a.id);
        }
    }

    #[test]
    fn hints_for_sample() {
        let h = hints(&sample());
        assert!(h.iter().any(|s| s.contains("друга планка")));
        assert!(h.iter().any(|s| s.contains("amd.com")));
    }
}
