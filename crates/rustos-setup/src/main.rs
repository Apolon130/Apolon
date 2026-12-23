//! RustOS-Setup: один файл, який ставить і видаляє RustOS.
//! Усі файли вшито всередину (див. build.rs). Установку виконує Install-RustOS.ps1 з пакета.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[path = "payload.rs"]
mod payload;

use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use payload::Options;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};

static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));

const DEFAULT_DIR: &str = r"C:\RustOS";
const BG: Color32 = Color32::from_rgb(0x0E, 0x10, 0x18);
const PANEL: Color32 = Color32::from_rgb(0x17, 0x1A, 0x26);
const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2E, 0x42);
const CYAN: Color32 = Color32::from_rgb(0x5E, 0xE6, 0xD8);
const ACCENT: Color32 = Color32::from_rgb(0x9C, 0x8C, 0xFF);
const PURPLE: Color32 = Color32::from_rgb(0x4B, 0x4F, 0x6B);
const RED: Color32 = Color32::from_rgb(0xFF, 0x4D, 0x5E);
const MUTED: Color32 = Color32::from_rgb(0xA3, 0xA8, 0xC0);
const OK: Color32 = Color32::from_rgb(0x6C, 0xC5, 0x7A);

fn hide(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

fn is_admin() -> bool {
    hide(&mut Command::new("net.exe").arg("session")).output().map(|o| o.status.success()).unwrap_or(false)
}

/// Перезапускає себе з правами адміністратора (запит UAC). true, якщо запит надіслано.
fn relaunch_elevated() -> bool {
    let Ok(me) = std::env::current_exe() else { return false };
    let cmd = format!("Start-Process -FilePath '{}' -Verb RunAs", me.display().to_string().replace('\'', "''"));
    hide(&mut Command::new("powershell.exe").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &cmd])).status().map(|s| s.success()).unwrap_or(false)
}

/// Прапор для Центру: при наступному запуску відкрити майстер. Центр шукає його в %LOCALAPPDATA%\RustOS (той самий користувач).
fn set_wizard_flag(on: bool) {
    let Some(base) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else { return };
    let dir = base.join("RustOS");
    let flag = dir.join("open_wizard.flag");
    if on {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(&flag, b"1");
    } else {
        let _ = std::fs::remove_file(&flag);
    }
}

fn installed_in(dir: &str) -> bool {
    Path::new(dir).join("rustos_center.exe").exists()
}

/// Де RustOS уже встановлено: з запису «Програми й засоби», інакше типова тека, якщо там є Центр.
fn detect_install_dir() -> Option<String> {
    let out = hide(&mut Command::new("reg.exe").args(["query", r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\RustOS", "/v", "InstallLocation"])).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let found = text.lines().find_map(|l| l.split_once("REG_SZ").map(|(_, v)| v.trim().to_string())).filter(|v| installed_in(v));
    found.or_else(|| installed_in(DEFAULT_DIR).then(|| DEFAULT_DIR.to_string()))
}

/// Діалог вибору теки (Windows Forms через PowerShell). Порожній рядок, якщо скасовано.
fn pick_folder() -> String {
    let script = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = 'Тека для Apolon-boost'; $d.ShowNewFolderButton = $true; if ($d.ShowDialog() -eq 'OK') { [Console]::OutputEncoding = [Text.Encoding]::UTF8; $d.SelectedPath }";
    hide(&mut Command::new("powershell.exe").args(["-NoProfile", "-STA", "-Command", script])).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

/// Розпаковує вшиті файли в нову тимчасову теку й повертає її шлях.
fn extract() -> Result<PathBuf, String> {
    let files = payload::unpack(PAYLOAD)?;
    if files.is_empty() {
        return Err("Інсталятор зібрано без файлів. Запустіть scripts\\Build-Setup.ps1.".into());
    }
    let dir = std::env::temp_dir().join(format!("RustOS-Setup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (name, data) in files {
        if !payload::safe_rel_path(&name) {
            return Err(format!("небезпечний шлях у пакеті: {name}"));
        }
        let p = dir.join(&name);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&p, data).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(dir)
}

enum Msg {
    Picked(String),
    Line(String),
    Done(bool),
}

/// Запускає PowerShell-скрипт і пересилає його вивід рядками. true, якщо код завершення 0.
fn run_script(tx: &Sender<Msg>, script: &Path, args: &[String]) -> bool {
    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(script).args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match hide(&mut cmd).spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(Msg::Line(format!("Не вдалося запустити PowerShell: {e}")));
            return false;
        }
    };
    let mut readers = Vec::new();
    if let Some(o) = child.stdout.take() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || pump(o, tx)));
    }
    if let Some(e) = child.stderr.take() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || pump(e, tx)));
    }
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    for r in readers {
        let _ = r.join();
    }
    ok
}

