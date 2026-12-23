//! Помічник із файлом підкачки: показує поточні налаштування, радить фіксований розмір і вміє змінити його та повернути назад.
//! Зміна діє після перезавантаження. Попереднє значення реєстру зберігається у журналі.
use std::path::Path;

pub const MM_KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";

#[derive(Debug, Clone, PartialEq)]
pub struct PagingEntry {
    pub path: String,
    pub initial_mb: u32,
    pub max_mb: u32,
}

impl PagingEntry {
    /// `?:\pagefile.sys`: Windows сама керує файлами підкачки на всіх дисках.
    pub fn is_automatic(&self) -> bool {
        self.path.starts_with('?')
    }
    /// Розмір 0 0: керує система на цьому диску.
    pub fn is_system_managed(&self) -> bool {
        !self.is_automatic() && self.initial_mb == 0 && self.max_mb == 0
    }
}

/// Розбирає значення `PagingFiles` (рядки через `\0`, як друкує reg.exe, або справжній NUL).
pub fn parse_paging(raw: &str) -> Vec<PagingEntry> {
    raw.replace('\0', "\\0")
        .split("\\0")
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            let lower = l.to_lowercase();
            let end = lower.find(".sys")? + 4;
            let path = l[..end].to_string();
            let mut nums = l[end..].split_whitespace().map(|n| n.parse::<u32>().unwrap_or(0));
            Some(PagingEntry { path, initial_mb: nums.next().unwrap_or(0), max_mb: nums.next().unwrap_or(0) })
        })
        .collect()
}

