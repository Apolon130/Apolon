//! Ядро BOOST: режими, безпечний план змін, журнал відкату.
//!
//! Принципи:
//!  * чисте планування (`plan`) окремо від виконання (`apply`), усе перевіряється тестами;
//!  * кожна зміна журналюється на диск ДО виконання (write-ahead), тож після збою
//!    наступний запуск може все повернути (`recover`);
//!  * захищені процеси (система, античити, сама гра, список користувача) не чіпаються ніколи;
//!  * процеси ідентифікуються парою (pid, час старту), щоб не зачепити чужий процес після повторного використання pid.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

// ------------------------------------------------------------ базові типи

pub mod advice;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Idle,
    BelowNormal,
    Normal,
    AboveNormal,
    High,
    Realtime,
}

impl Priority {
    pub fn as_str(self) -> &'static str {
        match self {
            Priority::Idle => "idle",
            Priority::BelowNormal => "below",
            Priority::Normal => "normal",
            Priority::AboveNormal => "above",
            Priority::High => "high",
            Priority::Realtime => "realtime",
        }
    }
    pub fn parse(s: &str) -> Option<Priority> {
        Some(match s {
            "idle" => Priority::Idle,
            "below" => Priority::BelowNormal,
            "normal" => Priority::Normal,
            "above" => Priority::AboveNormal,
            "high" => Priority::High,
            "realtime" => Priority::Realtime,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proc {
    pub pid: u32,
    pub name: String,
    /// Час старту процесу (будь-які монотонні одиниці, головне, щоб однозначно ідентифікував процес).
    pub start: u64,
    pub priority: Priority,
    pub eco: bool,
    pub path: String,
    /// Поточна маска ядер процесу (0: невідома, тоді ядра не чіпаємо).
    pub affinity: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Svc {
    pub name: String,
    pub running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiPolicy {
    Keep,
    AutoHide,
    Suspend,
}

#[derive(Debug, Clone)]
pub struct ModeConfig {
    pub name: String,
    pub throttle: Vec<String>,
    /// Процеси, у яких стискаємо робочий набір (звільняє RAM для гри; нічого не ламає, відкату не потребує).
    pub trim: Vec<String>,
    /// Стискати пам'ять усіх фонових процесів (крім гри, системних, античитів і захищених).
    pub trim_all: bool,
    /// Процеси, які не стискаємо ніколи (оверлеї, запис, голос): після стискання вони підвантажують сторінки з диска просто в грі.
    pub trim_keep: Vec<String>,
    /// Мінімум робочого набору гри, МБ (0: вимкнено). Windows при нестачі RAM не обрізатиме гру нижче цього значення (відкат через журнал).
    pub game_min_ws_mb: u64,
    /// Вимкнути глибокі стани сну процесора в схемі «Висока продуктивність» на час BOOST (менше мікрозатримок, більше тепла; відкат через журнал).
    pub idle_disable: bool,
    /// Голосові програми: притримуємо м'яко (нижче звичайного, без режиму ефективності й без зниження пріоритету диска), щоб голос не хрипів.
    pub soft: Vec<String>,
    /// Стискати лише коли вільної пам'яті менше за це значення, МБ (0: завжди). Коли пам'яті вдосталь, стискання не дає виграшу, а лише читання з диска.
    pub trim_below_mb: u64,
    /// Перед запуском сам виміряти процеси й додатково притримати ті, що зараз навантажують CPU.
    pub auto_analyze: bool,
    /// Разом з автоаналізом м'яко закривати й програми, які аналіз вважає зайвими (типово вимкнено: рішення за користувачем).
    pub auto_close: bool,
    /// Притримані фонові процеси переносимо на ядро 0, щоб вони не заважали потокам гри (лише на 4+ ядрах; відкат через журнал).
    pub background_core: bool,
    /// Перед грою очистити кеш пам'яті Windows (standby list). Потрібні права адміністратора; відкату немає.
    pub purge_standby: bool,
    /// Притриманим фоновим процесам знизити пріоритет диска та пам'яті (при нестачі RAM вони вивантажуються першими; відкат через журнал).
    pub background_io: bool,
    /// Підвищити пріоритет самої гри (High або AboveNormal); `None`: гру не чіпаємо.
    pub game_priority: Option<Priority>,
    pub throttle_priority: Priority,
    pub eco_qos: bool,
    pub protect: Vec<String>,
    pub close: Vec<String>,
    pub stop_services: Vec<String>,
    pub high_performance_power: bool,
    pub ui: UiPolicy,
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

impl ModeConfig {
    /// «З чатом»: браузер і Discord лишаються працювати; браузер притримується, Discord м'яко (нижче звичайного, без режиму ефективності).
    pub fn social() -> Self {
        Self {
            name: "З чатом".into(),
            throttle: s(&["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "discord.exe"]),
            trim: s(&["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "steamwebhelper.exe", "epicwebhelper.exe"]),
            trim_all: false,
            trim_keep: s(&["gameoverlayui.exe", "obs64.exe", "obs32.exe", "radeonsoftware.exe", "amddvr.exe", "nvcontainer.exe", "nvidia share.exe", "nvsphelper64.exe", "voicemeeter.exe", "voicemeeter8x64.exe", "teamspeak3.exe", "ts3client_win64.exe"]),
            trim_below_mb: 2500,
            game_min_ws_mb: 0,
            idle_disable: false,
            soft: s(&["discord.exe", "teamspeak3.exe", "ts3client_win64.exe", "ts3client_win32.exe", "mumble.exe"]),
            auto_analyze: false,
            auto_close: false,
            background_core: false,
            purge_standby: false,
            background_io: false,
            game_priority: None,
            throttle_priority: Priority::BelowNormal,
            eco_qos: true,
            protect: vec![],
            close: vec![],
            stop_services: s(&["wuauserv", "WSearch", "DoSvc"]),
            high_performance_power: true,
            ui: UiPolicy::AutoHide,
        }
    }

    /// «Максимум»: усе фонове притримується сильніше, UI закривається. Список `close` задає користувач.
    pub fn max() -> Self {
        Self {
            name: "Максимум".into(),
            throttle: s(&["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "discord.exe", "onedrive.exe"]),
            trim: s(&["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "steamwebhelper.exe", "epicwebhelper.exe", "discord.exe", "onedrive.exe"]),
            trim_all: true,
            trim_keep: s(&["gameoverlayui.exe", "obs64.exe", "obs32.exe", "radeonsoftware.exe", "amddvr.exe", "nvcontainer.exe", "nvidia share.exe", "nvsphelper64.exe", "voicemeeter.exe", "voicemeeter8x64.exe", "teamspeak3.exe", "ts3client_win64.exe"]),
            trim_below_mb: 2500,
            game_min_ws_mb: 0,
            idle_disable: false,
            soft: s(&["discord.exe", "teamspeak3.exe", "ts3client_win64.exe", "ts3client_win32.exe", "mumble.exe"]),
            auto_analyze: true,
            auto_close: false,
            background_core: false,
            purge_standby: false,
            background_io: false,
            game_priority: Some(Priority::High),
            throttle_priority: Priority::Idle,
            eco_qos: true,
            protect: vec![],
            close: vec![],
            stop_services: s(&["wuauserv", "WSearch", "DoSvc", "SysMain", "BITS"]),
            high_performance_power: true,
            ui: UiPolicy::Suspend,
        }
    }
}

impl ModeConfig {
    /// «Ультра» (експериментальний): без стискання пам'яті (воно дає читання з диска), зате більше служб зупиняється,
    /// фон іде на idle + ядро 0 + низький пріоритет диска. Закриття програм лише зі списку користувача (`ultra.close`).
    pub fn ultra() -> Self {
        let mut m = Self::max();
        m.name = "Ультра (експеримент)".into();
        m.trim = vec![];
        m.trim_all = false;
        m.background_core = true;
        m.background_io = true;
        m.game_priority = Some(Priority::AboveNormal);
        m.game_min_ws_mb = 3072;
        m.idle_disable = true;
        m.stop_services = s(&["wuauserv", "WSearch", "DoSvc", "SysMain", "BITS", "DiagTrack", "Spooler", "MapsBroker"]);
        m
    }
}

// ------------------------------------------------------------ захист

/// Системні процеси, які BOOST не чіпає за жодних налаштувань.
pub const SYSTEM_DENY: &[&str] = &[
    "system", "registry", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe", "services.exe",
    "lsass.exe", "svchost.exe", "dwm.exe", "audiodg.exe", "explorer.exe", "fontdrvhost.exe",
    "sihost.exe", "ctfmon.exe", "taskmgr.exe", "msmpeng.exe", "rustos_init.exe", "rust_win_shell.exe",
    "rust_game_boost.exe", "rustos_boost.exe", "rustos_diag.exe", "rustos_games.exe", "rustos_center.exe",
    "rustos_tweaks.exe",
];

/// Античити: їх чіпати не можна (список неповний, лише відомі мені приклади).
pub const ANTICHEAT_DENY: &[&str] = &["easyanticheat.exe", "easyanticheat_eos.exe", "beservice.exe", "vgc.exe"];

fn in_list(list: &[String], name: &str) -> bool {
    let l = name.to_lowercase();
    list.iter().any(|x| x.to_lowercase() == l)
}

fn in_const(list: &[&str], name: &str) -> bool {
    let l = name.to_lowercase();
    list.iter().any(|x| *x == l)
}

fn protection(name: &str, game: Option<&str>, cfg: &ModeConfig) -> Option<&'static str> {
    if let Some(g) = game {
        if g.eq_ignore_ascii_case(name) {
            return Some("це сама гра");
        }
    }
    if in_const(SYSTEM_DENY, name) {
        return Some("системний процес");
    }
    if in_const(ANTICHEAT_DENY, name) {
        return Some("античит");
    }
    if in_list(&cfg.protect, name) {
        return Some("у списку захищених");
    }
    None
}

/// Прибирає зі плану стискання пам'яті, якщо вільної RAM достатньо (`trim_below_mb`). Повертає, скільки дій прибрано.
pub fn drop_trim_if_roomy(p: &mut Plan, cfg: &ModeConfig, avail_mb: u64) -> usize {
    if cfg.trim_below_mb == 0 || avail_mb == 0 || avail_mb < cfg.trim_below_mb {
        return 0;
    }
    let before = p.actions.len();
    p.actions.retain(|a| !matches!(a, Action::TrimMemory { .. }));
    before - p.actions.len()
}

// ------------------------------------------------------------ план

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    SetPriority { pid: u32, name: String, start: u64, from: Priority, to: Priority },
    SetEco { pid: u32, name: String, start: u64, from: bool },
    Close { pid: u32, name: String, start: u64, path: String },
    /// Стиснути робочий набір процесу. Відкату немає й не потрібно: сторінки підвантажаться за потреби.
    TrimMemory { pid: u32, name: String, start: u64 },
    /// Змінити маску ядер процесу (відкат: повернути `from`).
    SetAffinity { pid: u32, name: String, start: u64, from: u64, to: u64 },
    /// Знизити пріоритет диска й пам'яті процесу (попередні значення читаються під час застосування; відкат через журнал).
    LowerIoMem { pid: u32, name: String, start: u64 },
    /// Очистити кеш пам'яті Windows (standby list). Відкату немає: кеш наповниться знову.
    PurgeStandby,
    StopService { name: String },
    /// Мінімальний робочий набір гри (МБ). Попередні значення читаються під час застосування; відкат через журнал.
    GameWorkingSet { pid: u32, name: String, start: u64, min_mb: u64 },
    /// Вимкнути глибокий сон процесора в схемі `scheme` (відкат: повернути 0, типове значення).
    IdleDisable { scheme: String },
    SetPowerPlan { from: String, to: String },
    Ui(UiPolicy),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub actions: Vec<Action>,
    pub skipped: Vec<Skipped>,
}

pub fn plan(
    cfg: &ModeConfig,
    procs: &[Proc],
    services: &[Svc],
    power_plan: &str,
    high_perf_guid: &str,
    game: Option<&str>,
) -> Plan {
    let mut p = Plan::default();
    let note_skip = |p: &mut Plan, name: &str, reason: &str| {
        let item = Skipped { name: name.to_string(), reason: reason.to_string() };
        if !p.skipped.contains(&item) {
            p.skipped.push(item);
        }
    };

    for pr in procs {
        let wants_close = in_list(&cfg.close, &pr.name);
        let wants_throttle = in_list(&cfg.throttle, &pr.name);
        let wants_trim = in_list(&cfg.trim, &pr.name);
        if !wants_close && !wants_throttle && !wants_trim {
            // Явно захищені користувачем процеси показуємо у звіті, щоб було видно, що їх не чіпали.
            if in_list(&cfg.protect, &pr.name) {
                note_skip(&mut p, &pr.name, "у списку захищених");
                continue;
            }
            // «Стиснути все»: тихо беремо кожен незахищений процес (без шуму у списку пропущених).
            if cfg.trim_all && protection(&pr.name, game, cfg).is_none() && !in_list(&cfg.trim_keep, &pr.name) {
                p.actions.push(Action::TrimMemory { pid: pr.pid, name: pr.name.clone(), start: pr.start });
            }
            continue;
        }
        if let Some(reason) = protection(&pr.name, game, cfg) {
            note_skip(&mut p, &pr.name, reason);
            continue;
        }
        if wants_close {
            p.actions.push(Action::Close { pid: pr.pid, name: pr.name.clone(), start: pr.start, path: pr.path.clone() });
            continue;
        }
        if wants_trim && !in_list(&cfg.trim_keep, &pr.name) {
            p.actions.push(Action::TrimMemory { pid: pr.pid, name: pr.name.clone(), start: pr.start });
        }
        if !wants_throttle {
            continue;
        }
        let soft = in_list(&cfg.soft, &pr.name);
        let target = if soft && cfg.throttle_priority == Priority::Idle { Priority::BelowNormal } else { cfg.throttle_priority };
        if pr.priority != target {
            p.actions.push(Action::SetPriority {
                pid: pr.pid,
                name: pr.name.clone(),
                start: pr.start,
                from: pr.priority,
                to: target,
            });
        }
        if cfg.eco_qos && !pr.eco && !soft {
            p.actions.push(Action::SetEco { pid: pr.pid, name: pr.name.clone(), start: pr.start, from: pr.eco });
        }
        // Фон на ядро 0: лише коли ядер 4+ і ядро 0 зараз дозволене; інакше не чіпаємо.
        if cfg.background_core && pr.affinity.count_ones() >= 4 && pr.affinity & 1 == 1 {
            p.actions.push(Action::SetAffinity { pid: pr.pid, name: pr.name.clone(), start: pr.start, from: pr.affinity, to: 1 });
        }
        if cfg.background_io && !soft {
            p.actions.push(Action::LowerIoMem { pid: pr.pid, name: pr.name.clone(), start: pr.start });
        }
    }

    // Сама гра: підвищуємо пріоритет (відкат через журнал). Realtime не дозволяємо.
    if let (Some(g), Some(target)) = (game, cfg.game_priority) {
        if matches!(target, Priority::High | Priority::AboveNormal) {
            for pr in procs.iter().filter(|x| x.name.eq_ignore_ascii_case(g)) {
                if pr.priority != target {
                    p.actions.push(Action::SetPriority { pid: pr.pid, name: pr.name.clone(), start: pr.start, from: pr.priority, to: target });
                }
            }
        }
    }

    if let (Some(g), true) = (game, cfg.game_min_ws_mb > 0) {
        for pr in procs.iter().filter(|x| x.name.eq_ignore_ascii_case(g)) {
            p.actions.push(Action::GameWorkingSet { pid: pr.pid, name: pr.name.clone(), start: pr.start, min_mb: cfg.game_min_ws_mb });
        }
    }

    for name in &cfg.stop_services {
        if services.iter().any(|sv| sv.name.eq_ignore_ascii_case(name) && sv.running) {
            p.actions.push(Action::StopService { name: name.clone() });
        }
    }

    if cfg.high_performance_power && !power_plan.eq_ignore_ascii_case(high_perf_guid) {
        p.actions.push(Action::SetPowerPlan { from: power_plan.to_string(), to: high_perf_guid.to_string() });
    }

    if cfg.idle_disable && cfg.high_performance_power {
        p.actions.push(Action::IdleDisable { scheme: high_perf_guid.to_string() });
    }

    if cfg.purge_standby {
        p.actions.push(Action::PurgeStandby);
    }

    p.actions.push(Action::Ui(cfg.ui));
    p
}

// ------------------------------------------------------------ журнал відкату

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undo {
    Priority { pid: u32, name: String, start: u64, to: Priority },
    Eco { pid: u32, name: String, start: u64, to: bool },
    Affinity { pid: u32, name: String, start: u64, to: u64 },
    IoMem { pid: u32, name: String, start: u64, io: u32, mem: u32 },
    StartService { name: String },
    PowerPlan { guid: String },
    /// Повернути розмір робочого набору процесу (байти).
    WorkingSet { pid: u32, name: String, start: u64, min: u64, max: u64 },
    IdleEnable { scheme: String },
    Relaunch { path: String },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Journal {
    pub mode: String,
    pub entries: Vec<Undo>,
}

fn esc(x: &str) -> String {
    let mut o = String::with_capacity(x.len());
    for c in x.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            _ => o.push(c),
        }
    }
    o
}

fn unesc(x: &str) -> String {
    let mut o = String::with_capacity(x.len());
    let mut it = x.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('t') => o.push('\t'),
                Some('n') => o.push('\n'),
                Some('r') => o.push('\r'),
                Some('\\') => o.push('\\'),
                Some(other) => {
                    o.push('\\');
                    o.push(other)
                }
                None => o.push('\\'),
            }
        } else {
            o.push(c);
        }
    }
    o
}

impl Journal {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn to_text(&self) -> String {
        let mut t = String::from("RUSTOS-BOOST-JOURNAL\t1\n");
        t.push_str(&format!("M\t{}\n", esc(&self.mode)));
        for e in &self.entries {
            match e {
                Undo::Priority { pid, name, start, to } => {
                    t.push_str(&format!("P\t{pid}\t{}\t{start}\t{}\n", esc(name), to.as_str()))
                }
                Undo::Eco { pid, name, start, to } => {
                    t.push_str(&format!("E\t{pid}\t{}\t{start}\t{}\n", esc(name), if *to { 1 } else { 0 }))
                }
                Undo::Affinity { pid, name, start, to } => {
                    t.push_str(&format!("A\t{pid}\t{}\t{start}\t{to}\n", esc(name)))
                }
                Undo::IoMem { pid, name, start, io, mem } => {
                    t.push_str(&format!("I\t{pid}\t{}\t{start}\t{io}\t{mem}\n", esc(name)))
                }
                Undo::StartService { name } => t.push_str(&format!("S\t{}\n", esc(name))),
                Undo::PowerPlan { guid } => t.push_str(&format!("W\t{}\n", esc(guid))),
                Undo::WorkingSet { pid, name, start, min, max } => {
                    t.push_str(&format!("Q\t{pid}\t{}\t{start}\t{min}\t{max}\n", esc(name)))
                }
                Undo::IdleEnable { scheme } => t.push_str(&format!("D\t{}\n", esc(scheme))),
                Undo::Relaunch { path } => t.push_str(&format!("R\t{}\n", esc(path))),
            }
        }
        t
    }

    /// Розбирає журнал; пошкоджені рядки пропускає і повертає їх кількість.
    pub fn parse(text: &str) -> (Journal, usize) {
        let mut j = Journal::default();
        let mut bad = 0usize;
        let mut lines = text.lines();
        match lines.next() {
            Some(h) if h.starts_with("RUSTOS-BOOST-JOURNAL") => {}
            Some(_) => return (j, 1),
            None => return (j, 0),
        }
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            let parsed: Option<()> = (|| {
                match f.as_slice() {
                    ["M", m] => j.mode = unesc(m),
                    ["P", pid, name, start, pr] => j.entries.push(Undo::Priority {
                        pid: pid.parse().ok()?,
                        name: unesc(name),
                        start: start.parse().ok()?,
                        to: Priority::parse(pr)?,
                    }),
                    ["E", pid, name, start, v] => j.entries.push(Undo::Eco {
                        pid: pid.parse().ok()?,
                        name: unesc(name),
                        start: start.parse().ok()?,
                        to: *v == "1",
                    }),
                    ["A", pid, name, start, mask] => j.entries.push(Undo::Affinity {
                        pid: pid.parse().ok()?,
                        name: unesc(name),
                        start: start.parse().ok()?,
                        to: mask.parse().ok()?,
                    }),
                    ["I", pid, name, start, io, mem] => j.entries.push(Undo::IoMem {
                        pid: pid.parse().ok()?,
                        name: unesc(name),
                        start: start.parse().ok()?,
                        io: io.parse().ok()?,
                        mem: mem.parse().ok()?,
                    }),
                    ["S", name] => j.entries.push(Undo::StartService { name: unesc(name) }),
                    ["W", g] => j.entries.push(Undo::PowerPlan { guid: unesc(g) }),
                    ["Q", pid, name, start, min, max] => j.entries.push(Undo::WorkingSet {
                        pid: pid.parse().ok()?,
                        name: unesc(name),
                        start: start.parse().ok()?,
                        min: min.parse().ok()?,
                        max: max.parse().ok()?,
                    }),
                    ["D", s] => j.entries.push(Undo::IdleEnable { scheme: unesc(s) }),
                    ["R", p] => j.entries.push(Undo::Relaunch { path: unesc(p) }),
                    _ => return None,
                }
                Some(())
            })();
            if parsed.is_none() {
                bad += 1;
            }
        }
        (j, bad)
    }
}

/// Атомарний запис: у тимчасовий файл, потім перейменування.
pub fn save_journal(path: &Path, j: &Journal) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(j.to_text().as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

pub fn load_journal(path: &Path) -> Option<(Journal, usize)> {
    fs::read_to_string(path).ok().map(|t| Journal::parse(&t))
}

pub fn clear_journal(path: &Path) {
    let _ = fs::remove_file(path);
}

/// Журнал «застарілий», якщо його востаннє писали ДО останнього запуску системи:
/// тоді BOOST-сеанс обірвався перезавантаженням і зміни (план живлення, зупинені служби) лишилися.
/// `journal_mtime`, `now` — секунди Unix; `uptime` — скільки секунд працює система.
pub fn journal_is_stale(journal_mtime: u64, now: u64, uptime: u64) -> bool {
    let boot = now.saturating_sub(uptime);
    // Запас 5 с на неточність годинників.
    journal_mtime + 5 < boot
}

// ------------------------------------------------------------ виконання

/// Доступ до системи. Реалізація для Windows буде окремою; тут лише контракт (і підміна в тестах).
pub trait System {
    fn processes(&self) -> Vec<Proc>;
    fn services(&self) -> Vec<Svc>;
    fn power_plan(&self) -> String;
    /// Час старту процесу, або None, якщо його вже немає.
    fn proc_start(&self, pid: u32) -> Option<u64>;
    fn set_priority(&mut self, pid: u32, p: Priority) -> Result<(), String>;
    fn set_eco(&mut self, pid: u32, on: bool) -> Result<(), String>;
    /// М'яке закриття (без примусового завершення).
    fn close(&mut self, pid: u32) -> Result<(), String>;
    fn stop_service(&mut self, name: &str) -> Result<(), String>;
    fn start_service(&mut self, name: &str) -> Result<(), String>;
    fn set_power_plan(&mut self, guid: &str) -> Result<(), String>;
    /// Поточний (мінімум, максимум) робочого набору процесу, байти.
    fn get_working_set(&self, _pid: u32) -> Result<(u64, u64), String> {
        Err("не підтримується".into())
    }
    fn set_working_set(&mut self, _pid: u32, _min: u64, _max: u64) -> Result<(), String> {
        Err("не підтримується".into())
    }
    /// Вимкнути (true) або повернути (false) глибокий сон процесора в схемі.
    fn set_idle_disable(&mut self, _scheme: &str, _disable: bool) -> Result<(), String> {
        Err("не підтримується".into())
    }
    fn launch(&mut self, path: &str) -> Result<(), String>;
    /// Стиснути робочий набір процесу (за замовчуванням нічого не робить).
    fn trim_memory(&mut self, _pid: u32) -> Result<(), String> {
        Ok(())
    }
    /// Задати маску ядер процесу (за замовчуванням не підтримується).
    fn set_affinity(&mut self, _pid: u32, _mask: u64) -> Result<(), String> {
        Err("маска ядер не підтримується".into())
    }
    /// Поточні пріоритети (диск, пам'ять) процесу.
    fn get_io_mem(&self, _pid: u32) -> Result<(u32, u32), String> {
        Err("не підтримується".into())
    }
    fn set_io_mem(&mut self, _pid: u32, _io: u32, _mem: u32) -> Result<(), String> {
        Err("не підтримується".into())
    }
    /// Очистити кеш пам'яті Windows (за замовчуванням нічого не робить).
    fn purge_standby(&mut self) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
pub struct ApplyReport {
    pub applied: Vec<String>,
    pub failed: Vec<(String, String)>,
    /// Дії, пропущені, бо процес уже завершився або pid зайнятий іншим процесом.
    pub stale: usize,
    pub ui: Option<UiPolicy>,
}

/// Низький пріоритет диска (0 дуже низький, 1 низький, 2 звичайний) і пам'яті (1..7, 5 звичайний).
pub const LOW_IO: u32 = 1;
pub const LOW_MEM: u32 = 2;

pub fn describe(a: &Action) -> String {
    match a {
        Action::SetPriority { name, to, .. } => format!("пріоритет {name} -> {}", to.as_str()),
        Action::SetEco { name, .. } => format!("режим ефективності: {name}"),
        Action::Close { name, .. } => format!("закрити {name}"),
        Action::TrimMemory { name, .. } => format!("стиснути пам'ять: {name}"),
        Action::SetAffinity { name, .. } => format!("фон на ядро 0: {name}"),
        Action::LowerIoMem { name, .. } => format!("диск і пам'ять з низьким пріоритетом: {name}"),
        Action::PurgeStandby => "очистити кеш пам'яті Windows".to_string(),
        Action::StopService { name } => format!("зупинити службу {name}"),
        Action::GameWorkingSet { name, min_mb, .. } => format!("захистити пам'ять гри {name}: мінімум {min_mb} МБ"),
        Action::IdleDisable { .. } => "процесор без глибокого сну (схема живлення)".to_string(),
        Action::SetPowerPlan { to, .. } => format!("схема живлення -> {to}"),
        Action::Ui(p) => format!("панель: {p:?}"),
    }
}

/// Застосовує план. Запис у журнал і його збереження (`persist`) відбуваються ДО кожної зміни.
pub fn apply(
    sys: &mut dyn System,
    plan: &Plan,
    journal: &mut Journal,
    persist: &mut dyn FnMut(&Journal),
) -> ApplyReport {
    let mut rep = ApplyReport::default();
    for a in &plan.actions {
        let desc = describe(a);
        // (запис до журналу, виклик)
        let (undo, res): (Option<Undo>, Option<Result<(), String>>) = match a {
            Action::Ui(p) => {
                rep.ui = Some(*p);
                (None, None)
            }
            Action::SetPriority { pid, name, start, from, to } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                    continue;
                }
                journal.entries.push(Undo::Priority { pid: *pid, name: name.clone(), start: *start, to: *from });
                persist(journal);
                (Some(Undo::Priority { pid: *pid, name: name.clone(), start: *start, to: *from }), Some(sys.set_priority(*pid, *to)))
            }
            Action::SetEco { pid, name, start, from } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                    continue;
                }
                journal.entries.push(Undo::Eco { pid: *pid, name: name.clone(), start: *start, to: *from });
                persist(journal);
                (Some(Undo::Eco { pid: *pid, name: name.clone(), start: *start, to: *from }), Some(sys.set_eco(*pid, true)))
            }
            Action::Close { pid, start, path, .. } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                    continue;
                }
                journal.entries.push(Undo::Relaunch { path: path.clone() });
                persist(journal);
                (Some(Undo::Relaunch { path: path.clone() }), Some(sys.close(*pid)))
            }
            Action::SetAffinity { pid, name, start, from, to } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                    continue;
                }
                journal.entries.push(Undo::Affinity { pid: *pid, name: name.clone(), start: *start, to: *from });
                persist(journal);
                (Some(Undo::Affinity { pid: *pid, name: name.clone(), start: *start, to: *from }), Some(sys.set_affinity(*pid, *to)))
            }
            Action::LowerIoMem { pid, name, start } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                    continue;
                }
                // Поточні значення читаємо зараз: без них відкат неможливий, тож тоді нічого не міняємо.
                let Ok((io, mem)) = sys.get_io_mem(*pid) else { continue };
                if io <= LOW_IO && mem <= LOW_MEM {
                    continue;
                }
                let u = Undo::IoMem { pid: *pid, name: name.clone(), start: *start, io, mem };
                journal.entries.push(u.clone());
                persist(journal);
                (Some(u), Some(sys.set_io_mem(*pid, io.min(LOW_IO), mem.min(LOW_MEM))))
            }
            Action::PurgeStandby => (None, Some(sys.purge_standby())),
            Action::TrimMemory { pid, start, .. } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                    continue;
                }
                // Стиснення «найкращим зусиллям»: відмова доступу для частини процесів нормальна, шуму не робимо.
                match sys.trim_memory(*pid) {
                    Ok(()) => (None, Some(Ok(()))),
                    Err(_) => continue,
                }
            }
            Action::StopService { name } => {
                journal.entries.push(Undo::StartService { name: name.clone() });
                persist(journal);
                (Some(Undo::StartService { name: name.clone() }), Some(sys.stop_service(name)))
            }
            Action::GameWorkingSet { pid, name, start, min_mb } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                    continue;
                }
                // Попередні межі читаємо зараз: без них відкат неможливий, тож тоді нічого не міняємо.
                let Ok((cur_min, cur_max)) = sys.get_working_set(*pid) else { continue };
                let want = min_mb * 1_048_576;
                if cur_min >= want {
                    continue;
                }
                let new_max = cur_max.max(want + 512 * 1_048_576);
                let u = Undo::WorkingSet { pid: *pid, name: name.clone(), start: *start, min: cur_min, max: cur_max };
                journal.entries.push(u.clone());
                persist(journal);
                (Some(u), Some(sys.set_working_set(*pid, want, new_max)))
            }
            Action::IdleDisable { scheme } => {
                let u = Undo::IdleEnable { scheme: scheme.clone() };
                journal.entries.push(u.clone());
                persist(journal);
                (Some(u), Some(sys.set_idle_disable(scheme, true)))
            }
            Action::SetPowerPlan { from, to } => {
                journal.entries.push(Undo::PowerPlan { guid: from.clone() });
                persist(journal);
                (Some(Undo::PowerPlan { guid: from.clone() }), Some(sys.set_power_plan(to)))
            }
        };
        match (undo, res) {
            (_, Some(Ok(()))) => rep.applied.push(desc),
            (Some(u), Some(Err(e))) => {
                // Змін не відбулося: прибираємо щойно записаний рядок відкату.
                if journal.entries.last() == Some(&u) {
                    journal.entries.pop();
                    persist(journal);
                }
                rep.failed.push((desc, e));
            }
            _ => {}
        }
    }
    rep
}

