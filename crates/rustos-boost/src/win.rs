//! Реалізація `System` для Windows. Лише std і windows-sys.
//! Нічого не завершує примусово: закриття лише через WM_CLOSE.
use rustos_boost_core::{Priority, Proc, Svc, System};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::ptr::null;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, BOOL, FILETIME, HANDLE, HWND, LPARAM};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Services::{
    CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW, QueryServiceStatus, StartServiceW,
    SC_HANDLE, SERVICE_STATUS,
};
use windows_sys::Win32::System::Threading::{
    GetPriorityClass, GetProcessInformation, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW,
    SetPriorityClass, SetProcessInformation, GetProcessAffinityMask, SetProcessAffinityMask,
};
use windows_sys::Win32::System::ProcessStatus::{K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW,
};

#[link(name = "kernel32")]
extern "system" {
    fn GetProcessWorkingSetSize(h: HANDLE, min: *mut usize, max: *mut usize) -> BOOL;
    fn SetProcessWorkingSetSize(h: HANDLE, min: usize, max: usize) -> BOOL;
}

/// Розділ «Керування процесором» і параметр «вимкнути глибокий сон» у схемі живлення (GUID не залежать від мови Windows).
const SUB_PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
const IDLE_DISABLE: &str = "5d76a2ca-e8c0-402f-a133-2158492d58ad";

const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const PROCESS_SET_INFORMATION: u32 = 0x0200;
const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
const PROCESS_SET_QUOTA: u32 = 0x0100;
const IDLE: u32 = 0x0000_0040;
const BELOW_NORMAL: u32 = 0x0000_4000;
const NORMAL: u32 = 0x0000_0020;
const ABOVE_NORMAL: u32 = 0x0000_8000;
const HIGH: u32 = 0x0000_0080;
const REALTIME: u32 = 0x0000_0100;
const PROCESS_POWER_THROTTLING: i32 = 4;
const EXECUTION_SPEED: u32 = 1;
const SC_MANAGER_CONNECT: u32 = 0x0001;
const SERVICE_QUERY_STATUS: u32 = 0x0004;
const SERVICE_START: u32 = 0x0010;
const SERVICE_STOP: u32 = 0x0020;
const SERVICE_CONTROL_STOP: u32 = 1;
const SERVICE_STOPPED: u32 = 1;
const SERVICE_RUNNING: u32 = 4;
const ERROR_SERVICE_ALREADY_RUNNING: u32 = 1056;
const ERROR_SERVICE_NOT_ACTIVE: u32 = 1062;
const WM_CLOSE: u32 = 0x0010;
const GW_OWNER: u32 = 4;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// GUID схеми «Висока продуктивність».
pub const HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

