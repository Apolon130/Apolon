//! Збір даних у Windows: лічильники PDH (англійські назви, тож працює в будь-якій локалі),
//! час CPU та диск по процесах, клавіші F9/F10, запуск PresentMon, якщо він є.
use rustos_diag_core::Sample;
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
use windows_sys::Win32::Storage::FileSystem::CreateFileW;
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Performance::{
    PdhAddCounterW, PdhAddEnglishCounterW, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhGetFormattedCounterValue,
    PdhOpenQueryW, PDH_FMT_COUNTERVALUE, PDH_FMT_COUNTERVALUE_ITEM_W,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{GetProcessIoCounters, GetProcessTimes, OpenProcess, IO_COUNTERS};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

/// Дескриптори PDH у windows-sys 0.59 це звичайний isize.
#[allow(non_camel_case_types)]
type PDH_HQUERY = isize;
#[allow(non_camel_case_types)]
type PDH_HCOUNTER = isize;

const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
const PDH_MORE_DATA: u32 = 0x8000_07D2;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const VK_F9: i32 = 0x78;
pub const VK_F10: i32 = 0x79;

pub fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

struct H(HANDLE);
impl Drop for H {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

fn ok_status(s: u32) -> bool {
    s == 0 || s == 1 // VALID_DATA, NEW_DATA
}

struct Counters {
    q: PDH_HQUERY,
    cpu: Option<PDH_HCOUNTER>,
    cores: Vec<PDH_HCOUNTER>,
    dpc: Option<PDH_HCOUNTER>,
    irq: Option<PDH_HCOUNTER>,
    disk: Option<PDH_HCOUNTER>,
    mem: Option<PDH_HCOUNTER>,
    faults: Option<PDH_HCOUNTER>,
    clock: Option<PDH_HCOUNTER>,
    gpu: Option<PDH_HCOUNTER>,
    vram: Option<PDH_HCOUNTER>,
}

fn add(q: PDH_HQUERY, path: &str) -> Result<PDH_HCOUNTER, u32> {
    unsafe {
        let w = wide(path);
        let mut c: PDH_HCOUNTER = zeroed();
        let r = PdhAddEnglishCounterW(q, w.as_ptr(), 0, &mut c);
        if r == 0 {
            return Ok(c);
        }
        // Запасний варіант: звичайний PdhAddCounterW (як у typeperf). Допомагає, якщо
        // англійський переклад назв недоступний, але назви в системі й так англійські.
        let mut c2: PDH_HCOUNTER = zeroed();
        if PdhAddCounterW(q, w.as_ptr(), 0, &mut c2) == 0 {
            Ok(c2)
        } else {
            Err(r)
        }
    }
}

/// Пробує кілька шляхів по черзі; якщо жоден не спрацював, записує код останньої помилки.
fn add_any(q: PDH_HQUERY, label: &str, paths: &[String], problems: &mut Vec<String>) -> Option<PDH_HCOUNTER> {
    let mut last = 0u32;
    for p in paths {
        match add(q, p) {
            Ok(c) => return Some(c),
            Err(e) => last = e,
        }
    }
    problems.push(format!("{label}: помилка PDH {last:#x} [перевірено English+звичайний виклик]"));
    None
}

fn read_double(c: Option<PDH_HCOUNTER>) -> Option<f64> {
    let c = c?;
    unsafe {
        let mut v: PDH_FMT_COUNTERVALUE = zeroed();
        let mut ty = 0u32;
        let r = PdhGetFormattedCounterValue(c, PDH_FMT_DOUBLE, &mut ty, &mut v);
        if r != 0 || !ok_status(v.CStatus) {
            None
        } else {
            Some(v.Anonymous.doubleValue)
        }
    }
}

/// GPU: сума по процесах для кожного типу рушія, береться найбільший тип (як у диспетчері завдань).
fn read_gpu(c: Option<PDH_HCOUNTER>) -> Result<f32, String> {
    let c = c.ok_or_else(|| "лічильник не додано".to_string())?;
    unsafe {
        let mut size = 0u32;
        let mut count = 0u32;
        let r = PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, null_mut());
        if r != PDH_MORE_DATA || size == 0 {
            return Err(format!("перший виклик повернув {r:#x}"));
        }
        let mut buf = vec![0u64; (size as usize + 7) / 8];
        let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        let r = PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, items);
        if r != 0 {
            return Err(format!("читання масиву повернуло {r:#x}"));
        }
        let mut per_type: HashMap<String, f64> = HashMap::new();
        for i in 0..count as usize {
            let it = &*items.add(i);
            if !ok_status(it.FmtValue.CStatus) {
                continue;
            }
            let mut name = String::new();
            let p = it.szName;
            if !p.is_null() {
                let mut len = 0usize;
                while *p.add(len) != 0 && len < 512 {
                    len += 1;
                }
                name = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
            }
            let ty = name.rsplit_once("engtype_").map(|x| x.1.to_string()).unwrap_or_default();
            *per_type.entry(ty).or_insert(0.0) += it.FmtValue.Anonymous.doubleValue;
        }
        let m = per_type.values().cloned().fold(0.0f64, f64::max);
        Ok(m.min(100.0) as f32)
    }
}

