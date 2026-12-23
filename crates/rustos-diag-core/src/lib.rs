//! Ядро діагностики фризів: знаходить фризи за frametime і шукає, що в цей час
//! було аномальним у системі. Не збирає дані (це робить окремий модуль під Windows),
//! лише аналізує їх. Результат: ранжований список найімовірніших причин з доказами.
//!
//! Усі пороги евристичні (див. `Config`) і мають бути підтверджені на реальних даних.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

// ---------------------------------------------------------------- дані

/// Один замір системи (раз на секунду).
#[derive(Debug, Clone)]
pub struct Sample {
    pub t: f64,
    pub cpu_total: f32,
    pub cpu_max_core: f32,
    pub disk_latency_ms: f32,
    pub mem_avail_mb: f32,
    pub hard_faults_per_s: f32,
    pub gpu_util: f32,
    pub vram_used_pct: f32,
    pub dpc_pct: f32,
    pub irq_pct: f32,
    /// Поточна частота CPU у % від максимальної.
    pub cpu_clock_pct: f32,
    pub temp_c: Option<f32>,
    pub ping_ms: Option<f32>,
    /// Найактивніші за CPU процеси: (назва, % CPU).
    pub top_cpu: Vec<(String, f32)>,
    /// Найактивніші за диском процеси: (назва, МБ/с).
    pub top_disk: Vec<(String, f32)>,
    /// Найбільші споживачі пам'яті: (назва, МБ робочого набору; процеси однієї назви складено разом).
    pub top_mem: Vec<(String, f32)>,
    /// Усього фізичної пам'яті, МБ (0: невідомо).
    pub mem_total_mb: f32,
}

impl Sample {
    /// Спокійний стан системи: зручна основа для тестів і для відсутніх лічильників.
    pub fn idle(t: f64) -> Self {
        Self {
            t,
            cpu_total: 20.0,
            cpu_max_core: 40.0,
            disk_latency_ms: 2.0,
            mem_avail_mb: 8000.0,
            hard_faults_per_s: 10.0,
            gpu_util: 60.0,
            vram_used_pct: 50.0,
            dpc_pct: 0.5,
            irq_pct: 0.3,
            cpu_clock_pct: 100.0,
            temp_c: None,
            ping_ms: None,
            top_cpu: Vec::new(),
            top_disk: Vec::new(),
            top_mem: Vec::new(),
            mem_total_mb: 0.0,
        }
    }
}

/// Один кадр: момент часу (с) і тривалість (мс).
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub t: f64,
    pub ms: f32,
}

/// Подія-фриз: виявлена автоматично та/або позначена користувачем.
#[derive(Debug, Clone, PartialEq)]
pub struct Stutter {
    pub t_start: f64,
    pub t_end: f64,
    pub worst_ms: f32,
    pub frames: usize,
    pub manual: bool,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub hist_frames: usize,
    pub stutter_ratio: f32,
    pub stutter_min_delta_ms: f32,
    pub merge_gap_s: f64,
    pub marker_match_s: f64,
    pub pre_s: f64,
    pub post_s: f64,
    pub disk_ms: f32,
    pub mem_low_mb: f32,
    pub faults_per_s: f32,
    pub vram_pct: f32,
    pub dpc_irq_pct: f32,
    pub clock_drop: f32,
    pub temp_c: f32,
    pub ping_ms: f32,
    pub bg_cpu_pct: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hist_frames: 120,
            stutter_ratio: 2.5,
            stutter_min_delta_ms: 8.0,
            merge_gap_s: 0.5,
            marker_match_s: 2.0,
            pre_s: 2.0,
            post_s: 0.5,
            disk_ms: 50.0,
            mem_low_mb: 800.0,
            faults_per_s: 300.0,
            vram_pct: 95.0,
            dpc_irq_pct: 8.0,
            clock_drop: 0.75,
            temp_c: 95.0,
            ping_ms: 100.0,
            bg_cpu_pct: 25.0,
        }
    }
}

// ---------------------------------------------------------------- допоміжне

pub fn median(v: &mut Vec<f32>) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

fn med_of<F: Fn(&Sample) -> f32>(samples: &[Sample], f: F) -> f32 {
    let mut v: Vec<f32> = samples.iter().map(f).collect();
    median(&mut v)
}

fn fmax<I: Iterator<Item = f32>>(it: I) -> f32 {
    it.fold(f32::MIN, f32::max)
}

