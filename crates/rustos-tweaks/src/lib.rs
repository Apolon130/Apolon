//! Профіль оптимізацій Windows із повним відкатом.
//! Перед кожною зміною у журнал записується попереднє значення; `revert` повертає його
//! (або видаляє значення, якщо його раніше не існувало). Логіка не залежить від ОС:
//! доступ до реєстру прихований за трейтом `Registry`.

use std::fmt;

pub mod regexe;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hive {
    Hkcu,
    Hklm,
}

impl Hive {
    pub fn tag(self) -> &'static str {
        match self {
            Hive::Hkcu => "HKCU",
            Hive::Hklm => "HKLM",
        }
    }
    pub fn from_tag(s: &str) -> Option<Hive> {
        match s {
            "HKCU" => Some(Hive::Hkcu),
            "HKLM" => Some(Hive::Hklm),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegVal {
    Dword(u32),
    Sz(String),
}

impl fmt::Display for RegVal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegVal::Dword(n) => write!(f, "{n}"),
            RegVal::Sz(s) => write!(f, "\"{s}\""),
        }
    }
}

/// Група: що саме змінюємо. Користувач вибирає групи, нічого не застосовується мовчки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Безпечне для всіх, без прав адміністратора.
    Safe,
    /// Зовнішній вигляд (прозорість).
    Ui,
    /// Введення (акселерація миші): справа смаку.
    Input,
    /// Системні (HKLM): потрібні права адміністратора.
    System,
    /// Менше окремих процесів svchost (HKLM, потрібна перезавантаження). Лише за явним вибором.
    Svc,
    /// Експериментальні системні перемикачі (HKLM, потрібне перезавантаження). Лише за явним вибором.
    Exp,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Safe => "safe",
            Group::Ui => "ui",
            Group::Input => "input",
            Group::System => "system",
            Group::Svc => "svc",
            Group::Exp => "exp",
        }
    }
    pub fn parse(s: &str) -> Option<Group> {
        match s.trim().to_ascii_lowercase().as_str() {
            "safe" => Some(Group::Safe),
            "ui" => Some(Group::Ui),
            "input" => Some(Group::Input),
            "system" => Some(Group::System),
            "svc" => Some(Group::Svc),
            "exp" => Some(Group::Exp),
            _ => None,
        }
    }
}

pub struct Tweak {
    pub id: &'static str,
    pub title: &'static str,
    pub group: Group,
    pub hive: Hive,
    pub key: &'static str,
    pub name: &'static str,
    pub value: RegVal,
}

fn t(id: &'static str, title: &'static str, group: Group, hive: Hive, key: &'static str, name: &'static str, value: RegVal) -> Tweak {
    Tweak { id, title, group, hive, key, name, value }
}

