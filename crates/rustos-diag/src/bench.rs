//! Стендовий тест ПК: процесор, пам'ять, диск у фіксованих умовах.
//! Мета: порівнювати машину з BOOST і без нього без шуму від різних ігрових матчів.
//! Кожен вимір береться як найкращий з кількох коротких запусків (менше впливу випадкових перерв).

use std::hint::black_box;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct BenchConfig {
    /// Тривалість одного короткого запуску процесорного тесту.
    pub cpu_ms: u64,
    /// Розмір буфера для пропускної здатності пам'яті, МБ.
    pub mem_mb: usize,
    /// Розмір буфера для затримки пам'яті, МБ.
    pub lat_mb: usize,
    /// Розмір тестового файлу диска, МБ (0 = пропустити диск).
    pub disk_mb: usize,
    /// Тека для тестового файлу диска (типово системна тимчасова).
    pub disk_dir: Option<std::path::PathBuf>,
    /// Скільки разів повторювати вимір, береться найкращий.
    pub rounds: usize,
}

impl Default for BenchConfig {
    fn default() -> Self {
        BenchConfig { cpu_ms: 1000, mem_mb: 256, lat_mb: 128, disk_mb: 256, disk_dir: None, rounds: 5 }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BenchResult {
    pub threads: usize,
    /// Мільйонів простих операцій за секунду в одному потоці й на всіх потоках.
    pub cpu_single: f64,
    pub cpu_multi: f64,
    /// Читання пам'яті, ГБ/с.
    pub mem_gbps: f64,
    /// Затримка випадкового доступу до пам'яті, нс.
    pub mem_latency_ns: f64,
    /// Послідовний запис і читання диска без кешу ОС, МБ/с.
    pub disk_write_mbps: Option<f64>,
    pub disk_read_mbps: Option<f64>,
}

#[inline(never)]
fn spin(deadline: Instant, seed: u64) -> u64 {
    // Проста залежна арифметика: не векторизується й не оптимізується геть.
    let mut x = seed | 1;
    let mut ops = 0u64;
    while Instant::now() < deadline {
        for _ in 0..4096 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x = x.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(5);
        }
        ops += 4096 * 5;
    }
    black_box(x);
    ops
}

fn best_of<F: FnMut() -> f64>(rounds: usize, mut f: F) -> f64 {
    (0..rounds.max(1)).map(|_| f()).fold(0.0, f64::max)
}

pub fn cpu_single(cfg: &BenchConfig) -> f64 {
    best_of(cfg.rounds, || {
        let t = Instant::now();
        let ops = spin(t + Duration::from_millis(cfg.cpu_ms), 12345);
        ops as f64 / t.elapsed().as_secs_f64() / 1e6
    })
}

pub fn cpu_multi(cfg: &BenchConfig, threads: usize) -> f64 {
    best_of(cfg.rounds, || {
        let t = Instant::now();
        let deadline = t + Duration::from_millis(cfg.cpu_ms);
        let hs: Vec<_> = (0..threads).map(|i| std::thread::spawn(move || spin(deadline, 777 + i as u64))).collect();
        let total: u64 = hs.into_iter().map(|h| h.join().unwrap_or(0)).sum();
        total as f64 / t.elapsed().as_secs_f64() / 1e6
    })
}

pub fn mem_bandwidth(cfg: &BenchConfig) -> f64 {
    let n = cfg.mem_mb.max(1) * 1024 * 1024 / 8;
    let mut buf = vec![0u64; n];
    for (i, v) in buf.iter_mut().enumerate() {
        *v = i as u64; // заповнення фізично виділяє сторінки до виміру
    }
    let bytes = (n * 8) as f64;
    best_of(cfg.rounds, || {
        let t = Instant::now();
        let mut s = 0u64;
        for c in buf.chunks(8) {
            s = s.wrapping_add(c[0]).wrapping_add(c[1]).wrapping_add(c[2]).wrapping_add(c[3]).wrapping_add(c[4]).wrapping_add(c[5]).wrapping_add(c[6]).wrapping_add(c[7]);
        }
        black_box(s);
        bytes / t.elapsed().as_secs_f64() / 1e9
    })
}

pub fn mem_latency(cfg: &BenchConfig) -> f64 {
    let n = (cfg.lat_mb.max(1) * 1024 * 1024 / 8).max(16);
    // Випадковий єдиний цикл (алгоритм Саттоло): кожен доступ залежить від попереднього.
    let mut next: Vec<u64> = (0..n as u64).collect();
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    for i in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let j = (x % i as u64) as usize;
        next.swap(i, j);
    }
    let steps = (n / 2).clamp(1000, 4_000_000);
    let best = best_of(cfg.rounds, || {
        let t = Instant::now();
        let mut p = 0usize;
        for _ in 0..steps {
            p = next[p] as usize;
        }
        black_box(p);
        // Беремо обернену величину, щоб best_of (максимум) обирав найменшу затримку.
        1e9 / (t.elapsed().as_secs_f64() * 1e9 / steps as f64)
    });
    1e9 / best
}