// ---------------------------------------------------------------- виявлення фризів

pub fn detect_stutters(frames: &[Frame], cfg: &Config) -> Vec<Stutter> {
    let cap = cfg.hist_frames.max(30);
    let mut hist: VecDeque<f32> = VecDeque::with_capacity(cap);
    let mut out: Vec<Stutter> = Vec::new();
    for f in frames {
        if hist.len() >= 30 {
            let mut v: Vec<f32> = hist.iter().copied().collect();
            let med = median(&mut v);
            if f.ms > cfg.stutter_ratio * med && f.ms - med > cfg.stutter_min_delta_ms {
                match out.last_mut() {
                    Some(last) if f.t - last.t_end <= cfg.merge_gap_s => {
                        last.frames += 1;
                        last.t_end = f.t;
                        if f.ms > last.worst_ms {
                            last.worst_ms = f.ms;
                        }
                    }
                    _ => out.push(Stutter { t_start: f.t, t_end: f.t, worst_ms: f.ms, frames: 1, manual: false }),
                }
            }
        }
        if hist.len() == cap {
            hist.pop_front();
        }
        hist.push_back(f.ms);
    }
    out
}

/// Зводить автоматично знайдені фризи і ручні позначки. Позначка поруч із автоматичним
/// фризом лише відмічає його як підтверджений користувачем.
pub fn build_events(mut auto: Vec<Stutter>, markers: &[f64], cfg: &Config) -> Vec<Stutter> {
    for &m in markers {
        let near = auto
            .iter_mut()
            .find(|s| m >= s.t_start - cfg.marker_match_s && m <= s.t_end + cfg.marker_match_s);
        match near {
            Some(s) => s.manual = true,
            None => auto.push(Stutter { t_start: m, t_end: m, worst_ms: 0.0, frames: 0, manual: true }),
        }
    }
    auto.sort_by(|a, b| a.t_start.partial_cmp(&b.t_start).unwrap_or(std::cmp::Ordering::Equal));
    auto
}

// ---------------------------------------------------------------- результат

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemedyKind {
    /// Виправляє BOOST (програмно).
    Boost,
    /// Потрібна дія користувача (драйвер, налаштування, мережа).
    User,
    /// Імовірно обмеження заліза.
    Hardware,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remedy {
    pub kind: RemedyKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone)]
pub struct RankedCause {
    pub key: String,
    pub title: String,
    pub events: usize,
    pub fraction: f32,
    pub confidence: Confidence,
    pub evidence: Vec<String>,
    pub remedy: Remedy,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub duration_s: f64,
    pub frames: usize,
    pub avg_fps: f32,
    pub low1_fps: f32,
    pub total_events: usize,
    pub manual_events: usize,
    pub unexplained: usize,
    pub causes: Vec<RankedCause>,
    pub bottleneck: String,
}

// ---------------------------------------------------------------- знання про процеси

struct Friendly {
    title: String,
    remedy: Remedy,
}

fn r(kind: RemedyKind, text: &str) -> Remedy {
    Remedy { kind, text: text.to_string() }
}

fn friendly(name: &str) -> Friendly {
    let l = name.to_lowercase();
    let (title, remedy) = match l.as_str() {
        "msmpeng.exe" => (
            "Windows Defender",
            r(RemedyKind::Boost, "Додайте теку ігор у виключення Defender або відкладіть сканування на час гри."),
        ),
        "tiworker.exe" | "trustedinstaller.exe" | "usoclient.exe" | "wuauclt.exe" | "musnotifyicon.exe" => (
            "Windows Update",
            r(RemedyKind::Boost, "BOOST має призупиняти Windows Update на час гри."),
        ),
        "searchindexer.exe" => (
            "Індексатор пошуку",
            r(RemedyKind::Boost, "BOOST має зупиняти індексатор на час гри."),
        ),
        "onedrive.exe" => (
            "OneDrive",
            r(RemedyKind::Boost, "Призупиніть синхронізацію OneDrive на час гри."),
        ),
        "chrome.exe" | "msedge.exe" | "firefox.exe" | "brave.exe" | "opera.exe" => (
            "Браузер",
            r(RemedyKind::Boost, "Знизьте пріоритет браузера (режим «З чатом») або закрийте його (режим «Максимум»)."),
        ),
        "discord.exe" => (
            "Discord",
            r(RemedyKind::User, "Вимкніть апаратне прискорення й overlay у Discord; пріоритет голосу краще не знижувати."),
        ),
        _ => {
            return Friendly {
                title: name.to_string(),
                remedy: r(
                    RemedyKind::Boost,
                    "Якщо програма не потрібна під час гри, додайте її до списку «притримати» або «закрити» в BOOST.",
                ),
            }
        }
    };
    Friendly { title: title.to_string(), remedy }
}