/// Відеопам'ять, що зайнята, МБ: найбільше значення серед адаптерів (дискретна картка).
fn read_vram_used_mb(c: Option<PDH_HCOUNTER>) -> Option<f64> {
    let c = c?;
    unsafe {
        let mut size = 0u32;
        let mut count = 0u32;
        let r = PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, null_mut());
        if r != PDH_MORE_DATA || size == 0 {
            return None;
        }
        let mut buf = vec![0u64; (size as usize + 7) / 8];
        let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, items) != 0 {
            return None;
        }
        let mut best: Option<f64> = None;
        for i in 0..count as usize {
            let it = &*items.add(i);
            if !ok_status(it.FmtValue.CStatus) {
                continue;
            }
            let mb = it.FmtValue.Anonymous.doubleValue / 1_048_576.0;
            best = Some(best.map_or(mb, |b| b.max(mb)));
        }
        best
    }
}

/// Обсяг відеопам'яті з реєстру (команда reg query, без вікна). 0: не вдалося визначити.
fn read_vram_total_mb() -> f32 {
    let out = Command::new("reg")
        .args(["query", r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}", "/s", "/v", "HardwareInformation.qwMemorySize"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => rustos_diag::parse_vram_total_mb(&String::from_utf8_lossy(&o.stdout)).unwrap_or(0.0),
        Err(_) => 0.0,
    }
}

/// Відсоток зайнятої відеопам'яті; 0, якщо невідомо використання чи обсяг.
fn vram_pct(used_mb: Option<f64>, total_mb: f32) -> f32 {
    match used_mb {
        Some(u) if total_mb > 0.0 => ((u / total_mb as f64) * 100.0).clamp(0.0, 100.0) as f32,
        _ => 0.0,
    }
}


#[derive(Clone)]
struct ProcStat {
    start: u64,
    name: String,
    ticks: u64,
    io_bytes: u64,
    /// Робочий набір, МБ (0, якщо прочитати не вдалося).
    ws_mb: f32,
}

fn ft(f: &FILETIME) -> u64 {
    ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
}

fn snapshot() -> HashMap<u32, ProcStat> {
    let mut out = HashMap::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap as isize == -1 {
            return out;
        }
        let snap = H(snap);
        let mut e: PROCESSENTRY32W = zeroed();
        e.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap.0, &mut e) != 0;
        while ok {
            let pid = e.th32ProcessID;
            if pid > 4 {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if h as usize != 0 {
                    let h = H(h);
                    let (mut c, mut x, mut k, mut u): (FILETIME, FILETIME, FILETIME, FILETIME) =
                        (zeroed(), zeroed(), zeroed(), zeroed());
                    if GetProcessTimes(h.0, &mut c, &mut x, &mut k, &mut u) != 0 {
                        let mut io: IO_COUNTERS = zeroed();
                        let io_bytes = if GetProcessIoCounters(h.0, &mut io) != 0 {
                            io.ReadTransferCount.saturating_add(io.WriteTransferCount)
                        } else {
                            0
                        };
                        let mut pmc: PROCESS_MEMORY_COUNTERS = zeroed();
                        pmc.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
                        let ws_mb = if K32GetProcessMemoryInfo(h.0, &mut pmc, pmc.cb) != 0 {
                            (pmc.WorkingSetSize as f64 / 1_048_576.0) as f32
                        } else {
                            0.0
                        };
                        out.insert(
                            pid,
                            ProcStat { start: ft(&c), name: from_wide(&e.szExeFile), ticks: ft(&k) + ft(&u), io_bytes, ws_mb },
                        );
                    }
                }
            }
            ok = Process32NextW(snap.0, &mut e) != 0;
        }
    }
    out
}

