//! Переносна частина діагностики: формати файлів сеансу. Усе на std, перевіряється тестами.
//! Сеанс = тека з samples.csv (раз на секунду), markers.txt (unix-мс натискань F9),
//! frames.csv (PresentMon, якщо був) і session.txt (час старту).

pub mod bench;
use rustos_diag_core::{Frame, Sample};

// ------------------------------------------------------------ samples.csv

pub const SAMPLES_HEADER: &str =
    "t,cpu_total,cpu_max_core,disk_ms,mem_mb,faults,gpu,vram,dpc,irq,clock,temp,ping,top_cpu,top_disk,top_mem,mem_total";

fn clean(n: &str) -> String {
    n.chars().map(|c| if matches!(c, ',' | '|' | ':' | '\n' | '\r') { '_' } else { c }).collect()
}

fn list_to(v: &[(String, f32)]) -> String {
    v.iter().map(|(n, x)| format!("{}:{:.1}", clean(n), x)).collect::<Vec<_>>().join("|")
}

fn list_from(s: &str) -> Vec<(String, f32)> {
    s.split('|')
        .filter_map(|p| {
            let (n, x) = p.rsplit_once(':')?;
            Some((n.to_string(), x.parse().ok()?))
        })
        .collect()
}

/// Обсяг відеопам'яті, МБ, з виводу `reg query HKLM\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318} /s /v HardwareInformation.qwMemorySize`.
/// Бере найбільше значення серед адаптерів (дискретна картка, а не вбудована). None, якщо значення не знайдено.
pub fn parse_vram_total_mb(reg_out: &str) -> Option<f32> {
    reg_out
        .lines()
        .filter(|l| l.contains("qwMemorySize"))
        .filter_map(|l| {
            let hex = l.split_whitespace().last()?.strip_prefix("0x")?;
            u64::from_str_radix(hex, 16).ok()
        })
        .filter(|b| *b >= 64 * 1024 * 1024)
        .max()
        .map(|b| (b / (1024 * 1024)) as f32)
}

pub fn sample_to_csv(s: &Sample) -> String {
    format!(
        "{:.2},{:.1},{:.1},{:.2},{:.0},{:.1},{:.1},{:.1},{:.2},{:.2},{:.1},{},{},{},{},{},{:.0}",
        s.t,
        s.cpu_total,
        s.cpu_max_core,
        s.disk_latency_ms,
        s.mem_avail_mb,
        s.hard_faults_per_s,
        s.gpu_util,
        s.vram_used_pct,
        s.dpc_pct,
        s.irq_pct,
        s.cpu_clock_pct,
        s.temp_c.map(|v| format!("{v:.1}")).unwrap_or_default(),
        s.ping_ms.map(|v| format!("{v:.1}")).unwrap_or_default(),
        list_to(&s.top_cpu),
        list_to(&s.top_disk),
        list_to(&s.top_mem),
        s.mem_total_mb,
    )
}

pub fn samples_to_csv(v: &[Sample]) -> String {
    let mut t = String::from(SAMPLES_HEADER);
    t.push('\n');
    for s in v {
        t.push_str(&sample_to_csv(s));
        t.push('\n');
    }
    t
}

/// Повертає заміри та кількість пошкоджених рядків (їх пропущено).
pub fn samples_from_csv(text: &str) -> (Vec<Sample>, usize) {
    let mut out = Vec::new();
    let mut bad = 0;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || (i == 0 && line.starts_with("t,")) {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        let parsed = (|| {
            // 15 полів: старі сеанси без top_mem/mem_total; 17: поточний формат.
            if f.len() != 15 && f.len() != 17 {
                return None;
            }
            let n = |k: usize| f[k].parse::<f32>().ok();
            let opt = |k: usize| if f[k].is_empty() { Some(None) } else { f[k].parse::<f32>().ok().map(Some) };
            Some(Sample {
                t: f[0].parse().ok()?,
                cpu_total: n(1)?,
                cpu_max_core: n(2)?,
                disk_latency_ms: n(3)?,
                mem_avail_mb: n(4)?,
                hard_faults_per_s: n(5)?,
                gpu_util: n(6)?,
                vram_used_pct: n(7)?,
                dpc_pct: n(8)?,
                irq_pct: n(9)?,
                cpu_clock_pct: n(10)?,
                temp_c: opt(11)?,
                ping_ms: opt(12)?,
                top_cpu: list_from(f[13]),
                top_disk: list_from(f[14]),
                top_mem: if f.len() == 17 { list_from(f[15]) } else { Vec::new() },
                mem_total_mb: if f.len() == 17 { n(16)? } else { 0.0 },
            })
        })();
        match parsed {
            Some(s) => out.push(s),
            None => bad += 1,
        }
    }
    (out, bad)
}

