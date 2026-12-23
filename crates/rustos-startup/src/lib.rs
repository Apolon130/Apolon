//! Менеджер автозапуску: показує програми, що стартують з Windows, і вмикає/вимикає їх так само, як Диспетчер завдань
//! (через ключі `StartupApproved`). Нічого не видаляє, усе зворотне.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Звідки береться запис автозапуску.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    HkcuRun,
    HklmRun,
    HklmRun32,
    FolderUser,
    FolderCommon,
}

impl Source {
    pub const ALL: [Source; 5] = [Source::HkcuRun, Source::HklmRun, Source::HklmRun32, Source::FolderUser, Source::FolderCommon];

    pub fn code(self) -> &'static str {
        match self {
            Source::HkcuRun => "hkcu",
            Source::HklmRun => "hklm",
            Source::HklmRun32 => "hklm32",
            Source::FolderUser => "fuser",
            Source::FolderCommon => "fcommon",
        }
    }

    pub fn from_code(c: &str) -> Option<Source> {
        Source::ALL.into_iter().find(|s| s.code() == c)
    }

    /// Ключ реєстру зі списком програм (лише для Run-джерел).
    pub fn run_key(self) -> Option<&'static str> {
        match self {
            Source::HkcuRun => Some(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run"),
            Source::HklmRun => Some(r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run"),
            Source::HklmRun32 => Some(r"HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"),
            _ => None,
        }
    }

    /// Ключ `StartupApproved`, де Windows (і Диспетчер завдань) зберігає стан «увімкнено/вимкнено».
    pub fn approved_key(self) -> &'static str {
        match self {
            Source::HkcuRun => r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            Source::HklmRun => r"HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            Source::HklmRun32 => r"HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
            Source::FolderUser => r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
            Source::FolderCommon => r"HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        }
    }

    /// Чи потрібні права адміністратора для зміни.
    pub fn needs_admin(self) -> bool {
        matches!(self, Source::HklmRun | Source::HklmRun32 | Source::FolderCommon)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HintKind {
    /// Краще залишити (драйвери, захист, системне).
    Keep,
    /// Зазвичай можна вимкнути.
    Suggest,
    Neutral,
}

impl HintKind {
    pub fn key(self) -> &'static str {
        match self {
            HintKind::Keep => "keep",
            HintKind::Suggest => "suggest",
            HintKind::Neutral => "neutral",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub source: Source,
    pub name: String,
    pub command: String,
    /// Назва exe (нижній регістр), якщо вдалося визначити: за нею шукаємо запущений процес.
    pub exe: String,
    pub enabled: bool,
    pub mem_mb: Option<f32>,
    pub hint: HintKind,
    pub note: String,
}

impl Entry {
    pub fn id(&self) -> String {
        format!("{}|{}", self.source.code(), self.name)
    }
}

/// Реєстр через абстракцію, щоб логіку можна було перевіряти без Windows.
pub trait Reg {
    /// Вивід `reg query <ключ>` (порожній рядок, якщо ключа немає).
    fn query(&self, key: &str) -> String;
    fn add_binary(&self, key: &str, name: &str, hex: &str) -> Result<(), String>;
}

/// Справжній реєстр через reg.exe.
pub struct RegExe;

impl Reg for RegExe {
    fn query(&self, key: &str) -> String {
        match std::process::Command::new("reg").args(["query", key]).output() {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
            _ => String::new(),
        }
    }

    fn add_binary(&self, key: &str, name: &str, hex: &str) -> Result<(), String> {
        let o = std::process::Command::new("reg")
            .args(["add", key, "/v", name, "/t", "REG_BINARY", "/d", hex, "/f"])
            .output()
            .map_err(|e| format!("reg.exe не запустився: {e}"))?;
        if o.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&o.stderr).to_string();
            if err.to_lowercase().contains("denied") || err.contains("відмовлено") {
                Err("потрібні права адміністратора".into())
            } else {
                Err(format!("reg add: {}", err.trim()))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RegVal {
    pub name: String,
    pub kind: String,
    pub data: String,
}

/// Розбирає вивід `reg query`: рядки `    Назва    REG_SZ    значення`.
pub fn parse_reg_values(text: &str) -> Vec<RegVal> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if !line.starts_with("    ") {
            continue;
        }
        let body = &line[4..];
        let Some(i) = body.find("    REG_") else { continue };
        let name = body[..i].trim().to_string();
        let rest = &body[i + 4..];
        let (kind, data) = match rest.find("    ") {
            Some(j) => (rest[..j].to_string(), rest[j + 4..].trim().to_string()),
            None => (rest.trim().to_string(), String::new()),
        };
        if name.is_empty() {
            continue;
        }
        out.push(RegVal { name, kind, data });
    }
    out
}

/// Стан із двійкового значення `StartupApproved` (шістнадцяткові цифри): непарний перший байт означає «вимкнено».
pub fn parse_approved(hex: &str) -> Option<bool> {
    let h = hex.trim();
    if h.len() < 2 {
        return None;
    }
    let b = u8::from_str_radix(&h[..2], 16).ok()?;
    Some(b & 1 == 0)
}

/// Назва exe з командного рядка автозапуску (з лапками чи без; шлях може мати пробіли).
pub fn exe_name_from_command(cmd: &str) -> String {
    let c = cmd.trim();
    let path: &str = if let Some(rest) = c.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        let lower = c.to_lowercase();
        match lower.find(".exe") {
            Some(i) => &c[..i + 4],
            None => c.split_whitespace().next().unwrap_or(""),
        }
    };
    let p = path.replace('/', "\\");
    p.rsplit('\\').next().unwrap_or("").to_lowercase()
}

/// Підказка для запису: що краще залишити, а що зазвичай можна вимкнути. Список неповний, лише відомі випадки.
pub fn classify(name: &str, exe: &str) -> (HintKind, String) {
    let n = format!("{} {}", name.to_lowercase(), exe.to_lowercase());
    let has = |words: &[&str]| words.iter().any(|w| n.contains(w));
    if has(&["securityhealth", "defender", "windowsdefender", "nvidia", "nvcontainer", "radeon", "amdrs", "realtek", "rtkaud", "hdaudio", "intel(r)", "igfx", "ctfmon", "touchpad", "synaptics"]) {
        return (HintKind::Keep, "драйвер або захист: краще залишити".into());
    }
    let known: &[(&str, &str)] = &[
        ("onedrive", "синхронізація OneDrive"),
        ("teams", "месенджер Teams"),
        ("skype", "месенджер Skype"),
        ("spotify", "плеєр Spotify"),
        ("discord", "месенджер Discord"),
        ("adobe", "служби Adobe"),
        ("acrobat", "службові компоненти Acrobat"),
        ("googleupdate", "оновлювач Google"),
        ("microsoftedgeupdate", "оновлювач Edge"),
        ("dropbox", "синхронізація Dropbox"),
        ("yourphone", "«Ваш телефон»"),
        ("phoneexperience", "«Ваш телефон»"),
        ("epicgameslauncher", "лаунчер Epic"),
        ("battle.net", "лаунчер Battle.net"),
        ("origin", "лаунчер Origin"),
        ("ubisoft", "лаунчер Ubisoft"),
        ("cortana", "Cortana"),
        ("steam", "клієнт Steam (лаунчер запустіть самі, коли треба)"),
    ];
    for (k, what) in known {
        if n.contains(k) {
            return (HintKind::Suggest, format!("{what}: зазвичай можна вимкнути, запустіть самі коли потрібно"));
        }
    }
    (HintKind::Neutral, String::new())
}

fn approved_map(reg: &dyn Reg, src: Source) -> HashMap<String, bool> {
    parse_reg_values(&reg.query(src.approved_key()))
        .into_iter()
        .filter(|v| v.kind == "REG_BINARY")
        .filter_map(|v| parse_approved(&v.data).map(|e| (v.name.to_lowercase(), e)))
        .collect()
}

fn folder_path(src: Source) -> Option<PathBuf> {
    let (var, sub) = match src {
        Source::FolderUser => ("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Startup"),
        Source::FolderCommon => ("ProgramData", r"Microsoft\Windows\Start Menu\Programs\Startup"),
        _ => return None,
    };
    std::env::var_os(var).map(|b| PathBuf::from(b).join(sub))
}

/// Збирає всі записи автозапуску. `mem` (необов'язково): назва exe у нижньому регістрі → МБ запущеного процесу.
pub fn list(reg: &dyn Reg, mem: &HashMap<String, f32>) -> Vec<Entry> {
    let mut out = Vec::new();
    for src in Source::ALL {
        let approved = approved_map(reg, src);
        if let Some(key) = src.run_key() {
            for v in parse_reg_values(&reg.query(key)) {
                if !(v.kind == "REG_SZ" || v.kind == "REG_EXPAND_SZ") {
                    continue;
                }
                let exe = exe_name_from_command(&v.data);
                let (hint, note) = classify(&v.name, &exe);
                out.push(Entry {
                    source: src,
                    enabled: approved.get(&v.name.to_lowercase()).copied().unwrap_or(true),
                    mem_mb: mem.get(&exe).copied(),
                    name: v.name,
                    command: v.data,
                    exe,
                    hint,
                    note,
                });
            }
        } else if let Some(dir) = folder_path(src) {
            for e in read_folder(&dir) {
                let (hint, note) = classify(&e, "");
                out.push(Entry {
                    source: src,
                    enabled: approved.get(&e.to_lowercase()).copied().unwrap_or(true),
                    mem_mb: None,
                    command: dir.join(&e).to_string_lossy().into_owned(),
                    exe: String::new(),
                    name: e,
                    hint,
                    note,
                });
            }
        }
    }
    out
}

fn read_folder(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| rd.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| !n.eq_ignore_ascii_case("desktop.ini")).collect())
        .unwrap_or_default();
    v.sort();
    v
}