pub fn process_running(name: &str) -> bool {
    let n = name.to_lowercase();
    snapshot().values().any(|p| p.name.to_lowercase() == n)
}

/// Розкладка DISK_PERFORMANCE (winioctl.h). Записана вручну, щоб не залежати від назв у windows-sys.
#[repr(C)]
#[derive(Clone, Copy)]
struct DiskPerf {
    bytes_read: i64,
    bytes_written: i64,
    read_time: i64,
    write_time: i64,
    idle_time: i64,
    read_count: u32,
    write_count: u32,
    queue_depth: u32,
    split_count: u32,
    query_time: i64,
    storage_device_number: u32,
    storage_manager_name: [u16; 8],
}

const IOCTL_DISK_PERFORMANCE: u32 = 0x0007_0020;
const OPEN_EXISTING: u32 = 3;
const FILE_SHARE_READ_WRITE: u32 = 3;

/// Затримка диска без лічильників PDH: IOCTL_DISK_PERFORMANCE для PhysicalDrive0..N.
/// Середній час операції за секунду = різниця (ReadTime+WriteTime) / різниця кількості операцій.
struct DiskWatch {
    drives: Vec<(H, Option<(i64, u64)>)>,
}

impl DiskWatch {
    fn open() -> Self {
        let mut drives = Vec::new();
        for i in 0..16 {
            let name = wide(&format!("\\\\.\\PhysicalDrive{i}"));
            let h = unsafe {
                CreateFileW(name.as_ptr(), 0, FILE_SHARE_READ_WRITE, null(), OPEN_EXISTING, 0, std::mem::zeroed())
            };
            if h as isize == -1 || h as usize == 0 {
                continue;
            }
            let w = H(h);
            if Self::query(&w).is_some() {
                drives.push((w, None));
            }
        }
        Self { drives }
    }

    fn available(&self) -> bool {
        !self.drives.is_empty()
    }

    fn query(h: &H) -> Option<DiskPerf> {
        unsafe {
            let mut d: DiskPerf = zeroed();
            let mut ret = 0u32;
            let ok = DeviceIoControl(
                h.0,
                IOCTL_DISK_PERFORMANCE,
                null(),
                0,
                &mut d as *mut DiskPerf as *mut c_void,
                size_of::<DiskPerf>() as u32,
                &mut ret,
                null_mut(),
            );
            if ok != 0 {
                Some(d)
            } else {
                None
            }
        }
    }

    /// Найбільша середня затримка (мс) серед дисків за час від попереднього виклику.
    fn sample(&mut self) -> f32 {
        let mut worst = 0.0f64;
        for (h, prev) in self.drives.iter_mut() {
            let Some(d) = Self::query(h) else { continue };
            let time = d.read_time.saturating_add(d.write_time);
            let count = d.read_count as u64 + d.write_count as u64;
            if let Some((pt, pc)) = *prev {
                let dc = count.saturating_sub(pc);
                if dc > 0 && time >= pt {
                    // 100-нс одиниці -> мілісекунди
                    let ms = (time - pt) as f64 / dc as f64 / 10_000.0;
                    if ms > worst {
                        worst = ms;
                    }
                }
            }
            *prev = Some((time, count));
        }
        worst as f32
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
}
#[link(name = "ntdll")]
extern "system" {
    fn NtQuerySystemInformation(class: u32, buf: *mut core::ffi::c_void, len: u32, ret: *mut u32) -> i32;
}

/// Запасні виміри без лічильників продуктивності (на ПК, де Memory/PhysicalDisk недоступні).
struct SysWatch {
    times: Option<(u64, u64, u64)>,
    reads: Option<(u32, Instant)>,
}

impl SysWatch {
    fn new() -> Self {
        let mut s = Self { times: None, reads: None };
        s.cpu_pct();
        s.pages_in_per_s();
        s
    }

    fn system_times() -> Option<(u64, u64, u64)> {
        let (mut i, mut k, mut u) = (0u64, 0u64, 0u64);
        if unsafe { GetSystemTimes(&mut i, &mut k, &mut u) } != 0 {
            Some((i, k, u))
        } else {
            None
        }
    }