pub fn catalog() -> Vec<Tweak> {
    use Group::*;
    use Hive::*;
    use RegVal::*;
    const PROF: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
    const GAMES: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
    vec![
        t("game_mode", "Ігровий режим Windows увімкнено", Safe, Hkcu, r"Software\Microsoft\GameBar", "AutoGameModeEnabled", Dword(1)),
        t("game_mode2", "Ігровий режим: дозволити автоматично", Safe, Hkcu, r"Software\Microsoft\GameBar", "AllowAutoGameMode", Dword(1)),
        t("dvr_store", "Фоновий запис ігор (Game DVR) вимкнено", Safe, Hkcu, r"System\GameConfigStore", "GameDVR_Enabled", Dword(0)),
        t("dvr_capture", "Запис екрана Game DVR вимкнено", Safe, Hkcu, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", Dword(0)),
        t("menu_delay", "Меню відкриваються без затримки", Safe, Hkcu, r"Control Panel\Desktop", "MenuShowDelay", Sz("0".into())),
        t("startup_delay", "Без штучної затримки автозапуску", Safe, Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", Dword(0)),
        t("transparency", "Ефекти прозорості вимкнено", Ui, Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", Dword(0)),
        t("mouse_speed", "Миша: без акселерації (1/3)", Input, Hkcu, r"Control Panel\Mouse", "MouseSpeed", Sz("0".into())),
        t("mouse_t1", "Миша: без акселерації (2/3)", Input, Hkcu, r"Control Panel\Mouse", "MouseThreshold1", Sz("0".into())),
        t("mouse_t2", "Миша: без акселерації (3/3)", Input, Hkcu, r"Control Panel\Mouse", "MouseThreshold2", Sz("0".into())),
        t("sys_resp", "Планувальник: більше часу активній програмі", System, Hklm, PROF, "SystemResponsiveness", Dword(10)),
        t("net_throttle", "Мережа: без обмеження пакетів мультимедіа", System, Hklm, PROF, "NetworkThrottlingIndex", Dword(0xffff_ffff)),
        t("games_gpu", "Задачі Games: пріоритет GPU 8", System, Hklm, GAMES, "GPU Priority", Dword(8)),
        t("games_prio", "Задачі Games: пріоритет 6", System, Hklm, GAMES, "Priority", Dword(6)),
        // На ПК з >3,5 ГБ Windows запускає кожну службу в окремому svchost. Поріг вище за обсяг RAM повертає старе об'єднання (потрібне перезавантаження).
        t("svchost_merge", "Менше процесів svchost (поріг розділення служб 64 ГБ; після перезавантаження)", Svc, Hklm, r"SYSTEM\CurrentControlSet\Control", "SvcHostSplitThresholdInKB", Dword(0x0400_0000)),
        // Квант планувальника: 0x26 = короткі кванти, фіксований розмір, найсильніший пріоритет активному вікну (типово 0x02).
        t("prio_separation", "Пріоритет активному вікну (Win32PrioritySeparation = 0x26; після перезавантаження)", Exp, Hklm, r"SYSTEM\CurrentControlSet\Control\PriorityControl", "Win32PrioritySeparation", Dword(0x26)),
        t("games_sched", "Задачі Games: категорія High", System, Hklm, GAMES, "Scheduling Category", Sz("High".into())),
    ]
}

pub trait Registry {
    fn get(&self, hive: Hive, key: &str, name: &str) -> Result<Option<RegVal>, String>;
    fn set(&mut self, hive: Hive, key: &str, name: &str, v: &RegVal) -> Result<(), String>;
    fn delete(&mut self, hive: Hive, key: &str, name: &str) -> Result<(), String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub hive: Hive,
    pub key: String,
    pub name: String,
    /// Значення до зміни; None: його не існувало.
    pub prev: Option<RegVal>,
}

#[derive(Debug, Clone, Default)]
pub struct Journal {
    pub entries: Vec<Entry>,
}

fn enc_val(v: &Option<RegVal>) -> String {
    match v {
        None => "-".into(),
        Some(RegVal::Dword(n)) => format!("d:{n}"),
        Some(RegVal::Sz(s)) => format!("s:{s}"),
    }
}

fn dec_val(s: &str) -> Option<Option<RegVal>> {
    if s == "-" {
        return Some(None);
    }
    if let Some(n) = s.strip_prefix("d:") {
        return n.parse().ok().map(|n| Some(RegVal::Dword(n)));
    }
    s.strip_prefix("s:").map(|t| Some(RegVal::Sz(t.to_string())))
}

impl Journal {
    pub fn to_text(&self) -> String {
        let mut o = String::new();
        for e in &self.entries {
            o.push_str(&format!("{}\t{}\t{}\t{}\t{}\n", e.id, e.hive.tag(), e.key, e.name, enc_val(&e.prev)));
        }
        o
    }

    pub fn from_text(text: &str) -> Journal {
        let mut j = Journal::default();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() != 5 {
                continue;
            }
            if let (Some(h), Some(prev)) = (Hive::from_tag(p[1]), dec_val(p[4].trim_end_matches('\r'))) {
                j.entries.push(Entry { id: p[0].into(), hive: h, key: p[2].into(), name: p[3].into(), prev });
            }
        }
        j
    }

    fn has(&self, hive: Hive, key: &str, name: &str) -> bool {
        self.entries.iter().any(|e| e.hive == hive && e.key.eq_ignore_ascii_case(key) && e.name.eq_ignore_ascii_case(name))
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub changed: Vec<String>,
    pub already: Vec<String>,
    pub failed: Vec<(String, String)>,
}

/// Застосовує вибрані групи. `persist` викликається після кожного оновлення журналу,
/// ще до самої зміни реєстру (журнал попереду дії).
pub fn apply(reg: &mut dyn Registry, groups: &[Group], journal: &mut Journal, persist: &mut dyn FnMut(&Journal)) -> Report {
    let mut rep = Report::default();
    for tw in catalog().iter().filter(|t| groups.contains(&t.group)) {
        let prev = match reg.get(tw.hive, tw.key, tw.name) {
            Ok(v) => v,
            Err(e) => {
                rep.failed.push((tw.title.into(), format!("читання: {e}")));
                continue;
            }
        };
        if prev.as_ref() == Some(&tw.value) {
            rep.already.push(tw.title.into());
            continue;
        }
        // Первинне значення зберігаємо лише раз: повторне застосування не затирає оригінал.
        let added = !journal.has(tw.hive, tw.key, tw.name);
        if added {
            journal.entries.push(Entry { id: tw.id.into(), hive: tw.hive, key: tw.key.into(), name: tw.name.into(), prev: prev.clone() });
            persist(journal);
        }
        match reg.set(tw.hive, tw.key, tw.name, &tw.value) {
            Ok(()) => rep.changed.push(tw.title.into()),
            Err(e) => {
                if added {
                    journal.entries.pop();
                    persist(journal);
                }
                rep.failed.push((tw.title.into(), e));
            }
        }
    }
    rep
}

/// Повертає все, що змінено, у зворотному порядку. Невдалі записи лишаються в журналі.
pub fn revert(reg: &mut dyn Registry, journal: &mut Journal, persist: &mut dyn FnMut(&Journal)) -> Report {
    let mut rep = Report::default();
    let mut keep: Vec<Entry> = Vec::new();
    while let Some(e) = journal.entries.pop() {
        let r = match &e.prev {
            Some(v) => reg.set(e.hive, &e.key, &e.name, v),
            None => reg.delete(e.hive, &e.key, &e.name),
        };
        match r {
            Ok(()) => rep.changed.push(e.id.clone()),
            Err(err) => {
                rep.failed.push((e.id.clone(), err));
                keep.push(e);
            }
        }
    }
    keep.reverse();
    journal.entries = keep;
    persist(journal);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Fake {
        m: HashMap<String, RegVal>,
        fail_hklm: bool,
    }
    fn k(h: Hive, key: &str, n: &str) -> String {
        format!("{}\\{}\\{}", h.tag(), key.to_lowercase(), n.to_lowercase())
    }
    impl Registry for Fake {
        fn get(&self, h: Hive, key: &str, n: &str) -> Result<Option<RegVal>, String> {
            Ok(self.m.get(&k(h, key, n)).cloned())
        }
        fn set(&mut self, h: Hive, key: &str, n: &str, v: &RegVal) -> Result<(), String> {
            if self.fail_hklm && h == Hive::Hklm {
                return Err("відмовлено у доступі".into());
            }
            self.m.insert(k(h, key, n), v.clone());
            Ok(())
        }
        fn delete(&mut self, h: Hive, key: &str, n: &str) -> Result<(), String> {
            self.m.remove(&k(h, key, n));
            Ok(())
        }
    }

    #[test]
    fn apply_then_revert_restores_exactly() {
        let mut reg = Fake::default();
        reg.m.insert(k(Hive::Hkcu, r"Control Panel\Desktop", "MenuShowDelay"), RegVal::Sz("400".into()));
        let before = reg.m.clone();
        let mut j = Journal::default();
        let r = apply(&mut reg, &[Group::Safe, Group::Input], &mut j, &mut |_| {});
        assert!(r.failed.is_empty());
        assert_eq!(reg.m.get(&k(Hive::Hkcu, r"Control Panel\Desktop", "MenuShowDelay")), Some(&RegVal::Sz("0".into())));
        let r = revert(&mut reg, &mut j, &mut |_| {});
        assert!(r.failed.is_empty());
        assert_eq!(reg.m, before, "після відкату реєстр має збігатися з початковим");
        assert!(j.entries.is_empty());
    }

    #[test]
    fn second_apply_keeps_original_snapshot() {
        let mut reg = Fake::default();
        reg.m.insert(k(Hive::Hkcu, r"Control Panel\Desktop", "MenuShowDelay"), RegVal::Sz("400".into()));
        let before = reg.m.clone();
        let mut j = Journal::default();
        apply(&mut reg, &[Group::Safe], &mut j, &mut |_| {});
        let n = j.entries.len();
        let r = apply(&mut reg, &[Group::Safe], &mut j, &mut |_| {});
        assert_eq!(j.entries.len(), n);
        assert!(r.changed.is_empty() && !r.already.is_empty());
        revert(&mut reg, &mut j, &mut |_| {});
        assert_eq!(reg.m, before);
    }

    #[test]
    fn failed_write_leaves_no_journal_entry_and_others_proceed() {
        let mut reg = Fake { fail_hklm: true, ..Default::default() };
        let mut j = Journal::default();
        let r = apply(&mut reg, &[Group::System, Group::Safe], &mut j, &mut |_| {});
        assert_eq!(r.failed.len(), 5);
        assert!(!r.changed.is_empty());
        assert!(j.entries.iter().all(|e| e.hive == Hive::Hkcu));
    }

    #[test]
    fn journal_is_persisted_before_each_change() {
        let mut reg = Fake::default();
        let mut j = Journal::default();
        let mut snapshots = 0;
        apply(&mut reg, &[Group::Safe], &mut j, &mut |_| snapshots += 1);
        assert_eq!(snapshots, j.entries.len());
        assert!(snapshots > 0);
    }

    #[test]
    fn journal_text_roundtrip_with_bom_and_values() {
        let j = Journal {
            entries: vec![
                Entry { id: "a".into(), hive: Hive::Hkcu, key: r"A\B".into(), name: "N 1".into(), prev: None },
                Entry { id: "b".into(), hive: Hive::Hklm, key: r"C".into(), name: "M".into(), prev: Some(RegVal::Dword(4294967295)) },
                Entry { id: "c".into(), hive: Hive::Hkcu, key: r"D".into(), name: "S".into(), prev: Some(RegVal::Sz("x y".into())) },
            ],
        };
        let t = format!("\u{feff}{}", j.to_text());
        assert_eq!(Journal::from_text(&t).entries, j.entries);
    }
}