fn pump<R: std::io::Read>(r: R, tx: Sender<Msg>) {
    for line in BufReader::new(r).split(b'\n').flatten() {
        let s = String::from_utf8_lossy(&line).trim_end_matches('\r').to_string();
        if !s.trim().is_empty() {
            let _ = tx.send(Msg::Line(s));
        }
    }
}

fn do_install(tx: Sender<Msg>, opts: Options, dir_to: String) {
    let _ = tx.send(Msg::Line("Розпаковую файли…".into()));
    let dir = match extract() {
        Ok(d) => d,
        Err(e) => {
            let _ = tx.send(Msg::Line(format!("ПОМИЛКА: {e}")));
            let _ = tx.send(Msg::Done(false));
            return;
        }
    };
    let mut args = vec!["-Source".to_string(), dir.join("RustOS").display().to_string()];
    args.extend(["-InstallDir".to_string(), dir_to]);
    args.extend(payload::install_args(&opts).into_iter().map(String::from));
    let ok = run_script(&tx, &dir.join("scripts").join("Install-RustOS.ps1"), &args);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = tx.send(Msg::Done(ok));
}

fn do_uninstall(tx: Sender<Msg>, dir_from: String) {
    let script = Path::new(&dir_from).join("scripts").join("Uninstall-RustOS.ps1");
    if !script.exists() {
        let _ = tx.send(Msg::Line(format!("Не знайдено {}", script.display())));
        let _ = tx.send(Msg::Done(false));
        return;
    }
    let ok = run_script(&tx, &script, &["-InstallDir".to_string(), dir_from]);
    let _ = tx.send(Msg::Done(ok));
}

struct App {
    opts: Options,
    log: Vec<String>,
    busy: bool,
    done: Option<bool>,
    confirm_remove: bool,
    open_wizard: bool,
    dir: String,
    existing: Option<String>,
    last_was_remove: bool,
    elevated: bool,
    rx: Receiver<Msg>,
    tx: Sender<Msg>,
}

impl App {
    fn new(elevated: bool) -> Self {
        let (tx, rx) = channel();
        let existing = detect_install_dir();
        Self { opts: Options::default(), log: Vec::new(), busy: false, done: None, confirm_remove: false, open_wizard: true, dir: existing.clone().unwrap_or_else(|| DEFAULT_DIR.to_string()), existing, last_was_remove: false, elevated, rx, tx }
    }

    fn start(&mut self, ctx: &egui::Context, remove: bool) {
        self.busy = true;
        self.done = None;
        self.log.clear();
        self.last_was_remove = remove;
        let tx = self.tx.clone();
        let opts = self.opts;
        let ctx = ctx.clone();
        let dir_to = payload::validate_install_dir(&self.dir).unwrap_or_else(|_| DEFAULT_DIR.to_string());
        let dir_from = self.existing.clone().unwrap_or_else(|| dir_to.clone());
        std::thread::spawn(move || {
            if remove {
                do_uninstall(tx, dir_from);
            } else {
                do_install(tx, opts, dir_to);
            }
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Picked(p) => {
                    if !p.is_empty() {
                        self.dir = p;
                    }
                }
                Msg::Line(l) => self.log.push(l),
                Msg::Done(ok) => {
                    self.busy = false;
                    self.done = Some(ok);
                    self.existing = detect_install_dir();
                    if ok && !self.last_was_remove {
                        set_wizard_flag(self.open_wizard);
                    }
                }
            }
        }
    }
}

fn big_button(ui: &mut egui::Ui, text: &str, fill: Color32) -> egui::Response {
    let txt = if fill == ACCENT { Color32::from_rgb(0x12, 0x10, 0x24) } else { Color32::WHITE };
    ui.add(egui::Button::new(RichText::new(text).size(15.0).strong().color(txt)).fill(fill).corner_radius(CornerRadius::same(10)).min_size(egui::vec2(170.0, 38.0)))
}

/// Крок майстра за станом: 0 Параметри, 1 Встановлення, 2 Готово.
fn step_of(busy: bool, done: Option<bool>) -> usize {
    if busy {
        1
    } else if done.is_some() {
        2
    } else {
        0
    }
}