/// Вмикає або вимикає запис за ідентифікатором `джерело|назва`. Нічого не видаляє.
pub fn set_enabled(reg: &dyn Reg, id: &str, enable: bool) -> Result<String, String> {
    let (code, name) = id.split_once('|').ok_or("очікується ідентифікатор у вигляді джерело|назва")?;
    let src = Source::from_code(code).ok_or_else(|| format!("невідоме джерело '{code}'"))?;
    if name.is_empty() {
        return Err("порожня назва".into());
    }
    let hex = if enable { "020000000000000000000000" } else { "030000000000000000000000" };
    reg.add_binary(src.approved_key(), name, hex).map_err(|e| {
        if src.needs_admin() && e.contains("адміністратор") {
            format!("{e} (запис у спільній частині системи)")
        } else {
            e
        }
    })?;
    Ok(format!("{} {}", if enable { "Увімкнено" } else { "Вимкнено" }, name))
}

/// Розбирає `tasklist /fo csv /nh`: назва exe (нижній регістр) → МБ (кілька процесів однієї назви складаємо).
pub fn parse_tasklist_csv(text: &str) -> HashMap<String, f32> {
    let mut out: HashMap<String, f32> = HashMap::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.trim().trim_matches('"').split("\",\"").collect();
        if cols.len() < 5 {
            continue;
        }
        let name = cols[0].trim().to_lowercase();
        // «123 456 КБ» / «123,456 K»: беремо лише цифри, це кілобайти.
        let digits: String = cols[4].chars().filter(|c| c.is_ascii_digit()).collect();
        if let Ok(kb) = digits.parse::<f32>() {
            *out.entry(name).or_insert(0.0) += kb / 1024.0;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeReg {
        data: HashMap<String, String>,
        added: RefCell<Vec<(String, String, String)>>,
    }

    impl Reg for FakeReg {
        fn query(&self, key: &str) -> String {
            self.data.get(key).cloned().unwrap_or_default()
        }
        fn add_binary(&self, key: &str, name: &str, hex: &str) -> Result<(), String> {
            self.added.borrow_mut().push((key.into(), name.into(), hex.into()));
            Ok(())
        }
    }

    const RUN: &str = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n    OneDrive    REG_SZ    \"C:\\Users\\u\\AppData\\Local\\Microsoft\\OneDrive\\OneDrive.exe\" /background\r\n    Discord    REG_SZ    C:\\Users\\u\\AppData\\Local\\Discord\\Update.exe --processStart Discord.exe\r\n    My App Name    REG_EXPAND_SZ    %ProgramFiles%\\My App\\app.exe -min\r\n\r\n";
    const APPROVED: &str = "\r\nHKEY_CURRENT_USER\\...\\StartupApproved\\Run\r\n    OneDrive    REG_BINARY    030000000000000000000000\r\n    Discord    REG_BINARY    020000000000000000000000\r\n";

    #[test]
    fn parses_reg_output_with_spaces_in_names() {
        let v = parse_reg_values(RUN);
        assert_eq!(v.len(), 3);
        assert_eq!(v[2].name, "My App Name");
        assert_eq!(v[2].kind, "REG_EXPAND_SZ");
        assert!(v[0].data.starts_with("\"C:\\Users"));
    }

    #[test]
    fn exe_names() {
        assert_eq!(exe_name_from_command("\"C:\\Program Files\\X\\x.exe\" /min"), "x.exe");
        assert_eq!(exe_name_from_command("C:\\Program Files\\Y App\\y.EXE -a"), "y.exe");
        assert_eq!(exe_name_from_command("rundll32.exe foo.dll,Bar"), "rundll32.exe");
        assert_eq!(exe_name_from_command(""), "");
    }

    #[test]
    fn approved_flag() {
        assert_eq!(parse_approved("030000000000000000000000"), Some(false));
        assert_eq!(parse_approved("020000000000000000000000"), Some(true));
        assert_eq!(parse_approved("060000000000000000000000"), Some(true));
        assert_eq!(parse_approved(""), None);
    }

    #[test]
    fn lists_with_state_memory_and_hints() {
        let mut data = HashMap::new();
        data.insert(Source::HkcuRun.run_key().unwrap().to_string(), RUN.to_string());
        data.insert(Source::HkcuRun.approved_key().to_string(), APPROVED.to_string());
        let reg = FakeReg { data, added: RefCell::new(vec![]) };
        let mut mem = HashMap::new();
        mem.insert("onedrive.exe".to_string(), 90.0f32);
        let l = list(&reg, &mem);
        let one = l.iter().find(|e| e.name == "OneDrive").unwrap();
        assert!(!one.enabled, "у StartupApproved вимкнено");
        assert_eq!(one.mem_mb, Some(90.0));
        assert_eq!(one.hint, HintKind::Suggest);
        let ds = l.iter().find(|e| e.name == "Discord").unwrap();
        assert!(ds.enabled);
        let my = l.iter().find(|e| e.name == "My App Name").unwrap();
        assert!(my.enabled, "без запису в StartupApproved вважаємо увімкненим");
        assert_eq!(my.id(), "hkcu|My App Name");
    }

    #[test]
    fn set_enabled_writes_expected_value() {
        let reg = FakeReg { data: HashMap::new(), added: RefCell::new(vec![]) };
        assert_eq!(set_enabled(&reg, "hkcu|OneDrive", false).unwrap(), "Вимкнено OneDrive");
        set_enabled(&reg, "hklm|Foo Bar", true).unwrap();
        let a = reg.added.borrow();
        assert_eq!(a[0], (Source::HkcuRun.approved_key().to_string(), "OneDrive".to_string(), "030000000000000000000000".to_string()));
        assert_eq!(a[1].2, "020000000000000000000000");
        assert!(set_enabled(&reg, "bad", true).is_err());
        assert!(set_enabled(&reg, "zzz|x", true).is_err());
    }

    #[test]
    fn classify_keeps_drivers() {
        assert_eq!(classify("RtkAudUService", "rtkauduservice64.exe").0, HintKind::Keep);
        assert_eq!(classify("SecurityHealth", "securityhealthsystray.exe").0, HintKind::Keep);
        assert_eq!(classify("Spotify", "spotify.exe").0, HintKind::Suggest);
        assert_eq!(classify("Whatever", "whatever.exe").0, HintKind::Neutral);
    }

    #[test]
    fn tasklist_parse_sums_and_ignores_locale() {
        let t = "\"chrome.exe\",\"100\",\"Console\",\"1\",\"123,456 K\"\r\n\"chrome.exe\",\"101\",\"Console\",\"1\",\"1 024 КБ\"\r\n\"a.exe\",\"5\",\"Services\",\"0\",\"2 048 КБ\"\r\n";
        let m = parse_tasklist_csv(t);
        assert!((m["chrome.exe"] - (123456.0 + 1024.0) / 1024.0).abs() < 0.01);
        assert!((m["a.exe"] - 2.0).abs() < 0.01);
    }
}
