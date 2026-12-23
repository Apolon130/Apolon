#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! rustos_hotkey: фонова програма без вікна. Глобальна гаряча клавіша вмикає й вимикає BOOST
//! (за замовчуванням Ctrl+Alt+G). Натискати її можна просто в грі: rustos_boost бере активне
//! вікно як гру, яку не чіпаємо. Про результат повідомляє звук: вмикання, вимикання або помилка.
//!
//! Налаштування: %LOCALAPPDATA%\RustOS\hotkey.cfg, рядки `hotkey=ctrl+alt+g` і `mode=social|max`.

use std::fs;
use std::path::{Path, PathBuf};

const MOD_ALT: u32 = 0x1;
const MOD_CONTROL: u32 = 0x2;
const MOD_SHIFT: u32 = 0x4;
const MOD_WIN: u32 = 0x8;

#[derive(Debug, PartialEq, Eq, Clone)]
struct Cfg {
    mods: u32,
    vk: u32,
    mode: String,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg { mods: MOD_CONTROL | MOD_ALT, vk: b'G' as u32, mode: "social".into() }
    }
}

/// "ctrl+alt+g" -> (модифікатори, код клавіші). Потрібен хоча б один модифікатор:
/// глобальна клавіша без нього зламала б звичайне введення тексту.
fn parse_hotkey(spec: &str) -> Result<(u32, u32), String> {
    let parts: Vec<String> = spec.split('+').map(|p| p.trim().to_ascii_lowercase()).filter(|p| !p.is_empty()).collect();
    let (key, mod_names) = parts.split_last().ok_or("порожня гаряча клавіша")?;
    let mut mods = 0;
    for m in mod_names {
        mods |= match m.as_str() {
            "ctrl" | "control" => MOD_CONTROL,
            "alt" => MOD_ALT,
            "shift" => MOD_SHIFT,
            "win" => MOD_WIN,
            other => return Err(format!("невідомий модифікатор «{other}» (ctrl, alt, shift, win)")),
        };
    }
    if mods == 0 {
        return Err("потрібен хоча б один модифікатор (ctrl, alt, shift, win)".into());
    }
    let vk = if key.len() == 1 {
        let c = key.as_bytes()[0];
        match c {
            b'a'..=b'z' => (c - b'a' + b'A') as u32,
            b'0'..=b'9' => c as u32,
            _ => return Err(format!("клавіша «{key}» не підтримується")),
        }
    } else if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=12).contains(n)) {
        0x70 + n - 1
    } else {
        return Err(format!("клавіша «{key}» не підтримується (літера, цифра або F1-F12)"));
    };
    Ok((mods, vk))
}

fn parse_cfg(text: &str) -> Result<Cfg, String> {
    let mut cfg = Cfg::default();
    for raw in text.lines() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match k.trim() {
            "hotkey" => {
                let (m, vk) = parse_hotkey(v)?;
                cfg.mods = m;
                cfg.vk = vk;
            }
            "mode" => match v.trim() {
                "social" | "max" => cfg.mode = v.trim().to_string(),
                other => return Err(format!("невідомий режим «{other}» (social або max)")),
            },
            _ => {}
        }
    }
    Ok(cfg)
}

fn user_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("RustOS")
}

fn log(msg: &str) {
    let dir = user_dir();
    let _ = fs::create_dir_all(&dir);
    let p = dir.join("hotkey.log");
    // Лог не росте безмежно: понад 100 КБ починаємо спочатку.
    if fs::metadata(&p).map(|m| m.len() > 100_000).unwrap_or(false) {
        let _ = fs::remove_file(&p);
    }
    use std::io::Write;
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}

fn boost_active() -> bool {
    let t = fs::read_to_string(user_dir().join("boost-state.txt")).unwrap_or_default();
    t.trim_start_matches('\u{feff}').lines().any(|l| l.trim() == "active=1")
}

fn tool_path(name: &str) -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(me) = std::env::current_exe() {
        if let Some(d) = me.parent() {
            c.push(d.join(name));
        }
    }
    c.push(Path::new(r"C:\RustOS").join(name));
    c.push(Path::new(r"C:\RustOS\Bin").join(name));
    c.into_iter().find(|p| p.exists())
}

#[cfg(windows)]
fn hide(cmd: &mut std::process::Command) -> &mut std::process::Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000)
}