#[cfg(windows)]
pub fn disk(cfg: &BenchConfig) -> Option<(f64, f64)> {
    use std::io::{Read, Write};
    use std::os::windows::fs::OpenOptionsExt;
    const NO_BUFFERING: u32 = 0x2000_0000;
    const WRITE_THROUGH: u32 = 0x8000_0000;
    const CHUNK: usize = 1024 * 1024;
    if cfg.disk_mb == 0 {
        return None;
    }
    let dir = cfg.disk_dir.clone().unwrap_or_else(std::env::temp_dir);
    let path = dir.join(format!("rustos-bench-{}.tmp", std::process::id()));
    // Без кешу ОС потрібен буфер, вирівняний по сектору.
    let mut raw = vec![0u8; CHUNK + 4096];
    let off = raw.as_ptr().align_offset(4096);
    let buf = &mut raw[off..off + CHUNK];
    for (i, b) in buf.iter_mut().enumerate() {
        *b = (i * 31 % 251) as u8;
    }
    let chunks = cfg.disk_mb;
    let result = (|| -> Option<(f64, f64)> {
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).custom_flags(NO_BUFFERING | WRITE_THROUGH).open(&path).ok()?;
        let t = Instant::now();
        for _ in 0..chunks {
            f.write_all(buf).ok()?;
        }
        let w = chunks as f64 / t.elapsed().as_secs_f64();
        drop(f);
        let mut f = std::fs::OpenOptions::new().read(true).custom_flags(NO_BUFFERING).open(&path).ok()?;
        let t = Instant::now();
        for _ in 0..chunks {
            f.read_exact(buf).ok()?;
        }
        let r = chunks as f64 / t.elapsed().as_secs_f64();
        Some((w, r))
    })();
    let _ = std::fs::remove_file(&path);
    result
}

/// Поза Windows кеш ОС спотворив би читання, тож диск не міряємо.
#[cfg(not(windows))]
pub fn disk(_cfg: &BenchConfig) -> Option<(f64, f64)> {
    None
}

/// Запускає всі виміри, повідомляючи про етап через `progress`.
pub fn run(cfg: &BenchConfig, mut progress: impl FnMut(&str)) -> BenchResult {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    progress("процесор: один потік");
    let cpu_single = cpu_single(cfg);
    progress("процесор: усі потоки");
    let cpu_multi = cpu_multi(cfg, threads);
    progress("пам'ять: швидкість");
    let mem_gbps = mem_bandwidth(cfg);
    progress("пам'ять: затримка");
    let mem_latency_ns = mem_latency(cfg);
    progress("диск");
    let d = disk(cfg);
    BenchResult { threads, cpu_single, cpu_multi, mem_gbps, mem_latency_ns, disk_write_mbps: d.map(|x| x.0), disk_read_mbps: d.map(|x| x.1) }
}

/// Рядки для Центру: `R<TAB>ключ<TAB>значення`.
pub fn format_lines(r: &BenchResult) -> Vec<String> {
    let mut v = vec![
        format!("R\tthreads\t{}", r.threads),
        format!("R\tcpu1\t{:.1}", r.cpu_single),
        format!("R\tcpun\t{:.1}", r.cpu_multi),
        format!("R\tmem_bw\t{:.2}", r.mem_gbps),
        format!("R\tmem_lat\t{:.1}", r.mem_latency_ns),
    ];
    if let Some(w) = r.disk_write_mbps {
        v.push(format!("R\tdisk_w\t{w:.0}"));
    }
    if let Some(x) = r.disk_read_mbps {
        v.push(format!("R\tdisk_r\t{x:.0}"));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quick() -> BenchConfig {
        BenchConfig { cpu_ms: 60, mem_mb: 8, lat_mb: 4, disk_mb: 4, disk_dir: None, rounds: 2 }
    }

    #[test]
    fn all_metrics_are_positive_and_sane() {
        let mut stages = Vec::new();
        let r = run(&quick(), |s| stages.push(s.to_string()));
        assert_eq!(stages.len(), 5);
        assert!(r.threads >= 1);
        assert!(r.cpu_single > 1.0 && r.cpu_multi > 1.0, "{r:?}");
        assert!(r.mem_gbps > 0.05 && r.mem_gbps < 2000.0, "{r:?}");
        assert!(r.mem_latency_ns > 0.1 && r.mem_latency_ns < 5000.0, "{r:?}");
        #[cfg(not(windows))]
        assert!(r.disk_write_mbps.is_none());
    }

    #[test]
    fn multi_thread_is_not_slower_than_single_by_much() {
        let c = quick();
        let one = cpu_single(&c);
        let n = cpu_multi(&c, 2);
        assert!(n > one * 0.5, "{n} vs {one}");
    }

    #[test]
    fn lines_have_expected_keys() {
        let r = BenchResult { threads: 4, cpu_single: 100.0, cpu_multi: 380.5, mem_gbps: 12.34, mem_latency_ns: 80.0, disk_write_mbps: Some(400.0), disk_read_mbps: None };
        let l = format_lines(&r);
        assert!(l.contains(&"R\tcpu1\t100.0".to_string()) && l.contains(&"R\tmem_bw\t12.34".to_string()) && l.contains(&"R\tdisk_w\t400".to_string()));
        assert!(!l.iter().any(|x| x.contains("disk_r")));
    }
}
