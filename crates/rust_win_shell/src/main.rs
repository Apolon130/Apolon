#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chrono::Local;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Order, RichText,
    Stroke, Vec2,
};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{BOOL, LPARAM, POINT, RECT, TRUE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetCursorPos, GetSystemMetrics, GetWindowTextW, IsIconic, IsWindowVisible, SetWindowPos,
    SystemParametersInfoW, HWND_TOPMOST, SM_CXSCREEN, SM_CYSCREEN, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SPI_SETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW,
};

const RUSTOS_ROOT: &str = r"C:\RustOS";
const FONT_PATH: &str = r"C:\RustOS\fonts\ui.ttf";
const APPS_DIR: &str = r"C:\RustOS\Apps";
const BOOST_FLAG_NAME: &str = "game_boost_finished.flag";

/// Каталог налаштувань користувача: %LOCALAPPDATA%\RustOS. C:\RustOS після інсталяції лише для читання.
fn user_dir() -> PathBuf {
    match env::var_os("LOCALAPPDATA") {
        Some(b) if !b.is_empty() => PathBuf::from(b).join("RustOS"),
        _ => PathBuf::from(RUSTOS_ROOT),
    }
}

/// Спершу файл користувача, інакше типовий із C:\RustOS.
fn read_user_or_default(name: &str) -> Option<String> {
    fs::read_to_string(user_dir().join(name))
        .ok()
        .or_else(|| fs::read_to_string(Path::new(RUSTOS_ROOT).join(name)).ok())
}