/// Орієнтовний прогрес за кількістю рядків журналу (справжнього відсотка скрипт не повідомляє): плавно наближається до 95%.
fn progress_of(lines: usize, done: Option<bool>) -> f32 {
    if done == Some(true) {
        1.0
    } else {
        (1.0 - (-(lines as f32) / 18.0).exp()).min(0.95)
    }
}

fn stepper(ui: &mut egui::Ui, step: usize) {
    let names = ["1. Параметри", "2. Встановлення", "3. Готово"];
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 46.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    for (i, n) in names.iter().enumerate() {
        let x = rect.left() + w * (0.16 + 0.34 * i as f32);
        let c = egui::pos2(x, rect.top() + 12.0);
        if i > 0 {
            let px = rect.left() + w * (0.16 + 0.34 * (i - 1) as f32);
            p.line_segment([egui::pos2(px + 12.0, c.y), egui::pos2(x - 12.0, c.y)], Stroke::new(2.0_f32, if i <= step { ACCENT } else { BORDER }));
        }
        let reached = i <= step;
        p.circle_filled(c, 10.0, if reached { ACCENT } else { PANEL });
        p.circle_stroke(c, 10.0, Stroke::new(1.5_f32, if reached { ACCENT } else { BORDER }));
        p.text(c, egui::Align2::CENTER_CENTER, if i < step { "✓" } else { "" }, egui::FontId::proportional(12.0), Color32::from_rgb(0x12, 0x10, 0x24));
        p.text(egui::pos2(x, rect.top() + 34.0), egui::Align2::CENTER_CENTER, *n, egui::FontId::proportional(12.5), if i == step { Color32::WHITE } else { MUTED });
    }
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0_f32, BORDER)).corner_radius(CornerRadius::same(14)).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.poll();
        if self.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        let step = step_of(self.busy, self.done);
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(28, 20))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Apolon-boost").size(24.0).strong().color(ACCENT));
                ui.label(RichText::new("установка").size(12.0).color(MUTED));
            });
            ui.add_space(4.0);
            stepper(ui, step);
            ui.add_space(6.0);
            match step {
                0 => self.step_params(ui, ctx),
                1 => self.step_progress(ui),
                _ => self.step_done(ui),
            }
        });
    }
}

