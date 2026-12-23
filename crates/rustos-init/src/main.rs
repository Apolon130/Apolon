//! rustos_init: крихітний наглядач, який стоїть як Winlogon\Shell.
//!
//! Запускає оболонку, перезапускає її після збоїв, а після кількох збоїв поспіль
//! запускає запасну оболонку (explorer.exe), щоб не було чорного екрана.
//!
//! Коди виходу оболонки:
//!   0  - користувач обрав «Explorer і вихід»  -> запасна оболонка
//!   42 - оболонка закрилась на час гри (BOOST) -> чекаємо файл-сигнал wake, потім перезапуск
//!   інші / сигнал - збій                       -> перезапуск (або запасна оболонка при частих збоях)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::VecDeque;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const EXIT_SUSPEND: i32 = 42;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Restart,
    Fallback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    UserExit,
    Suspend,
    Crash,
}

pub fn classify(code: Option<i32>) -> Outcome {
    match code {
        Some(0) => Outcome::UserExit,
        Some(EXIT_SUSPEND) => Outcome::Suspend,
        _ => Outcome::Crash,
    }
}

/// Лічильник збоїв у ковзному вікні часу.
#[derive(Debug)]
pub struct CrashTracker {
    times: VecDeque<Instant>,
    max: usize,
    window: Duration,
}

impl CrashTracker {
    pub fn new(max: usize, window: Duration) -> Self {
        Self { times: VecDeque::new(), max: max.max(1), window }
    }

    pub fn record(&mut self, now: Instant) -> Decision {
        self.times.push_back(now);
        while let Some(&front) = self.times.front() {
            if now.saturating_duration_since(front) > self.window {
                self.times.pop_front();
            } else {
                break;
            }
        }
        if self.times.len() >= self.max {
            Decision::Fallback
        } else {
            Decision::Restart
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub shell: PathBuf,
    pub fallback: String,
    pub max_crashes: usize,
    pub window_secs: u64,
    pub delay_ms: u64,
    pub kill_switch: PathBuf,
    pub wake_file: PathBuf,
    pub log: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        let log_dir = env::var_os("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("RustOS"))
            .unwrap_or_else(env::temp_dir);
        Self {
            shell: PathBuf::from(r"C:\RustOS\rust_win_shell.exe"),
            fallback: "explorer.exe".to_string(),
            max_crashes: 3,
            window_secs: 60,
            delay_ms: 500,
            kill_switch: PathBuf::from(r"C:\RustOS\NO_SHELL"),
            wake_file: log_dir.join("wake"),
            log: log_dir.join("init.log"),
        }
    }
}

pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Config, String> {
    let mut cfg = Config::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().ok_or_else(|| format!("{name}: немає значення"));
        match a.as_str() {
            "--shell" => cfg.shell = PathBuf::from(val("--shell")?),
            "--fallback" => cfg.fallback = val("--fallback")?,
            "--kill-switch" => cfg.kill_switch = PathBuf::from(val("--kill-switch")?),
            "--wake-file" => cfg.wake_file = PathBuf::from(val("--wake-file")?),
            "--log" => cfg.log = PathBuf::from(val("--log")?),
            "--max-crashes" => {
                cfg.max_crashes = val("--max-crashes")?.parse().map_err(|_| "--max-crashes: не число".to_string())?
            }
            "--window-secs" => {
                cfg.window_secs = val("--window-secs")?.parse().map_err(|_| "--window-secs: не число".to_string())?
            }
            "--delay-ms" => {
                cfg.delay_ms = val("--delay-ms")?.parse().map_err(|_| "--delay-ms: не число".to_string())?
            }
            other => return Err(format!("невідомий аргумент: {other}")),
        }
    }
    Ok(cfg)
}

fn log(cfg: &Config, msg: &str) {
    if let Some(dir) = cfg.log.parent() {
        let _ = fs::create_dir_all(dir);
    }
    // Простий захист від безмежного росту логу.
    if fs::metadata(&cfg.log).map(|m| m.len() > 512 * 1024).unwrap_or(false) {
        let _ = fs::remove_file(&cfg.log);
    }
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&cfg.log) {
        let _ = writeln!(f, "[{ts}] {msg}");
    }
}

fn run_fallback(cfg: &Config) -> i32 {
    log(cfg, &format!("запасна оболонка: {}", cfg.fallback));
    match Command::new(&cfg.fallback).status() {
        Ok(s) => s.code().unwrap_or(0),
        Err(e) => {
            log(cfg, &format!("не вдалося запустити запасну оболонку: {e}"));
            1
        }
    }
}

fn wait_for_wake(cfg: &Config) {
    log(cfg, "режим очікування (BOOST): чекаю файл-сигнал");
    while !Path::new(&cfg.wake_file).exists() {
        // Раз на секунду: практично нульове навантаження.
        sleep(Duration::from_secs(1));
        if cfg.kill_switch.exists() {
            break;
        }
    }
    let _ = fs::remove_file(&cfg.wake_file);
    log(cfg, "вихід з режиму очікування");
}