struct H(HANDLE);
impl Drop for H {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

struct Sc(SC_HANDLE);
impl Drop for Sc {
    fn drop(&mut self) {
        unsafe {
            CloseServiceHandle(self.0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Throttle {
    version: u32,
    control: u32,
    state: u32,
}

fn from_wide(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn open_proc(pid: u32, access: u32) -> Option<H> {
    let h = unsafe { OpenProcess(access, 0, pid) };
    if h as usize == 0 {
        None
    } else {
        Some(H(h))
    }
}

fn start_time(h: &H) -> Option<u64> {
    unsafe {
        let mut c: FILETIME = zeroed();
        let mut e: FILETIME = zeroed();
        let mut k: FILETIME = zeroed();
        let mut u: FILETIME = zeroed();
        if GetProcessTimes(h.0, &mut c, &mut e, &mut k, &mut u) == 0 {
            return None;
        }
        Some(((c.dwHighDateTime as u64) << 32) | c.dwLowDateTime as u64)
    }
}

fn image_path(h: &H) -> String {
    unsafe {
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        if QueryFullProcessImageNameW(h.0, 0, buf.as_mut_ptr(), &mut len) != 0 {
            String::from_utf16_lossy(&buf[..len as usize])
        } else {
            String::new()
        }
    }
}

fn get_eco(h: &H) -> bool {
    unsafe {
        let mut t = Throttle { version: 1, control: 0, state: 0 };
        let ok = GetProcessInformation(
            h.0,
            PROCESS_POWER_THROTTLING,
            &mut t as *mut Throttle as *mut c_void,
            size_of::<Throttle>() as u32,
        );
        ok != 0 && (t.control & EXECUTION_SPEED) != 0 && (t.state & EXECUTION_SPEED) != 0
    }
}

fn to_class(p: Priority) -> u32 {
    match p {
        Priority::Idle => IDLE,
        Priority::BelowNormal => BELOW_NORMAL,
        Priority::Normal => NORMAL,
        Priority::AboveNormal => ABOVE_NORMAL,
        Priority::High => HIGH,
        Priority::Realtime => REALTIME,
    }
}

fn from_class(c: u32) -> Priority {
    match c {
        IDLE => Priority::Idle,
        BELOW_NORMAL => Priority::BelowNormal,
        ABOVE_NORMAL => Priority::AboveNormal,
        HIGH => Priority::High,
        REALTIME => Priority::Realtime,
        _ => Priority::Normal,
    }
}

fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

/// Ім'я exe вікна на передньому плані (імовірно, гра).
pub fn foreground_exe() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd as usize == 0 {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let h = open_proc(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
        let p = image_path(&h);
        if p.is_empty() {
            None
        } else {
            Some(file_name(&p))
        }
    }
}

fn powercfg(args: &[&str]) -> Result<String, String> {
    let out = Command::new("powercfg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("powercfg: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(stdout)
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let txt = format!("{} {}", stdout.trim(), err.trim());
        let short: String = txt.chars().take(160).collect();
        Err(format!("powercfg код {:?}: {short}", out.status.code()))
    }
}

/// Чи варто взагалі перемикати схему живлення. Повертає причину пропуску.
/// Пропускаємо, якщо цільової схеми немає в `powercfg /list`, або активна вже
/// «продуктивна» (назва містить performance/продуктив/ultimate/bitsum/максим).
pub fn power_skip_reason(target: &str) -> Option<String> {
    let list = powercfg(&["/list"]).ok()?;
    let mut active_name = String::new();
    let mut has_target = false;
    for line in list.lines() {
        let Some(g) = find_guid(line) else { continue };
        if g.eq_ignore_ascii_case(target) {
            has_target = true;
        }
        if line.contains('*') {
            active_name = line.to_lowercase();
        }
    }
    if !has_target {
        return Some("цільової схеми живлення немає в системі".into());
    }
    const KEYS: [&str; 5] = ["performance", "продуктив", "ultimate", "bitsum", "максим"];
    if KEYS.iter().any(|k| active_name.contains(k)) {
        return Some("активна схема вже високопродуктивна".into());
    }
    None
}

/// Шукає перший GUID виду 8-4-4-4-12 у тексті (вивід powercfg локалізований, GUID ні).
fn find_guid(s: &str) -> Option<String> {
    let b: Vec<char> = s.chars().collect();
    let pat = [8usize, 4, 4, 4, 12];
    'start: for i in 0..b.len() {
        let mut pos = i;
        for (gi, len) in pat.iter().enumerate() {
            if gi > 0 {
                if b.get(pos) != Some(&'-') {
                    continue 'start;
                }
                pos += 1;
            }
            for _ in 0..*len {
                match b.get(pos) {
                    Some(c) if c.is_ascii_hexdigit() => pos += 1,
                    _ => continue 'start,
                }
            }
        }
        return Some(b[i..pos].iter().collect::<String>().to_lowercase());
    }
    None
}

struct CloseCtx {
    pid: u32,
    count: u32,
}

unsafe extern "system" fn close_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
    let ctx = &mut *(lp as *mut CloseCtx);
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == ctx.pid && IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER) as usize == 0 {
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
        ctx.count += 1;
    }
    1
}

unsafe extern "system" fn visible_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
    if IsWindowVisible(hwnd) != 0 {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let v = &mut *(lp as *mut Vec<u32>);
        v.push(pid);
    }
    1
}

fn cpu_ticks(h: &H) -> Option<u64> {
    unsafe {
        let mut c: FILETIME = zeroed();
        let mut e: FILETIME = zeroed();
        let mut k: FILETIME = zeroed();
        let mut u: FILETIME = zeroed();
        if GetProcessTimes(h.0, &mut c, &mut e, &mut k, &mut u) == 0 {
            return None;
        }
        let f = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        Some(f(k) + f(u))
    }
}

fn working_set_mb(h: &H) -> f32 {
    unsafe {
        let mut c: PROCESS_MEMORY_COUNTERS = zeroed();
        let cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        c.cb = cb;
        if K32GetProcessMemoryInfo(h.0, &mut c, cb) == 0 {
            return 0.0;
        }
        c.WorkingSetSize as f32 / 1_048_576.0
    }
}

/// Знімає показники всіх доступних процесів: пам'ять, CPU за `window_ms`, наявність видимого вікна, передній план.
/// Нічого не змінює в системі.
pub fn sample_infos(window_ms: u64) -> Vec<rustos_boost_core::advice::ProcInfo> {
    use rustos_boost_core::advice::ProcInfo;
    let sys = WinSystem::new(Vec::new());
    let procs = sys.processes();
    let mut t0: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    for p in &procs {
        if let Some(h) = open_proc(p.pid, PROCESS_QUERY_LIMITED_INFORMATION) {
            if let Some(t) = cpu_ticks(&h) {
                t0.insert(p.pid, t);
            }
        }
    }
    let began = std::time::Instant::now();
    std::thread::sleep(std::time::Duration::from_millis(window_ms));
    let elapsed_100ns = (began.elapsed().as_secs_f64() * 1.0e7).max(1.0);
    let ncores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;

    let mut visible: Vec<u32> = Vec::new();
    unsafe {
        EnumWindows(Some(visible_cb), &mut visible as *mut Vec<u32> as LPARAM);
    }
    let fg_name = foreground_exe().map(|n| n.to_lowercase());

    let mut out = Vec::new();
    for p in procs {
        let Some(h) = open_proc(p.pid, PROCESS_QUERY_LIMITED_INFORMATION) else { continue };
        let cpu = match (t0.get(&p.pid), cpu_ticks(&h)) {
            (Some(a), Some(b)) if b >= *a => ((b - a) as f64 / (elapsed_100ns * ncores) * 100.0) as f32,
            _ => 0.0,
        };
        out.push(ProcInfo {
            foreground: fg_name.as_deref() == Some(p.name.to_lowercase().as_str()),
            has_window: visible.contains(&p.pid),
            ws_mb: working_set_mb(&h),
            cpu_pct: cpu,
            pid: p.pid,
            name: p.name,
            path: p.path,
        });
    }
    out
}

fn open_service(name: &str, access: u32) -> Result<(Sc, Sc), (u32, String)> {
    unsafe {
        let scm = OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT);
        if scm as usize == 0 {
            let e = GetLastError();
            return Err((e, format!("немає доступу до диспетчера служб (код {e}); потрібні права адміністратора")));
        }
        let scm = Sc(scm);
        let w = to_wide(name);
        let svc = OpenServiceW(scm.0, w.as_ptr(), access);
        if svc as usize == 0 {
            let e = GetLastError();
            return Err((e, format!("службу {name} не відкрито (код {e})")));
        }
        Ok((scm, Sc(svc)))
    }
}

fn service_state(svc: &Sc) -> Option<u32> {
    unsafe {
        let mut st: SERVICE_STATUS = zeroed();
        if QueryServiceStatus(svc.0, &mut st) == 0 {
            None
        } else {
            Some(st.dwCurrentState)
        }
    }
}

pub struct WinSystem {
    /// Імена служб, які нас цікавлять (з конфігурації режиму).
    watch: Vec<String>,
}

/// Поточна маска ядер процесу; 0, якщо прочитати не вдалося.
fn affinity_mask(h: &H) -> u64 {
    let (mut proc_mask, mut sys_mask) = (0usize, 0usize);
    let ok = unsafe { GetProcessAffinityMask(h.0, &mut proc_mask, &mut sys_mask) };
    if ok == 0 {
        0
    } else {
        proc_mask as u64
    }
}

#[link(name = "ntdll")]
extern "system" {
    fn NtSetSystemInformation(class: i32, info: *mut c_void, len: u32) -> i32;
    fn NtQueryInformationProcess(h: HANDLE, class: u32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
    fn NtSetInformationProcess(h: HANDLE, class: u32, info: *mut c_void, len: u32) -> i32;
}

const PROCESS_IO_PRIORITY: u32 = 33;
const PROCESS_PAGE_PRIORITY: u32 = 39;

fn query_u32(h: &H, class: u32) -> Result<u32, String> {
    let mut v: u32 = 0;
    let mut ret: u32 = 0;
    let st = unsafe { NtQueryInformationProcess(h.0, class, &mut v as *mut u32 as *mut c_void, 4, &mut ret) };
    if st < 0 {
        Err(format!("NtQueryInformationProcess: статус {st:#x}"))
    } else {
        Ok(v)
    }
}

fn set_u32(h: &H, class: u32, mut v: u32) -> Result<(), String> {
    let st = unsafe { NtSetInformationProcess(h.0, class, &mut v as *mut u32 as *mut c_void, 4) };
    if st < 0 {
        Err(format!("NtSetInformationProcess: статус {st:#x}"))
    } else {
        Ok(())
    }
}

/// Очищає standby-список пам'яті Windows (потрібні права адміністратора й привілей SeProfileSingleProcess).
fn purge_standby_list() -> Result<(), String> {
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) == 0 {
            return Err("немає доступу до токена (потрібен адміністратор)".into());
        }
        let token = H(token);
        let name: Vec<u16> = "SeProfileSingleProcessPrivilege\0".encode_utf16().collect();
        let mut luid: windows_sys::Win32::Foundation::LUID = zeroed();
        if LookupPrivilegeValueW(null(), name.as_ptr(), &mut luid) == 0 {
            return Err("привілей не знайдено".into());
        }
        let tp = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
        if AdjustTokenPrivileges(token.0, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut()) == 0 || GetLastError() != 0 {
            return Err("привілей не надано (запустіть від адміністратора)".into());
        }
        // SystemMemoryListInformation = 80; команда 4 = MemoryPurgeStandbyList.
        let mut cmd: i32 = 4;
        let st = NtSetSystemInformation(80, &mut cmd as *mut i32 as *mut c_void, 4);
        if st < 0 {
            Err(format!("NtSetSystemInformation: статус {st:#x}"))
        } else {
            Ok(())
        }
    }
}