#[derive(Debug, Clone, Default)]
pub struct RevertReport {
    pub restored: usize,
    pub stale: usize,
    pub failed: Vec<(String, String)>,
}

/// Повертає все, як було, у зворотному порядку. Після кожного кроку журнал зберігається,
/// тож перервану відміну можна продовжити. Повторний виклик безпечний (журнал порожній).
pub fn revert(
    sys: &mut dyn System,
    journal: &mut Journal,
    relaunch_closed: bool,
    persist: &mut dyn FnMut(&Journal),
) -> RevertReport {
    let mut rep = RevertReport::default();
    while let Some(u) = journal.entries.pop() {
        match &u {
            Undo::Priority { pid, name, start, to } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                } else {
                    match sys.set_priority(*pid, *to) {
                        Ok(()) => rep.restored += 1,
                        Err(e) => rep.failed.push((format!("пріоритет {name}"), e)),
                    }
                }
            }
            Undo::Eco { pid, name, start, to } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                } else {
                    match sys.set_eco(*pid, *to) {
                        Ok(()) => rep.restored += 1,
                        Err(e) => rep.failed.push((format!("режим ефективності {name}"), e)),
                    }
                }
            }
            Undo::Affinity { pid, name, start, to } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                } else {
                    match sys.set_affinity(*pid, *to) {
                        Ok(()) => rep.restored += 1,
                        Err(e) => rep.failed.push((format!("ядра {name}"), e)),
                    }
                }
            }
            Undo::IoMem { pid, name, start, io, mem } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                } else {
                    match sys.set_io_mem(*pid, *io, *mem) {
                        Ok(()) => rep.restored += 1,
                        Err(e) => rep.failed.push((format!("диск і пам'ять {name}"), e)),
                    }
                }
            }
            Undo::StartService { name } => match sys.start_service(name) {
                Ok(()) => rep.restored += 1,
                Err(e) => rep.failed.push((format!("служба {name}"), e)),
            },
            Undo::WorkingSet { pid, name, start, min, max } => {
                if sys.proc_start(*pid) != Some(*start) {
                    rep.stale += 1;
                } else {
                    match sys.set_working_set(*pid, *min, *max) {
                        Ok(()) => rep.restored += 1,
                        Err(e) => rep.failed.push((format!("пам'ять гри {name}"), e)),
                    }
                }
            }
            Undo::IdleEnable { scheme } => match sys.set_idle_disable(scheme, false) {
                Ok(()) => rep.restored += 1,
                Err(e) => rep.failed.push(("глибокий сон процесора".to_string(), e)),
            },
            Undo::PowerPlan { guid } => match sys.set_power_plan(guid) {
                Ok(()) => rep.restored += 1,
                Err(e) => rep.failed.push(("схема живлення".to_string(), e)),
            },
            Undo::Relaunch { path } => {
                if relaunch_closed {
                    match sys.launch(path) {
                        Ok(()) => rep.restored += 1,
                        Err(e) => rep.failed.push((format!("запуск {path}"), e)),
                    }
                }
            }
        }
        persist(journal);
    }
    rep
}

