//! rustos_diag: ручний запис діагностики й звіт про причини фризів.
//!   rustos_diag record --game Game.exe [--presentmon шлях] [--no-frames] [--seconds N]
//!       запис до F10 (або до закриття гри); F9 = «щойно був фриз»
//!   rustos_diag mark       додати мітку фризу в поточний запис (для гарячої клавіші з іншої програми)
//!   rustos_diag analyze [тека]   побудувати звіт за вже записаним сеансом (за замовчуванням останній)
use rustos_diag::*;
use rustos_diag_core::{analyze, render_text, Config};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
mod win;

fn unix_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn diag_root() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("RustOS")).unwrap_or_else(std::env::temp_dir).join("diag")
}

/// Стан BOOST зараз: файл `boost-state.txt` лежить поруч із текою diag.
fn boost_now() -> (bool, String) {
    let p = diag_root().parent().map(|d| d.join("boost-state.txt"));
    p.and_then(|p| fs::read_to_string(p).ok()).map(|t| parse_boost_state(&t)).unwrap_or((false, String::new()))
}

fn boost_cfg_now() -> String {
    let p = diag_root().parent().map(|d| d.join("boost-state.txt"));
    p.and_then(|p| fs::read_to_string(p).ok()).map(|t| parse_boost_cfg(&t)).unwrap_or_default()
}

fn append_session(dir: &Path, text: &str) {
    if let Ok(mut f) = fs::OpenOptions::new().append(true).open(dir.join("session.txt")) {
        let _ = f.write_all(text.as_bytes());
    }
}

fn read_kv(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| l.strip_prefix(&format!("{key}="))).map(|v| v.trim().to_string())
}

fn latest_session() -> Option<PathBuf> {
    if let Ok(t) = fs::read_to_string(diag_root().join("current.txt")) {
        let p = PathBuf::from(t.trim());
        if p.is_dir() {
            return Some(p);
        }
    }
    let mut dirs: Vec<PathBuf> = fs::read_dir(diag_root())
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs.pop()
}