// ---------------------------------------------------------------- аналіз

struct Baseline {
    disk: f32,
    faults: f32,
    dpc_irq: f32,
    clock: f32,
    ping: f32,
}

struct Finding {
    key: String,
    title: String,
    detail: String,
    remedy: Remedy,
}

fn findings_for_event(
    ev: &Stutter,
    samples: &[Sample],
    base: &Baseline,
    proc_mean: &HashMap<String, f32>,
    game: &str,
    cfg: &Config,
) -> Vec<Finding> {
    let w: Vec<&Sample> = samples
        .iter()
        .filter(|s| s.t >= ev.t_start - cfg.pre_s && s.t <= ev.t_end + cfg.post_s)
        .collect();
    if w.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<Finding> = Vec::new();

    // Диск
    if let Some(sm) = w
        .iter()
        .copied()
        .max_by(|a, b| a.disk_latency_ms.partial_cmp(&b.disk_latency_ms).unwrap_or(std::cmp::Ordering::Equal))
    {
        let lat = sm.disk_latency_ms;
        if lat >= cfg.disk_ms && lat > 1.5 * base.disk {
            let culprit = sm.top_disk.first().map(|(n, _)| n.clone());
            match culprit {
                Some(n) if !game.is_empty() && n.to_lowercase() == game => out.push(Finding {
                    key: "disk_game".into(),
                    title: "Диск: читає сама гра (повільний диск або завантаження ресурсів)".into(),
                    detail: format!("затримка диска до {lat:.0} мс, навантажує сама гра"),
                    remedy: r(RemedyKind::Hardware, "Перенесіть гру на SSD/NVMe, перевірте стан диска."),
                }),
                Some(n) => {
                    let f = friendly(&n);
                    out.push(Finding {
                        key: format!("disk:{}", f.title),
                        title: format!("{} навантажує диск", f.title),
                        detail: format!("затримка диска до {lat:.0} мс, процес {n}"),
                        remedy: f.remedy,
                    });
                }
                None => out.push(Finding {
                    key: "disk".into(),
                    title: "Високі затримки диска".into(),
                    detail: format!("затримка диска до {lat:.0} мс"),
                    remedy: r(RemedyKind::User, "Перевірте стан і підключення диска, вільне місце, фонові завдання."),
                }),
            }
        }
    }

    // Фонові процеси (CPU)
    let mut peaks: BTreeMap<String, f32> = BTreeMap::new();
    for s in &w {
        for (n, c) in &s.top_cpu {
            let ln = n.to_lowercase();
            if ln == game || ln == "system idle process" {
                continue;
            }
            let e = peaks.entry(n.clone()).or_insert(0.0);
            if *c > *e {
                *e = *c;
            }
        }
    }
    for (n, peak) in peaks {
        let mean = proc_mean.get(&n.to_lowercase()).copied().unwrap_or(0.0).max(1.0);
        if peak >= cfg.bg_cpu_pct && peak >= 2.5 * mean {
            let f = friendly(&n);
            out.push(Finding {
                key: format!("bg:{}", f.title),
                title: format!("Фоновий процес: {}", f.title),
                detail: format!("{n} використовував до {peak:.0}% CPU"),
                remedy: f.remedy,
            });
        }
    }

    // Пам'ять
    let worst = w.iter().min_by(|a, b| a.mem_avail_mb.partial_cmp(&b.mem_avail_mb).unwrap_or(std::cmp::Ordering::Equal));
    let mem_min = w.iter().map(|s| s.mem_avail_mb).fold(f32::MAX, f32::min);
    // Від'ємне значення = лічильник підкачки недоступний (так його позначає збирач); 0 = лічильник є, читань з диска не було.
    let faults_raw = fmax(w.iter().map(|s| s.hard_faults_per_s));
    let faults = faults_raw.max(0.0);
    if mem_min <= cfg.mem_low_mb || (faults >= cfg.faults_per_s && faults > 3.0 * base.faults) {
        let faults_txt = if faults > 0.0 {
            format!("hard faults до {faults:.0}/с")
        } else if faults_raw < 0.0 {
            "лічильник підкачки недоступний".to_string()
        } else {
            "читань підкачки з диска в ці секунди не зафіксовано (0/с)".to_string()
        };
        let top: Vec<(String, f32)> = worst
            .map(|s| s.top_mem.iter().filter(|(n, _)| n.to_lowercase() != game).take(5).cloned().collect())
            .unwrap_or_default();
        let mut detail = format!("вільно {mem_min:.0} МБ, {faults_txt}");
        let remedy_text = if top.is_empty() {
            "Закрийте зайві програми, перевірте розмір файлу підкачки; за потреби більше ОЗП.".to_string()
        } else {
            let list = top.iter().take(3).map(|(n, mb)| format!("{n} {mb:.0} МБ")).collect::<Vec<_>>().join(", ");
            detail.push_str(&format!("; найбільше пам'яті: {list}"));
            // Порада: не радимо закривати саму гру (якщо вона не задана, це найбільший споживач) і клієнти ігрових магазинів.
            let skip_first = game.is_empty();
            let names: Vec<&str> = top
                .iter()
                .enumerate()
                .filter(|(i, (n, _))| {
                    let l = n.to_lowercase();
                    !(skip_first && *i == 0)
                        && !l.starts_with("rustos_")
                        && !matches!(
                            l.as_str(),
                            "steam.exe" | "steamwebhelper.exe" | "epicgameslauncher.exe" | "epicwebhelper.exe" | "explorer.exe" | "dwm.exe" | "rust_win_shell.exe"
                        )
                })
                .map(|(_, (n, _))| n.as_str())
                .collect();
            if names.is_empty() {
                "Фонових програм для закриття не видно: пам'яті просто бракує для цієї гри. Перевірте розмір файлу підкачки; найнадійніше рішення - більше ОЗП.".to_string()
            } else {
                format!("Закрийте насамперед: {}. Також перевірте розмір файлу підкачки; за потреби більше ОЗП.", names.join(", "))
            }
        };
        out.push(Finding {
            key: "memory".into(),
            title: "Нестача оперативної пам'яті (підкачка)".into(),
            detail,
            remedy: r(RemedyKind::User, &remedy_text),
        });
    }

    // VRAM
    let vram = fmax(w.iter().map(|s| s.vram_used_pct));
    if vram >= cfg.vram_pct {
        out.push(Finding {
            key: "vram".into(),
            title: "Відеопам'ять майже вичерпана".into(),
            detail: format!("VRAM {vram:.0}%"),
            remedy: r(RemedyKind::User, "Знизьте якість текстур або роздільність у налаштуваннях гри."),
        });
    }

    // Драйвери (DPC/ISR)
    let dpc = fmax(w.iter().map(|s| s.dpc_pct + s.irq_pct));
    if dpc >= cfg.dpc_irq_pct && dpc > 2.0 * base.dpc_irq {
        out.push(Finding {
            key: "dpc".into(),
            title: "Затримки драйверів (DPC/переривання)".into(),
            detail: format!("DPC+переривання до {dpc:.1}% часу CPU"),
            remedy: r(
                RemedyKind::User,
                "Оновіть або замініть драйвер (мережа/Wi-Fi, аудіо, USB, відеокарта); для точного винуватця зробіть глибокий запис (wpr).",
            ),
        });
    }

    // Перегрів / зниження частоти
    let clock_min = w.iter().map(|s| s.cpu_clock_pct).fold(f32::MAX, f32::min);
    let temp = w.iter().filter_map(|s| s.temp_c).fold(f32::MIN, f32::max);
    if clock_min <= cfg.clock_drop * base.clock || temp >= cfg.temp_c {
        out.push(Finding {
            key: "thermal".into(),
            title: "Зниження частоти CPU (перегрів або обмеження живлення)".into(),
            detail: format!("частота падала до {clock_min:.0}% від максимуму"),
            remedy: r(RemedyKind::Hardware, "Перевірте охолодження, схему живлення та ліміти потужності."),
        });
    }

    // Мережа
    let ping = fmax(w.iter().filter_map(|s| s.ping_ms));
    if ping >= cfg.ping_ms && ping > 3.0 * base.ping.max(1.0) {
        out.push(Finding {
            key: "network".into(),
            title: "Стрибки мережевої затримки".into(),
            detail: format!("ping до {ping:.0} мс"),
            remedy: r(RemedyKind::User, "Використовуйте кабель замість Wi-Fi, перевірте маршрутизатор (черга, фонові завантаження)."),
        });
    }

    out
}