/// Відновлення після збою: якщо в збереженому журналі є записи, BOOST не був вимкнений коректно.
pub fn recover(
    sys: &mut dyn System,
    journal_text: &str,
    relaunch_closed: bool,
    persist: &mut dyn FnMut(&Journal),
) -> Option<RevertReport> {
    let (mut j, _bad) = Journal::parse(journal_text);
    if j.is_empty() {
        return None;
    }
    Some(revert(sys, &mut j, relaunch_closed, persist))
}

// ------------------------------------------------------------ звіт

pub fn render_plan(plan: &Plan, rep: &ApplyReport, mode: &str) -> String {
    let mut groups: BTreeMap<String, usize> = BTreeMap::new();
    for d in &rep.applied {
        // групуємо за описом, щоб 12 процесів браузера не давали 12 рядків
        *groups.entry(d.clone()).or_insert(0) += 1;
    }
    let mut t = format!("BOOST: режим «{mode}»\n");
    t.push_str(&format!("Застосовано змін: {}\n", rep.applied.len()));
    for (d, n) in &groups {
        if *n > 1 {
            t.push_str(&format!("  - {d} (x{n})\n"));
        } else {
            t.push_str(&format!("  - {d}\n"));
        }
    }
    if let Some(ui) = rep.ui {
        t.push_str(&format!("Панель: {ui:?}\n"));
    }
    if !plan.skipped.is_empty() {
        t.push_str("Пропущено (захищено):\n");
        for sk in &plan.skipped {
            t.push_str(&format!("  - {}: {}\n", sk.name, sk.reason));
        }
    }
    if rep.stale > 0 {
        t.push_str(&format!("Процесів, що встигли завершитись: {}\n", rep.stale));
    }
    for (d, e) in &rep.failed {
        t.push_str(&format!("НЕ ВДАЛОСЯ: {d}: {e}\n"));
    }
    t
}