/// Будує звіт за текою сеансу. Не залежить від ОС.
fn analyze_dir(dir: &Path) -> Result<String, String> {
    let session = fs::read_to_string(dir.join("session.txt")).map_err(|_| "немає session.txt: це не тека сеансу".to_string())?;
    let start_ms: u64 = read_kv(&session, "start_ms").and_then(|v| v.parse().ok()).ok_or("у session.txt немає start_ms")?;
    let game = read_kv(&session, "game").filter(|g| !g.is_empty());
    let (samples, bad) = samples_from_csv(&fs::read_to_string(dir.join("samples.csv")).map_err(|_| "немає samples.csv".to_string())?);
    if samples.is_empty() {
        return Err("у samples.csv немає замірів".into());
    }
    let duration = samples.last().map(|s| s.t).unwrap_or(0.0);
    let markers = markers_from_text(&fs::read_to_string(dir.join("markers.txt")).unwrap_or_default(), start_ms);
    let mut frames = match fs::read(dir.join("frames.csv")) {
        Ok(b) => frames_from_presentmon_csv(&decode_text(&b), game.as_deref()),
        Err(_) => Vec::new(),
    };
    align_frames_end(&mut frames, duration);
    let rep = analyze(&samples, &frames, &markers, game.as_deref(), &Config::default());
    let mut text = render_text(&rep);
    // Підсумок сеансу для порівняння «з BOOST / без» у Центрі.
    {
        let n = samples.len() as f32;
        let avg = |f: fn(&rustos_diag_core::Sample) -> f32| samples.iter().map(f).sum::<f32>() / n;
        // Мережа за сеанс: середній пінг, джитер, втрати (0 усе, якщо пінг не вимірювався).
        let net: (f32, f32, f32) = {
            // Пінг оновлюється раз на 2 с, а вибірки щосекунди: беремо кожну другу, щоб повтори не знижували джитер.
            let pings: Vec<Option<f32>> = samples.iter().step_by(2).map(|s| s.ping_ms).collect();
            let ok: Vec<f32> = pings.iter().flatten().copied().collect();
            if ok.len() < 5 {
                (0.0, 0.0, 0.0)
            } else {
                let (_, jitter, loss) = net_stats(&pings);
                (ok.iter().sum::<f32>() / ok.len() as f32, jitter.unwrap_or(0.0), loss)
            }
        };
        let meta = render_meta(&[
            ("start_ms", start_ms.to_string()),
            ("game", game.clone().unwrap_or_else(|| guess_game(&samples))),
            ("boost", boost_label(&session).to_string()),
            ("boost_mode", read_kv(&session, "boost_mode").unwrap_or_default()),
            ("boost_cfg", read_kv(&session, "boost_cfg").unwrap_or_default()),
            ("duration_s", format!("{duration:.0}")),
            ("mem_total_mb", format!("{:.0}", samples.iter().map(|s| s.mem_total_mb).fold(0.0f32, f32::max))),
            ("mem_min_mb", format!("{:.0}", samples.iter().map(|s| s.mem_avail_mb).fold(f32::MAX, f32::min))),
            ("mem_avg_mb", format!("{:.0}", avg(|s| s.mem_avail_mb))),
            ("cpu_avg", format!("{:.1}", avg(|s| s.cpu_total))),
            ("gpu_avg", format!("{:.1}", avg(|s| s.gpu_util))),
            ("faults_avg", format!("{:.1}", {
                let v: Vec<f32> = samples.iter().map(|s| s.hard_faults_per_s).filter(|x| *x >= 0.0).collect();
                if v.is_empty() { -1.0 } else { v.iter().sum::<f32>() / v.len() as f32 }
            })),
            ("disk_ms_avg", format!("{:.1}", avg(|s| s.disk_latency_ms))),
            ("ping_avg_ms", format!("{:.1}", net.0)),
            ("jitter_ms", format!("{:.1}", net.1)),
            ("loss_pct", format!("{:.1}", net.2)),
            ("mem_top", rustos_diag::mem_top_summary(&samples, 5)),
            ("vram_max_pct", format!("{:.0}", samples.iter().map(|s| s.vram_used_pct).fold(0.0f32, f32::max))),
            ("freezes", rep.total_events.to_string()),
            ("manual", rep.manual_events.to_string()),
            ("frames", rep.frames.to_string()),
            ("avg_fps", format!("{:.1}", rep.avg_fps)),
            ("low1_fps", format!("{:.1}", rep.low1_fps)),
        ]);
        let _ = fs::write(dir.join("meta.txt"), meta);
    }
    let max = |f: fn(&rustos_diag_core::Sample) -> f32| samples.iter().map(f).fold(0.0f32, f32::max);
    let min_mem = samples.iter().map(|s| s.mem_avail_mb).fold(f32::MAX, f32::min);
    text.push_str(&format!(
        "\nЗмірено за запис ({} замірів): CPU макс {:.0}%, найзавантаженіше ядро {:.0}%, затримка диска макс {:.1} мс, вільної пам'яті мін {:.0} МБ, GPU макс {:.0}%, DPC+IRQ макс {:.1}%\n",
        samples.len(),
        max(|s| s.cpu_total),
        max(|s| s.cpu_max_core),
        max(|s| s.disk_latency_ms),
        min_mem,
        max(|s| s.gpu_util),
        max(|s| s.dpc_pct + s.irq_pct),
    ));
    // Пам'ять: скільки її взагалі є і хто займав найбільше в найгірший момент запису.
    let total_mb = samples.iter().map(|s| s.mem_total_mb).fold(0.0f32, f32::max);
    if total_mb > 0.0 {
        let worst = samples.iter().min_by(|a, b| a.mem_avail_mb.partial_cmp(&b.mem_avail_mb).unwrap_or(std::cmp::Ordering::Equal));
        let top = worst
            .map(|w| w.top_mem.iter().map(|(n, mb)| format!("{n} {mb:.0} МБ")).collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        text.push_str(&format!(
            "Пам'ять: усього {:.1} ГБ; найменше вільного {:.1} ГБ; найбільше займали (у найгірший момент): {}\n",
            total_mb / 1024.0,
            min_mem / 1024.0,
            if top.is_empty() { "дані недоступні".to_string() } else { top }
        ));
    }
    let disk_total = samples.iter().map(|s| s.top_disk.iter().map(|(_, v)| *v).sum::<f32>()).fold(0.0f32, f32::max) + 0.0;
    let disk_top = samples
        .iter()
        .flat_map(|s| s.top_disk.iter())
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(n, v)| format!("{n} {v:.0} МБ/с"))
        .unwrap_or_else(|| "жоден процес не читав/писав понад 1 МБ/с".into());
    text.push_str(&format!("Диск: сумарний обмін найактивніших процесів до {disk_total:.0} МБ/с; найактивніший: {disk_top}\n"));
    if frames.is_empty() {
        let why = fs::read_to_string(dir.join("frames_status.txt")).unwrap_or_default();
        let why = if why.trim().is_empty() { "причина невідома (старий запис)".to_string() } else { why.trim().to_string() };
        let size = fs::metadata(dir.join("frames.csv")).map(|m| format!("; frames.csv: {} байт", m.len())).unwrap_or_default();
        text.push_str(&format!("\nПримітка: кадрових даних (PresentMon) немає, тому фризи визначено лише за вашими мітками F9. Причина: {why}{size}.\n"));
    }
    if bad > 0 {
        text.push_str(&format!("Примітка: у samples.csv пошкоджених рядків: {bad} (пропущено).\n"));
    }
    let _ = fs::write(dir.join("report.txt"), &text);
    Ok(text)
}

