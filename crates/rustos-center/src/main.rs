#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! RustOS Центр керування: звичайне вікно з вкладками. Саму роботу виконують інструменти
//! (rustos_boost, rustos_games, rustos_diag, rustos_tweaks і скрипт налаштування), Центр лише
//! запускає їх у фоні й показує результат.

mod setup_wiz;
mod update_ui;
mod modes;
mod recovery;
mod ring;
mod verdict;

use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Vec2};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Номер збірки для порівняння з тегом релізу (v128 → 128). Збільшується при випуску (scripts/Publish-Release.ps1).
const APP_BUILD: u32 = 140;
const ROOT: &str = r"C:\RustOS";

// Палітра: набір пресетів, активний вибирається в Налаштуваннях і зберігається в ui.cfg.
#[derive(Clone, Copy)]
struct Pal {
    name: &'static str,
    bg: Color32,
    sidebar: Color32,
    panel: Color32,
    elev: Color32,
    border: Color32,
    border2: Color32,
    text: Color32,
    muted: Color32,
    faint: Color32,
    /// Основний акцент (кнопки, активні елементи).
    accent: Color32,
    /// Другорядний акцент (наведення, градієнти).
    purple: Color32,
    /// Увага й помилки.
    red: Color32,
    /// Колір тексту на акценті.
    on_accent: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const PRESETS: [Pal; 8] = [
    Pal {
        name: "Неон",
        bg: rgb(0x14, 0x0F, 0x1C),
        sidebar: rgb(0x19, 0x13, 0x23),
        panel: rgb(0x1D, 0x16, 0x29),
        elev: rgb(0x2A, 0x1F, 0x3C),
        border: rgb(0x32, 0x25, 0x47),
        border2: rgb(0x4A, 0x37, 0x69),
        text: rgb(0xEE, 0xEA, 0xF4),
        muted: rgb(0xA8, 0x9F, 0xB8),
        faint: rgb(0x88, 0x7E, 0x9B),
        accent: rgb(0xF0, 0x52, 0x9C),
        purple: rgb(0x9B, 0x6B, 0xFF),
        red: rgb(0xFF, 0x4D, 0x5E),
        on_accent: rgb(0x14, 0x0F, 0x1C),
    },
    Pal {
        name: "Сутінки",
        bg: rgb(0x17, 0x14, 0x20),
        sidebar: rgb(0x1B, 0x18, 0x26),
        panel: rgb(0x21, 0x1D, 0x2E),
        elev: rgb(0x2D, 0x28, 0x3F),
        border: rgb(0x38, 0x32, 0x4D),
        border2: rgb(0x4D, 0x45, 0x6B),
        text: rgb(0xEC, 0xE9, 0xF3),
        muted: rgb(0xA9, 0xA3, 0xBA),
        faint: rgb(0x8A, 0x84, 0x9E),
        accent: rgb(0xD9, 0x7B, 0xB6),
        purple: rgb(0x9A, 0x86, 0xE8),
        red: rgb(0xF0, 0x6A, 0x7A),
        on_accent: rgb(0x17, 0x14, 0x20),
    },
    Pal {
        name: "Океан",
        bg: rgb(0x0F, 0x16, 0x20),
        sidebar: rgb(0x12, 0x1B, 0x27),
        panel: rgb(0x16, 0x21, 0x30),
        elev: rgb(0x20, 0x2F, 0x44),
        border: rgb(0x27, 0x3A, 0x52),
        border2: rgb(0x38, 0x54, 0x77),
        text: rgb(0xE8, 0xEF, 0xF7),
        muted: rgb(0x9F, 0xB2, 0xC7),
        faint: rgb(0x7A, 0x8F, 0xA8),
        accent: rgb(0x45, 0xB6, 0xF2),
        purple: rgb(0x7B, 0x8C, 0xFF),
        red: rgb(0xFF, 0x5C, 0x6C),
        on_accent: rgb(0x0F, 0x16, 0x20),
    },
    Pal {
        name: "Смарагд",
        bg: rgb(0x0F, 0x18, 0x16),
        sidebar: rgb(0x12, 0x1E, 0x1B),
        panel: rgb(0x16, 0x26, 0x22),
        elev: rgb(0x20, 0x37, 0x31),
        border: rgb(0x27, 0x44, 0x3C),
        border2: rgb(0x38, 0x62, 0x57),
        text: rgb(0xE8, 0xF4, 0xF0),
        muted: rgb(0x9F, 0xBC, 0xB2),
        faint: rgb(0x7A, 0x9A, 0x8F),
        accent: rgb(0x3D, 0xD9, 0x9A),
        purple: rgb(0x4F, 0xC3, 0xD9),
        red: rgb(0xFF, 0x5C, 0x6C),
        on_accent: rgb(0x0F, 0x18, 0x16),
    },
    Pal {
        name: "Захід",
        bg: rgb(0x1B, 0x13, 0x10),
        sidebar: rgb(0x21, 0x17, 0x13),
        panel: rgb(0x29, 0x1C, 0x17),
        elev: rgb(0x3B, 0x28, 0x20),
        border: rgb(0x4A, 0x32, 0x28),
        border2: rgb(0x6B, 0x47, 0x37),
        text: rgb(0xF5, 0xEC, 0xE8),
        muted: rgb(0xBC, 0xA8, 0x9F),
        faint: rgb(0x9A, 0x86, 0x7C),
        accent: rgb(0xFF, 0x8A, 0x4C),
        purple: rgb(0xFF, 0x5E, 0x84),
        red: rgb(0xFF, 0x4D, 0x4D),
        on_accent: rgb(0x1B, 0x13, 0x10),
    },
    Pal {
        name: "Світла",
        bg: rgb(0xF4, 0xF2, 0xF8),
        sidebar: rgb(0xEC, 0xE9, 0xF3),
        panel: rgb(0xFF, 0xFF, 0xFF),
        elev: rgb(0xED, 0xE9, 0xF5),
        border: rgb(0xDD, 0xD6, 0xEA),
        border2: rgb(0xC4, 0xB8, 0xDA),
        text: rgb(0x22, 0x1B, 0x2E),
        muted: rgb(0x5D, 0x54, 0x70),
        faint: rgb(0x7C, 0x73, 0x90),
        accent: rgb(0xC9, 0x1F, 0x74),
        purple: rgb(0x6F, 0x42, 0xE0),
        red: rgb(0xC6, 0x28, 0x3A),
        on_accent: rgb(0xFF, 0xFF, 0xFF),
    },
    Pal {
        name: "Футур",
        bg: rgb(0x05, 0x08, 0x0F),
        sidebar: rgb(0x07, 0x0C, 0x16),
        panel: rgb(0x0A, 0x12, 0x1F),
        elev: rgb(0x11, 0x1D, 0x30),
        border: rgb(0x16, 0x32, 0x4A),
        border2: rgb(0x1F, 0x58, 0x78),
        text: rgb(0xE6, 0xF6, 0xFF),
        muted: rgb(0x9C, 0xB8, 0xCC),
        faint: rgb(0x73, 0x96, 0xAD),
        accent: rgb(0x00, 0xE5, 0xFF),
        purple: rgb(0x8C, 0x6B, 0xFF),
        red: rgb(0xFF, 0x4D, 0x7A),
        on_accent: rgb(0x03, 0x08, 0x0F),
    },
    Pal {
        name: "Скло",
        bg: rgb(0x0B, 0x0B, 0x1E),
        sidebar: rgb(0x0E, 0x0E, 0x26),
        panel: rgb(0x16, 0x16, 0x3A),
        elev: rgb(0x20, 0x20, 0x4C),
        border: rgb(0x34, 0x34, 0x62),
        border2: rgb(0x4C, 0x4C, 0x86),
        text: rgb(0xF2, 0xF1, 0xFF),
        muted: rgb(0xC2, 0xC0, 0xE0),
        faint: rgb(0x9E, 0x9C, 0xC8),
        accent: rgb(0x9C, 0x8C, 0xFF),
        purple: rgb(0x4F, 0xC3, 0xFF),
        red: rgb(0xFF, 0x7A, 0x9C),
        on_accent: rgb(0x14, 0x10, 0x2E),
    },
];

static LANG: AtomicU8 = AtomicU8::new(0);

/// Переклад англійською (частково: навігація, заголовки, головна кнопка BOOST). Невідомий рядок лишається українським.
const EN: &[(&str, &str)] = &[
    ("Головна", "Home"),
    ("Ігри", "Games"),
    ("Діагностика", "Diagnostics"),
    ("Очищення", "Cleaning"),
    ("Аналіз", "Analysis"),
    ("Аналіз системи", "System analysis"),
    ("Автозапуск", "Startup"),
    ("Система", "System"),
    ("Налаштування", "Settings"),
    ("BOOST увімкнено", "BOOST is on"),
    ("BOOST вимкнено", "BOOST is off"),
    ("Прискорити для гри", "Boost for gaming"),
    ("Вимкнути BOOST", "Turn BOOST off"),
    ("Режим", "Mode"),
    ("З чатом", "With chat"),
    ("Максимум", "Maximum"),
    ("Простий вигляд", "Simple view"),
    ("Показати все", "Show all"),
    ("Версія", "Version"),
    ("Фонові програми притримано, зайву пам'ять звільнено. Вимкніть BOOST, і все повернеться як було.", "Background apps are throttled and spare memory is freed. Turn BOOST off and everything returns as it was."),
    ("Запустіть гру, потім натисніть кнопку. Нічого не чіпаємо без вашого натискання.", "Start your game, then press the button. Nothing changes without your click."),
];

fn tr(uk: &'static str) -> &'static str {
    if LANG.load(Ordering::Relaxed) == 1 {
        EN.iter().find(|(k, _)| *k == uk).map_or(uk, |(_, v)| *v)
    } else {
        uk
    }
}

static PAL_IDX: AtomicUsize = AtomicUsize::new(0);
static COMPACT: AtomicBool = AtomicBool::new(false);
static ANIM: AtomicBool = AtomicBool::new(true);

fn pal() -> &'static Pal {
    &PRESETS[PAL_IDX.load(Ordering::Relaxed).min(PRESETS.len() - 1)]
}
fn c_bg() -> Color32 {
    pal().bg
}
fn c_sidebar() -> Color32 {
    pal().sidebar
}
fn c_panel() -> Color32 {
    pal().panel
}
fn c_elev() -> Color32 {
    pal().elev
}
fn c_border() -> Color32 {
    pal().border
}
fn c_border2() -> Color32 {
    pal().border2
}
fn c_text() -> Color32 {
    pal().text
}
fn c_muted() -> Color32 {
    lerp_color(pal().muted, pal().text, 0.2)
}
fn c_faint() -> Color32 {
    lerp_color(pal().faint, pal().muted, 0.4)
}
fn c_accent() -> Color32 {
    pal().accent
}
fn c_purple() -> Color32 {
    pal().purple
}
fn c_red() -> Color32 {
    pal().red
}
fn c_on_accent() -> Color32 {
    pal().on_accent
}

/// Типова схема для нового налаштування: «Скло» (останній пункт зі списку, щоб збережені номери схем не зсунулись).
const DEFAULT_THEME: usize = 7;

/// Схема «Скло»: великі заокруглення, м'які тіні, градієнтна кнопка.
fn glassy() -> bool {
    pal().name == "Скло"
}

fn r_card() -> u8 {
    if glassy() {
        20
    } else {
        12
    }
}

fn r_btn() -> u8 {
    if glassy() {
        14
    } else {
        8
    }
}

/// Радіус головної кнопки: у «Склі» повна таблетка.
fn hero_r() -> u8 {
    if glassy() {
        28
    } else {
        8
    }
}

/// Схема «Футур»: неонове світіння карток і рухома лінія під заголовком.
fn futuristic() -> bool {
    pal().name == "Футур"
}

/// Повільна хвиля 0..1 (період 4 с) для світіння; без анімацій стоїть посередині.
fn glow_wave(ctx: &egui::Context) -> f32 {
    if !anim_on() {
        return 0.5;
    }
    ctx.request_repaint_after(Duration::from_millis(66));
    let time = ctx.input(|i| i.time);
    (0.5 + 0.5 * (time * std::f64::consts::TAU / 4.0).sin()) as f32
}

/// Щільний режим: менші відступи й бічна панель лише з іконками.
fn compact() -> bool {
    COMPACT.load(Ordering::Relaxed)
}
/// Плавні анімації (вимикаються в Налаштуваннях і коли вікно не в фокусі).
fn anim_on() -> bool {
    ANIM.load(Ordering::Relaxed)
}
/// Тривалість переходу: 0, якщо анімації вимкнено (egui тоді міняє значення миттєво).
fn anim_time(t: f32) -> f32 {
    if anim_on() {
        t
    } else {
        0.0
    }
}

/// Радіуси заокруглення кутів.
const OFF_DOT: Color32 = Color32::from_rgb(0x5B, 0x61, 0x68);

// ---------- дані ----------

/// Інсталятор лишає прапор `open_wizard.flag`: при першому запуску Центр сам відкриває майстер налаштування. Прапор одноразовий.
/// Нічого не застосовується: майстер лише показує екран, зміни тільки після натискання користувача.
fn take_wizard_flag() -> bool {
    let p = user_dir().join("open_wizard.flag");
    p.exists() && fs::remove_file(&p).is_ok()
}

fn user_dir() -> PathBuf {
    let base = env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir);
    base.join("RustOS")
}

/// Шукає службовий файл поруч із Центром, потім у C:\RustOS і C:\RustOS\Bin.
fn tool_path(name: &str) -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(me) = env::current_exe() {
        if let Some(d) = me.parent() {
            c.push(d.join(name));
        }
    }
    c.push(Path::new(ROOT).join(name));
    c.push(Path::new(ROOT).join("Bin").join(name));
    c.into_iter().find(|p| p.exists())
}

fn setup_script_path() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(me) = env::current_exe() {
        if let Some(d) = me.parent() {
            c.push(d.join("Setup").join("WindowsSetup.ps1"));
        }
    }
    c.push(Path::new(ROOT).join("Setup").join("WindowsSetup.ps1"));
    c.into_iter().find(|p| p.exists())
}

fn apps_script_path() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(me) = env::current_exe() {
        if let Some(d) = me.parent() {
            c.push(d.join("Setup").join("Install-Apps.ps1"));
        }
    }
    c.push(Path::new(ROOT).join("Setup").join("Install-Apps.ps1"));
    c.into_iter().find(|p| p.exists())
}

struct Out {
    ok: bool,
    stdout: String,
    stderr: String,
}

impl Out {
    fn last_line(&self) -> String {
        self.stdout
            .lines()
            .rev()
            .chain(self.stderr.lines().rev())
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim()
            .to_string()
    }
}

fn hide(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

fn run_tool(exe: &Path, args: &[&str]) -> Out {
    match hide(Command::new(exe).args(args)).output() {
        Ok(o) => Out {
            ok: o.status.success(),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        },
        Err(e) => Out { ok: false, stdout: String::new(), stderr: format!("не запустилось: {e}") },
    }
}

/// Запускає PowerShell-скрипт від імені адміністратора (запит UAC) у видимому вікні.
fn run_elevated_ps(script: &Path, extra: &[&str]) -> Result<(), String> {
    let mut list = String::from("'-NoExit','-ExecutionPolicy','Bypass','-File'");
    list.push_str(&format!(",'\"{}\"'", script.display().to_string().replace('\'', "''")));
    for a in extra {
        list.push_str(&format!(",'{}'", a.replace('\'', "''")));
    }
    let cmd = format!("Start-Process -FilePath powershell.exe -Verb RunAs -ArgumentList {list}");
    hide(Command::new("powershell.exe").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &cmd]))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Запускає exe від імені адміністратора (запит UAC) у видимому вікні, яке чекає Enter (аргумент `--pause` додає виклик).
fn run_elevated_exe(exe: &Path, args: &[&str]) -> Result<(), String> {
    let mut list = String::new();
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            list.push(',');
        }
        list.push_str(&format!("'{}'", a.replace('\'', "''")));
    }
    let cmd = format!("Start-Process -FilePath '{}' -ArgumentList {list} -Verb RunAs", exe.display().to_string().replace('\'', "''"));
    hide(Command::new("powershell.exe").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &cmd]))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GameRow {
    source: String,
    id: String,
    name: String,
    /// Тека встановлення (четверта колонка `rustos_games list`; у старих версіях її немає).
    dir: Option<String>,
}

/// Розбирає вивід `rustos_games list`: рядки `джерело<TAB>id<TAB>назва`.
fn parse_games_list(text: &str) -> Vec<GameRow> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.trim_end_matches('\r').splitn(4, '\t');
            let (s, i, n) = (p.next()?, p.next()?, p.next()?);
            let dir = p.next().map(|d| d.trim().to_string()).filter(|d| !d.is_empty());
            if s.is_empty() || i.is_empty() || n.trim().is_empty() {
                return None;
            }
            Some(GameRow { source: s.to_string(), id: i.to_string(), name: n.trim().to_string(), dir })
        })
        .collect()
}

fn source_label(s: &str) -> &str {
    match s {
        "steam" => "Steam",
        "epic" => "Epic",
        "gog" => "GOG",
        "custom" => "Власна тека",
        other => other,
    }
}

/// Стан BOOST із boost-state.txt: (активний, режим).
/// У файлі стану режим записано відображуваною назвою («Максимум», «З чатом»), а не ключем: розпізнаємо обидва.
fn is_max_mode(name: &str) -> bool {
    let l = name.trim().to_lowercase();
    l.starts_with("max") || l.starts_with("макс")
}

fn is_ultra_mode(name: &str) -> bool {
    let l = name.trim().to_lowercase();
    l.starts_with("ultra") || l.starts_with("ультра")
}

fn read_boost_state() -> (bool, String) {
    let t = fs::read_to_string(user_dir().join("boost-state.txt")).unwrap_or_default();
    let t = t.trim_start_matches('\u{feff}');
    let mut active = false;
    let mut mode = String::new();
    for l in t.lines() {
        if let Some(v) = l.strip_prefix("active=") {
            active = v.trim() == "1";
        }
        if let Some(v) = l.strip_prefix("mode=") {
            mode = v.trim().to_string();
        }
    }
    (active, mode)
}

fn latest_diag_report() -> Option<PathBuf> {
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for e in fs::read_dir(user_dir().join("diag")).ok()?.flatten() {
        let r = e.path().join("report.txt");
        if let Ok(t) = fs::metadata(&r).and_then(|m| m.modified()) {
            if best.as_ref().map_or(true, |(bt, _)| t > *bt) {
                best = Some((t, r));
            }
        }
    }
    best.map(|(_, p)| p)
}

// ---------- журнал подій, самоперевірка, паспорт ----------

/// Дата й час (UTC) з секунд Unix: `РРРР-ММ-ДД ГГ:ХХ`. Алгоритм «civil from days».
fn fmt_epoch_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, rem % 3600 / 60)
}

/// Місцевий час для рядка журналу.
#[cfg(windows)]
fn event_stamp() -> String {
    let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

#[cfg(not(windows))]
fn event_stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    fmt_epoch_utc(secs)
}

fn events_path() -> PathBuf {
    user_dir().join("events.log")
}

/// Дописує рядок у журнал подій Центру. Журнал не росте безмежно: понад 200 КБ лишаємо другу половину.
fn log_event(msg: &str) {
    let msg = msg.trim();
    if msg.is_empty() {
        return;
    }
    let p = events_path();
    let _ = fs::create_dir_all(user_dir());
    if fs::metadata(&p).map(|m| m.len() > 200_000).unwrap_or(false) {
        if let Ok(t) = fs::read_to_string(&p) {
            let keep = t.lines().count() / 2;
            let tail: Vec<&str> = t.lines().skip(keep).collect();
            let _ = fs::write(&p, tail.join("\n") + "\n");
        }
    }
    use std::io::Write;
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
        let one_line = msg.replace(['\r', '\n'], " ");
        let _ = writeln!(f, "[{}] {}", event_stamp(), one_line);
    }
}

fn tail_lines(text: &str, n: usize) -> Vec<String> {
    let all: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    all[all.len().saturating_sub(n)..].iter().map(|l| l.to_string()).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Check {
    level: Level,
    name: String,
    detail: String,
}

fn chk(level: Level, name: &str, detail: impl Into<String>) -> Check {
    Check { level, name: name.to_string(), detail: detail.into() }
}

/// Чи є процес `exe` у виводі `tasklist /FO CSV /NH` (рядки виду `"name.exe","1234",...`).
fn tasklist_has(out: &str, exe: &str) -> bool {
    let want = exe.to_lowercase();
    out.lines().any(|l| {
        let l = l.trim().trim_start_matches('"');
        match l.split_once('"') {
            Some((name, _)) => name.to_lowercase() == want,
            None => false,
        }
    })
}

/// Програма в списку «що займає пам'ять»: усі процеси з однією назвою згорнуто в один рядок.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hog {
    name: String,
    mb: u32,
    count: usize,
}

/// Розбирає `tasklist /FO CSV /NH` у список програм за обсягом пам'яті (за спаданням).
/// Останнє поле рядка містить пам'ять у КБ з роздільниками (пробіл, nbsp, кома): беремо лише цифри.
fn parse_tasklist_mem(out: &str) -> Vec<Hog> {
    let mut v: Vec<Hog> = Vec::new();
    for l in out.lines() {
        let l = l.trim().trim_matches('"');
        let f: Vec<&str> = l.split("\",\"").collect();
        if f.len() < 5 {
            continue;
        }
        let digits: String = f[f.len() - 1].chars().filter(|c| c.is_ascii_digit()).collect();
        let Ok(kb) = digits.parse::<u64>() else { continue };
        let mb = (kb / 1024) as u32;
        match v.iter_mut().find(|h| h.name.eq_ignore_ascii_case(f[0])) {
            Some(h) => {
                h.mb += mb;
                h.count += 1;
            }
            None => v.push(Hog { name: f[0].to_string(), mb, count: 1 }),
        }
    }
    v.sort_by(|a, b| b.mb.cmp(&a.mb));
    v
}

/// Системні й службові програми: їх ніколи не пропонуємо закрити.
const HOG_DENY: &[&str] = &[
    "system", "registry", "memory compression", "secure system", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe",
    "services.exe", "lsass.exe", "svchost.exe", "dwm.exe", "audiodg.exe", "explorer.exe", "fontdrvhost.exe", "sihost.exe",
    "ctfmon.exe", "taskmgr.exe", "msmpeng.exe", "wmiprvse.exe", "spoolsv.exe", "dllhost.exe", "conhost.exe",
    "runtimebroker.exe", "searchhost.exe", "searchindexer.exe", "shellexperiencehost.exe", "startmenuexperiencehost.exe",
    "textinputhost.exe", "applicationframehost.exe", "securityhealthservice.exe", "securityhealthsystray.exe",
    "easyanticheat.exe", "easyanticheat_eos.exe", "beservice.exe", "vgc.exe", "tslgame.exe", "cs2.exe",
];

/// Чи можна показувати кнопку «Закрити» для цієї програми.
fn hog_closable(name: &str, game: Option<&str>) -> bool {
    let n = name.to_lowercase();
    if HOG_DENY.contains(&n.as_str()) || n.starts_with("rustos_") || n.starts_with("rust_win_shell") {
        return false;
    }
    !game.map_or(false, |g| g.eq_ignore_ascii_case(name))
}

/// Значення DWORD з виводу `reg query ... /v Ім'я` (рядок виду `    Ім'я    REG_DWORD    0x1`).
fn reg_dword(out: &str, value: &str) -> Option<u32> {
    out.lines().find_map(|l| {
        let t: Vec<&str> = l.split_whitespace().collect();
        if t.len() >= 3 && t[0].eq_ignore_ascii_case(value) && t[1] == "REG_DWORD" {
            u32::from_str_radix(t[2].trim_start_matches("0x"), 16).ok()
        } else {
            None
        }
    })
}

const HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

/// Перевірка перед грою: лише читає стан, нічого не змінює.
fn preflight_checks(tasklist: &str, game_mode: Option<u32>, capture: Option<u32>, plan_text: &str, free_mb: Option<f32>) -> Vec<Check> {
    let mut v = Vec::new();
    match free_mb {
        Some(f) if f < 3000.0 => v.push(chk(Level::Warn, "Вільна пам'ять", format!("зараз {f:.0} МБ: закрийте зайве зі списку вище"))),
        Some(f) => v.push(chk(Level::Ok, "Вільна пам'ять", format!("{f:.0} МБ"))),
        None => {}
    }
    match game_mode {
        Some(0) => v.push(chk(Level::Warn, "Ігровий режим Windows", "вимкнено: Windows не віддає грі пріоритет (Параметри, Ігри, Ігровий режим)")),
        _ => v.push(chk(Level::Ok, "Ігровий режим Windows", "увімкнено")),
    }
    match capture {
        Some(1) => v.push(chk(Level::Warn, "Фоновий запис відео (Xbox)", "увімкнено: витрачає диск і процесор (Параметри, Ігри, Захоплення)")),
        _ => v.push(chk(Level::Ok, "Фоновий запис відео (Xbox)", "вимкнено")),
    }
    if plan_text.to_lowercase().contains(HIGH_PERF_GUID) {
        v.push(chk(Level::Ok, "Схема живлення", "висока продуктивність"));
    } else if !plan_text.trim().is_empty() {
        v.push(chk(Level::Warn, "Схема живлення", "не «Висока продуктивність»; BOOST перемкне її сам і поверне після гри"));
    }
    let present: Vec<&str> = ["Overwolf.exe", "GameBarPresenceWriter.exe", "ProcessLasso.exe"].iter().copied().filter(|n| tasklist_has(tasklist, n)).collect();
    if present.is_empty() {
        v.push(chk(Level::Ok, "Оверлеї й керувальники", "зайвого не знайдено"));
    } else {
        v.push(chk(Level::Warn, "Оверлеї й керувальники", format!("працює: {}. Вони вантажать систему й заважають BOOST", present.join(", "))));
    }
    v
}

/// Захист на основі віртуалізації (VBS) і цілісність пам'яті (HVCI): на слабкому процесорі вони забирають частину FPS.
/// Лише читає налаштування реєстру: «налаштовано» не завжди означає «працює зараз», тому формулювання обережне.
fn security_checks(hvci: Option<u32>, vbs: Option<u32>) -> Vec<Check> {
    let mut v = Vec::new();
    match (hvci, vbs) {
        (Some(1), _) => v.push(chk(Level::Warn, "Цілісність пам'яті (HVCI)", "увімкнено в налаштуваннях: на слабкому процесорі знижує FPS (Безпека Windows, Безпека пристрою, Ізоляція ядра). Вимикати чи ні, вирішуєте ви")),
        (_, Some(1)) => v.push(chk(Level::Warn, "Захист на основі віртуалізації (VBS)", "увімкнено: додаткове навантаження на процесор (за потреби вимикається в «Ізоляції ядра»)")),
        (None, None) => {}
        _ => v.push(chk(Level::Ok, "Захист на основі віртуалізації", "у налаштуваннях вимкнено")),
    }
    v
}

fn run_preflight(free_mb: Option<f32>) -> (Vec<Check>, Vec<Hog>) {
    let tl = run_tool(Path::new("tasklist.exe"), &["/FO", "CSV", "/NH"]);
    let reg = |key: &str, val: &str| -> Option<u32> {
        let o = run_tool(Path::new("reg.exe"), &["query", key, "/v", val]);
        if o.ok {
            reg_dword(&o.stdout, val)
        } else {
            None
        }
    };
    let gm = reg("HKCU\\Software\\Microsoft\\GameBar", "AutoGameModeEnabled").or_else(|| reg("HKCU\\Software\\Microsoft\\GameBar", "AllowAutoGameMode"));
    let cap = reg("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "AppCaptureEnabled");
    let plan = run_tool(Path::new("powercfg.exe"), &["/getactivescheme"]).stdout;
    let mut checks = preflight_checks(&tl.stdout, gm, cap, &plan, free_mb);
    let hvci = reg("HKLM\\SYSTEM\\CurrentControlSet\\Control\\DeviceGuard\\Scenarios\\HypervisorEnforcedCodeIntegrity", "Enabled");
    let vbs = reg("HKLM\\SYSTEM\\CurrentControlSet\\Control\\DeviceGuard", "EnableVirtualizationBasedSecurity");
    checks.extend(security_checks(hvci, vbs));
    (checks, parse_tasklist_mem(&tl.stdout))
}

/// Порада за записами: який варіант BOOST кращий. Потрібно щонайменше по 2 записи в кожного з двох найкращих.
fn variant_advice(rows: &[(String, Agg)]) -> Option<String> {
    let all_low = rows.iter().all(|(_, a)| a.low1.is_some());
    let score = |a: &Agg| -> f32 {
        if all_low {
            a.low1.unwrap_or(0.0)
        } else {
            a.mem_min - if a.freezes_known { a.freezes_per_10min * 20.0 } else { 0.0 }
        }
    };
    let mut ranked: Vec<&(String, Agg)> = rows.iter().filter(|(_, a)| a.n >= 2).collect();
    if ranked.len() < 2 {
        return Some("Для поради потрібно щонайменше по 2 записи кожного варіанта.".into());
    }
    ranked.sort_by(|a, b| score(&b.1).partial_cmp(&score(&a.1)).unwrap_or(std::cmp::Ordering::Equal));
    let (best, second) = (score(&ranked[0].1), score(&ranked[1].1));
    let gain = if second.abs() > f32::EPSILON { (best - second) / second.abs() * 100.0 } else { 0.0 };
    let what = if all_low { "1% low FPS" } else { "мінімум пам'яті з поправкою на смикання" };
    if gain < 5.0 {
        Some(format!("Різниця між варіантами в межах похибки ({what}). Лишайте простіший."))
    } else {
        Some(format!("Кращий варіант: {} (за критерієм «{what}» на {gain:.0}% вище наступного).", ranked[0].0))
    }
}

/// Історія живих показників: (секунди від старту Центру, вільна пам'ять МБ, CPU %). Не частіше ніж раз на 2 с, не довше 5 хв.
const HIST_SPAN_S: f64 = 300.0;

fn hist_push(h: &mut std::collections::VecDeque<(f64, f32, f32)>, t: f64, mem: f32, cpu: f32) {
    if h.back().map_or(false, |&(lt, _, _)| t - lt < 2.0) {
        return;
    }
    h.push_back((t, mem, cpu));
    while h.front().map_or(false, |&(ft, _, _)| t - ft > HIST_SPAN_S) {
        h.pop_front();
    }
}

/// Попередження про програми, що помітно розрослись у пам'яті: порівнюємо зі знімком 5+ хвилин тому.
/// Лише програми, які можна закрити (не системні, не гра); поріг: тепер ≥800 МБ і приріст ≥400 МБ.
fn growth_notes(old: &[Hog], new: &[Hog], game: Option<&str>) -> Vec<String> {
    new.iter()
        .filter(|n| n.mb >= 800 && hog_closable(&n.name, game))
        .filter_map(|n| {
            let o = old.iter().find(|o| o.name.eq_ignore_ascii_case(&n.name))?;
            (n.mb >= o.mb + 400).then(|| format!("{} виріс з {} до {} МБ: закрийте його перед грою, якщо він не потрібен.", n.name, o.mb, n.mb))
        })
        .collect()
}

/// Динаміка гри по сеансах (від старих до нових, не більше `n` останніх): (мінімум вільної пам'яті МБ, фризів за 10 хв).
fn trend_series(all: &[SessionMeta], game: &str, n: usize) -> Vec<(f32, Option<f32>)> {
    let g = canon_game(game);
    let mut v: Vec<&SessionMeta> = all.iter().filter(|r| canon_game(&r.game) == g && r.dur >= MIN_SESSION_S).collect();
    v.sort_by_key(|r| r.start_ms);
    let skip = v.len().saturating_sub(n);
    v.into_iter().skip(skip).map(|r| (r.mem_min, (r.frames > 0).then(|| r.freezes as f32 / r.dur * 600.0))).collect()
}

/// Поточний прогрів: для індикатора й кнопки «Скасувати».
struct WarmState {
    name: String,
    cap: u64,
    cancel: Arc<AtomicBool>,
    done: Arc<std::sync::atomic::AtomicU64>,
}

const FSO_FLAG: &str = "DISABLEDXMAXIMIZEDWINDOWEDMODE";
const FSO_KEY: &str = r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";

/// Нове значення прапорців сумісності з вимкненими «оптимізаціями повноекранного режиму»; існуючі прапорці зберігаються.
fn fso_add(existing: Option<&str>) -> String {
    match existing.map(str::trim).filter(|e| !e.is_empty()) {
        None => format!("~ {FSO_FLAG}"),
        Some(e) if e.split_whitespace().any(|w| w == FSO_FLAG) => e.to_string(),
        Some(e) if e.starts_with('~') => format!("{e} {FSO_FLAG}"),
        Some(e) => format!("~ {e} {FSO_FLAG}"),
    }
}

/// Шукає файл `exe` у папці гри (до 6 рівнів). Нічого не змінює.
fn find_exe(dir: &Path, exe: &str) -> Option<PathBuf> {
    fn walk(d: &Path, exe: &str, depth: u32) -> Option<PathBuf> {
        if depth > 6 {
            return None;
        }
        let rd = fs::read_dir(d).ok()?;
        let mut dirs = Vec::new();
        for e in rd.flatten() {
            let p = e.path();
            match e.file_type() {
                Ok(ft) if ft.is_file() && p.file_name().map_or(false, |n| n.to_string_lossy().eq_ignore_ascii_case(exe)) => return Some(p),
                Ok(ft) if ft.is_dir() => dirs.push(p),
                _ => {}
            }
        }
        dirs.sort();
        dirs.iter().find_map(|d| walk(d, exe, depth + 1))
    }
    walk(dir, exe, 0)
}

/// Чи безпечно додавати цю папку у виключення Defender: лише папка гри на диску, не корінь, не системні й не профіль користувача.
fn defender_path_ok(p: &str) -> Result<(), &'static str> {
    let b = p.as_bytes();
    if b.len() < 4 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'\\' {
        return Err("потрібен повний шлях виду D:\\Ігри\\Гра");
    }
    if p.chars().any(|c| matches!(c, '\'' | '"' | '`' | '$' | ';' | '&' | '|' | '*' | '?' | '<' | '>' | '%')) {
        return Err("у шляху є недозволені символи");
    }
    let parts: Vec<&str> = p[3..].split('\\').filter(|x| !x.is_empty()).collect();
    if parts.len() < 2 {
        return Err("надто широка папка (корінь або верхній рівень диска)");
    }
    let low = p.to_lowercase();
    let first = parts[0].to_lowercase();
    if first == "windows" || first == "users" && parts.len() < 4 || (first == "program files" || first == "program files (x86)") && parts.len() < 2 || low.contains("\\system32") {
        return Err("системна або надто широка папка");
    }
    Ok(())
}

/// Скрипт для PowerShell від адміністратора: додає або прибирає виключення Defender для папки.
fn defender_script(path: &str, add: bool) -> String {
    let cmd = if add { "Add-MpPreference" } else { "Remove-MpPreference" };
    let p = path.replace('\'', "''");
    format!("$ErrorActionPreference='Stop'\ntry {{ {cmd} -ExclusionPath '{p}'; Write-Host 'Готово.' -ForegroundColor Green }} catch {{ Write-Host ('Не вдалося: ' + $_.Exception.Message) -ForegroundColor Red }}\nWrite-Host 'Поточні виключення:'; (Get-MpPreference).ExclusionPath | ForEach-Object {{ Write-Host ('  ' + $_) }}\nRead-Host 'Натисніть Enter, щоб закрити'\n")
}

/// Що саме читати з файлу під час прогріву.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WarmKind {
    /// Увесь файл (індекси, невеликі файли).
    Full,
    /// Лише початок (N байтів).
    Head(u64),
    /// Початок і кінець (N байтів з кожного боку): у пакетах `.pak` індекс лежить у кінці.
    HeadTail(u64),
}

/// Файли для прогріву в порядку важливості. Для відомих ігор читаємо індекси, для інших найбільші файли.
fn warm_targets(dir: &Path, game: &str) -> Vec<(PathBuf, WarmKind)> {
    fn walk(d: &Path, depth: u32, out: &mut Vec<(u64, PathBuf)>) {
        if depth > 6 || out.len() > 20_000 {
            return;
        }
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            match e.metadata() {
                Ok(m) if m.is_dir() => walk(&p, depth + 1, out),
                Ok(m) if m.is_file() && m.len() >= 1_000_000 => out.push((m.len(), p)),
                _ => {}
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, 0, &mut files);
    files.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let g = game.to_lowercase();
    let ext = |p: &Path| p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
    let name = |p: &Path| p.file_name().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mb = 1_048_576u64;
    let mut idx = Vec::new();
    let mut rest = Vec::new();
    for (_, p) in files {
        if g == "cs2.exe" && ext(&p) == "vpk" {
            if name(&p).ends_with("_dir.vpk") {
                idx.push((p, WarmKind::Full));
            } else {
                rest.push((p, WarmKind::Head(64 * mb)));
            }
        } else if g == "tslgame.exe" && ext(&p) == "pak" {
            rest.push((p, WarmKind::HeadTail(32 * mb)));
        } else {
            rest.push((p, WarmKind::Full));
        }
    }
    idx.extend(rest);
    idx
}

/// Результат прогріву: (файлів прочитано, байтів, файлів пропущено як уже в кеші).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct WarmResult {
    files: usize,
    bytes: u64,
    cached: usize,
}

/// Читає файли зі списку, поки не вичерпано `cap` байтів або не натиснуто «Скасувати».
/// `done` оновлюється під час читання (для індикатора). З `skip_cached` файл, що читається швидше за ~1,5 ГБ/с
/// (тобто вже лежить у кеші Windows), пропускається. Нічого не пише.
fn warm_read(targets: &[(PathBuf, WarmKind)], cap: u64, skip_cached: bool, cancel: &AtomicBool, done: &std::sync::atomic::AtomicU64) -> WarmResult {
    use std::io::{Read, Seek, SeekFrom};
    let mut r = WarmResult::default();
    let mut buf = vec![0u8; 1 << 20];
    'files: for (p, kind) in targets {
        let Ok(mut f) = fs::File::open(p) else { continue };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let ranges: Vec<(u64, u64)> = match *kind {
            WarmKind::Full => vec![(0, len)],
            WarmKind::Head(n) => vec![(0, n.min(len))],
            WarmKind::HeadTail(n) if len > 2 * n => vec![(0, n), (len - n, n)],
            WarmKind::HeadTail(_) => vec![(0, len)],
        };
        let mut any = false;
        let started = Instant::now();
        let mut first_chunk_bytes = 0u64;
        let mut first_chunk_done = false;
        for (start, want) in ranges {
            if f.seek(SeekFrom::Start(start)).is_err() {
                break;
            }
            let mut left = want;
            while left > 0 {
                if cancel.load(Ordering::Relaxed) || r.bytes >= cap {
                    if any {
                        r.files += 1;
                    }
                    break 'files;
                }
                let n = (left as usize).min(buf.len());
                match f.read(&mut buf[..n]) {
                    Ok(0) | Err(_) => break,
                    Ok(k) => {
                        left -= k as u64;
                        r.bytes += k as u64;
                        done.store(r.bytes, Ordering::Relaxed);
                        any = true;
                        if !first_chunk_done {
                            first_chunk_bytes += k as u64;
                            if first_chunk_bytes >= 8 * 1_048_576 {
                                first_chunk_done = true;
                                let secs = started.elapsed().as_secs_f64().max(1e-6);
                                if skip_cached && first_chunk_bytes as f64 / secs > 1.5e9 {
                                    r.cached += 1;
                                    continue 'files;
                                }
                            }
                        }
                    }
                }
            }
        }
        if any {
            r.files += 1;
        }
    }
    r
}

/// Чи можна прогрівати за такої вільної пам'яті: бюджет читання в байтах або причина відмови.
fn warm_budget(avail_mb: u64) -> Result<u64, String> {
    if avail_mb < 2000 {
        return Err(format!("вільної пам'яті лише {avail_mb} МБ (потрібно від 2000): прогрів витіснив би потрібне системі"));
    }
    Ok(((avail_mb as f64 * 0.4).min(1536.0).max(256.0) * 1_048_576.0) as u64)
}

// ---------- перевірка цілісності файлів ----------

fn integrity_path() -> PathBuf {
    user_dir().join("integrity.txt")
}

/// Швидка контрольна сума FNV-1a (64 біти): ловить випадкові зміни файлів, не є захистом від зловмисника.
fn fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Файли RustOS у теці: (ім'я, розмір, сума) для `rustos_*.exe`, `rust_win_shell.exe`, `rustos-*.exe`.
fn scan_manifest(dir: &Path) -> Vec<(String, u64, u64)> {
    let mut v: Vec<(String, u64, u64)> = fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    let low = name.to_lowercase();
                    if !(low.ends_with(".exe") && (low.starts_with("rustos") || low.starts_with("rust_win_shell"))) {
                        return None;
                    }
                    let bytes = fs::read(e.path()).ok()?;
                    Some((name, bytes.len() as u64, fnv64(&bytes)))
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

fn manifest_text(v: &[(String, u64, u64)]) -> String {
    v.iter().map(|(n, s, h)| format!("{n}\t{s}\t{h:016x}\n")).collect()
}

fn parse_manifest(text: &str) -> Vec<(String, u64, u64)> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.split('\t');
            Some((p.next()?.to_string(), p.next()?.parse().ok()?, u64::from_str_radix(p.next()?.trim(), 16).ok()?))
        })
        .collect()
}

/// Різниця між запам'ятаним станом і поточним: змінені, нові, зниклі файли. Порожній результат означає «без змін».
fn manifest_diff(saved: &[(String, u64, u64)], now: &[(String, u64, u64)]) -> Vec<String> {
    let mut out = Vec::new();
    for (n, s, h) in now {
        match saved.iter().find(|(sn, _, _)| sn == n) {
            None => out.push(format!("Новий файл: {n}")),
            Some((_, ss, sh)) if ss != s || sh != h => out.push(format!("Змінено: {n}")),
            _ => {}
        }
    }
    for (n, _, _) in saved {
        if !now.iter().any(|(nn, _, _)| nn == n) {
            out.push(format!("Зник: {n}"));
        }
    }
    out
}

// ---------- експерименти й підсумок тижня ----------

fn experiments_path() -> PathBuf {
    user_dir().join("experiments.txt")
}

/// Експерименти: рядки `мс<TAB>назва`, найновіші в кінці.
fn parse_experiments(text: &str) -> Vec<(u64, String)> {
    text.lines().filter_map(|l| l.split_once('\t')).filter_map(|(a, b)| Some((a.trim().parse().ok()?, b.trim().to_string()))).collect()
}

fn add_experiment_line(text: &str, ms: u64, label: &str) -> String {
    let clean: String = label.chars().map(|c| if c == '\t' || c == '\n' || c == '\r' { ' ' } else { c }).collect();
    let clean: String = clean.trim().chars().take(60).collect();
    let clean = if clean.is_empty() { "без назви".to_string() } else { clean };
    let mut t = text.to_string();
    if !t.is_empty() && !t.ends_with('\n') {
        t.push('\n');
    }
    t.push_str(&format!("{ms}\t{clean}\n"));
    t
}

/// Порівняння сеансів гри до й після моменту `at_ms` (до: останні 5; після: усі). Потрібно від 2 сеансів з кожного боку.
/// None, якщо цієї гри немає зовсім.
fn experiment_verdict(sessions: &[SessionMeta], game: &str, at_ms: u64) -> Option<String> {
    let key = canon_game(game);
    let mut of: Vec<&SessionMeta> = sessions.iter().filter(|r| canon_game(&r.game) == key && r.dur >= MIN_SESSION_S).collect();
    if of.is_empty() {
        return None;
    }
    of.sort_by_key(|r| r.start_ms);
    let after: Vec<&SessionMeta> = of.iter().copied().filter(|r| r.start_ms >= at_ms).collect();
    let mut before: Vec<&SessionMeta> = of.iter().copied().filter(|r| r.start_ms < at_ms).collect();
    let skip = before.len().saturating_sub(5);
    before = before.split_off(skip);
    if before.len() < 2 || after.len() < 2 {
        return Some(format!("Замало записів: до {}, після {} (потрібно по 2).", before.len(), after.len()));
    }
    let (b, a) = (aggregate(&before)?, aggregate(&after)?);
    let (mut pos, mut neg) = (0, 0);
    let mut parts: Vec<String> = Vec::new();
    let mut judge = |name: &str, was: Option<f32>, now: Option<f32>, thr: f32| {
        if let (Some(w), Some(n)) = (was, now) {
            if w > 0.0 {
                let d = (n - w) / w * 100.0;
                parts.push(format!("{name} {d:+.0}%"));
                if d >= thr {
                    pos += 1;
                } else if d <= -thr {
                    neg += 1;
                }
            }
        }
    };
    judge("FPS", b.fps, a.fps, 5.0);
    judge("1% low", b.low1, a.low1, 8.0);
    if b.freezes_known && a.freezes_known {
        let d = a.freezes_per_10min - b.freezes_per_10min;
        parts.push(format!("смикань {d:+.1} за 10 хв"));
        if d <= -1.0 {
            pos += 1;
        } else if d >= 1.0 {
            neg += 1;
        }
    }
    let head = match (pos > 0, neg > 0) {
        (true, false) => "Стало краще",
        (false, true) => "Стало гірше",
        (true, true) => "Результат змішаний",
        (false, false) => "Різниці не видно",
    };
    Some(format!("{head}: {} (до {}, після {} сеансів).", if parts.is_empty() { "кадрів немає, порівняти нічим".to_string() } else { parts.join(", ") }, b.n, a.n))
}

/// Підсумок за 7 днів: кількість сеансів і годин, найчастіша гра, найкращий і найгірший 1% low, що заважало.
fn week_summary(sessions: &[SessionMeta], now_ms: u64) -> Vec<String> {
    let from = now_ms.saturating_sub(7 * 24 * 3600 * 1000);
    let w: Vec<&SessionMeta> = sessions.iter().filter(|r| r.start_ms >= from && r.start_ms <= now_ms && r.dur >= MIN_SESSION_S).collect();
    if w.is_empty() {
        return Vec::new();
    }
    let name = |g: &str| g.trim_end_matches(".exe").to_string();
    let hours = w.iter().map(|r| r.dur).sum::<f32>() / 3600.0;
    let mut out = vec![format!("За 7 днів: {} {} ({hours:.1} год).", w.len(), plural_sessions(w.len()))];
    let mut games: Vec<(String, usize)> = Vec::new();
    for r in &w {
        let k = canon_game(&r.game);
        match games.iter_mut().find(|(g, _)| *g == k) {
            Some(e) => e.1 += 1,
            None => games.push((k, 1)),
        }
    }
    games.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    if let Some((g, n)) = games.first() {
        let shown = w.iter().find(|r| canon_game(&r.game) == *g).map(|r| name(&r.game)).unwrap_or_default();
        out.push(format!("Найчастіше грали: {shown} ({n})."));
    }
    let with_low: Vec<&&SessionMeta> = w.iter().filter(|r| r.low1 > 0.0).collect();
    if with_low.len() >= 2 {
        let best = with_low.iter().max_by(|a, b| a.low1.total_cmp(&b.low1));
        let worst = with_low.iter().min_by(|a, b| a.low1.total_cmp(&b.low1));
        if let (Some(b), Some(x)) = (best, worst) {
            out.push(format!("1% low: найкращий {:.0} ({}), найгірший {:.0} ({}).", b.low1, name(&b.game), x.low1, name(&x.game)));
        }
    }
    let mem = w.iter().filter(|r| r.mem_min < 700.0).count();
    let frz = w.iter().filter(|r| r.frames > 0 && r.freezes as f32 / r.dur * 600.0 >= 3.0).count();
    let net = w.iter().filter(|r| r.ping > 0.0 && (r.jitter >= 15.0 || r.loss >= 2.0)).count();
    let mut issues: Vec<String> = Vec::new();
    if mem > 0 {
        issues.push(format!("бракувало пам'яті ({mem})"));
    }
    if frz > 0 {
        issues.push(format!("багато смикань ({frz})"));
    }
    if net > 0 {
        issues.push(format!("нестабільна мережа ({net})"));
    }
    out.push(if issues.is_empty() { "Що заважало: нічого помітного.".to_string() } else { format!("Що заважало: {}.", issues.join(", ")) });
    out
}

fn plural_sessions(n: usize) -> &'static str {
    match (n % 10, n % 100) {
        (_, 11..=14) => "сеансів",
        (1, _) => "сеанс",
        (2..=4, _) => "сеанси",
        _ => "сеансів",
    }
}

/// Іконка вікна: 64x64 RGBA зі `assets/apolon_64.rgba`.
fn app_icon() -> egui::IconData {
    egui::IconData { rgba: include_bytes!("../../../assets/apolon_64.rgba").to_vec(), width: 64, height: 64 }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn firstrun_flag() -> PathBuf {
    user_dir().join("firstrun.done")
}

/// Профілі, які майстер першого запуску додає за вибором користувача (режим один для всіх вибраних ігор).
fn wizard_profiles(text: &str, pubg: bool, cs2: bool, max: bool) -> String {
    let mode = if max { "max" } else { "social" };
    let mut t = text.to_string();
    if pubg {
        t = cfg_set_game_profile(&t, "TslGame.exe", mode, "", false, false, false);
    }
    if cs2 {
        t = cfg_set_game_profile(&t, "cs2.exe", mode, "", false, false, false);
    }
    t
}

// ---------- стендовий тест ПК ----------

/// Результати одного запуску `rustos_diag bench`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct BenchVals {
    cpu1: f64,
    cpun: f64,
    mem_bw: f64,
    mem_lat: f64,
    disk_w: Option<f64>,
    disk_r: Option<f64>,
}

/// Розбирає вивід `rustos_diag bench` (рядки `R<TAB>ключ<TAB>значення`, кінець `DONE`).
fn parse_bench_output(out: &str) -> Option<BenchVals> {
    let get = |k: &str| {
        out.lines().find_map(|l| {
            let mut p = l.trim().split('\t');
            (p.next() == Some("R") && p.next() == Some(k)).then(|| p.next().and_then(|v| v.parse::<f64>().ok())).flatten()
        })
    };
    if !out.lines().any(|l| l.trim() == "DONE") {
        return None;
    }
    Some(BenchVals { cpu1: get("cpu1")?, cpun: get("cpun")?, mem_bw: get("mem_bw")?, mem_lat: get("mem_lat")?, disk_w: get("disk_w"), disk_r: get("disk_r") })
}

/// Запис історії тестів: час, чи був BOOST, режим, значення.
#[derive(Debug, Clone, PartialEq)]
struct BenchRow {
    epoch: u64,
    boost: bool,
    mode: String,
    v: BenchVals,
    /// Скільки секунд минуло від останньої зміни стану BOOST до старту тесту (None = давно або невідомо).
    since_toggle: Option<u64>,
}

/// Після ввімкнення/вимкнення BOOST система ще 2-3 хвилини «заспокоюється» (обрізання пам'яті, служби, диск).
const BENCH_SETTLE_S: u64 = 180;

fn bench_stable(r: &BenchRow) -> bool {
    r.since_toggle.map_or(true, |s| s >= BENCH_SETTLE_S)
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n == 0 {
        0.0
    } else if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// Медіана останніх (до 3) стабільних тестів одного варіанта.
fn bench_median(rows: &[BenchRow], boost: bool) -> Option<(BenchVals, usize)> {
    let mut r: Vec<&BenchRow> = rows.iter().filter(|r| r.boost == boost && bench_stable(r)).collect();
    r.sort_by_key(|r| std::cmp::Reverse(r.epoch));
    r.truncate(3);
    if r.is_empty() {
        return None;
    }
    let m = |f: &dyn Fn(&BenchVals) -> f64| median(&mut r.iter().map(|x| f(&x.v)).collect::<Vec<_>>());
    let opt = |f: &dyn Fn(&BenchVals) -> Option<f64>| {
        let mut x: Vec<f64> = r.iter().filter_map(|x| f(&x.v)).collect();
        (!x.is_empty()).then(|| median(&mut x))
    };
    Some((
        BenchVals { cpu1: m(&|v| v.cpu1), cpun: m(&|v| v.cpun), mem_bw: m(&|v| v.mem_bw), mem_lat: m(&|v| v.mem_lat), disk_w: opt(&|v| v.disk_w), disk_r: opt(&|v| v.disk_r) },
        r.len(),
    ))
}

fn bench_row_text(r: &BenchRow) -> String {
    let o = |x: Option<f64>| x.map(|v| format!("{v:.0}")).unwrap_or_default();
    format!("{},{},{},{:.1},{:.1},{:.2},{:.1},{},{}", r.epoch, if r.boost { "on" } else { "off" }, r.mode.replace(',', " "), r.v.cpu1, r.v.cpun, r.v.mem_bw, r.v.mem_lat, o(r.v.disk_w), o(r.v.disk_r)) + &r.since_toggle.map(|s| format!(",{s}")).unwrap_or_else(|| ",".into())
}

fn parse_bench_row(line: &str) -> Option<BenchRow> {
    let f: Vec<&str> = line.trim().split(',').collect();
    if f.len() != 9 && f.len() != 10 {
        return None;
    }
    let opt = |s: &str| if s.is_empty() { Some(None) } else { s.parse::<f64>().ok().map(Some) };
    Some(BenchRow {
        epoch: f[0].parse().ok()?,
        boost: match f[1] {
            "on" => true,
            "off" => false,
            _ => return None,
        },
        mode: f[2].to_string(),
        v: BenchVals { cpu1: f[3].parse().ok()?, cpun: f[4].parse().ok()?, mem_bw: f[5].parse().ok()?, mem_lat: f[6].parse().ok()?, disk_w: opt(f[7])?, disk_r: opt(f[8])? },
        since_toggle: f.get(9).and_then(|s| s.parse().ok()),
    })
}

fn load_bench_rows() -> Vec<BenchRow> {
    let t = fs::read_to_string(user_dir().join("bench.csv")).unwrap_or_default();
    t.lines().filter_map(parse_bench_row).collect()
}

/// На скільки відсотків `a` кращий за `b` за кожним показником (мінус = гірший). Затримка: менше = краще.
fn bench_diffs(a: &BenchVals, b: &BenchVals) -> Vec<(&'static str, f64)> {
    let up = |x: f64, y: f64| if y.abs() > f64::EPSILON { (x - y) / y * 100.0 } else { 0.0 };
    let mut v = vec![
        ("Процесор, 1 потік", up(a.cpu1, b.cpu1)),
        ("Процесор, усі потоки", up(a.cpun, b.cpun)),
        ("Пам'ять, швидкість", up(a.mem_bw, b.mem_bw)),
        ("Пам'ять, затримка", up(b.mem_lat, a.mem_lat)),
    ];
    if let (Some(x), Some(y)) = (a.disk_w, b.disk_w) {
        v.push(("Диск, запис", up(x, y)));
    }
    if let (Some(x), Some(y)) = (a.disk_r, b.disk_r) {
        v.push(("Диск, читання", up(x, y)));
    }
    v
}

/// Підсумок: медіана останніх стабільних тестів з BOOST проти медіани без BOOST (+ скільки тестів узято).
fn bench_summary(rows: &[BenchRow]) -> Option<(Vec<(&'static str, f64)>, usize, usize)> {
    let (on, n_on) = bench_median(rows, true)?;
    let (off, n_off) = bench_median(rows, false)?;
    Some((bench_diffs(&on, &off), n_on, n_off))
}

fn count_levels(c: &[Check]) -> (usize, usize, usize) {
    let n = |lv| c.iter().filter(|x| x.level == lv).count();
    (n(Level::Ok), n(Level::Warn), n(Level::Fail))
}

fn file_stamp(p: &Path) -> String {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| fmt_epoch_utc(d.as_secs()))
        .unwrap_or_else(|| "?".into())
}

fn find_presentmon() -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = vec![Path::new(ROOT).join("tools"), Path::new(ROOT).to_path_buf()];
    if let Ok(me) = env::current_exe() {
        if let Some(d) = me.parent() {
            dirs.push(d.to_path_buf());
            dirs.push(d.join("tools"));
        }
    }
    for d in dirs {
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if n.starts_with("presentmon") && n.ends_with(".exe") {
                    return Some(e.path());
                }
            }
        }
    }
    None
}

const TOOLS: [(&str, &str); 8] = [
    ("rustos_boost.exe", "BOOST"),
    ("rustos_games.exe", "Ігри"),
    ("rustos_diag.exe", "Діагностика"),
    ("rustos_tweaks.exe", "Твіки реєстру"),
    ("rustos_clean.exe", "Очищення"),
    ("rustos_hotkey.exe", "Гаряча клавіша"),
    ("rustos_startup.exe", "Автозапуск"),
    ("rustos_pagefile.exe", "Файл підкачки"),
];

/// Перевіряє, чи все на місці й працює. Нічого не змінює (лише пише й видаляє тимчасовий файл у теці даних).
fn run_selftest() -> Vec<Check> {
    let mut v: Vec<Check> = Vec::new();

    for (exe, what) in TOOLS {
        match tool_path(exe) {
            Some(p) => v.push(chk(Level::Ok, what, format!("{exe} знайдено, зібрано {}", file_stamp(&p)))),
            None => v.push(chk(Level::Fail, what, format!("{exe} не знайдено: запустіть Stage-RustOS.ps1"))),
        }
    }
    match setup_script_path() {
        Some(_) => v.push(chk(Level::Ok, "Скрипт налаштування", "WindowsSetup.ps1 знайдено")),
        None => v.push(chk(Level::Warn, "Скрипт налаштування", "WindowsSetup.ps1 не знайдено: вкладка «Система» не зможе застосувати профіль")),
    }
    match find_presentmon() {
        Some(p) => v.push(chk(Level::Ok, "PresentMon", p.display().to_string())),
        None => v.push(chk(Level::Warn, "PresentMon", "не знайдено: у звітах не буде FPS (Install-PresentMon.ps1)")),
    }

    let tl = run_tool(Path::new("tasklist.exe"), &["/FO", "CSV", "/NH"]);
    if tl.ok {
        if tasklist_has(&tl.stdout, "rustos_hotkey.exe") {
            v.push(chk(Level::Ok, "Гаряча клавіша працює", "rustos_hotkey.exe запущено"));
        } else {
            v.push(chk(Level::Warn, "Гаряча клавіша працює", "rustos_hotkey.exe не запущено: Ctrl+Alt+G не спрацює (запустіть його або перелогіньтесь)"));
        }
        let mut lasso = Vec::new();
        for n in ["ProcessLasso.exe", "processgovernor.exe", "bitsumsessionagent.exe"] {
            if tasklist_has(&tl.stdout, n) {
                lasso.push(n);
            }
        }
        if lasso.is_empty() {
            v.push(chk(Level::Ok, "Конфлікт з Process Lasso", "не виявлено"));
        } else {
            v.push(chk(Level::Warn, "Конфлікт з Process Lasso", format!("працює {}: він повертає плани живлення й псує ефект BOOST", lasso.join(", "))));
        }
    } else {
        v.push(chk(Level::Warn, "Список процесів", "tasklist не відповів"));
    }

    let admin = run_tool(Path::new("net.exe"), &["session"]).ok;
    v.push(chk(Level::Ok, "Права адміністратора", if admin { "Центр запущено від адміністратора" } else { "звичайний користувач: це нормально, адміністратор потрібен лише для підкачки й системного профілю" }));

    let _ = fs::create_dir_all(user_dir());
    let probe = user_dir().join("selftest.tmp");
    match fs::write(&probe, b"ok").and_then(|_| fs::remove_file(&probe)) {
        Ok(()) => v.push(chk(Level::Ok, "Тека даних", user_dir().display().to_string())),
        Err(e) => v.push(chk(Level::Fail, "Тека даних", format!("{}: не можна писати ({e})", user_dir().display()))),
    }

    if let Some(exe) = tool_path("rustos_boost.exe") {
        let o = run_tool(&exe, &["status"]);
        v.push(chk(if o.ok { Level::Ok } else { Level::Warn }, "Стан BOOST", o.last_line()));
    }

    // Застарілі копії проєкту всередині C:\RustOS вже спричиняли хибні збірки.
    if Path::new(ROOT).join("home").join("claude").join("rustos").exists() {
        v.push(chk(Level::Warn, "Стара копія проєкту", r"C:\RustOS\home\claude\rustos: видаліть, щоб не зібрати застарілий код"));
    }
    v
}

/// Збирає текст для підтримки: що встановлено, результат перевірки, налаштування, хвости журналів.
fn build_passport(checks: &[Check], sysinfo: &str, boost_cfg: &str, events: &[String], hotkey_log: &[String]) -> String {
    let (ok, warn, fail) = count_levels(checks);
    let mut s = String::new();
    s.push_str(&format!("Apolon-boost: паспорт для підтримки ({})\n", event_stamp()));
    s.push_str(&format!("Версія Центру: {}\n\n", env!("CARGO_PKG_VERSION")));
    s.push_str("== Комп'ютер ==\n");
    s.push_str(if sysinfo.trim().is_empty() { "(не вдалося прочитати)" } else { sysinfo.trim() });
    s.push_str(&format!("\n\n== Перевірка системи: добре {ok}, увага {warn}, помилки {fail} ==\n"));
    for c in checks {
        let tag = match c.level {
            Level::Ok => "OK  ",
            Level::Warn => "УВАГА",
            Level::Fail => "ПОМИЛКА",
        };
        s.push_str(&format!("[{tag}] {}: {}\n", c.name, c.detail));
    }
    s.push_str("\n== boost.cfg ==\n");
    s.push_str(if boost_cfg.trim().is_empty() { "(порожньо, стандартні правила)" } else { boost_cfg.trim() });
    s.push_str("\n\n== Журнал подій Центру (останні) ==\n");
    s.push_str(&if events.is_empty() { "(порожньо)".to_string() } else { events.join("\n") });
    s.push_str("\n\n== Журнал гарячої клавіші (останні) ==\n");
    s.push_str(&if hotkey_log.is_empty() { "(порожньо)".to_string() } else { hotkey_log.join("\n") });
    s.push('\n');
    s
}

fn read_sysinfo() -> String {
    let script = "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;$p=Get-CimInstance Win32_Processor|Select-Object -First 1;$o=Get-CimInstance Win32_OperatingSystem;$g=(Get-CimInstance Win32_VideoController|ForEach-Object{$_.Name}) -join ', ';\"CPU: $($p.Name) ($($p.NumberOfCores) ядер, $($p.NumberOfLogicalProcessors) потоків)\";\"ОЗП, МБ: $([int]($o.TotalVisibleMemorySize/1024))\";\"ОС: $($o.Caption) $($o.Version)\";\"GPU: $g\"";
    let o = run_tool(Path::new("powershell.exe"), &["-NoProfile", "-Command", script]);
    o.stdout
}

/// Збирає zip для підтримки: паспорт, boost.cfg, bench.csv і підсумки останніх 10 сеансів діагностики. Нічого не змінює в системі.
fn make_support_zip() -> Result<PathBuf, String> {
    let stamp: String = event_stamp().chars().map(|c| if c.is_ascii_digit() { c } else { '-' }).collect();
    let dir = user_dir().join("Support").join(format!("RustOS-Support-{stamp}"));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("passport.txt"), make_passport()).map_err(|e| e.to_string())?;
    for name in ["boost.cfg", "bench.csv", "events.log"] {
        if let Ok(t) = fs::read_to_string(user_dir().join(name)) {
            let _ = fs::write(dir.join(name), t);
        }
    }
    let mut sess: Vec<PathBuf> = fs::read_dir(user_dir().join("diag")).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.join("meta.txt").is_file()).collect()).unwrap_or_default();
    sess.sort();
    let skip = sess.len().saturating_sub(10);
    let sdir = dir.join("sessions");
    let _ = fs::create_dir_all(&sdir);
    for p in sess.into_iter().skip(skip) {
        if let (Some(n), Ok(t)) = (p.file_name(), fs::read_to_string(p.join("meta.txt"))) {
            let _ = fs::write(sdir.join(format!("{}.meta.txt", n.to_string_lossy())), t);
        }
    }
    let zip = dir.with_extension("zip");
    let cmd = format!("Compress-Archive -Path '{}\\*' -DestinationPath '{}' -Force", dir.display().to_string().replace('\'', "''"), zip.display().to_string().replace('\'', "''"));
    let st = hide(Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", &cmd])).status().map_err(|e| e.to_string())?;
    if !st.success() || !zip.is_file() {
        return Err("Compress-Archive не створив zip".into());
    }
    let _ = fs::remove_dir_all(&dir);
    Ok(zip)
}

/// Команди швидкого переходу (Ctrl+K): (назва, вкладка).
const PALETTE_ITEMS: [(&str, Tab); 9] = [
    ("Головна", Tab::Home),
    ("Ігри", Tab::Games),
    ("Діагностика, тест ПК", Tab::Diag),
    ("Очищення", Tab::Clean),
    ("Аналіз системи", Tab::Analyze),
    ("Автозапуск", Tab::Startup),
    ("Система: файл підкачки, залізо, паспорт", Tab::System),
    ("Експерименти: Ультра, svchost, прогрів, Defender", Tab::Lab),
    ("Налаштування: вигляд, профілі ігор, перенесення", Tab::Settings),
];

/// Пункти, що містять запит (без урахування регістру); порожній запит повертає все.
fn palette_matches(q: &str) -> Vec<usize> {
    let q = q.trim().to_lowercase();
    (0..PALETTE_ITEMS.len()).filter(|i| q.is_empty() || PALETTE_ITEMS[*i].0.to_lowercase().contains(&q)).collect()
}

/// Файли налаштувань, які можна перенести на інший ПК.
const XFER_FILES: [&str; 2] = ["boost.cfg", "ui.cfg"];

/// Копіює налаштування (профілі ігор, вигляд) у нову теку `Support\\Settings-<час>`.
fn export_settings() -> Result<PathBuf, String> {
    let stamp: String = event_stamp().chars().map(|c| if c.is_ascii_digit() { c } else { '-' }).collect();
    let dir = user_dir().join("Support").join(format!("Settings-{stamp}"));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut n = 0;
    for f in XFER_FILES {
        let src = user_dir().join(f);
        if src.is_file() && fs::copy(&src, dir.join(f)).is_ok() {
            n += 1;
        }
    }
    if n == 0 {
        let _ = fs::remove_dir(&dir);
        return Err("ще немає налаштувань для збереження".into());
    }
    Ok(dir)
}

/// Відновлює налаштування з теки: перед заміною кожен поточний файл зберігається як `.bak`. Повертає імена відновлених файлів.
fn import_settings(dir: &Path) -> Result<Vec<String>, String> {
    let mut done = Vec::new();
    for f in XFER_FILES {
        let src = dir.join(f);
        let Ok(meta) = fs::metadata(&src) else { continue };
        if !meta.is_file() || meta.len() > 1_000_000 {
            continue;
        }
        let dst = user_dir().join(f);
        if dst.is_file() {
            let _ = fs::copy(&dst, dst.with_extension(format!("{}.bak", dst.extension().and_then(|e| e.to_str()).unwrap_or(""))));
        }
        fs::create_dir_all(user_dir()).map_err(|e| e.to_string())?;
        fs::copy(&src, &dst).map_err(|e| format!("{f}: {e}"))?;
        done.push(f.to_string());
    }
    if done.is_empty() {
        Err("у цій теці немає boost.cfg чи ui.cfg".into())
    } else {
        Ok(done)
    }
}

fn make_passport() -> String {
    let checks = run_selftest();
    let cfg = fs::read_to_string(user_dir().join("boost.cfg")).unwrap_or_default();
    let ev = tail_lines(&fs::read_to_string(events_path()).unwrap_or_default(), 60);
    let hk = tail_lines(&fs::read_to_string(user_dir().join("hotkey.log")).unwrap_or_default(), 20);
    build_passport(&checks, &read_sysinfo(), &cfg, &ev, &hk)
}

// ---------- попередження на головній і масштаб інтерфейсу ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fix {
    StartHotkey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Alert {
    text: String,
    fix: Option<Fix>,
}

/// Що варто показати на головній за списком процесів (`tasklist /FO CSV /NH`).
fn alerts_from_tasklist(out: &str, hotkey_installed: bool) -> Vec<Alert> {
    let mut v = Vec::new();
    if hotkey_installed && !tasklist_has(out, "rustos_hotkey.exe") {
        v.push(Alert { text: "Гаряча клавіша не запущена: Ctrl+Alt+G зараз не спрацює.".into(), fix: Some(Fix::StartHotkey) });
    }
    if ["ProcessLasso.exe", "processgovernor.exe"].iter().any(|n| tasklist_has(out, n)) {
        v.push(Alert { text: "Працює Process Lasso: він повертає плани живлення й зменшує ефект BOOST. Закрийте його на час гри.".into(), fix: None });
    }
    v
}

fn ui_cfg_path() -> PathBuf {
    user_dir().join("ui.cfg")
}

/// Налаштування вигляду з `ui.cfg`: масштаб, колірна схема, щільність (0 авто, 1 звичайна, 2 щільна), анімації.
#[derive(Debug, Clone, Copy, PartialEq)]
struct UiCfg {
    zoom: f32,
    theme: usize,
    density: u8,
    anim: bool,
    /// Простий вигляд Головної: лише BOOST і порада після гри.
    simple: bool,
    /// Режим спостереження: Центр записує сеанси й радить, але не вмикає BOOST і не змінює профілі.
    observe: bool,
    /// Мова інтерфейсу: 0 українська, 1 English (частково).
    lang: u8,
}

impl Default for UiCfg {
    fn default() -> Self {
        UiCfg { zoom: 1.0, theme: DEFAULT_THEME, density: 0, anim: true, simple: false, observe: false, lang: 0 }
    }
}

fn parse_ui_cfg(text: &str) -> UiCfg {
    let get = |k: &str| text.lines().find_map(|l| l.trim().strip_prefix(k).map(|v| v.trim().to_string()));
    let d = UiCfg::default();
    UiCfg {
        zoom: parse_zoom(text),
        theme: get("theme=").and_then(|v| v.parse::<usize>().ok()).filter(|i| *i < PRESETS.len()).unwrap_or(d.theme),
        density: match get("density=").as_deref() {
            Some("normal") => 1,
            Some("compact") => 2,
            _ => 0,
        },
        anim: !matches!(get("anim=").as_deref(), Some("0")),
        simple: matches!(get("simple=").as_deref(), Some("1")),
        observe: matches!(get("observe=").as_deref(), Some("1")),
        lang: if matches!(get("lang=").as_deref(), Some("en")) { 1 } else { 0 },
    }
}

fn ui_cfg_text(c: &UiCfg) -> String {
    let dens = ["auto", "normal", "compact"][c.density.min(2) as usize];
    format!("zoom={:.1}\ntheme={}\ndensity={dens}\nanim={}\nsimple={}\nobserve={}\nlang={}\n", c.zoom, c.theme, if c.anim { 1 } else { 0 }, if c.simple { 1 } else { 0 }, if c.observe { 1 } else { 0 }, if c.lang == 1 { "en" } else { "uk" })
}

/// Чи вмикати щільний режим: явний вибір, а в автоматичному, коли вікно вужче за 880 пікселів.
fn want_compact(density: u8, width: f32) -> bool {
    match density {
        2 => true,
        1 => false,
        _ => width < 880.0,
    }
}

/// Плавне гальмування наприкінці руху (0..1).
fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Положення світлової смуги на головній кнопці: раз на 5 секунд проходить за 0.9 с (0..1), інакше None.
fn shimmer_pos(time: f64) -> Option<f32> {
    let p = time.rem_euclid(5.0);
    (p < 0.9).then(|| (p / 0.9) as f32)
}

/// Фаза пульсу індикатора (0..1) з періодом 1.8 с.
fn pulse_phase(time: f64) -> f32 {
    (time.rem_euclid(1.8) / 1.8) as f32
}

/// Відносна яскравість за WCAG, для перевірки контрасту палітр.
#[cfg(test)]
fn luminance(c: Color32) -> f32 {
    let f = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
}

#[cfg(test)]
fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Масштаб інтерфейсу з `ui.cfg` (рядок `zoom=1.1`), у межах 0.8..1.6; типово 1.0.
fn parse_zoom(text: &str) -> f32 {
    text.lines()
        .find_map(|l| l.trim().strip_prefix("zoom="))
        .and_then(|v| v.trim().parse::<f32>().ok())
        .filter(|z| z.is_finite())
        .map(|z| z.clamp(0.8, 1.6))
        .unwrap_or(1.0)
}

/// Наступний масштаб: крок 0.1, межі 0.8..1.6.
fn step_zoom(cur: f32, delta: f32) -> f32 {
    (((cur + delta) * 10.0).round() / 10.0).clamp(0.8, 1.6)
}

// ---------- застосунок ----------

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Home,
    Games,
    Diag,
    Clean,
    Analyze,
    Startup,
    System,
    /// Експерименти: усе нове й ризиковане окремо від звичайного.
    Lab,
    Settings,
}

enum Msg {
    UpdChecked(Result<rustos_update::Release, String>),
    UpdDownloaded(Result<String, String>),
    Facts(rustos_advisor::Facts),
    Status(String),
    /// Просте повідомлення без побічних ефектів (наприклад, підсумок прогріву).
    Note(String),
    WarmDone(String),
    Games(Vec<GameRow>),
    Clean(Vec<CleanRow>),
    Live(LiveVals),
    Advice(Vec<AdviceRow>),
    Startup(Vec<StartupRow>),
    Pagefile(String),
    SelfTest(Vec<Check>),
    Passport(String),
    Support(Result<PathBuf, String>),
    Alerts(Vec<Alert>, Vec<Hog>),
    BenchStage(String),
    Hw(HwInfo),
    GpRunning(Vec<Hog>),
    BenchDone(Option<BenchRow>),
    Preflight(Vec<Check>, Vec<Hog>),
}

/// Живі показники системи (їх надсилає `rustos_diag live`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct LiveVals {
    cpu: f32,
    gpu: f32,
    mem_avail_mb: f32,
    mem_total_mb: f32,
    disk_ms: f32,
    /// Мережа: пінг, джиттер (мс) і втрати (%); None, поки немає відповіді.
    ping_ms: Option<f32>,
    jitter_ms: Option<f32>,
    loss_pct: Option<f32>,
    /// Частота процесора у % від базової (може бути понад 100 у турбо); None: невідомо.
    clock_pct: Option<f32>,
}

/// Висновок про частоту: під навантаженням CPU вона не має просідати.
fn clock_verdict(cpu: f32, clock: Option<f32>) -> Option<String> {
    let c = clock?;
    if cpu >= 85.0 && c < 85.0 {
        Some(format!("Процесор під навантаженням знизив частоту до {c:.0}%: схоже на перегрів або обмеження живлення"))
    } else {
        None
    }
}

fn parse_live(line: &str) -> Option<LiveVals> {
    let mut it = line.trim().split('\t');
    if it.next()? != "L" {
        return None;
    }
    let mut n = || it.next()?.trim().parse::<f32>().ok();
    let (cpu, gpu, mem_avail_mb, mem_total_mb, disk_ms) = (n()?, n()?, n()?, n()?, n()?);
    // Мережеві поля необов'язкові (стара версія rustos_diag їх не друкує); «-» означає «немає відповіді».
    let mut opt = || it.next().and_then(|v| v.trim().parse::<f32>().ok());
    let (ping_ms, jitter_ms, loss_pct, clock_pct) = (opt(), opt(), opt(), opt());
    Some(LiveVals { cpu, gpu, mem_avail_mb, mem_total_mb, disk_ms, ping_ms, jitter_ms, loss_pct, clock_pct })
}

#[derive(Debug, Clone, PartialEq)]
struct CleanRow {
    id: String,
    files: u64,
    bytes: u64,
    skipped: u64,
    title: String,
    checked: bool,
}

/// Розбирає `rustos_clean scan --tsv`: `id<TAB>файлів<TAB>байтів<TAB>пропущено<TAB>назва`.
fn parse_clean_tsv(text: &str) -> Vec<CleanRow> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.trim_end_matches('\r').splitn(5, '\t');
            let id = p.next()?.to_string();
            let files = p.next()?.parse().ok()?;
            let bytes = p.next()?.parse().ok()?;
            let skipped = p.next()?.parse().ok()?;
            let title = p.next()?.to_string();
            if id.is_empty() {
                return None;
            }
            // Типово позначені лише безпечні категорії; кеш шейдерів, браузерів і оновлень вмикає користувач.
            let checked = matches!(id.as_str(), "user_temp" | "win_temp" | "crash" | "thumbs");
            Some(CleanRow { id, files, bytes, skipped, title, checked })
        })
        .collect()
}

/// Запис автозапуску від `rustos_startup list --tsv`.
#[derive(Debug, Clone, PartialEq)]
struct StartupRow {
    id: String,
    enabled: bool,
    name: String,
    command: String,
    mem_mb: Option<f32>,
    hint: String,
    note: String,
}

/// `id<TAB>1|0<TAB>назва<TAB>команда<TAB>МБ<TAB>keep|suggest|neutral<TAB>примітка`.
fn parse_startup_tsv(text: &str) -> Vec<StartupRow> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.trim_end_matches('\r').splitn(7, '\t');
            let id = p.next()?.to_string();
            let enabled = p.next()? == "1";
            let name = p.next()?.to_string();
            let command = p.next()?.to_string();
            let mem_mb = p.next()?.trim().parse().ok();
            let hint = p.next()?.to_string();
            let note = p.next().unwrap_or("").to_string();
            if id.is_empty() || !id.contains('|') {
                return None;
            }
            Some(StartupRow { id, enabled, name, command, mem_mb, hint, note })
        })
        .collect()
}

/// Рядок аналізу від `rustos_boost analyze --tsv`.
#[derive(Debug, Clone, PartialEq)]
struct AdviceRow {
    kind: String,
    name: String,
    count: usize,
    ws_mb: f32,
    cpu: f32,
    reason: String,
    checked: bool,
}

/// `R<TAB>вид<TAB>назва<TAB>кількість<TAB>МБ<TAB>CPU<TAB>причина`.
fn parse_advice_tsv(text: &str) -> Vec<AdviceRow> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.trim_end_matches('\r').splitn(7, '\t');
            if p.next()? != "R" {
                return None;
            }
            let kind = p.next()?.to_string();
            let name = p.next()?.to_string();
            let count = p.next()?.parse().ok()?;
            let ws_mb = p.next()?.parse().ok()?;
            let cpu = p.next()?.parse().ok()?;
            let reason = p.next()?.to_string();
            if name.is_empty() {
                return None;
            }
            Some(AdviceRow { kind, name, count, ws_mb, cpu, reason, checked: false })
        })
        .collect()
}

/// Додає назви до списку `режим.поле=…` у тексті boost.cfg (без дублікатів); якщо рядка немає, дописує новий.
fn cfg_add_names(text: &str, mode: &str, field: &str, names: &[String]) -> String {
    let prefix = format!("{mode}.{field}").to_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut done = false;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let t = line.trim();
        let is_target = !done
            && t.to_lowercase().starts_with(&prefix)
            && t.get(prefix.len()..).map_or(false, |rest| rest.trim_start().starts_with('='));
        if is_target {
            let value = t.splitn(2, '=').nth(1).unwrap_or("");
            let mut items: Vec<String> = value.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            for n in names {
                if !items.iter().any(|x| x.eq_ignore_ascii_case(n)) {
                    items.push(n.clone());
                }
            }
            out.push(format!("{mode}.{field}={}", items.join(",")));
            done = true;
        } else {
            out.push(line.to_string());
        }
    }
    if !done {
        out.push(format!("{mode}.{field}={}", names.join(",")));
    }
    let mut r = out.join("\n");
    r.push('\n');
    r
}

/// Профіль гри з boost.cfg: рядки `game:Назва.exe.mode=…` і `game:Назва.exe.game_priority=…`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GameProfile {
    game: String,
    mode: String,
    prio: String,
    core0: bool,
    purge: bool,
    io: bool,
    /// Інші поля профілю, які Центр сам не редагує (наприклад `trim_all=false`): зберігаються без змін.
    extra: Vec<(String, String)>,
}

/// Поля, якими керує редактор профілю в Центрі. Усе інше з `game:<exe>.*` при збереженні не чіпаємо.
const MANAGED_GAME_FIELDS: [&str; 5] = ["mode", "game_priority", "background_core", "purge_standby", "background_io"];

/// Ключ `game:Назва.exe.поле` -> (гра, поле).
fn game_key(k: &str) -> Option<(String, String)> {
    let k = k.trim();
    if !k.to_lowercase().starts_with("game:") {
        return None;
    }
    let (g, f) = k[5..].rsplit_once('.')?;
    let g = g.trim();
    if g.is_empty() {
        return None;
    }
    Some((g.to_string(), f.trim().to_lowercase()))
}

fn parse_game_profiles(text: &str) -> Vec<GameProfile> {
    let mut v: Vec<GameProfile> = Vec::new();
    for raw in text.trim_start_matches('\u{feff}').lines() {
        let t = raw.trim();
        if t.starts_with('#') || t.starts_with(';') {
            continue;
        }
        let Some((k, val)) = t.split_once('=') else { continue };
        let Some((g, f)) = game_key(k) else { continue };
        let i = match v.iter().position(|p| p.game.eq_ignore_ascii_case(&g)) {
            Some(i) => i,
            None => {
                v.push(GameProfile { game: g.clone(), mode: String::new(), prio: String::new(), core0: false, purge: false, io: false, extra: Vec::new() });
                v.len() - 1
            }
        };
        match f.as_str() {
            "mode" => v[i].mode = val.trim().to_lowercase(),
            "game_priority" => v[i].prio = val.trim().to_lowercase(),
            "background_core" => v[i].core0 = matches!(val.trim().to_lowercase().as_str(), "1" | "true" | "on" | "yes"),
            "background_io" => v[i].io = matches!(val.trim().to_lowercase().as_str(), "1" | "true" | "on" | "yes"),
            "purge_standby" => v[i].purge = matches!(val.trim().to_lowercase().as_str(), "1" | "true" | "on" | "yes"),
            other => v[i].extra.push((other.to_string(), val.trim().to_string())),
        }
    }
    v
}

/// Видаляє з тексту рядки профілю цієї гри: усі (`only = None`) або лише вказані поля (інші рядки не чіпає).
fn cfg_remove_game_fields(text: &str, game: &str, only: Option<&[&str]>) -> String {
    let mut out: Vec<&str> = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let drop = line
            .trim()
            .split_once('=')
            .and_then(|(k, _)| game_key(k))
            .map_or(false, |(g, f)| g.eq_ignore_ascii_case(game) && only.map_or(true, |o| o.contains(&f.as_str())));
        if !drop {
            out.push(line);
        }
    }
    let mut r = out.join("\n");
    if !r.is_empty() {
        r.push('\n');
    }
    r
}

fn cfg_remove_game_profile(text: &str, game: &str) -> String {
    cfg_remove_game_fields(text, game, None)
}

/// Записує профіль гри: режим і (якщо `prio` не порожній) пріоритет гри. Замінюються лише поля, якими керує Центр;
/// ручні поля (наприклад `trim_all=false`) лишаються.
fn cfg_set_game_profile(text: &str, game: &str, mode: &str, prio: &str, core0: bool, purge: bool, io: bool) -> String {
    let mut r = cfg_remove_game_fields(text, game, Some(&MANAGED_GAME_FIELDS));
    r.push_str(&format!("game:{game}.mode={mode}\n"));
    if !prio.is_empty() {
        r.push_str(&format!("game:{game}.game_priority={prio}\n"));
    }
    if core0 {
        r.push_str(&format!("game:{game}.background_core=true\n"));
    }
    if purge {
        r.push_str(&format!("game:{game}.purge_standby=true\n"));
    }
    if io {
        r.push_str(&format!("game:{game}.background_io=true\n"));
    }
    r
}

/// Нормалізує введене ім'я гри: пробіли по краях прибираємо, відсутнє `.exe` дописуємо.
/// None, якщо ім'я порожнє або містить недопустимі символи.
fn normalize_game_name(raw: &str) -> Option<String> {
    let n = raw.trim();
    if n.is_empty() || n.contains(['=', '\n', ',', '\\', '/']) {
        return None;
    }
    if n.to_lowercase().ends_with(".exe") {
        Some(n.to_string())
    } else {
        Some(format!("{n}.exe"))
    }
}

/// Значення REG_SZ з виводу `reg query ... /v Ім'я`.
fn parse_reg_sz(out: &str, value: &str) -> Option<String> {
    out.lines().find_map(|l| {
        let t = l.trim();
        let rest = t.strip_prefix(value)?;
        let (kind, val) = rest.trim_start().split_once(char::is_whitespace)?;
        (kind == "REG_SZ").then(|| val.trim().to_string()).filter(|v| !v.is_empty())
    })
}

/// Тека Steam: з реєстру або стандартна.
fn detect_steam_root() -> Option<PathBuf> {
    let out = hide(Command::new("reg").args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]).stdout(Stdio::piped()).stderr(Stdio::null())).output().ok();
    let from_reg = out.and_then(|o| parse_reg_sz(&String::from_utf8_lossy(&o.stdout), "SteamPath")).map(|p| PathBuf::from(p.replace('/', "\\")));
    let std = env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Steam"));
    from_reg.into_iter().chain(std).find(|p| p.join("appcache").exists())
}

/// Id гри Steam з поля id (`steam:730` або `730`); для інших джерел None.
fn steam_appid(source: &str, id: &str) -> Option<String> {
    if source != "steam" {
        return None;
    }
    let n = id.strip_prefix("steam:").unwrap_or(id);
    (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).then(|| n.to_string())
}

/// Локальна обкладинка гри з кешу Steam (`appcache/librarycache`): різні версії Steam кладуть її по-різному.
fn find_steam_art(root: &Path, appid: &str) -> Option<PathBuf> {
    let lc = root.join("appcache").join("librarycache");
    let names = ["header.jpg", "library_header.jpg", "capsule_231x87.jpg", "library_capsule.jpg", "library_600x900.jpg"];
    for n in [format!("{appid}_header.jpg"), format!("{appid}_library_header.jpg"), format!("{appid}_library_600x900.jpg")] {
        let p = lc.join(n);
        if p.is_file() {
            return Some(p);
        }
    }
    let dir = lc.join(appid);
    for n in names {
        let p = dir.join(n);
        if p.is_file() {
            return Some(p);
        }
    }
    // новіший формат: appid/<хеш>/header.jpg
    let subs: Vec<PathBuf> = fs::read_dir(&dir).ok()?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    for n in names {
        if let Some(p) = subs.iter().map(|d| d.join(n)).find(|p| p.is_file()) {
            return Some(p);
        }
    }
    None
}

fn load_color_image(path: &Path) -> Option<egui::ColorImage> {
    let bytes = fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.thumbnail(280, 280).to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()))
}

/// Колір плитки-заглушки: стабільний для назви (відтінок із хеша), приглушений під темну тему.
fn tile_color(name: &str) -> Color32 {
    let mut h: u32 = 2166136261;
    for b in name.to_lowercase().bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    let hue = (h % 360) as f32 / 60.0;
    let (c, m) = (0.38_f32, 0.16_f32);
    let x = c * (1.0 - (hue % 2.0 - 1.0).abs());
    let (r, g, b) = match hue as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let f = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(r), f(g), f(b))
}

/// Перша літера назви для заглушки.
fn tile_letter(name: &str) -> String {
    name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into())
}

/// Малює мініатюру гри: обкладинка або кольорова плитка з літерою.
/// Частина текстури (UV), яку видно в рамці `frame`: картинка заповнює рамку без розтягування,
/// зайве обрізається. Вертикальний постер береться ближче до верху (там зазвичай герой).
fn cover_uv(tex: Vec2, frame: Vec2) -> egui::Rect {
    if tex.x <= 0.0 || tex.y <= 0.0 || frame.x <= 0.0 || frame.y <= 0.0 {
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    }
    let (at, af) = (tex.x / tex.y, frame.x / frame.y);
    if at > af {
        // текстура ширша за рамку: обрізаємо боки по центру
        let k = af / at;
        let x0 = (1.0 - k) * 0.5;
        egui::Rect::from_min_max(egui::pos2(x0, 0.0), egui::pos2(x0 + k, 1.0))
    } else {
        // текстура вужча (вертикальний постер): обрізаємо верх/низ, ближче до верху
        let k = at / af;
        let y0 = (1.0 - k) * 0.3;
        egui::Rect::from_min_max(egui::pos2(0.0, y0), egui::pos2(1.0, y0 + k))
    }
}

fn game_thumb(ui: &mut egui::Ui, name: &str, tex: Option<&egui::TextureHandle>, size: Vec2) {
    match tex {
        Some(t) => {
            ui.add(egui::Image::new(t).uv(cover_uv(t.size_vec2(), size)).maintain_aspect_ratio(false).fit_to_exact_size(size).corner_radius(CornerRadius::same(6)));
        }
        None => {
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(6), tile_color(name));
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, tile_letter(name), egui::FontId::proportional(size.y * 0.5), Color32::from_white_alpha(235));
        }
    }
}

/// Модуль пам'яті з Win32_PhysicalMemory.
#[derive(Clone, Debug, Default, PartialEq)]
struct MemModule {
    gb: u32,
    speed: u32,
    cfg: u32,
    kind: u32,
    slot: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct DiskInfo {
    name: String,
    media: String,
    bus: String,
    gb: u32,
    health: String,
    wear: Option<u32>,
    temp: Option<u32>,
    hours: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct HwInfo {
    slots: u32,
    max_gb: u32,
    mods: Vec<MemModule>,
    disks: Vec<DiskInfo>,
}

/// PowerShell-запит: рядки `S`, `M`, `D` з полями через табуляцію.
const HW_PS: &str = "[Console]::OutputEncoding=[Text.Encoding]::UTF8;$ErrorActionPreference='SilentlyContinue';\
$a=Get-CimInstance Win32_PhysicalMemoryArray|Select-Object -First 1;\
\"S`t$($a.MemoryDevices)`t$([math]::Round($a.MaxCapacity/1MB))\";\
Get-CimInstance Win32_PhysicalMemory|ForEach-Object{\"M`t$([math]::Round($_.Capacity/1GB))`t$($_.Speed)`t$($_.ConfiguredClockSpeed)`t$($_.SMBIOSMemoryType)`t$($_.DeviceLocator)\"};\
Get-PhysicalDisk|ForEach-Object{$r=$_|Get-StorageReliabilityCounter;\"D`t$($_.FriendlyName)`t$($_.MediaType)`t$($_.BusType)`t$([math]::Round($_.Size/1GB))`t$($_.HealthStatus)`t$($r.Wear)`t$($r.Temperature)`t$($r.PowerOnHours)\"}";

fn parse_hw(out: &str) -> HwInfo {
    let num = |s: &str| s.trim().parse::<u32>().ok();
    let mut h = HwInfo::default();
    for line in out.lines() {
        let f: Vec<&str> = line.trim_end_matches(['\r', '\n']).split('\t').collect();
        match f.first().copied() {
            Some("S") if f.len() >= 3 => {
                h.slots = num(f[1]).unwrap_or(0);
                h.max_gb = num(f[2]).unwrap_or(0);
            }
            Some("M") if f.len() >= 6 => h.mods.push(MemModule { gb: num(f[1]).unwrap_or(0), speed: num(f[2]).unwrap_or(0), cfg: num(f[3]).unwrap_or(0), kind: num(f[4]).unwrap_or(0), slot: f[5].trim().to_string() }),
            Some("D") if f.len() >= 9 => h.disks.push(DiskInfo {
                name: f[1].trim().to_string(),
                media: f[2].trim().to_string(),
                bus: f[3].trim().to_string(),
                gb: num(f[4]).unwrap_or(0),
                health: f[5].trim().to_string(),
                wear: num(f[6]),
                temp: num(f[7]).filter(|t| *t > 0),
                hours: num(f[8]),
            }),
            _ => {}
        }
    }
    h
}

fn mem_kind(k: u32) -> &'static str {
    match k {
        20 => "DDR",
        21 => "DDR2",
        24 => "DDR3",
        26 => "DDR4",
        34 => "DDR5",
        _ => "DDR",
    }
}

/// Поради щодо пам'яті: обсяг, вільні слоти, канали, XMP.
fn mem_advice(h: &HwInfo) -> Vec<String> {
    let mut v = Vec::new();
    if h.mods.is_empty() {
        return vec!["Модулі пам'яті не вдалося прочитати.".into()];
    }
    let total: u32 = h.mods.iter().map(|m| m.gb).sum();
    let kind = mem_kind(h.mods[0].kind);
    let cap = h.mods.iter().map(|m| m.gb).max().unwrap_or(0);
    let free = h.slots.saturating_sub(h.mods.len() as u32);
    if total <= 8 {
        if free > 0 {
            v.push(format!("Усього {total} ГБ: для сучасних ігор мало. Вільних слотів: {free}. Додайте модуль {kind} на {cap} ГБ з такою самою частотою: вийде {} ГБ.", total + cap));
        } else {
            v.push(format!("Усього {total} ГБ, усі слоти зайняті. Щоб збільшити обсяг, замініть модулі на більші (наприклад 2 × {} ГБ).", cap * 2));
        }
    } else if total < 16 && free > 0 {
        v.push(format!("Усього {total} ГБ, вільних слотів: {free}. Для нових ігор комфортно від 16 ГБ."));
    } else {
        v.push(format!("Обсяг {total} ГБ достатній для ігор."));
    }
    if h.mods.len() == 1 && h.slots > 1 {
        v.push("Стоїть один модуль, тобто одноканальний режим. Другий такий самий модуль дасть помітний приріст у іграх.".into());
    } else if h.mods.len() >= 2 && h.mods.windows(2).all(|w| w[0].gb == w[1].gb && w[0].speed == w[1].speed) {
        v.push("Модулі однакові: схоже на двоканальний режим (точно покаже CPU-Z, вкладка Memory).".into());
    } else if h.mods.len() >= 2 {
        v.push("Модулі різні за обсягом або частотою: двоканальний режим може працювати не повністю.".into());
    }
    if let Some(m) = h.mods.iter().find(|m| m.cfg > 0 && m.speed > 0 && m.cfg + 50 < m.speed) {
        v.push(format!("Пам'ять працює на {} МГц при заявлених {} МГц ({}): ймовірно, не ввімкнено XMP/DOCP у BIOS. Зверніть увагу, що процесор може обмежувати частоту.", m.cfg, m.speed, m.slot));
    }
    v
}

/// Попередження про диск; None, якщо все гаразд.
fn disk_advice(d: &DiskInfo) -> Option<String> {
    let mut p = Vec::new();
    if !d.health.is_empty() && !d.health.eq_ignore_ascii_case("healthy") {
        p.push(format!("стан: {}", d.health));
    }
    if d.wear.is_some_and(|w| w >= 80) {
        p.push(format!("знос {}%", d.wear.unwrap_or(0)));
    }
    if d.temp.is_some_and(|t| t >= 70) {
        p.push(format!("температура {} °C", d.temp.unwrap_or(0)));
    }
    (!p.is_empty()).then(|| p.join(", "))
}

/// Готові імена популярних ігор для швидкого вибору в редакторі профілю.
const GAME_PRESETS: [(&str, &str); 6] =
    [("PUBG", "TslGame.exe"), ("CS2", "cs2.exe"), ("Dota 2", "dota2.exe"), ("Apex", "r5apex.exe"), ("GTA V", "GTA5.exe"), ("Fortnite", "FortniteClient-Win64-Shipping.exe")];

/// Шаблони налаштувань профілю: (назва, опис, максимум, індекс пріоритету, фон на ядро 0, очищення кешу, низький пріоритет диска).
const PROFILE_TEMPLATES: [(&str, &str, bool, usize, bool, bool, bool); 3] = [
    ("Легкий", "з чатом, без змін пріоритету", false, 0, false, false, false),
    ("Максимум", "режим Максимум, гра з пріоритетом вище звичайного", true, 1, false, false, false),
    ("Для 8 ГБ ОЗП", "Максимум, вище звичайного, фону низький пріоритет диска й пам'яті", true, 1, false, false, true),
];

/// Запущені програми, схожі на ігри: достатньо пам'яті, не системні, не наші. Не більше 10, за обсягом.
fn game_candidates(hogs: &[Hog]) -> Vec<Hog> {
    hogs.iter()
        .filter(|h| {
            let n = h.name.to_lowercase();
            let is_game_name = n == "tslgame.exe" || n == "cs2.exe";
            h.mb >= 300 && (is_game_name || (!HOG_DENY.contains(&n.as_str()) && !n.starts_with("rustos_") && !n.starts_with("rust_win_shell")))
        })
        .take(10)
        .cloned()
        .collect()
}

/// Профіль зі стану редактора разом з ручними полями вже збереженого профілю цієї гри.
fn editor_profile(name: &str, max: bool, prio: usize, core0: bool, purge: bool, io: bool, existing: &[GameProfile]) -> GameProfile {
    GameProfile {
        game: name.to_string(),
        mode: if max { "max" } else { "social" }.to_string(),
        prio: ["", "above", "high", "none"][prio.min(3)].to_string(),
        core0,
        purge,
        io,
        extra: existing.iter().find(|p| p.game.eq_ignore_ascii_case(name)).map(|p| p.extra.clone()).unwrap_or_default(),
    }
}

/// Висновок «допомагає BOOST чи ні» для однієї гри.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EffectKind {
    Helps,
    Neutral,
    Hurts,
}

#[derive(Debug, Clone, PartialEq)]
struct BoostEffect {
    kind: EffectKind,
    /// Скільки записів з кожного боку (менше з двох).
    n: usize,
    /// Чи висновок остаточний (від трьох записів з кожного боку).
    firm: bool,
    text: String,
}

/// Порівнює записи з BOOST (`on`) і без (`off`): пам'ять, FPS, 1% low, смикання. Пороги обережні, щоб шум не вважався ефектом.
fn boost_effect(on: &Agg, off: &Agg) -> BoostEffect {
    let mut plus: Vec<String> = Vec::new();
    let mut minus: Vec<String> = Vec::new();
    let dm = on.mem_min - off.mem_min;
    if dm >= 150.0 {
        plus.push(format!("вільної пам'яті більше на {dm:.0} МБ"));
    } else if dm <= -150.0 {
        minus.push(format!("вільної пам'яті менше на {:.0} МБ", -dm));
    }
    let rel = |a: f32, b: f32| if b > 0.0 { (a - b) / b * 100.0 } else { 0.0 };
    if let (Some(a), Some(b)) = (on.fps, off.fps) {
        let d = rel(a, b);
        if d >= 5.0 {
            plus.push(format!("FPS +{d:.0}%"));
        } else if d <= -5.0 {
            minus.push(format!("FPS {d:.0}%"));
        }
    }
    if let (Some(a), Some(b)) = (on.low1, off.low1) {
        let d = rel(a, b);
        if d >= 8.0 {
            plus.push(format!("1% low +{d:.0}%"));
        } else if d <= -8.0 {
            minus.push(format!("1% low {d:.0}%"));
        }
    }
    if on.freezes_known && off.freezes_known {
        let d = on.freezes_per_10min - off.freezes_per_10min;
        let base = off.freezes_per_10min.max(0.1);
        if d <= -1.0 && -d / base >= 0.15 {
            plus.push(format!("смикань менше на {:.0} за 10 хв", -d));
        } else if d >= 1.0 && d / base >= 0.15 {
            minus.push(format!("смикань більше на {d:.0} за 10 хв"));
        }
    }
    let n = on.n.min(off.n);
    if n < 2 {
        return BoostEffect { kind: EffectKind::Neutral, n, firm: false, text: "Замало записів: з кожного боку потрібно щонайменше 2, і висновку поки немає.".to_string() };
    }
    // Мінімум вільної пам'яті за сеанс залежить від того, що було відкрито, тому лише на ньому висновок не будуємо.
    let mem_only = |v: &Vec<String>| v.len() == 1 && v[0].contains("пам'яті");
    let decisive_plus = !plus.is_empty() && !mem_only(&plus);
    let decisive_minus = !minus.is_empty() && !mem_only(&minus);
    let kind = match (decisive_plus, decisive_minus) {
        (true, false) if minus.is_empty() => EffectKind::Helps,
        (false, true) if plus.is_empty() => EffectKind::Hurts,
        _ => EffectKind::Neutral,
    };
    let mut text = match kind {
        EffectKind::Helps => format!("З BOOST краще: {}.", plus.join(", ")),
        EffectKind::Hurts => format!("З BOOST гірше: {}. Спробуйте режим «З чатом» або профіль гри без додаткових вимикачів.", minus.join(", ")),
        EffectKind::Neutral if plus.is_empty() && minus.is_empty() => "Різниці не видно: гра працює однаково з BOOST і без нього.".to_string(),
        EffectKind::Neutral if minus.is_empty() => format!("Є лише одна ознака ({}); FPS і смикання цього не підтверджують.", plus.join(", ")),
        EffectKind::Neutral if plus.is_empty() => format!("Є лише одна ознака ({}); FPS і смикання цього не підтверджують.", minus.join(", ")),
        EffectKind::Neutral => format!("Змішано: краще ({}), гірше ({}).", plus.join(", "), minus.join(", ")),
    };
    // Можлива причина: з BOOST гра частіше читає сторінки з диска (стискання пам'яті, очищення кешу).
    if let (Some(a), Some(b)) = (on.faults, off.faults) {
        if a - b >= 5.0 && a >= b * 1.3 {
            text.push_str(&format!(" Можлива причина: з BOOST гра частіше читає сторінки з диска ({a:.0} проти {b:.0} за с)."));
        }
    }
    if n < 3 {
        text.push_str(" Записів ще мало: це підказка, а не доказ.");
    }
    BoostEffect { kind, n, firm: n >= 3, text }
}

/// Порада після гри: текст і (необов'язково) безпечна дія, яку користувач застосовує кнопкою.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Advice {
    text: String,
    /// Режим профілю гри в boost.cfg: "max" або "social".
    set_mode: Option<&'static str>,
}

/// Режим профілю за підписом режиму в записі сеансу («Максимум», «З чатом»).
fn mode_from_label(label: &str) -> Option<&'static str> {
    let l = label.to_lowercase();
    if l.starts_with("макс") || l.starts_with("max") {
        Some("max")
    } else if l.contains("чат") || l.starts_with("social") {
        Some("social")
    } else {
        None
    }
}

fn mode_title(m: &str) -> &'static str {
    if m == "max" {
        "Максимум"
    } else {
        "З чатом"
    }
}

/// Різке падіння 1% low: останні 3 сеанси проти попередніх (до 5), лише за однакового стану BOOST, як в останнього сеансу.
/// Повертає (було, стало, падіння у %), якщо падіння від 15%. Потрібно від 6 сеансів із виміряним 1% low.
fn low1_drop(of: &[&SessionMeta]) -> Option<(f32, f32, f32)> {
    let last_boost = of.iter().max_by_key(|r| r.start_ms)?.boost.clone();
    let mut v: Vec<&SessionMeta> = of.iter().copied().filter(|r| r.boost == last_boost && r.low1 > 0.0).collect();
    if v.len() < 6 {
        return None;
    }
    v.sort_by_key(|r| r.start_ms);
    let n = v.len();
    let avg = |x: &[&SessionMeta]| x.iter().map(|r| r.low1).sum::<f32>() / x.len() as f32;
    let (recent, before) = (avg(&v[n - 3..]), avg(&v[n.saturating_sub(8)..n - 3]));
    let drop = (before - recent) / before * 100.0;
    (drop >= 15.0).then_some((before, recent, drop))
}

/// Поради для однієї гри за записами сеансів. `profile_mode` порожній, якщо профілю гри ще немає (тоді кнопок-дій не буде).
/// Пороги обережні; без достатньої кількості записів лише пояснює, чого бракує.
fn advise_game(sessions: &[SessionMeta], game: &str, profile_mode: Option<&str>) -> Vec<Advice> {
    let key = canon_game(game);
    let of: Vec<&SessionMeta> = sessions.iter().filter(|r| canon_game(&r.game) == key && r.dur >= MIN_SESSION_S).collect();
    let note = |t: String| Advice { text: t, set_mode: None };
    if of.len() < 3 {
        return vec![note(format!("Поки замало записів цієї гри ({} із 3). Пограйте ще, і тут з'являться поради.", of.len()))];
    }
    let mut out: Vec<Advice> = Vec::new();
    let on: Vec<&SessionMeta> = of.iter().copied().filter(|r| r.boost == "on").collect();
    let off: Vec<&SessionMeta> = of.iter().copied().filter(|r| r.boost == "off").collect();
    let (a_on, a_off) = (aggregate(&on), aggregate(&off));
    match (&a_on, &a_off) {
        (Some(a), Some(b)) => {
            let e = boost_effect(a, b);
            match e.kind {
                EffectKind::Helps => out.push(note("З BOOST краще: для цієї гри залишайте його увімкненим.".into())),
                EffectKind::Hurts => {
                    let set = profile_mode.filter(|m| *m != "social").map(|_| "social");
                    out.push(Advice { text: "З BOOST гірше: спробуйте режим «З чатом».".into(), set_mode: set });
                }
                EffectKind::Neutral if e.firm => out.push(note("BOOST тут майже нічого не змінює: вмикайте лише коли справді потрібно.".into())),
                EffectKind::Neutral => {}
            }
        }
        (Some(_), None) => out.push(note("Щоб оцінити BOOST, запишіть ще кілька сеансів цієї гри без нього.".into())),
        (None, Some(_)) => out.push(note("Щоб оцінити BOOST, запишіть ще кілька сеансів цієї гри з ним.".into())),
        (None, None) => {}
    }
    // Який режим BOOST кращий за 1% low (потрібно від двох записів на режим і перевага від 8%).
    let mut modes: Vec<(&'static str, Agg)> = Vec::new();
    for m in ["max", "social"] {
        let grp: Vec<&SessionMeta> = on.iter().copied().filter(|r| mode_from_label(&r.mode) == Some(m)).collect();
        if let Some(a) = aggregate(&grp).filter(|a| a.n >= 2 && a.low1.is_some()) {
            modes.push((m, a));
        }
    }
    if modes.len() == 2 {
        let (l0, l1) = (modes[0].1.low1.unwrap_or(0.0), modes[1].1.low1.unwrap_or(0.0));
        let (best, worst) = if l0 >= l1 { (0, 1) } else { (1, 0) };
        let (hi, lo) = (modes[best].1.low1.unwrap_or(0.0), modes[worst].1.low1.unwrap_or(0.0));
        if lo > 0.0 && (hi - lo) / lo * 100.0 >= 8.0 {
            let m = modes[best].0;
            let set = profile_mode.filter(|p| *p != m).map(|_| m);
            out.push(Advice { text: format!("Режим «{}» дав кращий 1% low ({hi:.0} проти {lo:.0}).", mode_title(m)), set_mode: set });
        }
    }
    if let Some((was, now, d)) = low1_drop(&of) {
        out.push(note(format!("Останні сеанси гірші: 1% low впав на {d:.0}% ({was:.0} → {now:.0}). Перевірте, чи не було оновлення гри, драйвера чи Windows, і чи не з'явилася нова фонова програма.")));
    }
    if let Some(a) = aggregate(&of) {
        if a.mem_min < 700.0 {
            out.push(note(format!("Пам'яті бракує: вільної лишалося лише {:.0} МБ. Перед грою закрийте браузер і месенджери; у грі знизьте якість текстур. Радикально допоможе лише більше ОЗП.", a.mem_min)));
        }
        if a.freezes_known && a.freezes_per_10min >= 3.0 {
            out.push(note(format!("Багато смикань: {:.1} за 10 хв. Подивіться вкладку «Діагностика» (що займало пам'ять і диск у ці моменти).", a.freezes_per_10min)));
        }
        let net_bad = of.iter().filter(|r| r.ping > 0.0 && (r.jitter >= 15.0 || r.loss >= 2.0)).count();
        if net_bad >= 1 && net_bad * 3 >= of.len() {
            let w = of.iter().filter(|r| r.ping > 0.0).max_by(|a, b| (a.jitter + a.loss * 5.0).total_cmp(&(b.jitter + b.loss * 5.0)));
            if let Some(w) = w {
                out.push(note(format!("Мережа нестабільна у {net_bad} із {} сеансів (найгірший: пінг {:.0} мс, джитер {:.0} мс, втрати {:.1}%). Це дає «лаги» без падіння FPS: спробуйте дріт замість Wi-Fi й закрийте завантаження у фоні.", of.len(), w.ping, w.jitter, w.loss)));
            }
        }
        let vram = of.iter().map(|r| r.vram).fold(0.0_f32, f32::max);
        if vram >= 90.0 {
            out.push(note(format!("Відеопам'ять заповнена на {vram:.0}%: у грі знизьте якість текстур (і за потреби роздільну здатність). Це допоможе більше, ніж режим BOOST.")));
        }
        if a.cpu >= 90.0 {
            out.push(note("Процесор завантажений майже повністю: у грі знизьте дальність промальовування й кількість об'єктів.".into()));
        }
    }
    out.sort_by_key(|a| a.set_mode.is_none());
    out.truncate(3);
    if out.is_empty() {
        out.push(note("Нічого не заважає: поточні налаштування працюють добре.".into()));
    }
    out
}

/// Короткі «бейджі» для картки профілю: (текст, чи вимкнений/нейтральний).
fn profile_chips(p: &GameProfile) -> Vec<String> {
    let mut v = vec![if p.mode.starts_with("max") { "Максимум" } else if p.mode.is_empty() { "режим не задано" } else { "З чатом" }.to_string()];
    match p.prio.as_str() {
        "high" => v.push("пріоритет гри: високий".into()),
        "above" => v.push("пріоритет гри: вище звичайного".into()),
        "none" | "off" => v.push("пріоритет гри не змінюю".into()),
        _ => {}
    }
    if p.core0 {
        v.push("фон на ядро 0".into());
    }
    if p.purge {
        v.push("очищення кешу".into());
    }
    if p.io {
        v.push("фон: низький пріоритет диска".into());
    }
    for (k, val) in &p.extra {
        let on = matches!(val.to_lowercase().as_str(), "1" | "true" | "on" | "yes");
        v.push(match k.as_str() {
            "trim_all" => format!("обрізання пам'яті всіх: {}", if on { "так" } else { "ні" }),
            _ => format!("{k}={val}"),
        });
    }
    v
}

/// Індекс пріоритету в редакторі профілю.
fn prio_index(p: &str) -> usize {
    match p {
        "above" => 1,
        "high" => 2,
        "none" | "off" => 3,
        _ => 0,
    }
}

/// Підсумок одного сеансу діагностики (`meta.txt`).
#[derive(Debug, Clone, PartialEq)]
struct SessionMeta {
    start_ms: u64,
    game: String,
    boost: String,
    mode: String,
    cfg: String,
    dur: f32,
    mem_min: f32,
    mem_avg: f32,
    cpu: f32,
    freezes: u32,
    frames: u32,
    fps: f32,
    low1: f32,
    /// Пік зайнятості відеопам'яті, % (0: невідомо).
    vram: f32,
    /// Мережа за сеанс: середній пінг, мс (0: не вимірювався), джитер, мс, втрати, %.
    ping: f32,
    jitter: f32,
    loss: f32,
    /// Середня кількість «жорстких» помилок сторінок за секунду (читання з диска; -1: невідомо) і затримка диска, мс (0: невідомо).
    faults: f32,
    disk_ms: f32,
    /// Найбільші споживачі пам'яті за сеанс: (назва, МБ).
    mem_top: Vec<(String, f32)>,
}

/// «назва:МБ;назва:МБ» -> список.
fn parse_mem_top(s: &str) -> Vec<(String, f32)> {
    s.split(';').filter_map(|p| p.rsplit_once(':')).filter_map(|(n, m)| Some((n.trim().to_string(), m.trim().parse::<f32>().ok()?))).filter(|(n, m)| !n.is_empty() && m.is_finite()).collect()
}

fn parse_meta(text: &str) -> Option<SessionMeta> {
    let kv = |k: &str| text.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).map(|v| v.trim().to_string());
    let f = |k: &str| kv(k).and_then(|v| v.parse::<f32>().ok());
    Some(SessionMeta {
        start_ms: kv("start_ms")?.parse().ok()?,
        game: kv("game").unwrap_or_default(),
        boost: kv("boost").unwrap_or_else(|| "unknown".into()),
        mode: kv("boost_mode").unwrap_or_default(),
        cfg: kv("boost_cfg").unwrap_or_default(),
        dur: f("duration_s")?,
        mem_min: f("mem_min_mb")?,
        mem_avg: f("mem_avg_mb")?,
        cpu: f("cpu_avg").unwrap_or(0.0),
        freezes: f("freezes").unwrap_or(0.0) as u32,
        frames: f("frames").unwrap_or(0.0) as u32,
        fps: f("avg_fps").unwrap_or(0.0),
        low1: f("low1_fps").unwrap_or(0.0),
        vram: f("vram_max_pct").unwrap_or(0.0),
        ping: f("ping_avg_ms").unwrap_or(0.0),
        jitter: f("jitter_ms").unwrap_or(0.0),
        loss: f("loss_pct").unwrap_or(0.0),
        faults: f("faults_avg").unwrap_or(-1.0),
        disk_ms: f("disk_ms_avg").unwrap_or(0.0),
        mem_top: parse_mem_top(&kv("mem_top").unwrap_or_default()),
    })
}

/// Критична нестача пам'яті за сеанс: текст попередження й найбільші споживачі, або None, якщо все гаразд.
fn pressure_note(m: &SessionMeta) -> Option<String> {
    if m.dur < MIN_SESSION_S {
        return None;
    }
    let low_mem = m.mem_avg < 400.0 || m.mem_min < 150.0;
    let paging = m.faults >= 200.0;
    if !(low_mem && (paging || m.faults < 0.0)) {
        return None;
    }
    let mut s = format!("Критична нестача пам'яті: у середньому вільно {:.0} МБ (мінімум {:.0})", m.mem_avg, m.mem_min);
    if m.faults >= 0.0 {
        s.push_str(&format!(", з диска підвантажується {:.0} сторінок/с", m.faults));
    }
    s.push('.');
    if !m.mem_top.is_empty() {
        let list: Vec<String> = m.mem_top.iter().map(|(n, mb)| format!("{n} {mb:.0} МБ")).collect();
        s.push_str(&format!(" Найбільше займали: {}.", list.join(", ")));
    }
    Some(s)
}

/// Група сеансу для порівняння режимів.
fn mode_group(m: &SessionMeta) -> &'static str {
    if m.boost == "off" {
        "Без BOOST"
    } else if m.boost != "on" {
        ""
    } else if is_ultra_mode(&m.mode) {
        "Ультра"
    } else if is_max_mode(&m.mode) {
        "Максимум"
    } else {
        "З чатом"
    }
}

/// Порівняння режимів для однієї гри: (група, середні показники). Лише групи з сеансами від двох хвилин.
fn mode_table(sessions: &[SessionMeta], game: &str) -> Vec<(&'static str, Agg)> {
    let key = canon_game(game);
    let mut out = Vec::new();
    for g in ["Без BOOST", "З чатом", "Максимум", "Ультра"] {
        let rows: Vec<&SessionMeta> = sessions.iter().filter(|r| canon_game(&r.game) == key && mode_group(r) == g).collect();
        if let Some(a) = aggregate(&rows) {
            out.push((g, a));
        }
    }
    out
}

/// Підказка «Що далі» для Головної: одна конкретна дія за станом записів.
fn next_step(sessions: &[SessionMeta], boost_on: bool) -> String {
    let Some(last) = last_session(sessions) else {
        return "Зіграйте хоча б 2 хвилини з увімкненою діагностикою: без записів програма не має що порівнювати.".into();
    };
    if pressure_note(last).is_some() {
        return format!("В «{}» бракувало пам'яті. Закрийте зайве перед грою або спробуйте режим «Ультра» (вкладка «Експерименти»).", last.game);
    }
    let key = canon_game(&last.game);
    let of = |b: &str| sessions.iter().filter(|r| canon_game(&r.game) == key && r.dur >= MIN_SESSION_S && r.boost == b).count();
    let (on, off) = (of("on"), of("off"));
    if off < 3 {
        return format!("Для порівняння по «{}» бракує сеансів без BOOST: {} з 3. Зіграйте ще, BOOST вимкніть.", last.game, off);
    }
    if on < 3 {
        return format!("Для порівняння по «{}» бракує сеансів з BOOST: {} з 3. Увімкніть BOOST і зіграйте ще.", last.game, on);
    }
    if boost_on {
        "Даних достатньо. Подивіться «Діагностика → Порівняння»: там видно, чи допомагає BOOST.".into()
    } else {
        "Даних достатньо. Подивіться «Діагностика → Порівняння», а далі можна пробувати експерименти по одному.".into()
    }
}

/// Короткі записи нічого не доводять: у порівняння беремо сеанси від двох хвилин.
const MIN_SESSION_S: f32 = 120.0;

#[derive(Debug, Clone, PartialEq)]
struct Agg {
    n: usize,
    mem_min: f32,
    mem_avg: f32,
    cpu: f32,
    freezes_per_10min: f32,
    /// Чи є сеанси з кадрами: без кадрів смикання виміряти неможливо, і 0 означав би «невідомо», а не «немає».
    freezes_known: bool,
    fps: Option<f32>,
    low1: Option<f32>,
    /// Середні hard faults за секунду й затримка диска (None, якщо в записах не виміряно).
    faults: Option<f32>,
    disk_ms: Option<f32>,
}

fn mean_opt(it: impl Iterator<Item = f32>) -> Option<f32> {
    let v: Vec<f32> = it.collect();
    (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32)
}

fn aggregate(rows: &[&SessionMeta]) -> Option<Agg> {
    let v: Vec<&&SessionMeta> = rows.iter().filter(|r| r.dur >= MIN_SESSION_S).collect();
    if v.is_empty() {
        return None;
    }
    let n = v.len() as f32;
    let mean = |f: &dyn Fn(&SessionMeta) -> f32| v.iter().map(|r| f(r)).sum::<f32>() / n;
    let with_frames: Vec<&&&SessionMeta> = v.iter().filter(|r| r.frames > 0).collect();
    // Смикання рахуємо лише по сеансах із кадрами.
    let total_dur: f32 = with_frames.iter().map(|r| r.dur).sum();
    let total_freezes: f32 = with_frames.iter().map(|r| r.freezes as f32).sum();
    let (fps, low1) = if with_frames.is_empty() {
        (None, None)
    } else {
        let m = with_frames.len() as f32;
        (Some(with_frames.iter().map(|r| r.fps).sum::<f32>() / m), Some(with_frames.iter().map(|r| r.low1).sum::<f32>() / m))
    };
    Some(Agg {
        n: v.len(),
        mem_min: mean(&|r| r.mem_min),
        mem_avg: mean(&|r| r.mem_avg),
        cpu: mean(&|r| r.cpu),
        freezes_per_10min: if total_dur > 0.0 { total_freezes / total_dur * 600.0 } else { 0.0 },
        freezes_known: !with_frames.is_empty(),
        fps,
        low1,
        faults: mean_opt(v.iter().filter(|r| r.faults >= 0.0).map(|r| r.faults)),
        disk_ms: mean_opt(v.iter().filter(|r| r.disk_ms > 0.0).map(|r| r.disk_ms)),
    })
}

/// Для кожної гри: (назва, з BOOST, без BOOST). Спершу ігри з найсвіжішими сеансами. Сеанси зі зміненим BOOST не враховуються.
/// Проста іконка вкладки, намальована лініями (без шрифтів і картинок).
fn draw_icon(p: &egui::Painter, tab: Tab, c: egui::Pos2, col: Color32) {
    let st = Stroke::new(1.6_f32, col);
    let pt = |dx: f32, dy: f32| egui::pos2(c.x + dx, c.y + dy);
    let line = |a: egui::Pos2, b: egui::Pos2| {
        p.line_segment([a, b], st);
    };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| {
        line(pt(x0, y0), pt(x1, y0));
        line(pt(x1, y0), pt(x1, y1));
        line(pt(x1, y1), pt(x0, y1));
        line(pt(x0, y1), pt(x0, y0));
    };
    match tab {
        Tab::Home => {
            line(pt(-8.0, 0.0), pt(0.0, -7.0));
            line(pt(0.0, -7.0), pt(8.0, 0.0));
            rect(-5.5, 0.0, 5.5, 7.0);
        }
        Tab::Games => {
            rect(-8.0, -4.5, 8.0, 5.0);
            line(pt(-5.0, 0.0), pt(-2.0, 0.0));
            line(pt(-3.5, -1.5), pt(-3.5, 1.5));
            p.circle_filled(pt(3.0, 1.5), 1.4, col);
            p.circle_filled(pt(5.5, -0.8), 1.4, col);
        }
        Tab::Diag => {
            p.add(egui::Shape::line(vec![pt(-8.0, 2.0), pt(-4.0, 2.0), pt(-2.0, -6.0), pt(1.0, 7.0), pt(3.0, -1.0), pt(8.0, -1.0)], st));
        }
        Tab::Clean => {
            line(pt(-7.0, -4.0), pt(7.0, -4.0));
            line(pt(-2.5, -4.0), pt(-2.5, -6.5));
            line(pt(2.5, -4.0), pt(2.5, -6.5));
            line(pt(-2.5, -6.5), pt(2.5, -6.5));
            rect(-5.0, -4.0, 5.0, 7.0);
            line(pt(-1.5, -1.0), pt(-1.5, 4.0));
            line(pt(1.5, -1.0), pt(1.5, 4.0));
        }
        Tab::Analyze => {
            p.circle_stroke(pt(-1.5, -1.5), 5.0, st);
            line(pt(2.2, 2.2), pt(7.5, 7.5));
        }
        Tab::Startup => {
            p.circle_stroke(c, 6.5, st);
            line(pt(0.0, -8.0), pt(0.0, -1.0));
        }
        Tab::System => {
            rect(-8.0, -6.0, 8.0, 3.5);
            line(pt(0.0, 3.5), pt(0.0, 7.0));
            line(pt(-4.0, 7.0), pt(4.0, 7.0));
        }
        Tab::Lab => {
            // колба: горловина, нахилені боки, дно
            line(pt(-2.5, -7.0), pt(2.5, -7.0));
            line(pt(-2.5, -7.0), pt(-2.5, -2.0));
            line(pt(2.5, -7.0), pt(2.5, -2.0));
            line(pt(-2.5, -2.0), pt(-7.0, 6.0));
            line(pt(2.5, -2.0), pt(7.0, 6.0));
            line(pt(-7.0, 6.0), pt(7.0, 6.0));
        }
        Tab::Settings => {
            line(pt(-8.0, -5.0), pt(8.0, -5.0));
            line(pt(-8.0, 0.0), pt(8.0, 0.0));
            line(pt(-8.0, 5.0), pt(8.0, 5.0));
            p.circle_filled(pt(-3.0, -5.0), 2.0, col);
            p.circle_filled(pt(3.5, 0.0), 2.0, col);
            p.circle_filled(pt(-1.0, 5.0), 2.0, col);
        }
    }
}

/// Тост показуємо червоним, якщо в тексті помилка.
fn toast_is_error(text: &str) -> bool {
    let t = text.to_lowercase();
    ["помилк", "не вдалося", "не знайдено", "не вдалось", "відмов"].iter().any(|k| t.contains(k))
}

/// Лінійний перехід між двома кольорами, `t` у межах 0..1.
fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Велика кнопка головної дії на всю ширину.
fn hero_button(ui: &mut egui::Ui, text: &str, filled: bool) -> egui::Response {
    if !filled {
        return ui.add_sized(
            [ui.available_width(), 56.0],
            egui::Button::new(RichText::new(text).size(18.0).strong().color(c_accent()))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0_f32, c_accent()))
                .corner_radius(CornerRadius::same(hero_r())),
        );
    }
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), egui::Sense::click());
    let enabled = ui.is_enabled();
    let fade = |c: Color32| if enabled { c } else { c.gamma_multiply(0.45) };
    let (left, right) = (fade(c_accent()), fade(c_purple()));
    let p = ui.painter();
    let r = hero_r() as f32 + 4.0;
    // Заокруглені краї однотонні, середина з градієнтом: так кути лишаються рівними.
    p.rect_filled(egui::Rect::from_min_size(rect.min, Vec2::new(r * 2.0, rect.height())), CornerRadius::same(hero_r()), left);
    p.rect_filled(egui::Rect::from_min_size(egui::pos2(rect.max.x - r * 2.0, rect.min.y), Vec2::new(r * 2.0, rect.height())), CornerRadius::same(hero_r()), right);
    let (x0, x1) = (rect.min.x + r, rect.max.x - r);
    let mut mesh = egui::epaint::Mesh::default();
    let (cl, cr) = (lerp_color(left, right, r / rect.width()), lerp_color(left, right, 1.0 - r / rect.width()));
    mesh.colored_vertex(egui::pos2(x0, rect.min.y), cl);
    mesh.colored_vertex(egui::pos2(x1, rect.min.y), cr);
    mesh.colored_vertex(egui::pos2(x1, rect.max.y), cr);
    mesh.colored_vertex(egui::pos2(x0, rect.max.y), cl);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("hov"), resp.hovered() && enabled, anim_time(0.15));
    if hov > 0.0 {
        p.rect_filled(rect, CornerRadius::same(hero_r()), Color32::from_white_alpha((26.0 * hov) as u8));
    }
    if enabled && anim_on() {
        if let Some(ph) = shimmer_pos(ui.ctx().input(|i| i.time)) {
            // Світла смуга пробігає лише по градієнтній частині, тому заокруглені краї не зачіпає.
            let clip = p.with_clip_rect(egui::Rect::from_min_max(egui::pos2(x0, rect.min.y), egui::pos2(x1, rect.max.y)));
            let bw = 90.0;
            let cx = x0 - bw + (x1 - x0 + 2.0 * bw) * ph;
            let mut m = egui::epaint::Mesh::default();
            let (clear, glow) = (Color32::from_white_alpha(0), Color32::from_white_alpha(46));
            for (dx, c) in [(-bw, clear), (0.0, glow), (bw, clear)] {
                m.colored_vertex(egui::pos2(cx + dx, rect.min.y), c);
                m.colored_vertex(egui::pos2(cx + dx, rect.max.y), c);
            }
            m.add_triangle(0, 1, 2);
            m.add_triangle(1, 3, 2);
            m.add_triangle(2, 3, 4);
            m.add_triangle(3, 5, 4);
            clip.add(egui::Shape::mesh(m));
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }
    p.text(rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(18.0), if enabled { c_on_accent() } else { c_on_accent().gamma_multiply(0.6) });
    resp
}

/// Останній придатний (від 2 хвилин) запис діагностики.
fn last_session(all: &[SessionMeta]) -> Option<&SessionMeta> {
    all.iter().filter(|r| r.dur >= MIN_SESSION_S).max_by_key(|r| r.start_ms)
}

fn session_caption(m: &SessionMeta) -> String {
    let boost = match m.boost.as_str() {
        "on" => format!("з BOOST ({})", if m.mode.is_empty() { "режим не відомий" } else { m.mode.as_str() }),
        "off" => "без BOOST".to_string(),
        "partial" => "BOOST вмикали посеред запису".to_string(),
        _ => "стан BOOST невідомий".to_string(),
    };
    format!("{:.0} хв · {boost}", m.dur / 60.0)
}

/// Підсумок запису простими словами: що було добре, на що звернути увагу.
fn verdict_lines(m: &SessionMeta) -> Vec<(Level, String)> {
    let mut v = Vec::new();
    if m.mem_min < 400.0 {
        v.push((Level::Fail, format!("Пам'яті не вистачало: мінімум вільної {:.0} МБ. Закрийте фонові програми перед грою; суттєво допоможе лише більше ОЗП.", m.mem_min)));
    } else if m.mem_min < 800.0 {
        v.push((Level::Warn, format!("Пам'яті було впритул: мінімум вільної {:.0} МБ.", m.mem_min)));
    } else {
        v.push((Level::Ok, format!("Пам'яті вистачало: мінімум вільної {:.0} МБ.", m.mem_min)));
    }
    if m.frames > 0 && m.fps > 0.0 {
        if m.low1 > 0.0 && m.low1 < 0.5 * m.fps {
            v.push((Level::Warn, format!("FPS у середньому {:.0}, але 1% найгірших кадрів лише {:.0}: гра смикається.", m.fps, m.low1)));
        } else {
            v.push((Level::Ok, format!("FPS {:.0}, 1% low {:.0}.", m.fps, m.low1)));
        }
    } else {
        v.push((Level::Warn, "FPS і смикання не виміряно: немає даних PresentMon (кадрів не записано).".to_string()));
    }
    let per10 = if m.dur > 0.0 { m.freezes as f32 * 600.0 / m.dur } else { 0.0 };
    if m.frames == 0 {
        // Без кадрів смикання не порахувати: не пишемо «0 за 10 хв», щоб не вводити в оману.
    } else if per10 > 60.0 {
        v.push((Level::Fail, format!("Багато смикань: {per10:.0} за 10 хв. Причини дивіться у звіті.")));
    } else if per10 > 15.0 {
        v.push((Level::Warn, format!("Смикання траплялись: {per10:.0} за 10 хв.")));
    } else {
        v.push((Level::Ok, format!("Смикань мало: {per10:.0} за 10 хв.")));
    }
    if m.cpu >= 95.0 {
        v.push((Level::Warn, format!("Процесор працював на межі: у середньому {:.0}%.", m.cpu)));
    }
    v
}

/// Однакова гра під різними іменами (`cs2.exe` і «Counter-Strike 2») рахується за одну.
fn canon_game(name: &str) -> String {
    let n = name.trim().to_lowercase();
    if n == "cs2.exe" || n == "cs2" || n.contains("counter-strike") {
        "cs2".into()
    } else if n == "tslgame.exe" || n.contains("pubg") || n.contains("battlegrounds") {
        "pubg".into()
    } else {
        n.trim_end_matches(".exe").to_string()
    }
}

/// Назва для показу: перша не-exe назва групи (з лаунчера), інакше перша.
fn pick_game_name(of_game: &[&SessionMeta]) -> String {
    of_game
        .iter()
        .map(|r| r.game.as_str())
        .find(|n| !n.is_empty() && !n.to_lowercase().ends_with(".exe"))
        .or_else(|| of_game.iter().map(|r| r.game.as_str()).find(|n| !n.is_empty()))
        .map(|n| n.to_string())
        .unwrap_or_else(|| "(гру не визначено)".into())
}

/// Читабельна назва однієї ознаки відбитка BOOST.
fn humanize_token(t: &str) -> String {
    match t {
        "prio=high" => "пріоритет гри: високий".into(),
        "prio=above" => "пріоритет гри: вище звичайного".into(),
        "prio=none" => "пріоритет гри не змінено".into(),
        "core0=1" => "фон на ядро 0".into(),
        "core0=0" => "фон на всіх ядрах".into(),
        "io=1" => "низький пріоритет диска для фону".into(),
        "io=0" => "диск фону без змін".into(),
        "purge=1" => "очищення кешу".into(),
        "purge=0" => "без очищення кешу".into(),
        "trim_all=1" => "стиснення пам'яті всіх".into(),
        "trim_all=0" => "стиснення лише списку".into(),
        "eco=1" => "EcoQoS".into(),
        "eco=0" => "без EcoQoS".into(),
        "power=1" => "висока продуктивність".into(),
        "power=0" => "план живлення не змінено".into(),
        "auto=1" => "автоаналіз".into(),
        "auto=0" => "без автоаналізу".into(),
        other => {
            if let Some(n) = other.strip_prefix("throttle=") {
                format!("притримано {n}")
            } else if let Some(n) = other.strip_prefix("close=") {
                format!("закрити {n}")
            } else {
                other.to_string()
            }
        }
    }
}

/// Підписи варіантів: показуємо лише те, чим вони відрізняються одне від одного.
fn variant_labels(keys: &[(String, String)]) -> Vec<String> {
    let toks: Vec<Vec<String>> = keys
        .iter()
        .map(|(mode, cfg)| {
            let mut v = vec![mode.clone()];
            v.extend(cfg.split_whitespace().map(|t| t.to_string()));
            v
        })
        .collect();
    toks.iter()
        .map(|t| {
            let diff: Vec<String> = t
                .iter()
                .filter(|x| !toks.iter().all(|o| o.contains(x)))
                .map(|x| if x == &t[0] { x.clone() } else { humanize_token(x) })
                .collect();
            if diff.is_empty() {
                t[0].clone()
            } else {
                diff.join(", ")
            }
        })
        .collect()
}

fn compare_by_game(all: &[SessionMeta]) -> Vec<(String, Option<Agg>, Option<Agg>)> {
    let mut order: Vec<String> = Vec::new();
    let mut sorted: Vec<&SessionMeta> = all.iter().collect();
    sorted.sort_by(|a, b| b.start_ms.cmp(&a.start_ms));
    for r in &sorted {
        let g = canon_game(&r.game);
        if !order.contains(&g) {
            order.push(g);
        }
    }
    let mut out = Vec::new();
    for g in order {
        let of_game: Vec<&SessionMeta> = sorted.iter().copied().filter(|r| canon_game(&r.game) == g).collect();
        let on: Vec<&SessionMeta> = of_game.iter().copied().filter(|r| r.boost == "on").collect();
        let off: Vec<&SessionMeta> = of_game.iter().copied().filter(|r| r.boost == "off").collect();
        let (a, b) = (aggregate(&on), aggregate(&off));
        if a.is_some() || b.is_some() {
            out.push((pick_game_name(&of_game), a, b));
        }
    }
    out
}

/// Варіанти BOOST для кожної гри: сеанси з увімкненим BOOST, згруповані за режимом і налаштуваннями.
/// Повертає лише ігри, де є принаймні два різні варіанти з придатними записами.
fn compare_variants(all: &[SessionMeta]) -> Vec<(String, Vec<(String, Agg)>)> {
    let mut sorted: Vec<&SessionMeta> = all.iter().filter(|r| r.boost == "on" && !r.cfg.is_empty()).collect();
    sorted.sort_by(|a, b| b.start_ms.cmp(&a.start_ms));
    let mut games: Vec<String> = Vec::new();
    for r in &sorted {
        let g = canon_game(&r.game);
        if !games.contains(&g) {
            games.push(g);
        }
    }
    let mut out = Vec::new();
    for g in games {
        let of_game: Vec<&SessionMeta> = sorted.iter().copied().filter(|r| canon_game(&r.game) == g).collect();
        let mut keys: Vec<(String, String)> = Vec::new();
        for r in &of_game {
            let k = (r.mode.clone(), r.cfg.clone());
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
        let mut found: Vec<((String, String), Agg)> = Vec::new();
        for k in keys {
            let grp: Vec<&SessionMeta> = of_game.iter().copied().filter(|r| r.mode == k.0 && r.cfg == k.1).collect();
            if let Some(a) = aggregate(&grp) {
                found.push((k, a));
            }
        }
        if found.len() >= 2 {
            let labels = variant_labels(&found.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>());
            let rows: Vec<(String, Agg)> = labels.into_iter().zip(found.into_iter().map(|(_, a)| a)).collect();
            out.push((pick_game_name(&of_game), rows));
        }
    }
    out
}

fn load_sessions() -> Vec<SessionMeta> {
    let mut v: Vec<SessionMeta> = Vec::new();
    if let Ok(rd) = fs::read_dir(user_dir().join("diag")) {
        for e in rd.flatten() {
            if let Ok(t) = fs::read_to_string(e.path().join("meta.txt")) {
                if let Some(m) = parse_meta(t.trim_start_matches('\u{feff}')) {
                    v.push(m);
                }
            }
        }
    }
    v.sort_by(|a, b| b.start_ms.cmp(&a.start_ms));
    v
}

fn agg_line(a: &Agg) -> String {
    let fps = match (a.fps, a.low1) {
        (Some(f), Some(l)) => format!(", FPS {f:.0} (1% low {l:.0})"),
        _ => String::new(),
    };
    let fr = if a.freezes_known { format!("фризів {:.1} за 10 хв", a.freezes_per_10min) } else { "фризи не виміряно (немає кадрів)".to_string() };
    let disk = match (a.faults, a.disk_ms) {
        (Some(f), Some(d)) => format!(", підкачка з диска {f:.0}/с, диск {d:.1} мс"),
        (Some(f), None) => format!(", підкачка з диска {f:.0}/с"),
        (None, Some(d)) => format!(", диск {d:.1} мс"),
        (None, None) => String::new(),
    };
    format!("вільної пам'яті мін {:.0} МБ (в середньому {:.0}), CPU {:.0}%, {fr}{fps}{disk}", a.mem_min, a.mem_avg, a.cpu)
}

fn clean_note(id: &str) -> &'static str {
    match id {
        "browser" => "Закрийте браузери. Сайти спершу вантажитимуться повільніше; паролі й історія не чіпаються.",
        "shaders" => "УВАГА: після очищення перший запуск ігор буде з підлагами, поки шейдери компілюються знову.",
        "wu" => "Потрібні права адміністратора. Безпечно, коли оновлення зараз не встановлюються.",
        "win_temp" => "Потрібні права адміністратора.",
        "thumbs" => "Частину файлів тримає Провідник, їх буде пропущено.",
        _ => "",
    }
}

fn fmt_bytes(b: u64) -> String {
    let mb = b as f64 / 1_048_576.0;
    if mb >= 1024.0 {
        format!("{:.2} ГБ", mb / 1024.0)
    } else {
        format!("{:.1} МБ", mb)
    }
}

#[allow(dead_code)]
const PROFILES: [(&str, &str); 3] = [
    ("Minimal", "Майже нічого не змінює. Безпечно для будь-якої системи."),
    ("Office", "Телеметрія, інтерфейс, базова безпека. Без ігрових твіків."),
    ("Gaming", "Плюс ігрові оптимізації, мережа, живлення. На ноутбуці обережно."),
];

struct App {
    tab: Tab,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    status: String,
    boost_on: bool,
    /// Вибраний крок «Головної» (0 перед грою, 1 гра, 2 після); None: за станом BOOST.
    home_step: Option<u8>,
    boost_mode_seen: String,
    mode_max: bool,
    /// Експериментальний режим «Ультра» (тоді `mode_max` теж true).
    mode_ultra: bool,
    warm: Option<WarmState>,
    busy_boost: bool,
    games: Vec<GameRow>,
    games_loaded: bool,
    filter: String,
    last_game: Option<String>,
    diag_child: Option<Child>,
    report_path: Option<PathBuf>,
    report_text: String,
    profile: usize,
    last_poll: Instant,
    clean_rows: Vec<CleanRow>,
    clean_scanned: bool,
    clean_confirm: bool,
    clean_pending_scan: bool,
    live_child: Option<Child>,
    live: Option<LiveVals>,
    t0: Instant,
    hist: std::collections::VecDeque<(f64, f32, f32)>,
    hog_snaps: Vec<(f64, Vec<Hog>)>,
    sessions: Vec<SessionMeta>,
    pagefile_text: String,
    startup: Vec<StartupRow>,
    startup_pending_load: bool,
    startup_loaded: bool,
    advice: Vec<AdviceRow>,
    advice_busy: bool,
    advice_done: bool,
    checks: Vec<Check>,
    checks_busy: bool,
    passport: String,
    passport_busy: bool,
    support_busy: bool,
    xfer_path: String,
    palette: Option<String>,
    exp_label: String,
    integrity: Option<Vec<String>>,
    events: Vec<String>,
    events_at: Option<Instant>,
    gp_game: String,
    /// Вибрана гра на сторінці «Ігри» (за назвою).
    sel_game: String,
    gp_max: bool,
    gp_prio: usize,
    gp_core0: bool,
    gp_purge: bool,
    gp_io: bool,
    alerts_open: bool,
    hw: Option<HwInfo>,
    hw_busy: bool,
    sw: Option<setup_wiz::SetupWiz>,
    rec: Option<recovery::Recovery>,
    upd_repo: String,
    upd: update_ui::UpdState,
    gp_running: Vec<Hog>,
    gp_running_open: bool,
    steam_root: Option<PathBuf>,
    steam_root_tried: bool,
    art: std::collections::HashMap<String, Option<egui::TextureHandle>>,
    last_open: bool,
    diag_sub: u8,
    bench_busy: bool,
    bench_stage: String,
    bench_rows: Vec<BenchRow>,
    boost_changed: Option<Instant>,
    wizard: Option<u8>,
    wiz_pubg: bool,
    wiz_cs2: bool,
    wiz_max: bool,
    pre_checks: Vec<Check>,
    pre_hogs: Vec<Hog>,
    pre_busy: bool,
    pre_confirm: Option<String>,
    alerts: Vec<Alert>,
    alerts_at: Option<Instant>,
    alerts_busy: bool,
    toast: Option<(String, Instant)>,
    zoom: f32,
    theme: usize,
    density: u8,
    anim: bool,
    simple: bool,
    observe: bool,
    lang: u8,
    tab_at: Instant,
}

impl Drop for App {
    fn drop(&mut self) {
        self.stop_live();
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ucfg = parse_ui_cfg(&fs::read_to_string(ui_cfg_path()).unwrap_or_default());
        PAL_IDX.store(ucfg.theme, Ordering::Relaxed);
        setup_style(&cc.egui_ctx);
        let (tx, rx) = channel();
        let (on, mode) = read_boost_state();
        let mut app = App {
            tab: Tab::Home,
            tx,
            rx,
            status: String::new(),
            boost_on: on,
            home_step: None,
            boost_mode_seen: mode,
            mode_max: false,
            mode_ultra: false,
            warm: None,
            busy_boost: false,
            games: Vec::new(),
            games_loaded: false,
            filter: String::new(),
            last_game: None,
            diag_child: None,
            report_path: None,
            report_text: String::new(),
            profile: 0,
            last_poll: Instant::now(),
            live_child: None,
            live: None,
            t0: Instant::now(),
            hist: std::collections::VecDeque::new(),
            hog_snaps: Vec::new(),
            sessions: load_sessions(),
            pagefile_text: String::new(),
            startup: Vec::new(),
            startup_pending_load: false,
            startup_loaded: false,
            advice: Vec::new(),
            advice_busy: false,
            advice_done: false,
            checks: Vec::new(),
            checks_busy: false,
            passport: String::new(),
            passport_busy: false,
            support_busy: false,
            xfer_path: String::new(),
            palette: None,
            exp_label: String::new(),
            integrity: None,
            events: Vec::new(),
            events_at: None,
            gp_game: String::new(),
            sel_game: String::new(),
            gp_max: true,
            gp_prio: 0,
            gp_core0: false,
            gp_purge: false,
            gp_io: false,
            alerts_open: false,
            hw: None,
            hw_busy: false,
            sw: take_wizard_flag().then(setup_wiz::SetupWiz::new),
            rec: env::args().any(|a| a == "--recovery").then(recovery::Recovery::default),
            upd_repo: update_ui::load_repo(),
            upd: update_ui::UpdState::Idle,
            gp_running: Vec::new(),
            gp_running_open: false,
            steam_root: None,
            steam_root_tried: false,
            art: std::collections::HashMap::new(),
            last_open: false,
            diag_sub: 0,
            bench_busy: false,
            bench_stage: String::new(),
            bench_rows: load_bench_rows(),
            boost_changed: None,
            wizard: if firstrun_flag().exists() { None } else { Some(0) },
            wiz_pubg: false,
            wiz_cs2: false,
            wiz_max: false,
            pre_checks: Vec::new(),
            pre_hogs: Vec::new(),
            pre_busy: false,
            pre_confirm: None,
            alerts: Vec::new(),
            alerts_at: None,
            alerts_busy: false,
            toast: None,
            zoom: ucfg.zoom,
            theme: ucfg.theme,
            density: ucfg.density,
            anim: ucfg.anim,
            simple: ucfg.simple,
            observe: ucfg.observe,
            lang: ucfg.lang,
            tab_at: Instant::now(),
            clean_rows: Vec::new(),
            clean_scanned: false,
            clean_confirm: false,
            clean_pending_scan: false,
        };
        cc.egui_ctx.set_zoom_factor(app.zoom);
        app.reload_report();
        app.load_games(false, &cc.egui_ctx);
        log_event("Центр запущено");
        // Якщо минулий BOOST-сеанс обірвало перезавантаження, повертаємо зміни самі.
        if let Some(exe) = tool_path("rustos_boost.exe") {
            app.spawn(&cc.egui_ctx, move |tx| {
                let o = run_tool(&exe, &["autorecover"]);
                let line = o.last_line();
                if !line.is_empty() {
                    let _ = tx.send(Msg::Status(format!("Автовідновлення BOOST: {line}")));
                }
            });
        }
        app
    }

    fn pagefile_status(&mut self, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_pagefile.exe") else {
            self.say("Файл підкачки: не знайдено rustos_pagefile.exe");
            return;
        };
        self.spawn(ctx, move |tx| {
            let o = run_tool(&exe, &["status"]);
            let _ = tx.send(Msg::Pagefile(if o.stdout.trim().is_empty() { o.stderr } else { o.stdout }));
        });
    }

    /// `apply` або `revert` у вікні адміністратора: змінює реєстр, діє після перезавантаження.
    fn pagefile_elevated(&mut self, what: &str) {
        let Some(exe) = tool_path("rustos_pagefile.exe") else {
            self.say("Файл підкачки: не знайдено rustos_pagefile.exe");
            return;
        };
        match run_elevated_exe(&exe, &[what, "--pause"]) {
            Ok(()) => self.say("Файл підкачки: відкрито вікно адміністратора; після змін перезавантажте комп'ютер"),
            Err(e) => self.say(format!("Файл підкачки: не вдалося запустити: {e}")),
        }
    }

    fn load_startup(&mut self, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_startup.exe") else {
            self.say("Автозапуск: не знайдено rustos_startup.exe");
            self.startup_loaded = true;
            return;
        };
        self.startup_loaded = true;
        self.spawn(ctx, move |tx| {
            let o = run_tool(&exe, &["list", "--tsv"]);
            let _ = tx.send(Msg::Startup(parse_startup_tsv(&o.stdout)));
        });
    }

    /// Вмикає/вимикає запис автозапуску й одразу перечитує список.
    fn toggle_startup(&mut self, ctx: &egui::Context, id: String, enable: bool) {
        let Some(exe) = tool_path("rustos_startup.exe") else {
            self.say("Автозапуск: не знайдено rustos_startup.exe");
            return;
        };
        self.spawn(ctx, move |tx| {
            let o = run_tool(&exe, &[if enable { "enable" } else { "disable" }, &id]);
            let _ = tx.send(Msg::Status(if o.ok { format!("Автозапуск: {}", o.last_line()) } else { format!("Автозапуск: помилка: {}", o.last_line()) }));
            let l = run_tool(&exe, &["list", "--tsv"]);
            let _ = tx.send(Msg::Startup(parse_startup_tsv(&l.stdout)));
        });
    }

    fn run_analysis(&mut self, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_boost.exe") else {
            self.say("Аналіз: не знайдено rustos_boost.exe");
            return;
        };
        self.advice_busy = true;
        self.say("Аналіз: спостерігаю за процесами кілька секунд…");
        let mode = self.mode_name().to_string();
        let game = self.last_game.clone();
        self.spawn(ctx, move |tx| {
            let mut args: Vec<&str> = vec!["analyze", "--tsv", "--seconds", "6", "--mode", &mode];
            if let Some(g) = &game {
                args.push("--game");
                args.push(g);
            }
            let o = run_tool(&exe, &args);
            let _ = tx.send(Msg::Advice(parse_advice_tsv(&o.stdout)));
        });
    }

    /// Додає вибрані програми у `close` обох режимів у boost.cfg.
    fn add_selected_to_close(&mut self) {
        let names: Vec<String> = self.advice.iter().filter(|r| r.kind == "close" && r.checked).map(|r| r.name.clone()).collect();
        if names.is_empty() {
            self.say("Аналіз: нічого не вибрано");
            return;
        }
        let path = user_dir().join("boost.cfg");
        let mut text = fs::read_to_string(&path).unwrap_or_default();
        for mode in ["social", "max"] {
            text = cfg_add_names(&text, mode, "close", &names);
        }
        let _ = fs::create_dir_all(user_dir());
        match fs::write(&path, text) {
            Ok(()) => self.say(format!("Додано до закриття: {}. Діє при наступному вмиканні BOOST.", names.join(", "))),
            Err(e) => self.say(format!("Аналіз: не вдалося записати boost.cfg: {e}")),
        }
    }

    /// Спливаюче повідомлення в правому нижньому куті на 5 секунд.
    fn show_toast(&mut self, ctx: &egui::Context) {
        let Some((text, at)) = &self.toast else { return };
        if at.elapsed() >= Duration::from_secs(5) {
            self.toast = None;
            return;
        }
        let col = if toast_is_error(text) { c_red() } else { c_accent() };
        let k = if anim_on() { ease_out(at.elapsed().as_secs_f32() / 0.25) } else { 1.0 };
        egui::Area::new(egui::Id::new("toast")).order(egui::Order::Foreground).anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-20.0, -48.0 + 12.0 * (1.0 - k))).show(ctx, |ui| {
            ui.set_opacity(k);
            Frame::new().fill(c_elev()).stroke(Stroke::new(1.0_f32, col)).corner_radius(CornerRadius::same(r_card())).inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
                ui.set_max_width(380.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("●").color(col));
                    ui.label(RichText::new(text.as_str()).size(13.0));
                });
            });
        });
        ctx.request_repaint_after(Duration::from_millis(250));
    }

    fn say(&mut self, s: impl Into<String>) {
        self.status = s.into();
        log_event(&self.status);
        self.toast = Some((self.status.clone(), Instant::now()));
    }

    fn mode_name(&self) -> &'static str {
        if self.mode_ultra {
            "ultra"
        } else if self.mode_max {
            "max"
        } else {
            "social"
        }
    }

    fn reload_report(&mut self) {
        self.sessions = load_sessions();
        self.report_path = latest_diag_report();
        self.report_text = match &self.report_path {
            Some(p) => fs::read_to_string(p).map(|t| t.trim_start_matches('\u{feff}').to_string()).unwrap_or_default(),
            None => String::new(),
        };
    }

    fn spawn<F: FnOnce(Sender<Msg>) + Send + 'static>(&self, ctx: &egui::Context, f: F) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            f(tx);
            ctx.request_repaint();
        });
    }

    fn load_games(&mut self, rescan: bool, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_games.exe") else {
            self.say("Ігри: не знайдено rustos_games.exe");
            return;
        };
        self.say(if rescan { "Ігри: шукаю…" } else { "Ігри: читаю список…" });
        self.spawn(ctx, move |tx| {
            if rescan {
                let _ = run_tool(&exe, &["scan"]);
            }
            let mut out = run_tool(&exe, &["list"]);
            if parse_games_list(&out.stdout).is_empty() && !rescan {
                let _ = run_tool(&exe, &["scan"]);
                out = run_tool(&exe, &["list"]);
            }
            let _ = tx.send(Msg::Games(parse_games_list(&out.stdout)));
        });
    }

    fn boost_on(&mut self, ctx: &egui::Context, game: Option<String>) {
        let Some(exe) = tool_path("rustos_boost.exe") else {
            self.say("BOOST: не знайдено rustos_boost.exe");
            return;
        };
        self.busy_boost = true;
        self.say("BOOST: вмикаю…");
        let mode = self.mode_name().to_string();
        self.spawn(ctx, move |tx| {
            let mut args: Vec<&str> = vec!["on", "--mode", &mode];
            if let Some(g) = game.as_deref() {
                args.push("--game");
                args.push(g);
            }
            let o = run_tool(&exe, &args);
            let _ = tx.send(Msg::Status(if o.ok { format!("BOOST: {}", o.last_line()) } else { format!("BOOST: помилка: {}", o.last_line()) }));
        });
    }

    /// Запускає цей самий exe у режимі HUD-панелі.
    fn open_hud(&mut self) {
        match env::current_exe().and_then(|e| Command::new(e).arg("--hud").stdin(Stdio::null()).spawn()) {
            Ok(_) => self.say("HUD-панель відкрито"),
            Err(e) => self.say(format!("Не вдалося відкрити HUD-панель: {e}")),
        }
    }

    fn boost_off(&mut self, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_boost.exe") else {
            self.say("BOOST: не знайдено rustos_boost.exe");
            return;
        };
        self.busy_boost = true;
        self.say("BOOST: відновлюю…");
        self.spawn(ctx, move |tx| {
            let o = run_tool(&exe, &["off"]);
            let _ = tx.send(Msg::Status(if o.ok { "BOOST вимкнено, усе повернуто".to_string() } else { format!("BOOST: помилка: {}", o.last_line()) }));
        });
    }

    fn launch_game(&mut self, ctx: &egui::Context, g: &GameRow, with_boost: bool) {
        let Some(exe) = tool_path("rustos_games.exe") else {
            self.say("Ігри: не знайдено rustos_games.exe");
            return;
        };
        let boost = tool_path("rustos_boost.exe");
        let mode = self.mode_name().to_string();
        let (id, name) = (g.id.clone(), g.name.clone());
        self.last_game = Some(name.clone());
        self.say(format!("Запускаю {name}…"));
        self.spawn(ctx, move |tx| {
            let o = run_tool(&exe, &["launch", &id]);
            if !o.ok {
                let _ = tx.send(Msg::Status(format!("Не вдалося запустити {name}: {}", o.last_line())));
                return;
            }
            if with_boost {
                if let Some(b) = boost {
                    let _ = tx.send(Msg::Status(format!("{name} запущено. BOOST увімкнеться за 10 с")));
                    std::thread::sleep(Duration::from_secs(10));
                    let r = run_tool(&b, &["on", "--mode", &mode]);
                    let _ = tx.send(Msg::Status(if r.ok { format!("BOOST: {}", r.last_line()) } else { format!("BOOST: помилка: {}", r.last_line()) }));
                    return;
                }
            }
            let _ = tx.send(Msg::Status(format!("Запущено: {name}")));
        });
    }

    fn diag_running(&mut self) -> bool {
        match self.diag_child.as_mut() {
            Some(c) => match c.try_wait() {
                Ok(None) => true,
                _ => {
                    self.diag_child = None;
                    self.reload_report();
                    false
                }
            },
            None => false,
        }
    }

    fn start_diag(&mut self) {
        match tool_path("rustos_diag.exe") {
            Some(exe) => match {
                let mut cmd = Command::new(exe);
                cmd.arg("record");
                if let Some(g) = &self.last_game {
                    cmd.args(["--game", g.as_str()]);
                }
                hide(&mut cmd).spawn()
            } {
                Ok(c) => {
                    self.diag_child = Some(c);
                    self.say("Запис діагностики йде. F9: позначка, F10: зупинити");
                }
                Err(e) => self.say(format!("Діагностика: не запустилось: {e}")),
            },
            None => self.say("Діагностика: не знайдено rustos_diag.exe"),
        }
    }

    fn scan_clean(&mut self, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_clean.exe") else {
            self.say("Очищення: не знайдено rustos_clean.exe");
            return;
        };
        self.clean_confirm = false;
        self.say("Очищення: рахую, скільки можна звільнити…");
        let keep: Vec<(String, bool)> = self.clean_rows.iter().map(|r| (r.id.clone(), r.checked)).collect();
        self.spawn(ctx, move |tx| {
            let o = run_tool(&exe, &["scan", "--all", "--tsv"]);
            let mut rows = parse_clean_tsv(&o.stdout);
            for r in rows.iter_mut() {
                if let Some((_, c)) = keep.iter().find(|(id, _)| *id == r.id) {
                    r.checked = *c; // не скидаємо вибір користувача при повторному скануванні
                }
            }
            let _ = tx.send(Msg::Clean(rows));
        });
    }

    fn do_clean(&mut self, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_clean.exe") else {
            self.say("Очищення: не знайдено rustos_clean.exe");
            return;
        };
        let ids: Vec<String> = self.clean_rows.iter().filter(|r| r.checked).map(|r| r.id.clone()).collect();
        if ids.is_empty() {
            self.say("Очищення: нічого не вибрано");
            return;
        }
        self.clean_confirm = false;
        self.say("Очищення: видаляю…");
        let keep: Vec<(String, bool)> = self.clean_rows.iter().map(|r| (r.id.clone(), r.checked)).collect();
        self.spawn(ctx, move |tx| {
            let cats = ids.join(",");
            let o = run_tool(&exe, &["clean", "--cats", &cats, "--yes"]);
            let summary = o.stdout.lines().rev().find(|l| l.starts_with("Видалено")).unwrap_or("Очищення завершено").to_string();
            let _ = tx.send(Msg::Status(format!("Очищення: {summary}")));
            let o2 = run_tool(&exe, &["scan", "--all", "--tsv"]);
            let mut rows = parse_clean_tsv(&o2.stdout);
            for r in rows.iter_mut() {
                if let Some((_, c)) = keep.iter().find(|(id, _)| *id == r.id) {
                    r.checked = *c;
                }
            }
            let _ = tx.send(Msg::Clean(rows));
        });
    }

    #[allow(dead_code)]
    fn run_setup(&mut self, dry: bool) {
        let Some(script) = setup_script_path() else {
            self.say("Налаштування: не знайдено Setup\\WindowsSetup.ps1");
            return;
        };
        let prof = PROFILES[self.profile.min(2)].0;
        let mut extra = vec!["-SetupProfile", prof, "-InstallApps", "No"];
        if dry {
            extra.push("-DryRun");
        }
        let r = run_elevated_ps(&script, &extra);
        self.say(match r {
            Ok(()) => format!("Налаштування: {} ({prof}) у вікні PowerShell", if dry { "огляд змін" } else { "застосування" }),
            Err(e) => format!("Налаштування: помилка запуску: {e}"),
        });
    }

    /// Окремий скрипт встановлення програм через winget (вікно вибору; права адміністратора не потрібні).
    fn run_install_apps(&mut self) {
        let Some(script) = apps_script_path() else {
            self.say("Програми: не знайдено Setup\\Install-Apps.ps1");
            return;
        };
        let r = Command::new("powershell.exe").args(["-NoExit", "-ExecutionPolicy", "Bypass", "-File"]).arg(&script).spawn();
        self.say(match r {
            Ok(_) => "Програми: відкрито вікно вибору".to_string(),
            Err(e) => format!("Програми: помилка запуску: {e}"),
        });
    }

    /// Прогрів кешу диска для гри: читає її найбільші файли у фоні (не більше ~40% вільної пам'яті й 1,5 ГБ).
    fn warm_game(&mut self, ctx: &egui::Context, name: String, dir: String) {
        if self.warm.is_some() {
            return;
        }
        let avail_mb = self.live.map(|v| v.mem_avail_mb as u64).unwrap_or(2500);
        let cap = match warm_budget(avail_mb) {
            Ok(c) => c,
            Err(why) => {
                self.say(format!("Прогрів {name}: {why}"));
                return;
            }
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let done = Arc::new(std::sync::atomic::AtomicU64::new(0));
        self.warm = Some(WarmState { name: name.clone(), cap, cancel: cancel.clone(), done: done.clone() });
        self.say(format!("Прогріваю {name}…"));
        self.spawn(ctx, move |tx| {
            #[cfg(windows)]
            unsafe {
                // Фоновий режим введення-виведення: прогрів не заважає іншим програмам.
                use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
                SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
            }
            let started = Instant::now();
            let targets = warm_targets(Path::new(&dir), &name);
            let r = warm_read(&targets, cap, true, &cancel, &done);
            let secs = started.elapsed().as_secs_f32();
            let stopped = if cancel.load(Ordering::Relaxed) { " (скасовано)" } else { "" };
            let text = if r.files == 0 && r.cached == 0 {
                format!("Прогрів {name}: файлів не знайдено у {dir}")
            } else {
                format!("Прогрів {name}{stopped}: прочитано {} файлів, {:.0} МБ за {:.1} с; уже в кеші було {} файлів", r.files, r.bytes as f64 / 1_048_576.0, secs, r.cached)
            };
            let _ = tx.send(Msg::WarmDone(text));
        });
    }

    /// Вмикає або повертає «оптимізації повноекранного режиму» для exe гри (HKCU, без адміністратора).
    /// Попереднє значення пишемо в `fso_layers.txt` для відкату.
    fn fso_toggle(&mut self, dir: &str, exe: &str, off: bool) {
        let journal = user_dir().join("fso_layers.txt");
        let _ = fs::create_dir_all(user_dir());
        let mut rows: Vec<(String, String)> = fs::read_to_string(&journal)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once('\t').map(|(a, b)| (a.to_string(), b.to_string())))
            .collect();
        let reg = |args: &[&str]| run_tool(Path::new("reg.exe"), args);
        if off {
            let Some(path) = find_exe(Path::new(dir), exe) else {
                self.say(format!("{exe}: файл не знайдено в {dir}"));
                return;
            };
            let p = path.to_string_lossy().to_string();
            let prev = parse_reg_sz(&reg(&["query", FSO_KEY, "/v", &p]).stdout, &p);
            let new = fso_add(prev.as_deref());
            if !rows.iter().any(|(a, _)| a.eq_ignore_ascii_case(&p)) {
                rows.push((p.clone(), prev.unwrap_or_default()));
            }
            if fs::write(&journal, rows.iter().map(|(a, b)| format!("{a}\t{b}")).collect::<Vec<_>>().join("\n")).is_err() {
                self.say("Не вдалося записати журнал відкату");
                return;
            }
            let o = reg(&["add", FSO_KEY, "/v", &p, "/t", "REG_SZ", "/d", &new, "/f"]);
            self.say(if o.ok { format!("{exe}: оптимізації повноекранного режиму вимкнено (діє з наступного запуску гри)") } else { format!("{exe}: не вдалося записати в реєстр") });
        } else {
            let suffix = format!("\\{}", exe.to_lowercase());
            let (mine, rest): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(a, _)| a.to_lowercase().ends_with(&suffix));
            for (p, prev) in &mine {
                if prev.is_empty() {
                    reg(&["delete", FSO_KEY, "/v", p, "/f"]);
                } else {
                    reg(&["add", FSO_KEY, "/v", p, "/t", "REG_SZ", "/d", prev, "/f"]);
                }
            }
            let _ = fs::write(&journal, rest.iter().map(|(a, b)| format!("{a}\t{b}")).collect::<Vec<_>>().join("\n"));
            self.say(format!("{exe}: оптимізації повноекранного режиму повернуто"));
        }
    }

    /// Додає або прибирає папку гри у виключеннях Defender (адміністратор). Список доданого зберігається для відкату.
    fn defender_excl(&mut self, dir: &str, add: bool) {
        if let Err(why) = defender_path_ok(dir) {
            self.say(format!("Defender: {why}"));
            return;
        }
        let list = user_dir().join("defender_exclusions.txt");
        let _ = fs::create_dir_all(user_dir());
        let mut lines: Vec<String> = fs::read_to_string(&list).unwrap_or_default().lines().map(str::to_string).filter(|l| !l.trim().is_empty()).collect();
        if add {
            if !lines.iter().any(|l| l.eq_ignore_ascii_case(dir)) {
                lines.push(dir.to_string());
            }
        } else {
            lines.retain(|l| !l.eq_ignore_ascii_case(dir));
        }
        let script = user_dir().join("defender_exclusion.ps1");
        let mut text = String::from("\u{feff}");
        text.push_str(&defender_script(dir, add));
        if fs::write(&script, text).is_err() || fs::write(&list, lines.join("\n")).is_err() {
            self.say("Defender: не вдалося підготувати скрипт");
            return;
        }
        match run_elevated_ps(&script, &[]) {
            Ok(()) => self.say(if add { "Defender: у вікні адміністратора буде додано виключення для папки гри" } else { "Defender: у вікні адміністратора буде прибрано виключення" }),
            Err(e) => self.say(format!("Defender: не вдалося запустити: {e}")),
        }
    }

    fn run_undo(&mut self) {
        let undo = Path::new(r"C:\Support\Scripts\Undo.ps1");
        if !undo.exists() {
            self.say("Відкат: Undo.ps1 не знайдено (скрипт ще не застосовувався)");
            return;
        }
        let r = run_elevated_ps(undo, &[]);
        self.say(match r {
            Ok(()) => "Відкат: запущено Undo.ps1".to_string(),
            Err(e) => format!("Відкат: помилка запуску: {e}"),
        });
    }

    fn run_tweaks(&mut self, ctx: &egui::Context, args: &'static [&'static str]) {
        let Some(exe) = tool_path("rustos_tweaks.exe") else {
            self.say("Перемикачі: не знайдено rustos_tweaks.exe");
            return;
        };
        self.say("Перемикачі: виконую…");
        self.spawn(ctx, move |tx| {
            let o = run_tool(&exe, args);
            let text = o.stdout.lines().filter(|l| !l.trim().is_empty()).count();
            let _ = tx.send(Msg::Status(if o.ok { format!("Перемикачі: готово ({text} рядків виводу). {}", o.last_line()) } else { format!("Перемикачі: помилка: {}", o.last_line()) }));
        });
    }

    /// Живі показники працюють лише поки вікно активне й відкрита «Головна»; інакше процес зупинено.
    fn sync_live(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.focused);
        let want = focused && self.tab == Tab::Home;
        if want && self.live_child.is_none() {
            if let Some(exe) = tool_path("rustos_diag.exe") {
                let mut cmd = Command::new(exe);
                cmd.arg("live").stdout(Stdio::piped()).stdin(Stdio::null()).stderr(Stdio::null());
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x0800_0000);
                }
                if let Ok(mut child) = cmd.spawn() {
                    if let Some(out) = child.stdout.take() {
                        let tx = self.tx.clone();
                        std::thread::spawn(move || {
                            for line in BufReader::new(out).lines().map_while(Result::ok) {
                                if let Some(v) = parse_live(&line) {
                                    if tx.send(Msg::Live(v)).is_err() {
                                        break;
                                    }
                                }
                            }
                        });
                    }
                    self.live_child = Some(child);
                }
            }
        } else if !want && self.live_child.is_some() {
            self.stop_live();
        }
    }

    /// Раз на 15 с, поки відкрита головна й вікно активне, перевіряє процеси й оновлює попередження.
    fn sync_alerts(&mut self, ctx: &egui::Context) {
        if self.tab != Tab::Home || !ctx.input(|i| i.focused) || self.alerts_busy {
            return;
        }
        if self.alerts_at.map_or(false, |t| t.elapsed() < Duration::from_secs(15)) {
            return;
        }
        self.alerts_busy = true;
        self.alerts_at = Some(Instant::now());
        let hk = tool_path("rustos_hotkey.exe").is_some();
        self.spawn(ctx, move |tx| {
            let o = run_tool(Path::new("tasklist.exe"), &["/FO", "CSV", "/NH"]);
            let list = if o.ok { alerts_from_tasklist(&o.stdout, hk) } else { Vec::new() };
            let hogs = if o.ok { parse_tasklist_mem(&o.stdout) } else { Vec::new() };
            let _ = tx.send(Msg::Alerts(list, hogs));
        });
    }

    /// Оновлює стан BOOST і запам'ятовує момент зміни (для чесного тесту).
    fn sync_boost(&mut self, on: bool, mode: String) {
        if on != self.boost_on {
            self.boost_changed = Some(Instant::now());
            // Змінився стан BOOST: «Головна» сама переходить на «Гра» або «Після».
            self.home_step = if on { None } else { Some(2) };
        }
        self.boost_on = on;
        self.boost_mode_seen = mode;
    }

    fn start_bench(&mut self, ctx: &egui::Context) {
        let Some(exe) = tool_path("rustos_diag.exe") else {
            self.say("Тест ПК: не знайдено rustos_diag.exe");
            return;
        };
        self.bench_busy = true;
        self.bench_stage = "запуск".into();
        let boost = self.boost_on;
        let since_toggle = self.boost_changed.map(|t| t.elapsed().as_secs()).filter(|s| *s < BENCH_SETTLE_S);
        let mode = if boost { self.boost_mode_seen.clone() } else { String::new() };
        self.spawn(ctx, move |tx| {
            let child = hide(Command::new(&exe).arg("bench").stdout(Stdio::piped()).stderr(Stdio::null())).spawn();
            let Ok(mut child) = child else {
                let _ = tx.send(Msg::BenchDone(None));
                return;
            };
            let mut all = String::new();
            if let Some(o) = child.stdout.take() {
                for line in BufReader::new(o).lines().map_while(Result::ok) {
                    if let Some(stage) = line.strip_prefix("P\t") {
                        let _ = tx.send(Msg::BenchStage(stage.to_string()));
                    }
                    all.push_str(&line);
                    all.push('\n');
                }
            }
            let _ = child.wait();
            let epoch = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let row = parse_bench_output(&all).map(|v| BenchRow { epoch, boost, mode, v, since_toggle });
            let _ = tx.send(Msg::BenchDone(row));
        });
    }

    fn bench_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        section(ui, Tab::Diag, "Тест ПК (порівняння з BOOST і без)", true, |ui| {
            ui.label(RichText::new("Міряє процесор, пам'ять і диск у фіксованих умовах (близько 20 секунд). Запустіть раз без BOOST і раз з BOOST та порівняйте. Закрийте ігри; для чесного порівняння тримайте відкритими ті самі програми. Різниця до 3% це звичайна похибка.").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!self.bench_busy, |ui| {
                    if accent_outline(ui, if self.bench_busy { "Міряю…" } else { "Запустити тест" }).on_hover_text("Створює й видаляє тимчасовий файл 256 МБ на системному диску").clicked() {
                        self.start_bench(ctx);
                    }
                });
                if self.bench_busy {
                    ui.spinner();
                    ui.label(RichText::new(self.bench_stage.as_str()).size(12.0).color(c_muted()));
                }
                ui.label(RichText::new(if self.boost_on { "зараз BOOST увімкнено" } else { "зараз BOOST вимкнено" }).size(12.0).color(c_faint()));
            });
            if let Some(left) = self.boost_changed.map(|t| BENCH_SETTLE_S.saturating_sub(t.elapsed().as_secs())).filter(|l| *l > 0) {
                ui.label(RichText::new(format!("BOOST щойно змінено: система ще заспокоюється. Для чесного тесту зачекайте ~{left} с (тест зараз буде позначено «нестабільний» і не потрапить у порівняння).")).size(12.0).color(c_red()));
                ctx.request_repaint_after(Duration::from_secs(1));
            }
            if let Some((d, n_on, n_off)) = bench_summary(&self.bench_rows) {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("З BOOST проти без BOOST, плюс означає краще (медіана: з BOOST {n_on}, без {n_off} стабільних тестів):")).size(12.0).color(c_muted()));
                for (name, pct) in d {
                    let col = if pct.abs() < 3.0 { c_faint() } else if pct > 0.0 { Color32::from_rgb(0x6C, 0xC5, 0x7A) } else { c_red() };
                    ui.horizontal(|ui| {
                        ui.add_sized([190.0, 16.0], egui::Label::new(RichText::new(name).size(12.5).color(c_muted())));
                        diff_bar(ui, pct);
                        ui.label(RichText::new(format!("{pct:+.1}%")).size(12.5).color(col));
                    });
                }
            } else if !self.bench_rows.is_empty() {
                ui.label(RichText::new("Для порівняння потрібні тести і з BOOST, і без нього.").size(12.0).color(c_faint()));
            }
            for r in self.bench_rows.iter().rev().take(6) {
                let disk = match (r.v.disk_w, r.v.disk_r) {
                    (Some(w), Some(rd)) => format!(", диск {w:.0}/{rd:.0} МБ/с"),
                    _ => String::new(),
                };
                ui.label(
                    RichText::new(format!(
                        "{} · {} · CPU {:.0}/{:.0} · пам'ять {:.1} ГБ/с, {:.0} нс{disk}",
                        fmt_epoch_utc(r.epoch),
                        format!("{}{}", if r.boost { "з BOOST" } else { "без BOOST" }, if bench_stable(r) { "" } else { " (нестабільний)" }),
                        r.v.cpu1,
                        r.v.cpun,
                        r.v.mem_bw,
                        r.v.mem_lat
                    ))
                    .size(11.5)
                    .color(c_faint()),
                );
            }
        });
    }

    fn save_ui_cfg(&self) {
        let _ = fs::create_dir_all(user_dir());
        let _ = fs::write(ui_cfg_path(), ui_cfg_text(&UiCfg { zoom: self.zoom, theme: self.theme, density: self.density, anim: self.anim, simple: self.simple, observe: self.observe, lang: self.lang }));
    }

    fn apply_theme(&mut self, ctx: &egui::Context, i: usize) {
        self.theme = i.min(PRESETS.len() - 1);
        PAL_IDX.store(self.theme, Ordering::Relaxed);
        setup_style(ctx);
        self.save_ui_cfg();
    }

    fn finish_wizard(&mut self) {
        self.wizard = None;
        let _ = fs::create_dir_all(user_dir());
        let _ = fs::write(firstrun_flag(), "1\n");
    }

    /// Вікно швидкого переходу (Ctrl+K): пошук за назвою розділу, Enter відкриває перший збіг, Esc закриває.
    fn palette_window(&mut self, ctx: &egui::Context) {
        let Some(mut q) = self.palette.take() else { return };
        let hits = palette_matches(&q);
        let mut go: Option<Tab> = None;
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Window::new("Швидкий перехід")
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .frame(Frame::new().fill(c_panel()).stroke(Stroke::new(1.0_f32, c_accent())).corner_radius(CornerRadius::same(r_card())).inner_margin(Margin::symmetric(16, 14)))
            .show(ctx, |ui| {
                ui.set_width(380.0);
                let r = ui.add(egui::TextEdit::singleline(&mut q).hint_text("Куди перейти? (Esc закрити)").desired_width(f32::INFINITY));
                r.request_focus();
                ui.add_space(6.0);
                if hits.is_empty() {
                    ui.label(RichText::new("Нічого не знайдено").size(12.5).color(c_faint()));
                }
                for (n, i) in hits.iter().enumerate() {
                    let (name, tab) = PALETTE_ITEMS[*i];
                    let label = if n == 0 { RichText::new(format!("{name}   ↵")).strong() } else { RichText::new(name) };
                    if ui.add(egui::Button::new(label).fill(Color32::TRANSPARENT).stroke(Stroke::NONE).min_size(Vec2::new(ui.available_width(), 28.0))).clicked() {
                        go = Some(tab);
                    }
                }
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    go = hits.first().map(|i| PALETTE_ITEMS[*i].1);
                }
            });
        if let Some(t) = go {
            self.go_tab(t);
            close = true;
        }
        if !close {
            self.palette = Some(q);
        }
    }

    fn wizard_window(&mut self, ctx: &egui::Context) {
        let Some(step) = self.wizard else { return };
        let (mut next, mut skip, mut finish) = (false, false, false);
        egui::Window::new("Ласкаво просимо до Apolon-boost")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(Frame::new().fill(c_panel()).stroke(Stroke::new(1.0_f32, c_accent())).corner_radius(CornerRadius::same(r_card())).inner_margin(Margin::symmetric(24, 20)))
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(RichText::new(format!("Крок {} з 4", step + 1)).size(11.5).color(c_faint()));
                match step {
                    0 => {
                        ui.label(RichText::new("Давайте за хвилину перевіримо, що все готово до гри.").size(16.0).strong());
                        ui.add_space(4.0);
                        ui.label(RichText::new("Нічого не змінюється без вашого натискання. Усе, що робить BOOST, повертається кнопкою «Вимкнути».").size(13.0).color(c_muted()));
                    }
                    1 => {
                        ui.label(RichText::new("Перевірка системи").size(16.0).strong());
                        if self.checks_busy {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new("Перевіряю…").color(c_muted()));
                            });
                        } else if self.checks.is_empty() {
                            ui.label(RichText::new("Ще не перевіряли.").color(c_muted()));
                        } else {
                            let (ok, warn, fail) = count_levels(&self.checks);
                            ui.label(RichText::new(format!("Добре {ok}, увага {warn}, помилки {fail}")).size(13.0));
                            for c in self.checks.iter().filter(|c| c.level != Level::Ok).take(6) {
                                let col = if c.level == Level::Fail { c_red() } else { c_accent() };
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("●").color(col));
                                    ui.label(RichText::new(&c.name).strong().size(13.0));
                                    ui.label(RichText::new(&c.detail).size(12.0).color(c_muted()));
                                });
                            }
                        }
                    }
                    2 => {
                        ui.label(RichText::new("Гаряча клавіша й профілі ігор").size(16.0).strong());
                        ui.add_space(2.0);
                        ui.label(RichText::new("Ctrl+Alt+G вмикає й вимикає BOOST прямо в грі. Вона має працювати у фоні.").size(13.0).color(c_muted()));
                        if outline(ui, "Запустити гарячу клавішу зараз").clicked() {
                            self.start_hotkey();
                        }
                        ui.add_space(6.0);
                        ui.label(RichText::new("Додати профіль для ігор (BOOST вмикатиметься з потрібним режимом):").size(13.0));
                        ui.checkbox(&mut self.wiz_pubg, "PUBG (TslGame.exe)");
                        ui.checkbox(&mut self.wiz_cs2, "Counter-Strike 2 (cs2.exe)");
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut self.wiz_max, false, "З чатом");
                            ui.radio_value(&mut self.wiz_max, true, "Максимум");
                        });
                    }
                    _ => {
                        ui.label(RichText::new("Усе готово").size(16.0).strong());
                        ui.add_space(4.0);
                        for t in [
                            "Запустіть гру й натисніть «Прискорити для гри» (або Ctrl+Alt+G).",
                            "Картка «Перед грою» покаже, що займає пам'ять.",
                            "У Діагностиці запишіть сеанс (F9 позначка, F10 стоп), і програма пояснить причини смикань.",
                            "Майстер можна запустити знову в Налаштуваннях.",
                        ] {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("●").color(c_accent()));
                                ui.label(RichText::new(t).size(13.0));
                            });
                        }
                    }
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if step < 3 {
                        if primary(ui, "Далі").clicked() {
                            next = true;
                        }
                        if outline(ui, "Пропустити майстер").clicked() {
                            skip = true;
                        }
                    } else if primary(ui, "Завершити").clicked() {
                        finish = true;
                    }
                });
            });
        if skip || finish {
            self.finish_wizard();
        } else if next {
            if step == 2 && (self.wiz_pubg || self.wiz_cs2) {
                let path = user_dir().join("boost.cfg");
                let text = fs::read_to_string(&path).unwrap_or_default();
                let _ = fs::create_dir_all(user_dir());
                match fs::write(&path, wizard_profiles(&text, self.wiz_pubg, self.wiz_cs2, self.wiz_max)) {
                    Ok(()) => self.say("Профілі ігор збережено"),
                    Err(e) => self.say(format!("Профілі: не вдалося записати boost.cfg: {e}")),
                }
            }
            self.wizard = Some(step + 1);
            if step == 0 && self.checks.is_empty() && !self.checks_busy {
                self.start_selftest(ctx);
            }
        }
    }

    fn start_preflight(&mut self, ctx: &egui::Context) {
        self.pre_busy = true;
        let free = self.live.map(|l| l.mem_avail_mb);
        self.spawn(ctx, move |tx| {
            let (c, h) = run_preflight(free);
            let _ = tx.send(Msg::Preflight(c, h));
        });
    }

    /// М'яке закриття програми за назвою (без /F): програма сама запитає про незбережене.
    fn close_app(&mut self, ctx: &egui::Context, name: String) {
        log_event(&format!("Перед грою: прошу закрити {name}"));
        self.say(format!("Прошу {name} закритися…"));
        self.spawn(ctx, move |tx| {
            let o = run_tool(Path::new("taskkill.exe"), &["/IM", &name]);
            let _ = tx.send(Msg::Status(if o.ok { format!("{name}: запит на закриття надіслано") } else { format!("{name}: не закрилась сама (можливо, немає вікна)") }));
        });
    }

    fn start_hotkey(&mut self) {
        match tool_path("rustos_hotkey.exe") {
            Some(p) => match hide(&mut Command::new(p)).spawn() {
                Ok(_) => {
                    self.say("Гарячу клавішу запущено");
                    self.alerts_at = None;
                }
                Err(e) => self.say(format!("Не вдалося запустити гарячу клавішу: {e}")),
            },
            None => self.say("rustos_hotkey.exe не знайдено"),
        }
    }

    fn stop_live(&mut self) {
        if let Some(mut c) = self.live_child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Alerts(mut a, hogs) => {
                    let now = self.t0.elapsed().as_secs_f64();
                    // Знімок для порівняння беремо не раніше ніж 5 хв тому.
                    if let Some((_, old)) = self.hog_snaps.iter().find(|(t, _)| now - *t >= 300.0) {
                        for text in growth_notes(old, &hogs, self.last_game.as_deref()) {
                            a.push(Alert { text, fix: None });
                        }
                    }
                    if !hogs.is_empty() {
                        self.hog_snaps.push((now, hogs));
                        self.hog_snaps.retain(|(t, _)| now - *t <= 900.0);
                    }
                    self.alerts = a;
                    self.alerts_busy = false;
                }
                Msg::BenchStage(s) => self.bench_stage = s,
                Msg::GpRunning(v) => {
                    self.gp_running = v;
                    self.gp_running_open = true;
                }
                Msg::UpdChecked(r) => self.upd_checked(r),
                Msg::UpdDownloaded(r) => self.upd_downloaded(r),
                Msg::Facts(f) => {
                    if let Some(w) = &mut self.sw {
                        w.set_facts(f);
                    }
                }
                Msg::Hw(h) => {
                    self.hw = Some(h);
                    self.hw_busy = false;
                }
                Msg::BenchDone(r) => {
                    self.bench_busy = false;
                    self.bench_stage.clear();
                    match r {
                        Some(row) => {
                            let _ = fs::create_dir_all(user_dir());
                            if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(user_dir().join("bench.csv")) {
                                use std::io::Write;
                                let _ = writeln!(f, "{}", bench_row_text(&row));
                            }
                            log_event(&format!("Тест ПК ({}): процесор {:.0}/{:.0}, пам'ять {:.1} ГБ/с, затримка {:.0} нс", if row.boost { "з BOOST" } else { "без BOOST" }, row.v.cpu1, row.v.cpun, row.v.mem_bw, row.v.mem_lat));
                            self.bench_rows.push(row);
                            self.say("Тест ПК завершено");
                        }
                        None => self.say("Тест ПК не вдався: перевірте, що rustos_diag.exe на місці"),
                    }
                }
                Msg::Preflight(c, h) => {
                    self.pre_checks = c;
                    self.pre_hogs = h;
                    self.pre_busy = false;
                }
                Msg::SelfTest(c) => {
                    let (ok, warn, fail) = count_levels(&c);
                    log_event(&format!("Перевірка системи: добре {ok}, увага {warn}, помилки {fail}"));
                    self.checks = c;
                    self.checks_busy = false;
                }
                Msg::Passport(t) => {
                    self.passport = t;
                    self.passport_busy = false;
                    log_event("Паспорт для підтримки сформовано");
                }
                Msg::Note(t) => self.say(t),
                Msg::WarmDone(t) => {
                    self.warm = None;
                    self.say(t);
                }
                Msg::Support(r) => {
                    self.support_busy = false;
                    match r {
                        Ok(p) => {
                            log_event(&format!("Пакет для підтримки: {}", p.display()));
                            self.say(format!("Пакет збережено: {}", p.display()));
                            let _ = Command::new("explorer.exe").arg(format!("/select,{}", p.display())).spawn();
                        }
                        Err(e) => self.say(format!("Не вдалося зібрати пакет: {e}")),
                    }
                }
                Msg::Status(s) => {
                    self.busy_boost = false;
                    log_event(&s);
                    self.toast = Some((s.clone(), Instant::now()));
                    self.status = s;
                    let (on, mode) = read_boost_state();
                    self.sync_boost(on, mode);
                }
                Msg::Clean(rows) => {
                    self.clean_rows = rows;
                    self.clean_scanned = true;
                    if !self.status.starts_with("Очищення: Видалено") {
                        self.status = "Очищення: підрахунок готовий".to_string();
                    }
                }
                Msg::Pagefile(t) => {
                    self.pagefile_text = t;
                }
                Msg::Startup(rows) => {
                    self.startup = rows;
                    self.startup_loaded = true;
                }
                Msg::Advice(rows) => {
                    self.status = format!("Аналіз: готово, рядків {}", rows.len());
                    self.advice = rows;
                    self.advice_busy = false;
                    self.advice_done = true;
                }
                Msg::Live(v) => {
                    hist_push(&mut self.hist, self.t0.elapsed().as_secs_f64(), v.mem_avail_mb, v.cpu);
                    self.live = Some(v);
                }
                Msg::Games(g) => {
                    self.status = format!("Ігри: знайдено {}", g.len());
                    self.games = g;
                    self.games_loaded = true;
                }
            }
        }
        if self.last_poll.elapsed() >= Duration::from_secs(1) {
            self.last_poll = Instant::now();
            if !self.busy_boost {
                let (on, mode) = read_boost_state();
                self.sync_boost(on, mode);
            }
        }
    }
}

// ---------- вигляд ----------

fn setup_style(ctx: &egui::Context) {
    // Segoe UI має кирилицю й виглядає рідним у Windows; якщо немає, лишається шрифт egui.
    static FONTS_SET: AtomicBool = AtomicBool::new(false);
    if FONTS_SET.swap(true, Ordering::Relaxed) {
        // шрифти вже задано: при зміні схеми оновлюємо лише кольори
    } else if let Ok(bytes) = fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("segoe".into(), egui::FontData::from_owned(bytes).into());
        if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            f.insert(0, "segoe".into());
        }
        ctx.set_fonts(fonts);
    }
    let mut s = (*ctx.style()).clone();
    s.visuals.dark_mode = {
        let b = pal().bg;
        (b.r() as u32 + b.g() as u32 + b.b() as u32) / 3 < 128
    };
    s.visuals.panel_fill = c_bg();
    s.visuals.window_fill = c_panel();
    s.visuals.extreme_bg_color = c_panel();
    s.visuals.override_text_color = Some(c_text());
    s.spacing.item_spacing = Vec2::new(8.0, 8.0);
    s.spacing.button_padding = Vec2::new(14.0, 8.0);
    for w in [
        &mut s.visuals.widgets.noninteractive,
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
    ] {
        w.corner_radius = CornerRadius::same(r_btn());
    }
    s.visuals.widgets.inactive.bg_fill = c_panel();
    s.visuals.widgets.inactive.weak_bg_fill = c_panel();
    s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, c_border2());
    s.visuals.widgets.hovered.bg_fill = c_elev();
    s.visuals.widgets.hovered.weak_bg_fill = c_elev();
    s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, c_purple());
    s.visuals.widgets.active.bg_fill = c_elev();
    s.visuals.widgets.active.weak_bg_fill = c_elev();
    s.visuals.selection.bg_fill = c_accent();
    s.visuals.selection.stroke = Stroke::new(1.0_f32, c_on_accent());
    s.visuals.window_shadow = egui::Shadow::NONE;
    s.visuals.popup_shadow = egui::Shadow::NONE;
    ctx.set_style(s);
}

fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(c_on_accent()).strong().size(14.0))
            .fill(c_accent())
            .stroke(Stroke::new(1.0_f32, c_accent()))
            .corner_radius(CornerRadius::same(r_btn())),
    )
}

fn outline(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(13.5))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, c_border2()))
            .corner_radius(CornerRadius::same(r_btn())),
    )
}

fn accent_outline(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(c_accent()).strong().size(14.0))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, c_accent()))
            .corner_radius(CornerRadius::same(r_btn())),
    )
}

fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    card_with(ui, c_border(), Color32::from_black_alpha(60), 12, add)
}

/// Картка з власним кольором рамки й тіні (для акцентних карток).
fn card_with<R>(ui: &mut egui::Ui, stroke: Color32, shadow: Color32, blur: u8, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (stroke, shadow, blur) = if futuristic() {
        let w = glow_wave(ui.ctx());
        (lerp_color(stroke, c_accent(), 0.30 + 0.25 * w), c_accent().gamma_multiply(0.07 + 0.08 * w), 20)
    } else if glassy() {
        (stroke, Color32::from_black_alpha(110), 28)
    } else {
        (stroke, shadow, blur)
    };
    Frame::new()
        .fill(c_panel())
        .stroke(Stroke::new(1.0_f32, stroke))
        .shadow(egui::Shadow { offset: [0, 3], blur, spread: 0, color: shadow })
        .corner_radius(CornerRadius::same(r_card()))
        .inner_margin(Margin::symmetric(if compact() { 14 } else { 22 }, if compact() { 12 } else { 18 }))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Картка зі згортанням: заголовок клікабельний, вміст ховається.
fn section<R>(ui: &mut egui::Ui, tab: Tab, title: &str, open: bool, add: impl FnOnce(&mut egui::Ui) -> R) {
    card(ui, |ui| {
        let id = ui.make_persistent_id(("section", title));
        let state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
        let (_, head_resp, _) = state
            .show_header(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                    draw_icon(ui.painter(), tab, r.center(), c_accent());
                    ui.add(egui::Label::new(RichText::new(title).size(14.0).strong()).sense(egui::Sense::click()))
                })
                .inner
            })
            .body(|ui| add(ui));
        if head_resp.inner.clicked() {
            let mut st = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
            st.toggle(ui);
            st.store(ui.ctx());
        }
        if head_resp.inner.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    });
}

/// «2 зауваження», «5 зауважень».
fn alerts_label(n: usize) -> String {
    let w = if (11..=14).contains(&(n % 100)) || n % 10 == 0 || n % 10 >= 5 { "зауважень" } else { "зауваження" };
    format!("{n} {w}")
}

/// Найважливіший рядок підсумку для згорнутої картки: перший збій, інакше перше попередження, інакше перший.
fn top_verdict(lines: &[(Level, String)]) -> Option<&(Level, String)> {
    lines.iter().find(|l| l.0 == Level::Fail).or_else(|| lines.iter().find(|l| l.0 == Level::Warn)).or_else(|| lines.first())
}

/// Відліки графіка: найближчий до позиції `frac` (0 = найдавніше, 1 = зараз) → (секунд тому, пам'ять МБ, CPU %).
fn hist_at(samples: impl Iterator<Item = (f64, f32, f32)>, t_end: f64, span: f64, frac: f64) -> Option<(f64, f32, f32)> {
    let target = t_end - (1.0 - frac.clamp(0.0, 1.0)) * span;
    samples.min_by(|a, b| (a.0 - target).abs().partial_cmp(&(b.0 - target).abs()).unwrap_or(std::cmp::Ordering::Equal)).map(|(t, m, c)| ((t_end - t).max(0.0), m, c))
}

fn fmt_ago(secs: f64) -> String {
    if secs < 2.0 {
        "зараз".into()
    } else if secs < 90.0 {
        format!("{secs:.0} с тому")
    } else {
        format!("{:.1} хв тому", secs / 60.0)
    }
}

/// Заголовок картки: іконка розділу в акцентному кольорі й назва.
fn head(ui: &mut egui::Ui, tab: Tab, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
        draw_icon(ui.painter(), tab, r.center(), c_accent());
        ui.label(RichText::new(text).size(13.5).strong().color(c_text()));
    });
}

/// Смужка відхилення від нуля: праворуч (зелена) краще, ліворуч (червона) гірше; повна довжина відповідає ±20%.
fn diff_bar(ui: &mut egui::Ui, pct: f64) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(220.0, 10.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(5), c_border());
    let mid = rect.center().x;
    p.line_segment([egui::pos2(mid, rect.top() - 1.0), egui::pos2(mid, rect.bottom() + 1.0)], Stroke::new(1.0_f32, c_faint()));
    let half = rect.width() / 2.0;
    let len = (pct.abs() / 20.0).min(1.0) as f32 * half;
    if pct.abs() >= 0.5 && len > 0.5 {
        let col = if pct.abs() < 3.0 { c_faint() } else if pct > 0.0 { Color32::from_rgb(0x6C, 0xC5, 0x7A) } else { c_red() };
        let r = if pct > 0.0 { egui::Rect::from_min_max(egui::pos2(mid, rect.top()), egui::pos2(mid + len, rect.bottom())) } else { egui::Rect::from_min_max(egui::pos2(mid - len, rect.top()), egui::pos2(mid, rect.bottom())) };
        p.rect_filled(r, CornerRadius::same(5), col);
    }
}

/// Заливка під лінією графіка: від кольору `top` біля лінії до прозорого внизу.
fn area_fill(p: &egui::Painter, pts: &[egui::Pos2], bottom: f32, top: Color32) {
    if pts.len() < 2 {
        return;
    }
    let clear = Color32::from_rgba_unmultiplied(top.r(), top.g(), top.b(), 0);
    let mut mesh = egui::epaint::Mesh::default();
    for q in pts {
        mesh.colored_vertex(*q, top);
        mesh.colored_vertex(egui::pos2(q.x, bottom.max(q.y)), clear);
    }
    for i in 0..pts.len() - 1 {
        let b = (i * 2) as u32;
        mesh.add_triangle(b, b + 1, b + 2);
        mesh.add_triangle(b + 1, b + 3, b + 2);
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Маленька підказка «(?)»: пояснення з'являється при наведенні.
fn help(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new("(?)").size(11.5).color(c_faint())).on_hover_text(text);
}

/// Плитка живого показника.
#[derive(Debug, Clone, PartialEq)]
struct Tile {
    name: &'static str,
    value: String,
    sub: String,
    hot: bool,
    /// Заповнення шкали 0..1 (None: шкали немає).
    frac: Option<f32>,
}

/// Плитки для головної з живих значень: що показати й коли підсвітити червоним.
fn tiles_from_live(v: &LiveVals) -> Vec<Tile> {
    let mut t = Vec::new();
    t.push(Tile {
        name: "Процесор",
        value: format!("{:.0}%", v.cpu),
        sub: v.clock_pct.map(|c| format!("частота {c:.0}% від базової")).unwrap_or_default(),
        hot: v.cpu >= 90.0,
        frac: Some(v.cpu / 100.0),
    });
    t.push(Tile { name: "Відеокарта", value: format!("{:.0}%", v.gpu), sub: String::new(), hot: false, frac: Some(v.gpu / 100.0) });
    t.push(Tile {
        name: "Пам'ять",
        value: format!("{:.1} ГБ", v.mem_avail_mb / 1024.0),
        sub: format!("вільно із {:.1} ГБ", v.mem_total_mb / 1024.0),
        hot: v.mem_total_mb > 0.0 && v.mem_avail_mb < 600.0,
        frac: (v.mem_total_mb > 0.0).then(|| 1.0 - v.mem_avail_mb / v.mem_total_mb),
    });
    t.push(Tile { name: "Диск", value: format!("{:.1} мс", v.disk_ms), sub: "затримка".into(), hot: v.disk_ms > 20.0, frac: Some(v.disk_ms / 30.0) });
    let (value, sub, hot) = match (v.ping_ms, v.loss_pct) {
        (Some(p), loss) => {
            let mut sub = String::new();
            if let Some(j) = v.jitter_ms {
                sub.push_str(&format!("джиттер {j:.0} мс"));
            }
            if let Some(l) = loss {
                if !sub.is_empty() {
                    sub.push_str(", ");
                }
                sub.push_str(&format!("втрати {l:.0}%"));
            }
            (format!("{p:.0} мс"), sub, p >= 100.0 || loss.map_or(false, |l| l >= 5.0))
        }
        (None, Some(l)) if l >= 100.0 => ("немає".to_string(), "відповіді".to_string(), true),
        _ => ("…".to_string(), "вимірюю".to_string(), false),
    };
    t.push(Tile { name: "Мережа", value, sub, hot, frac: v.ping_ms.map(|p| p / 150.0) });
    t
}

fn draw_tile(ui: &mut egui::Ui, t: &Tile, w: f32, spark: Option<&[f32]>) {
    let color = if t.hot { c_red() } else { c_accent() };
    let fr = Frame::new().fill(c_elev()).stroke(Stroke::new(1.0_f32, c_border())).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
        ui.set_width((w - 30.0).max(60.0));
        ui.set_min_height(54.0);
        ui.label(RichText::new(t.name).size(12.0).color(c_muted()));
        ui.label(RichText::new(t.value.as_str()).size(24.0).strong().color(if t.hot { c_red() } else { c_text() }));
        ui.add(egui::Label::new(RichText::new(if t.sub.is_empty() { " " } else { t.sub.as_str() }).size(11.5).color(c_faint())).truncate());
        ui.add_space(3.0);
        let (g, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), egui::Sense::hover());
        ui.painter().rect_filled(g, CornerRadius::same(2), c_border());
        if let Some(f) = t.frac {
            let f = f.clamp(0.0, 1.0);
            if f > 0.0 {
                let fill = egui::Rect::from_min_size(g.min, Vec2::new((g.width() * f).max(3.0), g.height()));
                ui.painter().rect_filled(fill, CornerRadius::same(2), if t.hot { c_red() } else { lerp_color(c_purple(), c_accent(), f) });
            }
        }
    });
    let r = fr.response.rect;
    ui.painter().rect_filled(egui::Rect::from_min_size(r.min + Vec2::new(12.0, 0.0), Vec2::new(r.width() - 24.0, 3.0)), CornerRadius::same(2), color);
    if let Some(sp) = spark.filter(|v| v.len() >= 3) {
        let area = egui::Rect::from_min_max(egui::pos2(r.right() - r.width() * 0.42, r.top() + 24.0), egui::pos2(r.right() - 14.0, r.top() + 52.0));
        let pts = spark_points(sp, area);
        ui.painter().add(egui::Shape::line(pts, Stroke::new(1.6_f32, color)));
    }
}

/// Останні значення 0..1 у точки лінії всередині `area` (рівномірно за x, 0 унизу); не більше 60 останніх точок.
fn spark_points(vals: &[f32], area: egui::Rect) -> Vec<egui::Pos2> {
    let v = if vals.len() > 60 { &vals[vals.len() - 60..] } else { vals };
    let n = v.len().max(2) - 1;
    v.iter().enumerate().map(|(i, x)| egui::pos2(area.left() + area.width() * i as f32 / n as f32, area.bottom() - area.height() * x.clamp(0.0, 1.0))).collect()
}

/// Горизонтальний плавний перехід між кількома кольорами.
fn hgrad(p: &egui::Painter, rect: egui::Rect, stops: &[Color32]) {
    if stops.len() < 2 {
        return;
    }
    let mut mesh = egui::epaint::Mesh::default();
    for (i, c) in stops.iter().enumerate() {
        let x = rect.min.x + rect.width() * i as f32 / (stops.len() - 1) as f32;
        mesh.colored_vertex(egui::pos2(x, rect.min.y), *c);
        mesh.colored_vertex(egui::pos2(x, rect.max.y), *c);
        if i > 0 {
            let b = (i * 2) as u32;
            mesh.add_triangle(b - 2, b - 1, b);
            mesh.add_triangle(b - 1, b + 1, b);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Вертикальний перехід від кольору `top` до `bottom`.
fn vtint(p: &egui::Painter, rect: egui::Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

/// Крапка стану; `pulse` додає кільце, що розходиться (лише коли анімації ввімкнено).
fn dot_pulse(ui: &mut egui::Ui, color: Color32, pulse: bool) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
    ui.painter().circle_filled(r.center(), 5.0, color);
    if pulse && anim_on() {
        let ph = pulse_phase(ui.ctx().input(|i| i.time));
        ui.painter().circle_stroke(r.center(), 5.0 + 7.0 * ph, Stroke::new(1.5_f32, color.gamma_multiply(1.0 - ph)));
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
}

fn dot(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
    ui.painter().circle_filled(r.center(), 5.0, color);
}

fn title(ui: &mut egui::Ui, tab: Tab, text: &str, right: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(if compact() { 22.0 } else { 26.0 }), egui::Sense::hover());
        draw_icon(ui.painter(), tab, r.center(), c_accent());
        ui.label(RichText::new(text).size(if compact() { 20.0 } else { 24.0 }).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(right).size(12.0).color(c_faint()));
        });
    });
    if futuristic() {
        // Тонка лінія під заголовком із світловою смугою, що біжить зліва направо.
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::ZERO, c_border());
        let time = if anim_on() { ui.ctx().input(|i| i.time) } else { 0.5 };
        if anim_on() {
            ui.ctx().request_repaint_after(Duration::from_millis(66));
        }
        let pos = (time.rem_euclid(3.5) / 3.5) as f32;
        let cx = r.left() + r.width() * pos;
        for (half, a) in [(90.0_f32, 0.12_f32), (60.0, 0.25), (34.0, 0.5), (14.0, 1.0)] {
            let seg = egui::Rect::from_min_max(egui::pos2((cx - half).max(r.left()), r.top()), egui::pos2((cx + half).min(r.right()), r.bottom()));
            if seg.width() > 0.0 {
                p.rect_filled(seg, CornerRadius::ZERO, c_accent().gamma_multiply(a));
            }
        }
        ui.add_space(6.0);
    } else {
        ui.add_space(4.0);
    }
}

impl App {
    fn go_tab(&mut self, t: Tab) {
        self.tab = t;
        self.tab_at = Instant::now();
        if t == Tab::Diag {
            self.reload_report();
        }
        if t == Tab::Startup && !self.startup_loaded {
            self.startup_pending_load = true;
        }
        if t == Tab::Clean && !self.clean_scanned {
            self.clean_pending_scan = true;
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let small = compact();
        let ctx = ui.ctx().clone();
        // М'який відблиск акценту вгорі бічної панелі.
        let full = ui.max_rect().expand2(Vec2::new(14.0, 20.0));
        vtint(ui.painter(), egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.min.y + 200.0)), c_accent().gamma_multiply(0.08), Color32::TRANSPARENT);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::hover());
            let r = if small { r.translate(Vec2::new(((ui.available_width() + 8.0) / 2.0).max(0.0), 0.0)) } else { r };
            ui.painter().rect_filled(r, CornerRadius::same(7), c_accent());
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "R", egui::FontId::proportional(15.0), c_on_accent());
            if !small {
                ui.label(RichText::new("Apolon-boost").size(15.0).strong());
            }
        });
        ui.add_space(14.0);
        let items = [
            (Tab::Home, tr("Головна")),
            (Tab::Games, tr("Ігри")),
            (Tab::Diag, tr("Діагностика")),
            (Tab::Analyze, tr("Програми")),
            (Tab::Clean, tr("Очищення")),
            (Tab::System, tr("Система")),
            (Tab::Lab, tr("Експерименти")),
            (Tab::Settings, tr("Налаштування")),
        ];
        for (t, name) in items {
            // Підписи груп: менше «стіни» з вісьмох однакових пунктів.
            let caption = match t {
                Tab::Analyze => Some("Обслуговування"),
                Tab::Lab => Some("Додатково"),
                _ => None,
            };
            if let Some(cap) = caption {
                ui.add_space(8.0);
                if !small {
                    ui.label(RichText::new(tr(cap).to_uppercase()).size(10.5).color(c_faint()));
                    ui.add_space(2.0);
                }
            }
            let active = self.tab == t || (t == Tab::Analyze && self.tab == Tab::Startup);
            let w = ui.available_width();
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 38.0), egui::Sense::click());
            let resp = if small { resp.on_hover_text(name) } else { resp };
            // Плавний перехід: наведення підсвічує фон, активна вкладка заливається й показує смужку.
            let id = egui::Id::new(("nav", name));
            let t_act = ctx.animate_bool_with_time(id.with("a"), active, anim_time(0.18));
            let t_hov = ctx.animate_bool_with_time(id.with("h"), resp.hovered() && !active, anim_time(0.12));
            if t_act > 0.0 || t_hov > 0.0 {
                let hover_bg = lerp_color(c_sidebar(), c_elev(), 0.5);
                let bg = lerp_color(lerp_color(c_sidebar(), hover_bg, t_hov), c_elev(), t_act);
                ui.painter().rect_filled(rect, CornerRadius::same(r_btn()), bg);
            }
            let bar_h = (rect.height() - 18.0) * t_act;
            if bar_h > 0.5 {
                ui.painter().rect_filled(egui::Rect::from_center_size(egui::pos2(rect.left() + 1.5, rect.center().y), Vec2::new(3.0, bar_h)), CornerRadius::same(2), c_accent());
            }
            let icon_at = if small { rect.center() } else { rect.left_center() + Vec2::new(26.0, 0.0) };
            draw_icon(ui.painter(), t, icon_at, lerp_color(c_faint(), c_accent(), t_act));
            if !small {
                ui.painter().text(
                    rect.left_center() + Vec2::new(46.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    name,
                    egui::FontId::proportional(14.0),
                    lerp_color(c_muted(), c_text(), t_act),
                );
            }
            // Значок уваги: червона крапка, якщо є збій чи сповіщення, акцентна, якщо лише попередження.
            let badge = match t {
                Tab::Home if !self.alerts.is_empty() => Some(c_red()),
                Tab::System if self.checks.iter().any(|c| c.level == Level::Fail) => Some(c_red()),
                Tab::System if self.checks.iter().any(|c| c.level == Level::Warn) => Some(c_accent()),
                _ => None,
            };
            if let Some(col) = badge {
                let at = if small { rect.center() + Vec2::new(11.0, -11.0) } else { rect.right_center() - Vec2::new(14.0, 0.0) };
                ui.painter().circle_filled(at, 4.5, c_sidebar());
                ui.painter().circle_filled(at, 3.5, col);
            }
            if resp.clicked() {
                self.go_tab(t);
            }
        }
        let boost_on = self.boost_on;
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            if !small {
                ui.label(RichText::new(format!("{} {}", tr("Версія"), env!("CARGO_PKG_VERSION"))).size(12.0).color(c_faint()));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                if small {
                    ui.add_space(((ui.available_width() - 10.0) / 2.0 - 8.0).max(0.0));
                }
                dot_pulse(ui, if boost_on { c_accent() } else { OFF_DOT }, boost_on);
                if !small {
                    ui.label(RichText::new(if boost_on { tr("BOOST увімкнено") } else { tr("BOOST вимкнено") }).size(12.0).color(c_muted()));
                }
            });
        });
    }

    /// Підказка «Що далі» для Головної.
    fn next_step_card(&self, ui: &mut egui::Ui) {
        let text = next_step(&self.sessions, self.boost_on);
        card(ui, |ui| {
            head(ui, Tab::Home, "Що далі");
            ui.label(RichText::new(text).size(13.0));
        });
    }

    /// Підсумок тижня для Головної.
    fn week_card(&self, ui: &mut egui::Ui) {
        let lines = week_summary(&self.sessions, now_ms());
        if lines.is_empty() {
            return;
        }
        card(ui, |ui| {
            head(ui, Tab::Games, "Підсумок тижня");
            for l in &lines {
                ui.label(RichText::new(l).size(13.0));
            }
        });
    }

    /// Експерименти: ви відмічаєте момент зміни (драйвер, налаштування), а програма порівнює сеанси до й після.
    fn experiments_card(&mut self, ui: &mut egui::Ui) {
        let text = fs::read_to_string(experiments_path()).unwrap_or_default();
        let exps = parse_experiments(&text);
        let game = last_session(&self.sessions).map(|m| m.game.clone());
        let mut add = false;
        card(ui, |ui| {
            head(ui, Tab::Diag, "Експерименти: чи допомогла зміна");
            ui.label(RichText::new("Змінили драйвер, налаштування гри чи Windows? Позначте момент тут, пограйте кілька сеансів (від 2), і програма порівняє «до» та «після» для останньої гри.").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.exp_label).hint_text("Що змінили? Наприклад: новий драйвер").desired_width(260.0));
                if outline(ui, "Позначити момент").clicked() {
                    add = true;
                }
            });
            ui.add_space(4.0);
            if exps.is_empty() {
                ui.label(RichText::new("Експериментів ще немає.").size(12.0).color(c_faint()));
            }
            for (ms, label) in exps.iter().rev().take(5) {
                ui.label(RichText::new(label).strong().size(13.0));
                match game.as_deref().and_then(|g| experiment_verdict(&self.sessions, g, *ms)) {
                    Some(v) => ui.label(RichText::new(v).size(12.5).color(c_muted())),
                    None => ui.label(RichText::new("Немає записів гри.").size(12.5).color(c_faint())),
                };
                ui.add_space(2.0);
            }
        });
        if add {
            let _ = fs::create_dir_all(user_dir());
            let _ = fs::write(experiments_path(), add_experiment_line(&text, now_ms(), &self.exp_label));
            self.exp_label.clear();
            self.say("Момент позначено. Пограйте кілька сеансів, і тут з'явиться порівняння".to_string());
        }
    }

    fn live_tiles(&self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            head(ui, Tab::Diag, "Зараз у системі");
            ui.add_space(4.0);
            let Some(v) = self.live else {
                ui.label(RichText::new("Збираю показники… (оновлюються, поки це вікно активне)").size(13.0).color(c_faint()));
                return;
            };
            let tiles = tiles_from_live(&v);
            let total = if v.mem_total_mb > 0.0 { v.mem_total_mb } else { 8192.0 };
            let cpu_sp: Vec<f32> = self.hist.iter().map(|x| x.2 / 100.0).collect();
            let mem_sp: Vec<f32> = self.hist.iter().map(|x| 1.0 - x.1 / total).collect();
            let gap = 8.0;
            let avail = ui.available_width();
            let cols = (((avail + gap) / (170.0 + gap)).floor() as usize).clamp(2, 5);
            let w = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
            for row in tiles.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for t in row {
                        let spark: Option<&Vec<f32>> = match t.name {
                            "Процесор" => Some(&cpu_sp),
                            "Пам'ять" => Some(&mem_sp),
                            _ => None,
                        };
                        ui.allocate_ui(Vec2::new(w, 98.0), |ui| draw_tile(ui, t, w, spark.map(|v| v.as_slice())));
                    }
                });
            }
            ui.add_space(2.0);
            if let Some(w) = clock_verdict(v.cpu, v.clock_pct) {
                ui.label(RichText::new(w).size(12.0).color(c_red()));
            }
        });
    }

    fn history_graph(&self, ui: &mut egui::Ui) {
        if self.hist.len() < 3 {
            return;
        }
        card(ui, |ui| {
            ui.horizontal(|ui| {
                head(ui, Tab::Diag, "Останні 5 хвилин");
                ui.label(RichText::new("● вільна пам'ять").size(12.0).color(c_accent()));
                ui.label(RichText::new("● процесор").size(12.0).color(c_purple()));
            });
            let total = self.live.map(|l| l.mem_total_mb).filter(|t| *t > 0.0).unwrap_or(8192.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 90.0), egui::Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, CornerRadius::same(6), c_bg());
            // Лінія небезпечної межі пам'яті (800 МБ).
            let y_of = |frac: f32| rect.bottom() - 4.0 - (rect.height() - 8.0) * frac.clamp(0.0, 1.0);
            for (f, label) in [(0.25_f32, 0.25_f32), (0.5, 0.5), (0.75, 0.75)] {
                let y = y_of(f);
                p.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], Stroke::new(1.0_f32, c_border().gamma_multiply(0.6)));
                p.text(egui::pos2(rect.left() + 4.0, y - 1.0), egui::Align2::LEFT_BOTTOM, format!("{:.0} ГБ", total * label / 1024.0), egui::FontId::proportional(9.5), c_faint());
            }
            let danger = y_of(800.0 / total);
            p.line_segment([egui::pos2(rect.left(), danger), egui::pos2(rect.right(), danger)], Stroke::new(1.0_f32, c_red().gamma_multiply(0.5)));
            let t_end = self.hist.back().map(|x| x.0).unwrap_or(0.0);
            let x_of = |t: f64| rect.right() - ((t_end - t) / HIST_SPAN_S) as f32 * rect.width();
            let mem: Vec<egui::Pos2> = self.hist.iter().map(|&(t, m, _)| egui::pos2(x_of(t), y_of(m / total))).collect();
            let cpu: Vec<egui::Pos2> = self.hist.iter().map(|&(t, _, c)| egui::pos2(x_of(t), y_of(c / 100.0))).collect();
            area_fill(&p, &mem, rect.bottom() - 4.0, c_accent().gamma_multiply(0.28));
            p.add(egui::Shape::line(cpu, Stroke::new(1.5_f32, c_purple())));
            p.add(egui::Shape::line(mem, Stroke::new(2.0_f32, c_accent())));
            if let Some(pos) = resp.hover_pos() {
                let frac = ((pos.x - rect.left()) / rect.width()) as f64;
                if let Some((ago, m, c)) = hist_at(self.hist.iter().copied(), t_end, HIST_SPAN_S, frac) {
                    let x = x_of(t_end - ago);
                    p.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(1.0_f32, c_faint()));
                    p.circle_filled(egui::pos2(x, y_of(m / total)), 3.5, c_accent());
                    p.circle_filled(egui::pos2(x, y_of(c / 100.0)), 3.5, c_purple());
                    resp.on_hover_text(format!("{}: вільно {m:.0} МБ, процесор {c:.0}%", fmt_ago(ago)));
                }
            }
            let min = self.hist.iter().map(|x| x.1).fold(f32::MAX, f32::min);
            ui.label(RichText::new(format!("Мінімум вільної пам'яті за цей час: {min:.0} МБ. Червона риска: 800 МБ, нижче неї починаються фризи.")).size(11.5).color(c_faint()));
        });
    }

    fn preflight_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let game = self.last_game.clone();
        let mut close: Option<String> = None;
        let mut ask: Option<String> = None;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                head(ui, Tab::Analyze, "Перед грою");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_enabled_ui(!self.pre_busy, |ui| {
                        if accent_outline(ui, if self.pre_busy { "Перевіряю…" } else { "Перевірити" }).on_hover_text("Читає стан системи й показує, що найбільше займає пам'ять. Нічого не змінює").clicked() {
                            self.start_preflight(ctx);
                        }
                    });
                });
            });
            if self.pre_checks.is_empty() && !self.pre_busy {
                ui.label(RichText::new("Натисніть «Перевірити»: побачите, що займає пам'ять, і чи не заважають оверлеї й налаштування Windows.").size(12.5).color(c_faint()));
            }
            for h in self.pre_hogs.iter().take(6) {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} МБ", h.mb)).size(13.0).strong());
                    ui.label(RichText::new(if h.count > 1 { format!("{} ({} процесів)", h.name, h.count) } else { h.name.clone() }).size(13.0));
                    if hog_closable(&h.name, game.as_deref()) {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if self.pre_confirm.as_deref() == Some(h.name.as_str()) {
                                if accent_outline(ui, "Точно закрити?").clicked() {
                                    close = Some(h.name.clone());
                                }
                            } else if outline(ui, "Закрити").on_hover_text("М'яке закриття: програма сама запитає про незбережене").clicked() {
                                ask = Some(h.name.clone());
                            }
                        });
                    }
                });
            }
            if !self.pre_checks.is_empty() {
                ui.add_space(4.0);
                ui.separator();
            }
            for c in &self.pre_checks {
                let col = match c.level {
                    Level::Ok => Color32::from_rgb(0x6C, 0xC5, 0x7A),
                    Level::Warn => c_accent(),
                    Level::Fail => c_red(),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("●").color(col));
                    ui.label(RichText::new(&c.name).strong().size(13.0));
                    ui.label(RichText::new(&c.detail).size(12.0).color(c_muted()));
                });
            }
        });
        if let Some(n) = ask {
            self.pre_confirm = Some(n);
        }
        if let Some(n) = close {
            self.pre_confirm = None;
            self.close_app(ctx, n);
        }
    }

    fn home(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.home_inner(ui, ctx));
    }

    fn home_inner(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title(ui, Tab::Home, tr("Головна"), "Підготовка до гри, BOOST і підсумок");
        let mut fix: Option<Fix> = None;
        let n_alerts = self.alerts.len();
        let mut toggle_alerts = false;
        if n_alerts >= 2 {
            Frame::new().fill(c_panel()).stroke(Stroke::new(1.0_f32, c_red())).corner_radius(CornerRadius::same(r_btn())).inner_margin(Margin::symmetric(14, 6)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("●").color(c_red()));
                    ui.label(RichText::new(alerts_label(n_alerts)).size(13.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if outline(ui, if self.alerts_open { "Сховати" } else { "Показати" }).clicked() {
                            toggle_alerts = true;
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
        if toggle_alerts {
            self.alerts_open = !self.alerts_open;
        }
        if n_alerts < 2 || self.alerts_open {
            for a in &self.alerts {
                Frame::new().fill(c_panel()).stroke(Stroke::new(1.0_f32, c_red())).corner_radius(CornerRadius::same(r_btn())).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("●").color(c_red()));
                        ui.label(RichText::new(a.text.as_str()).size(13.0));
                        if let Some(f) = a.fix {
                            if outline(ui, "Запустити").on_hover_text("Запустити rustos_hotkey.exe у фоні").clicked() {
                                fix = Some(f);
                            }
                        }
                    });
                });
                ui.add_space(4.0);
            }
        }
        if let Some(Fix::StartHotkey) = fix {
            self.start_hotkey();
        }
        let step: u8 = if self.simple { 1 } else { self.home_step.unwrap_or(if self.boost_on { 1 } else { 0 }) };
        if !self.simple {
            let mut pick: Option<u8> = None;
            card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, (name, hint)) in [("Перед грою", "перевірка й підготовка"), ("Гра", "BOOST і режим"), ("Після", "підсумок і поради")].into_iter().enumerate() {
                        let sel = step == i as u8;
                        // Вибраний крок: суцільна заливка акцентом і контрастний текст (раніше текст зливався із заливкою).
                        let label = RichText::new(format!("{}  {}", i + 1, name)).size(15.0).strong().color(if sel { c_on_accent() } else { c_muted() });
                        let btn = egui::Button::new(label).fill(if sel { c_accent() } else { Color32::TRANSPARENT }).stroke(Stroke::new(1.0_f32, if sel { c_accent() } else { c_border() })).corner_radius(CornerRadius::same(r_btn()));
                        if ui.add(btn).on_hover_text(hint).clicked() {
                            pick = Some(i as u8);
                        }
                        ui.add_space(6.0);
                    }
                });
            });
            if pick.is_some() {
                self.home_step = pick;
            }
            ui.add_space(6.0);
        }
        ui.horizontal(|ui| {
            if outline(ui, if self.simple { tr("Показати все") } else { tr("Простий вигляд") }).on_hover_text("Простий вигляд: лише кнопка BOOST і порада після гри. Решту (показники, графік, перевірку) можна повернути.").clicked() {
                self.simple = !self.simple;
                self.save_ui_cfg();
            }
        });
        ui.add_space(4.0);
        if step == 1 {
        let (hero_stroke, hero_shadow, hero_blur) = if self.boost_on { (c_accent(), c_accent().gamma_multiply(0.35), 24) } else { (c_border(), Color32::from_black_alpha(60), 12) };
        card_with(ui, hero_stroke, hero_shadow, hero_blur, |ui| {
            ui.vertical_centered(|ui| {
                let sub = if self.boost_on { format!("режим «{}»", if is_ultra_mode(&self.boost_mode_seen) { "Ультра" } else if is_max_mode(&self.boost_mode_seen) { "Максимум" } else { "З чатом" }) } else { "готовий до гри".to_string() };
                let can = !self.busy_boost && (self.boost_on || !self.observe);
                let r = ring::boost_ring(ui, self.boost_on, if self.boost_on { "BOOST активний" } else { "BOOST вимкнено" }, &sub, 210.0);
                if r.clicked() && can {
                    if self.boost_on {
                        self.boost_off(ctx);
                    } else {
                        let g = self.last_game.clone();
                        self.boost_on(ctx, g);
                    }
                }
            });
            ui.label(
                RichText::new(if self.boost_on {
                    tr("Фонові програми притримано, зайву пам'ять звільнено. Вимкніть BOOST, і все повернеться як було.")
                } else {
                    tr("Запустіть гру, потім натисніть кнопку. Нічого не чіпаємо без вашого натискання.")
                })
                .size(13.0)
                .color(c_muted()),
            );
            ui.add_space(10.0);
            ui.add_enabled_ui(!self.busy_boost && (self.boost_on || !self.observe), |ui| {
                if self.boost_on {
                    if hero_button(ui, tr("Вимкнути BOOST"), false).on_hover_text("Повернути пріоритети, служби й схему живлення, як було").clicked() {
                        self.boost_off(ctx);
                    }
                } else if hero_button(ui, tr("Прискорити для гри"), true).on_hover_text("Притримати фонові програми й звільнити пам'ять. Усе повертається кнопкою «Вимкнути»").clicked() {
                    let g = self.last_game.clone();
                    self.boost_on(ctx, g);
                }
            });
            if self.observe && !self.boost_on {
                ui.label(RichText::new("Режим спостереження: BOOST у Центрі вимкнено. Сеанси записуються, поради працюють. Змінити: Налаштування → Режим спостереження.").size(12.0).color(c_faint()));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Режим")).size(13.0).color(c_muted()));
                ui.add_enabled_ui(!self.boost_on, |ui| {
                    if ui.selectable_label(!self.mode_max, tr("З чатом")).on_hover_text("Браузер притримується, Discord лише трохи (нижче звичайного, голос не страждає), музика не чіпається").clicked() {
                        self.mode_max = false;
                        self.mode_ultra = false;
                    }
                    if ui.selectable_label(self.mode_max && !self.mode_ultra, tr("Максимум")).on_hover_text("Притримується все зайве, пам'ять стискається, гра отримує вищий пріоритет").clicked() {
                        self.mode_max = true;
                        self.mode_ultra = false;
                    }
                    if ui.selectable_label(self.mode_ultra, "Ультра (експеримент)").on_hover_text("Без стискання пам'яті; більше служб зупиняється; фон на мінімальний пріоритет; гра трохи вище звичайного; Windows не обрізатиме пам'ять гри нижче 3 ГБ (не більше 45% RAM); процесор без глибокого сну на час BOOST (усе повертається вимкненням). Закриття програм лише зі списку ultra.close у boost.cfg. Профіль гри режим не перекриває").clicked() {
                        self.mode_max = true;
                        self.mode_ultra = true;
                    }
                });
                ui.label(
                    RichText::new(if self.boost_on {
                        format!("діє режим «{}»", if is_ultra_mode(&self.boost_mode_seen) { "Ультра" } else if is_max_mode(&self.boost_mode_seen) { "Максимум" } else { "З чатом" })
                    } else if self.mode_ultra {
                        "Експеримент: без стискання пам'яті, більше служб зупинено".to_string()
                    } else if self.mode_max {
                        "Усе зайве притримано".to_string()
                    } else {
                        "Месенджери й музика працюють".to_string()
                    })
                    .size(12.0)
                    .color(c_faint()),
                );
            });
            if let Some(g) = &self.last_game {
                ui.add_space(6.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Остання гра з Центру:").size(13.0).color(c_muted()));
                    ui.label(RichText::new(g.as_str()).size(13.0).strong());
                });
            }
        });
        ui.add_space(8.0);
        }
        if !self.simple && step == 1 {
            let mut hud = false;
            ui.horizontal(|ui| {
                if outline(ui, "Відкрити HUD-панель").on_hover_text("Вузьке вікно «завжди зверху» поруч із грою: пам'ять, процесор, GPU, пінг, режим і BOOST.").clicked() {
                    hud = true;
                }
            });
            if hud {
                self.open_hud();
            }
            ui.add_space(6.0);
            self.live_tiles(ui);
            ui.add_space(8.0);
            self.history_graph(ui);
            ui.add_space(8.0);
        }
        if !self.simple && step == 0 {
            self.preflight_card(ui, ctx);
            ui.add_space(8.0);
            self.post_session_card(ui);
            self.next_step_card(ui);
            ui.add_space(8.0);
            self.setup_wiz_entry(ui);
            ui.add_space(8.0);
            let mut to_lab = false;
            card(ui, |ui| {
                head(ui, Tab::Lab, "Додатково перед грою");
                ui.label(RichText::new("Прогрів файлів гри, Ультра-режим та інші експерименти зібрані окремо. Вмикайте по одному й порівнюйте сеанси.").size(12.5).color(c_muted()));
                if outline(ui, "Відкрити «Експерименти»").clicked() {
                    to_lab = true;
                }
            });
            if to_lab {
                self.go_tab(Tab::Lab);
            }
            ui.add_space(8.0);
        }
        let last = last_session(&self.sessions).cloned();
        let cfg_path = user_dir().join("boost.cfg");
        let cfg_text = fs::read_to_string(&cfg_path).unwrap_or_default();
        let game_profile: Option<GameProfile> = last.as_ref().and_then(|m| parse_game_profiles(&cfg_text).into_iter().find(|p| canon_game(&p.game) == canon_game(&m.game)));
        let advice: Vec<Advice> = last.as_ref().map(|m| advise_game(&self.sessions, &m.game, game_profile.as_ref().map(|p| p.mode.as_str()))).unwrap_or_default();
        let mut apply_mode: Option<&'static str> = None;
        if step == 2 || self.simple {
        card(ui, |ui| {
            match &last {
                Some(m) => {
                    let name = if m.game.is_empty() { "Остання гра".to_string() } else { m.game.clone() };
                    head(ui, Tab::Games, "Підсумок останньої гри");
                    ui.label(RichText::new(name).size(16.0).strong());
                    ui.label(RichText::new(session_caption(m)).size(12.0).color(c_faint()));
                    ui.add_space(4.0);
                    let all_lines = verdict_lines(m);
                    let shown: Vec<&(Level, String)> = if self.last_open { all_lines.iter().collect() } else { top_verdict(&all_lines).into_iter().collect() };
                    for (lv, text) in shown.into_iter().cloned() {
                        let col = match lv {
                            Level::Ok => Color32::from_rgb(0x6C, 0xC5, 0x7A),
                            Level::Warn => c_accent(),
                            Level::Fail => c_red(),
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("●").color(col));
                            ui.label(RichText::new(text).size(13.0));
                        });
                    }
                }
                None => {
                    ui.label(RichText::new("Остання діагностика").size(12.0).color(c_muted()));
                    ui.label(RichText::new(summarize_report(&self.report_text)).size(14.0));
                }
            }
            if let Some(note) = last.as_ref().and_then(pressure_note) {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("●").color(c_red()));
                    ui.label(RichText::new(note).size(13.0));
                });
            }
            if last.is_some() {
                ui.add_space(6.0);
                ui.label(RichText::new("Порада після гри (тестова)").size(12.0).strong().color(c_accent()));
                for ad in &advice {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("→").color(c_accent()));
                        ui.label(RichText::new(&ad.text).size(13.0));
                    });
                    if let Some(mode) = ad.set_mode {
                        if ui.add_enabled(!self.observe, egui::Button::new(format!("Застосувати: режим «{}» для цієї гри", mode_title(mode)))).on_disabled_hover_text("Режим спостереження: зміни вимкнено").on_hover_text("Змінює лише режим у профілі гри (boost.cfg). Копія файлу збережена як boost.cfg.bak; повернути можна в розділі «Усе як було».").clicked() {
                            apply_mode = Some(mode);
                        }
                    }
                }
                ui.label(RichText::new("Поради лише підказки: налаштування самих ігор не змінюються, нічого не застосовується без вашого натискання.").size(11.0).color(c_faint()));
            }
            if let Some(m) = last.as_ref().filter(|_| self.last_open) {
                let tr = trend_series(&self.sessions, &m.game, 8);
                if tr.len() >= 3 {
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("Динаміка гри за {} останніх сеансів (від старих до нових)", tr.len())).size(11.5).color(c_muted()));
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(360.0), 44.0), egui::Sense::hover());
                    let p = ui.painter_at(rect);
                    let max_mem = tr.iter().map(|x| x.0).fold(1.0_f32, f32::max);
                    let slot = rect.width() / tr.len() as f32;
                    for (i, (mem, fr)) in tr.iter().enumerate() {
                        let x = rect.left() + slot * i as f32;
                        let h = (rect.height() - 4.0) * (mem / max_mem).clamp(0.02, 1.0);
                        let col = match fr {
                            None => c_muted(),
                            Some(f) if *f > 60.0 => c_red(),
                            Some(f) if *f > 15.0 => c_accent(),
                            Some(_) => c_purple(),
                        };
                        p.rect_filled(egui::Rect::from_min_max(egui::pos2(x + 3.0, rect.bottom() - h), egui::pos2(x + slot - 3.0, rect.bottom())), CornerRadius::same(3), col);
                    }
                    ui.label(RichText::new("Висота стовпця: мінімум вільної пам'яті. Колір: фризи (фіолетовий мало, рожевий помірно, червоний багато, сірий не виміряно).").size(11.0).color(c_faint()));
                }
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if last.is_some() && outline(ui, if self.last_open { "Згорнути" } else { "Деталі" }).clicked() {
                    self.last_open = !self.last_open;
                }
                if outline(ui, "Відкрити звіт").on_hover_text("Повний звіт останнього запису діагностики").clicked() {
                    self.go_tab(Tab::Diag);
                }
            });
        });
        ui.add_space(8.0);
        }
        if !self.simple && step == 2 {
            self.effect_card(ui);
            ui.add_space(6.0);
            self.modes_card(ui);
            ui.add_space(8.0);
            self.week_card(ui);
            ui.add_space(8.0);
        }
        if let (Some(mode), Some(p)) = (apply_mode, game_profile.as_ref()) {
            let _ = fs::copy(&cfg_path, cfg_path.with_extension("cfg.bak"));
            let new = cfg_set_game_profile(&cfg_text, &p.game, mode, &p.prio, p.core0, p.purge, p.io);
            match fs::write(&cfg_path, new) {
                Ok(()) => self.say(format!("Профіль {}: режим «{}» збережено. Копія: boost.cfg.bak", p.game, mode_title(mode))),
                Err(e) => self.say(format!("Не вдалося записати boost.cfg: {e}")),
            }
        }
    }

    fn games_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title(ui, Tab::Games, tr("Ігри"), &format!("Знайдено: {}", self.games.len()));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("Пошук гри").desired_width(ui.available_width() - 250.0));
            if outline(ui, "Оновити список").clicked() {
                self.load_games(true, ctx);
            }
        });
        ui.add_space(4.0);
        let f = self.filter.to_lowercase();
        let rows: Vec<GameRow> = self.games.iter().filter(|g| f.is_empty() || g.name.to_lowercase().contains(&f)).cloned().collect();
        if !rows.iter().any(|g| g.name == self.sel_game) {
            self.sel_game = rows.first().map(|g| g.name.clone()).unwrap_or_default();
        }
        egui::ScrollArea::vertical().id_salt("games_page").auto_shrink([false, false]).show(ui, |ui| {
            if rows.is_empty() {
                ui.label(
                    RichText::new(if self.games_loaded {
                        "Ігор не знайдено. Натисніть «Оновити список» або додайте теку: rustos_games scan --custom-dir D:\\Games"
                    } else {
                        "Читаю список…"
                    })
                    .color(c_muted()),
                );
            }
            let mut art_budget = 4u32;
            let mut pick: Option<String> = None;
            ui.horizontal_wrapped(|ui| {
                for g in &rows {
                    let art = self.art_for(ctx, g, &mut art_budget);
                    let on = g.name == self.sel_game;
                    let resp = Frame::new()
                        .fill(c_panel())
                        .stroke(Stroke::new(if on { 2.0_f32 } else { 1.0_f32 }, if on { c_accent() } else { c_border() }))
                        .corner_radius(CornerRadius::same(r_card()))
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width(170.0);
                            // Рамка стоїть у горизонтальному рядку, тому вміст плитки явно вертикальний.
                            ui.vertical(|ui| {
                                game_thumb(ui, &g.name, art.as_ref(), Vec2::new(170.0, 80.0));
                                ui.label(RichText::new(&g.name).size(13.0).strong());
                                ui.label(RichText::new(source_label(&g.source)).size(11.5).color(c_faint()));
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.clicked() {
                        pick = Some(g.name.clone());
                    }
                }
            });
            if let Some(n) = pick {
                self.sel_game = n;
            }
            ui.add_space(8.0);
            if let Some(g) = rows.iter().find(|g| g.name == self.sel_game).cloned() {
                let key = canon_game(&g.name);
                let last = last_session(&self.sessions).filter(|m| canon_game(&m.game) == key).cloned();
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&g.name).size(18.0).strong());
                            let line = match &last {
                                Some(m) => match pressure_note(m) {
                                    Some(n) => format!("Останній сеанс: {n}"),
                                    None => "Останній сеанс: проблем не знайдено".to_string(),
                                },
                                None => "Записів сеансів ще немає: увімкніть діагностику й зіграйте".to_string(),
                            };
                            ui.label(RichText::new(line).size(12.5).color(if last.as_ref().and_then(pressure_note).is_some() { c_red() } else { c_muted() }));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary(ui, "Запустити з BOOST").clicked() {
                                self.launch_game(ctx, &g, true);
                            }
                            if outline(ui, "Запустити").clicked() {
                                self.launch_game(ctx, &g, false);
                            }
                        });
                    });
                });
                ui.add_space(4.0);
                ui.label(RichText::new("«Запустити з BOOST» вмикає BOOST через 10 с після старту гри; вимикається кнопкою на «Головній». Прогрів, Defender та повноекранний режим: вкладка «Експерименти».").size(12.0).color(c_faint()));
            }
            ui.add_space(8.0);
            self.game_profiles_section(ui, ctx);
        });
    }

    fn diag_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title(ui, Tab::Diag, tr("Діагностика"), "F9: позначка · F10: зупинити");
        // Уся сторінка прокручується: карток і секцій більше, ніж вміщується у вікно.
        egui::ScrollArea::vertical().id_salt("diag_page").auto_shrink([false, false]).show(ui, |ui| self.diag_inner(ui, ctx));
    }

    fn diag_inner(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let running = self.diag_running();
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(if running { "Запис іде" } else { "Запис не йде" }).size(16.0).strong());
                    ui.add_sized(
                        [420.0, 0.0],
                        egui::Label::new(
                            RichText::new("Почніть запис і грайте. Коли станеться фриз, натисніть F9. Зупиніть запис клавішею F10, і ми покажемо, що саме гальмувало.")
                                .size(13.0)
                                .color(c_muted()),
                        )
                        .wrap(),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if running {
                        ui.label(RichText::new("відкрито вікно запису").size(12.0).color(c_faint()));
                    } else if primary(ui, "Почати запис").clicked() {
                        self.start_diag();
                    }
                });
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (i, n) in ["Звіт", "Порівняння", "Тест ПК"].iter().enumerate() {
                if ui.selectable_label(self.diag_sub == i as u8, *n).clicked() {
                    self.diag_sub = i as u8;
                }
            }
        });
        ui.add_space(4.0);
        match self.diag_sub {
            1 => {
                self.sessions_card(ui);
            }
            2 => self.bench_section(ui, ctx),
            _ => {
                self.verdict_card(ui);
                ui.horizontal(|ui| {
                    let head = match &self.report_path {
                        Some(p) => format!("Звіт: {}", p.parent().and_then(|d| d.file_name()).and_then(|n| n.to_str()).unwrap_or("")),
                        None => "Звітів ще немає".to_string(),
                    };
                    ui.label(RichText::new(head).size(12.0).color(c_muted()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if outline(ui, "Оновити").clicked() {
                            self.reload_report();
                        }
                        if self.report_path.is_some() && outline(ui, "Відкрити теку").clicked() {
                            if let Some(d) = self.report_path.as_ref().and_then(|p| p.parent()) {
                                let _ = Command::new("explorer.exe").arg(d).spawn();
                            }
                        }
                    });
                });
                Frame::new().fill(c_panel()).stroke(Stroke::new(1.0_f32, c_border())).corner_radius(CornerRadius::same(r_card())).inner_margin(Margin::same(if compact() { 10 } else { 14 })).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical().id_salt("diag_report").max_height(520.0).auto_shrink([false, true]).show(ui, |ui| {
                        if self.report_text.is_empty() {
                            ui.label(RichText::new("Тут з'явиться звіт після першого запису.").color(c_faint()));
                        } else {
                            ui.label(RichText::new(self.report_text.as_str()).monospace().size(12.5));
                        }
                    });
                });
                ui.add_space(6.0);
                self.events_section(ui, ctx);
            }
        }
    }

    /// Порівняння сеансів «з BOOST / без» по іграх.
    /// Головна: чи допомагає BOOST за вашими власними записами.
    fn effect_card(&self, ui: &mut egui::Ui) {
        let rows: Vec<(String, BoostEffect, String, String)> = compare_by_game(&self.sessions)
            .into_iter()
            .filter_map(|(g, on, off)| {
                let (a, b) = (on?, off?);
                Some((g, boost_effect(&a, &b), format!("з BOOST ({}): {}", a.n, agg_line(&a)), format!("без BOOST ({}): {}", b.n, agg_line(&b))))
            })
            .take(3)
            .collect();
        card(ui, |ui| {
            head(ui, Tab::Startup, "Чи допомагає BOOST");
            if rows.is_empty() {
                ui.label(RichText::new("Потрібні записи діагностики від двох хвилин з BOOST і без нього для однієї гри. Запишіть по кілька ігор кожним способом, і тут з'явиться висновок.").size(12.5).color(c_faint()));
                return;
            }
            for (game, e, on_line, off_line) in &rows {
                ui.add_space(4.0);
                let (label, col) = match (e.kind, e.firm) {
                    (EffectKind::Helps, true) => ("допомагає", c_accent()),
                    (EffectKind::Helps, false) => ("схоже, допомагає", c_accent()),
                    (EffectKind::Hurts, true) => ("гірше", c_red()),
                    (EffectKind::Hurts, false) => ("схоже, гірше", c_red()),
                    (EffectKind::Neutral, _) => ("різниці не видно", c_muted()),
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(game).size(14.0).strong());
                    ui.label(RichText::new(format!("· {label}")).size(13.0).color(col));
                });
                ui.label(RichText::new(&e.text).size(12.5));
                ui.label(RichText::new(on_line).size(11.5).color(c_faint()));
                ui.label(RichText::new(off_line).size(11.5).color(c_faint()));
            }
        });
    }

    /// Порівняння режимів для останньої гри: без BOOST, «З чатом», «Максимум», «Ультра».
    fn modes_card(&self, ui: &mut egui::Ui) {
        let Some(last) = self.sessions.iter().max_by_key(|r| r.start_ms) else { return };
        let table = mode_table(&self.sessions, &last.game);
        card(ui, |ui| {
            head(ui, Tab::Diag, "Режими для останньої гри");
            ui.label(RichText::new(format!("{} · лише сеанси від двох хвилин. Для висновку потрібно хоча б по 3 сеанси на режим.", last.game)).size(11.5).color(c_faint()));
            if table.is_empty() {
                ui.label(RichText::new("Поки немає сеансів від двох хвилин.").size(12.5).color(c_faint()));
                return;
            }
            for (name, a) in &table {
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{name} ({})", a.n)).size(13.0).strong());
                    ui.label(RichText::new(agg_line(a)).size(12.0).color(c_muted()));
                });
            }
            ui.add_space(6.0);
            ui.label(RichText::new(self.pick_mode_line(&last.game)).size(13.0).strong());
        });
    }

    fn sessions_card(&self, ui: &mut egui::Ui) {
        let cmp = compare_by_game(&self.sessions);
        ui.add_space(6.0);
        card(ui, |ui| {
            ui.label(RichText::new("З BOOST і без нього").size(13.0).color(c_muted()));
            if cmp.is_empty() {
                ui.label(RichText::new("Порівняння з'явиться, коли буде хоча б по одному записі від двох хвилин з увімкненим і вимкненим BOOST (запис має бути зроблений новою версією).").size(12.5).color(c_faint()));
                return;
            }
            for (game, on, off) in cmp.iter().take(3) {
                ui.add_space(4.0);
                ui.label(RichText::new(game).size(14.0).strong());
                match on {
                    Some(a) => ui.label(RichText::new(format!("З BOOST ({}): {}", a.n, agg_line(a))).size(12.5)),
                    None => ui.label(RichText::new("З BOOST: записів ще немає").size(12.5).color(c_faint())),
                };
                match off {
                    Some(a) => ui.label(RichText::new(format!("Без BOOST ({}): {}", a.n, agg_line(a))).size(12.5)),
                    None => ui.label(RichText::new("Без BOOST: записів ще немає").size(12.5).color(c_faint())),
                };
                if let (Some(a), Some(b)) = (on, off) {
                    let fz = if a.freezes_known && b.freezes_known { format!(", фризів {:+.1} за 10 хв", a.freezes_per_10min - b.freezes_per_10min) } else { ", фризи не порівняти (немає кадрів)".to_string() };
                    ui.label(
                        RichText::new(format!("Різниця: пам'яті {:+.0} МБ (мін){fz}", a.mem_min - b.mem_min))
                        .size(12.5)
                        .color(c_accent()),
                    );
                    if a.n < 3 || b.n < 3 {
                        ui.label(RichText::new("Записів ще мало (менше трьох з кожного боку): це підказка, а не доказ. Порівнюйте однакову гру й схожі умови.").size(11.5).color(c_faint()));
                    }
                }
            }
        });
        let variants = compare_variants(&self.sessions);
        if !variants.is_empty() {
            ui.add_space(6.0);
            card(ui, |ui| {
                ui.label(RichText::new("Який варіант BOOST кращий").size(13.0).color(c_muted()));
                ui.label(RichText::new("Однакова гра, різні налаштування BOOST (наприклад, пріоритет гри в профілі). Дивіться на FPS, 1% low і мінімум пам'яті.").size(11.5).color(c_faint()));
                for (game, rows) in variants.iter().take(3) {
                    ui.add_space(4.0);
                    ui.label(RichText::new(game).size(14.0).strong());
                    for (k, a) in rows {
                        ui.label(RichText::new(format!("{k} · записів {}{}: {}", a.n, if a.n < 2 { " (мало даних)" } else { "" }, agg_line(a))).size(12.0));
                    }
                    if let Some(t) = variant_advice(rows) {
                        ui.label(RichText::new(t).size(12.0).color(c_accent()));
                    }
                }
            });
        }
    }

    fn startup_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.apps_switch(ui);
        title(ui, Tab::Startup, tr("Програми"), "Програми, що стартують разом із Windows");
        if self.startup_pending_load {
            self.startup_pending_load = false;
            self.load_startup(ctx);
        }
        // `+ 0.0` прибирає від'ємний нуль, який дає сума порожнього списку.
        let running_mb: f32 = self.startup.iter().filter(|r| r.enabled).filter_map(|r| r.mem_mb).sum::<f32>() + 0.0;
        ui.horizontal(|ui| {
            if outline(ui, "Оновити").clicked() {
                self.load_startup(ctx);
            }
            ui.label(RichText::new(format!("Запущено з автозапуску зараз: {running_mb:.0} МБ")).size(13.0).color(c_muted()));
        });
        ui.label(
            RichText::new("Вимкнення нічого не видаляє: це та сама позначка, що у Диспетчері завдань. Увімкнути знову можна тут. Дії над записами «усієї системи» потребують запуску Центру від імені адміністратора.")
                .size(11.5)
                .color(c_faint()),
        );
        ui.add_space(4.0);
        let mut toggle: Option<(String, bool)> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if self.startup.is_empty() {
                ui.label(RichText::new(if self.startup_loaded { "Записів автозапуску не знайдено." } else { "Читаю…" }).color(c_muted()));
            }
            for r in &self.startup {
                Frame::new().fill(c_panel()).stroke(Stroke::new(1.0_f32, c_border())).corner_radius(CornerRadius::same(r_card())).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let mut on = r.enabled;
                        if ui.checkbox(&mut on, "").changed() {
                            toggle = Some((r.id.clone(), on));
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&r.name).size(14.0).strong());
                            if !r.note.is_empty() {
                                let col = if r.hint == "suggest" { c_accent() } else { c_muted() };
                                ui.label(RichText::new(&r.note).size(12.0).color(col));
                            }
                            ui.label(RichText::new(&r.command).size(11.0).color(c_faint()));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let m = r.mem_mb.map(|m| format!("{m:.0} МБ")).unwrap_or_else(|| "не запущено".into());
                            ui.label(RichText::new(m).size(13.0).color(c_muted()));
                        });
                    });
                });
            }
            ui.add_space(8.0);
            self.rules_section(ui, ctx);
        });
        if let Some((id, on)) = toggle {
            self.toggle_startup(ctx, id, on);
        }
    }

    fn analyze_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.apps_switch(ui);
        title(ui, Tab::Analyze, tr("Програми"), "Нічого не змінює: лише показує, що BOOST може зробити");
        ui.horizontal(|ui| {
            ui.add_enabled_ui(!self.advice_busy, |ui| {
                if primary(ui, if self.advice_busy { "Аналізую…" } else { "Проаналізувати (6 с)" }).clicked() {
                    self.run_analysis(ctx);
                }
            });
            ui.label(RichText::new(format!("Режим: {}", if self.mode_ultra { "Ультра" } else if self.mode_max { "Максимум" } else { "З чатом" })).size(12.5).color(c_muted()));
        });
        ui.add_space(6.0);
        if !self.advice_done {
            ui.label(RichText::new("Запустіть гру або залиште звичайні програми відкритими, потім натисніть «Проаналізувати».").color(c_muted()));
            return;
        }
        let auto_mb: f32 = self.advice.iter().filter(|r| r.kind == "trim" || r.kind == "throttle").map(|r| r.ws_mb).sum::<f32>() + 0.0;
        let n_auto = self.advice.iter().filter(|r| r.kind == "trim" || r.kind == "throttle").count();
        let n_close = self.advice.iter().filter(|r| r.kind == "close").count();
        card(ui, |ui| {
            ui.label(RichText::new(format!("BOOST сам стисне або притримає програм: {n_auto}, до {auto_mb:.0} МБ пам'яті (верхня оцінка)")).size(14.0));
            ui.label(RichText::new(format!("Можна закрити за вашим рішенням: {n_close}")).size(13.0).color(c_muted()));
        });
        ui.add_space(6.0);
        let mut add_clicked = false;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if n_close > 0 {
                ui.label(RichText::new("Можна закрити (позначте, що не потрібно під час гри)").size(13.0).color(c_accent()));
                for r in self.advice.iter_mut().filter(|r| r.kind == "close") {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut r.checked, "");
                        ui.label(RichText::new(&r.name).size(14.0).strong());
                        ui.label(RichText::new(format!("{:.0} МБ · {}", r.ws_mb, r.reason)).size(12.0).color(c_faint()));
                    });
                }
                ui.add_space(4.0);
                if accent_outline(ui, "Додати вибране до закриття BOOST").clicked() {
                    add_clicked = true;
                }
                ui.label(RichText::new("BOOST закриває їх м'яко (як хрестиком) при вмиканні. Збережені дані програма сама попросить зберегти.").size(11.5).color(c_faint()));
                ui.add_space(10.0);
            }
            for (kind, heading) in [("throttle", "BOOST притримає й стисне"), ("trim", "BOOST стисне пам'ять"), ("keep", "Не чіпаю")] {
                let list: Vec<&AdviceRow> = self.advice.iter().filter(|r| r.kind == kind).collect();
                if list.is_empty() {
                    continue;
                }
                ui.label(RichText::new(heading).size(13.0).color(c_muted()));
                for r in list {
                    let cnt = if r.count > 1 { format!(" ×{}", r.count) } else { String::new() };
                    ui.label(RichText::new(format!("{}{cnt}  {:.0} МБ  CPU {:.1}%  ·  {}", r.name, r.ws_mb, r.cpu, r.reason)).size(12.5));
                }
                ui.add_space(8.0);
            }
        });
        if add_clicked {
            self.add_selected_to_close();
        }
    }

    fn clean_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title(ui, Tab::Clean, tr("Очищення"), "Спершу перегляд, видалення лише після підтвердження");
        if self.clean_pending_scan {
            self.clean_pending_scan = false;
            self.scan_clean(ctx);
        }
        let selected: u64 = self.clean_rows.iter().filter(|r| r.checked).map(|r| r.bytes).sum();
        egui::TopBottomPanel::bottom("clean_bar")
            .frame(Frame::new().fill(c_elev()).stroke(Stroke::new(1.0_f32, c_accent())).corner_radius(CornerRadius::same(r_card())).inner_margin(Margin::symmetric(16, 10)))
            .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                if outline(ui, "Перерахувати").clicked() {
                    self.scan_clean(ctx);
                }
                ui.label(RichText::new(format!("Звільниться {}", fmt_bytes(selected))).size(15.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.clean_confirm {
                        if primary(ui, &format!("Підтвердити видалення ({})", fmt_bytes(selected))).clicked() {
                            self.do_clean(ctx);
                        }
                        if outline(ui, "Скасувати").clicked() {
                            self.clean_confirm = false;
                        }
                    } else if accent_outline(ui, "Очистити вибране").clicked() {
                        if selected == 0 {
                            self.say("Очищення: нічого не вибрано або немає що видаляти");
                        } else {
                            self.clean_confirm = true;
                        }
                    }
                });
            });
            if self.clean_confirm {
                let list: Vec<String> = self.clean_rows.iter().filter(|r| r.checked).map(|r| format!("{} — {}", r.title, fmt_bytes(r.bytes))).collect();
                ui.label(RichText::new(format!("Буде видалено: {}.", list.join("; "))).size(12.5));
                ui.label(RichText::new("Видалені файли не можна повернути (у кошик вони не потрапляють). Натисніть «Підтвердити», щоб продовжити.").size(12.5).color(c_red()));
            }
            });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if self.clean_rows.is_empty() {
                ui.label(RichText::new(if self.clean_scanned { "Категорій не знайдено." } else { "Рахую…" }).color(c_muted()));
            }
            if !self.clean_rows.is_empty() {
                let total: u64 = self.clean_rows.iter().map(|r| r.bytes).sum();
                let frac = if total > 0 { selected as f32 / total as f32 } else { 0.0 };
                let cats = self.clean_rows.len();
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ring::gauge(ui, frac, &fmt_bytes(selected), "можна звільнити", 150.0);
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.add_space(18.0);
                            ui.label(RichText::new(if selected > 0 { "Система готова до очищення" } else { "Нічого не вибрано" }).size(18.0).strong());
                            ui.label(RichText::new(format!("Знайдено {cats} категорій · усього {} · вибрано {}", fmt_bytes(total), fmt_bytes(selected))).size(12.5).color(c_muted()));
                            ui.label(RichText::new("Спершу огляд: видалення лише після підтвердження внизу.").size(12.0).color(c_faint()));
                        });
                    });
                });
                ui.add_space(6.0);
            }
            for r in self.clean_rows.iter_mut() {
                Frame::new()
                    .fill(c_panel())
                    .stroke(Stroke::new(1.0_f32, if r.checked { c_accent() } else { c_border() }))
                    .corner_radius(CornerRadius::same(r_card()))
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut r.checked, "");
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&r.title).size(14.0).strong());
                                let note = clean_note(&r.id);
                                let skipped = if r.skipped > 0 { format!(" · пропущено (зайняті або свіжі): {}", r.skipped) } else { String::new() };
                                ui.label(RichText::new(format!("{} файлів{skipped}", r.files)).size(12.0).color(c_faint()));
                                if !note.is_empty() {
                                    ui.label(RichText::new(note).size(12.0).color(if r.id == "shaders" { c_red() } else { c_muted() }));
                                }
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(fmt_bytes(r.bytes)).size(15.0).strong());
                            });
                        });
                    });
            }
        });
    }

    fn system_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical().id_salt("system_page").auto_shrink([false, false]).show(ui, |ui| self.system_inner(ui, ctx));
    }

    fn system_inner(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title(ui, Tab::System, tr("Система"), "Потрібні права адміністратора (запит UAC)");
        self.system_safety_sections(ui, ctx);
        self.setup_wiz_entry(ui);
        ui.horizontal(|ui| {
            if outline(ui, "Встановлення програм…").on_hover_text("Окреме вікно: список програм за групами, вже встановлені позначені. Налаштування Windows не чіпає.").clicked() {
                self.run_install_apps();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if outline(ui, "Відкотити зміни").on_hover_text("Повертає реєстр, служби й завдання; видалені застосунки не повертає").clicked() {
                    self.run_undo();
                }
            });
        });
        ui.add_space(6.0);
        if ui.available_width() >= 900.0 {
            ui.columns(2, |cols| {
                self.quick_card(&mut cols[0], ctx);
                self.pagefile_card(&mut cols[1], ctx);
            });
        } else {
            self.quick_card(ui, ctx);
            ui.add_space(6.0);
            self.pagefile_card(ui, ctx);
        }
        ui.add_space(6.0);
        ui.label(RichText::new("Додатково").size(15.0).strong().color(c_muted()));
        ui.add_space(4.0);
        self.system_checks_sections(ui, ctx);
        self.passport_section(ui, ctx);
        self.hw_card(ui, ctx);
    }

    /// Обкладинка гри (з кешу Steam); завантажується не більше кількох за кадр, результат запам'ятовується.
    fn art_for(&mut self, ctx: &egui::Context, g: &GameRow, budget: &mut u32) -> Option<egui::TextureHandle> {
        if let Some(t) = self.art.get(&g.id) {
            return t.clone();
        }
        let Some(appid) = steam_appid(&g.source, &g.id) else {
            self.art.insert(g.id.clone(), None);
            return None;
        };
        // Поки BOOST увімкнено (імовірно, йде гра), нових обкладинок не вантажимо: плитка з літерою.
        if self.boost_on {
            return None;
        }
        if *budget == 0 {
            ctx.request_repaint();
            return None;
        }
        *budget -= 1;
        if !self.steam_root_tried {
            self.steam_root_tried = true;
            self.steam_root = detect_steam_root();
        }
        let tex = self
            .steam_root
            .as_deref()
            .and_then(|r| find_steam_art(r, &appid))
            .and_then(|p| load_color_image(&p))
            .map(|img| ctx.load_texture(format!("art-{appid}"), img, egui::TextureOptions::LINEAR));
        self.art.insert(g.id.clone(), tex.clone());
        tex
    }

    fn read_running(&mut self, ctx: &egui::Context) {
        self.spawn(ctx, move |tx| {
            let out = hide(Command::new("tasklist").args(["/FO", "CSV", "/NH"]).stdout(Stdio::piped()).stderr(Stdio::null())).output();
            let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
            let _ = tx.send(Msg::GpRunning(parse_tasklist_mem(&text)));
        });
    }

    fn read_hw(&mut self, ctx: &egui::Context) {
        self.hw_busy = true;
        self.spawn(ctx, move |tx| {
            let out = hide(Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", HW_PS]).stdout(Stdio::piped()).stderr(Stdio::null())).output();
            let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
            let _ = tx.send(Msg::Hw(parse_hw(&text)));
        });
    }

    fn hw_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Пам'ять і диски").size(14.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add_enabled(!self.hw_busy, egui::Button::new(if self.hw_busy { "Читаю…" } else { "Зчитати" })).clicked() {
                        self.read_hw(ctx);
                    }
                });
            });
            ui.label(RichText::new("Слоти, тип і частота пам'яті, стан і знос SSD. Лише читання, нічого не змінює.").size(12.0).color(c_muted()));
            let Some(h) = self.hw.clone() else { return };
            ui.add_space(6.0);
            if !h.mods.is_empty() {
                ui.label(RichText::new(format!("Пам'ять: модулів {} із {} слотів", h.mods.len(), h.slots.max(h.mods.len() as u32))).strong().size(13.0));
                for m in &h.mods {
                    let cfg = if m.cfg > 0 { format!(", працює {} МГц", m.cfg) } else { String::new() };
                    ui.label(RichText::new(format!("{}: {} ГБ {} {} МГц{}", m.slot, m.gb, mem_kind(m.kind), m.speed, cfg)).size(12.5));
                }
            }
            for line in mem_advice(&h) {
                ui.label(RichText::new(format!("• {line}")).size(12.5).color(c_accent()));
            }
            if !h.disks.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new("Диски").strong().size(13.0));
                for d in &h.disks {
                    let extra = [d.wear.map(|w| format!("знос {w}%")), d.temp.map(|t| format!("{t} °C")), d.hours.map(|x| format!("{x} год"))].into_iter().flatten().collect::<Vec<_>>().join(", ");
                    ui.label(RichText::new(format!("{} ({} {}, {} ГБ){}", d.name, d.media, d.bus, d.gb, if extra.is_empty() { String::new() } else { format!(": {extra}") })).size(12.5));
                    match disk_advice(d) {
                        Some(w) => ui.label(RichText::new(format!("  Увага: {w}. Зробіть резервну копію важливого.")).size(12.5).color(c_red())),
                        None => ui.label(RichText::new("  Стан добрий.").size(12.5).color(c_muted())),
                    };
                }
            }
        });
    }

    fn quick_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.label(RichText::new("Швидкі перемикачі (без адміністратора)").size(14.0).strong());
            ui.label(RichText::new("Ігровий режим Windows, вимкнений Game DVR, меню без затримки. Кожна зміна запам'ятовується і повертається кнопкою «Відкотити».").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                if outline(ui, "Застосувати").clicked() {
                    self.run_tweaks(ctx, &["apply", "--groups", "safe"]);
                }
                if outline(ui, "Відкотити").clicked() {
                    self.run_tweaks(ctx, &["revert"]);
                }
            });
        });
        ui.add_space(6.0);
    }

    /// Вкладка «Експерименти»: усе нове й ризиковане окремо. Кожна зміна вмикається лише вашим натисканням і відкатується.
    fn lab_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title(ui, Tab::Lab, tr("Експерименти"), "Ефект не гарантований; усе відкатне");
        egui::ScrollArea::vertical().id_salt("lab_page").auto_shrink([false, false]).show(ui, |ui| {
            card(ui, |ui| {
                ui.label(RichText::new("Як користуватись").size(15.0).strong());
                for line in [
                    "1. Зіграйте 3 сеанси без змін (від 2 хвилин кожен), це ваша точка відліку.",
                    "2. Увімкніть ОДИН експеримент і зіграйте ще 3 сеанси.",
                    "3. Порівняйте в «Діагностика → Порівняння» (карточка «Режими для останньої гри» і «Чи допомагає BOOST»).",
                    "4. Не допомогло? Поверніть кнопкою поруч або «Усе як було» на сторінці «Система».",
                ] {
                    ui.label(RichText::new(line).size(12.5).color(c_muted()));
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Режим «Ультра» вмикається на «Головній» у рядку «Режим»: без стискання пам'яті, захист пам'яті гри, процесор без глибокого сну.").size(12.0).color(c_faint()));
                if self.observe {
                    ui.label(RichText::new("Режим спостереження: кнопки змін для ігор вимкнено.").size(12.0).color(c_red()));
                }
            });
            ui.add_space(8.0);
            self.svchost_card(ui);
            self.lab_games_card(ui, ctx);
            self.experiments_card(ui);
        });
    }

    /// Експерименти для кожної гри: прогрів, виключення Defender, оптимізації повноекранного режиму.
    fn lab_games_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let rows: Vec<GameRow> = self.games.iter().filter(|g| g.dir.is_some()).cloned().collect();
        card(ui, |ui| {
            ui.label(RichText::new("Для окремих ігор").size(14.0).strong());
            if rows.is_empty() {
                ui.label(RichText::new("Ігор із відомою папкою не знайдено: «Ігри → Оновити список».").size(12.0).color(c_faint()));
            }
            for g in rows {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&g.name).size(13.0).strong());
                                                    if let Some(d) = g.dir.clone() {
                                    let mine = self.warm.as_ref().filter(|w| w.name == g.name).map(|w| (w.cancel.clone(), w.done.load(Ordering::Relaxed), w.cap));
                                    if let Some((cancel, done, cap)) = mine {
                                        if outline(ui, "Скасувати").clicked() {
                                            cancel.store(true, Ordering::Relaxed);
                                        }
                                        ui.label(RichText::new(format!("Прогріто {} з {} МБ", done / 1_048_576, cap / 1_048_576)).size(12.0).color(c_muted()));
                                        ctx.request_repaint_after(Duration::from_millis(300));
                                    } else {
                                        let excluded = fs::read_to_string(user_dir().join("defender_exclusions.txt")).map(|s| s.lines().any(|l| l.eq_ignore_ascii_case(&d))).unwrap_or(false);
                                        let fso_on = fs::read_to_string(user_dir().join("fso_layers.txt")).map(|s| s.lines().any(|l| l.split('\t').next().map_or(false, |p| p.to_lowercase().ends_with(&format!("\\{}", g.name.to_lowercase()))))).unwrap_or(false);
                                        ui.add_enabled_ui(!self.observe, |ui| {
                                            if fso_on {
                                                if outline(ui, "Повернути оптимізації повноекрану").on_hover_text("Повертає стандартні оптимізації повноекранного режиму Windows для цієї гри.").clicked() {
                                                    self.fso_toggle(&d, &g.name, false);
                                                }
                                            } else if outline(ui, "Без оптимізацій повноекрану").on_hover_text("Експеримент: вимикає «оптимізації повноекранного режиму» Windows для exe цієї гри (прапорець сумісності в реєстрі користувача, без адміністратора). Іноді зменшує затримку й ривки, іноді нічого не змінює. Діє з наступного запуску гри; повертається кнопкою поруч.").clicked() {
                                                self.fso_toggle(&d, &g.name, true);
                                            }
                                            if excluded {
                                                if outline(ui, "Прибрати виключення Defender").on_hover_text("Повертає перевірку папки гри антивірусом Windows.").clicked() {
                                                    self.defender_excl(&d, false);
                                                }
                                            } else if outline(ui, "Виключення Defender").on_hover_text("Додає папку цієї гри у виключення антивірусу Windows (потрібен адміністратор): менше навантаження на CPU і диск під час гри. УВАГА: файли в цій папці перестають скануватися. Повертається кнопкою «Прибрати виключення Defender».").clicked() {
                                                self.defender_excl(&d, true);
                                            }
                                        });
                                        ui.add_enabled_ui(self.warm.is_none(), |ui| {
                                            if outline(ui, "Прогріти").on_hover_text("Прочитати ключові файли гри (індекси для CS2 і PUBG, інакше найбільші), щоб перший запуск мапи менше смикався. Нічого не змінює. Не працює, якщо вільної пам'яті менше 2 ГБ; те, що вже в кеші, пропускається.").clicked() {
                                                self.warm_game(ctx, g.name.clone(), d);
                                            }
                                        });
                                    }
                                }
                });
            }
        });
        ui.add_space(8.0);
    }

    /// Опційна зміна: менше окремих процесів svchost. Потребує адміністратора й перезавантаження; повертається кнопкою «Повернути».
    fn svchost_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            ui.label(RichText::new("Менше процесів svchost (експеримент)").size(14.0).strong());
            ui.label(RichText::new("На ПК з пам'яттю понад 3,5 ГБ Windows запускає кожну службу в окремому svchost.exe. Зміна об'єднує їх, як на старих системах: процесів і пам'яті стає менше. Мінус: збій однієї служби може зачепити сусідні. Діє після перезавантаження. Кнопка «Повернути» відкочує всі перемикачі Apolon-boost, зокрема й цей.").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                if accent_outline(ui, "Об'єднати svchost (адміністратор)").clicked() {
                    self.svchost_elevated(&["apply", "--groups", "svc"]);
                }
                if outline(ui, "Повернути (адміністратор)").clicked() {
                    self.svchost_elevated(&["revert"]);
                }
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Пріоритет активному вікну (експеримент)").size(14.0).strong());
            ui.label(RichText::new("Змінює квант планувальника Windows (Win32PrioritySeparation = 0x26): активній програмі, тобто грі, дістається більше процесорного часу, ніж фону. Ефект на 4-ядерному процесорі невеликий, але його можна виміряти порівнянням сеансів. Діє після перезавантаження. «Повернути» відкочує всі перемикачі Apolon-boost.").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                if accent_outline(ui, "Увімкнути (адміністратор)").clicked() {
                    self.svchost_elevated(&["apply", "--groups", "exp"]);
                }
                if outline(ui, "Повернути все (адміністратор)").clicked() {
                    self.svchost_elevated(&["revert"]);
                }
            });
        });
        ui.add_space(6.0);
    }

    fn svchost_elevated(&mut self, args: &[&str]) {
        let Some(exe) = tool_path("rustos_tweaks.exe") else {
            self.say("svchost: не знайдено rustos_tweaks.exe");
            return;
        };
        match run_elevated_exe(&exe, args) {
            Ok(()) => self.say("svchost: виконано від імені адміністратора; щоб зміна подіяла, перезавантажте комп'ютер"),
            Err(e) => self.say(format!("svchost: не вдалося запустити: {e}")),
        }
    }

    fn pagefile_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            ui.label(RichText::new("Файл підкачки").size(14.0).strong());
            ui.label(RichText::new("Фіксований розмір прибирає «розтягування» файлу під навантаженням. Допомагає, коли пам'яті бракує, але не замінює додаткову оперативну пам'ять. Діє після перезавантаження, повертається кнопкою нижче.").size(12.0).color(c_muted()));
            if !self.pagefile_text.is_empty() {
                ui.label(RichText::new(self.pagefile_text.trim()).monospace().size(12.0));
            }
            ui.horizontal_wrapped(|ui| {
                if outline(ui, "Показати стан").clicked() {
                    self.pagefile_status(ctx);
                }
                if accent_outline(ui, "Виставити рекомендований (адміністратор)").clicked() {
                    self.pagefile_elevated("apply");
                }
                if outline(ui, "Повернути як було (адміністратор)").clicked() {
                    self.pagefile_elevated("revert");
                }
            });
        });
    }

    fn start_selftest(&mut self, ctx: &egui::Context) {
        self.checks_busy = true;
        self.spawn(ctx, |tx| {
            let _ = tx.send(Msg::SelfTest(run_selftest()));
        });
    }

    fn start_support(&mut self, ctx: &egui::Context) {
        self.support_busy = true;
        self.spawn(ctx, |tx| {
            let _ = tx.send(Msg::Support(make_support_zip()));
        });
    }

    fn start_passport(&mut self, ctx: &egui::Context) {
        self.passport_busy = true;
        self.spawn(ctx, |tx| {
            let _ = tx.send(Msg::Passport(make_passport()));
        });
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.settings_inner(ui, ctx));
    }

    fn settings_inner(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title(ui, Tab::Settings, tr("Налаштування"), "");
        self.update_section(ui, ctx);
        section(ui, Tab::Settings, "Вигляд", true, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Колірна схема").size(12.0).color(c_muted()));
                help(ui, "Змінює лише кольори вікна. Усі схеми працюють однаково; вибір зберігається.");
            });
            ui.horizontal_wrapped(|ui| {
                for (i, p) in PRESETS.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(118.0, 36.0), egui::Sense::click());
                    let sel = self.theme == i;
                    let hov = ui.ctx().animate_bool_with_time(resp.id.with("sw"), resp.hovered(), anim_time(0.12));
                    let bd = if sel { p.accent } else { lerp_color(p.border2, p.accent, hov * 0.6) };
                    ui.painter().rect_filled(rect, CornerRadius::same(r_btn()), p.panel);
                    ui.painter().rect_stroke(rect, CornerRadius::same(r_btn()), Stroke::new(if sel { 2.0_f32 } else { 1.0_f32 }, bd), egui::StrokeKind::Inside);
                    ui.painter().circle_filled(rect.left_center() + Vec2::new(14.0, 0.0), 6.0, p.accent);
                    ui.painter().circle_filled(rect.left_center() + Vec2::new(27.0, 0.0), 6.0, p.purple);
                    ui.painter().text(rect.left_center() + Vec2::new(42.0, 0.0), egui::Align2::LEFT_CENTER, p.name, egui::FontId::proportional(13.0), p.text);
                    if resp.clicked() {
                        self.apply_theme(ctx, i);
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Мова / Language").size(12.0).color(c_muted()));
                help(ui, "English перекладає навігацію, заголовки сторінок і головну кнопку BOOST; решта поки українською. / English translates navigation, page titles and the main BOOST button; the rest is still Ukrainian.");
                let mut ch = false;
                ch |= ui.radio_value(&mut self.lang, 0, "Українська").changed();
                ch |= ui.radio_value(&mut self.lang, 1, "English (partial)").changed();
                if ch {
                    self.save_ui_cfg();
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Щільність").size(12.0).color(c_muted()));
                help(ui, "Щільна: менші відступи, на екрані вміщується більше. Авто вмикає її, коли вікно вужче за 880 пікселів.");
            });
            ui.horizontal(|ui| {
                let mut ch = false;
                ch |= ui.radio_value(&mut self.density, 0, "Авто (вузьке вікно стає щільним)").changed();
                ch |= ui.radio_value(&mut self.density, 1, "Звичайна").changed();
                ch |= ui.radio_value(&mut self.density, 2, "Щільна").changed();
                if ch {
                    self.save_ui_cfg();
                }
            });
            if ui.checkbox(&mut self.anim, "Плавні анімації (вимикаються самі, коли вікно не в фокусі)").changed() {
                self.save_ui_cfg();
            }
        });
        ui.add_space(6.0);
        section(ui, Tab::Settings, "Розмір інтерфейсу", false, |ui| {
            ui.horizontal(|ui| {
                let mut changed = false;
                if outline(ui, "A−").on_hover_text("Менше").clicked() {
                    self.zoom = step_zoom(self.zoom, -0.1);
                    changed = true;
                }
                ui.label(RichText::new(format!("{:.0}%", self.zoom * 100.0)).size(13.0));
                if outline(ui, "A+").on_hover_text("Більше").clicked() {
                    self.zoom = step_zoom(self.zoom, 0.1);
                    changed = true;
                }
                if outline(ui, "100%").clicked() {
                    self.zoom = 1.0;
                    changed = true;
                }
                if changed {
                    ctx.set_zoom_factor(self.zoom);
                    self.save_ui_cfg();
                }
            });
        });
        ui.add_space(6.0);
        section(ui, Tab::Home, "Майстер першого запуску", false, |ui| {
            ui.label(RichText::new("Короткий порядок кроків: перевірка, гаряча клавіша, профілі ігор.").size(12.0).color(c_muted()));
            if outline(ui, "Показати майстер").clicked() {
                self.wizard = Some(0);
            }
        });
        ui.add_space(6.0);
        section(ui, Tab::Settings, "Режим спостереження", false, |ui| {
            ui.label(RichText::new("Центр лише записує сеанси й дає поради: кнопка BOOST і «Застосувати» в порадах вимкнені. Гаряча клавіша Ctrl+Alt+G працює окремою програмою (rustos_hotkey): щоб і вона не вмикала BOOST, не запускайте її або приберіть з Автозапуску.").size(12.0).color(c_muted()));
            let before = self.observe;
            ui.checkbox(&mut self.observe, "Лише спостерігати, нічого не змінювати");
            if before != self.observe {
                self.save_ui_cfg();
            }
        });
        ui.add_space(6.0);
        section(ui, Tab::Settings, "Перенесення налаштувань", false, |ui| {
            ui.label(RichText::new("Зберігає профілі ігор (boost.cfg) і вигляд (ui.cfg) в окрему теку, щоб перенести їх на інший ПК. Відновлення спершу робить копії .bak.").size(12.0).color(c_muted()));
            ui.horizontal_wrapped(|ui| {
                if outline(ui, "Зберегти налаштування").clicked() {
                    match export_settings() {
                        Ok(d) => {
                            self.xfer_path = d.display().to_string();
                            self.say(format!("Налаштування збережено: {}", d.display()));
                            let _ = Command::new("explorer.exe").arg(&d).spawn();
                        }
                        Err(e) => self.say(format!("Не вдалося зберегти: {e}")),
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Відновити з теки (вставте шлях):").size(12.0).color(c_muted()));
            ui.add(egui::TextEdit::singleline(&mut self.xfer_path).hint_text(r"напр. D:\Settings-2026-12-16").desired_width(ui.available_width().min(420.0)));
            ui.add_enabled_ui(!self.xfer_path.trim().is_empty(), |ui| {
                if outline(ui, "Відновити").clicked() {
                    match import_settings(Path::new(self.xfer_path.trim().trim_matches('"'))) {
                        Ok(v) => self.say(format!("Відновлено: {}. Перезапустіть Центр, щоб застосувати вигляд", v.join(", "))),
                        Err(e) => self.say(format!("Не вдалося відновити: {e}")),
                    }
                }
            });
        });
        ui.add_space(6.0);
    }

    /// Перемикач підрозділів «Програми»: працює зараз / автозапуск / правила BOOST.
    fn apps_switch(&mut self, ui: &mut egui::Ui) {
        let mut go: Option<Tab> = None;
        ui.horizontal(|ui| {
            for (label, tab, on) in [("Працює зараз", Tab::Analyze, self.tab == Tab::Analyze), ("Автозапуск", Tab::Startup, self.tab == Tab::Startup), ("Правила BOOST", Tab::Startup, false)] {
                let text = RichText::new(label).size(13.5).strong().color(if on { c_accent() } else { c_muted() });
                if ui.selectable_label(on, text).on_hover_text(if label == "Правила BOOST" { "Внизу сторінки «Автозапуск»" } else { "" }).clicked() {
                    go = Some(tab);
                }
            }
        });
        ui.add_space(2.0);
        if let Some(tab) = go {
            self.go_tab(tab);
        }
    }

    fn rules_section(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        section(ui, Tab::Startup, "Правила BOOST", false, |ui| {
            ui.label(RichText::new("Які програми притримувати й які служби зупиняти, задається в boost.cfg. Файл читається при кожному вмиканні BOOST.").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                if outline(ui, "Відкрити boost.cfg").clicked() {
                    let p = user_dir().join("boost.cfg");
                    if !p.exists() {
                        let _ = fs::create_dir_all(user_dir());
                        let _ = fs::write(&p, "# Приклад: social.throttle=chrome.exe,discord.exe\n");
                    }
                    let _ = Command::new("notepad.exe").arg(p).spawn();
                }
                if outline(ui, "Тека з даними").clicked() {
                    let _ = fs::create_dir_all(user_dir());
                    let _ = Command::new("explorer.exe").arg(user_dir()).spawn();
                }
            });
        });
        ui.add_space(6.0);
    }

    fn game_profiles_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        section(ui, Tab::Games, "Профілі ігор", true, |ui| {
            ui.label(RichText::new("Окремі правила для кожної гри: режим BOOST і пріоритет гри. Коли BOOST знаходить цю гру, він бере її профіль замість загального режиму. Для решти ігор усе як раніше.").size(12.0).color(c_muted()));
            let cfg_path = user_dir().join("boost.cfg");
            let text = fs::read_to_string(&cfg_path).unwrap_or_default();
            let profiles = parse_game_profiles(&text);
            if profiles.is_empty() {
                ui.label(RichText::new("Профілів ще немає").size(12.0).color(c_faint()));
            }
            let mut to_remove: Option<String> = None;
            let mut to_edit: Option<GameProfile> = None;
            let mut to_copy: Option<GameProfile> = None;
            for p in &profiles {
                Frame::new()
                    .fill(c_elev())
                    .stroke(Stroke::new(1.0_f32, if p.game.eq_ignore_ascii_case(self.gp_game.trim()) { c_accent() } else { c_border() }))
                    .corner_radius(CornerRadius::same(r_btn()))
                    .inner_margin(Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            game_thumb(ui, &p.game, None, Vec2::new(28.0, 28.0));
                            ui.label(RichText::new(&p.game).strong().size(14.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if outline(ui, "Видалити").clicked() {
                                    to_remove = Some(p.game.clone());
                                }
                                if outline(ui, "Змінити").clicked() {
                                    to_edit = Some(p.clone());
                                }
                                if outline(ui, "Копіювати").on_hover_text("Взяти ці налаштування для іншої гри: ім'я потрібно вказати нове").clicked() {
                                    to_copy = Some(p.clone());
                                }
                            });
                        });
                        ui.horizontal_wrapped(|ui| {
                            for (i, c) in profile_chips(p).iter().enumerate() {
                                let col = if i == 0 { c_accent() } else { c_muted() };
                                Frame::new()
                                    .stroke(Stroke::new(1.0_f32, c_border2()))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(8, 2))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(c).size(11.5).color(col));
                                    });
                            }
                        });
                    });
                ui.add_space(4.0);
            }
            if let Some(p) = to_edit {
                self.gp_game = p.game.clone();
                self.gp_max = p.mode.starts_with("max");
                self.gp_prio = prio_index(&p.prio);
                self.gp_core0 = p.core0;
                self.gp_purge = p.purge;
                self.gp_io = p.io;
                self.say(format!("Профіль {} завантажено в редактор нижче", p.game));
            }
            if let Some(p) = to_copy {
                self.gp_game.clear();
                self.gp_max = p.mode.starts_with("max");
                self.gp_prio = prio_index(&p.prio);
                self.gp_core0 = p.core0;
                self.gp_purge = p.purge;
                self.gp_io = p.io;
                self.say("Налаштування скопійовано в редактор: вкажіть ім'я нової гри");
            }
            if let Some(g) = to_remove {
                let _ = fs::write(&cfg_path, cfg_remove_game_profile(&text, &g));
                self.say(format!("Профіль {g} видалено"));
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Гра (exe)").size(12.0).color(c_muted()));
                ui.add(egui::TextEdit::singleline(&mut self.gp_game).hint_text("TslGame.exe").desired_width(160.0));
                if outline(ui, "Із запущених").on_hover_text("Запустіть гру, потім натисніть: покажу програми, що займають багато пам'яті").clicked() {
                    self.read_running(ctx);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Швидкий вибір").size(12.0).color(c_muted()));
                for (label, exe) in GAME_PRESETS {
                    if outline(ui, label).on_hover_text(exe).clicked() {
                        self.gp_game = exe.into();
                    }
                }
            });
            if self.gp_running_open {
                let cands = game_candidates(&self.gp_running);
                Frame::new().fill(c_elev()).stroke(Stroke::new(1.0_f32, c_border())).corner_radius(CornerRadius::same(r_btn())).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Запущені програми (за обсягом пам'яті): натисніть, щоб вибрати").size(12.0).color(c_muted()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if outline(ui, "Сховати").clicked() {
                                self.gp_running_open = false;
                            }
                        });
                    });
                    if cands.is_empty() {
                        ui.label(RichText::new("Нічого великого не запущено. Запустіть гру й натисніть «Із запущених» ще раз.").size(12.0).color(c_faint()));
                    }
                    ui.horizontal_wrapped(|ui| {
                        for h in &cands {
                            if outline(ui, &format!("{} · {} МБ", h.name, h.mb)).clicked() {
                                self.gp_game = h.name.clone();
                            }
                        }
                    });
                });
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Шаблон").size(12.0).color(c_muted()));
                for (label, tip, max, prio, core0, purge, io) in PROFILE_TEMPLATES {
                    if outline(ui, label).on_hover_text(tip).clicked() {
                        self.gp_max = max;
                        self.gp_prio = prio;
                        self.gp_core0 = core0;
                        self.gp_purge = purge;
                        self.gp_io = io;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Режим").size(12.0).color(c_muted()));
                help(ui, "З чатом: месенджери й музика не чіпаються. Максимум: притримується все зайве, пам'ять стискається, гра отримує вищий пріоритет.");
                if ui.selectable_label(!self.gp_max, "З чатом").clicked() {
                    self.gp_max = false;
                }
                if ui.selectable_label(self.gp_max, "Максимум").clicked() {
                    self.gp_max = true;
                }
                ui.label(RichText::new("Пріоритет гри").size(12.0).color(c_muted()));
                help(ui, "Скільки процесорного часу Windows віддає процесу гри. «Як у режимі» залежить від вибраного режиму; «не змінювати» залишає пріоритет як є.");
                for (i, n) in ["як у режимі", "вище звичайного", "високий", "не змінювати"].iter().enumerate() {
                    if ui.selectable_label(self.gp_prio == i, *n).clicked() {
                        self.gp_prio = i;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.gp_core0, "Фон на ядро 0");
                help(ui, "Фонові програми працюватимуть лише на першому ядрі процесора, решта лишається грі. Має сенс на 4 і більше ядрах.");
                ui.checkbox(&mut self.gp_purge, "Очистити кеш Windows перед грою");
                help(ui, "Звільняє «standby»-кеш пам'яті, який Windows тримає про запас. Потрібні права адміністратора; відкату немає, кеш сам наповниться знову.");
                ui.checkbox(&mut self.gp_io, "Фону низький пріоритет диска й пам'яті");
                help(ui, "Фонові програми менше заважають грі читати диск і довше не тримають пам'ять. Після вимкнення BOOST усе повертається.");
            });
            ui.label(RichText::new("Усі три вимикачі експериментальні: вмикайте по одному й порівнюйте записи на картці «Який варіант BOOST кращий». Ядро 0 діє на 4+ ядрах, очищення кешу потребує адміністратора.").size(11.5).color(c_faint()));
            let name_opt = normalize_game_name(&self.gp_game);
            if let Some(n) = &name_opt {
                let prev = editor_profile(n, self.gp_max, self.gp_prio, self.gp_core0, self.gp_purge, self.gp_io, &profiles);
                ui.label(RichText::new(format!("Буде записано: {}", profile_chips(&prev).join(" · "))).size(12.0).color(c_accent()));
            }
            ui.add_enabled_ui(name_opt.is_some(), |ui| {
                let exists = name_opt.as_deref().is_some_and(|n| profiles.iter().any(|p| p.game.eq_ignore_ascii_case(n)));
                if accent_outline(ui, if exists { "Оновити профіль" } else { "Додати профіль" }).clicked() {
                    if let Some(name) = name_opt.clone() {
                        let prio = ["", "above", "high", "none"][self.gp_prio.min(3)];
                        let new = cfg_set_game_profile(&text, &name, if self.gp_max { "max" } else { "social" }, prio, self.gp_core0, self.gp_purge, self.gp_io);
                        let _ = fs::create_dir_all(user_dir());
                        match fs::write(&cfg_path, new) {
                            Ok(()) => self.say(format!("Профіль {name} збережено (ручні поля, як trim_all, не змінено)")),
                            Err(e) => self.say(format!("Профіль: не вдалося записати boost.cfg: {e}")),
                        }
                    }
                }
            });
            if name_opt.is_none() {
                ui.label(RichText::new("Вкажіть ім'я гри, наприклад TslGame (.exe допишу сам)").size(12.0).color(c_red()));
            } else if !self.gp_game.trim().to_lowercase().ends_with(".exe") {
                ui.label(RichText::new(format!("Буде збережено як {}", name_opt.clone().unwrap_or_default())).size(12.0).color(c_faint()));
            }
        });
        ui.add_space(6.0);
    }

    fn system_safety_sections(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        section(ui, Tab::System, "Усе як було", true, |ui| {
            ui.label(RichText::new("Одне місце, щоб повернути зміни Apolon-boost. Кожна кнопка відкочує лише своє й нічого не видаляє з ваших файлів.").size(12.0).color(c_muted()));
            let bak = |n: &str| user_dir().join(format!("{n}.bak")).is_file();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(if self.boost_on { "● BOOST увімкнено" } else { "● BOOST вимкнено" }).color(if self.boost_on { c_accent() } else { c_muted() }));
                ui.add_enabled_ui(self.boost_on && !self.busy_boost, |ui| {
                    if outline(ui, "Вимкнути BOOST").clicked() {
                        self.boost_off(ctx);
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("● Твіки реєстру").color(c_muted()));
                if outline(ui, "Повернути твіки").on_hover_text("rustos_tweaks revert: повертає значення за журналом відкату").clicked() {
                    self.run_tweaks(ctx, &["revert"]);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("● Скрипт налаштування Windows").color(c_muted()));
                if outline(ui, "Відкотити скрипт").on_hover_text("Запускає Undo.ps1 від адміністратора (потрібно, щоб скрипт уже застосовувався)").clicked() {
                    self.run_undo();
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("● Профілі ігор і вигляд").color(c_muted()));
                for (name, label) in [("boost.cfg", "Повернути boost.cfg"), ("ui.cfg", "Повернути ui.cfg")] {
                    ui.add_enabled_ui(bak(name), |ui| {
                        if outline(ui, label).on_hover_text("Відновлює файл із останньої копії .bak, яку програма зробила перед зміною").clicked() {
                            let (src, dst) = (user_dir().join(format!("{name}.bak")), user_dir().join(name));
                            self.say(match fs::copy(&src, &dst) {
                                Ok(_) => format!("{name} повернено з копії. Для вигляду перезапустіть Центр"),
                                Err(e) => format!("Не вдалося повернути {name}: {e}"),
                            });
                        }
                    });
                }
            });
            ui.add_space(4.0);
            if accent_outline(ui, "Повернути все: BOOST і твіки").on_hover_text("Вимикає BOOST (якщо увімкнено) і відкочує твіки реєстру. Профілі й скрипт Windows не чіпає").clicked() {
                if self.boost_on {
                    self.boost_off(ctx);
                }
                self.run_tweaks(ctx, &["revert"]);
            }
        });
        ui.add_space(6.0);
        section(ui, Tab::System, "Аварійне відновлення", false, |ui| {
            ui.label(RichText::new("Якщо BOOST завис або комп'ютер перезавантажився посеред сеансу, цей виклик повертає все як було.").size(12.0).color(c_muted()));
            if outline(ui, "Відкрити екран відновлення").on_hover_text("Окремий екран: ви вибираєте, що відкотити, і підтверджуєте").clicked() {
                self.rec = Some(recovery::Recovery::default());
            }
            if outline(ui, "Відновити після збою BOOST").clicked() {
                if let Some(exe) = tool_path("rustos_boost.exe") {
                    let o = run_tool(&exe, &["recover"]);
                    self.say(if o.ok { format!("Відновлення: {}", o.last_line()) } else { format!("Відновлення: помилка: {}", o.last_line()) });
                    let (on, mode) = read_boost_state();
                    self.sync_boost(on, mode);
                } else {
                    self.say("Відновлення: не знайдено rustos_boost.exe");
                }
            }
        });
        ui.add_space(6.0);
    }

    fn system_checks_sections(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        section(ui, Tab::Analyze, "Перевірка цілісності файлів", false, |ui| {
            ui.label(RichText::new("Запам'ятовує розмір і контрольну суму файлів Apolon-boost і потім показує, що змінилося (оновлення, збій диска, чужа заміна). Це виявлення випадкових змін, а не захист від зловмисника.").size(12.0).color(c_muted()));
            let dir = env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
            ui.horizontal_wrapped(|ui| {
                if outline(ui, "Запам'ятати поточний стан").clicked() {
                    if let Some(d) = &dir {
                        let m = scan_manifest(d);
                        let _ = fs::create_dir_all(user_dir());
                        self.say(match fs::write(integrity_path(), manifest_text(&m)) {
                            Ok(()) => format!("Запам'ятано файлів: {}", m.len()),
                            Err(e) => format!("Не вдалося записати: {e}"),
                        });
                        self.integrity = None;
                    }
                }
                if outline(ui, "Перевірити").clicked() {
                    self.integrity = Some(match (&dir, fs::read_to_string(integrity_path())) {
                        (Some(d), Ok(t)) => {
                            let diff = manifest_diff(&parse_manifest(&t), &scan_manifest(d));
                            if diff.is_empty() {
                                vec!["Усе збігається із запам'ятаним станом.".to_string()]
                            } else {
                                diff
                            }
                        }
                        (Some(_), Err(_)) => vec!["Стан ще не запам'ятовано: спершу натисніть «Запам'ятати поточний стан».".to_string()],
                        (None, _) => vec!["Не вдалося визначити теку програми.".to_string()],
                    });
                }
            });
            if let Some(lines) = &self.integrity {
                for l in lines {
                    ui.label(RichText::new(l).size(12.5));
                }
            }
        });
        ui.add_space(6.0);
        section(ui, Tab::Analyze, "Перевірка системи", true, |ui| {
            ui.label(RichText::new("Дивиться, чи всі частини на місці й працюють. Нічого не змінює.").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!self.checks_busy, |ui| {
                    if accent_outline(ui, if self.checks_busy { "Перевіряю…" } else { "Перевірити" }).clicked() {
                        self.start_selftest(ctx);
                    }
                });
                if !self.checks.is_empty() {
                    let (ok, warn, fail) = count_levels(&self.checks);
                    ui.label(RichText::new(format!("добре {ok}, увага {warn}, помилки {fail}")).size(12.0).color(c_muted()));
                }
            });
            for c in &self.checks {
                let (mark, col) = match c.level {
                    Level::Ok => ("●", Color32::from_rgb(0x6C, 0xC5, 0x7A)),
                    Level::Warn => ("●", c_accent()),
                    Level::Fail => ("●", c_red()),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(mark).color(col));
                    ui.label(RichText::new(&c.name).strong().size(13.0));
                    ui.label(RichText::new(&c.detail).size(12.0).color(c_muted()));
                });
            }
        });
        ui.add_space(6.0);
    }

    fn passport_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        section(ui, Tab::System, "Паспорт для підтримки", false, |ui| {
            ui.label(RichText::new("Збирає в один текст характеристики ПК, результат перевірки, boost.cfg і останні події. Натисніть «Скопіювати» й надішліть мені одним повідомленням.").size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!self.passport_busy, |ui| {
                    if outline(ui, if self.passport_busy { "Збираю…" } else { "Сформувати" }).clicked() {
                        self.start_passport(ctx);
                    }
                });
                ui.add_enabled_ui(!self.support_busy, |ui| {
                    if outline(ui, if self.support_busy { "Пакую…" } else { "Зберегти пакет (zip)" })
                        .on_hover_text("Паспорт, boost.cfg, bench.csv і підсумки останніх 10 сеансів в одному zip у %LOCALAPPDATA%\\RustOS\\Support. Нічого не змінює й нікуди не надсилається.")
                        .clicked()
                    {
                        self.start_support(ctx);
                    }
                });
                if !self.passport.is_empty() && outline(ui, "Скопіювати").clicked() {
                    ctx.copy_text(self.passport.clone());
                    self.say("Паспорт скопійовано в буфер обміну");
                }
            });
            if !self.passport.is_empty() {
                egui::ScrollArea::vertical().id_salt("passport").max_height(180.0).show(ui, |ui| {
                    ui.label(RichText::new(self.passport.as_str()).monospace().size(11.0).color(c_muted()));
                });
            }
        });
        ui.add_space(6.0);
    }

    fn events_section(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        section(ui, Tab::Diag, "Журнал подій", false, |ui| {
            ui.label(RichText::new("Усе, що Центр запускав і що відповіли інструменти. Консолі сховані, тож помилки видно тут.").size(12.0).color(c_muted()));
            let stale = self.events_at.map_or(true, |t| t.elapsed() >= Duration::from_secs(2));
            if stale {
                self.events = tail_lines(&fs::read_to_string(events_path()).unwrap_or_default(), 150);
                self.events_at = Some(Instant::now());
            }
            ui.horizontal(|ui| {
                if outline(ui, "Відкрити файл").clicked() {
                    let p = events_path();
                    if p.exists() {
                        let _ = Command::new("notepad.exe").arg(p).spawn();
                    }
                }
                if outline(ui, "Очистити").clicked() {
                    let _ = fs::remove_file(events_path());
                    self.events.clear();
                }
            });
            egui::ScrollArea::vertical().id_salt("events").max_height(220.0).stick_to_bottom(true).show(ui, |ui| {
                if self.events.is_empty() {
                    ui.label(RichText::new("Поки порожньо").size(12.0).color(c_faint()));
                }
                for l in &self.events {
                    ui.label(RichText::new(l).monospace().size(11.0).color(c_muted()));
                }
            });
        });
    }

}

/// Короткий підсумок для «Головної»: рядок із причиною зі звіту, якщо знайдено, інакше початок звіту.
fn summarize_report(text: &str) -> String {
    if text.trim().is_empty() {
        return "Записів ще немає. Запустіть запис на вкладці «Діагностика».".to_string();
    }
    for l in text.lines() {
        let low = l.to_lowercase();
        if low.contains("вузьке місце") || low.contains("головна причина") || low.contains("висновок") {
            return l.trim().chars().take(140).collect();
        }
    }
    text.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().chars().take(140).collect()
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        // Ctrl+1…9: перехід між розділами.
        if self.wizard.is_none() {
            use egui::Key;
            let map = [(Key::Num1, Tab::Home), (Key::Num2, Tab::Games), (Key::Num3, Tab::Diag), (Key::Num4, Tab::Analyze), (Key::Num5, Tab::Clean), (Key::Num6, Tab::System), (Key::Num7, Tab::Lab), (Key::Num8, Tab::Settings), (Key::Num9, Tab::Startup)];
            for (k, t) in map {
                if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, k)) && self.tab != t {
                    self.go_tab(t);
                }
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, Key::K)) {
                self.palette = if self.palette.is_some() { None } else { Some(String::new()) };
            }
        }
        // Коли BOOST уже працює, перемикач режиму показує той режим, що справді діє (також після запуску з гарячої клавіші).
        if self.boost_on && !self.boost_mode_seen.is_empty() {
            self.mode_ultra = is_ultra_mode(&self.boost_mode_seen);
            self.mode_max = self.mode_ultra || is_max_mode(&self.boost_mode_seen);
        }
        // Анімації лише коли вікно в фокусі: фоновий Центр не повинен відбирати ресурси в гри.
        ANIM.store(self.anim && ctx.input(|i| i.focused), Ordering::Relaxed);
        LANG.store(self.lang, Ordering::Relaxed);
        COMPACT.store(want_compact(self.density, ctx.screen_rect().width()), Ordering::Relaxed);
        self.sync_live(ctx);
        self.sync_alerts(ctx);
        ctx.request_repaint_after(Duration::from_millis(500));

        egui::TopBottomPanel::top("brand").exact_height(3.0).frame(Frame::new()).show_separator_line(false).show(ctx, |ui| {
            hgrad(ui.painter(), ui.max_rect(), &[c_purple(), c_accent(), c_red()]);
        });

        egui::SidePanel::left("nav")
            .exact_width(if compact() { 64.0 } else { 208.0 })
            .resizable(false)
            .frame(Frame::new().fill(c_sidebar()).stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x2E, 0x22, 0x40))).inner_margin(if compact() { Margin::symmetric(8, 14) } else { Margin::symmetric(12, 18) }))
            .show(ctx, |ui| self.sidebar(ui));

        egui::TopBottomPanel::bottom("status")
            .frame(Frame::new().fill(c_sidebar()).inner_margin(Margin::symmetric(if compact() { 16 } else { 32 }, 6)))
            .show(ctx, |ui| {
                ui.label(RichText::new(if self.status.is_empty() { "Готово" } else { self.status.as_str() }).size(12.0).color(c_muted()));
            });

        self.show_toast(ctx);
        self.wizard_window(ctx);
        self.palette_window(ctx);

        egui::CentralPanel::default().frame(Frame::new().fill(c_bg()).inner_margin(Margin::symmetric(if compact() { 16 } else { 32 }, if compact() { 12 } else { 24 }))).show(ctx, |ui| {
            // М'який відблиск акценту зверху сторінки.
            let r = ui.max_rect();
            vtint(ui.painter(), egui::Rect::from_min_max(egui::pos2(r.min.x - 40.0, r.min.y - 30.0), egui::pos2(r.max.x + 40.0, r.min.y + 240.0)), c_accent().gamma_multiply(0.07), Color32::TRANSPARENT);
            // Плавна поява вмісту при зміні вкладки.
            let k = if anim_on() { ease_out(self.tab_at.elapsed().as_secs_f32() / 0.2) } else { 1.0 };
            if k < 1.0 {
                ctx.request_repaint();
            }
            ui.set_opacity(0.2 + 0.8 * k);
            if self.rec.is_some() {
                self.rec_ui(ui, ctx);
            } else if self.sw.is_some() {
                self.sw_ui(ui, ctx);
            } else {
            match self.tab {
            Tab::Home => self.home(ui, ctx),
            Tab::Games => self.games_tab(ui, ctx),
            Tab::Diag => self.diag_tab(ui, ctx),
            Tab::Clean => self.clean_tab(ui, ctx),
            Tab::Analyze => self.analyze_tab(ui, ctx),
            Tab::Startup => self.startup_tab(ui, ctx),
            Tab::System => self.system_tab(ui, ctx),
            Tab::Lab => self.lab_tab(ui, ctx),
            Tab::Settings => self.settings_tab(ui, ctx),
            }
            }
        });
    }
}

// ---------- HUD-панель (`rustos_center --hud`) ----------

/// Рівень показника: 0 гаразд, 1 увага, 2 проблема.
fn hud_mem_level(avail_mb: f32) -> u8 {
    if avail_mb <= 0.0 {
        0 // 0 МБ означає «невідомо»
    } else if avail_mb < 600.0 {
        2
    } else if avail_mb < 1200.0 {
        1
    } else {
        0
    }
}

fn hud_cpu_level(cpu: f32) -> u8 {
    if cpu >= 97.0 {
        2
    } else if cpu >= 90.0 {
        1
    } else {
        0
    }
}

fn hud_ping_level(ping_ms: Option<f32>) -> u8 {
    match ping_ms {
        Some(p) if p > 100.0 => 2,
        Some(p) if p > 60.0 => 1,
        _ => 0,
    }
}

/// Загальний стан для верху HUD: (рівень, заголовок, підзаголовок).
fn hud_status(level: u8) -> (&'static str, &'static str) {
    match level {
        0 => ("Усе гаразд", "Можна грати"),
        1 => ("Увага", "Є що поліпшити"),
        _ => ("Проблема", "Гра може підтормажувати"),
    }
}

/// Порада одним реченням за поточними показниками.
fn hud_tip(avail_mb: f32, cpu: f32) -> &'static str {
    if hud_mem_level(avail_mb) == 2 {
        "Бракує пам'яті: закрийте браузер і зайві вкладки."
    } else if hud_cpu_level(cpu) == 2 {
        "Процесор перевантажено: закрийте фонові програми."
    } else if hud_mem_level(avail_mb) == 1 || hud_cpu_level(cpu) == 1 {
        "Ресурсів лишається небагато: не відкривайте зайвого."
    } else {
        "Нічого робити не потрібно."
    }
}

fn hud_color(level: u8) -> Color32 {
    match level {
        0 => Color32::from_rgb(0x6E, 0xF0, 0xB4),
        1 => Color32::from_rgb(0xFF, 0xD2, 0x7A),
        _ => c_red(),
    }
}

/// Рядок показника: кружок рівня, повна назва, значення справа.
#[allow(dead_code)]
fn hud_row(ui: &mut egui::Ui, name: &str, value: &str, level: u8) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
        ui.painter().circle_filled(r.center(), 4.0, hud_color(level));
        ui.label(RichText::new(name).size(13.5).color(c_text()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(13.5).strong().color(if level == 0 { c_text() } else { hud_color(level) }));
        });
    });
}

/// Клітинка показника HUD: назва, велике значення, тонка шкала (0..1) кольору рівня.
fn hud_cell(ui: &mut egui::Ui, name: &str, value: &str, frac: Option<f32>, level: u8) {
    ui.vertical(|ui| {
        ui.label(RichText::new(name).size(11.5).color(c_faint()));
        ui.label(RichText::new(value).size(17.0).strong().color(if level == 0 { c_text() } else { hud_color(level) }));
        let (g, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(80.0), 4.0), egui::Sense::hover());
        ui.painter().rect_filled(g, CornerRadius::same(2), c_border());
        if let Some(f) = frac.map(|f| f.clamp(0.0, 1.0)).filter(|f| *f > 0.0) {
            ui.painter().rect_filled(egui::Rect::from_min_size(g.min, Vec2::new((g.width() * f).max(3.0), g.height())), CornerRadius::same(2), hud_color(level));
        }
    });
}

/// Вузьке вікно «завжди зверху» поруч із грою: пам'ять, CPU, GPU, пінг, режим і BOOST.
struct HudApp {
    rx: Receiver<LiveVals>,
    live: Option<LiveVals>,
    child: Option<Child>,
    boost: (bool, String),
    last_poll: Instant,
    busy: Arc<AtomicBool>,
    /// 0 «З чатом», 1 «Максимум», 2 «Ультра».
    mode: u8,
    mini: bool,
}

impl HudApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ucfg = parse_ui_cfg(&fs::read_to_string(ui_cfg_path()).unwrap_or_default());
        PAL_IDX.store(ucfg.theme, Ordering::Relaxed);
        ANIM.store(ucfg.anim, Ordering::Relaxed);
        setup_style(&cc.egui_ctx);
        let (tx, rx) = channel();
        let mut child = None;
        if let Some(exe) = tool_path("rustos_diag.exe") {
            let mut cmd = Command::new(exe);
            cmd.arg("live").stdout(Stdio::piped()).stdin(Stdio::null()).stderr(Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            if let Ok(mut c) = cmd.spawn() {
                if let Some(out) = c.stdout.take() {
                    std::thread::spawn(move || {
                        for line in BufReader::new(out).lines().map_while(Result::ok) {
                            if let Some(v) = parse_live(&line) {
                                if tx.send(v).is_err() {
                                    break;
                                }
                            }
                        }
                    });
                }
                child = Some(c);
            }
        }
        HudApp { rx, live: None, child, boost: read_boost_state(), last_poll: Instant::now(), busy: Arc::new(AtomicBool::new(false)), mode: 1, mini: false }
    }

    fn toggle_boost(&self, ctx: &egui::Context) {
        let on = self.boost.0;
        let mode = ["social", "max", "ultra"][self.mode.min(2) as usize];
        let busy = self.busy.clone();
        busy.store(true, Ordering::Relaxed);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            if let Some(exe) = tool_path("rustos_boost.exe") {
                let _ = if on { run_tool(&exe, &["off"]) } else { run_tool(&exe, &["on", "--mode", mode]) };
            }
            busy.store(false, Ordering::Relaxed);
            ctx.request_repaint();
        });
    }
}

impl Drop for HudApp {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl eframe::App for HudApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(v) = self.rx.try_recv() {
            self.live = Some(v);
        }
        if self.last_poll.elapsed() >= Duration::from_secs(1) {
            self.boost = read_boost_state();
            self.last_poll = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_millis(500));
        let busy = self.busy.load(Ordering::Relaxed);
        let mut toggle = false;
        let mut resize: Option<bool> = None;
        egui::CentralPanel::default().frame(Frame::new().fill(c_bg()).stroke(Stroke::new(1.0_f32, c_accent())).inner_margin(Margin::same(10))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Apolon-boost").size(15.0).strong().color(c_accent()));
                    ui.horizontal(|ui| {
                        dot_pulse(ui, if self.boost.0 { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { OFF_DOT }, self.boost.0);
                        ui.label(RichText::new(if self.boost.0 { "BOOST: активно" } else { "BOOST вимкнено" }).size(12.0).color(if self.boost.0 { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { c_muted() }));
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button(if self.mini { "Розгорнути" } else { "Згорнути" }).clicked() {
                        resize = Some(!self.mini);
                    }
                });
            });
            ui.add_space(6.0);
            match self.live {
                Some(v) => {
                    let (ml, cl) = (hud_mem_level(v.mem_avail_mb), hud_cpu_level(v.cpu));
                    let nl = hud_ping_level(v.ping_ms);
                    let level = ml.max(cl).max(nl);
                    let (title, sub) = hud_status(level);
                    Frame::new().fill(c_elev()).corner_radius(CornerRadius::same(r_card() / 2 + 4)).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                            ui.painter().circle_filled(r.center(), 8.0, hud_color(level));
                            ui.vertical(|ui| {
                                ui.label(RichText::new(title).size(17.0).strong().color(hud_color(level)));
                                ui.label(RichText::new(sub).size(12.5).color(c_muted()));
                            });
                        });
                    });
                    if !self.mini {
                        ui.add_space(6.0);
                        let total = if v.mem_total_mb > 0.0 { v.mem_total_mb } else { 8192.0 };
                        ui.columns(3, |c| {
                            hud_cell(&mut c[0], "Процесор", &format!("{:.0}%", v.cpu), Some(v.cpu / 100.0), cl);
                            hud_cell(&mut c[1], "Відеокарта", &format!("{:.0}%", v.gpu), Some(v.gpu / 100.0), 0);
                            hud_cell(&mut c[2], "Пам'ять", &if v.mem_avail_mb > 0.0 { format!("{:.1} ГБ", v.mem_avail_mb / 1024.0) } else { "—".to_string() }, (v.mem_avail_mb > 0.0).then(|| 1.0 - v.mem_avail_mb / total), ml);
                        });
                        ui.add_space(6.0);
                        ui.columns(3, |c| {
                            hud_cell(&mut c[0], "Мережа", &match v.ping_ms {
                                Some(p) => format!("{p:.0} мс"),
                                None => "—".to_string(),
                            }, v.ping_ms.map(|p| p / 150.0), nl);
                            hud_cell(&mut c[1], "Диск", &format!("{:.1} мс", v.disk_ms), Some(v.disk_ms / 30.0), if v.disk_ms > 20.0 { 2 } else { 0 });
                        });
                        ui.add_space(4.0);
                        ui.label(RichText::new(hud_tip(v.mem_avail_mb, v.cpu)).size(12.5).color(c_muted()));
                    }
                }
                None => {
                    ui.label(RichText::new("Збираю показники…").size(12.5).color(c_faint()));
                }
            }
            ui.add_space(6.0);
            if !self.mini {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!self.boost.0 && !busy, |ui| {
                        for (i, name) in ["З чатом", "Максимум", "Ультра"].into_iter().enumerate() {
                            let on = self.mode == i as u8;
                            let b = egui::Button::new(RichText::new(name).size(12.5).color(if on { c_on_accent() } else { c_muted() })).fill(if on { c_accent() } else { Color32::TRANSPARENT }).stroke(Stroke::new(1.0_f32, if on { c_accent() } else { c_border() })).corner_radius(CornerRadius::same(12));
                            if ui.add(b).clicked() {
                                self.mode = i as u8;
                            }
                        }
                    });
                });
                ui.add_space(4.0);
            }
            ui.add_enabled_ui(!busy, |ui| {
                if hero_button(ui, if self.boost.0 { "Вимкнути BOOST" } else { "Прискорити" }, !self.boost.0).clicked() {
                    toggle = true;
                }
            });
        });
        if toggle {
            self.toggle_boost(ctx);
        }
        if let Some(mini) = resize {
            self.mini = mini;
            let h = if mini { 150.0 } else { 380.0 };
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(300.0, h)));
        }
    }
}

fn main() -> eframe::Result<()> {
    if env::args().any(|a| a == "--hud") {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_title("Apolon-boost HUD").with_icon(app_icon()).with_inner_size([300.0, 380.0]).with_min_inner_size([260.0, 140.0]).with_always_on_top(),
            ..Default::default()
        };
        return eframe::run_native("Apolon-boost HUD", options, Box::new(|cc| Ok(Box::new(HudApp::new(cc)))));
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Apolon-boost Центр керування")
            .with_icon(app_icon())
            .with_inner_size([1000.0, 640.0])
            .with_min_inner_size([600.0, 460.0]),
        ..Default::default()
    };
    eframe::run_native("Apolon-boost Центр керування", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod tests {
    #[test]
    fn cover_uv_fills_frame_without_stretch() {
        let r = super::cover_uv(Vec2::new(460.0, 215.0), Vec2::new(170.0, 80.0));
        assert!((r.width() * 460.0 / (r.height() * 215.0) - 170.0 / 80.0).abs() < 0.01);
        let p = super::cover_uv(Vec2::new(600.0, 900.0), Vec2::new(170.0, 80.0));
        assert!((p.width() * 600.0 / (p.height() * 900.0) - 170.0 / 80.0).abs() < 0.01);
        assert!(p.min.y < 0.35 && p.max.y <= 1.0 && p.min.y >= 0.0, "постер береться ближче до верху");
        let same = super::cover_uv(Vec2::new(200.0, 100.0), Vec2::new(100.0, 50.0));
        assert_eq!((same.min.x, same.max.x, same.min.y, same.max.y), (0.0, 1.0, 0.0, 1.0));
        assert_eq!(super::cover_uv(Vec2::ZERO, Vec2::new(10.0, 10.0)).width(), 1.0);
    }

    #[test]
    fn hud_levels_and_tips() {
        assert_eq!(super::hud_mem_level(57.0), 2);
        assert_eq!(super::hud_mem_level(900.0), 1);
        assert_eq!(super::hud_mem_level(2000.0), 0);
        assert_eq!(super::hud_mem_level(0.0), 0, "0 МБ означає «невідомо»");
        assert_eq!(super::hud_cpu_level(99.0), 2);
        assert_eq!(super::hud_cpu_level(92.0), 1);
        assert_eq!(super::hud_cpu_level(50.0), 0);
        assert_eq!(super::hud_ping_level(Some(120.0)), 2);
        assert_eq!(super::hud_ping_level(Some(70.0)), 1);
        assert_eq!(super::hud_ping_level(None), 0);
        assert!(super::hud_tip(57.0, 50.0).contains("пам'яті"));
        assert!(super::hud_tip(2000.0, 99.0).contains("Процесор"));
        assert_eq!(super::hud_tip(2000.0, 50.0), "Нічого робити не потрібно.");
        assert_eq!(super::hud_status(0).0, "Усе гаразд");
        assert_eq!(super::hud_status(2).0, "Проблема");
    }

    #[test]
    fn ultra_mode_name_detected() {
        assert!(super::is_ultra_mode("Ультра (експеримент)"));
        assert!(super::is_ultra_mode("ultra"));
        assert!(!super::is_ultra_mode("Максимум"));
        assert!(!super::is_max_mode("Ультра (експеримент)"));
    }

    use super::*;

    #[test]
    fn parses_games_list_lines() {
        let t = "steam\t730\tCounter-Strike 2\r\nepic\tFortnite\tFortnite\n\nbroken line\ncustom\tD:\\g\\w3.exe\tThe Witcher 3\n";
        let g = parse_games_list(t);
        assert_eq!(g.len(), 3);
        assert_eq!(g[0], GameRow { source: "steam".into(), id: "730".into(), name: "Counter-Strike 2".into(), dir: None });
        let d = parse_games_list("steam\t730\tCS2\tD:\\Steam\\cs2\n");
        assert_eq!(d[0].dir.as_deref(), Some("D:\\Steam\\cs2"));
        assert_eq!(g[2].id, "D:\\g\\w3.exe");
    }

    #[test]
    fn parses_clean_tsv_and_defaults_safe_categories_only() {
        let t = "user_temp\t120\t10485760\t3\tТимчасові файли користувача\nshaders\t5\t2048\t0\tКеш шейдерів\nbad line\n";
        let r = parse_clean_tsv(t);
        assert_eq!(r.len(), 2);
        assert!(r[0].checked && r[0].skipped == 3 && r[0].bytes == 10485760);
        assert!(!r[1].checked, "кеш шейдерів не вибираємо за замовчуванням");
    }

    #[test]
    fn summary_finds_bottleneck_line() {
        assert_eq!(summarize_report(""), "Записів ще немає. Запустіть запис на вкладці «Діагностика».");
        assert!(summarize_report("Звіт\nВузьке місце: диск\nінше").contains("диск"));
        assert_eq!(summarize_report("\nперший рядок\nдругий"), "перший рядок");
    }

    #[test]
    fn live_line_parses() {
        let v = parse_live("L\t23\t87\t1024\t8192\t3.4\n").unwrap();
        assert_eq!(v, LiveVals { cpu: 23.0, gpu: 87.0, mem_avail_mb: 1024.0, mem_total_mb: 8192.0, disk_ms: 3.4, ping_ms: None, jitter_ms: None, loss_pct: None, clock_pct: None });
        let c = parse_live("L\t90\t50\t1000\t8192\t2\t30\t3\t0\t62").unwrap();
        assert_eq!(c.clock_pct, Some(62.0));
        assert!(clock_verdict(c.cpu, c.clock_pct).is_some());
        assert!(clock_verdict(40.0, Some(60.0)).is_none(), "на холостому ходу просідання нормальне");
        assert!(clock_verdict(95.0, Some(104.0)).is_none());
        assert!(clock_verdict(95.0, None).is_none());
        let d = parse_live("L\t1\t2\t3\t4\t5\t-\t-\t0\t-").unwrap();
        assert_eq!(d.clock_pct, None);
        let n = parse_live("L\t23\t87\t1024\t8192\t3.4\t41\t6\t7").unwrap();
        assert_eq!((n.ping_ms, n.jitter_ms, n.loss_pct), (Some(41.0), Some(6.0), Some(7.0)));
        let dash = parse_live("L\t1\t2\t3\t4\t5\t-\t-\t100").unwrap();
        assert_eq!((dash.ping_ms, dash.loss_pct), (None, Some(100.0)));
        assert!(parse_live("X\t1\t2\t3\t4\t5").is_none());
        assert!(parse_live("L\t1\t2").is_none());
        assert!(parse_live("L\ta\t2\t3\t4\t5").is_none());
    }

    #[test]
    fn max_mode_recognised_by_key_and_display_name() {
        assert!(is_max_mode("max"));
        assert!(is_max_mode("Максимум"));
        assert!(is_max_mode(" МАКСИМУМ "));
        assert!(!is_max_mode("З чатом"));
        assert!(!is_max_mode("social"));
        assert!(!is_max_mode(""));
    }

    #[test]
    fn advice_tsv_parses() {
        let t = "R\tclose\tOneDrive.exe\t1\t90\t0.2\tсинхронізація OneDrive\nмусор\nR\ttrim\tchrome.exe\t12\t1500\t0.0\tфонова\n";
        let rows = parse_advice_tsv(t);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "OneDrive.exe");
        assert_eq!(rows[1].count, 12);
        assert!(!rows[0].checked);
    }

    #[test]
    fn cfg_add_merges_without_duplicates() {
        let names = vec!["OneDrive.exe".to_string(), "Teams.exe".to_string()];
        let a = cfg_add_names("", "max", "close", &names);
        assert_eq!(a, "max.close=OneDrive.exe,Teams.exe\n");
        let b = cfg_add_names("social.trim=a.exe\nmax.close = onedrive.exe, X.exe\n", "max", "close", &names);
        assert_eq!(b, "social.trim=a.exe\nmax.close=onedrive.exe,X.exe,Teams.exe\n");
        let c = cfg_add_names("\u{feff}social.close=Y.exe", "social", "close", &["y.exe".to_string()]);
        assert_eq!(c, "social.close=Y.exe\n");
    }

    fn meta(game: &str, boost: &str, dur: f32, mem_min: f32, freezes: u32, start: u64) -> SessionMeta {
        SessionMeta { start_ms: start, game: game.into(), boost: boost.into(), mode: String::new(), cfg: String::new(), dur, mem_min, mem_avg: mem_min + 300.0, cpu: 80.0, freezes, frames: 0, fps: 0.0, low1: 0.0, vram: 0.0, ping: 0.0, jitter: 0.0, loss: 0.0, faults: -1.0, disk_ms: 0.0, mem_top: Vec::new() }
    }

    fn ses(game: &str, boost: &str, mode: &str, mem: f32, low: f32, fz: u32, t: u64) -> SessionMeta {
        SessionMeta { start_ms: t, game: game.into(), boost: boost.into(), mode: mode.into(), cfg: String::new(), dur: 600.0, mem_min: mem, mem_avg: mem + 300.0, cpu: 60.0, freezes: fz, frames: 1000, fps: low * 1.6, low1: low, vram: 0.0, ping: 0.0, jitter: 0.0, loss: 0.0, faults: -1.0, disk_ms: 0.0, mem_top: Vec::new() }
    }

    #[test]
    fn advice_waits_for_data_and_offers_safe_actions() {
        let few = vec![ses("cs2.exe", "on", "Максимум", 1500.0, 40.0, 0, 1)];
        assert!(advise_game(&few, "cs2.exe", Some("max"))[0].text.contains("замало"));
        let mut v = vec![];
        for i in 0..3 {
            v.push(ses("TslGame.exe", "on", "Максимум", 1500.0, 30.0, 5, i));
            v.push(ses("TslGame.exe", "off", "", 1500.0, 40.0, 1, 10 + i));
        }
        assert_eq!(advise_game(&v, "TslGame.exe", Some("max"))[0].set_mode, Some("social"));
        assert_eq!(advise_game(&v, "TslGame.exe", None)[0].set_mode, None);
        let mut g: Vec<SessionMeta> = (0..3).map(|i| ses("x.exe", "off", "", 3000.0, 40.0, 0, i)).collect();
        g[1].vram = 97.0;
        assert!(advise_game(&g, "x.exe", None).iter().any(|a| a.text.contains("Відеопам'ять заповнена на 97%")));
        let mut m = vec![];
        for i in 0..2 {
            m.push(ses("cs2.exe", "on", "Максимум", 1500.0, 50.0, 0, i));
            m.push(ses("cs2.exe", "on", "З чатом", 1500.0, 40.0, 0, 5 + i));
        }
        m.push(ses("cs2.exe", "off", "", 1500.0, 40.0, 0, 20));
        assert!(advise_game(&m, "cs2.exe", Some("social")).iter().any(|a| a.set_mode == Some("max")));
        assert!(advise_game(&m, "cs2.exe", Some("max")).iter().all(|a| a.set_mode.is_none()));
    }

    #[test]
    fn meta_parses() {
        let t = "start_ms=5\ngame=TslGame.exe\nboost=on\nboost_mode=Максимум\nduration_s=300\nmem_min_mb=535\nmem_avg_mb=900\ncpu_avg=70.5\nfreezes=2\nframes=0\navg_fps=0\nlow1_fps=0\n";
        let m = parse_meta(t).unwrap();
        assert_eq!((m.game.as_str(), m.boost.as_str(), m.freezes), ("TslGame.exe", "on", 2));
        assert!(parse_meta("game=x\n").is_none());
    }

    #[test]
    fn compare_groups_by_game_and_skips_short_and_partial() {
        let all = vec![
            meta("TslGame.exe", "on", 300.0, 600.0, 1, 10),
            meta("TslGame.exe", "on", 300.0, 500.0, 3, 11),
            meta("TslGame.exe", "off", 600.0, 250.0, 6, 12),
            meta("TslGame.exe", "partial", 600.0, 100.0, 9, 13),
            meta("TslGame.exe", "on", 30.0, 1.0, 50, 14), // закороткий
            meta("cs2.exe", "off", 400.0, 400.0, 2, 5),
        ];
        let c = compare_by_game(&all);
        assert_eq!(c.len(), 2);
        let (g, on, off) = &c[0];
        assert_eq!(g, "TslGame.exe");
        let on = on.as_ref().unwrap();
        assert_eq!(on.n, 2);
        assert!((on.mem_min - 550.0).abs() < 0.1);
        assert!(!on.freezes_known, "без кадрів смикання невідомі, а не нульові");
        assert_eq!(off.as_ref().unwrap().n, 1);
        assert!(c[1].1.is_none() && c[1].2.is_some(), "cs2: лише без BOOST");
    }

    #[test]
    fn startup_tsv_parses() {
        let t = "hkcu|OneDrive\t0\tOneDrive\t\"C:\\x\\OneDrive.exe\" /background\t90\tsuggest\tсинхронізація OneDrive\nbad line\nhklm|Rtk\t1\tRtk\tC:\\r.exe\t\tkeep\tдрайвер\n";
        let r = parse_startup_tsv(t);
        assert_eq!(r.len(), 2);
        assert!(!r[0].enabled);
        assert_eq!(r[0].mem_mb, Some(90.0));
        assert_eq!(r[1].mem_mb, None);
        assert_eq!(r[1].hint, "keep");
    }

    #[test]
    fn epoch_formats_as_utc_date() {
        assert_eq!(fmt_epoch_utc(0), "1970-01-01 00:00");
        assert_eq!(fmt_epoch_utc(951_782_400 + 3_661), "2000-02-29 01:01");
        assert_eq!(fmt_epoch_utc(1_796_292_000), "2026-12-03 10:00");
    }

    #[test]
    fn tasklist_matches_whole_names_only() {
        let t = "\"System\",\"4\",\"Services\",\"0\",\"1 K\"\r\n\"RustOS_Hotkey.exe\",\"812\",\"Console\",\"1\",\"3 K\"\r\n";
        assert!(tasklist_has(t, "rustos_hotkey.exe"));
        assert!(!tasklist_has(t, "hotkey.exe"));
        assert!(!tasklist_has("", "x.exe"));
        assert!(!tasklist_has("INFO: no tasks\r\n", "x.exe"));
    }

    #[test]
    fn tail_keeps_last_non_empty_lines() {
        assert_eq!(tail_lines("a\n\nb\nc\n", 2), vec!["b".to_string(), "c".to_string()]);
        assert_eq!(tail_lines("", 5), Vec::<String>::new());
    }

    #[test]
    fn passport_contains_sections_and_counts() {
        let c = vec![chk(Level::Ok, "A", "ok"), chk(Level::Warn, "B", "careful"), chk(Level::Fail, "C", "bad")];
        assert_eq!(count_levels(&c), (1, 1, 1));
        let p = build_passport(&c, "CPU: x", "", &["[t] подія".to_string()], &[]);
        assert!(p.contains("добре 1, увага 1, помилки 1"));
        assert!(p.contains("[ПОМИЛКА] C: bad"));
        assert!(p.contains("CPU: x"));
        assert!(p.contains("(порожньо, стандартні правила)"));
        assert!(p.contains("[t] подія"));
    }

    #[test]
    fn game_profiles_roundtrip() {
        let base = "social.throttle=a.exe\ngame:TslGame.exe.mode=social\ngame:TslGame.exe.game_priority=high\n";
        let ps = parse_game_profiles(base);
        assert_eq!(ps, vec![GameProfile { game: "TslGame.exe".into(), mode: "social".into(), prio: "high".into(), core0: false, purge: false, io: false, extra: vec![] }]);
        let n = cfg_set_game_profile(base, "tslgame.exe", "max", "", true, false, false);
        assert!(parse_game_profiles(&n)[0].core0 && !parse_game_profiles(&n)[0].purge);
        assert!(n.contains("social.throttle=a.exe"));
        assert!(!n.contains("high"));
        assert_eq!(parse_game_profiles(&n)[0].mode, "max");
        assert_eq!(parse_game_profiles(&n).len(), 1);
        let two = cfg_set_game_profile(&n, "cs2.exe", "social", "above", false, true, false);
        assert_eq!(parse_game_profiles(&two).len(), 2);
        let back = cfg_remove_game_profile(&two, "CS2.exe");
        assert_eq!(parse_game_profiles(&back).len(), 1);
        assert!(back.contains("social.throttle=a.exe"));
        assert_eq!(cfg_remove_game_profile("", "x.exe"), "");
    }

    #[test]
    fn ui_helpers_alerts_verdict_and_graph_hover() {
        assert_eq!(alerts_label(1), "1 зауваження");
        assert_eq!(alerts_label(2), "2 зауваження");
        assert_eq!(alerts_label(5), "5 зауважень");
        assert_eq!(alerts_label(12), "12 зауважень");
        assert_eq!(alerts_label(22), "22 зауваження");
        let l = vec![(Level::Ok, "a".to_string()), (Level::Warn, "b".to_string()), (Level::Fail, "c".to_string())];
        assert_eq!(top_verdict(&l).unwrap().1, "c");
        assert_eq!(top_verdict(&l[..2]).unwrap().1, "b");
        assert_eq!(top_verdict(&l[..1]).unwrap().1, "a");
        assert!(top_verdict(&[]).is_none());
        let h = vec![(0.0, 1000.0_f32, 10.0_f32), (100.0, 2000.0, 20.0), (300.0, 3000.0, 30.0)];
        let (ago, m, _) = hist_at(h.iter().copied(), 300.0, 300.0, 1.0).unwrap();
        assert!(ago < 0.01 && m == 3000.0);
        let (ago, m, _) = hist_at(h.iter().copied(), 300.0, 300.0, 0.0).unwrap();
        assert!((ago - 300.0).abs() < 0.01 && m == 1000.0);
        assert_eq!(hist_at(h.iter().copied(), 300.0, 300.0, 0.5).unwrap().1, 2000.0);
        assert!(hist_at(std::iter::empty(), 0.0, 300.0, 0.5).is_none());
        assert_eq!((fmt_ago(0.5), fmt_ago(30.0), fmt_ago(150.0)), ("зараз".into(), "30 с тому".into(), "2.5 хв тому".into()));
    }

    #[test]
    fn hardware_parse_and_advice() {
        let out = "S\t2\t32\nM\t8\t2666\t2400\t26\tDIMM A1\nD\tPatriot P210\tSSD\tSATA\t238\tHealthy\t\t\t1200\nD\tOld\tHDD\tSATA\t931\tWarning\t85\t72\t9000\n";
        let h = parse_hw(out);
        assert_eq!((h.slots, h.max_gb, h.mods.len(), h.disks.len()), (2, 32, 1, 2));
        let a = mem_advice(&h).join(" | ");
        assert!(a.contains("Вільних слотів: 1") && a.contains("DDR4 на 8 ГБ") && a.contains("вийде 16 ГБ"), "{a}");
        assert!(a.contains("одноканальний") && a.contains("XMP"), "{a}");
        assert_eq!(disk_advice(&h.disks[0]), None);
        let w = disk_advice(&h.disks[1]).unwrap();
        assert!(w.contains("Warning") && w.contains("85%") && w.contains("72"), "{w}");
        assert_eq!(h.disks[0].wear, None);
        // два однакові модулі: схоже на двоканальний, слотів немає
        let h2 = parse_hw("S\t2\t32\nM\t4\t2400\t2400\t26\tA\nM\t4\t2400\t2400\t26\tB\n");
        let a2 = mem_advice(&h2).join(" | ");
        assert!(a2.contains("усі слоти зайняті") && a2.contains("двоканальний") && !a2.contains("XMP"), "{a2}");
        assert_eq!(mem_advice(&HwInfo::default()).len(), 1);
    }

    #[test]
    fn profile_editor_helpers() {
        let tl = "\"TslGame.exe\",\"100\",\"Console\",\"1\",\"5 000 000 K\"\n\"chrome.exe\",\"1\",\"Console\",\"1\",\"900 000 K\"\n\"svchost.exe\",\"2\",\"Services\",\"0\",\"900 000 K\"\n\"tiny.exe\",\"3\",\"Console\",\"1\",\"10 000 K\"\n\"rustos_center.exe\",\"4\",\"Console\",\"1\",\"800 000 K\"\n";
        let c = game_candidates(&parse_tasklist_mem(tl));
        let names: Vec<&str> = c.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, vec!["TslGame.exe", "chrome.exe"], "{names:?}");
        let existing = parse_game_profiles("game:cs2.exe.mode=max\ngame:cs2.exe.trim_all=false\n");
        let p = editor_profile("CS2.exe", true, 1, false, false, true, &existing);
        assert_eq!((p.mode.as_str(), p.prio.as_str(), p.io), ("max", "above", true));
        assert_eq!(p.extra, vec![("trim_all".to_string(), "false".to_string())]);
        let chips = profile_chips(&p).join(" · ");
        assert!(chips.contains("Максимум") && chips.contains("вище звичайного") && chips.contains("обрізання"), "{chips}");
        assert!(editor_profile("new.exe", false, 0, false, false, false, &existing).extra.is_empty());
        assert!(PROFILE_TEMPLATES.iter().all(|t| t.3 <= 3) && GAME_PRESETS.iter().all(|g| g.1.ends_with(".exe")));
    }

    #[test]
    fn steam_art_lookup_and_tiles() {
        let root = std::env::temp_dir().join(format!("rustos-art-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let lc = root.join("appcache").join("librarycache");
        fs::create_dir_all(lc.join("730").join("abc123")).unwrap();
        fs::create_dir_all(lc.join("578080")).unwrap();
        fs::write(lc.join("730").join("abc123").join("header.jpg"), b"x").unwrap();
        fs::write(lc.join("578080").join("header.jpg"), b"x").unwrap();
        fs::write(lc.join("440_header.jpg"), b"x").unwrap();
        assert!(find_steam_art(&root, "730").unwrap().ends_with("abc123/header.jpg") || find_steam_art(&root, "730").unwrap().ends_with("abc123\\header.jpg"));
        assert!(find_steam_art(&root, "578080").is_some() && find_steam_art(&root, "440").is_some());
        assert!(find_steam_art(&root, "999").is_none());
        let _ = fs::remove_dir_all(&root);
        assert_eq!(steam_appid("steam", "steam:730").as_deref(), Some("730"));
        assert_eq!(steam_appid("steam", "578080").as_deref(), Some("578080"));
        assert_eq!(steam_appid("epic", "steam:730"), None);
        assert_eq!(steam_appid("steam", "steam:abc"), None);
        assert_eq!(tile_color("PUBG"), tile_color("pubg"));
        assert_ne!(tile_color("PUBG"), tile_color("Dota 2"));
        assert_eq!((tile_letter("  [x] cs2"), tile_letter("---")), ("X".to_string(), "?".to_string()));
        let reg = "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\r\n    SteamPath    REG_SZ    c:/program files (x86)/steam\r\n";
        assert_eq!(parse_reg_sz(reg, "SteamPath").as_deref(), Some("c:/program files (x86)/steam"));
        assert_eq!(parse_reg_sz(reg, "Other"), None);
    }

    #[test]
    fn boost_effect_verdicts() {
        let base = Agg { n: 3, mem_min: 300.0, mem_avg: 900.0, cpu: 90.0, freezes_per_10min: 10.0, freezes_known: true, fps: Some(75.0), low1: Some(35.0), faults: None, disk_ms: None };
        // шум не рахується ефектом
        let noise = Agg { mem_min: 380.0, fps: Some(76.0), low1: Some(36.0), freezes_per_10min: 9.5, ..base.clone() };
        let e = boost_effect(&noise, &base);
        assert_eq!((e.kind, e.firm), (EffectKind::Neutral, true));
        assert!(e.text.contains("Різниці не видно"));
        // помітне покращення за кількома ознаками
        let better = Agg { mem_min: 520.0, fps: Some(82.0), low1: Some(42.0), freezes_per_10min: 4.0, ..base.clone() };
        let e = boost_effect(&better, &base);
        assert_eq!(e.kind, EffectKind::Helps);
        assert!(e.text.contains("220 МБ") && e.text.contains("FPS +9%") && e.text.contains("1% low +20%") && e.text.contains("смикань менше на 6"), "{}", e.text);
        // лише пам'ять (будь-який знак) не дає висновку
        let mem_worse = Agg { mem_min: 100.0, ..base.clone() };
        let e = boost_effect(&mem_worse, &base);
        assert_eq!(e.kind, EffectKind::Neutral);
        assert!(e.text.contains("лише одна ознака") && e.text.contains("менше на 200 МБ"), "{}", e.text);
        let e = boost_effect(&Agg { mem_min: 800.0, ..base.clone() }, &base);
        assert_eq!(e.kind, EffectKind::Neutral);
        // FPS гірше: висновок «гірше»
        let worse = Agg { fps: Some(60.0), low1: Some(25.0), ..base.clone() };
        let e = boost_effect(&worse, &base);
        assert_eq!(e.kind, EffectKind::Hurts);
        assert!(e.text.contains("FPS -20%") && e.text.contains("З чатом"), "{}", e.text);
        // змішано
        let mixed = Agg { mem_min: 600.0, fps: Some(60.0), ..base.clone() };
        let e = boost_effect(&mixed, &base);
        assert_eq!(e.kind, EffectKind::Neutral);
        assert!(e.text.starts_with("Змішано"), "{}", e.text);
        // один запис з боку: висновку немає
        let one = Agg { n: 1, fps: Some(40.0), ..base.clone() };
        let e = boost_effect(&one, &base);
        assert_eq!((e.kind, e.firm, e.n), (EffectKind::Neutral, false, 1));
        assert!(e.text.starts_with("Замало записів"), "{}", e.text);
        // без кадрів смикання й FPS не порівнюються; лише пам'ять: не висновок
        let nf = Agg { freezes_known: false, fps: None, low1: None, ..base.clone() };
        let e = boost_effect(&Agg { mem_min: 600.0, ..nf.clone() }, &nf);
        assert_eq!(e.kind, EffectKind::Neutral);
        assert!(!e.text.contains("FPS і смикання цього не підтверджують.") || e.text.contains("лише одна ознака"));
    }

    #[test]
    fn saving_profile_keeps_manual_fields() {
        let base = "game:TslGame.exe.mode=max\ngame:TslGame.exe.trim_all=false\ngame:TslGame.exe.game_priority=high\nsocial.throttle=a.exe\n";
        let n = cfg_set_game_profile(base, "TslGame.exe", "social", "above", false, false, true);
        let p = &parse_game_profiles(&n)[0];
        assert_eq!((p.mode.as_str(), p.prio.as_str(), p.io), ("social", "above", true));
        assert_eq!(p.extra, vec![("trim_all".to_string(), "false".to_string())], "trim_all вціліло");
        assert!(n.contains("social.throttle=a.exe") && !n.contains("high"));
        assert_eq!(n.matches("trim_all").count(), 1);
        // повторне збереження нічого не дублює
        let n2 = cfg_set_game_profile(&n, "TslGame.exe", "social", "above", false, false, true);
        assert_eq!(n2.lines().count(), n.lines().count());
        // видалення профілю прибирає все, в тому числі ручні поля
        assert!(!cfg_remove_game_profile(&n, "tslgame.exe").contains("trim_all"));
        let chips = profile_chips(p);
        assert!(chips.contains(&"обрізання пам'яті всіх: ні".to_string()) && chips[0] == "З чатом");
        assert_eq!((prio_index("above"), prio_index("high"), prio_index("off"), prio_index("")), (1, 2, 3, 0));
    }

    #[test]
    fn variants_need_two_configs() {
        let mk = |start: u64, cfg: &str, fps: f32| {
            let mut m = meta("PUBG", "on", 600.0, 400.0, 1, start);
            m.cfg = cfg.into();
            m.mode = "Максимум".into();
            m.frames = 100;
            m.fps = fps;
            m
        };
        let one = vec![mk(1, "prio=high", 40.0), mk(2, "prio=high", 42.0)];
        assert!(compare_variants(&one).is_empty());
        let two = vec![mk(1, "prio=high", 40.0), mk(2, "prio=above", 44.0), mk(3, "prio=above", 46.0)];
        let r = compare_variants(&two);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].1.len(), 2);
        let above = r[0].1.iter().find(|(k, _)| k.contains("вище звичайного")).unwrap();
        assert_eq!(above.1.n, 2);
        assert!((above.1.fps.unwrap() - 45.0).abs() < 0.01);
    }

    #[test]
    fn alerts_report_missing_hotkey_and_lasso() {
        let none = "\"System\",\"4\"\r\n";
        let a = alerts_from_tasklist(none, true);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].fix, Some(Fix::StartHotkey));
        assert!(alerts_from_tasklist(none, false).is_empty(), "без встановленої гарячої клавіші не лякаємо");
        let both = "\"rustos_hotkey.exe\",\"1\"\r\n\"ProcessLasso.exe\",\"2\"\r\n";
        let b = alerts_from_tasklist(both, true);
        assert_eq!(b.len(), 1);
        assert!(b[0].text.contains("Process Lasso"));
    }

    #[test]
    fn zoom_parses_clamps_and_steps() {
        assert_eq!(parse_zoom(""), 1.0);
        assert_eq!(parse_zoom("zoom=1.2\n"), 1.2);
        assert_eq!(parse_zoom("zoom=9"), 1.6);
        assert_eq!(parse_zoom("zoom=0.1"), 0.8);
        assert_eq!(parse_zoom("zoom=abc"), 1.0);
        assert_eq!(step_zoom(1.0, 0.1), 1.1);
        assert_eq!(step_zoom(1.6, 0.1), 1.6);
        assert_eq!(step_zoom(0.8, -0.1), 0.8);
        assert_eq!(step_zoom(1.1, -0.1), 1.0);
    }

    #[test]
    fn tiles_reflect_live_values() {
        let v = LiveVals { cpu: 95.0, gpu: 60.0, mem_avail_mb: 400.0, mem_total_mb: 8192.0, disk_ms: 3.0, ping_ms: Some(40.0), jitter_ms: Some(5.0), loss_pct: Some(0.0), clock_pct: Some(100.0) };
        let t = tiles_from_live(&v);
        assert_eq!(t.len(), 5);
        assert!(t[0].hot && t[0].value == "95%" && t[0].sub.contains("100%"));
        assert!(!t[1].hot);
        assert!(t[2].hot, "мало вільної пам'яті");
        assert!(!t[3].hot);
        assert!(!t[4].hot && t[4].value == "40 мс" && t[4].sub == "джиттер 5 мс, втрати 0%");
        let none = LiveVals { ping_ms: None, jitter_ms: None, loss_pct: None, clock_pct: None, cpu: 10.0, mem_avail_mb: 4000.0, ..v };
        let n = tiles_from_live(&none);
        assert_eq!(n[4].value, "…");
        assert!(!n[0].hot && n[0].sub.is_empty() && !n[2].hot);
        let down = LiveVals { loss_pct: Some(100.0), ..none };
        assert!(tiles_from_live(&down)[4].hot);
    }

    #[test]
    fn same_game_under_two_names_is_one_group() {
        assert_eq!(canon_game("cs2.exe"), canon_game("Counter-Strike 2"));
        assert_eq!(canon_game("TslGame.exe"), canon_game("PUBG: BATTLEGROUNDS"));
        assert_ne!(canon_game("cs2.exe"), canon_game("TslGame.exe"));
        let a = meta("cs2.exe", "on", 600.0, 500.0, 0, 3);
        let b = meta("Counter-Strike 2", "on", 600.0, 900.0, 0, 2);
        let c = meta("Counter-Strike 2", "off", 600.0, 400.0, 0, 1);
        let r = compare_by_game(&[a, b, c]);
        assert_eq!(r.len(), 1, "{r:?}");
        assert_eq!(r[0].0, "Counter-Strike 2");
        assert_eq!(r[0].1.as_ref().unwrap().n, 2);
    }

    #[test]
    fn variant_labels_show_only_differences() {
        let keys = vec![
            ("Максимум".to_string(), "prio=high core0=0 purge=0 eco=1".to_string()),
            ("Максимум".to_string(), "prio=high core0=1 purge=0 eco=1".to_string()),
            ("Максимум".to_string(), "prio=high core0=0 purge=1 eco=1".to_string()),
        ];
        let l = variant_labels(&keys);
        assert_eq!(l[0], "фон на всіх ядрах, без очищення кешу");
        assert_eq!(l[1], "фон на ядро 0, без очищення кешу");
        assert_eq!(l[2], "фон на всіх ядрах, очищення кешу");
    }

    #[test]
    fn verdict_reads_plainly() {
        let mut m = meta("PUBG", "on", 600.0, 162.0, 0, 5);
        m.frames = 1000;
        m.fps = 74.0;
        m.low1 = 30.0;
        m.freezes = 278;
        m.dur = 600.0;
        let v = verdict_lines(&m);
        assert_eq!(v[0].0, Level::Fail, "162 МБ це нестача");
        assert_eq!(v[1].0, Level::Warn, "1% low < половини середнього");
        assert_eq!(v[2].0, Level::Fail);
        m.mem_min = 3000.0;
        m.low1 = 60.0;
        m.freezes = 2;
        let g = verdict_lines(&m);
        assert!(g.iter().all(|(l, _)| *l == Level::Ok), "{g:?}");
        m.frames = 0;
        assert_eq!(verdict_lines(&m)[1].0, Level::Warn);
    }

    #[test]
    fn next_step_guides_by_session_counts() {
        assert!(next_step(&[], false).contains("2 хвилини"));
        let mut v = vec![meta("G", "off", 600.0, 900.0, 0, 1)];
        assert!(next_step(&v, false).contains("1 з 3"));
        v.push(meta("G", "off", 600.0, 900.0, 0, 2));
        v.push(meta("G", "off", 600.0, 900.0, 0, 3));
        assert!(next_step(&v, false).contains("з BOOST: 0 з 3"));
        for i in 4..7 {
            v.push(meta("G", "on", 600.0, 900.0, 0, i));
        }
        assert!(next_step(&v, true).contains("Порівняння"));
    }

    #[test]
    fn last_session_skips_short_and_picks_newest() {
        let a = meta("A", "on", 600.0, 500.0, 0, 10);
        let b = meta("B", "off", 600.0, 500.0, 0, 20);
        let short = meta("C", "on", 30.0, 500.0, 0, 30);
        let all = vec![a, b, short];
        assert_eq!(last_session(&all).unwrap().game, "B");
        assert!(last_session(&[]).is_none());
        assert!(session_caption(&all[1]).contains("без BOOST"));
    }

    #[test]
    fn toast_error_detection_and_gradient() {
        assert!(toast_is_error("Не вдалося запустити гарячу клавішу: щось"));
        assert!(toast_is_error("rustos_hotkey.exe не знайдено"));
        assert!(!toast_is_error("Профіль TslGame.exe збережено"));
        let a = Color32::from_rgb(0, 100, 200);
        let b = Color32::from_rgb(200, 100, 0);
        assert_eq!(lerp_color(a, b, 0.0), a);
        assert_eq!(lerp_color(a, b, 1.0), b);
        assert_eq!(lerp_color(a, b, 0.5), Color32::from_rgb(100, 100, 100));
        assert_eq!(lerp_color(a, b, 9.0), b);
    }

    #[test]
    fn game_name_normalized_and_io_profile() {
        assert_eq!(normalize_game_name("  TslGame ").as_deref(), Some("TslGame.exe"));
        assert_eq!(normalize_game_name("cs2.EXE").as_deref(), Some("cs2.EXE"));
        assert_eq!(normalize_game_name(""), None);
        assert_eq!(normalize_game_name("a=b"), None);
        assert_eq!(normalize_game_name("a\\b"), None);
        let t = cfg_set_game_profile("", "x.exe", "max", "", false, false, true);
        assert!(t.contains("background_io=true"));
        assert!(parse_game_profiles(&t)[0].io);
        assert!(!parse_game_profiles(&cfg_set_game_profile("", "x.exe", "max", "", false, false, false))[0].io);
        assert_eq!(humanize_token("io=1"), "низький пріоритет диска для фону");
    }

    #[test]
    fn tasklist_mem_aggregates_and_sorts() {
        let out = "\"brave.exe\",\"100\",\"Console\",\"1\",\"500 000 K\"\n\"brave.exe\",\"101\",\"Console\",\"1\",\"300\u{a0}000 K\"\n\"notepad.exe\",\"5\",\"Console\",\"1\",\"10,240 K\"\n\"bad line\"\n";
        let v = parse_tasklist_mem(out);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], Hog { name: "brave.exe".into(), mb: 488 + 292, count: 2 });
        assert_eq!(v[1].mb, 10);
    }

    #[test]
    fn hog_deny_protects_system_game_and_own_tools() {
        assert!(!hog_closable("explorer.exe", None));
        assert!(!hog_closable("RuSTOS_boost.exe", None));
        assert!(!hog_closable("TslGame.exe", None));
        assert!(!hog_closable("mygame.exe", Some("MyGame.exe")));
        assert!(hog_closable("brave.exe", Some("cs2.exe")));
    }

    #[test]
    fn reg_dword_and_preflight() {
        let o = "\nHKEY_CURRENT_USER\\X\n    AppCaptureEnabled    REG_DWORD    0x1\n";
        assert_eq!(reg_dword(o, "AppCaptureEnabled"), Some(1));
        assert_eq!(reg_dword(o, "Other"), None);
        let c = preflight_checks("\"Overwolf.exe\",\"1\",\"C\",\"1\",\"1 K\"", Some(0), Some(1), "GUID: 381b4222-f694-41f0-9685-ff5bb260df2e", Some(1200.0));
        assert_eq!(c.iter().filter(|x| x.level == Level::Warn).count(), 5);
        let ok = preflight_checks("", None, None, "x 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", Some(5000.0));
        assert!(ok.iter().all(|x| x.level == Level::Ok), "{ok:?}");
    }

    #[test]
    fn variant_advice_needs_data_and_margin() {
        let a = |n, low: Option<f32>, mem| Agg { n, mem_min: mem, mem_avg: mem, cpu: 80.0, freezes_per_10min: 0.0, freezes_known: true, fps: low, low1: low, faults: None, disk_ms: None };
        let few = vec![("A".to_string(), a(1, Some(30.0), 500.0)), ("B".to_string(), a(2, Some(40.0), 900.0))];
        assert!(variant_advice(&few).unwrap().contains("щонайменше по 2"));
        let close = vec![("A".to_string(), a(3, Some(30.0), 500.0)), ("B".to_string(), a(2, Some(30.5), 500.0))];
        assert!(variant_advice(&close).unwrap().contains("похибки"));
        let clear = vec![("A".to_string(), a(3, Some(30.0), 500.0)), ("B".to_string(), a(2, Some(40.0), 500.0))];
        let t = variant_advice(&clear).unwrap();
        assert!(t.contains("Кращий варіант: B") && t.contains("33%"), "{t}");
        let nofps = vec![("A".to_string(), a(3, None, 500.0)), ("B".to_string(), a(3, None, 900.0))];
        assert!(variant_advice(&nofps).unwrap().contains("Кращий варіант: B"));
    }

    #[test]
    fn hist_keeps_five_minutes_and_spaces_samples() {
        let mut h = std::collections::VecDeque::new();
        hist_push(&mut h, 0.0, 1000.0, 10.0);
        hist_push(&mut h, 1.0, 900.0, 10.0);
        assert_eq!(h.len(), 1, "частіше ніж раз на 2 с не пишемо");
        for i in 1..=200 {
            hist_push(&mut h, i as f64 * 2.0, 1000.0, 10.0);
        }
        assert!(h.front().unwrap().0 >= 400.0 - HIST_SPAN_S - 0.001 && h.back().unwrap().0 == 400.0);
        assert!(h.len() <= 152);
    }

    #[test]
    fn growth_notes_only_for_closable_big_growth() {
        let hog = |n: &str, mb| Hog { name: n.into(), mb, count: 1 };
        let old = vec![hog("brave.exe", 900), hog("explorer.exe", 200), hog("tslgame.exe", 3000), hog("small.exe", 100)];
        let new = vec![hog("brave.exe", 1500), hog("explorer.exe", 1200), hog("tslgame.exe", 4800), hog("small.exe", 700)];
        let n = growth_notes(&old, &new, Some("TslGame.exe"));
        assert_eq!(n.len(), 1, "{n:?}");
        assert!(n[0].contains("brave.exe") && n[0].contains("900") && n[0].contains("1500"));
        assert!(growth_notes(&old, &[hog("brave.exe", 1100)], None).is_empty(), "приріст менше 400 МБ");
    }

    #[test]
    fn trend_series_orders_and_filters() {
        let mk = |start: u64, mem: f32, fr: u32, dur: f32, game: &str| SessionMeta {
            start_ms: start, game: game.into(), boost: "on".into(), mode: "max".into(), cfg: String::new(), dur, mem_min: mem, mem_avg: mem, cpu: 50.0, freezes: fr, frames: 0, fps: 0.0, low1: 0.0, vram: 0.0, ping: 0.0, jitter: 0.0, loss: 0.0, faults: -1.0, disk_ms: 0.0, mem_top: Vec::new(),
        };
        let all = vec![mk(3, 300.0, 10, 600.0, "TslGame.exe"), mk(1, 100.0, 0, 600.0, "TslGame.exe"), mk(2, 50.0, 5, 30.0, "TslGame.exe"), mk(4, 999.0, 1, 600.0, "cs2.exe"), mk(5, 500.0, 60, 600.0, "TslGame.exe")];
        let v = trend_series(&all, "TslGame.exe", 8);
        assert_eq!(v.len(), 3);
        assert_eq!(v.iter().map(|x| x.0).collect::<Vec<_>>(), vec![100.0, 300.0, 500.0]);
        assert!(v.iter().all(|x| x.1.is_none()), "кадрів немає: смикання не виміряно");
        assert_eq!(trend_series(&all, "TslGame.exe", 2).len(), 2);
    }

    #[test]
    fn freezes_only_counted_with_frames() {
        let mk = |frames: u32, freezes: u32| {
            let mut m = meta("g.exe", "on", 600.0, 500.0, freezes, 1);
            m.frames = frames;
            m.fps = 60.0;
            m.low1 = 40.0;
            m
        };
        let a = mk(1000, 6);
        let b = mk(0, 50);
        let g = aggregate(&[&a, &b]).unwrap();
        assert!(g.freezes_known);
        assert!((g.freezes_per_10min - 6.0).abs() < 0.01, "сеанс без кадрів не враховується: {}", g.freezes_per_10min);
        assert!(!aggregate(&[&b]).unwrap().freezes_known);
        assert!(agg_line(&aggregate(&[&b]).unwrap()).contains("не виміряно"));
        let v = verdict_lines(&b);
        assert!(v.iter().all(|(_, t)| !t.contains("Смикань мало")), "{v:?}");
        let t = trend_series(&[a.clone(), b.clone()], "g.exe", 8);
        assert_eq!(t.len(), 2);
    }

    #[test]
    fn wizard_profiles_add_only_selected_games() {
        assert_eq!(wizard_profiles("", false, false, true), "");
        let t = wizard_profiles("", true, false, false);
        let p = parse_game_profiles(&t);
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].game.as_str(), p[0].mode.as_str()), ("TslGame.exe", "social"));
        let both = wizard_profiles(&t, true, true, true);
        let p = parse_game_profiles(&both);
        assert_eq!(p.len(), 2);
        assert!(p.iter().all(|x| x.mode == "max"), "{p:?}");
    }

    #[test]
    fn bench_output_roundtrip_and_compare() {
        let out = "P\tпроцесор\nR\tthreads\t4\nR\tcpu1\t1900.5\nR\tcpun\t7000.0\nR\tmem_bw\t11.50\nR\tmem_lat\t90.0\nR\tdisk_w\t400\nR\tdisk_r\t500\nDONE\n";
        let v = parse_bench_output(out).unwrap();
        assert_eq!((v.cpu1, v.disk_r), (1900.5, Some(500.0)));
        assert!(parse_bench_output(&out.replace("DONE\n", "")).is_none(), "без DONE тест вважаємо обірваним");
        assert!(parse_bench_output("R\tcpu1\t1\nDONE\n").is_none());
        let nod = parse_bench_output(&out.replace("R\tdisk_w\t400\nR\tdisk_r\t500\n", "")).unwrap();
        assert_eq!(nod.disk_w, None);
        let row = BenchRow { epoch: 1_700_000_000, boost: true, mode: "Максимум".into(), v, since_toggle: Some(42) };
        let line = bench_row_text(&row);
        let back = parse_bench_row(&line).unwrap();
        assert_eq!((back.epoch, back.boost, back.mode.as_str()), (row.epoch, true, "Максимум"));
        assert!((back.v.mem_bw - 11.5).abs() < 0.01 && back.v.disk_w == Some(400.0));
        let none_disk = BenchRow { v: nod, ..row.clone() };
        assert_eq!(parse_bench_row(&bench_row_text(&none_disk)).unwrap().v.disk_w, None);
        assert!(parse_bench_row("garbage").is_none() && parse_bench_row("1,maybe,x,1,1,1,1,,").is_none());
    }

    #[test]
    fn bench_diffs_sign_and_summary() {
        let base = BenchVals { cpu1: 1000.0, cpun: 4000.0, mem_bw: 10.0, mem_lat: 100.0, disk_w: Some(400.0), disk_r: None };
        let better = BenchVals { cpu1: 1100.0, cpun: 3800.0, mem_bw: 10.0, mem_lat: 80.0, disk_w: Some(440.0), disk_r: None };
        let d = bench_diffs(&better, &base);
        assert_eq!(d.len(), 5, "диск читання відсутній з обох боків");
        let get = |n: &str| d.iter().find(|x| x.0 == n).unwrap().1;
        assert!((get("Процесор, 1 потік") - 10.0).abs() < 0.01);
        assert!((get("Процесор, усі потоки") + 5.0).abs() < 0.01);
        assert!((get("Пам'ять, затримка") - 25.0).abs() < 0.01, "менша затримка = краще");
        let mk = |epoch, boost, v| BenchRow { epoch, boost, mode: String::new(), v, since_toggle: None };
        assert!(bench_summary(&[mk(1, true, better)]).is_none());
        let (s, n_on, n_off) = bench_summary(&[mk(1, false, base), mk(2, true, better), mk(3, true, better), mk(4, true, better)]).unwrap();
        assert!((s[0].1 - 10.0).abs() < 0.01 && (n_on, n_off) == (3, 1));
    }

    #[test]
    fn unstable_and_outlier_runs_do_not_skew_summary() {
        let base = BenchVals { cpu1: 1000.0, cpun: 4000.0, mem_bw: 13.0, mem_lat: 90.0, disk_w: Some(400.0), disk_r: Some(480.0) };
        let slow = BenchVals { mem_bw: 9.7, disk_w: Some(86.0), ..base };
        let mk = |epoch, boost, v, st| BenchRow { epoch, boost, mode: String::new(), v, since_toggle: st };
        // найсвіжіший запуск з BOOST був одразу після ввімкнення: ігнорується
        let rows = [mk(1, false, base, None), mk(2, true, base, None), mk(3, true, slow, Some(20))];
        let (s, n_on, _) = bench_summary(&rows).unwrap();
        assert_eq!(n_on, 1);
        assert!(s.iter().all(|x| x.1.abs() < 0.01), "різниці немає: {s:?}");
        // один стабільний «викид» серед трьох не псує медіану
        let rows = [mk(1, false, base, None), mk(2, true, base, None), mk(3, true, slow, None), mk(4, true, base, Some(500))];
        let (s, n_on, _) = bench_summary(&rows).unwrap();
        assert_eq!(n_on, 3);
        assert!(s.iter().all(|x| x.1.abs() < 0.01), "медіана відкидає викид: {s:?}");
        // старий формат (9 полів) читається, новий несе поле
        assert_eq!(parse_bench_row("1,on,x,1,1,1,1,,").unwrap().since_toggle, None);
        assert_eq!(parse_bench_row("1,on,x,1,1,1,1,,,30").unwrap().since_toggle, Some(30));
    }

    #[test]
    fn advice_flags_bad_network_separately_from_fps() {
        let mut v: Vec<SessionMeta> = (0..4).map(|i| ses("cs2.exe", "off", "", 3000.0, 60.0, 0, i)).collect();
        for r in v.iter_mut() {
            r.ping = 40.0;
            r.jitter = 4.0;
        }
        assert!(advise_game(&v, "cs2.exe", None).iter().all(|a| !a.text.contains("Мережа")));
        v[1].jitter = 30.0;
        v[2].loss = 5.0;
        let a = advise_game(&v, "cs2.exe", None);
        assert!(a.iter().any(|a| a.text.contains("Мережа нестабільна у 2 із 4")), "{a:?}");
    }

    #[test]
    fn experiments_roundtrip_and_verdict() {
        let t = add_experiment_line("", 1000, "новий\tдрайвер");
        let t = add_experiment_line(&t, 2000, "  ");
        assert_eq!(parse_experiments(&t), vec![(1000, "новий драйвер".to_string()), (2000, "без назви".to_string())]);
        let mut v: Vec<SessionMeta> = (0..3).map(|i| ses("cs2.exe", "on", "Максимум", 2000.0, 40.0, 0, 100 + i)).collect();
        v.extend((0..3).map(|i| ses("cs2.exe", "on", "Максимум", 2000.0, 50.0, 0, 1100 + i)));
        let r = experiment_verdict(&v, "cs2.exe", 1000).unwrap();
        assert!(r.starts_with("Стало краще") && r.contains("1% low +25%"), "{r}");
        assert!(experiment_verdict(&v, "cs2.exe", 1102).unwrap().starts_with("Замало записів"));
        assert!(experiment_verdict(&v, "other.exe", 1000).is_none());
    }

    #[test]
    fn week_summary_counts_and_plurals() {
        let now = 10 * 24 * 3600 * 1000u64;
        let mut v: Vec<SessionMeta> = (0..3).map(|i| ses("cs2.exe", "on", "Максимум", 2000.0, 50.0, 0, now - 1000 * (i + 1))).collect();
        v.push(ses("TslGame.exe", "off", "", 500.0, 30.0, 0, now - 2000));
        v.push(ses("old.exe", "off", "", 500.0, 30.0, 0, 1000));
        let l = week_summary(&v, now);
        assert!(l[0].starts_with("За 7 днів: 4 сеанси"), "{l:?}");
        assert!(l.iter().any(|x| x.contains("Найчастіше грали: cs2 (3)")));
        assert!(l.iter().any(|x| x.contains("бракувало пам'яті (1)")));
        assert!(week_summary(&v, 10_000_000_000).is_empty());
        assert_eq!((plural_sessions(1), plural_sessions(2), plural_sessions(5), plural_sessions(11), plural_sessions(22)), ("сеанс", "сеанси", "сеансів", "сеансів", "сеанси"));
    }

    #[test]
    fn manifest_detects_changes() {
        let a = vec![("rustos_boost.exe".to_string(), 10, 1), ("rustos_diag.exe".to_string(), 20, 2)];
        assert_eq!(parse_manifest(&manifest_text(&a)), a);
        assert!(manifest_diff(&a, &a).is_empty());
        let b = vec![("rustos_boost.exe".to_string(), 10, 9), ("rustos_new.exe".to_string(), 5, 5)];
        let d = manifest_diff(&a, &b);
        assert_eq!(d, vec!["Змінено: rustos_boost.exe".to_string(), "Новий файл: rustos_new.exe".to_string(), "Зник: rustos_diag.exe".to_string()]);
        assert_ne!(fnv64(b"a"), fnv64(b"b"));
        assert_eq!(fnv64(b""), 0xcbf2_9ce4_8422_2325);
    }

    #[test]
    fn fso_flags_and_reg_parsing() {
        assert_eq!(fso_add(None), "~ DISABLEDXMAXIMIZEDWINDOWEDMODE");
        assert_eq!(fso_add(Some("~ RUNASADMIN")), "~ RUNASADMIN DISABLEDXMAXIMIZEDWINDOWEDMODE");
        assert_eq!(fso_add(Some("WIN7RTM")), "~ WIN7RTM DISABLEDXMAXIMIZEDWINDOWEDMODE");
        assert_eq!(fso_add(Some("~ DISABLEDXMAXIMIZEDWINDOWEDMODE")), "~ DISABLEDXMAXIMIZEDWINDOWEDMODE");
        let out = "\r\nHKEY_CURRENT_USER\\Software\\...\\Layers\r\n    D:\\Games\\cs2.exe    REG_SZ    ~ RUNASADMIN\r\n";
        assert_eq!(parse_reg_sz(out, r"D:\Games\cs2.exe").as_deref(), Some("~ RUNASADMIN"));
        assert_eq!(parse_reg_sz(out, r"D:\Games\other.exe"), None);
        let d = env::temp_dir().join(format!("rustos_fso_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("game").join("bin")).unwrap();
        fs::write(d.join("game").join("bin").join("CS2.exe"), b"x").unwrap();
        assert!(find_exe(&d, "cs2.exe").unwrap().ends_with("CS2.exe"));
        assert!(find_exe(&d, "none.exe").is_none());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn security_checks_levels() {
        assert_eq!(security_checks(Some(1), Some(1))[0].level, Level::Warn);
        assert_eq!(security_checks(None, Some(1))[0].level, Level::Warn);
        assert_eq!(security_checks(Some(0), Some(0))[0].level, Level::Ok);
        assert!(security_checks(None, None).is_empty());
    }

    #[test]
    fn defender_paths_are_validated() {
        assert!(defender_path_ok(r"D:\SteamLibrary\steamapps\common\PUBG").is_ok());
        assert!(defender_path_ok(r"D:\Games\CS2").is_ok());
        assert!(defender_path_ok(r"D:\").is_err());
        assert!(defender_path_ok(r"D:\Games").is_err());
        assert!(defender_path_ok(r"C:\Windows\Temp").is_err());
        assert!(defender_path_ok(r"C:\Users\Vasya").is_err());
        assert!(defender_path_ok(r"relative\path").is_err());
        assert!(defender_path_ok(r"D:\Games\a'b").is_err());
        assert!(defender_path_ok(r"D:\Games\a;b").is_err());
        let s = defender_script(r"D:\Games\CS2", true);
        assert!(s.contains("Add-MpPreference -ExclusionPath 'D:\\Games\\CS2'"), "{s}");
        assert!(defender_script(r"D:\Games\CS2", false).contains("Remove-MpPreference"));
    }

    #[test]
    fn pressure_and_mode_table() {
        let mut m = SessionMeta { start_ms: 1, game: "TslGame.exe".into(), boost: "on".into(), mode: "Ультра (експеримент)".into(), cfg: String::new(), dur: 800.0, mem_min: 57.0, mem_avg: 218.0, cpu: 98.0, freezes: 299, frames: 5000, fps: 60.0, low1: 23.0, vram: 44.0, ping: 30.0, jitter: 3.0, loss: 0.0, faults: 789.0, disk_ms: 1.1, mem_top: parse_mem_top("tslgame.exe:5100;steamwebhelper.exe:400;bad;x:nan") };
        assert_eq!(m.mem_top.len(), 2);
        let t = pressure_note(&m).unwrap();
        assert!(t.contains("218") && t.contains("789") && t.contains("tslgame.exe 5100"), "{t}");
        m.mem_avg = 2500.0;
        m.mem_min = 1800.0;
        assert!(pressure_note(&m).is_none());
        m.mem_avg = 200.0;
        m.dur = 60.0;
        assert!(pressure_note(&m).is_none(), "короткий сеанс");
        let mut a = m.clone();
        a.dur = 700.0;
        a.mem_avg = 900.0;
        let mut b = a.clone();
        b.boost = "off".into();
        b.mode = String::new();
        let mut c = a.clone();
        c.mode = "Максимум".into();
        let tbl = mode_table(&[a.clone(), b, c], "TslGame.exe");
        let names: Vec<&str> = tbl.iter().map(|x| x.0).collect();
        assert_eq!(names, vec!["Без BOOST", "Максимум", "Ультра"]);
        assert_eq!(mode_group(&a), "Ультра");
    }

    #[test]
    fn warm_reads_largest_first_within_cap() {
        let d = env::temp_dir().join(format!("rustos_warm_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("sub")).unwrap();
        fs::write(d.join("big.pak"), vec![1u8; 3_000_000]).unwrap();
        fs::write(d.join("sub").join("mid.pak"), vec![2u8; 2_000_000]).unwrap();
        fs::write(d.join("tiny.txt"), b"x").unwrap();
        let cancel = AtomicBool::new(false);
        let done = std::sync::atomic::AtomicU64::new(0);
        let t = warm_targets(&d, "other.exe");
        assert_eq!(t.len(), 2, "дрібні файли пропускаються");
        assert!(t[0].0.ends_with("big.pak"), "найбільший першим");
        let r = warm_read(&t, u64::MAX, false, &cancel, &done);
        assert_eq!((r.files, r.bytes), (2, 5_000_000));
        assert_eq!(done.load(Ordering::Relaxed), 5_000_000);
        let r = warm_read(&t, 1_000_000, false, &cancel, &done);
        assert_eq!(r.files, 1);
        assert!((1_000_000..=3_000_000).contains(&r.bytes));
        assert!(warm_targets(&d.join("nope"), "x.exe").is_empty());
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(warm_read(&t, u64::MAX, false, &cancel, &done).bytes, 0, "скасування");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn warm_targets_know_cs2_and_pubg_and_budget() {
        let d = env::temp_dir().join(format!("rustos_warm2_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("pak01_000.vpk"), vec![0u8; 3_000_000]).unwrap();
        fs::write(d.join("pak01_dir.vpk"), vec![0u8; 1_500_000]).unwrap();
        fs::write(d.join("a.pak"), vec![0u8; 2_000_000]).unwrap();
        let cs = warm_targets(&d, "cs2.exe");
        assert!(cs[0].0.ends_with("pak01_dir.vpk") && cs[0].1 == WarmKind::Full, "індекс першим і повністю");
        assert!(matches!(cs.iter().find(|x| x.0.ends_with("pak01_000.vpk")).unwrap().1, WarmKind::Head(_)));
        let pubg = warm_targets(&d, "TslGame.exe");
        assert!(matches!(pubg.iter().find(|x| x.0.ends_with("a.pak")).unwrap().1, WarmKind::HeadTail(_)));
        // HeadTail читає початок і кінець: для файлу 2 МБ при n=32 МБ читається весь файл
        let cancel = AtomicBool::new(false);
        let done = std::sync::atomic::AtomicU64::new(0);
        let one = vec![(d.join("a.pak"), WarmKind::HeadTail(500_000))];
        assert_eq!(warm_read(&one, u64::MAX, false, &cancel, &done).bytes, 1_000_000);
        let _ = fs::remove_dir_all(&d);
        assert!(warm_budget(1500).is_err());
        assert_eq!(warm_budget(2500).unwrap(), 1_000 * 1_048_576);
        assert_eq!(warm_budget(8000).unwrap(), 1536 * 1_048_576);
    }

    #[test]
    fn tr_falls_back_to_ukrainian() {
        LANG.store(0, Ordering::Relaxed);
        assert_eq!(tr("Головна"), "Головна");
        LANG.store(1, Ordering::Relaxed);
        assert_eq!(tr("Головна"), "Home");
        assert_eq!(tr("Невідомий рядок"), "Невідомий рядок");
        assert!(EN.iter().all(|(k, v)| !k.is_empty() && !v.is_empty()));
        LANG.store(0, Ordering::Relaxed);
    }

    #[test]
    fn disk_reads_are_shown_and_named_as_possible_cause() {
        let base = Agg { n: 3, mem_min: 300.0, mem_avg: 900.0, cpu: 90.0, freezes_per_10min: 10.0, freezes_known: true, fps: Some(75.0), low1: Some(35.0), faults: Some(20.0), disk_ms: Some(2.0) };
        let worse = Agg { fps: Some(60.0), low1: Some(25.0), faults: Some(80.0), ..base.clone() };
        let e = boost_effect(&worse, &base);
        assert!(e.text.contains("Можлива причина") && e.text.contains("80 проти 20"), "{}", e.text);
        let same = Agg { faults: Some(22.0), ..base.clone() };
        assert!(!boost_effect(&same, &base).text.contains("Можлива причина"));
        assert!(agg_line(&base).contains("підкачка з диска 20/с, диск 2.0 мс"));
        let rows = vec![ses("a.exe", "on", "", 2000.0, 40.0, 0, 1), {
            let mut r = ses("a.exe", "on", "", 2000.0, 40.0, 0, 2);
            r.faults = 30.0;
            r.disk_ms = 4.0;
            r
        }];
        let refs: Vec<&SessionMeta> = rows.iter().collect();
        let a = aggregate(&refs).unwrap();
        assert_eq!((a.faults, a.disk_ms), (Some(30.0), Some(4.0)), "сеанс без вимірювань не враховується");
    }

    #[test]
    fn low1_drop_detects_recent_decline() {
        let mut v: Vec<SessionMeta> = (0..5).map(|i| ses("cs2.exe", "on", "Максимум", 2000.0, 50.0, 0, i)).collect();
        v.extend((5..8).map(|i| ses("cs2.exe", "on", "Максимум", 2000.0, 38.0, 0, i)));
        let refs: Vec<&SessionMeta> = v.iter().collect();
        let (was, now, d) = low1_drop(&refs).unwrap();
        assert!((was - 50.0).abs() < 0.1 && (now - 38.0).abs() < 0.1 && d > 23.0);
        assert!(advise_game(&v, "cs2.exe", None).iter().any(|a| a.text.contains("Останні сеанси гірші")));
        let flat: Vec<SessionMeta> = (0..8).map(|i| ses("cs2.exe", "on", "Максимум", 2000.0, 50.0, 0, i)).collect();
        assert!(low1_drop(&flat.iter().collect::<Vec<_>>()).is_none());
        assert!(low1_drop(&v[..5].iter().collect::<Vec<_>>()).is_none(), "замало сеансів");
    }

    #[test]
    fn palette_filters_by_name() {
        assert_eq!(palette_matches("").len(), PALETTE_ITEMS.len());
        assert_eq!(palette_matches("  ІГРИ ").len(), 1);
        assert!(palette_matches("налашт").contains(&7));
        assert!(palette_matches("zzz").is_empty());
    }

    #[test]
    fn ui_cfg_roundtrip_defaults_and_bounds() {
        let d = parse_ui_cfg("");
        assert_eq!(d, UiCfg::default());
        assert_eq!(parse_ui_cfg("zoom=1.2\n").zoom, 1.2, "старий ui.cfg лише з масштабом читається");
        let c = UiCfg { zoom: 1.1, theme: 3, density: 2, anim: false, simple: true, observe: true, lang: 1 };
        assert_eq!(parse_ui_cfg(&ui_cfg_text(&c)), c);
        assert_eq!(parse_ui_cfg("theme=99\n").theme, DEFAULT_THEME, "невідома схема лишає типову");
        assert_eq!(PRESETS[DEFAULT_THEME].name, "Скло");
        assert_eq!(parse_ui_cfg("density=wat\n").density, 0);
        assert!(parse_ui_cfg("anim=1\n").anim && !parse_ui_cfg("anim=0\n").anim);
    }

    #[test]
    fn compact_decision_and_animation_math() {
        assert!(want_compact(2, 2000.0) && !want_compact(1, 400.0));
        assert!(want_compact(0, 700.0) && !want_compact(0, 1000.0));
        assert_eq!((ease_out(0.0), ease_out(1.0), ease_out(5.0)), (0.0, 1.0, 1.0));
        assert!(ease_out(0.5) > 0.5, "рух гальмує наприкінці");
        assert!(shimmer_pos(0.0).is_some() && shimmer_pos(2.0).is_none() && shimmer_pos(5.3).is_some());
        let p = shimmer_pos(0.45).unwrap();
        assert!((p - 0.5).abs() < 0.01);
        assert!((0.0..1.0).contains(&pulse_phase(123.456)));
    }

    #[test]
    fn every_palette_is_readable() {
        let mut names = std::collections::HashSet::new();
        for p in PRESETS.iter() {
            assert!(names.insert(p.name), "імена пресетів унікальні");
            assert!(contrast(p.text, p.bg) >= 10.0, "{}: текст на фоні {}", p.name, contrast(p.text, p.bg));
            assert!(contrast(p.text, p.panel) >= 9.0, "{}: текст на картці", p.name);
            assert!(contrast(p.muted, p.panel) >= 5.5, "{}: приглушений текст {}", p.name, contrast(p.muted, p.panel));
            assert!(contrast(p.faint, p.panel) >= 3.8, "{}: слабкий текст {}", p.name, contrast(p.faint, p.panel));
            assert!(contrast(p.on_accent, p.accent) >= 5.0, "{}: текст на акценті {}", p.name, contrast(p.on_accent, p.accent));
            assert!(contrast(p.accent, p.panel) >= 4.5, "{}: акцент на картці {}", p.name, contrast(p.accent, p.panel));
            assert!(contrast(p.red, p.panel) >= 4.5, "{}: червоний на картці {}", p.name, contrast(p.red, p.panel));
            assert!(luminance(p.bg) <= luminance(p.panel) && luminance(p.panel) <= luminance(p.elev), "{}: порядок шарів", p.name);
        }
    }
}