    /// Завантаження CPU, % (за час від попереднього виклику).
    fn cpu_pct(&mut self) -> Option<f32> {
        let cur = Self::system_times()?;
        let r = self.times.and_then(|p| rustos_diag::cpu_busy_pct(p, cur));
        self.times = Some(cur);
        r
    }

    /// Сторінок прочитано з диска за секунду (як Pages Input/sec).
    fn pages_in_per_s(&mut self) -> Option<f32> {
        let mut buf = [0u8; 512];
        let mut ret = 0u32;
        let st = unsafe { NtQuerySystemInformation(2, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len() as u32, &mut ret) };
        if st < 0 {
            return None;
        }
        let n = rustos_diag::page_read_count(&buf)?;
        let now = Instant::now();
        let r = self.reads.map(|(p, at)| n.wrapping_sub(p) as f64 / now.duration_since(at).as_secs_f64().max(0.05)).map(|v| v as f32);
        self.reads = Some((n, now));
        r
    }
}

pub struct Collector {
    c: Counters,
    sys: SysWatch,
    ncores: usize,
    last_procs: HashMap<u32, ProcStat>,
    last_at: Instant,
    problems: Vec<String>,
    disk_watch: DiskWatch,
    /// Обсяг відеопам'яті, МБ (0: невідомо).
    vram_total_mb: f32,
}

fn mem_total_mb() -> f32 {
    unsafe {
        let mut m: MEMORYSTATUSEX = zeroed();
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            (m.ullTotalPhys / 1_048_576) as f32
        } else {
            0.0
        }
    }
}

fn mem_avail_mb() -> Option<f32> {
    unsafe {
        let mut m: MEMORYSTATUSEX = zeroed();
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            Some((m.ullAvailPhys / 1_048_576) as f32)
        } else {
            None
        }
    }
}

impl Collector {
    pub fn new() -> Result<Self, String> {
        unsafe {
            let mut q: PDH_HQUERY = zeroed();
            let r = PdhOpenQueryW(null(), 0, &mut q);
            if r != 0 {
                return Err(format!("PdhOpenQuery: код {r:#x}"));
            }
            let ncores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let mut problems: Vec<String> = Vec::new();
            let v = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
            let mut cores: Vec<PDH_HCOUNTER> = Vec::new();
            for i in 0..ncores.min(64) {
                let paths = v(&format!("\\Processor({i})\\% Processor Time"), &format!("\\Processor Information(0,{i})\\% Processor Time"));
                for p in &paths {
                    if let Ok(c) = add(q, p) {
                        cores.push(c);
                        break;
                    }
                }
            }
            if cores.is_empty() {
                problems.push("ядра CPU: жоден лічильник не додано".into());
            }
            let cpu = add_any(q, "CPU", &v("\\Processor(_Total)\\% Processor Time", "\\Processor Information(_Total)\\% Processor Time"), &mut problems);
            let dpc = add_any(q, "DPC", &v("\\Processor(_Total)\\% DPC Time", "\\Processor Information(_Total)\\% DPC Time"), &mut problems);
            let irq = add_any(q, "IRQ", &v("\\Processor(_Total)\\% Interrupt Time", "\\Processor Information(_Total)\\% Interrupt Time"), &mut problems);
            let disk = add(q, "\\PhysicalDisk(_Total)\\Avg. Disk sec/Transfer").ok();
            let mut disk_watch = DiskWatch::open();
            if disk.is_none() && !disk_watch.available() {
                problems.push("диск: недоступні і PDH, і IOCTL_DISK_PERFORMANCE".into());
            }
            disk_watch.sample(); // перший виклик лише запам'ятовує лічильники
            let mem = add(q, "\\Memory\\Available MBytes").ok();
            if mem.is_none() && mem_avail_mb().is_none() {
                problems.push("пам'ять: недоступні і PDH, і GlobalMemoryStatusEx".into());
            }
            let faults = add_any(q, "сторінкові помилки", &["\\Memory\\Pages Input/sec".to_string()], &mut problems);
            let clock = add_any(q, "частота CPU", &["\\Processor Information(_Total)\\% Processor Performance".to_string()], &mut problems);
            let gpu = add_any(q, "GPU", &["\\GPU Engine(*)\\Utilization Percentage".to_string()], &mut problems);
            // Відеопам'ять: використання (байти) по адаптерах; без цього лічильника відсоток лишається 0 («невідомо»).
            let vram = add(q, "\\GPU Adapter Memory(*)\\Dedicated Usage").ok();
            let c = Counters { q, cpu, cores, dpc, irq, disk, mem, faults, clock, gpu, vram };
            // Швидкісні лічильники потребують двох зборів.
            PdhCollectQueryData(q);
            std::thread::sleep(Duration::from_millis(400));
            PdhCollectQueryData(q);
            if c.cpu.is_some() && read_double(c.cpu).is_none() {
                problems.push("CPU: лічильник додано, але даних немає".into());
            }
            if c.disk.is_some() && read_double(c.disk).is_none() {
                problems.push("диск: лічильник додано, але даних немає".into());
            }
            if c.faults.is_some() && read_double(c.faults).is_none() {
                problems.push("підкачка (Pages Input/sec): лічильник додано, але даних немає".into());
            }
            if c.gpu.is_some() {
                if let Err(e) = read_gpu(c.gpu) {
                    problems.push(format!("GPU: {e}"));
                }
            }
            let vram_total_mb = read_vram_total_mb();
            Ok(Self { c, sys: SysWatch::new(), ncores, last_procs: snapshot(), last_at: Instant::now(), problems, disk_watch, vram_total_mb })
        }
    }