fn run(cfg: &Config) -> i32 {
    log(cfg, "rustos_init: старт");
    if cfg.kill_switch.exists() {
        log(cfg, "знайдено NO_SHELL, одразу запасна оболонка");
        return run_fallback(cfg);
    }
    if !cfg.shell.exists() {
        log(cfg, &format!("оболонки немає: {}", cfg.shell.display()));
        return run_fallback(cfg);
    }

    let mut tracker = CrashTracker::new(cfg.max_crashes, Duration::from_secs(cfg.window_secs));
    loop {
        if cfg.kill_switch.exists() {
            log(cfg, "знайдено NO_SHELL під час роботи, запасна оболонка");
            return run_fallback(cfg);
        }
        let outcome = match Command::new(&cfg.shell).env("RUSTOS_SUPERVISED", "1").spawn() {
            Ok(mut child) => match child.wait() {
                Ok(status) => {
                    let code = status.code();
                    log(cfg, &format!("оболонка завершилась, код {code:?}"));
                    classify(code)
                }
                Err(e) => {
                    log(cfg, &format!("помилка очікування: {e}"));
                    Outcome::Crash
                }
            },
            Err(e) => {
                log(cfg, &format!("не вдалося запустити оболонку: {e}"));
                Outcome::Crash
            }
        };

        match outcome {
            Outcome::UserExit => return run_fallback(cfg),
            Outcome::Suspend => wait_for_wake(cfg),
            Outcome::Crash => match tracker.record(Instant::now()) {
                Decision::Fallback => {
                    log(cfg, "забагато збоїв поспіль, запасна оболонка");
                    return run_fallback(cfg);
                }
                Decision::Restart => {
                    log(cfg, "перезапуск оболонки");
                    sleep(Duration::from_millis(cfg.delay_ms));
                }
            },
        }
    }
}

fn main() {
    let cfg = match parse_args(env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            let c = Config::default();
            log(&c, &format!("помилка аргументів: {e}; беремо значення за замовчуванням"));
            c
        }
    };
    std::process::exit(run(&cfg));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(base: Instant, s: u64) -> Instant {
        base + Duration::from_secs(s)
    }

    #[test]
    fn restarts_until_threshold() {
        let b = Instant::now();
        let mut t = CrashTracker::new(3, Duration::from_secs(60));
        assert_eq!(t.record(secs(b, 0)), Decision::Restart);
        assert_eq!(t.record(secs(b, 5)), Decision::Restart);
        assert_eq!(t.record(secs(b, 10)), Decision::Fallback);
    }

    #[test]
    fn old_crashes_expire() {
        let b = Instant::now();
        let mut t = CrashTracker::new(3, Duration::from_secs(60));
        assert_eq!(t.record(secs(b, 0)), Decision::Restart);
        assert_eq!(t.record(secs(b, 10)), Decision::Restart);
        // третій збій через 100 с: перші два вже поза вікном
        assert_eq!(t.record(secs(b, 100)), Decision::Restart);
        assert_eq!(t.record(secs(b, 101)), Decision::Restart);
        assert_eq!(t.record(secs(b, 102)), Decision::Fallback);
    }

    #[test]
    fn max_zero_is_treated_as_one() {
        let mut t = CrashTracker::new(0, Duration::from_secs(10));
        assert_eq!(t.record(Instant::now()), Decision::Fallback);
    }

    #[test]
    fn classify_codes() {
        assert_eq!(classify(Some(0)), Outcome::UserExit);
        assert_eq!(classify(Some(42)), Outcome::Suspend);
        assert_eq!(classify(Some(1)), Outcome::Crash);
        assert_eq!(classify(Some(-1073741819)), Outcome::Crash); // access violation
        assert_eq!(classify(None), Outcome::Crash); // завершення сигналом
    }

    #[test]
    fn parse_defaults_and_overrides() {
        let d = parse_args(Vec::<String>::new()).unwrap();
        assert_eq!(d.max_crashes, 3);
        assert_eq!(d.fallback, "explorer.exe");
        let c = parse_args(
            ["--shell", "/x/shell", "--max-crashes", "5", "--window-secs", "30", "--fallback", "cmd.exe"]
                .iter()
                .map(|s| s.to_string()),
        )
        .unwrap();
        assert_eq!(c.shell, PathBuf::from("/x/shell"));
        assert_eq!(c.max_crashes, 5);
        assert_eq!(c.window_secs, 30);
        assert_eq!(c.fallback, "cmd.exe");
    }

    #[test]
    fn parse_errors() {
        assert!(parse_args(["--bogus".to_string()]).is_err());
        assert!(parse_args(["--shell".to_string()]).is_err());
        assert!(parse_args(["--max-crashes".to_string(), "abc".to_string()]).is_err());
    }
}
