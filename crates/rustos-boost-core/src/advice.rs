//! Аналіз системи: з вимірів процесів вирішує, що BOOST може стиснути або притримати сам,
//! а що лише запропонувати закрити (рішення завжди за користувачем). Чиста логіка без доступу до Windows.
use crate::{protection, ModeConfig};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ProcInfo {
    pub name: String,
    pub pid: u32,
    /// Робочий набір, МБ.
    pub ws_mb: f32,
    /// Завантаження CPU за вікно спостереження, у % від усіх ядер.
    pub cpu_pct: f32,
    pub has_window: bool,
    pub foreground: bool,
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Не чіпаємо (гра, система, активне вікно, захищені).
    Keep,
    /// BOOST стисне пам'ять сам.
    Trim,
    /// BOOST притримає (пріоритет і режим ефективності) і стисне пам'ять.
    Throttle,
    /// Лише пропозиція закрити: потрібне рішення користувача.
    SuggestClose,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Keep => "keep",
            Kind::Trim => "trim",
            Kind::Throttle => "throttle",
            Kind::SuggestClose => "close",
        }
    }
    pub fn from_key(s: &str) -> Option<Kind> {
        Some(match s {
            "keep" => Kind::Keep,
            "trim" => Kind::Trim,
            "throttle" => Kind::Throttle,
            "close" => Kind::SuggestClose,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Row {
    pub kind: Kind,
    pub name: String,
    pub count: usize,
    pub ws_mb: f32,
    pub cpu_pct: f32,
    pub reason: String,
}

/// Відомі фонові програми, які зазвичай можна закрити на час гри, з поясненням.
const KNOWN_CLOSE: &[(&str, &str)] = &[
    ("onedrive.exe", "синхронізація OneDrive"),
    ("teams.exe", "месенджер Teams"),
    ("ms-teams.exe", "месенджер Teams"),
    ("skype.exe", "месенджер Skype"),
    ("amdrssrcext.exe", "фоновий запис Radeon"),
    ("yourphone.exe", "додаток «Ваш телефон»"),
    ("phoneexperiencehost.exe", "додаток «Ваш телефон»"),
    ("gamebarpresencewriter.exe", "Xbox Game Bar"),
    ("microsoftedgeupdate.exe", "оновлювач Edge"),
    ("googleupdate.exe", "оновлювач Google"),
    ("adobeupdateservice.exe", "оновлювач Adobe"),
    ("dropbox.exe", "синхронізація Dropbox"),
    ("googledrivefs.exe", "синхронізація Google Drive"),
];

/// Ніколи не пропонуємо закрити: закриття зламає запуск гри або саму систему BOOST.
const NEVER_CLOSE: &[&str] = &[
    "steam.exe",
    "steamwebhelper.exe",
    "steamservice.exe",
    "epicgameslauncher.exe",
    "epicwebhelper.exe",
    "battle.net.exe",
    "eadesktop.exe",
    "ubisoftconnect.exe",
    "upc.exe",
    "galaxyclient.exe",
    "applicationframehost.exe",
    "searchhost.exe",
    "startmenuexperiencehost.exe",
    "shellexperiencehost.exe",
    "textinputhost.exe",
];

fn known_close(name: &str) -> Option<&'static str> {
    let l = name.to_lowercase();
    KNOWN_CLOSE.iter().find(|(n, _)| *n == l).map(|(_, r)| *r)
}

fn never_close(name: &str) -> bool {
    let l = name.to_lowercase();
    l.starts_with("rustos_") || NEVER_CLOSE.contains(&l.as_str())
}

fn in_windows_dir(path: &str) -> bool {
    path.to_lowercase().replace('/', "\\").starts_with("c:\\windows\\")
}

/// Програми, які ніколи не вважаємо грою, навіть якщо вони важкі й активні.
const NOT_GAMES: &[&str] = &[
    "chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe", "vivaldi.exe", "discord.exe", "telegram.exe",
    "teams.exe", "ms-teams.exe", "spotify.exe", "code.exe", "explorer.exe", "slack.exe", "obs64.exe",
];

/// Папки, у яких зазвичай лежать ігри.
const GAME_DIRS: &[&str] = &[
    "\\steamapps\\common\\",
    "\\epic games\\",
    "\\riot games\\",
    "\\games\\",
    "\\battle.net\\",
    "\\ubisoft game launcher\\games\\",
    "\\gog galaxy\\games\\",
    "\\ea games\\",
];

/// Схоже на гру, якщо гру не вказано: лежить у типовій папці ігор, або це важке вікно з високим CPU чи пам'яттю.
fn looks_like_game(name: &str, path: &str, ws: f32, cpu: f32, windowed: bool) -> bool {
    let l = name.to_lowercase();
    if NOT_GAMES.contains(&l.as_str()) || l.starts_with("rustos_") {
        return false;
    }
    let p = path.to_lowercase().replace('/', "\\");
    if GAME_DIRS.iter().any(|d| p.contains(d)) {
        return true;
    }
    windowed && (cpu >= 15.0 || ws >= 2500.0)
}

/// Шукає гру серед процесів, коли користувач її не вказав: найважча за пам'яттю з тих, що схожі на гру.
pub fn detect_game(infos: &[ProcInfo]) -> Option<String> {
    let mut groups: HashMap<String, (String, f32, f32, bool, String)> = HashMap::new();
    for i in infos {
        let e = groups.entry(i.name.to_lowercase()).or_insert_with(|| (i.name.clone(), 0.0, 0.0, false, i.path.clone()));
        e.1 += i.ws_mb;
        e.2 += i.cpu_pct;
        e.3 |= i.has_window;
    }
    groups
        .into_values()
        .filter(|(name, ws, cpu, win, path)| looks_like_game(name, path, *ws, *cpu, *win) && *ws >= 500.0)
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(name, ..)| name)
}

/// Голос, запис і музика: такі програми не притримуємо, щоб не було тріскоту й обривів.
const KEEP_ACTIVE: &[&str] = &[
    "teams.exe", "ms-teams.exe", "zoom.exe", "skype.exe", "obs64.exe", "obs32.exe", "spotify.exe", "vlc.exe",
    "telegram.exe", "viber.exe", "audiodg.exe", "voicemeeter.exe", "voicemeeter8.exe", "voicemeeterpro.exe",
];

pub const MIN_TRIM_MB: f32 = 50.0;
pub const MIN_THROTTLE_CPU: f32 = 1.0;

/// Класифікує процеси. Однойменні процеси складаються разом. Рядки впорядковано: пропозиції закрити,
/// притримування, стиснення, а в кожній групі від найбільших за пам'яттю. «Keep» додаємо лише для помітних (від 100 МБ).
pub fn classify(infos: &[ProcInfo], cfg: &ModeConfig, game: Option<&str>) -> Vec<Row> {
    let mut groups: HashMap<String, Vec<&ProcInfo>> = HashMap::new();
    for i in infos {
        groups.entry(i.name.to_lowercase()).or_default().push(i);
    }
    let mut rows: Vec<Row> = Vec::new();
    for (_, g) in groups {
        let name = g[0].name.clone();
        let count = g.len();
        let ws: f32 = g.iter().map(|x| x.ws_mb).sum();
        let cpu: f32 = g.iter().map(|x| x.cpu_pct).sum();
        let fg = g.iter().any(|x| x.foreground);
        let windowed = g.iter().any(|x| x.has_window);
        let path = g[0].path.as_str();
        let row = |kind: Kind, reason: String| Row { kind, name: name.clone(), count, ws_mb: ws, cpu_pct: cpu, reason };

        if let Some(r) = protection(&name, game, cfg) {
            if ws >= 100.0 {
                rows.push(row(Kind::Keep, r.to_string()));
            }
            continue;
        }
        if fg {
            if ws >= 100.0 {
                rows.push(row(Kind::Keep, "активне вікно".into()));
            }
            continue;
        }
        if looks_like_game(&name, path, ws, cpu, windowed) {
            rows.push(row(Kind::Keep, "схоже на гру: не чіпаю".into()));
            continue;
        }
        if !never_close(&name) {
            if let Some(r) = known_close(&name) {
                rows.push(row(Kind::SuggestClose, r.to_string()));
                continue;
            }
            // Невідома фонова програма без вікна поза системною текою, що помітно навантажує пам'ять або CPU.
            if !windowed && !in_windows_dir(path) && !path.is_empty() && (ws >= 150.0 || cpu >= 3.0) {
                rows.push(row(Kind::SuggestClose, "фонова програма без вікна; перевірте, чи вона зараз потрібна".into()));
                continue;
            }
        }
        if in_windows_dir(path) || KEEP_ACTIVE.contains(&name.to_lowercase().as_str()) {
            // Системні складові, голос, запис і музику не притримуємо: це легко ламає звук і стабільність.
            if ws >= 100.0 {
                rows.push(row(Kind::Keep, "системна або голосова/звукова програма".into()));
            }
            continue;
        }
        if cpu >= MIN_THROTTLE_CPU {
            rows.push(row(Kind::Throttle, format!("у фоні займає CPU {cpu:.1}%")));
        } else if ws >= MIN_TRIM_MB {
            rows.push(row(Kind::Trim, "фонова програма, пам'ять можна стиснути".into()));
        }
    }
    let rank = |k: Kind| match k {
        Kind::SuggestClose => 0,
        Kind::Throttle => 1,
        Kind::Trim => 2,
        Kind::Keep => 3,
    };
    rows.sort_by(|a, b| {
        rank(a.kind).cmp(&rank(b.kind)).then(b.ws_mb.partial_cmp(&a.ws_mb).unwrap_or(std::cmp::Ordering::Equal))
    });
    rows
}

/// Скільки МБ BOOST може стиснути сам (верхня оцінка: стиснення повертає не все).
pub fn trim_upper_bound_mb(rows: &[Row]) -> f32 {
    rows.iter().filter(|r| matches!(r.kind, Kind::Trim | Kind::Throttle)).map(|r| r.ws_mb).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pi(name: &str, ws: f32, cpu: f32, window: bool, fg: bool, path: &str) -> ProcInfo {
        ProcInfo { name: name.into(), pid: 1, ws_mb: ws, cpu_pct: cpu, has_window: window, foreground: fg, path: path.into() }
    }

    #[test]
    fn classifies_each_kind() {
        let infos = vec![
            pi("TslGame.exe", 4500.0, 60.0, true, false, r"D:\Games\TslGame.exe"),
            pi("svchost.exe", 120.0, 0.5, false, false, r"C:\Windows\System32\svchost.exe"),
            pi("OneDrive.exe", 90.0, 0.2, false, false, r"C:\Users\u\OneDrive.exe"),
            pi("chrome.exe", 300.0, 0.0, true, false, r"C:\Program Files\chrome.exe"),
            pi("chrome.exe", 200.0, 2.0, true, false, r"C:\Program Files\chrome.exe"),
            pi("steamwebhelper.exe", 320.0, 0.1, false, false, r"C:\Steam\steamwebhelper.exe"),
            pi("mystery.exe", 400.0, 0.0, false, false, r"C:\Users\u\mystery.exe"),
            pi("tiny.exe", 10.0, 0.0, false, false, r"C:\Users\u\tiny.exe"),
            pi("notepad.exe", 80.0, 0.0, true, true, r"C:\Windows\notepad.exe"),
        ];
        let rows = classify(&infos, &ModeConfig::max(), Some("TslGame.exe"));
        let kind = |n: &str| rows.iter().find(|r| r.name.eq_ignore_ascii_case(n)).map(|r| r.kind);
        assert_eq!(kind("TslGame.exe"), Some(Kind::Keep));
        assert_eq!(kind("svchost.exe"), Some(Kind::Keep), "системний від 100 МБ показуємо як «не чіпаємо»");
        assert_eq!(kind("OneDrive.exe"), Some(Kind::SuggestClose));
        assert_eq!(kind("chrome.exe"), Some(Kind::Throttle), "сума двох процесів: CPU 2%");
        assert_eq!(rows.iter().find(|r| r.name == "chrome.exe").unwrap().count, 2);
        assert_eq!(kind("steamwebhelper.exe"), Some(Kind::Trim), "Steam лише стискаємо");
        assert_eq!(kind("mystery.exe"), Some(Kind::SuggestClose));
        assert_eq!(kind("tiny.exe"), None);
        assert_eq!(kind("notepad.exe"), None, "активне вікно малого розміру не показуємо");
    }

    #[test]
    fn order_and_bound() {
        let infos = vec![
            pi("a.exe", 100.0, 0.0, true, false, r"C:\x\a.exe"),
            pi("OneDrive.exe", 90.0, 0.0, false, false, r"C:\x\o.exe"),
            pi("b.exe", 700.0, 0.0, true, false, r"C:\x\b.exe"),
        ];
        let rows = classify(&infos, &ModeConfig::max(), None);
        assert_eq!(rows[0].name, "OneDrive.exe");
        assert_eq!(rows[1].name, "b.exe");
        assert!((trim_upper_bound_mb(&rows) - 800.0).abs() < 0.1);
    }

    #[test]
    fn protected_and_never_close_are_not_suggested() {
        let mut cfg = ModeConfig::max();
        cfg.protect = vec!["discord.exe".into()];
        let infos = vec![
            pi("Discord.exe", 400.0, 5.0, false, false, r"C:\Users\u\Discord.exe"),
            pi("steam.exe", 300.0, 5.0, false, false, r"C:\Steam\steam.exe"),
            pi("rustos_center.exe", 170.0, 0.0, true, false, r"C:\RustOS\rustos_center.exe"),
        ];
        let rows = classify(&infos, &cfg, None);
        assert!(rows.iter().all(|r| r.kind != Kind::SuggestClose), "{rows:?}");
        assert_eq!(Kind::from_key(Kind::SuggestClose.key()), Some(Kind::SuggestClose));
    }

    #[test]
    fn unspecified_game_is_recognised_and_kept() {
        let infos = vec![
            pi("TslGame.exe", 4500.0, 40.0, true, false, r"D:\SteamLibrary\steamapps\common\PUBG\TslGame\Binaries\Win64\TslGame.exe"),
            pi("mygame.exe", 3000.0, 5.0, true, false, r"C:\Users\u\mygame.exe"),
            pi("chrome.exe", 3500.0, 20.0, true, false, r"C:\Program Files\chrome.exe"),
            pi("OneDrive.exe", 90.0, 0.2, false, false, r"C:\Users\u\OneDrive.exe"),
        ];
        let rows = classify(&infos, &ModeConfig::max(), None);
        let kind = |n: &str| rows.iter().find(|r| r.name == n).map(|r| r.kind);
        assert_eq!(kind("TslGame.exe"), Some(Kind::Keep), "за папкою ігор");
        assert_eq!(kind("mygame.exe"), Some(Kind::Keep), "важке вікно");
        assert_eq!(kind("chrome.exe"), Some(Kind::Throttle), "браузер не гра, хоч і важкий");
        assert_eq!(kind("OneDrive.exe"), Some(Kind::SuggestClose));
    }

    #[test]
    fn detect_game_picks_heaviest_gamelike() {
        let infos = vec![
            pi("TslGame.exe", 3000.0, 30.0, true, false, r"D:\SteamLibrary\steamapps\common\PUBG\TslGame.exe"),
            pi("TslGame.exe", 1500.0, 5.0, false, false, r"D:\SteamLibrary\steamapps\common\PUBG\TslGame.exe"),
            pi("EpicGamesLauncher.exe", 600.0, 0.0, true, false, r"C:\Program Files\Epic Games\Launcher\EpicGamesLauncher.exe"),
            pi("chrome.exe", 4000.0, 20.0, true, false, r"C:\Program Files\chrome.exe"),
        ];
        assert_eq!(detect_game(&infos).as_deref(), Some("TslGame.exe"));
        assert_eq!(detect_game(&[pi("chrome.exe", 4000.0, 20.0, true, false, "x")]), None);
    }

    #[test]
    fn system_and_voice_apps_are_never_throttled() {
        let infos = vec![
            pi("SearchIndexer.exe", 200.0, 4.0, false, false, r"C:\Windows\System32\SearchIndexer.exe"),
            pi("Zoom.exe", 300.0, 8.0, true, false, r"C:\Users\u\Zoom.exe"),
            pi("encoder.exe", 200.0, 20.0, false, false, r"C:\Tools\encoder.exe"),
        ];
        let rows = classify(&infos, &ModeConfig::max(), None);
        let kind = |n: &str| rows.iter().find(|r| r.name == n).map(|r| r.kind);
        assert_eq!(kind("SearchIndexer.exe"), Some(Kind::Keep));
        assert_eq!(kind("Zoom.exe"), Some(Kind::Keep));
        assert_ne!(kind("encoder.exe"), Some(Kind::Keep));
    }
}