fn bottleneck(samples: &[Sample]) -> String {
    if samples.is_empty() {
        return "недостатньо даних".into();
    }
    let gpu = med_of(samples, |s| s.gpu_util);
    let cpu = med_of(samples, |s| s.cpu_total);
    let core = med_of(samples, |s| s.cpu_max_core);
    if gpu >= 95.0 {
        format!("відеокарта (завантаження GPU у середньому {gpu:.0}%): гра впирається в GPU")
    } else if core >= 90.0 && cpu < 70.0 {
        format!("один потік CPU (найзавантаженіше ядро {core:.0}%, загалом {cpu:.0}%): гра впирається в основний потік")
    } else if cpu >= 90.0 {
        format!("процесор (завантаження CPU {cpu:.0}%)")
    } else if samples.iter().all(|s| s.gpu_util <= 0.0) {
        "явного обмеження CPU не видно; дані про GPU не зібрано, тож відеокарту виключити не можна".into()
    } else {
        "явного обмеження GPU/CPU не видно".into()
    }
}

pub fn analyze(samples: &[Sample], frames: &[Frame], markers: &[f64], game_exe: Option<&str>, cfg: &Config) -> Report {
    let events = build_events(detect_stutters(frames, cfg), markers, cfg);
    let game = game_exe.unwrap_or("").to_lowercase();

    let base = Baseline {
        disk: med_of(samples, |s| s.disk_latency_ms),
        faults: med_of(samples, |s| s.hard_faults_per_s).max(0.0),
        dpc_irq: med_of(samples, |s| s.dpc_pct + s.irq_pct),
        clock: {
            let c = med_of(samples, |s| s.cpu_clock_pct);
            if c > 0.0 { c } else { 100.0 }
        },
        ping: {
            let mut v: Vec<f32> = samples.iter().filter_map(|s| s.ping_ms).collect();
            median(&mut v)
        },
    };

    // Середнє завантаження CPU кожним процесом за всю сесію (відсутність у топі = 0).
    let mut sums: HashMap<String, f32> = HashMap::new();
    for s in samples {
        for (n, c) in &s.top_cpu {
            *sums.entry(n.to_lowercase()).or_insert(0.0) += *c;
        }
    }
    let n = samples.len().max(1) as f32;
    let proc_mean: HashMap<String, f32> = sums.into_iter().map(|(k, v)| (k, v / n)).collect();

    struct Agg {
        title: String,
        events: usize,
        evidence: Vec<String>,
        remedy: Remedy,
    }
    let mut agg: BTreeMap<String, Agg> = BTreeMap::new();
    let mut unexplained = 0usize;
    for ev in &events {
        let fs = findings_for_event(ev, samples, &base, &proc_mean, &game, cfg);
        if fs.is_empty() {
            unexplained += 1;
        }
        let mut seen: HashSet<String> = HashSet::new();
        for f in fs {
            if !seen.insert(f.key.clone()) {
                continue;
            }
            let e = agg.entry(f.key.clone()).or_insert(Agg {
                title: f.title.clone(),
                events: 0,
                evidence: Vec::new(),
                remedy: f.remedy.clone(),
            });
            e.events += 1;
            if e.evidence.len() < 3 {
                e.evidence.push(format!("{:.0} с: {}", ev.t_start, f.detail));
            }
        }
    }

    let total = events.len();
    let mut causes: Vec<RankedCause> = agg
        .into_iter()
        .map(|(key, a)| {
            let fraction = if total > 0 { a.events as f32 / total as f32 } else { 0.0 };
            let confidence = if fraction >= 0.6 && a.events >= 3 {
                Confidence::High
            } else if fraction >= 0.3 && a.events >= 2 {
                Confidence::Medium
            } else {
                Confidence::Low
            };
            RankedCause { key, title: a.title, events: a.events, fraction, confidence, evidence: a.evidence, remedy: a.remedy }
        })
        .collect();
    causes.sort_by(|a, b| b.events.cmp(&a.events).then(a.key.cmp(&b.key)));

    // Статистика кадрів
    let mut ms: Vec<f32> = frames.iter().map(|f| f.ms).collect();
    let avg_fps = if ms.is_empty() { 0.0 } else { 1000.0 / (ms.iter().sum::<f32>() / ms.len() as f32) };
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let low1_fps = if ms.is_empty() {
        0.0
    } else {
        let idx = (((ms.len() as f32) * 0.99).ceil() as usize).clamp(1, ms.len()) - 1;
        1000.0 / ms[idx].max(0.001)
    };
    let duration_s = match (frames.first(), frames.last()) {
        (Some(a), Some(b)) => b.t - a.t,
        _ => match (samples.first(), samples.last()) {
            (Some(a), Some(b)) => b.t - a.t,
            _ => 0.0,
        },
    };

    Report {
        duration_s,
        frames: frames.len(),
        avg_fps,
        low1_fps,
        total_events: total,
        manual_events: events.iter().filter(|e| e.manual).count(),
        unexplained,
        causes,
        bottleneck: bottleneck(samples),
    }
}