impl App {
    fn step_params(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(RichText::new("Набір для швидшого запуску ігор на Windows 10 і 11. Усі зміни відновлювані.").size(13.0).color(MUTED));
        ui.add_space(8.0);
        let is_installed = self.existing.is_some();
        let dir_ok = payload::validate_install_dir(&self.dir);
        card(ui, |ui| {
            ui.label(RichText::new(match &self.existing {
                Some(d) => format!("Уже встановлено в {d}: можна оновити або видалити. Щоб перенести в іншу теку, спершу видаліть."),
                None => "Куди встановити".to_string(),
            }).size(13.0).strong());
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!is_installed, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.dir).desired_width(ui.available_width() - 90.0));
                    if ui.button("Огляд…").clicked() {
                        let tx = self.tx.clone();
                        let ctx2 = ctx.clone();
                        std::thread::spawn(move || {
                            let _ = tx.send(Msg::Picked(pick_folder()));
                            ctx2.request_repaint();
                        });
                    }
                });
            });
            if let (Err(e), false) = (&dir_ok, is_installed) {
                ui.label(RichText::new(e).size(12.0).color(RED));
            }
        });
        ui.add_space(8.0);
        card(ui, |ui| {
            ui.checkbox(&mut self.opts.desktop_shortcut, "Ярлик на робочому столі (інакше — одним ярликом у меню «Пуск»)");
            ui.checkbox(&mut self.opts.hotkey, "Запускати гарячу клавішу BOOST (Ctrl+Alt+G) разом із Windows");
            ui.checkbox(&mut self.opts.center_autostart, "Відкривати Центр керування разом із Windows");
            ui.checkbox(&mut self.opts.presentmon, "Завантажити PresentMon для FPS у звітах (потрібен інтернет)");
            ui.checkbox(&mut self.opts.harden, "Закрити теку від запису звичайних користувачів (для спільного ПК; зміни файлів тоді вимагатимуть прав адміністратора)");
            ui.checkbox(&mut self.open_wizard, "Після установки відкрити майстер налаштування системи (лише огляд, зміни тільки після вашого підтвердження)");
        });
        if !self.elevated {
            ui.add_space(6.0);
            ui.label(RichText::new("Потрібні права адміністратора. Закрийте це вікно й запустіть інсталятор від імені адміністратора.").size(13.0).color(RED));
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(self.elevated && (dir_ok.is_ok() || is_installed), |ui| {
                if big_button(ui, if is_installed { "Оновити" } else { "Встановити" }, ACCENT).clicked() {
                    self.confirm_remove = false;
                    self.start(ctx, false);
                }
                if is_installed {
                    if self.confirm_remove {
                        if big_button(ui, "Точно видалити?", RED).clicked() {
                            self.confirm_remove = false;
                            self.start(ctx, true);
                        }
                    } else if big_button(ui, "Видалити", PURPLE).clicked() {
                        self.confirm_remove = true;
                    }
                }
            });
        });
    }

    fn step_progress(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(if self.last_was_remove { "Видалення" } else { "Встановлення на ваш комп'ютер" }).size(20.0).strong());
            ui.label(RichText::new("Зачекайте, поки файли програми копіюються…").size(13.0).color(MUTED));
        });
        ui.add_space(12.0);
        let frac = progress_of(self.log.len(), self.done);
        ui.add(egui::ProgressBar::new(frac).fill(ACCENT).desired_height(10.0).corner_radius(CornerRadius::same(5)));
        ui.add_space(6.0);
        let last = self.log.last().cloned().unwrap_or_default();
        ui.add(egui::Label::new(RichText::new(last).monospace().size(12.0).color(MUTED)).truncate());
        ui.add_space(8.0);
        self.log_view(ui, true);
    }

    fn step_done(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        match self.done {
            Some(true) => {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(if self.last_was_remove { "Видалено" } else { "Готово" }).size(24.0).strong().color(OK));
                    if !self.last_was_remove {
                        ui.label(RichText::new("Центр керування є в меню «Пуск» (або на робочому столі).").size(13.0).color(MUTED));
                        ui.add_space(8.0);
                        if big_button(ui, "Відкрити Центр керування", ACCENT).clicked() {
                            // Через Провідник: Центр запуститься зі звичайними правами користувача, а не з правами інсталятора.
                            let _ = Command::new("explorer.exe").arg(Path::new(self.existing.as_deref().unwrap_or(DEFAULT_DIR)).join("rustos_center.exe")).spawn();
                        }
                    }
                });
            }
            _ => {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Не вдалося").size(22.0).strong().color(RED));
                    ui.label(RichText::new("Дивіться журнал нижче й надішліть його мені.").size(13.0).color(MUTED));
                });
            }
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Назад до параметрів").clicked() {
                self.done = None;
            }
        });
        ui.add_space(6.0);
        self.log_view(ui, self.done != Some(true));
    }

    fn log_view(&self, ui: &mut egui::Ui, open: bool) {
        egui::CollapsingHeader::new(RichText::new("Журнал").size(13.0).color(MUTED)).default_open(open).show(ui, |ui| {
            egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).max_height(200.0).show(ui, |ui| {
                for l in &self.log {
                    ui.label(RichText::new(l).monospace().size(12.0).color(MUTED));
                }
            });
        });
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    #[test]
    fn steps_follow_state() {
        assert_eq!(step_of(false, None), 0);
        assert_eq!(step_of(true, None), 1);
        assert_eq!(step_of(false, Some(true)), 2);
        assert_eq!(step_of(false, Some(false)), 2);
    }

    #[test]
    fn progress_is_monotonic_and_capped() {
        let mut prev = 0.0;
        for n in 0..200 {
            let p = progress_of(n, None);
            assert!(p >= prev && p <= 0.95);
            prev = p;
        }
        assert_eq!(progress_of(3, Some(true)), 1.0);
    }
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    let elevated = {
        let a = is_admin();
        if !a && relaunch_elevated() {
            return Ok(()); // новий екземпляр з правами адміністратора вже запущено
        }
        a
    };
    #[cfg(not(windows))]
    let elevated = true;
    let opts = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([620.0, 560.0]).with_min_inner_size([480.0, 420.0]).with_title("Apolon-boost: установка").with_icon(egui::IconData { rgba: include_bytes!("../../../assets/apolon_64.rgba").to_vec(), width: 64, height: 64 }), ..Default::default() };
    eframe::run_native(
        "Apolon-boost Setup",
        opts,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new(elevated)))
        }),
    )
}