fn write_user(name: &str, text: &str) {
    let d = user_dir();
    let _ = fs::create_dir_all(&d);
    let _ = fs::write(d.join(name), text);
}
const SPI_SETDESKWALLPAPER_VAL: u32 = 0x0014;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShellConfig {
    pub bar_height: f32,
    pub tile_gap: f32,
    pub auto_tile_default: bool,
    pub wallpaper_path: String,
    pub custom_games_dir: String,
    pub accent_rgb: [u8; 3],
    pub panel_rgb: [u8; 3],
    pub show_desktop_clock: bool,
    pub show_desktop_notes: bool,
    pub show_game_hud: bool,
    pub auto_hide_bar_in_boost: bool,
    pub enable_ping_hud: bool,
    pub ping_target_ip: [u8; 4],
    pub update_url: String,
    pub ignore_tiling_windows: Vec<String>,
    pub throttle_apps_on_game_start: Vec<String>,
    pub kill_apps_on_game_start: Vec<String>,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            bar_height: 34.0,
            tile_gap: 6.0,
            auto_tile_default: false,
            wallpaper_path: r"C:\RustOS\wallpaper.jpg".to_string(),
            custom_games_dir: r"D:\Games".to_string(),
            accent_rgb: [255, 56, 110],
            panel_rgb: [20, 22, 28],
            show_desktop_clock: true,
            show_desktop_notes: true,
            show_game_hud: true,
            auto_hide_bar_in_boost: true,
            enable_ping_hud: false,
            ping_target_ip: [1, 1, 1, 1],
            update_url: String::new(),
            ignore_tiling_windows: vec![
                "steam".into(),
                "riot client".into(),
                "battle.net".into(),
                "epic games".into(),
                "updater".into(),
                "installer".into(),
            ],
            throttle_apps_on_game_start: vec![
                "chrome.exe".into(),
                "msedge.exe".into(),
                "firefox.exe".into(),
                "brave.exe".into(),
                "Discord.exe".into(),
            ],
            kill_apps_on_game_start: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetItem {
    pub enabled: bool,
    pub pos_x: f32,
    pub pos_y: f32,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetsConfig {
    pub clock: WidgetItem,
    pub notes: WidgetItem,
}

impl Default for WidgetItem {
    fn default() -> Self {
        Self {
            enabled: true,
            pos_x: 20.0,
            pos_y: 52.0,
            content: String::new(),
        }
    }
}

impl Default for WidgetsConfig {
    fn default() -> Self {
        Self {
            clock: WidgetItem {
                enabled: true,
                pos_x: 20.0,
                pos_y: 52.0,
                content: "%H:%M · %d.%m.%Y".to_string(),
            },
            notes: WidgetItem {
                enabled: true,
                pos_x: 20.0,
                pos_y: 124.0,
                content: "RustOS LTSC · Плоский режим".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct LaunchEntry {
    pub name: String,
    pub path: PathBuf,
    pub source: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePopup {
    None,
    Search,
    Games,
    Clipboard,
    Widgets,
    Theme,
    Setup,
    Power,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePreset {
    pub id: &'static str,
    pub label: &'static str,
    pub panel_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
    pub wallpaper_file: &'static str,
}

pub const THEME_PRESETS: &[ThemePreset] = &[
    ThemePreset {
        id: "rustos_rose",
        label: "RustOS Rose",
        panel_rgb: [20, 22, 28],
        accent_rgb: [255, 56, 110],
        wallpaper_file: "wallpaper.jpg",
    },
    ThemePreset {
        id: "ltsc_slate",
        label: "LTSC Slate",
        panel_rgb: [22, 27, 36],
        accent_rgb: [94, 158, 255],
        wallpaper_file: "01_ltsc_slate_dark.jpg",
    },
    ThemePreset {
        id: "carbon_gaming",
        label: "Carbon Boost",
        panel_rgb: [18, 19, 23],
        accent_rgb: [224, 68, 92],
        wallpaper_file: "03_carbon_gaming.jpg",
    },
    ThemePreset {
        id: "teal_night",
        label: "Teal Flat",
        panel_rgb: [14, 24, 29],
        accent_rgb: [56, 198, 178],
        wallpaper_file: "04_deep_teal_night.jpg",
    },
    ThemePreset {
        id: "graphite_warm",
        label: "Graphite",
        panel_rgb: [24, 22, 21],
        accent_rgb: [218, 142, 74],
        wallpaper_file: "05_graphite_minimal.jpg",
    },
];

fn apply_theme_preset(
    config: &mut ShellConfig,
    preset: ThemePreset,
    apply_preset_wallpaper: bool,
    safe_mode: bool,
) -> String {
    config.panel_rgb = preset.panel_rgb;
    config.accent_rgb = preset.accent_rgb;

    let mut wp_applied = false;
    if apply_preset_wallpaper {
        let candidate_paths = [
            PathBuf::from(RUSTOS_ROOT).join(preset.wallpaper_file),
            PathBuf::from(RUSTOS_ROOT).join("Wallpapers").join(preset.wallpaper_file),
            PathBuf::from(RUSTOS_ROOT).join("wallpaper.jpg"),
        ];
        for cand in candidate_paths {
            if cand.exists() {
                let path_str = cand.to_string_lossy().to_string();
                config.wallpaper_path = path_str.clone();
                if !safe_mode {
                    set_desktop_wallpaper(&path_str);
                }
                wp_applied = true;
                break;
            }
        }
    }

    save_config(config);

    if wp_applied {
        format!("ТЕМА: {} (+ШПАЛЕРИ)", preset.label)
    } else {
        format!("ТЕМА: {}", preset.label)
    }
}

#[derive(Debug, Clone)]
pub struct StrictFlatPalette {
    pub bg_solid: Color32,
    pub surface_solid: Color32,
    pub surface_elevated: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub status_boost: Color32,
    pub status_safe: Color32,
}

impl StrictFlatPalette {
    pub fn from_config(cfg: &ShellConfig) -> Self {
        let [pr, pg, pb] = cfg.panel_rgb;
        let [ar, ag, ab] = cfg.accent_rgb;
        let bg_solid = Color32::from_rgb(pr, pg, pb);
        let surface_solid = Color32::from_rgb(
            pr.saturating_add(7),
            pg.saturating_add(7),
            pb.saturating_add(9),
        );
        let surface_elevated = Color32::from_rgb(
            pr.saturating_add(14),
            pg.saturating_add(14),
            pb.saturating_add(16),
        );
        Self {
            bg_solid,
            surface_solid,
            surface_elevated,
            border_subtle: Color32::from_rgb(56, 62, 74),
            border_strong: Color32::from_rgb(92, 100, 118),
            accent: Color32::from_rgb(ar, ag, ab),
            accent_text: Color32::WHITE,
            text_primary: Color32::from_rgb(238, 241, 246),
            text_secondary: Color32::from_rgb(162, 170, 184),
            status_boost: Color32::from_rgb(255, 196, 46),
            status_safe: Color32::from_rgb(86, 212, 148),
        }
    }
}

pub fn set_desktop_wallpaper(path: &str) {
    let p = Path::new(path);
    if !p.exists() {
        return;
    }
    let mut wide: Vec<u16> = path.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_SETDESKWALLPAPER_VAL,
            0,
            wide.as_mut_ptr() as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
    }
}

/// Резервує верх екрана під панель (як робить панель завдань), щоб максимізовані вікна не заходили під неї.
fn set_work_area(top: i32) {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return;
        }
        let mut r = RECT { left: 0, top: top.max(0), right: w, bottom: h };
        let _ = SystemParametersInfoW(
            SPI_SETWORKAREA,
            0,
            &mut r as *mut RECT as *mut _,
            SPIF_SENDCHANGE,
        );
    }
}

/// Позиція курсора в екранних пікселях.
fn cursor_screen_pos() -> Option<(i32, i32)> {
    let mut pt = POINT { x: 0, y: 0 };
    let ok = unsafe { GetCursorPos(&mut pt) };
    if ok != 0 {
        Some((pt.x, pt.y))
    } else {
        None
    }
}

fn load_config() -> ShellConfig {
    if let Some(raw) = read_user_or_default("config.json") {
        if let Ok(parsed) = serde_json::from_str::<ShellConfig>(&raw) {
            return parsed;
        }
    }
    ShellConfig::default()
}

fn save_config(cfg: &ShellConfig) {
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        write_user("config.json", &json);
    }
}

fn load_widgets(bar_height: f32) -> WidgetsConfig {
    if let Some(raw) = read_user_or_default("widgets.json") {
        if let Ok(mut parsed) = serde_json::from_str::<WidgetsConfig>(&raw) {
            let min_y = bar_height + 8.0;
            if parsed.clock.pos_y < min_y {
                parsed.clock.pos_y = min_y;
            }
            if parsed.notes.pos_y < min_y {
                parsed.notes.pos_y = min_y + 64.0;
            }
            return parsed;
        }
    }
    let mut w = WidgetsConfig::default();
    w.clock.pos_y = bar_height + 14.0;
    w.notes.pos_y = bar_height + 86.0;
    w
}

fn save_widgets(w: &WidgetsConfig) {
    if let Ok(json) = serde_json::to_string_pretty(w) {
        write_user("widgets.json", &json);
    }
}

fn is_service_exe_name(lower_name: &str) -> bool {
    // Точні/префіксні збіги, щоб не ховати ігри на кшталт "Crash Bandicoot" чи "Update Ninja".
    const PREFIXES: &[&str] = &["unins", "uninstall", "vc_redist", "vcredist", "crashhandler", "crashreport", "crashpad"];
    const SUFFIXES: &[&str] = &["_setup", "-setup", "_updater", "-updater", "_uninstall", "-uninstall"];
    const EXACT: &[&str] = &["setup", "update", "updater", "launcher_update", "видалити"];
    EXACT.iter().any(|k| lower_name == *k)
        || PREFIXES.iter().any(|k| lower_name.starts_with(k))
        || SUFFIXES.iter().any(|k| lower_name.ends_with(k))
}

fn scan_launch_entries(custom_games_dir: &str) -> (Vec<LaunchEntry>, Vec<LaunchEntry>) {
    let mut apps: Vec<LaunchEntry> = Vec::new();
    let mut games: Vec<LaunchEntry> = Vec::new();

    if let Ok(entries) = fs::read_dir(APPS_DIR) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if ext.eq_ignore_ascii_case("exe") {
                        let file_stem = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("App")
                            .to_string();
                        let lower = file_stem.to_lowercase();
                        if is_service_exe_name(&lower) {
                            continue;
                        }
                        apps.push(LaunchEntry {
                            name: file_stem,
                            path,
                            source: "Apps",
                        });
                    }
                }
            }
        }
    }

    let games_path = Path::new(custom_games_dir);
    if games_path.exists() && games_path.is_dir() {
        if let Ok(entries) = fs::read_dir(games_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                        if ext.eq_ignore_ascii_case("exe") {
                            let name = p
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("Game")
                                .to_string();
                            if !is_service_exe_name(&name.to_lowercase()) {
                                games.push(LaunchEntry {
                                    name,
                                    path: p,
                                    source: "Games",
                                });
                            }
                        }
                    }
                } else if p.is_dir() {
                    if let Ok(sub_entries) = fs::read_dir(&p) {
                        for sub in sub_entries.flatten() {
                            let sp = sub.path();
                            if sp.is_file() {
                                if let Some(ext) = sp.extension().and_then(|e| e.to_str()) {
                                    if ext.eq_ignore_ascii_case("exe") {
                                        let name = sp
                                            .file_stem()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("Game")
                                            .to_string();
                                        if !is_service_exe_name(&name.to_lowercase()) {
                                            games.push(LaunchEntry {
                                                name,
                                                path: sp,
                                                source: "Games",
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    (apps, games)
}

unsafe extern "system" fn enum_windows_proc(hwnd: windows_sys::Win32::Foundation::HWND, lparam: LPARAM) -> BOOL {
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return TRUE;
    }
    let mut title_buf = [0u16; 256];
    let len = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
    if len <= 0 {
        return TRUE;
    }
    let title = String::from_utf16_lossy(&title_buf[..len as usize]);
    let lower = title.to_lowercase();
    if lower.contains("rustwinshell")
        || lower.contains("rust-os")
        || lower.contains("program manager")
        || title.trim().is_empty()
    {
        return TRUE;
    }
    let list = &mut *(lparam as *mut Vec<windows_sys::Win32::Foundation::HWND>);
    list.push(hwnd);
    TRUE
}

fn tile_visible_windows(screen_w: f32, screen_h: f32, bar_h: f32, gap: f32, ignore_list: &[String]) {
    let mut hwnds: Vec<windows_sys::Win32::Foundation::HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(enum_windows_proc), &mut hwnds as *mut _ as LPARAM);
    }
    let filtered: Vec<_> = hwnds
        .into_iter()
        .filter(|&h| {
            let mut buf = [0u16; 128];
            let n = unsafe { GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32) };
            let t = String::from_utf16_lossy(&buf[..n.max(0) as usize]).to_lowercase();
            !ignore_list.iter().any(|ign| !ign.is_empty() && t.contains(&ign.to_lowercase()))
        })
        .collect();

    if filtered.is_empty() {
        return;
    }

    let top = bar_h + gap;
    let usable_h = (screen_h - top - gap).max(120.0);
    let count = filtered.len() as f32;
    let cols = if filtered.len() == 1 { 1.0 } else { 2.0 };
    let rows = (count / cols).ceil().max(1.0);
    let cell_w = ((screen_w - gap * (cols + 1.0)) / cols).max(200.0);
    let cell_h = ((usable_h - gap * (rows - 1.0)) / rows).max(120.0);

    for (idx, hwnd) in filtered.iter().enumerate() {
        let i = idx as f32;
        let col = i % (cols as usize) as f32;
        let row = (idx / (cols as usize)) as f32;
        let x = (gap + col * (cell_w + gap)) as i32;
        let y = (top + row * (cell_h + gap)) as i32;
        unsafe {
            let _ = SetWindowPos(
                *hwnd,
                std::ptr::null_mut(),
                x,
                y,
                cell_w as i32,
                cell_h as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

fn apply_strict_flat_visuals(ctx: &egui::Context, p: &StrictFlatPalette) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(6.0, 6.0);
    style.spacing.button_padding = Vec2::new(8.0, 4.0);
    style.spacing.window_margin = Margin::same(10);
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = p.bg_solid;
    style.visuals.window_fill = p.surface_solid;
    style.visuals.extreme_bg_color = p.bg_solid;
    style.visuals.faint_bg_color = p.surface_elevated;
    style.visuals.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    style.visuals.widgets.noninteractive.bg_fill = p.surface_solid;
    style.visuals.widgets.noninteractive.weak_bg_fill = p.surface_solid;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;

    style.visuals.widgets.inactive.bg_fill = p.surface_elevated;
    style.visuals.widgets.inactive.weak_bg_fill = p.surface_elevated;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;

    style.visuals.widgets.hovered.bg_fill = p.surface_elevated;
    style.visuals.widgets.hovered.weak_bg_fill = p.surface_elevated;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;

    style.visuals.widgets.active.bg_fill = p.accent;
    style.visuals.widgets.active.weak_bg_fill = p.accent;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.accent_text);
    style.visuals.widgets.active.corner_radius = CornerRadius::ZERO;

    style.visuals.window_shadow = egui::Shadow::NONE;
    style.visuals.popup_shadow = egui::Shadow::NONE;
    style.visuals.selection.bg_fill = p.accent;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_text);

    ctx.set_style(style);
}

fn load_ui_font(ctx: &egui::Context) {
    if let Ok(bytes) = fs::read(FONT_PATH) {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "rustos_ui".to_string(),
            egui::FontData::from_owned(bytes).into(),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, "rustos_ui".to_string());
        }
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            family.push("rustos_ui".to_string());
        }
        ctx.set_fonts(fonts);
    }
}

/// Шукає службовий exe поруч із оболонкою, потім у C:\RustOS (і Bin).
fn tool_path(name: &str) -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(me) = env::current_exe() {
        if let Some(d) = me.parent() {
            cands.push(d.join(name));
        }
    }
    cands.push(Path::new(RUSTOS_ROOT).join(name));
    cands.push(Path::new(RUSTOS_ROOT).join("Bin").join(name));
    cands.into_iter().find(|p| p.exists())
}

/// Запускає інструмент без вікна консоли й повертає останній рядок виводу.
fn run_tool_hidden(exe: &Path, args: &[&str]) -> String {
    use std::os::windows::process::CommandExt;
    match Command::new(exe).args(args).creation_flags(0x0800_0000).output() {
        Ok(o) => {
            let t = String::from_utf8_lossy(&o.stdout);
            let e = String::from_utf8_lossy(&o.stderr);
            let line = t.lines().rev().chain(e.lines().rev()).find(|l| !l.trim().is_empty()).unwrap_or("");
            if o.status.success() { line.trim().to_string() } else { format!("помилка: {}", line.trim()) }
        }
        Err(e) => format!("не запустилось: {e}"),
    }
}

/// Найновіший звіт діагностики (report.txt) у %LOCALAPPDATA%\RustOS\diag.
fn latest_diag_report() -> Option<PathBuf> {
    let dir = user_dir().join("diag");
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for e in fs::read_dir(dir).ok()?.flatten() {
        let r = e.path().join("report.txt");
        if let Ok(m) = fs::metadata(&r) {
            if let Ok(t) = m.modified() {
                if best.as_ref().map_or(true, |(bt, _)| t > *bt) {
                    best = Some((t, r));
                }
            }
        }
    }
    best.map(|(_, p)| p)
}

const SETUP_PROFILES: [&str; 3] = ["Minimal", "Office", "Gaming"];

/// Скрипт налаштування системи лежить у Setup\\WindowsSetup.ps1 поруч із оболонкою чи в C:\\RustOS.
fn setup_script_path() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(me) = env::current_exe() {
        if let Some(d) = me.parent() {
            c.push(d.join("Setup").join("WindowsSetup.ps1"));
        }
    }
    c.push(Path::new(RUSTOS_ROOT).join("Setup").join("WindowsSetup.ps1"));
    c.into_iter().find(|p| p.exists())
}

/// Запускає PowerShell-скрипт від імені адміністратора (запит UAC) у видимому вікні.
fn run_elevated_ps(script: &Path, extra: &[&str]) -> Result<(), String> {
    let mut list = String::from("'-NoExit','-ExecutionPolicy','Bypass','-File'");
    list.push_str(&format!(",'\"{}\"'", script.display().to_string().replace('\'', "''")));
    for a in extra {
        list.push_str(&format!(",'{}'", a.replace('\'', "''")));
    }
    let cmd = format!("Start-Process -FilePath powershell.exe -Verb RunAs -ArgumentList {list}");
    Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &cmd])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