// ---------------------------------------------------------------- текстовий звіт

pub fn render_text(rep: &Report) -> String {
    let mut s = String::new();
    s.push_str("ЗВІТ ДІАГНОСТИКИ\n");
    s.push_str(&format!(
        "Тривалість: {:.0} с | кадрів: {} | середній FPS: {:.0} | 1% low: {:.0} FPS\n",
        rep.duration_s, rep.frames, rep.avg_fps, rep.low1_fps
    ));
    s.push_str(&format!(
        "Фризів: {} (позначених вручну: {}); без пояснення: {}\n",
        rep.total_events, rep.manual_events, rep.unexplained
    ));
    s.push_str(&format!("Основне обмеження: {}\n\n", rep.bottleneck));

    if rep.total_events == 0 {
        s.push_str("Фризів не виявлено.\n");
        return s;
    }
    if rep.causes.is_empty() {
        s.push_str("Причину не визначено: збігів із показниками системи не знайдено.\n");
        s.push_str("Спробуйте глибокий запис (wpr), перевірте драйвери й охолодження вручну.\n");
        return s;
    }
    s.push_str("Найімовірніші причини:\n");
    for (i, c) in rep.causes.iter().enumerate() {
        let conf = match c.confidence {
            Confidence::High => "висока",
            Confidence::Medium => "середня",
            Confidence::Low => "низька",
        };
        let kind = match c.remedy.kind {
            RemedyKind::Boost => "BOOST",
            RemedyKind::User => "ДІЯ КОРИСТУВАЧА",
            RemedyKind::Hardware => "ЗАЛІЗО",
        };
        s.push_str(&format!(
            "{}. {} - {} із {} фризів ({:.0}%), впевненість: {}\n",
            i + 1,
            c.title,
            c.events,
            rep.total_events,
            c.fraction * 100.0,
            conf
        ));
        for e in &c.evidence {
            s.push_str(&format!("     докази: {e}\n"));
        }
        s.push_str(&format!("     що робити [{kind}]: {}\n", c.remedy.text));
    }
    if rep.unexplained > 0 {
        s.push_str(&format!("\nБез пояснення лишилось фризів: {}.\n", rep.unexplained));
    }
    s
}