pub fn describe(entries: &[PagingEntry]) -> String {
    if entries.is_empty() {
        return "файл підкачки вимкнено".into();
    }
    entries
        .iter()
        .map(|e| {
            if e.is_automatic() {
                "автоматично (розмір і диск обирає Windows)".to_string()
            } else if e.is_system_managed() {
                format!("{}: розмір обирає система", e.path)
            } else if e.initial_mb == e.max_mb {
                format!("{}: фіксований {} МБ", e.path, e.initial_mb)
            } else {
                format!("{}: від {} до {} МБ", e.path, e.initial_mb, e.max_mb)
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Скільки МБ радимо для фіксованого файлу підкачки. None: радити нічого, або місця на диску замало.
pub fn recommend(ram_mb: u64, free_mb: u64) -> Option<u32> {
    let size: u64 = match ram_mb {
        0 => return None,
        r if r <= 4096 => 8192,
        r if r <= 8192 => 12288,
        r if r <= 16384 => 8192,
        _ => return None, // багато пам'яті: автоматичне керування зазвичай достатнє
    };
    // залишаємо запас на диску
    if free_mb < size + 10 * 1024 {
        return None;
    }
    Some(size as u32)
}

pub trait Sys {
    /// Сире значення `PagingFiles` (None, якщо немає).
    fn paging_files(&self) -> Option<String>;
    fn set_paging_files(&self, raw: &str) -> Result<(), String>;
    /// (усього ОЗП, вільно на системному диску), МБ.
    fn ram_and_free_mb(&self) -> Option<(u64, u64)>;
    fn system_drive(&self) -> String;
}

pub struct RealSys;

fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// Розбирає `reg query ... /v PagingFiles`: значення типу REG_MULTI_SZ.
pub fn parse_paging_query(out: &str) -> Option<String> {
    for line in out.lines() {
        if let Some(i) = line.find("    REG_MULTI_SZ") {
            let rest = &line[i + 4 + "REG_MULTI_SZ".len()..];
            return Some(rest.trim().to_string());
        }
    }
    None
}

impl Sys for RealSys {
    fn paging_files(&self) -> Option<String> {
        let o = hidden(std::process::Command::new("reg").args(["query", MM_KEY, "/v", "PagingFiles"])).output().ok()?;
        if !o.status.success() {
            return None;
        }
        parse_paging_query(&String::from_utf8_lossy(&o.stdout))
    }

    fn set_paging_files(&self, raw: &str) -> Result<(), String> {
        let o = hidden(std::process::Command::new("reg").args(["add", MM_KEY, "/v", "PagingFiles", "/t", "REG_MULTI_SZ", "/d", raw, "/f"]))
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

    fn ram_and_free_mb(&self) -> Option<(u64, u64)> {
        let script = "$c=(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory; $d=(Get-PSDrive -Name ($env:SystemDrive.TrimEnd(':'))).Free; \"$c $d\"";
        let o = hidden(std::process::Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script])).output().ok()?;
        let t = String::from_utf8_lossy(&o.stdout).to_string();
        let mut it = t.split_whitespace().map(|x| x.parse::<u64>().ok());
        let ram = it.next()??;
        let free = it.next()??;
        Some((ram / 1_048_576, free / 1_048_576))
    }

    fn system_drive(&self) -> String {
        std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into())
    }
}

/// Текст для користувача: що зараз і що радимо.
pub fn status_text(sys: &dyn Sys) -> String {
    let entries = sys.paging_files().map(|r| parse_paging(&r)).unwrap_or_default();
    let mut t = format!("Зараз: {}\n", describe(&entries));
    match sys.ram_and_free_mb() {
        Some((ram, free)) => {
            t.push_str(&format!("ОЗП: {:.1} ГБ; вільно на системному диску: {:.0} ГБ\n", ram as f64 / 1024.0, free as f64 / 1024.0));
            match recommend(ram, free) {
                Some(s) => {
                    let already = entries.len() == 1 && entries[0].initial_mb == s && entries[0].max_mb == s;
                    if already {
                        t.push_str(&format!("Уже виставлено рекомендований фіксований розмір {s} МБ.\n"));
                    } else {
                        t.push_str(&format!("Рекомендація: фіксований розмір {s} МБ (початковий = максимальний): менше «розтягувань» файлу під навантаженням.\n"));
                    }
                }
                None => t.push_str("Рекомендація: зміна не потрібна або на диску замало вільного місця (потрібен розмір плюс 10 ГБ запасу).\n"),
            }
        }
        None => t.push_str("Не вдалося дізнатись обсяг ОЗП і вільне місце.\n"),
    }
    t
}

/// Виставляє фіксований розмір. Попереднє значення пишемо в журнал (якщо його там ще немає), діє після перезавантаження.
pub fn apply(sys: &dyn Sys, journal: &Path, size_override: Option<u32>) -> Result<String, String> {
    let raw = sys.paging_files().unwrap_or_default();
    let entries = parse_paging(&raw);
    if entries.len() > 1 {
        return Err("файли підкачки налаштовано на кількох дисках: змініть вручну (Параметри системи → Швидкодія → Додатково)".into());
    }
    let (ram, free) = sys.ram_and_free_mb().ok_or("не вдалося дізнатись обсяг ОЗП і вільне місце")?;
    let size = match size_override {
        Some(s) => s,
        None => recommend(ram, free).ok_or("для цього ПК рекомендації немає або замало місця на диску; вкажіть --size вручну")?,
    };
    if size < 2048 {
        return Err("розмір менший за 2048 МБ не дозволено".into());
    }
    if (size as u64) > ram * 3 {
        return Err(format!("розмір {size} МБ більший за потрійний обсяг ОЗП ({} МБ)", ram * 3));
    }
    if free < size as u64 + 10 * 1024 {
        return Err(format!("замало місця: вільно {free} МБ, потрібно {size} МБ плюс 10 ГБ запасу"));
    }
    let drive = match entries.first() {
        Some(e) if !e.is_automatic() => e.path.chars().take(2).collect::<String>(),
        _ => sys.system_drive(),
    };
    if !journal.exists() {
        std::fs::write(journal, &raw).map_err(|e| format!("не вдалося записати журнал {}: {e}", journal.display()))?;
    }
    sys.set_paging_files(&format!("{drive}\\pagefile.sys {size} {size}"))?;
    Ok(format!("Виставлено {drive}\\pagefile.sys: {size} МБ. Зміна діє після перезавантаження. Повернути: rustos_pagefile revert."))
}

/// Повертає значення, що було до `apply`.
pub fn revert(sys: &dyn Sys, journal: &Path) -> Result<String, String> {
    let prev = std::fs::read_to_string(journal).map_err(|_| "немає збереженого попереднього значення: нічого повертати".to_string())?;
    let prev = prev.trim_end_matches(['\r', '\n']).to_string();
    sys.set_paging_files(&prev)?;
    let _ = std::fs::remove_file(journal);
    Ok(format!("Повернуто: {}. Зміна діє після перезавантаження.", describe(&parse_paging(&prev))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Fake {
        raw: RefCell<Option<String>>,
        ram_free: Option<(u64, u64)>,
    }

    impl Sys for Fake {
        fn paging_files(&self) -> Option<String> {
            self.raw.borrow().clone()
        }
        fn set_paging_files(&self, raw: &str) -> Result<(), String> {
            *self.raw.borrow_mut() = Some(raw.to_string());
            Ok(())
        }
        fn ram_and_free_mb(&self) -> Option<(u64, u64)> {
            self.ram_free
        }
        fn system_drive(&self) -> String {
            "C:".into()
        }
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("rustos-pf-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn parses_variants() {
        assert!(parse_paging("?:\\pagefile.sys")[0].is_automatic());
        let e = parse_paging("C:\\pagefile.sys 0 0");
        assert!(e[0].is_system_managed());
        let e = parse_paging("C:\\pagefile.sys 4096 8192\\0D:\\pagefile.sys 1024 1024");
        assert_eq!(e.len(), 2);
        assert_eq!((e[0].initial_mb, e[0].max_mb), (4096, 8192));
        assert_eq!(parse_paging(""), vec![]);
        assert!(describe(&parse_paging("C:\\pagefile.sys 12288 12288")).contains("фіксований 12288"));
    }

    #[test]
    fn query_output_parsed() {
        let out = "\r\nHKEY_LOCAL_MACHINE\\...\\Memory Management\r\n    PagingFiles    REG_MULTI_SZ    C:\\pagefile.sys 0 0\r\n\r\n";
        assert_eq!(parse_paging_query(out).as_deref(), Some("C:\\pagefile.sys 0 0"));
        assert_eq!(parse_paging_query("nothing"), None);
    }

    #[test]
    fn recommendations() {
        assert_eq!(recommend(8192, 100_000), Some(12288));
        assert_eq!(recommend(8192, 15_000), None, "замало місця");
        assert_eq!(recommend(4096, 100_000), Some(8192));
        assert_eq!(recommend(32768, 500_000), None);
        assert_eq!(recommend(0, 1), None);
    }

    #[test]
    fn apply_then_revert_roundtrip() {
        let sys = Fake { raw: RefCell::new(Some("?:\\pagefile.sys".into())), ram_free: Some((8192, 80_000)) };
        let j = tmp("a.txt");
        let msg = apply(&sys, &j, None).unwrap();
        assert!(msg.contains("12288"));
        assert_eq!(sys.paging_files().as_deref(), Some("C:\\pagefile.sys 12288 12288"));
        // повторний apply не затирає оригінал у журналі
        apply(&sys, &j, Some(8192)).unwrap();
        assert_eq!(std::fs::read_to_string(&j).unwrap(), "?:\\pagefile.sys");
        revert(&sys, &j).unwrap();
        assert_eq!(sys.paging_files().as_deref(), Some("?:\\pagefile.sys"));
        assert!(!j.exists());
        assert!(revert(&sys, &j).is_err());
    }

    #[test]
    fn apply_refuses_unsafe_cases() {
        let j = tmp("b.txt");
        let multi = Fake { raw: RefCell::new(Some("C:\\pagefile.sys 0 0\\0D:\\pagefile.sys 0 0".into())), ram_free: Some((8192, 80_000)) };
        assert!(apply(&multi, &j, None).is_err());
        let small = Fake { raw: RefCell::new(Some("?:\\pagefile.sys".into())), ram_free: Some((8192, 20_000)) };
        assert!(apply(&small, &j, Some(12288)).is_err(), "замало місця");
        let ok = Fake { raw: RefCell::new(None), ram_free: Some((8192, 80_000)) };
        assert!(apply(&ok, &j, Some(1024)).is_err(), "менше мінімуму");
        assert!(apply(&ok, &j, Some(30_000)).is_err(), "більше трьох ОЗП");
        assert!(!j.exists(), "при відмові журнал не створюється");
        let _ = std::fs::remove_file(&j);
    }

    #[test]
    fn status_mentions_recommendation() {
        let sys = Fake { raw: RefCell::new(Some("C:\\pagefile.sys 12288 12288".into())), ram_free: Some((8192, 80_000)) };
        assert!(status_text(&sys).contains("Уже виставлено"));
        let sys2 = Fake { raw: RefCell::new(Some("?:\\pagefile.sys".into())), ram_free: Some((8192, 80_000)) };
        assert!(status_text(&sys2).contains("Рекомендація: фіксований розмір 12288"));
    }
}