struct RustWinShellApp {
    config: ShellConfig,
    widgets: WidgetsConfig,
    safe_mode: bool,
    boost_active: bool,
    active_workspace: u8,
    auto_tile: bool,
    popup: ActivePopup,
    search_query: String,
    clipboard_text: String,
    apps_list: Vec<LaunchEntry>,
    games_list: Vec<LaunchEntry>,
    last_refresh: Instant,
    hit_rects: Vec<egui::Rect>,
    passthrough: bool,
    apply_preset_wallpaper: bool,
    status_msg: String,
    tool_result: Arc<Mutex<Option<String>>>,
    last_game: Option<String>,
    setup_profile: usize,
    setup_install_apps: bool,
    setup_rust_apps: bool,
}

impl RustWinShellApp {
    fn new(cc: &eframe::CreationContext<'_>, safe_mode: bool) -> Self {
        load_ui_font(&cc.egui_ctx);
        let config = load_config();
        let widgets = load_widgets(config.bar_height);
        let palette = StrictFlatPalette::from_config(&config);
        apply_strict_flat_visuals(&cc.egui_ctx, &palette);

        if !safe_mode && Path::new(&config.wallpaper_path).exists() {
            set_desktop_wallpaper(&config.wallpaper_path);
        }

        if !safe_mode {
            set_work_area(config.bar_height.clamp(28.0, 52.0) as i32);
        }

        let (apps_list, games_list) = scan_launch_entries(&config.custom_games_dir);

        Self {
            auto_tile: config.auto_tile_default,
            config,
            widgets,
            safe_mode,
            boost_active: false,
            active_workspace: 1,
            popup: ActivePopup::None,
            search_query: String::new(),
            clipboard_text: String::new(),
            apps_list,
            games_list,
            last_refresh: Instant::now(),
            hit_rects: Vec::new(),
            passthrough: false,
            apply_preset_wallpaper: false,
            status_msg: "ГОТОВО · FLAT".to_string(),
            tool_result: Arc::new(Mutex::new(None)),
            last_game: None,
            setup_profile: 0,
            setup_install_apps: false,
            setup_rust_apps: false,
        }
    }

