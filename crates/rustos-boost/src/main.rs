//! rustos_boost: ручний BOOST. Команди: plan | on | off | recover | status | analyze
//!   rustos_boost on --mode social --game Game.exe
//! Без --game береться програма на передньому плані.
mod cfg;
#[cfg(windows)]
mod win;

#[cfg(not(windows))]
fn main() {
    eprintln!("rustos_boost працює лише у Windows.");
    std::process::exit(2);
}

#[cfg(windows)]
fn main() {
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleOutputCP(65001);
    }
    std::process::exit(app::run());
}

#[cfg(windows)]
mod app {
    use crate::cfg;
    use crate::win::{foreground_exe, WinSystem, HIGH_PERF_GUID};
    use rustos_boost_core::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    /// На ПК з малим обсягом ОЗП вимикає типове стискання всіх фонових процесів (див. `cfg::low_ram_defaults`); `boost.cfg` має пріоритет.
    fn adapt_to_ram(mc: &mut ModeConfig) {
        let total = crate::win::total_ram_mb();
        if cfg::cap_game_ws(mc, total) {
            eprintln!("Захист пам'яті гри обмежено до {} МБ (45% оперативної пам'яті).", mc.game_min_ws_mb);
        }
        if cfg::low_ram_defaults(mc, total) {
            eprintln!("Мало оперативної пам'яті: стискання всіх фонових процесів (trim_all) вимкнено типово. Увімкнути: max.trim_all=1 у boost.cfg.");
        }
    }