// ------------------------------------------------------------ markers.txt

/// Рядки з unix-мс натискань; повертає секунди від старту запису. Мітки до старту відкидаються.
pub fn markers_from_text(text: &str, start_unix_ms: u64) -> Vec<f64> {
    let mut v: Vec<f64> = text
        .lines()
        .filter_map(|l| l.trim().parse::<u64>().ok())
        .filter(|&ms| ms >= start_unix_ms)
        .map(|ms| (ms - start_unix_ms) as f64 / 1000.0)
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

// ------------------------------------------------------------ PresentMon CSV

fn find_col(h: &[String], names: &[&str]) -> Option<usize> {
    names.iter().find_map(|n| h.iter().position(|c| c.eq_ignore_ascii_case(n)))
}

/// Розбір CSV PresentMon 1.x і 2.x. Час у файлі береться лише для порядку й проміжків між кадрами,
/// прив'язка до годинника сеансу робиться `align_frames_end`.
/// Повертає кадри з часом від першого кадру (секунди).
pub fn frames_from_presentmon_csv(text: &str, game: Option<&str>) -> Vec<Frame> {
    let mut lines = text.lines();
    let Some(head) = lines.next() else { return Vec::new() };
    let h: Vec<String> = head.trim_start_matches('\u{feff}').split(',').map(|s| s.trim().to_string()).collect();
    let ms_col = find_col(&h, &["MsBetweenPresents", "FrameTime"]);
    let app_col = find_col(&h, &["Application", "ProcessName"]);
    // (колонка, множник у секунди)
    let time_col = find_col(&h, &["TimeInSeconds"])
        .map(|c| (c, 1.0))
        .or_else(|| find_col(&h, &["CPUStartQPCTime", "CPUStartTime"]).map(|c| (c, 0.001)));
    let Some(ms_col) = ms_col else { return Vec::new() };
    let rows: Vec<&str> = lines.collect();
    let mut want = game.map(|g| g.to_lowercase());
    // Гру не вказано (PresentMon писав усі процеси): беремо програму з найбільшою кількістю кадрів, крім dwm.exe.
    if want.is_none() {
        if let Some(ac) = app_col {
            let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            for l in &rows {
                if let Some(a) = l.split(',').nth(ac) {
                    let a = a.trim().to_lowercase();
                    if !a.is_empty() && a != "dwm.exe" {
                        *counts.entry(a).or_insert(0) += 1;
                    }
                }
            }
            want = counts.into_iter().max_by_key(|(_, n)| *n).map(|(a, _)| a);
        }
    }
    let mut raw: Vec<(Option<f64>, f32)> = Vec::new();
    for l in rows {
        let f: Vec<&str> = l.split(',').collect();
        if f.len() <= ms_col {
            continue;
        }
        if let (Some(w), Some(ac)) = (&want, app_col) {
            if f.get(ac).map(|a| a.trim().to_lowercase()) != Some(w.clone()) {
                continue;
            }
        }
        let Ok(ms) = f[ms_col].trim().parse::<f32>() else { continue };
        if !(ms > 0.0 && ms.is_finite()) {
            continue;
        }
        let t = time_col.and_then(|(c, k)| f.get(c)?.trim().parse::<f64>().ok().map(|v| v * k));
        raw.push((t, ms));
    }
    let first_t = raw.iter().find_map(|(t, _)| *t);
    let mut acc = 0.0f64;
    raw.iter()
        .map(|(t, ms)| {
            acc += *ms as f64 / 1000.0;
            // якщо колонки часу нема, час накопичується з тривалостей кадрів
            let t = match (t, first_t) {
                (Some(t), Some(f)) => t - f,
                _ => acc,
            };
            Frame { t, ms: *ms }
        })
        .collect()
}

/// Зсуває кадри так, щоб останній кадр припав на `duration_s` (кінець запису).
/// Запис PresentMon завершується разом із записом, тож кінець надійніший за початок.
pub fn align_frames_end(frames: &mut [Frame], duration_s: f64) {
    let Some(last) = frames.last().map(|f| f.t) else { return };
    let shift = duration_s - last;
    for f in frames.iter_mut() {
        f.t += shift;
    }
}

/// Стан BOOST із `boost-state.txt`: (активний, назва режиму).
pub fn parse_boost_state(text: &str) -> (bool, String) {
    let t = text.trim_start_matches('\u{feff}');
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

/// Відбиток налаштувань BOOST зі стану (`cfg=…`); порожній, якщо запису немає.
pub fn parse_boost_cfg(text: &str) -> String {
    text.trim_start_matches('\u{feff}')
        .lines()
        .find_map(|l| l.strip_prefix("cfg="))
        .map(|v| v.trim().to_string())
        .unwrap_or_default()
}

/// Позначка BOOST для сеансу за `session.txt`: "on" (увімкнено на початку й у кінці), "off", "partial" (змінювався), "unknown".
pub fn boost_label(session: &str) -> &'static str {
    let get = |k: &str| session.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).map(|v| v.trim() == "1");
    match (get("boost_start"), get("boost_end")) {
        (Some(true), Some(true)) => "on",
        (Some(false), Some(false)) => "off",
        (Some(_), Some(_)) => "partial",
        _ => "unknown",
    }
}