// ------------------------------------------------------------ тести

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_journal_detected_by_boot_time() {
        // Система працює 1000 с, журнал писали 5000 с тому: ще до запуску.
        assert!(journal_is_stale(10_000, 15_000, 1_000));
        // Журнал свіжіший за запуск системи: сеанс живий.
        assert!(!journal_is_stale(14_500, 15_000, 1_000));
        // Межа: у межах запасу не вважаємо застарілим.
        assert!(!journal_is_stale(13_997, 15_000, 1_000));
        // Аптайм більший за час: без паніки.
        assert!(!journal_is_stale(5, 10, 100));
    }

    use std::collections::HashMap;

    const HP: &str = "high-perf-guid";

    #[derive(Default)]
    struct Fake {
        procs: HashMap<u32, Proc>,
        svcs: Vec<Svc>,
        power: String,
        launched: Vec<String>,
        fail_priority_for: Option<u32>,
        iomem: HashMap<u32, (u32, u32)>,
        ws: HashMap<u32, (u64, u64)>,
        idle_disabled: bool,
    }

    impl Fake {
        fn new() -> Self {
            let mut f = Fake { power: "balanced-guid".into(), ..Default::default() };
            let mut add = |pid: u32, name: &str, start: u64| {
                f.procs.insert(
                    pid,
                    Proc { pid, name: name.into(), start, priority: Priority::Normal, eco: false, path: format!("C:\\Apps\\{name}"), affinity: 0b1111 },
                );
            };
            add(100, "chrome.exe", 1);
            add(101, "chrome.exe", 2);
            add(102, "chrome.exe", 3);
            add(200, "Discord.exe", 4);
            add(300, "game.exe", 5);
            add(400, "explorer.exe", 6);
            add(500, "MsMpEng.exe", 7);
            add(600, "OneDrive.exe", 8);
            f.svcs = vec![
                Svc { name: "wuauserv".into(), running: true },
                Svc { name: "WSearch".into(), running: true },
                Svc { name: "DoSvc".into(), running: false },
            ];
            f
        }
        fn snapshot(&self) -> (Vec<(u32, Priority, bool)>, Vec<bool>, String) {
            let mut p: Vec<(u32, Priority, bool)> = self.procs.values().map(|x| (x.pid, x.priority, x.eco)).collect();
            p.sort_by_key(|x| x.0);
            (p, self.svcs.iter().map(|s| s.running).collect(), self.power.clone())
        }
    }

    impl System for Fake {
        fn processes(&self) -> Vec<Proc> {
            let mut v: Vec<Proc> = self.procs.values().cloned().collect();
            v.sort_by_key(|p| p.pid);
            v
        }
        fn services(&self) -> Vec<Svc> {
            self.svcs.clone()
        }
        fn power_plan(&self) -> String {
            self.power.clone()
        }
        fn proc_start(&self, pid: u32) -> Option<u64> {
            self.procs.get(&pid).map(|p| p.start)
        }
        fn set_priority(&mut self, pid: u32, p: Priority) -> Result<(), String> {
            if self.fail_priority_for == Some(pid) {
                return Err("відмовлено у доступі".into());
            }
            self.procs.get_mut(&pid).map(|x| x.priority = p).ok_or_else(|| "немає процесу".to_string())
        }
        fn get_io_mem(&self, pid: u32) -> Result<(u32, u32), String> {
            Ok(self.iomem.get(&pid).copied().unwrap_or((2, 5)))
        }
        fn set_io_mem(&mut self, pid: u32, io: u32, mem: u32) -> Result<(), String> {
            self.iomem.insert(pid, (io, mem));
            Ok(())
        }
        fn set_affinity(&mut self, pid: u32, mask: u64) -> Result<(), String> {
            self.procs.get_mut(&pid).map(|x| x.affinity = mask).ok_or_else(|| "немає процесу".to_string())
        }
        fn set_eco(&mut self, pid: u32, on: bool) -> Result<(), String> {
            self.procs.get_mut(&pid).map(|x| x.eco = on).ok_or_else(|| "немає процесу".to_string())
        }
        fn close(&mut self, pid: u32) -> Result<(), String> {
            self.procs.remove(&pid).map(|_| ()).ok_or_else(|| "немає процесу".to_string())
        }
        fn stop_service(&mut self, name: &str) -> Result<(), String> {
            for s in self.svcs.iter_mut() {
                if s.name == name {
                    s.running = false;
                    return Ok(());
                }
            }
            Err("немає служби".into())
        }
        fn start_service(&mut self, name: &str) -> Result<(), String> {
            for s in self.svcs.iter_mut() {
                if s.name == name {
                    s.running = true;
                    return Ok(());
                }
            }
            Err("немає служби".into())
        }
        fn set_power_plan(&mut self, guid: &str) -> Result<(), String> {
            self.power = guid.to_string();
            Ok(())
        }
        fn get_working_set(&self, pid: u32) -> Result<(u64, u64), String> {
            Ok(self.ws.get(&pid).copied().unwrap_or((204_800, 1_380_352)))
        }
        fn set_working_set(&mut self, pid: u32, min: u64, max: u64) -> Result<(), String> {
            self.ws.insert(pid, (min, max));
            Ok(())
        }
        fn set_idle_disable(&mut self, _scheme: &str, disable: bool) -> Result<(), String> {
            self.idle_disabled = disable;
            Ok(())
        }
        fn launch(&mut self, path: &str) -> Result<(), String> {
            self.launched.push(path.to_string());
            Ok(())
        }
    }

    fn make_plan(sys: &Fake, cfg: &ModeConfig) -> Plan {
        plan(cfg, &sys.processes(), &sys.services(), &sys.power_plan(), HP, Some("game.exe"))
    }

    fn noop(_: &Journal) {}

    #[test]
    fn social_plan_throttles_browser_and_softens_discord() {
        let sys = Fake::new();
        let p = make_plan(&sys, &ModeConfig::social());
        let prio = p.actions.iter().filter(|a| matches!(a, Action::SetPriority { name, .. } if name == "chrome.exe")).count();
        let eco = p.actions.iter().filter(|a| matches!(a, Action::SetEco { .. })).count();
        assert_eq!((prio, eco), (3, 3));
        // Discord не захищений, а притримується м'яко: нижче звичайного, без режиму ефективності
        assert!(p.actions.iter().any(|a| matches!(a, Action::SetPriority { name, to: Priority::BelowNormal, .. } if name == "Discord.exe")));
        assert!(!p.actions.iter().any(|a| matches!(a, Action::SetEco { name, .. } if name == "Discord.exe")));
        // служба, що вже не працює (DoSvc), не зупиняється
        let svc: Vec<_> = p.actions.iter().filter_map(|a| if let Action::StopService { name } = a { Some(name.as_str()) } else { None }).collect();
        assert_eq!(svc, vec!["wuauserv", "WSearch"]);
        assert!(p.actions.iter().any(|a| matches!(a, Action::SetPowerPlan { .. })));
        assert!(matches!(p.actions.last(), Some(Action::Ui(UiPolicy::AutoHide))));
    }

    #[test]
    fn protection_always_wins() {
        let sys = Fake::new();
        let mut cfg = ModeConfig::max();
        cfg.close = s(&["explorer.exe", "game.exe", "MsMpEng.exe", "EasyAntiCheat.exe"]);
        cfg.throttle.push("game.exe".into());
        cfg.game_priority = None; // тест про захист від притримування й закриття; підвищення гри перевіряє інший тест
        let mut sys2 = Fake::new();
        sys2.procs.insert(
            700,
            Proc { pid: 700, name: "EasyAntiCheat.exe".into(), start: 9, priority: Priority::Normal, eco: false, path: "x".into(), affinity: 0 },
        );
        let p = make_plan(&sys2, &cfg);
        for a in &p.actions {
            if let Action::Close { name, .. } | Action::SetPriority { name, .. } | Action::SetEco { name, .. } = a {
                assert!(
                    !["explorer.exe", "game.exe", "msmpeng.exe", "easyanticheat.exe"].contains(&name.to_lowercase().as_str()),
                    "зачеплено захищене: {name}"
                );
            }
        }
        assert!(p.skipped.iter().any(|x| x.name == "game.exe" && x.reason == "це сама гра"));
        assert!(p.skipped.iter().any(|x| x.name == "EasyAntiCheat.exe" && x.reason == "античит"));
        let _ = sys;
    }

    #[test]
    fn protect_list_beats_throttle_and_close() {
        let sys = Fake::new();
        let mut cfg = ModeConfig::max();
        cfg.protect = s(&["discord.exe"]);
        cfg.close = s(&["discord.exe"]);
        let p = make_plan(&sys, &cfg);
        assert!(!p.actions.iter().any(|a| matches!(a, Action::Close { name, .. } if name == "Discord.exe")));
        assert!(!p.actions.iter().any(|a| matches!(a, Action::SetPriority { name, .. } if name == "Discord.exe")));
    }

    #[test]
    fn apply_then_revert_restores_everything() {
        let mut sys = Fake::new();
        let before = sys.snapshot();
        let p = make_plan(&sys, &ModeConfig::social());
        let mut j = Journal { mode: "З чатом".into(), entries: vec![] };
        let rep = apply(&mut sys, &p, &mut j, &mut noop);
        assert!(rep.failed.is_empty(), "{:?}", rep.failed);
        assert_ne!(sys.snapshot(), before);
        assert_eq!(sys.power, HP);
        let r = revert(&mut sys, &mut j, false, &mut noop);
        assert!(r.failed.is_empty());
        assert_eq!(sys.snapshot(), before);
        assert!(j.is_empty());
        // повторний відкат нічого не ламає
        let r2 = revert(&mut sys, &mut j, false, &mut noop);
        assert_eq!(r2.restored, 0);
        assert_eq!(sys.snapshot(), before);
    }

    #[test]
    fn crash_recovery_from_persisted_text_only() {
        let mut sys = Fake::new();
        let before = sys.snapshot();
        let p = make_plan(&sys, &ModeConfig::max());
        let mut j = Journal { mode: "Максимум".into(), entries: vec![] };
        let mut last = String::new();
        {
            let mut persist = |jj: &Journal| last = jj.to_text();
            apply(&mut sys, &p, &mut j, &mut persist);
        }
        assert_ne!(sys.snapshot(), before);
        // «збій»: весь стан у пам'яті втрачено, лишився тільки збережений текст
        drop(j);
        let rep = recover(&mut sys, &last, false, &mut noop).expect("журнал не порожній");
        assert!(rep.failed.is_empty());
        assert_eq!(sys.snapshot(), before);
    }

    #[test]
    fn write_ahead_journal_has_entry_before_each_change() {
        let mut sys = Fake::new();
        let p = make_plan(&sys, &ModeConfig::social());
        let mut j = Journal::default();
        let mut sizes: Vec<usize> = Vec::new();
        {
            let mut persist = |jj: &Journal| sizes.push(jj.entries.len());
            apply(&mut sys, &p, &mut j, &mut persist);
        }
        // кількість записів у журналі лише зростає (жодних відкатів при успіху)
        assert!(sizes.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!(*sizes.last().unwrap(), j.entries.len());
    }

    #[test]
    fn failed_action_leaves_no_undo_entry() {
        let mut sys = Fake::new();
        sys.fail_priority_for = Some(101);
        let p = make_plan(&sys, &ModeConfig::social());
        let mut j = Journal::default();
        let rep = apply(&mut sys, &p, &mut j, &mut noop);
        assert_eq!(rep.failed.len(), 1);
        assert!(!j.entries.iter().any(|u| matches!(u, Undo::Priority { pid: 101, .. })));
        let before_priority = sys.procs[&101].priority;
        assert_eq!(before_priority, Priority::Normal);
    }

    #[test]
    fn pid_reuse_is_not_touched() {
        let mut sys = Fake::new();
        let p = make_plan(&sys, &ModeConfig::social());
        // між планом і застосуванням chrome (pid 100) завершився, а pid зайняв інший процес
        sys.procs.insert(
            100,
            Proc { pid: 100, name: "notepad.exe".into(), start: 999, priority: Priority::Normal, eco: false, path: "n".into(), affinity: 0 },
        );
        let mut j = Journal::default();
        let rep = apply(&mut sys, &p, &mut j, &mut noop);
        assert!(rep.stale >= 1);
        assert_eq!(sys.procs[&100].priority, Priority::Normal);
        assert!(!sys.procs[&100].eco);

        // те саме під час відкату
        let mut j2 = Journal {
            mode: "x".into(),
            entries: vec![Undo::Priority { pid: 100, name: "chrome.exe".into(), start: 1, to: Priority::High }],
        };
        let r = revert(&mut sys, &mut j2, false, &mut noop);
        assert_eq!(r.stale, 1);
        assert_eq!(sys.procs[&100].priority, Priority::Normal);
    }

    #[test]
    fn close_journals_path_and_relaunch_is_optional() {
        let mut sys = Fake::new();
        let mut cfg = ModeConfig::social();
        cfg.close = s(&["OneDrive.exe"]);
        let p = make_plan(&sys, &cfg);
        let mut j = Journal::default();
        apply(&mut sys, &p, &mut j, &mut noop);
        assert!(!sys.procs.contains_key(&600));
        assert!(j.entries.contains(&Undo::Relaunch { path: "C:\\Apps\\OneDrive.exe".into() }));
        let mut j_clone = j.clone();
        revert(&mut sys, &mut j, false, &mut noop);
        assert!(sys.launched.is_empty());
        revert(&mut sys, &mut j_clone, true, &mut noop);
        assert_eq!(sys.launched, vec!["C:\\Apps\\OneDrive.exe".to_string()]);
    }

    #[test]
    fn journal_text_roundtrip_with_nasty_names() {
        let j = Journal {
            mode: "режим\tз\nтабом".into(),
            entries: vec![
                Undo::Priority { pid: 1, name: "a\\b\tc.exe".into(), start: 42, to: Priority::AboveNormal },
                Undo::Eco { pid: 2, name: "x.exe".into(), start: 7, to: true },
                Undo::StartService { name: "svc".into() },
                Undo::PowerPlan { guid: "{abc}".into() },
                Undo::WorkingSet { pid: 9, name: "g.exe".into(), start: 5, min: 204800, max: 1380352 },
                Undo::IdleEnable { scheme: "8c5e7fda".into() },
                Undo::Relaunch { path: "C:\\Program Files\\Ap p\\a.exe".into() },
            ],
        };
        let (back, bad) = Journal::parse(&j.to_text());
        assert_eq!(bad, 0);
        assert_eq!(back, j);
    }

    #[test]
    fn corrupt_journal_lines_are_skipped() {
        let text = "RUSTOS-BOOST-JOURNAL\t1\nM\tx\nP\tnot-a-number\ta\t1\tidle\nS\tsvc\nмотлох\nW\t{g}\n";
        let (j, bad) = Journal::parse(text);
        assert_eq!(bad, 2);
        assert_eq!(j.entries.len(), 2);
        let (e, b) = Journal::parse("це не журнал");
        assert!(e.is_empty() && b == 1);
    }

    #[test]
    fn journal_file_save_and_load() {
        let dir = std::env::temp_dir().join(format!("rustos_boost_test_{}", std::process::id()));
        let path = dir.join("boost.journal");
        let j = Journal { mode: "m".into(), entries: vec![Undo::StartService { name: "wuauserv".into() }] };
        save_journal(&path, &j).unwrap();
        let (back, bad) = load_journal(&path).unwrap();
        assert_eq!((back, bad), (j, 0));
        assert!(!path.with_extension("tmp").exists());
        clear_journal(&path);
        assert!(load_journal(&path).is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn report_groups_repeated_changes() {
        let mut sys = Fake::new();
        let p = make_plan(&sys, &ModeConfig::social());
        let mut j = Journal::default();
        let rep = apply(&mut sys, &p, &mut j, &mut noop);
        let t = render_plan(&p, &rep, "З чатом");
        assert!(t.contains("(x3)"), "{t}");
        assert!(t.contains("Discord.exe"), "{t}");
    }

    #[test]
    fn trim_only_listed_and_unprotected() {
        let procs = vec![
            Proc { pid: 1, name: "steamwebhelper.exe".into(), start: 1, priority: Priority::Normal, eco: false, path: "x".into(), affinity: 0 },
            Proc { pid: 2, name: "notepad.exe".into(), start: 2, priority: Priority::Normal, eco: false, path: "x".into(), affinity: 0 },
            Proc { pid: 3, name: "explorer.exe".into(), start: 3, priority: Priority::Normal, eco: false, path: "x".into(), affinity: 0 },
        ];
        let mut cfg = ModeConfig::social();
        cfg.trim = vec!["steamwebhelper.exe".into(), "explorer.exe".into()];
        let p = plan(&cfg, &procs, &[], "x", "y", None);
        let trims: Vec<&str> = p
            .actions
            .iter()
            .filter_map(|a| if let Action::TrimMemory { name, .. } = a { Some(name.as_str()) } else { None })
            .collect();
        assert_eq!(trims, vec!["steamwebhelper.exe"]);
        assert!(!p.actions.iter().any(|a| matches!(a, Action::SetPriority { .. })));
    }

    #[test]
    fn trim_all_and_game_priority_in_max_mode() {
        let mk = |pid: u32, name: &str| Proc { pid, name: name.into(), start: pid as u64, priority: Priority::Normal, eco: false, path: "x".into(), affinity: 0 };
        let procs = vec![mk(1, "TslGame.exe"), mk(2, "TslGame.exe"), mk(3, "notepad.exe"), mk(4, "svchost.exe"), mk(5, "discord.exe")];
        let mut cfg = ModeConfig::max();
        cfg.trim = vec![];
        cfg.throttle = vec![];
        cfg.protect = vec!["discord.exe".into()];
        let p = plan(&cfg, &procs, &[], "x", "y", Some("TslGame.exe"));
        let trims: Vec<u32> = p.actions.iter().filter_map(|a| if let Action::TrimMemory { pid, .. } = a { Some(*pid) } else { None }).collect();
        assert_eq!(trims, vec![3], "стискаємо лише незахищене: не гру, не svchost, не discord");
        let high: Vec<u32> = p
            .actions
            .iter()
            .filter_map(|a| if let Action::SetPriority { pid, to: Priority::High, .. } = a { Some(*pid) } else { None })
            .collect();
        assert_eq!(high, vec![1, 2], "усі процеси гри отримують High");
        // у режимі з чатом нічого з цього не вмикається
        let p2 = plan(&ModeConfig::social(), &procs, &[], "x", "y", Some("TslGame.exe"));
        assert!(!p2.actions.iter().any(|a| matches!(a, Action::SetPriority { to: Priority::High, .. })));
        assert!(!p2.actions.iter().any(|a| matches!(a, Action::TrimMemory { name, .. } if name == "notepad.exe")));
    }

    #[test]
    fn background_core_moves_throttled_to_core0_and_reverts() {
        let mut sys = Fake::new();
        let before = sys.snapshot();
        let mut cfg = ModeConfig::social();
        cfg.background_core = true;
        let p = make_plan(&sys, &cfg);
        let n = p.actions.iter().filter(|a| matches!(a, Action::SetAffinity { .. })).count();
        assert!(n > 0, "очікували хоча б один процес на ядро 0");
        let mut j = Journal::default();
        let rep = apply(&mut sys, &p, &mut j, &mut noop);
        assert!(rep.failed.is_empty(), "{:?}", rep.failed);
        assert!(sys.procs.values().any(|x| x.affinity == 1));
        assert!(sys.procs.get(&300).unwrap().affinity == 0b1111, "гру не чіпаємо");
        // журнал переживає збій
        let (back, bad) = Journal::parse(&j.to_text());
        assert_eq!(bad, 0);
        assert_eq!(back.entries, j.entries);
        let r = revert(&mut sys, &mut j, false, &mut noop);
        assert!(r.failed.is_empty());
        assert_eq!(sys.snapshot(), before);
        assert!(sys.procs.values().all(|x| x.affinity == 0b1111), "маски ядер повернено");
    }

    #[test]
    fn background_core_skipped_on_few_cores_or_unknown_mask() {
        let mut sys = Fake::new();
        for pr in sys.procs.values_mut() {
            pr.affinity = 0b11; // лише 2 ядра
        }
        let mut cfg = ModeConfig::social();
        cfg.background_core = true;
        let p = make_plan(&sys, &cfg);
        assert!(!p.actions.iter().any(|a| matches!(a, Action::SetAffinity { .. })));
        for pr in sys.procs.values_mut() {
            pr.affinity = 0; // невідома маска
        }
        let p = make_plan(&sys, &cfg);
        assert!(!p.actions.iter().any(|a| matches!(a, Action::SetAffinity { .. })));
    }

    #[test]
    fn purge_standby_only_when_enabled() {
        let sys = Fake::new();
        let p = make_plan(&sys, &ModeConfig::max());
        assert!(!p.actions.contains(&Action::PurgeStandby));
        let mut cfg = ModeConfig::max();
        cfg.purge_standby = true;
        let p = make_plan(&sys, &cfg);
        assert!(p.actions.contains(&Action::PurgeStandby));
    }

    #[test]
    fn background_io_lowers_and_reverts() {
        let mut sys = Fake::new();
        let mut cfg = ModeConfig::social();
        cfg.background_io = true;
        let p = make_plan(&sys, &cfg);
        assert!(p.actions.iter().any(|a| matches!(a, Action::LowerIoMem { .. })));
        let mut j = Journal::default();
        let rep = apply(&mut sys, &p, &mut j, &mut noop);
        assert!(rep.failed.is_empty(), "{:?}", rep.failed);
        assert_eq!(sys.iomem.get(&100), Some(&(LOW_IO, LOW_MEM)));
        assert!(sys.iomem.get(&300).is_none(), "гру не чіпаємо");
        let (back, bad) = Journal::parse(&j.to_text());
        assert_eq!(bad, 0);
        assert_eq!(back.entries, j.entries);
        let r = revert(&mut sys, &mut j, false, &mut noop);
        assert!(r.failed.is_empty());
        assert_eq!(sys.iomem.get(&100), Some(&(2, 5)));
    }

    #[test]
    fn background_io_off_by_default_and_skips_already_low() {
        let mut sys = Fake::new();
        let p = make_plan(&sys, &ModeConfig::max());
        assert!(!p.actions.iter().any(|a| matches!(a, Action::LowerIoMem { .. })));
        sys.iomem.insert(100, (0, 1));
        let mut cfg = ModeConfig::social();
        cfg.background_io = true;
        let p = make_plan(&sys, &cfg);
        let mut j = Journal::default();
        apply(&mut sys, &p, &mut j, &mut noop);
        assert!(!j.entries.iter().any(|e| matches!(e, Undo::IoMem { pid: 100, .. })), "уже низькі значення не журналимо");
        assert!(ModeConfig::max().stop_services.iter().any(|x| x == "SysMain"));
    }

    #[test]
    fn trim_keep_and_roomy_memory() {
        let mk = |name: &str, pid: u32| Proc { pid, name: name.into(), start: 1, priority: Priority::Normal, eco: false, path: String::new(), affinity: 0 };
        let procs = vec![mk("obs64.exe", 1), mk("notepad.exe", 2), mk("TslGame.exe", 3)];
        let cfg = ModeConfig::max();
        let mut p = plan(&cfg, &procs, &[], "x", "y", Some("TslGame.exe"));
        let trims = |p: &Plan| p.actions.iter().filter_map(|a| if let Action::TrimMemory { name, .. } = a { Some(name.clone()) } else { None }).collect::<Vec<_>>();
        assert_eq!(trims(&p), vec!["notepad.exe".to_string()]);
        assert_eq!(drop_trim_if_roomy(&mut p.clone(), &cfg, 800), 0);
        assert_eq!(drop_trim_if_roomy(&mut p, &cfg, 3000), 1);
        assert!(trims(&p).is_empty());
        let mut off = ModeConfig::max();
        off.trim_below_mb = 0;
        let mut p2 = plan(&off, &procs, &[], "x", "y", None);
        assert_eq!(drop_trim_if_roomy(&mut p2, &off, 9999), 0);
    }

    #[test]
    fn voice_apps_are_throttled_softly() {
        let mk = |name: &str, pid: u32| Proc { pid, name: name.into(), start: 1, priority: Priority::Normal, eco: false, path: String::new(), affinity: 0b1111 };
        let procs = vec![mk("Discord.exe", 1), mk("onedrive.exe", 2)];
        let mut cfg = ModeConfig::ultra();
        cfg.throttle.push("discord.exe".into());
        let p = plan(&cfg, &procs, &[], "x", "y", None);
        let prio = |pid: u32| p.actions.iter().find_map(|a| if let Action::SetPriority { pid: q, to, .. } = a { (*q == pid).then_some(*to) } else { None });
        assert_eq!(prio(1), Some(Priority::BelowNormal), "Discord м'яко");
        assert_eq!(prio(2), Some(Priority::Idle));
        let has = |pid: u32, f: fn(&Action) -> bool| p.actions.iter().any(|a| f(a) && matches!(a, Action::SetEco { pid: q, .. } | Action::LowerIoMem { pid: q, .. } if *q == pid));
        assert!(!has(1, |_| true), "для Discord без eco та IO");
        assert!(has(2, |_| true));
        assert!(p.actions.iter().any(|a| matches!(a, Action::SetAffinity { pid: 1, .. })), "ядро 0 лишається");
    }

    #[test]
    fn social_mode_lowers_discord_softly() {
        let mk = |name: &str, pid: u32| Proc { pid, name: name.into(), start: 1, priority: Priority::Normal, eco: false, path: String::new(), affinity: 0b1111 };
        let p = plan(&ModeConfig::social(), &[mk("Discord.exe", 1), mk("chrome.exe", 2)], &[], "x", "y", None);
        let to = |pid: u32| p.actions.iter().find_map(|a| if let Action::SetPriority { pid: q, to, .. } = a { (*q == pid).then_some(*to) } else { None });
        assert_eq!(to(1), Some(Priority::BelowNormal));
        assert_eq!(to(2), Some(Priority::BelowNormal));
        assert!(!p.actions.iter().any(|a| matches!(a, Action::SetEco { pid: 1, .. } | Action::Close { pid: 1, .. })), "Discord без eco й не закривається");
    }

    #[test]
    fn ultra_protects_game_memory_and_idle_and_reverts() {
        let mut sys = Fake::new();
        let cfg = ModeConfig::ultra();
        let p = plan(&cfg, &sys.processes(), &sys.services(), &sys.power_plan(), "hp-guid", Some("game.exe"));
        assert!(p.actions.iter().any(|a| matches!(a, Action::GameWorkingSet { pid: 300, min_mb: 3072, .. })));
        assert!(p.actions.iter().any(|a| matches!(a, Action::IdleDisable { scheme } if scheme == "hp-guid")));
        let mut j = Journal::default();
        let rep = apply(&mut sys, &p, &mut j, &mut noop);
        assert!(rep.failed.is_empty(), "{:?}", rep.failed);
        assert_eq!(sys.ws[&300].0, 3072 * 1_048_576);
        assert!(sys.ws[&300].1 >= sys.ws[&300].0 + 512 * 1_048_576, "максимум не менший за мінімум");
        assert!(sys.idle_disabled);
        // журнал переживає збереження й розбір
        let (back, bad) = Journal::parse(&j.to_text());
        assert_eq!(bad, 0);
        assert!(back.entries.iter().any(|u| matches!(u, Undo::WorkingSet { pid: 300, min: 204_800, .. })));
        let mut j2 = back;
        let r = revert(&mut sys, &mut j2, false, &mut noop);
        assert!(r.failed.is_empty());
        assert_eq!(sys.ws[&300], (204_800, 1_380_352), "межі гри повернуто");
        assert!(!sys.idle_disabled);
    }

    #[test]
    fn game_memory_protection_is_off_for_other_modes() {
        let sys = Fake::new();
        for cfg in [ModeConfig::social(), ModeConfig::max()] {
            let p = plan(&cfg, &sys.processes(), &sys.services(), &sys.power_plan(), "hp", Some("game.exe"));
            assert!(!p.actions.iter().any(|a| matches!(a, Action::GameWorkingSet { .. } | Action::IdleDisable { .. })));
        }
    }
}