    /// Що не вдалося налаштувати (з кодами помилок).
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// Один замір. `t` лічильник сеансу в секундах.
    /// Легкий замір для живих показників: лише лічильники, без обходу всіх процесів.
    pub fn sample_light(&mut self, t: f64) -> Sample {
        unsafe {
            PdhCollectQueryData(self.c.q);
        }
        let mut s = Sample::idle(t);
        let c = &self.c;
        let cpu_fb = self.sys.cpu_pct();
        s.cpu_total = read_double(c.cpu).map(|v| v as f32).or(cpu_fb).unwrap_or(0.0);
        let disk_pdh = read_double(c.disk).map(|v| (v * 1000.0) as f32);
        let disk_ioctl = self.disk_watch.sample();
        // Лічильник PDH на деяких ПК віддає 0 або нічого: тоді беремо вимір через IOCTL, як у повному записі.
        s.disk_latency_ms = match disk_pdh {
            Some(v) if v > 0.0 => v,
            _ => disk_ioctl,
        };
        s.mem_avail_mb = read_double(c.mem).map(|v| v as f32).or_else(mem_avail_mb).unwrap_or(s.mem_avail_mb);
        s.gpu_util = read_gpu(c.gpu).unwrap_or(0.0);
        s.vram_used_pct = vram_pct(read_vram_used_mb(c.vram), self.vram_total_mb);
        // Частота CPU у % від базової; -1: лічильника немає (тоді в живих показниках «-»).
        s.cpu_clock_pct = read_double(c.clock).map(|v| v as f32).unwrap_or(-1.0);
        s.mem_total_mb = mem_total_mb();
        s
    }