/// Здогадка про гру, якщо її не вказано: найчастіший найбільший споживач пам'яті, що займав від 1,5 ГБ.
pub fn guess_game(samples: &[Sample]) -> String {
    let mut counts: std::collections::HashMap<String, (usize, f32)> = std::collections::HashMap::new();
    for s in samples {
        if let Some((n, mb)) = s.top_mem.first() {
            let e = counts.entry(n.clone()).or_insert((0, 0.0));
            e.0 += 1;
            e.1 = e.1.max(*mb);
        }
    }
    counts
        .into_iter()
        .filter(|(_, (_, mb))| *mb >= 1500.0)
        .max_by_key(|(_, (c, _))| *c)
        .map(|(n, _)| n)
        .unwrap_or_default()
}

/// `ключ=значення` по рядку: формат `meta.txt`, який читає Центр для порівняння сеансів.
pub fn render_meta(pairs: &[(&str, String)]) -> String {
    pairs.iter().map(|(k, v)| format!("{k}={}\n", v.replace('\n', " "))).collect()
}

/// Статистика мережі за останні виміри (None: пакет не дійшов): (останній пінг, джиттер, відсоток втрат).
/// Джиттер: середня різниця між сусідніми успішними вимірами.
pub fn net_stats(window: &[Option<f32>]) -> (Option<f32>, Option<f32>, f32) {
    if window.is_empty() {
        return (None, None, 0.0);
    }
    let lost = window.iter().filter(|x| x.is_none()).count();
    let ok: Vec<f32> = window.iter().filter_map(|x| *x).collect();
    let jitter = if ok.len() >= 2 { Some(ok.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>() / (ok.len() - 1) as f32) } else { None };
    (window.last().copied().flatten(), jitter, lost as f32 / window.len() as f32 * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boost_cfg_parses() {
        assert_eq!(parse_boost_cfg("active=1\nmode=Максимум\ncfg=prio=high trim_all=1\n"), "prio=high trim_all=1");
        assert_eq!(parse_boost_cfg("active=1\n"), "");
    }

    #[test]
    fn net_stats_basic() {
        let w = [Some(20.0), Some(30.0), None, Some(20.0)];
        let (last, jitter, loss) = net_stats(&w);
        assert_eq!(last, Some(20.0));
        assert!((jitter.unwrap() - 10.0).abs() < 0.01);
        assert!((loss - 25.0).abs() < 0.01);
        assert_eq!(net_stats(&[]), (None, None, 0.0));
        assert_eq!(net_stats(&[None, None]).0, None);
        assert_eq!(net_stats(&[Some(5.0)]).1, None);
    }


    #[test]
    fn boost_label_and_state() {
        assert_eq!(boost_label("boost_start=1\nboost_end=1\n"), "on");
        assert_eq!(boost_label("boost_start=0\nboost_end=0\n"), "off");
        assert_eq!(boost_label("boost_start=0\nboost_end=1\n"), "partial");
        assert_eq!(boost_label("start_ms=1\n"), "unknown");
        assert_eq!(parse_boost_state("\u{feff}active=1\nmode=Максимум\n"), (true, "Максимум".to_string()));
        assert_eq!(parse_boost_state("active=0\n").0, false);
    }

    #[test]
    fn guess_game_picks_big_frequent_consumer() {
        let mk = |top: Vec<(&str, f32)>| {
            let mut s = Sample::idle(0.0);
            s.top_mem = top.into_iter().map(|(n, m)| (n.to_string(), m)).collect();
            s
        };
        let v = vec![mk(vec![("TslGame.exe", 4400.0)]), mk(vec![("TslGame.exe", 4500.0)]), mk(vec![("chrome.exe", 1900.0)])];
        assert_eq!(guess_game(&v), "TslGame.exe");
        assert_eq!(guess_game(&[mk(vec![("notepad.exe", 100.0)])]), "");
        let m = render_meta(&[("game", "a.exe".into()), ("x", "1\n2".into())]);
        assert_eq!(m, "game=a.exe\nx=1 2\n");
    }

    #[test]
    fn frames_without_game_pick_busiest_app_and_skip_dwm() {
        let mut csv = String::from("Application,MsBetweenPresents,TimeInSeconds\n");
        for k in 0..30 {
            csv.push_str(&format!("dwm.exe,16.6,{}\n", k as f64 * 0.0166));
        }
        for k in 0..20 {
            csv.push_str(&format!("cs2.exe,10.0,{}\n", k as f64 * 0.01));
        }
        csv.push_str("chrome.exe,16.0,0.5\n");
        let f = frames_from_presentmon_csv(&csv, None);
        assert_eq!(f.len(), 20);
        assert!(f.iter().all(|x| (x.ms - 10.0).abs() < 1e-3));
    }

    #[test]
    fn vram_total_parses_biggest_adapter() {
        let out = "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\...\\0000\r\n    HardwareInformation.qwMemorySize    REG_QWORD    0x80000000\r\n\r\nHKEY_...\\0001\r\n    HardwareInformation.qwMemorySize    REG_QWORD    0x10000000\r\n";
        assert_eq!(parse_vram_total_mb(out), Some(2048.0));
        assert_eq!(parse_vram_total_mb("nothing"), None);
    }

    #[test]
    fn memory_columns_roundtrip_and_old_sessions_still_load() {
        let mut a = Sample::idle(1.0);
        a.top_mem = vec![("chrome.exe".into(), 3200.0), ("discord.exe".into(), 900.4)];
        a.mem_total_mb = 16384.0;
        let (back, bad) = samples_from_csv(&samples_to_csv(&[a]));
        assert_eq!(bad, 0);
        assert_eq!(back[0].top_mem[0].0, "chrome.exe");
        assert!((back[0].top_mem[1].1 - 900.4).abs() < 0.1);
        assert_eq!(back[0].mem_total_mb, 16384.0);
        // старий формат: 15 полів
        let old = "t,cpu_total,cpu_max_core,disk_ms,mem_mb,faults,gpu,vram,dpc,irq,clock,temp,ping,top_cpu,top_disk\n1.00,10.0,20.0,1.00,5000,0.0,30.0,0.0,0.10,0.10,100.0,,,,\n";
        let (v, bad) = samples_from_csv(old);
        assert_eq!(bad, 0);
        assert_eq!(v.len(), 1);
        assert!(v[0].top_mem.is_empty());
        assert_eq!(v[0].mem_total_mb, 0.0);
    }

    #[test]
    fn samples_roundtrip_with_optionals_and_nasty_names() {
        let mut a = Sample::idle(1.0);
        a.temp_c = Some(71.5);
        a.top_cpu = vec![("chrome,evil|name:x.exe".into(), 33.3), ("game.exe".into(), 80.0)];
        a.top_disk = vec![("MsMpEng.exe".into(), 120.5)];
        let b = Sample::idle(2.0);
        let (back, bad) = samples_from_csv(&samples_to_csv(&[a.clone(), b]));
        assert_eq!(bad, 0);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].temp_c, Some(71.5));
        assert_eq!(back[1].temp_c, None);
        assert_eq!(back[0].top_cpu[0].0, "chrome_evil_name_x.exe");
        assert!((back[0].top_cpu[1].1 - 80.0).abs() < 0.01);
        assert_eq!(back[0].top_disk.len(), 1);
    }

    #[test]
    fn corrupt_sample_lines_are_counted_not_fatal() {
        let t = format!("{SAMPLES_HEADER}\n1.00,1,1,1,1,1,1,1,1,1,1,,,,\nбруд\n1,2,3\n");
        let (v, bad) = samples_from_csv(&t);
        assert_eq!(v.len(), 1);
        assert_eq!(bad, 2);
    }

    #[test]
    fn markers_relative_and_filtered() {
        let m = markers_from_text("999\n1500\nabc\n3000\n", 1000);
        assert_eq!(m, vec![0.5, 2.0]);
    }

    #[test]
    fn presentmon_v1_uses_time_column() {
        let csv = "Application,ProcessID,TimeInSeconds,msBetweenPresents\ngame.exe,1,10.000,16.7\ngame.exe,1,10.017,16.7\nother.exe,2,10.020,5.0\ngame.exe,1,10.100,83.0\n";
        let f = frames_from_presentmon_csv(csv, Some("Game.exe"));
        assert_eq!(f.len(), 3);
        assert!((f[0].t - 0.0).abs() < 1e-9);
        assert!((f[2].t - 0.1).abs() < 1e-6);
        assert!((f[2].ms - 83.0).abs() < 1e-3);
    }

    #[test]
    fn presentmon_v2_columns_in_milliseconds() {
        let csv = "Application,ProcessID,CPUStartQPCTime,FrameTime\ngame.exe,1,5000.0,16.0\ngame.exe,1,5016.0,16.0\ngame.exe,1,5100.0,60.0\n";
        let f = frames_from_presentmon_csv(csv, None);
        assert_eq!(f.len(), 3);
        assert!((f[2].t - 0.1).abs() < 1e-6, "{}", f[2].t);
    }

    #[test]
    fn presentmon_without_time_accumulates_and_skips_garbage() {
        let csv = "Application,FrameTime\ngame.exe,10\ngame.exe,NA\ngame.exe,-5\ngame.exe,20\n";
        let f = frames_from_presentmon_csv(csv, None);
        assert_eq!(f.len(), 2);
        assert!((f[1].t - 0.030).abs() < 1e-6);
        assert!(frames_from_presentmon_csv("x,y\n1,2\n", None).is_empty());
        assert!(frames_from_presentmon_csv("", None).is_empty());
    }

    #[test]
    fn end_alignment() {
        let mut f = vec![Frame { t: 0.0, ms: 10.0 }, Frame { t: 4.0, ms: 10.0 }];
        align_frames_end(&mut f, 100.0);
        assert!((f[1].t - 100.0).abs() < 1e-9);
        assert!((f[0].t - 96.0).abs() < 1e-9);
        align_frames_end(&mut [], 5.0);
    }
}