fn decode_text(b: &[u8]) -> String {
    rustos_diag::decode_utf16_or_utf8(b)
}

#[cfg(not(windows))]
fn record(_args: &[String]) -> i32 {
    eprintln!("Запис працює лише у Windows. Доступні: analyze, mark.");
    2
}

#[cfg(windows)]
fn record(args: &[String]) -> i32 {
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleOutputCP(65001);
    }
    let mut game: Option<String> = None;
    let mut pm_path: Option<String> = None;
    let mut no_frames = false;
    let mut max_secs: Option<f64> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--game" => game = it.next().cloned(),
            "--presentmon" => pm_path = it.next().cloned(),
            "--no-frames" => no_frames = true,
            "--seconds" => max_secs = it.next().and_then(|v| v.parse().ok()),
            x => {
                eprintln!("Невідомий параметр {x}");
                return 2;
            }
        }
    }
    let start_ms = unix_ms();
    let dir = diag_root().join(format!("session-{}", start_ms / 1000));
    if fs::create_dir_all(&dir).is_err() {
        eprintln!("Не вдалося створити {}", dir.display());
        return 1;
    }
    let _ = fs::write(
        dir.join("session.txt"),
        format!("start_ms={start_ms}\ngame={}\n", game.clone().unwrap_or_default()),
    );
    let (b0, mode0) = boost_now();
    append_session(&dir, &format!("boost_start={}\nboost_mode={}\nboost_cfg={}\n", b0 as u8, mode0, boost_cfg_now()));
    let _ = fs::write(diag_root().join("current.txt"), dir.to_string_lossy().as_bytes());

    let mut col = match win::Collector::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Не вдалося запустити лічильники: {e}");
            return 1;
        }
    };
    for pr in col.problems() {
        eprintln!("Лічильник: {pr}");
    }

    let mut pm = None;
    if !no_frames {
        match (&game, win::find_presentmon(pm_path.as_deref())) {
            (Some(g), Some(exe)) => {
                pm = win::spawn_presentmon(&exe, Some(g.as_str()), &dir.join("frames.csv"));
                match &pm {
                    Some(_) => println!("PresentMon запущено: кадри записуються."),
                    None => eprintln!("PresentMon не запустився (потрібні права адміністратора). Лишаються лише мітки F9."),
                }
            }
            (None, Some(exe)) => {
                // Гру не вказано: пишемо кадри всіх програм, у звіті береться та, що дала найбільше кадрів.
                pm = win::spawn_presentmon(&exe, None, &dir.join("frames.csv"));
                match &pm {
                    Some(_) => println!("PresentMon запущено (усі програми): кадри записуються."),
                    None => eprintln!("PresentMon не запустився (потрібні права адміністратора). Лишаються лише мітки F9."),
                }
            }
            (_, None) => eprintln!("PresentMon не знайдено (покладіть PresentMon*.exe в C:\\RustOS\\tools). Лишаються лише мітки F9."),
        }
    }

    // Чому кадрів немає, видно у звіті: консоль прихована, повідомлення туди не потрапляють.
    let frames_status = if no_frames {
        "запис кадрів вимкнено (--no-frames)"
    } else if pm.is_some() {
        "PresentMon запущено"
    } else if win::find_presentmon(pm_path.as_deref()).is_none() {
        "PresentMon не знайдено в C:\\RustOS\\tools (запустіть Install-PresentMon.ps1)"
    } else {
        "PresentMon знайдено, але не запустився: потрібні права адміністратора (запустіть Центр від імені адміністратора)"
    };
    let _ = fs::write(dir.join("frames_status.txt"), frames_status);

    let mut samples_file = match fs::OpenOptions::new().create(true).append(true).open(dir.join("samples.csv")) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("samples.csv: {e}");
            return 1;
        }
    };
    let _ = writeln!(samples_file, "{SAMPLES_HEADER}");
    let mut markers_file = fs::OpenOptions::new().create(true).append(true).open(dir.join("markers.txt")).ok();

    println!("ЗАПИС ТРИВАЄ. F9: щойно був фриз. F10: зупинити й показати звіт.");
    let started = std::time::Instant::now();
    // Пінг міряємо у фоновому потоці раз на 2 с (TCP до ping.cfg або 1.1.1.1:443), щоб не гальмувати запис.
    let ping_bits = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(f32::NAN.to_bits()));
    {
        let cell = ping_bits.clone();
        let target = ping_target();
        std::thread::spawn(move || loop {
            let v = tcp_rtt_ms(&target).unwrap_or(f32::NAN);
            cell.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_secs(2));
        });
    }
    let mut next_tick = 1.0f64;
    let mut f9_prev = false;
    let mut game_seen = false;
    let mut game_gone_ticks = 0;
    let mut marks = 0;
    'outer: loop {
        // Опитуємо клавіші кожні 25 мс, щоб мітка була точною.
        std::thread::sleep(std::time::Duration::from_millis(25));
        let f9 = win::key_down(win::VK_F9);
        if f9 && !f9_prev {
            if let Some(f) = markers_file.as_mut() {
                let _ = writeln!(f, "{}", unix_ms());
                let _ = f.flush();
            }
            marks += 1;
            println!("  мітка #{marks} на {:.1} с", started.elapsed().as_secs_f64());
        }
        f9_prev = f9;
        if win::key_down(win::VK_F10) {
            break 'outer;
        }
        let el = started.elapsed().as_secs_f64();
        if let Some(m) = max_secs {
            if el >= m {
                break 'outer;
            }
        }
        if el >= next_tick {
            let mut s = col.sample(el);
            let p = f32::from_bits(ping_bits.load(std::sync::atomic::Ordering::Relaxed));
            s.ping_ms = if p.is_nan() { None } else { Some(p) };
            let _ = writeln!(samples_file, "{}", sample_to_csv(&s));
            let _ = samples_file.flush();
            next_tick += 1.0;
            if let Some(g) = &game {
                if win::process_running(g) {
                    game_seen = true;
                    game_gone_ticks = 0;
                } else if game_seen {
                    game_gone_ticks += 1;
                    if game_gone_ticks >= 3 {
                        println!("Гру закрито, зупиняю запис.");
                        break 'outer;
                    }
                }
            }
        }
    }
    if let Some(mut c) = pm.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    drop(samples_file);
    append_session(&dir, &format!("boost_end={}\n", boost_now().0 as u8));
    // Хвилина нічого не змінює: звіт будуємо з файлів, так само як для `analyze`.
    match analyze_dir(&dir) {
        Ok(t) => {
            println!("\n{t}\nЗвіт збережено: {}", dir.join("report.txt").display());
            0
        }
        Err(e) => {
            eprintln!("Звіт не побудовано: {e}");
            1
        }
    }
}