// ---------------------------------------------------------------- тести

#[cfg(test)]
mod tests {
    use super::*;

    fn make_frames(spikes: &[f64], total: f64) -> Vec<Frame> {
        let mut out = Vec::new();
        let (mut t, mut i) = (0.0f64, 0usize);
        while t < total {
            let ms = if i < spikes.len() && t >= spikes[i] {
                i += 1;
                150.0
            } else {
                16.7
            };
            out.push(Frame { t, ms });
            t += ms as f64 / 1000.0;
        }
        out
    }

    fn base_samples(total: u32) -> Vec<Sample> {
        (0..=total).map(|t| Sample::idle(t as f64)).collect()
    }

    fn spikes() -> Vec<f64> {
        (1..=10).map(|i| i as f64 * 10.0).collect()
    }

    #[test]
    fn noise_is_not_a_stutter() {
        let frames: Vec<Frame> = (0..3000)
            .map(|i| Frame { t: i as f64 * 0.017, ms: if i % 2 == 0 { 16.0 } else { 18.0 } })
            .collect();
        assert!(detect_stutters(&frames, &Config::default()).is_empty());
    }

    #[test]
    fn close_spikes_are_merged() {
        let mut frames = make_frames(&[], 20.0);
        // три важкі кадри поспіль у межах 0.3 с
        for f in frames.iter_mut() {
            if (f.t - 10.0).abs() < 0.02 || (f.t - 10.15).abs() < 0.02 || (f.t - 10.3).abs() < 0.02 {
                f.ms = 120.0;
            }
        }
        let ev = detect_stutters(&frames, &Config::default());
        assert_eq!(ev.len(), 1, "{ev:?}");
        assert!(ev[0].frames >= 2);
    }