    pub fn sample(&mut self, t: f64) -> Sample {
        let dt = self.last_at.elapsed().as_secs_f64().max(0.05);
        self.last_at = Instant::now();
        unsafe {
            PdhCollectQueryData(self.c.q);
        }
        let mut s = Sample::idle(t);
        let disk_pdh = read_double(self.c.disk);
        let disk_ioctl = self.disk_watch.sample();
        let c = &self.c;
        let cpu_fb = self.sys.cpu_pct();
        let faults_fb = self.sys.pages_in_per_s();
        s.cpu_total = read_double(c.cpu).map(|v| v as f32).or(cpu_fb).unwrap_or(0.0);
        let core_max = c.cores.iter().filter_map(|x| read_double(Some(*x))).fold(0.0f64, f64::max) as f32;
        s.cpu_max_core = if core_max > 0.0 { core_max } else { s.cpu_total };
        s.disk_latency_ms = disk_pdh.map(|v| (v * 1000.0) as f32).unwrap_or(disk_ioctl);
        s.mem_avail_mb = read_double(c.mem).map(|v| v as f32).or_else(mem_avail_mb).unwrap_or(s.mem_avail_mb);
        // −1 = лічильник не читається (відрізняємо від справжніх 0 читань підкачки).
        s.hard_faults_per_s = read_double(c.faults).map(|v| v.max(0.0) as f32).or(faults_fb.map(|v| v.max(0.0))).unwrap_or(-1.0);
        s.dpc_pct = read_double(c.dpc).unwrap_or(0.0) as f32;
        s.irq_pct = read_double(c.irq).unwrap_or(0.0) as f32;
        s.cpu_clock_pct = read_double(c.clock).unwrap_or(100.0) as f32;
        // Немає даних GPU -> 0 (аналіз це враховує у висновку про обмеження).
        s.gpu_util = read_gpu(c.gpu).unwrap_or(0.0);
        s.vram_used_pct = vram_pct(read_vram_used_mb(c.vram), self.vram_total_mb);
        s.temp_c = None;
        s.ping_ms = None;

        let now = snapshot();
        let mut cpu: Vec<(String, f32)> = Vec::new();
        let mut disk: Vec<(String, f32)> = Vec::new();
        for (pid, cur) in &now {
            if let Some(prev) = self.last_procs.get(pid) {
                if prev.start != cur.start {
                    continue;
                }
                let dticks = cur.ticks.saturating_sub(prev.ticks) as f64;
                let pct = dticks / (dt * 1.0e7 * self.ncores as f64) * 100.0;
                if pct >= 1.0 {
                    cpu.push((cur.name.clone(), pct as f32));
                }
                let mbs = cur.io_bytes.saturating_sub(prev.io_bytes) as f64 / dt / 1_048_576.0;
                if mbs >= 1.0 {
                    disk.push((cur.name.clone(), mbs as f32));
                }
            }
        }
        // Однойменні процеси (браузер) складаємо разом.
        s.top_cpu = top3(cpu);
        s.top_disk = top3(disk);
        // Пам'ять: усі живі процеси (не лише ті, що були в попередньому знімку); дрібні до 50 МБ ігноруємо.
        let mem: Vec<(String, f32)> = now.values().filter(|p| p.ws_mb >= 50.0).map(|p| (p.name.clone(), p.ws_mb)).collect();
        s.top_mem = top_n(mem, 4);
        s.mem_total_mb = mem_total_mb();
        self.last_procs = now;
        s
    }
}

fn top3(v: Vec<(String, f32)>) -> Vec<(String, f32)> {
    top_n(v, 3)
}

fn top_n(v: Vec<(String, f32)>, n: usize) -> Vec<(String, f32)> {
    let mut m: HashMap<String, f32> = HashMap::new();
    for (n, x) in v {
        *m.entry(n).or_insert(0.0) += x;
    }
    let mut v: Vec<(String, f32)> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    v.truncate(n);
    v
}

/// Шукає PresentMon*.exe поруч із програмою, у C:\RustOS\tools та за явним шляхом.
pub fn find_presentmon(explicit: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        let p = PathBuf::from(p);
        return if p.is_file() { Some(p) } else { None };
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(me) = std::env::current_exe() {
        if let Some(d) = me.parent() {
            dirs.push(d.to_path_buf());
            dirs.push(d.join("tools"));
        }
    }
    dirs.push(PathBuf::from(r"C:\RustOS\tools"));
    for d in dirs {
        if let Ok(rd) = std::fs::read_dir(&d) {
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

/// Запускає PresentMon: спершу з параметрами 2.x (`--name`), якщо одразу вийшов, то 1.x (`-name`).
pub fn spawn_presentmon(exe: &Path, game: Option<&str>, out: &Path) -> Option<Child> {
    let styles: [&[&str]; 2] = [
        &["--process_name", "{G}", "--output_file", "{O}", "--stop_existing_session", "--no_console_stats"],
        &["-process_name", "{G}", "-output_file", "{O}", "-stop_existing_session"],
    ];
    for st in styles {
        let mut args: Vec<String> = Vec::new();
        let mut i = 0;
        while i < st.len() {
            match st[i] {
                // без назви гри пишемо всі процеси: пропускаємо пару «-process_name <гра>»
                a if a.ends_with("process_name") && game.is_none() => i += 1,
                "{G}" => args.push(game.unwrap_or_default().to_string()),
                "{O}" => args.push(out.to_string_lossy().to_string()),
                x => args.push(x.to_string()),
            }
            i += 1;
        }
        let child = Command::new(exe)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        if let Ok(mut c) = child {
            std::thread::sleep(Duration::from_millis(1500));
            if let Ok(None) = c.try_wait() {
                return Some(c);
            }
        }
    }
    None
}