    fn launch_path(&mut self, path: &Path) {
        match Command::new(path).spawn() {
            Ok(_) => {
                self.last_game = path.file_name().and_then(|n| n.to_str()).map(|s| s.to_string());
                self.status_msg = format!(
                    "ЗАПУЩЕНО: {}",
                    path.file_name().and_then(|n| n.to_str()).unwrap_or("exe")
                );
                self.popup = ActivePopup::None;
            }
            Err(e) => {
                self.status_msg = format!("ПОМИЛКА ЗАПУСКУ: {e}");
            }
        }
    }

    fn trigger_boost(&mut self) {
        let Some(exe) = tool_path("rustos_boost.exe") else {
            self.status_msg = "BOOST: не знайдено rustos_boost.exe".to_string();
            return;
        };
        self.boost_active = true;
        self.status_msg = "RUST-OS · BOOST…".to_string();
        let game = self.last_game.clone();
        let out = Arc::clone(&self.tool_result);
        std::thread::spawn(move || {
            let mut args: Vec<&str> = vec!["on", "--mode", "social"];
            if let Some(g) = game.as_deref() {
                args.push("--game");
                args.push(g);
            }
            let r = run_tool_hidden(&exe, &args);
            if let Ok(mut m) = out.lock() {
                *m = Some(format!("BOOST: {r}"));
            }
        });
    }

    fn stop_boost(&mut self) {
        self.boost_active = false;
        self.status_msg = "BOOST: відновлюю…".to_string();
        let _ = fs::remove_file(user_dir().join(BOOST_FLAG_NAME));
        if let Some(exe) = tool_path("rustos_boost.exe") {
            let out = Arc::clone(&self.tool_result);
            std::thread::spawn(move || {
                let r = run_tool_hidden(&exe, &["off"]);
                if let Ok(mut m) = out.lock() {
                    *m = Some(format!("ГОТОВО · {r}"));
                }
            });
        } else {
            self.status_msg = "ГОТОВО · FLAT".to_string();
        }
    }