/// UTF-16LE (з BOM) або UTF-8: PresentMon у різних версіях пише по-різному.
pub fn decode_utf16_or_utf8(b: &[u8]) -> String {
    if b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&u)
    } else {
        String::from_utf8_lossy(b).into_owned()
    }
}

/// Завантаження CPU, %, за двома знімками `GetSystemTimes` (idle, kernel, user у 100-нс; kernel уже містить idle).
/// Працює без лічильників продуктивності. None: часу не минуло або лічильники скинулись.
pub fn cpu_busy_pct(prev: (u64, u64, u64), cur: (u64, u64, u64)) -> Option<f32> {
    let idle = cur.0.checked_sub(prev.0)?;
    let total = cur.1.checked_sub(prev.1)?.checked_add(cur.2.checked_sub(prev.2)?)?;
    if total == 0 || idle > total {
        return None;
    }
    Some(((total - idle) as f64 / total as f64 * 100.0) as f32)
}

/// Кількість сторінок, прочитаних з диска (PageReadCount), з буфера SYSTEM_PERFORMANCE_INFORMATION
/// (`NtQuerySystemInformation`, клас 2); зсув 80 байтів. Це те саме, що лічильник Pages Input/sec, але без PDH.
pub fn page_read_count(buf: &[u8]) -> Option<u32> {
    let b = buf.get(80..84)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

#[cfg(test)]
mod syswatch_tests {
    use super::*;

    #[test]
    fn cpu_busy_from_system_times() {
        // за період: idle 600, kernel 800 (з idle), user 200 -> total 1000, зайнято 40%
        let v = cpu_busy_pct((100, 1000, 500), (700, 1800, 700)).unwrap();
        assert!((v - 40.0).abs() < 0.01, "{v}");
        assert_eq!(cpu_busy_pct((1, 1, 1), (1, 1, 1)), None);
        assert_eq!(cpu_busy_pct((10, 10, 10), (5, 20, 20)), None, "лічильники скинулись");
    }

    #[test]
    fn page_reads_from_buffer() {
        let mut b = vec![0u8; 312];
        b[80..84].copy_from_slice(&12345u32.to_le_bytes());
        assert_eq!(page_read_count(&b), Some(12345));
        assert_eq!(page_read_count(&b[..40]), None);
    }
}

/// Найбільші споживачі пам'яті за сеанс: «назва:МБ;назва:МБ». Береться середнє по замірах, де процес був у списку лідерів
/// (дрібні до 50 МБ у `top_mem` не потрапляють). Корисно, щоб показати, хто «з'їв» пам'ять.
pub fn mem_top_summary(samples: &[Sample], n: usize) -> String {
    use std::collections::BTreeMap;
    let mut acc: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for s in samples {
        for (name, mb) in &s.top_mem {
            let e = acc.entry(name.to_lowercase()).or_insert((0.0, 0));
            e.0 += *mb as f64;
            e.1 += 1;
        }
    }
    let mut v: Vec<(String, f64)> = acc.into_iter().filter(|(_, (_, c))| *c * 4 >= samples.len()).map(|(k, (sum, c))| (k, sum / c as f64)).collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    v.into_iter().take(n).map(|(k, mb)| format!("{}:{:.0}", k.replace([':', ';'], "_"), mb)).collect::<Vec<_>>().join(";")
}

#[cfg(test)]
mod memtop_tests {
    use super::*;

    #[test]
    fn mem_top_averages_and_skips_rare() {
        let mk = |top: Vec<(&str, f32)>| {
            let mut s = Sample::idle(0.0);
            s.top_mem = top.into_iter().map(|(n, m)| (n.to_string(), m)).collect();
            s
        };
        let samples = vec![
            mk(vec![("TslGame.exe", 5000.0), ("steamwebhelper.exe", 300.0)]),
            mk(vec![("TslGame.exe", 5200.0), ("steamwebhelper.exe", 500.0)]),
            mk(vec![("TslGame.exe", 5100.0)]),
            mk(vec![("TslGame.exe", 5100.0)]),
            mk(vec![("TslGame.exe", 5100.0), ("rare.exe", 900.0), ("steamwebhelper.exe", 400.0)]),
            mk(vec![("TslGame.exe", 5100.0)]),
            mk(vec![("TslGame.exe", 5100.0)]),
            mk(vec![("TslGame.exe", 5100.0)]),
            mk(vec![("TslGame.exe", 5100.0)]),
            mk(vec![("TslGame.exe", 5100.0)]),
        ];
        let s = mem_top_summary(&samples, 5);
        assert_eq!(s, "tslgame.exe:5100;steamwebhelper.exe:400", "{s}");
        assert_eq!(mem_top_summary(&[], 3), "");
    }
}