    fn data_dir() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        base.join("RustOS")
    }

    struct Args {
        cmd: String,
        mode: String,
        game: Option<String>,
        relaunch: bool,
        tsv: bool,
        seconds: u64,
    }

    fn parse(args: &[String]) -> Result<Args, String> {
        let mut a = Args { cmd: String::new(), mode: "social".into(), game: None, relaunch: false, tsv: false, seconds: 6 };
        let mut it = args.iter();
        while let Some(x) = it.next() {
            match x.as_str() {
                "--mode" => a.mode = it.next().ok_or("--mode потребує значення")?.clone(),
                "--game" => a.game = Some(it.next().ok_or("--game потребує значення")?.clone()),
                "--relaunch" => a.relaunch = true,
                "--tsv" => a.tsv = true,
                "--seconds" => a.seconds = it.next().and_then(|v| v.parse().ok()).ok_or("--seconds потребує числа")?,
                s if s.starts_with("--") => return Err(format!("невідомий параметр {s}")),
                s if a.cmd.is_empty() => a.cmd = s.to_string(),
                s => return Err(format!("зайвий аргумент {s}")),
            }
        }
        Ok(a)
    }

    const USAGE: &str = "Використання: rustos_boost <plan|on|off|recover|autorecover|status|analyze> [--mode social|max] [--game Game.exe] [--relaunch]";

    pub fn run() -> i32 {
        let argv: Vec<String> = std::env::args().skip(1).collect();
        let a = match parse(&argv) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("{e}\n{USAGE}");
                return 2;
            }
        };
        let dir = data_dir();
        let jpath = dir.join("boost-journal.txt");
        let state = dir.join("boost-state.txt");
        match a.cmd.as_str() {
            "plan" | "on" => enable(&a, &dir, &jpath, &state, a.cmd == "on"),
            "off" | "recover" => disable(&a, &jpath, &state),
            "autorecover" => autorecover(&a, &jpath, &state),
            "status" => status(&jpath),
            "analyze" => analyze(&a, &dir),
            _ => {
                eprintln!("{USAGE}");
                2
            }
        }
    }

    /// Аналіз: дивиться на процеси кілька секунд і каже, що BOOST стисне/притримає сам, а що лише можна закрити.
    /// Нічого не змінює. З `--tsv` друкує рядки для Центру: `R<TAB>вид<TAB>назва<TAB>кількість<TAB>МБ<TAB>CPU<TAB>причина`.
    fn analyze(a: &Args, dir: &PathBuf) -> i32 {
        use rustos_boost_core::advice::{classify, trim_upper_bound_mb, Kind};
        let Some(mut mc) = cfg::mode_by_name(&a.mode) else {
            eprintln!("Невідомий режим '{}'.", a.mode);
            return 2;
        };
        adapt_to_ram(&mut mc);
        let key = cfg::mode_key(&a.mode);
        if let Ok(text) = std::fs::read_to_string(dir.join("boost.cfg")) {
            let _ = cfg::apply_overrides(&mut mc, key, &text);
        }
        let secs = a.seconds.clamp(2, 30);
        let infos = crate::win::sample_infos(secs * 1000);
        let rows = classify(&infos, &mc, a.game.as_deref());
        if a.tsv {
            for r in &rows {
                let reason = r.reason.replace(['\t', '\n'], " ");
                println!("R\t{}\t{}\t{}\t{:.0}\t{:.1}\t{}", r.kind.key(), r.name, r.count, r.ws_mb, r.cpu_pct, reason);
            }
            return 0;
        }
        println!("Аналіз за {secs} с, режим «{}»:", mc.name);
        for (kind, title) in [
            (Kind::SuggestClose, "МОЖНА ЗАКРИТИ (рішення за вами)"),
            (Kind::Throttle, "BOOST притримає й стисне сам"),
            (Kind::Trim, "BOOST стисне пам'ять сам"),
            (Kind::Keep, "Не чіпаю"),
        ] {
            let list: Vec<_> = rows.iter().filter(|r| r.kind == kind).collect();
            if list.is_empty() {
                continue;
            }
            println!("\n{title}:");
            for r in list {
                println!("  {} x{}  {:.0} МБ  CPU {:.1}%  - {}", r.name, r.count, r.ws_mb, r.cpu_pct, r.reason);
            }
        }
        println!("\nДо {:.0} МБ можна стиснути (верхня оцінка).", trim_upper_bound_mb(&rows));
        0
    }

    fn status(jpath: &PathBuf) -> i32 {
        match load_journal(jpath) {
            Some((j, bad)) if !j.is_empty() => {
                println!("BOOST активний: режим «{}», записів відкату: {} (пошкоджених {bad})", j.mode, j.entries.len());
            }
            _ => println!("BOOST не активний."),
        }
        0
    }

    /// Повертає зміни лише якщо журнал лишився від сеансу, обірваного перезавантаженням.
    /// Живий сеанс не чіпає. Нічого не друкує, коли робити нічого.
    fn autorecover(a: &Args, jpath: &PathBuf, state: &PathBuf) -> i32 {
        let Ok(meta) = std::fs::metadata(jpath) else {
            return 0;
        };
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(u64::MAX);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let uptime = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } / 1000;
        if !journal_is_stale(mtime, now, uptime) {
            return 0;
        }
        println!("Знайдено журнал BOOST від сеансу до перезавантаження, повертаю зміни.");
        disable(a, jpath, state)
    }

    fn disable(a: &Args, jpath: &PathBuf, state: &PathBuf) -> i32 {
        let Some((mut j, bad)) = load_journal(jpath) else {
            println!("BOOST не активний (журналу немає).");
            let _ = std::fs::remove_file(state);
            return 0;
        };
        if bad > 0 {
            eprintln!("Увага: у журналі {bad} пошкоджених рядків, їх пропущено.");
        }
        let mut sys = WinSystem::new(Vec::new());
        let jp = jpath.clone();
        let mut persist = move |j: &Journal| {
            let _ = save_journal(&jp, j);
        };
        let rep = revert(&mut sys, &mut j, a.relaunch, &mut persist);
        println!("Відновлено: {}, процесів уже немає: {}", rep.restored, rep.stale);
        for (d, e) in &rep.failed {
            println!("НЕ ВДАЛОСЯ: {d}: {e}");
        }
        if j.is_empty() {
            clear_journal(jpath);
            let _ = std::fs::remove_file(state);
        }
        if rep.failed.is_empty() {
            0
        } else {
            1
        }
    }

    fn enable(a: &Args, dir: &PathBuf, jpath: &PathBuf, state: &PathBuf, real: bool) -> i32 {
        let mode_key = a.mode.to_lowercase();
        let Some(mut mc) = cfg::mode_by_name(&a.mode) else {
            eprintln!("Невідомий режим '{}'. Доступні: social, max, ultra.", a.mode);
            return 2;
        };
        adapt_to_ram(&mut mc);
        let key = cfg::mode_key(&mode_key);
        if let Ok(text) = std::fs::read_to_string(dir.join("boost.cfg")) {
            for w in cfg::apply_overrides(&mut mc, key, &text) {
                eprintln!("boost.cfg: {w}");
            }
        }

        // Якщо минулий сеанс не закрито, спершу повертаємо все назад.
        if real {
            if let Some((j, _)) = load_journal(jpath) {
                if !j.is_empty() {
                    println!("Знайдено незавершений сеанс BOOST, відновлюю...");
                    disable(a, jpath, state);
                }
            }
        }

        let mut game = a.game.clone().or_else(foreground_exe);
        // Якщо «гра» не вказана або це вікно самого Центру/терміналу (BOOST увімкнули кнопкою), шукаємо справжню гру серед процесів.
        let weak = match &game {
            None => true,
            Some(g) => {
                let l = g.to_lowercase();
                l.starts_with("rustos_")
                    || matches!(l.as_str(), "rust_win_shell.exe" | "explorer.exe" | "powershell.exe" | "cmd.exe" | "windowsterminal.exe" | "conhost.exe")
            }
        };
        // Один замір на все: визначення гри й автоаналіз (він потребує вікна спостереження для CPU).
        let mut infos = if weak || mc.auto_analyze {
            Some(crate::win::sample_infos(if mc.auto_analyze { 3000 } else { 1500 }))
        } else {
            None
        };
        if weak {
            if let Some(d) = infos.as_deref().and_then(rustos_boost_core::advice::detect_game) {
                println!("Гру визначено автоматично: {d}");
                game = Some(d);
            }
        }
        match &game {
            Some(g) => println!("Гра (її не чіпаю): {g}"),
            None => eprintln!("Увага: гру не визначено. Вкажіть --game Game.exe."),
        }

        // Профіль гри з boost.cfg (`game:Назва.exe.поле=значення`): свій режим і свої правила саме для цієї гри.
        if let Some(g) = &game {
            let text = std::fs::read_to_string(dir.join("boost.cfg")).unwrap_or_default();
            if let Some(pm) = cfg::profile_mode(&text, g) {
                let pkey = cfg::mode_key(&pm);
                // Явно обраний «Ультра» не перекривається профілем гри (правила самої гри все одно діють).
                if pkey != key && key != "ultra" {
                    if let Some(mut m2) = cfg::mode_by_name(&pm) {
                        adapt_to_ram(&mut m2);
                        for w in cfg::apply_overrides(&mut m2, pkey, &text) {
                            eprintln!("boost.cfg: {w}");
                        }
                        mc = m2;
                        println!("Профіль гри {g}: режим «{}»", mc.name);
                    }
                }
            }
            let before = format!("{:?}", mc);
            for w in cfg::apply_game_profile(&mut mc, g, &text) {
                eprintln!("boost.cfg: {w}");
            }
            if format!("{:?}", mc) != before {
                println!("Профіль гри {g}: правила гри застосовано");
            }
        }
        if mc.auto_analyze && infos.is_none() {
            infos = Some(crate::win::sample_infos(3000));
        }

        let mut sys = WinSystem::new(mc.stop_services.clone());
        let procs = sys.processes();
        let svcs = sys.services();
        let power = sys.power_plan();
        let cfg_summary = cfg::summary(&mc);
        let mut mc = mc.clone();
        if mc.auto_analyze {
            if let Some(infos) = &infos {
                use rustos_boost_core::advice::{classify, Kind};
                let rows = classify(infos, &mc, game.as_deref());
                let mut hot: Vec<String> = Vec::new();
                let mut closing: Vec<String> = Vec::new();
                for r in &rows {
                    match r.kind {
                        Kind::Throttle if !mc.throttle.iter().any(|x| x.eq_ignore_ascii_case(&r.name)) => {
                            mc.throttle.push(r.name.clone());
                            hot.push(r.name.clone());
                        }
                        Kind::SuggestClose if mc.auto_close && !mc.close.iter().any(|x| x.eq_ignore_ascii_case(&r.name)) => {
                            mc.close.push(r.name.clone());
                            closing.push(r.name.clone());
                        }
                        _ => {}
                    }
                }
                if hot.is_empty() && closing.is_empty() {
                    println!("Автоаналіз: додаткових цілей немає.");
                } else {
                    if !hot.is_empty() {
                        println!("Автоаналіз: притримаю ще {}: {}", hot.len(), hot.join(", "));
                    }
                    if !closing.is_empty() {
                        println!("Автоаналіз: закрию (auto_close): {}", closing.join(", "));
                    }
                }
            }
        }
        const MANAGERS: [&str; 3] = ["processlasso.exe", "processgovernor.exe", "bitsumsessionagent.exe"];
        let found: Vec<&str> = MANAGERS
            .iter()
            .copied()
            .filter(|m| procs.iter().any(|p| p.name.eq_ignore_ascii_case(m)))
            .collect();
        if !found.is_empty() {
            println!(
                "УВАГА: працює {} (Process Lasso/Governor). Він сам змінює пріоритети й може суперечити BOOST; на тесті це гальмувало систему. Для надійної роботи закрийте його на час гри.",
                found.join(", ")
            );
        }
        if mc.high_performance_power {
            if let Some(why) = crate::win::power_skip_reason(HIGH_PERF_GUID) {
                println!("Схему живлення не чіпаю: {why}.");
                mc.high_performance_power = false;
            }
        }
        let mut p = plan(&mc, &procs, &svcs, &power, HIGH_PERF_GUID, game.as_deref());
        let avail = crate::win::avail_ram_mb();
        let dropped = rustos_boost_core::drop_trim_if_roomy(&mut p, &mc, avail);
        if dropped > 0 {
            println!("Пам'яті вдосталь ({avail} МБ вільно, поріг {} МБ): стискання пропущено для {dropped} процесів.", mc.trim_below_mb);
        }

        if !real {
            println!("ПЛАН (нічого не змінено), режим «{}»:", mc.name);
            let mut g: BTreeMap<String, usize> = BTreeMap::new();
            for act in &p.actions {
                *g.entry(describe(act)).or_insert(0) += 1;
            }
            for (d, n) in &g {
                println!("  - {d}{}", if *n > 1 { format!(" (x{n})") } else { String::new() });
            }
            for s in &p.skipped {
                println!("  пропущено: {} ({})", s.name, s.reason);
            }
            return 0;
        }

        let mut journal = Journal { mode: mc.name.clone(), entries: Vec::new() };
        let jp = jpath.clone();
        let mut persist = move |j: &Journal| {
            let _ = save_journal(&jp, j);
        };
        let rep = apply(&mut sys, &p, &mut journal, &mut persist);
        print!("{}", render_plan(&p, &rep, &mc.name));

        let ui = rep.ui.map(|u| format!("{u:?}")).unwrap_or_else(|| "Keep".into());
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(state, format!("active=1\nmode={}\nui={}\ncfg={}\n", mc.name, ui, cfg_summary));
        if journal.is_empty() {
            clear_journal(jpath);
        }
        0
    }
}