#[cfg(not(windows))]
fn live() -> i32 {
    eprintln!("live працює лише у Windows.");
    2
}

/// Куди міряти пінг: перший непорожній рядок `ping.cfg` (host:port), інакше Cloudflare.
fn ping_target() -> String {
    let p = diag_root().parent().map(|d| d.join("ping.cfg"));
    p.and_then(|p| fs::read_to_string(p).ok())
        .and_then(|t| t.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_string))
        .unwrap_or_else(|| "1.1.1.1:443".to_string())
}

/// Час встановлення TCP-з'єднання, мс (без ICMP: працює без прав адміністратора). None: не вдалося за 800 мс.
fn tcp_rtt_ms(target: &str) -> Option<f32> {
    use std::net::ToSocketAddrs;
    let addr = target.to_socket_addrs().ok()?.next()?;
    let t = std::time::Instant::now();
    std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(800)).ok()?;
    Some(t.elapsed().as_secs_f32() * 1000.0)
}

/// Живі показники для Центру: раз на 2 с рядок `L<TAB>cpu<TAB>gpu<TAB>mem_avail_mb<TAB>mem_total_mb<TAB>disk_ms`.
/// Завершується, коли читач закрив канал (Центр згорнуто чи закрито).
#[cfg(windows)]
fn live() -> i32 {
    use std::io::Write;
    let mut col = match win::Collector::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Лічильники недоступні: {e}");
            return 1;
        }
    };
    let started = std::time::Instant::now();
    let _ = col.sample_light(0.0); // перший замір порожній: лічильникам потрібні дві точки
    let target = ping_target();
    let mut net: std::collections::VecDeque<Option<f32>> = std::collections::VecDeque::new();
    loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let s = col.sample_light(started.elapsed().as_secs_f64());
        net.push_back(tcp_rtt_ms(&target));
        if net.len() > 15 {
            net.pop_front();
        }
        let (ping, jitter, loss) = net_stats(net.make_contiguous());
        let f = |v: Option<f32>| v.map(|x| format!("{x:.0}")).unwrap_or_else(|| "-".into());
        let out = std::io::stdout();
        let mut h = out.lock();
        if writeln!(h, "L\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.1}\t{}\t{}\t{:.0}\t{}", s.cpu_total, s.gpu_util, s.mem_avail_mb, s.mem_total_mb, s.disk_latency_ms, f(ping), f(jitter), loss, if s.cpu_clock_pct >= 0.0 { format!("{:.0}", s.cpu_clock_pct) } else { "-".to_string() }).is_err() || h.flush().is_err() {
            return 0;
        }
    }
}