    #[test]
    fn defender_disk_is_top_cause() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for sp in spikes() {
            let x = &mut s[(sp - 1.0) as usize];
            x.disk_latency_ms = 200.0;
            x.top_disk = vec![("MsMpEng.exe".into(), 80.0)];
        }
        let rep = analyze(&s, &frames, &[], Some("game.exe"), &Config::default());
        assert_eq!(rep.total_events, 10);
        assert_eq!(rep.unexplained, 0);
        let c = &rep.causes[0];
        assert!(c.title.contains("Defender"), "{}", c.title);
        assert_eq!(c.confidence, Confidence::High);
        assert_eq!(c.remedy.kind, RemedyKind::Boost);
        assert!((c.fraction - 1.0).abs() < 1e-6);
    }

    #[test]
    fn constantly_slow_disk_is_not_blamed() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for x in s.iter_mut() {
            x.disk_latency_ms = 80.0; // завжди повільний: не відрізняє фризи
        }
        let rep = analyze(&s, &frames, &[], None, &Config::default());
        assert!(rep.causes.is_empty(), "{:?}", rep.causes.iter().map(|c| &c.key).collect::<Vec<_>>());
        assert_eq!(rep.unexplained, 10);
        assert!(render_text(&rep).contains("Причину не визначено"));
    }

    #[test]
    fn game_itself_reading_disk_is_hardware() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for sp in spikes() {
            let x = &mut s[(sp - 1.0) as usize];
            x.disk_latency_ms = 150.0;
            x.top_disk = vec![("Game.exe".into(), 200.0)];
        }
        let rep = analyze(&s, &frames, &[], Some("game.exe"), &Config::default());
        assert_eq!(rep.causes[0].key, "disk_game");
        assert_eq!(rep.causes[0].remedy.kind, RemedyKind::Hardware);
    }

    #[test]
    fn memory_pressure_detected() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for sp in spikes() {
            let x = &mut s[(sp - 1.0) as usize];
            x.mem_avail_mb = 300.0;
            x.hard_faults_per_s = 900.0;
        }
        let rep = analyze(&s, &frames, &[], None, &Config::default());
        assert_eq!(rep.causes[0].key, "memory");
        assert_eq!(rep.causes[0].remedy.kind, RemedyKind::User);
    }

    #[test]
    fn memory_finding_names_biggest_consumers_without_the_game() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for x in s.iter_mut() {
            x.hard_faults_per_s = -1.0; // лічильник підкачки недоступний усюди
        }
        for sp in spikes() {
            let x = &mut s[(sp - 1.0) as usize];
            x.mem_avail_mb = 300.0;
            x.top_mem = vec![("game.exe".into(), 5000.0), ("chrome.exe".into(), 3200.0), ("discord.exe".into(), 900.0)];
        }
        let rep = analyze(&s, &frames, &[], Some("game.exe"), &Config::default());
        let c = &rep.causes[0];
        assert_eq!(c.key, "memory");
        assert!(c.remedy.text.contains("chrome.exe") && c.remedy.text.contains("discord.exe"));
        assert!(!c.remedy.text.contains("game.exe"), "саму гру закривати не радимо");
        assert!(c.evidence.iter().any(|e| e.contains("chrome.exe 3200 МБ")));
        assert!(c.evidence.iter().all(|e| e.contains("лічильник підкачки недоступний")));
    }

    #[test]
    fn memory_advice_skips_unknown_game_and_steam() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for x in s.iter_mut() {
            x.hard_faults_per_s = -1.0;
        }
        for sp in spikes() {
            let x = &mut s[(sp - 1.0) as usize];
            x.mem_avail_mb = 300.0;
            x.top_mem = vec![("cs2.exe".into(), 3400.0), ("steamwebhelper.exe".into(), 900.0), ("steam.exe".into(), 300.0), ("rustos_center.exe".into(), 177.0), ("explorer.exe".into(), 70.0)];
        }
        let rep = analyze(&s, &frames, &[], None, &Config::default());
        let c = &rep.causes[0];
        assert_eq!(c.key, "memory");
        assert!(!c.remedy.text.contains("cs2.exe") && !c.remedy.text.contains("steam") && !c.remedy.text.contains("rustos_") && !c.remedy.text.contains("explorer"), "{}", c.remedy.text);
        assert!(c.remedy.text.contains("більше ОЗП"));
    }

    #[test]
    fn background_browser_spike_found_and_game_ignored() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for x in s.iter_mut() {
            x.top_cpu = vec![("game.exe".into(), 90.0)]; // сама гра завжди зайнята: не винна
        }
        for sp in spikes() {
            s[(sp - 1.0) as usize].top_cpu.push(("chrome.exe".into(), 60.0));
        }
        let rep = analyze(&s, &frames, &[], Some("game.exe"), &Config::default());
        assert_eq!(rep.causes.len(), 1, "{:?}", rep.causes.iter().map(|c| &c.key).collect::<Vec<_>>());
        assert!(rep.causes[0].title.contains("Браузер"));
        assert_eq!(rep.causes[0].remedy.kind, RemedyKind::Boost);
    }

    #[test]
    fn manual_marker_becomes_event() {
        let frames = make_frames(&[], 60.0); // кадри рівні, автофризів немає
        let mut s = base_samples(60);
        s[29].disk_latency_ms = 300.0;
        s[29].top_disk = vec![("SearchIndexer.exe".into(), 50.0)];
        let rep = analyze(&s, &frames, &[30.0], None, &Config::default());
        assert_eq!(rep.total_events, 1);
        assert_eq!(rep.manual_events, 1);
        assert!(rep.causes[0].title.contains("Індексатор"));
    }

    #[test]
    fn marker_next_to_auto_stutter_does_not_duplicate() {
        let frames = make_frames(&[30.0], 60.0);
        let rep = analyze(&base_samples(60), &frames, &[30.5], None, &Config::default());
        assert_eq!(rep.total_events, 1);
        assert_eq!(rep.manual_events, 1);
    }

    #[test]
    fn thermal_and_dpc_and_network() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for x in s.iter_mut() {
            x.ping_ms = Some(20.0);
        }
        for sp in spikes() {
            let x = &mut s[(sp - 1.0) as usize];
            x.cpu_clock_pct = 55.0;
            x.dpc_pct = 12.0;
            x.ping_ms = Some(400.0);
        }
        let rep = analyze(&s, &frames, &[], None, &Config::default());
        let keys: Vec<&str> = rep.causes.iter().map(|c| c.key.as_str()).collect();
        assert!(keys.contains(&"thermal") && keys.contains(&"dpc") && keys.contains(&"network"), "{keys:?}");
    }

    #[test]
    fn bottleneck_classification() {
        let mut s = base_samples(10);
        for x in s.iter_mut() {
            x.gpu_util = 99.0;
        }
        assert!(bottleneck(&s).contains("GPU"));
        for x in s.iter_mut() {
            x.gpu_util = 60.0;
            x.cpu_max_core = 98.0;
            x.cpu_total = 30.0;
        }
        assert!(bottleneck(&s).contains("потік"));
    }

    #[test]
    fn fps_stats_sane() {
        let frames = make_frames(&[], 30.0);
        let rep = analyze(&base_samples(30), &frames, &[], None, &Config::default());
        assert!((rep.avg_fps - 59.9).abs() < 1.0, "{}", rep.avg_fps);
        assert!((rep.low1_fps - 59.9).abs() < 1.0);
        assert_eq!(rep.total_events, 0);
        assert!(render_text(&rep).contains("Фризів не виявлено"));
    }

    #[test]
    fn zero_faults_is_not_reported_as_unavailable() {
        let frames = make_frames(&spikes(), 110.0);
        let mut s = base_samples(110);
        for x in s.iter_mut() {
            x.hard_faults_per_s = 0.0;
        }
        for sp in spikes() {
            s[(sp - 1.0) as usize].mem_avail_mb = 300.0;
        }
        let rep = analyze(&s, &frames, &[], None, &Config::default());
        let c = &rep.causes[0];
        assert_eq!(c.key, "memory");
        assert!(c.evidence.iter().all(|e| e.contains("не зафіксовано") && !e.contains("недоступний")), "{:?}", c.evidence);
    }
}