impl WinSystem {
    pub fn new(watch: Vec<String>) -> Self {
        Self { watch }
    }
}

impl System for WinSystem {
    fn processes(&self) -> Vec<Proc> {
        let mut out = Vec::new();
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
                    if let Some(h) = open_proc(pid, PROCESS_QUERY_LIMITED_INFORMATION) {
                        if let Some(start) = start_time(&h) {
                            out.push(Proc {
                                pid,
                                name: from_wide(&e.szExeFile),
                                start,
                                priority: from_class(GetPriorityClass(h.0)),
                                eco: get_eco(&h),
                                path: image_path(&h),
                                affinity: affinity_mask(&h),
                            });
                        }
                    }
                }
                ok = Process32NextW(snap.0, &mut e) != 0;
            }
        }
        out
    }

    fn services(&self) -> Vec<Svc> {
        let mut out = Vec::new();
        for name in &self.watch {
            if let Ok((_scm, svc)) = open_service(name, SERVICE_QUERY_STATUS) {
                if let Some(st) = service_state(&svc) {
                    out.push(Svc { name: name.clone(), running: st == SERVICE_RUNNING });
                }
            }
        }
        out
    }

    fn power_plan(&self) -> String {
        powercfg(&["/getactivescheme"]).ok().and_then(|t| find_guid(&t)).unwrap_or_default()
    }

    fn proc_start(&self, pid: u32) -> Option<u64> {
        let h = open_proc(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
        start_time(&h)
    }

    fn set_priority(&mut self, pid: u32, p: Priority) -> Result<(), String> {
        let h = open_proc(pid, PROCESS_SET_INFORMATION).ok_or_else(|| format!("немає доступу до процесу {pid}"))?;
        let ok = unsafe { SetPriorityClass(h.0, to_class(p)) };
        if ok == 0 {
            Err(format!("SetPriorityClass: код {}", unsafe { GetLastError() }))
        } else {
            Ok(())
        }
    }

    fn set_eco(&mut self, pid: u32, on: bool) -> Result<(), String> {
        let h = open_proc(pid, PROCESS_SET_INFORMATION).ok_or_else(|| format!("немає доступу до процесу {pid}"))?;
        // on: просимо систему обмежувати; off: повертаємо керування системі (маски 0).
        let t = if on {
            Throttle { version: 1, control: EXECUTION_SPEED, state: EXECUTION_SPEED }
        } else {
            Throttle { version: 1, control: 0, state: 0 }
        };
        let ok = unsafe {
            SetProcessInformation(
                h.0,
                PROCESS_POWER_THROTTLING,
                &t as *const Throttle as *const c_void,
                size_of::<Throttle>() as u32,
            )
        };
        if ok == 0 {
            Err(format!("SetProcessInformation: код {}", unsafe { GetLastError() }))
        } else {
            Ok(())
        }
    }

    fn set_affinity(&mut self, pid: u32, mask: u64) -> Result<(), String> {
        let h = open_proc(pid, PROCESS_SET_INFORMATION).ok_or_else(|| format!("немає доступу до процесу {pid}"))?;
        let ok = unsafe { SetProcessAffinityMask(h.0, mask as usize) };
        if ok == 0 {
            Err(format!("SetProcessAffinityMask: код {}", unsafe { GetLastError() }))
        } else {
            Ok(())
        }
    }

    fn get_io_mem(&self, pid: u32) -> Result<(u32, u32), String> {
        let h = open_proc(pid, PROCESS_QUERY_INFORMATION).ok_or_else(|| format!("немає доступу до процесу {pid}"))?;
        Ok((query_u32(&h, PROCESS_IO_PRIORITY)?, query_u32(&h, PROCESS_PAGE_PRIORITY)?))
    }

    fn set_io_mem(&mut self, pid: u32, io: u32, mem: u32) -> Result<(), String> {
        let h = open_proc(pid, PROCESS_SET_INFORMATION).ok_or_else(|| format!("немає доступу до процесу {pid}"))?;
        set_u32(&h, PROCESS_IO_PRIORITY, io)?;
        set_u32(&h, PROCESS_PAGE_PRIORITY, mem)
    }

    fn purge_standby(&mut self) -> Result<(), String> {
        purge_standby_list()
    }

    fn trim_memory(&mut self, pid: u32) -> Result<(), String> {
        let h = open_proc(pid, PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA)
            .ok_or_else(|| format!("немає доступу до процесу {pid}"))?;
        let ok = unsafe { K32EmptyWorkingSet(h.0) };
        if ok == 0 {
            Err(format!("EmptyWorkingSet: код {}", unsafe { GetLastError() }))
        } else {
            Ok(())
        }
    }

    fn get_working_set(&self, pid: u32) -> Result<(u64, u64), String> {
        let h = open_proc(pid, PROCESS_QUERY_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION)
            .ok_or_else(|| format!("немає доступу до процесу {pid}"))?;
        let (mut min, mut max) = (0usize, 0usize);
        if unsafe { GetProcessWorkingSetSize(h.0, &mut min, &mut max) } == 0 {
            Err(format!("GetProcessWorkingSetSize: код {}", unsafe { GetLastError() }))
        } else {
            Ok((min as u64, max as u64))
        }
    }

    fn set_working_set(&mut self, pid: u32, min: u64, max: u64) -> Result<(), String> {
        let h = open_proc(pid, PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA)
            .ok_or_else(|| format!("немає доступу до процесу {pid} (захист гри може це забороняти)"))?;
        if unsafe { SetProcessWorkingSetSize(h.0, min as usize, max as usize) } == 0 {
            Err(format!("SetProcessWorkingSetSize: код {}", unsafe { GetLastError() }))
        } else {
            Ok(())
        }
    }

    fn set_idle_disable(&mut self, scheme: &str, disable: bool) -> Result<(), String> {
        if scheme.is_empty() {
            return Err("порожній GUID схеми".into());
        }
        let v = if disable { "1" } else { "0" };
        powercfg(&["/setacvalueindex", scheme, SUB_PROCESSOR, IDLE_DISABLE, v])?;
        // Застосувати до активної схеми: setactive на ту саму схему перечитує значення.
        powercfg(&["/setactive", scheme]).map(|_| ())
    }

    fn close(&mut self, pid: u32) -> Result<(), String> {
        let mut ctx = CloseCtx { pid, count: 0 };
        unsafe {
            EnumWindows(Some(close_cb), &mut ctx as *mut CloseCtx as LPARAM);
        }
        if ctx.count == 0 {
            Err("немає видимих вікон; примусово не завершую".into())
        } else {
            Ok(())
        }
    }

    fn stop_service(&mut self, name: &str) -> Result<(), String> {
        let (_scm, svc) = open_service(name, SERVICE_QUERY_STATUS | SERVICE_STOP).map_err(|e| e.1)?;
        unsafe {
            let mut st: SERVICE_STATUS = zeroed();
            if ControlService(svc.0, SERVICE_CONTROL_STOP, &mut st) == 0 {
                let e = GetLastError();
                if e == ERROR_SERVICE_NOT_ACTIVE {
                    return Ok(());
                }
                return Err(format!("ControlService(stop): код {e}"));
            }
        }
        for _ in 0..50 {
            if service_state(&svc) == Some(SERVICE_STOPPED) {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        Err("служба не зупинилась за 10 с".into())
    }

    fn start_service(&mut self, name: &str) -> Result<(), String> {
        let (_scm, svc) = open_service(name, SERVICE_QUERY_STATUS | SERVICE_START).map_err(|e| e.1)?;
        unsafe {
            if StartServiceW(svc.0, 0, null()) == 0 {
                let e = GetLastError();
                if e == ERROR_SERVICE_ALREADY_RUNNING {
                    return Ok(());
                }
                return Err(format!("StartService: код {e}"));
            }
        }
        Ok(())
    }

    fn set_power_plan(&mut self, guid: &str) -> Result<(), String> {
        if guid.is_empty() {
            return Err("порожній GUID схеми".into());
        }
        powercfg(&["/setactive", guid])?;
        // Перевіряємо із затримкою: сторонні менеджери (Process Lasso, ParkControl)
        // повертають свою схему приблизно за секунду.
        std::thread::sleep(std::time::Duration::from_millis(1800));
        let active = powercfg(&["/getactivescheme"]).ok().and_then(|t| find_guid(&t)).unwrap_or_default();
        if active.eq_ignore_ascii_case(guid) {
            Ok(())
        } else {
            Err(format!("схему не змінено: активна {active}, очікувалась {guid} (за потреби перевірте `powercfg /list`)"))
        }
    }

    fn launch(&mut self, path: &str) -> Result<(), String> {
        Command::new(path).spawn().map(|_| ()).map_err(|e| format!("{e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_found_in_localized_text() {
        let t = "Схема живлення GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Збалансована)";
        assert_eq!(find_guid(t).as_deref(), Some("381b4222-f694-41f0-9685-ff5bb260df2e"));
        assert_eq!(find_guid("нема"), None);
    }
}

/// Вільна фізична пам'ять зараз, МБ (0, якщо не вдалося визначити).
pub fn avail_ram_mb() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            m.ullAvailPhys / 1_048_576
        } else {
            0
        }
    }
}

/// Обсяг фізичної пам'яті, МБ (0, якщо не вдалося визначити).
pub fn total_ram_mb() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            m.ullTotalPhys / 1_048_576
        } else {
            0
        }
    }
}