/// Стендовий тест: `rustos_diag bench [--no-disk] [--disk-dir ТЕКА]`.
/// Виводить `P<TAB>етап` під час роботи й `R<TAB>ключ<TAB>значення` наприкінці, потім `DONE`.
fn bench_cmd(args: &[String]) -> i32 {
    let mut cfg = rustos_diag::bench::BenchConfig::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--no-disk" => cfg.disk_mb = 0,
            "--disk-dir" => {
                i += 1;
                cfg.disk_dir = args.get(i).map(PathBuf::from);
            }
            other => {
                eprintln!("Невідомий параметр: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let out = std::io::stdout();
    let r = rustos_diag::bench::run(&cfg, |stage| {
        let mut o = out.lock();
        let _ = writeln!(o, "P\t{stage}");
        let _ = o.flush();
    });
    let mut o = out.lock();
    for l in rustos_diag::bench::format_lines(&r) {
        let _ = writeln!(o, "{l}");
    }
    let _ = writeln!(o, "DONE");
    let _ = o.flush();
    0
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(|s| s.as_str()) {
        Some("record") => record(&args[1..]),
        Some("live") => live(),
        Some("bench") => bench_cmd(&args[1..]),
        Some("mark") => match latest_session() {
            Some(d) => match fs::OpenOptions::new().create(true).append(true).open(d.join("markers.txt")) {
                Ok(mut f) => {
                    let _ = writeln!(f, "{}", unix_ms());
                    println!("Мітку додано.");
                    0
                }
                Err(e) => {
                    eprintln!("Не вдалося записати мітку: {e}");
                    1
                }
            },
            None => {
                eprintln!("Немає активного запису.");
                1
            }
        },
        Some("analyze") => {
            let dir = args.get(1).map(PathBuf::from).or_else(latest_session);
            match dir {
                None => {
                    eprintln!("Сеансів не знайдено.");
                    1
                }
                Some(d) => match analyze_dir(&d) {
                    Ok(t) => {
                        println!("{t}");
                        0
                    }
                    Err(e) => {
                        eprintln!("Помилка: {e}");
                        1
                    }
                },
            }
        }
        _ => {
            eprintln!("Використання: rustos_diag <record --game Game.exe | mark | analyze [тека]>");
            2
        }
    };
    std::process::exit(code);
}