    fn run_setup(&mut self, dry: bool) {
        let Some(script) = setup_script_path() else {
            self.status_msg = "НАЛАШТУВАННЯ: не знайдено Setup\\WindowsSetup.ps1".to_string();
            return;
        };
        let prof = SETUP_PROFILES[self.setup_profile.min(2)];
        let mut extra = vec![
            "-SetupProfile",
            prof,
            "-InstallApps",
            if self.setup_install_apps { "Yes" } else { "No" },
        ];
        if self.setup_install_apps && self.setup_rust_apps {
            extra.push("-WithRustApps");
        }
        if dry {
            extra.push("-DryRun");
        }
        self.status_msg = match run_elevated_ps(&script, &extra) {
            Ok(()) => format!("НАЛАШТУВАННЯ: {} ({prof}) у вікні PowerShell", if dry { "огляд змін" } else { "застосування" }),
            Err(e) => format!("НАЛАШТУВАННЯ: помилка запуску: {e}"),
        };
    }

    fn run_setup_undo(&mut self) {
        let undo = Path::new(r"C:\Support\Scripts\Undo.ps1");
        if !undo.exists() {
            self.status_msg = "ВІДКАТ: Undo.ps1 не знайдено (скрипт ще не застосовувався)".to_string();
            return;
        }
        self.status_msg = match run_elevated_ps(undo, &[]) {
            Ok(()) => "ВІДКАТ: запущено Undo.ps1".to_string(),
            Err(e) => format!("ВІДКАТ: помилка запуску: {e}"),
        };
    }

    fn start_diag(&mut self) {
        match tool_path("rustos_diag.exe") {
            Some(exe) => {
                // Без вікна консолі: F9/F10 читаються глобально, звіт зберігається у report.txt.
                use std::os::windows::process::CommandExt;
                let _ = Command::new(exe).arg("record").creation_flags(0x0800_0000).spawn();
                self.status_msg = "ДІАГНОСТИКА: запис іде (F9 — позначка)".to_string();
            }
            None => self.status_msg = "ДІАГНОСТИКА: не знайдено rustos_diag.exe".to_string(),
        }
    }

    fn open_diag_report(&mut self) {
        match latest_diag_report() {
            Some(p) => {
                let _ = Command::new("notepad.exe").arg(p).spawn();
            }
            None => self.status_msg = "ЗВІТ: записів діагностики ще немає".to_string(),
        }
    }

    fn exit_to_explorer(&mut self) {
        set_work_area(0);
        // Під наглядачем (rustos_init) Explorer запускає він сам після коду виходу 0.
        if env::var_os("RUSTOS_SUPERVISED").is_none() {
            let _ = Command::new("explorer.exe").spawn();
        }
        std::process::exit(0);
    }
}

