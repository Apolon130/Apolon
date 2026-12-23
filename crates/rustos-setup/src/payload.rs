//! Формат пакета з файлами, який вшивається в RustOS-Setup.exe. Спільний для build.rs (пакує) і програми (розпаковує).
//!
//! Пакет: `RSOSPK1\0`, u32 кількість, далі для кожного файлу: u16 довжина імені, ім'я (UTF-8, `/` як роздільник),
//! u64 довжина даних, дані. Усі числа little-endian.

pub const MAGIC: &[u8; 8] = b"RSOSPK1\0";

pub fn pack(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(files.len() as u32).to_le_bytes());
    for (name, data) in files {
        let nb = name.as_bytes();
        out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        out.extend_from_slice(nb);
        out.extend_from_slice(&(data.len() as u64).to_le_bytes());
        out.extend_from_slice(data);
    }
    out
}

pub fn unpack(data: &[u8]) -> Result<Vec<(String, &[u8])>, String> {
    // Порожній пакет (збірка без RUSTOS_PAYLOAD_DIR) це не помилка формату, а відсутність файлів.
    if data.is_empty() {
        return Ok(Vec::new());
    }
    let take = |pos: &mut usize, n: usize| -> Result<&[u8], String> {
        let end = pos.checked_add(n).filter(|e| *e <= data.len()).ok_or("пакет обірваний")?;
        let s = &data[*pos..end];
        *pos = end;
        Ok(s)
    };
    let mut pos = 0usize;
    if take(&mut pos, 8)? != MAGIC {
        return Err("це не пакет RustOS".into());
    }
    let count = u32::from_le_bytes(take(&mut pos, 4)?.try_into().unwrap()) as usize;
    let mut v = Vec::new();
    for _ in 0..count {
        let nl = u16::from_le_bytes(take(&mut pos, 2)?.try_into().unwrap()) as usize;
        let name = String::from_utf8(take(&mut pos, nl)?.to_vec()).map_err(|_| "ім'я файлу не UTF-8")?;
        let dl = u64::from_le_bytes(take(&mut pos, 8)?.try_into().unwrap());
        let dl = usize::try_from(dl).map_err(|_| "файл завеликий")?;
        v.push((name, take(&mut pos, dl)?));
    }
    Ok(v)
}

/// Безпечний відносний шлях: без `..`, без абсолютних шляхів, диска й зворотних скісних рисок.
pub fn safe_rel_path(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.contains('\\')
        && !name.contains(':')
        && name.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

/// Вибір користувача в інсталяторі.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub hotkey: bool,
    pub center_autostart: bool,
    pub presentmon: bool,
    /// Закрити теку від запису звичайних користувачів (Harden-RustOS-Acl.ps1). Типово вимкнено.
    pub harden: bool,
    /// Єдиний ярлик: на робочому столі (true) або в меню «Пуск» (false).
    pub desktop_shortcut: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { hotkey: true, center_autostart: false, presentmon: false, harden: false, desktop_shortcut: true }
    }
}

/// Додаткові аргументи для Install-RustOS.ps1.
pub fn install_args(o: &Options) -> Vec<&'static str> {
    let mut v = Vec::new();
    if !o.hotkey {
        v.push("-NoHotkey");
    }
    if o.center_autostart {
        v.push("-CenterAutostart");
    }
    if o.presentmon {
        v.push("-PresentMon");
    }
    if o.desktop_shortcut {
        v.push("-DesktopShortcut");
    }
    if !o.harden {
        v.push("-SkipHarden");
    }
    v
}

/// Перевіряє й нормалізує теку установки: локальний шлях `X:\\тека`, не корінь диска, без `..`, без заборонених символів
/// і не всередині теки Windows. Повертає шлях із `\\` без кінцевого роздільника.
pub fn validate_install_dir(input: &str) -> Result<String, String> {
    let t = input.trim().trim_matches('"').trim();
    if t.is_empty() {
        return Err("Вкажіть теку".into());
    }
    let p = t.replace('/', "\\");
    let b = p.as_bytes();
    if b.len() < 4 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'\\' {
        return Err("Потрібен повний шлях на диску, наприклад D:\\RustOS".into());
    }
    if p.chars().any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*') || (c as u32) < 0x20) || p[2..].contains(':') {
        return Err("У шляху є заборонені символи".into());
    }
    let comps: Vec<&str> = p[3..].split('\\').filter(|c| !c.is_empty()).collect();
    if comps.is_empty() {
        return Err("Оберіть теку, а не корінь диска".into());
    }
    if comps.iter().any(|c| *c == ".." || *c == "." || c.ends_with(' ') || c.ends_with('.')) {
        return Err("Некоректна назва теки у шляху".into());
    }
    if comps[0].eq_ignore_ascii_case("windows") {
        return Err("Не встановлюйте в теку Windows".into());
    }
    Ok(format!("{}{}:\\{}", p[..1].to_ascii_uppercase(), "", comps.join("\\")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_roundtrip() {
        let files = vec![("RustOS/a.exe".to_string(), vec![1, 2, 3]), ("scripts/x.ps1".to_string(), vec![]), ("Україна/ф.txt".to_string(), b"hi".to_vec())];
        let p = pack(&files);
        let u = unpack(&p).unwrap();
        assert_eq!(u.len(), 3);
        for ((n, d), (n2, d2)) in files.iter().zip(u.iter()) {
            assert_eq!(n, n2);
            assert_eq!(d.as_slice(), *d2);
        }
    }

    #[test]
    fn unpack_rejects_garbage_and_truncation() {
        assert_eq!(unpack(&[]).unwrap().len(), 0, "порожній пакет = немає файлів");
        assert!(unpack(b"not a pack at all").is_err());
        let p = pack(&[("a".to_string(), vec![9; 100])]);
        assert!(unpack(&p[..p.len() - 1]).is_err());
        assert!(unpack(&p[..10]).is_err());
    }

    #[test]
    fn paths_are_safe() {
        assert!(safe_rel_path("RustOS/fonts/ui.ttf"));
        assert!(!safe_rel_path("../x"));
        assert!(!safe_rel_path("a/../b"));
        assert!(!safe_rel_path("/abs"));
        assert!(!safe_rel_path("C:/x"));
        assert!(!safe_rel_path("a\\b"));
        assert!(!safe_rel_path(""));
        assert!(!safe_rel_path("a//b"));
    }

    #[test]
    fn args_follow_options() {
        assert_eq!(install_args(&Options::default()), vec!["-DesktopShortcut", "-SkipHarden"], "типово теку не закриваємо");
        let o = Options { hotkey: false, center_autostart: true, presentmon: true, harden: true, desktop_shortcut: false };
        assert_eq!(install_args(&o), vec!["-NoHotkey", "-CenterAutostart", "-PresentMon"]);
    }

    #[test]
    fn install_dir_validation() {
        assert_eq!(validate_install_dir(r"d:\RustOS").unwrap(), r"D:\RustOS");
        assert_eq!(validate_install_dir(" \"D:/Games/RustOS/\" ").unwrap(), r"D:\Games\RustOS");
        assert_eq!(validate_install_dir(r"C:\Program Files\RustOS").unwrap(), r"C:\Program Files\RustOS");
        for bad in ["", "RustOS", r"\\server\share\x", r"D:\", r"D:", r"D:\a\..\b", r"D:\Win:dows", r"D:\a*b", r"C:\Windows\RustOS", r"D:\dir.", r"1:\x"] {
            assert!(validate_install_dir(bad).is_err(), "{bad} має бути відхилено");
        }
    }
}