/// Перемикає BOOST. Повертає (тепер_увімкнено, успіх).
#[cfg(windows)]
fn toggle(mode: &str) -> (bool, bool) {
    let Some(exe) = tool_path("rustos_boost.exe") else {
        log("не знайдено rustos_boost.exe");
        return (false, false);
    };
    let was_on = boost_active();
    let mut cmd = std::process::Command::new(exe);
    if was_on {
        cmd.arg("off");
    } else {
        // Без --game: rustos_boost бере активне вікно (гру, у якій натиснули клавішу).
        cmd.args(["on", "--mode", mode]);
    }
    match hide(&mut cmd).output() {
        Ok(o) => {
            let last = String::from_utf8_lossy(&o.stdout).lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
            log(&format!("{} -> код {:?}: {last}", if was_on { "off" } else { "on" }, o.status.code()));
            (!was_on, o.status.success())
        }
        Err(e) => {
            log(&format!("не запустилось: {e}"));
            (was_on, false)
        }
    }
}

#[cfg(windows)]
fn main() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey;
    use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    // Лише один екземпляр.
    let name: Vec<u16> = "Local\\RustOS_Hotkey".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _m = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        // Мьютекс живе до кінця процесу: _m навмисно не закриваємо.
        let _ = _m;
    }

    // Після перезавантаження посеред BOOST-сеансу повертаємо зміни самі (живий сеанс не чіпається).
    if let Some(exe) = tool_path("rustos_boost.exe") {
        if let Ok(o) = hide(std::process::Command::new(exe).arg("autorecover")).output() {
            let out = String::from_utf8_lossy(&o.stdout);
            let out = out.trim();
            if !out.is_empty() {
                log(&format!("автовідновлення: {}", out.lines().last().unwrap_or("")));
            }
        }
    }

    let cfg = match fs::read_to_string(user_dir().join("hotkey.cfg")) {
        Ok(t) => match parse_cfg(&t) {
            Ok(c) => c,
            Err(e) => {
                log(&format!("hotkey.cfg: {e}; використовую стандартну Ctrl+Alt+G"));
                Cfg::default()
            }
        },
        Err(_) => Cfg::default(),
    };

    let ok = unsafe { RegisterHotKey(0 as HWND, 1, cfg.mods | 0x4000 /* MOD_NOREPEAT */, cfg.vk) };
    if ok == 0 {
        log("не вдалося зареєструвати гарячу клавішу (можливо, її вже зайняла інша програма)");
        unsafe { MessageBeep(0x10) };
        return;
    }
    log(&format!("запущено: mods={} vk={} mode={}", cfg.mods, cfg.vk, cfg.mode));

    let busy = Arc::new(AtomicBool::new(false));
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    loop {
        let r = unsafe { GetMessageW(&mut msg, 0 as HWND, 0, 0) };
        if r <= 0 {
            break;
        }
        if msg.message == WM_HOTKEY {
            if busy.swap(true, Ordering::SeqCst) {
                continue; // попередній перемикач ще виконується
            }
            let busy2 = Arc::clone(&busy);
            let mode = cfg.mode.clone();
            std::thread::spawn(move || {
                let (now_on, ok) = toggle(&mode);
                unsafe {
                    // 0x40: звук «інформація» = увімкнено; 0: стандартний = вимкнено; 0x10: помилка.
                    MessageBeep(if !ok { 0x10 } else if now_on { 0x40 } else { 0 });
                }
                busy2.store(false, Ordering::SeqCst);
            });
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("rustos_hotkey працює лише у Windows");
    let _ = (parse_cfg(""), boost_active(), tool_path(""));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_ctrl_alt_g_social() {
        assert_eq!(parse_cfg("").unwrap(), Cfg { mods: MOD_CONTROL | MOD_ALT, vk: b'G' as u32, mode: "social".into() });
    }

    #[test]
    fn parses_hotkey_and_mode_with_bom_and_comments() {
        let c = parse_cfg("\u{feff}# коментар\nhotkey = Ctrl+Shift+F9\nmode=max\n").unwrap();
        assert_eq!(c.mods, MOD_CONTROL | MOD_SHIFT);
        assert_eq!(c.vk, 0x70 + 8);
        assert_eq!(c.mode, "max");
    }

    #[test]
    fn keys_digits_and_letters() {
        assert_eq!(parse_hotkey("alt+7").unwrap(), (MOD_ALT, b'7' as u32));
        assert_eq!(parse_hotkey("win+b").unwrap(), (MOD_WIN, b'B' as u32));
        assert_eq!(parse_hotkey("ctrl+f12").unwrap().1, 0x7B);
    }

    #[test]
    fn rejects_unsafe_or_unknown() {
        assert!(parse_hotkey("g").is_err(), "без модифікатора не можна");
        assert!(parse_hotkey("ctrl+").is_err());
        assert!(parse_hotkey("ctrl+f13").is_err());
        assert!(parse_hotkey("super+g").is_err());
        assert!(parse_hotkey("ctrl+;").is_err());
        assert!(parse_cfg("mode=turbo").is_err());
    }
}