impl eframe::App for RustWinShellApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let palette = StrictFlatPalette::from_config(&self.config);
        apply_strict_flat_visuals(ctx, &palette);

        ctx.input(|i| {
            if i.key_pressed(Key::Space) && i.modifiers.alt {
                self.popup = if self.popup == ActivePopup::Search {
                    ActivePopup::None
                } else {
                    ActivePopup::Search
                };
            }
            if i.key_pressed(Key::G) && i.modifiers.alt {
                if self.boost_active {
                    self.stop_boost();
                } else {
                    self.trigger_boost();
                }
            }
            if i.key_pressed(Key::Escape) && !i.modifiers.any() {
                self.popup = ActivePopup::None;
            }
        });

        if let Ok(mut m) = self.tool_result.lock() {
            if let Some(t) = m.take() {
                if t.starts_with("BOOST: помилка") || t.starts_with("BOOST: не запуст") {
                    self.boost_active = false;
                }
                self.status_msg = t;
            }
        }

        if self.last_refresh.elapsed() >= Duration::from_secs(5) {
            let (a, g) = scan_launch_entries(&self.config.custom_games_dir);
            self.apps_list = a;
            self.games_list = g;
            if let Ok(flag) = fs::read_to_string(user_dir().join(BOOST_FLAG_NAME)) {
                if flag.starts_with("finished") {
                    self.boost_active = false;
                    self.status_msg = "ГОТОВО · FLAT".to_string();
                }
            }
            self.last_refresh = Instant::now();
        }

        // Прозорість для кліків: вікно займає весь екран, але ловить мишу лише над власними елементами.
        // Позиції елементів беремо з минулого кадру (hit_rects).
        ctx.request_repaint_after(Duration::from_millis(if self.boost_active { 100 } else { 33 }));
        {
            let ppp = ctx.pixels_per_point().max(0.5);
            let dragging = ctx.input(|i| i.pointer.any_down());
            if !dragging {
                if let Some((cx, cy)) = cursor_screen_pos() {
                    let p = egui::pos2(cx as f32 / ppp, cy as f32 / ppp);
                    let over_ui = self
                        .hit_rects
                        .iter()
                        .any(|r| r.expand(3.0).contains(p));
                    let want_pass = !over_ui;
                    if want_pass != self.passthrough {
                        self.passthrough = want_pass;
                        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(want_pass));
                    }
                }
            }
        }
        let mut rects: Vec<egui::Rect> = Vec::new();

        let screen_rect = ctx.input(|i| i.screen_rect());
        let bar_h = self.config.bar_height.clamp(28.0, 52.0);

        let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
        let near_top = pointer_pos.map(|p| p.y <= bar_h + 8.0).unwrap_or(false);
        let popup_open = self.popup != ActivePopup::None;
        let hide_top_bar = self.boost_active && self.config.auto_hide_bar_in_boost && !near_top && !popup_open;
        let effective_bar_h = if hide_top_bar { 0.0 } else { bar_h };

        if hide_top_bar {
            let pill = egui::Area::new(Id::new("rustos_boost_topbar_pill"))
                .order(Order::Foreground)
                .fixed_pos(egui::pos2(12.0, 4.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(palette.bg_solid)
                        .stroke(Stroke::new(1.0_f32, palette.status_boost))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("BOOST · ПАНЕЛЬ ПРИХОВАНА")
                                        .strong()
                                        .size(10.5)
                                        .color(palette.status_boost),
                                );
                                if ui.small_button("⏹ Стоп").clicked() {
                                    self.stop_boost();
                                }
                            });
                        });
                });
            rects.push(pill.response.rect);
        }

        // 1. Strict flat top bar (auto-hidden during active BOOST unless hovered near top or popup open)
        if !hide_top_bar {
            rects.push(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                Vec2::new(screen_rect.width(), bar_h),
            ));
            egui::TopBottomPanel::top("rustos_top_bar")
                .exact_height(bar_h)
                .frame(
                    Frame::new()
                        .fill(palette.bg_solid)
                        .stroke(Stroke::new(1.0_f32, palette.border_strong))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(8, 2)),
                )
                .show(ctx, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let badge_label = if self.safe_mode {
                        "RUST-OS · SAFE"
                    } else if self.boost_active {
                        "RUST-OS · BOOST"
                    } else {
                        "RUST-OS"
                    };
                    let badge_col = if self.safe_mode {
                        palette.status_safe
                    } else if self.boost_active {
                        palette.status_boost
                    } else {
                        palette.accent
                    };

                    Frame::new()
                        .fill(palette.surface_elevated)
                        .stroke(Stroke::new(1.0_f32, badge_col))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(badge_label)
                                    .strong()
                                    .size(12.0)
                                    .color(badge_col),
                            );
                        });

                    ui.separator();

                    if ui.button("🔍 Пошук").clicked() {
                        self.popup = if self.popup == ActivePopup::Search {
                            ActivePopup::None
                        } else {
                            ActivePopup::Search
                        };
                    }

                    if ui.button("🎮 Ігри").clicked() {
                        self.popup = if self.popup == ActivePopup::Games {
                            ActivePopup::None
                        } else {
                            ActivePopup::Games
                        };
                    }

                    ui.separator();

                    for ws in 1..=4 {
                        let selected = self.active_workspace == ws;
                        let btn = egui::Button::new(format!("WS {ws}")).selected(selected);
                        if ui.add(btn).clicked() {
                            self.active_workspace = ws;
                        }
                    }

                    ui.separator();

                    let tile_btn = egui::Button::new("⊞ Tile").selected(self.auto_tile);
                    if ui.add(tile_btn).clicked() {
                        self.auto_tile = !self.auto_tile;
                        if self.auto_tile {
                            tile_visible_windows(
                                screen_rect.width(),
                                screen_rect.height(),
                                bar_h,
                                self.config.tile_gap,
                                &self.config.ignore_tiling_windows,
                            );
                        }
                    }

                    if ui.button("📋 Буфер").clicked() {
                        self.clipboard_text = ui.ctx().input(|i| {
                            i.events
                                .iter()
                                .filter_map(|ev| match ev {
                                    egui::Event::Paste(s) => Some(s.clone()),
                                    _ => None,
                                })
                                .last()
                                .unwrap_or_else(|| self.clipboard_text.clone())
                        });
                        self.popup = if self.popup == ActivePopup::Clipboard {
                            ActivePopup::None
                        } else {
                            ActivePopup::Clipboard
                        };
                    }

                    if ui.button("🧩 Віджети").clicked() {
                        self.popup = if self.popup == ActivePopup::Widgets {
                            ActivePopup::None
                        } else {
                            ActivePopup::Widgets
                        };
                    }

                    if ui.button("🎨 Тема").clicked() {
                        self.popup = if self.popup == ActivePopup::Theme {
                            ActivePopup::None
                        } else {
                            ActivePopup::Theme
                        };
                    }

                    if self.boost_active {
                        if ui.button("⏹ Стоп Boost").clicked() {
                            self.stop_boost();
                        }
                    } else if ui.button("⚡ Boost").clicked() {
                        self.trigger_boost();
                    }

                    if ui.button("📈 Діагностика").clicked() {
                        self.start_diag();
                    }
                    if ui.button("📄 Звіт").clicked() {
                        self.open_diag_report();
                    }
                    if ui.button("🛠 Система").clicked() {
                        self.popup = if self.popup == ActivePopup::Setup {
                            ActivePopup::None
                        } else {
                            ActivePopup::Setup
                        };
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("⏻ Живлення").clicked() {
                            self.popup = if self.popup == ActivePopup::Power {
                                ActivePopup::None
                            } else {
                                ActivePopup::Power
                            };
                        }
                        let now_str = Local::now().format("%H:%M").to_string();
                        ui.label(
                            RichText::new(format!("{now_str} · {}", self.status_msg))
                                .size(11.5)
                                .color(palette.text_secondary),
                        );
                    });
                });
            });
        }

        // 2. Compact BOOST HUD when active and enabled
        if self.boost_active && self.config.show_game_hud {
            egui::Area::new(Id::new("rustos_boost_hud"))
                .order(Order::Foreground)
                .fixed_pos(egui::pos2((screen_rect.width() - 250.0).max(16.0), effective_bar_h + 10.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(palette.bg_solid)
                        .stroke(Stroke::new(1.0_f32, palette.status_boost))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("RUST-OS · BOOST HUD")
                                    .strong()
                                    .size(11.5)
                                    .color(palette.status_boost),
                            );
                            if self.config.enable_ping_hud {
                                ui.label(
                                    RichText::new(format!(
                                        "Target: {}.{}.{}.{}",
                                        self.config.ping_target_ip[0],
                                        self.config.ping_target_ip[1],
                                        self.config.ping_target_ip[2],
                                        self.config.ping_target_ip[3]
                                    ))
                                    .size(11.0)
                                    .color(palette.text_primary),
                                );
                            }
                        });
                });
        }

        // 3. Draggable strict/flat desktop widgets (Clock & Notes)
        let mut widgets_changed = false;
        let min_widget_y = effective_bar_h + 6.0;

        if !self.boost_active && self.config.show_desktop_clock && self.widgets.clock.enabled {
            let clock_resp = egui::Area::new(Id::new("rustos_widget_clock"))
                .order(Order::Background)
                .current_pos(egui::pos2(
                    self.widgets.clock.pos_x,
                    self.widgets.clock.pos_y.max(min_widget_y),
                ))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(palette.surface_solid)
                        .stroke(Stroke::new(1.0_f32, palette.border_strong))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            let fmt = if self.widgets.clock.content.trim().is_empty() {
                                "%H:%M · %d.%m.%Y"
                            } else {
                                self.widgets.clock.content.as_str()
                            };
                            let text = Local::now().format(fmt).to_string();
                            ui.label(
                                RichText::new(text)
                                    .strong()
                                    .size(18.0)
                                    .color(palette.text_primary),
                            );
                        });
                });

            rects.push(clock_resp.response.rect);
            if clock_resp.response.dragged() {
                let d = clock_resp.response.drag_delta();
                self.widgets.clock.pos_x = (self.widgets.clock.pos_x + d.x).max(0.0);
                self.widgets.clock.pos_y = (self.widgets.clock.pos_y + d.y).max(min_widget_y);
                widgets_changed = true;
            }
        }

        if !self.boost_active && self.config.show_desktop_notes && self.widgets.notes.enabled {
            let notes_resp = egui::Area::new(Id::new("rustos_widget_notes"))
                .order(Order::Background)
                .current_pos(egui::pos2(
                    self.widgets.notes.pos_x,
                    self.widgets.notes.pos_y.max(min_widget_y),
                ))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(palette.surface_solid)
                        .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("НОТАТКИ")
                                    .strong()
                                    .size(10.5)
                                    .color(palette.accent),
                            );
                            ui.label(
                                RichText::new(&self.widgets.notes.content)
                                    .size(12.5)
                                    .color(palette.text_primary),
                            );
                        });
                });

            rects.push(notes_resp.response.rect);
            if notes_resp.response.dragged() {
                let d = notes_resp.response.drag_delta();
                self.widgets.notes.pos_x = (self.widgets.notes.pos_x + d.x).max(0.0);
                self.widgets.notes.pos_y = (self.widgets.notes.pos_y + d.y).max(min_widget_y);
                widgets_changed = true;
            }
        }

        if widgets_changed {
            save_widgets(&self.widgets);
        }

        // 4. Strict flat popups
        match self.popup {
            ActivePopup::None => {}
            ActivePopup::Search => {
                let mut open = true;
                if let Some(wr) = egui::Window::new("Пошук програм (Alt + Space)")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(420.0)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Фільтр:");
                            let r = ui.text_edit_singleline(&mut self.search_query);
                            r.request_focus();
                        });
                        ui.separator();

                        let q = self.search_query.to_lowercase();
                        let matches: Vec<LaunchEntry> = self
                            .apps_list
                            .iter()
                            .filter(|item| q.is_empty() || item.name.to_lowercase().contains(&q))
                            .cloned()
                            .collect();

                        if matches.is_empty() {
                            ui.label(
                                RichText::new("Збігів у C:\\RustOS\\Apps не знайдено.")
                                    .color(palette.text_secondary),
                            );
                        } else {
                            for (idx, item) in matches.iter().enumerate() {
                                let label = format!("[{}] {}", item.source, item.name);
                                let clicked = ui.selectable_label(false, &label).clicked()
                                    || (idx == 0 && ui.input(|i| i.key_pressed(Key::Enter)));
                                if clicked {
                                    let p = item.path.clone();
                                    self.launch_path(&p);
                                    break;
                                }
                            }
                        }
                    }) {
                    rects.push(wr.response.rect);
                }
                if !open {
                    self.popup = ActivePopup::None;
                }
            }
            ActivePopup::Games => {
                let mut open = true;
                if let Some(wr) = egui::Window::new("Ігри")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(400.0)
                    .show(ctx, |ui| {
                        ui.label(
                            RichText::new(format!("Каталог: {}", self.config.custom_games_dir))
                                .size(11.5)
                                .color(palette.text_secondary),
                        );
                        ui.separator();
                        if self.games_list.is_empty() {
                            ui.label("Виконувані файли ігор не знайдено.");
                        } else {
                            for g in self.games_list.clone() {
                                if ui.button(&g.name).clicked() {
                                    self.trigger_boost();
                                    self.launch_path(&g.path);
                                    break;
                                }
                            }
                        }
                    }) {
                    rects.push(wr.response.rect);
                }
                if !open {
                    self.popup = ActivePopup::None;
                }
            }
            ActivePopup::Clipboard => {
                let mut open = true;
                if let Some(wr) = egui::Window::new("Буфер обміну")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(380.0)
                    .show(ctx, |ui| {
                        ui.text_edit_multiline(&mut self.clipboard_text);
                        ui.horizontal(|ui| {
                            if ui.button("Очистити").clicked() {
                                self.clipboard_text.clear();
                            }
                            if ui.button("Закрити").clicked() {
                                self.popup = ActivePopup::None;
                            }
                        });
                    }) {
                    rects.push(wr.response.rect);
                }
                if !open {
                    self.popup = ActivePopup::None;
                }
            }
            ActivePopup::Widgets => {
                let mut open = true;
                if let Some(wr) = egui::Window::new("Віджети")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(380.0)
                    .show(ctx, |ui| {
                        ui.checkbox(&mut self.widgets.clock.enabled, "Віджет годинника");
                        ui.horizontal(|ui| {
                            ui.label("X:");
                            ui.add(egui::DragValue::new(&mut self.widgets.clock.pos_x).speed(1.0));
                            ui.label("Y:");
                            ui.add(egui::DragValue::new(&mut self.widgets.clock.pos_y).speed(1.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Формат:");
                            ui.text_edit_singleline(&mut self.widgets.clock.content);
                        });

                        ui.separator();

                        ui.checkbox(&mut self.widgets.notes.enabled, "Віджет нотаток");
                        ui.horizontal(|ui| {
                            ui.label("X:");
                            ui.add(egui::DragValue::new(&mut self.widgets.notes.pos_x).speed(1.0));
                            ui.label("Y:");
                            ui.add(egui::DragValue::new(&mut self.widgets.notes.pos_y).speed(1.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Текст:");
                            ui.text_edit_singleline(&mut self.widgets.notes.content);
                        });

                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button("Зберегти").clicked() {
                                save_widgets(&self.widgets);
                                self.status_msg = "ВІДЖЕТИ ЗБЕРЕЖЕНО".to_string();
                            }
                            if ui.button("Скинути").clicked() {
                                self.widgets = WidgetsConfig::default();
                                self.widgets.clock.pos_y = bar_h + 14.0;
                                self.widgets.notes.pos_y = bar_h + 86.0;
                                save_widgets(&self.widgets);
                                self.status_msg = "ВІДЖЕТИ СКИНУТО".to_string();
                            }
                        });
                    }) {
                    rects.push(wr.response.rect);
                }
                if !open {
                    self.popup = ActivePopup::None;
                }
            }
            ActivePopup::Theme => {
                let mut open = true;
                if let Some(wr) = egui::Window::new("Колірні пресети теми")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(380.0)
                    .show(ctx, |ui| {
                        ui.label(
                            RichText::new("Миттєве перемикання без редагування config.json вручну:")
                                .size(11.5)
                                .color(palette.text_secondary),
                        );
                        ui.checkbox(
                            &mut self.apply_preset_wallpaper,
                            "Оновлювати шпалеру з набору (якщо файл є у C:\\RustOS)",
                        );
                        if ui.checkbox(
                            &mut self.config.auto_hide_bar_in_boost,
                            "Автоприховувати верхню панель у режимі BOOST",
                        ).changed() {
                            save_config(&self.config);
                        }
                        ui.separator();

                        for preset in THEME_PRESETS {
                            let is_current = self.config.panel_rgb == preset.panel_rgb
                                && self.config.accent_rgb == preset.accent_rgb;
                            let sw_panel = Color32::from_rgb(
                                preset.panel_rgb[0],
                                preset.panel_rgb[1],
                                preset.panel_rgb[2],
                            );
                            let sw_accent = Color32::from_rgb(
                                preset.accent_rgb[0],
                                preset.accent_rgb[1],
                                preset.accent_rgb[2],
                            );

                            Frame::new()
                                .fill(palette.surface_elevated)
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_current {
                                        palette.accent
                                    } else {
                                        palette.border_subtle
                                    },
                                ))
                                .corner_radius(CornerRadius::ZERO)
                                .inner_margin(Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::new(14.0, 14.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(rect, CornerRadius::ZERO, sw_panel);
                                        ui.painter().rect_stroke(
                                            rect,
                                            CornerRadius::ZERO,
                                            Stroke::new(1.0_f32, palette.border_strong),
                                            egui::StrokeKind::Inside,
                                        );

                                        let (rect2, _) = ui.allocate_exact_size(
                                            Vec2::new(14.0, 14.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(rect2, CornerRadius::ZERO, sw_accent);

                                        let title = if is_current {
                                            format!("{} [Активна]", preset.label)
                                        } else {
                                            preset.label.to_string()
                                        };
                                        if ui.button(title).clicked() {
                                            let msg = apply_theme_preset(
                                                &mut self.config,
                                                *preset,
                                                self.apply_preset_wallpaper,
                                                self.safe_mode,
                                            );
                                            self.status_msg = msg;
                                        }
                                    });
                                });
                        }
                    }) {
                    rects.push(wr.response.rect);
                }
                if !open {
                    self.popup = ActivePopup::None;
                }
            }
            ActivePopup::Setup => {
                let mut open = true;
                if let Some(wr) = egui::Window::new("Налаштування системи")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(360.0)
                    .show(ctx, |ui| {
                        ui.label("Профіль:");
                        ui.horizontal(|ui| {
                            for (i, name) in SETUP_PROFILES.iter().enumerate() {
                                ui.selectable_value(&mut self.setup_profile, i, *name);
                            }
                        });
                        ui.label(
                            RichText::new(match self.setup_profile {
                                0 => "Minimal: майже нічого не змінює, безпечно для будь-якої системи.",
                                1 => "Office: телеметрія, інтерфейс, базова безпека; без ігрових твіків.",
                                _ => "Gaming: плюс ігрові оптимізації, мережа, живлення (на ноутбуці обережно).",
                            })
                            .size(11.5)
                            .color(palette.text_secondary),
                        );
                        ui.separator();
                        ui.checkbox(&mut self.setup_install_apps, "Встановити корисні програми (7-Zip, VLC, Notepad++ тощо)");
                        ui.add_enabled_ui(self.setup_install_apps, |ui| {
                            ui.checkbox(
                                &mut self.setup_rust_apps,
                                "Також RustyFiles і RustWTM (RustWTM замінює Диспетчер завдань)",
                            );
                        });
                        ui.separator();
                        if ui.button("🔍 Огляд змін (нічого не змінює)").clicked() {
                            self.run_setup(true);
                        }
                        if ui.button("✅ Застосувати профіль").clicked() {
                            self.run_setup(false);
                        }
                        if ui.button("↩ Відкотити зміни (Undo.ps1)").clicked() {
                            self.run_setup_undo();
                        }
                        ui.label(
                            RichText::new("Відкриється вікно PowerShell від імені адміністратора. Спершу робіть «Огляд змін».")
                                .size(11.0)
                                .color(palette.text_secondary),
                        );
                    }) {
                    rects.push(wr.response.rect);
                }
                if !open {
                    self.popup = ActivePopup::None;
                }
            }
            ActivePopup::Power => {
                let mut open = true;
                if let Some(wr) = egui::Window::new("Живлення")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(300.0)
                    .show(ctx, |ui| {
                        if ui.button("Explorer і вихід").clicked() {
                            self.exit_to_explorer();
                        }
                        if ui.button("Зберегти конфіг").clicked() {
                            save_config(&self.config);
                            save_widgets(&self.widgets);
                            self.status_msg = "КОНФІГ ЗБЕРЕЖЕНО".to_string();
                        }
                        if ui.button("Перезавантаження Windows").clicked() {
                            let _ = Command::new("shutdown")
                                .args(["/r", "/t", "0"])
                                .spawn();
                        }
                        if ui.button("Вимкнення Windows").clicked() {
                            let _ = Command::new("shutdown")
                                .args(["/s", "/t", "0"])
                                .spawn();
                        }
                    }) {
                    rects.push(wr.response.rect);
                }
                if !open {
                    self.popup = ActivePopup::None;
                }
            }
        }

        self.hit_rects = rects;

        // Keep top bar topmost without stealing focus
        if let Some(hwnd_val) = _frame
            .window_handle()
            .ok()
            .and_then(|h| match h.as_raw() {
                RawWindowHandle::Win32(w) => Some(w.hwnd.get() as isize),
                _ => None,
            })
        {
            unsafe {
                let _ = SetWindowPos(
                    hwnd_val as _,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let safe_mode = env::args().any(|a| a == "--safe-mode");

    let (sw, sh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let (sw, sh) = if sw > 0 && sh > 0 { (sw as f32, sh as f32) } else { (1920.0, 1080.0) };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false)
            .with_position([0.0, 0.0])
            .with_inner_size([sw, sh]),
        ..Default::default()
    };

    eframe::run_native(
        "RustWinShell",
        options,
        Box::new(move |cc| Ok(Box::new(RustWinShellApp::new(cc, safe_mode)))),
    )
}
