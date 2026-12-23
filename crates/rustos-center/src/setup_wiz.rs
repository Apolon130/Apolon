//! Майстер налаштування системи: аналіз ПК → рекомендації → програми → підсумок.
//! Аналіз лише читає. Зміни застосовуються тільки після явного натискання, через WindowsSetup.ps1 з журналом і відкатом.

use super::*;
use rustos_advisor as adv;
use rustos_advisor::{AppAdvice, Facts, Purpose, Rec, Risk};
use std::collections::BTreeMap;

/// Лише читання: збирає факти про ПК у вигляді key=value.
const FACTS_PS: &str = r#"[Console]::OutputEncoding=[Text.Encoding]::UTF8;$ErrorActionPreference='SilentlyContinue';
$c=Get-CimInstance Win32_Processor|Select-Object -First 1;
"cpu=$($c.Name.Trim())"; "cores=$($c.NumberOfCores)"; "threads=$($c.NumberOfLogicalProcessors)";
$cs=Get-CimInstance Win32_ComputerSystem;
"ram_mb=$([math]::Round($cs.TotalPhysicalMemory/1MB))";
$bat=Get-CimInstance Win32_Battery;
"laptop=$(if($bat -or $cs.PCSystemType -eq 2){1}else{0})";
$g=(Get-CimInstance Win32_VideoController|Where-Object{$_.Name -notmatch 'Basic|Remote|Virtual'}|ForEach-Object{$_.Name}) -join ' / ';
"gpu=$g";
$o=Get-CimInstance Win32_OperatingSystem;
"os=$($o.Caption)"; "build=$($o.BuildNumber)";
$l=$env:SystemDrive.Substring(0,1);
$pd=Get-Partition -DriveLetter $l|Get-Disk|Get-PhysicalDisk;
"ssd=$(if($pd.MediaType -eq 'SSD'){1}else{0})";
$v=Get-Volume -DriveLetter $l;
"free_gb=$([math]::Round($v.SizeRemaining/1GB))"; "total_gb=$([math]::Round($v.Size/1GB))";
$dg=Get-CimInstance -ClassName Win32_DeviceGuard -Namespace root\Microsoft\Windows\DeviceGuard;
"vbs=$(if($dg.VirtualizationBasedSecurityStatus -eq 2){1}else{0})";
$mp=Get-MpComputerStatus;
"defender=$(if($mp.RealTimeProtectionEnabled){1}else{0})";
$pf=(Get-CimInstance Win32_PageFileUsage|Measure-Object AllocatedBaseSize -Sum).Sum;
"pagefile_mb=$([int]$pf)";
"startup=$((Get-CimInstance Win32_StartupCommand|Measure-Object).Count)";
"winget=$(if(Get-Command winget){1}else{0})";
$keys='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*';
Get-ItemProperty $keys|Where-Object{$_.DisplayName}|ForEach-Object{"app=$($_.DisplayName)"}"#;

enum Act {
    None,
    Analyze,
    Run(bool),
    Install,
    Close,
}

pub struct SetupWiz {
    step: u8,
    purpose: Purpose,
    busy: bool,
    facts: Option<Facts>,
    recs: Vec<Rec>,
    hints: Vec<String>,
    choices: BTreeMap<&'static str, &'static str>,
    apps: Vec<AppAdvice>,
    app_sel: Vec<bool>,
}

impl SetupWiz {
    pub fn new() -> Self {
        SetupWiz { step: 0, purpose: Purpose::Gaming, busy: false, facts: None, recs: Vec::new(), hints: Vec::new(), choices: BTreeMap::new(), apps: Vec::new(), app_sel: Vec::new() }
    }

    /// Перераховує рекомендації для поточної мети (вибір користувача скидається до рекомендованого).
    fn rebuild(&mut self) {
        let Some(f) = &self.facts else { return };
        self.recs = adv::recommend(f, self.purpose);
        self.hints = adv::hints(f);
        self.choices = self.recs.iter().map(|r| (r.key, r.value)).collect();
        self.apps = adv::advise_apps(f, self.purpose);
        self.app_sel = self.apps.iter().map(|a| a.recommended).collect();
    }

    pub fn set_facts(&mut self, f: Facts) {
        self.facts = Some(f);
        self.busy = false;
        self.rebuild();
        self.step = 1;
    }

    fn active(v: &str) -> bool {
        !matches!(v, "None" | "Keep" | "No")
    }

    fn config(&self, dry: bool) -> String {
        let ch: Vec<(String, String)> = self.choices.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        adv::to_config_json(self.purpose, &ch, dry)
    }
}

fn risk_color(r: Risk) -> Color32 {
    match r {
        Risk::Safe => Color32::from_rgb(0x4C, 0xC3, 0x7A),
        Risk::Medium => Color32::from_rgb(0xE5, 0xB1, 0x3A),
        Risk::High => c_red(),
    }
}

fn facts_line(f: &Facts) -> Vec<String> {
    let mut v = Vec::new();
    v.push(format!("Процесор: {} ({} ядер, {} потоків)", if f.cpu.is_empty() { "невідомо" } else { &f.cpu }, f.cores, f.threads));
    v.push(format!("Пам'ять: {} ГБ", f.ram_gb()));
    v.push(format!("Відеокарта: {}", if f.gpu.is_empty() { "невідомо" } else { &f.gpu }));
    v.push(format!("Windows: {} (збірка {})", if f.os.is_empty() { "невідомо" } else { &f.os }, f.build));
    v.push(format!("Системний диск: {}, вільно {} з {} ГБ", if f.ssd { "SSD" } else { "HDD або невідомо" }, f.free_gb, f.total_gb));
    v.push(format!("Тип ПК: {}", if f.laptop { "ноутбук" } else { "стаціонарний" }));
    v.push(format!("Підкачка {} МБ · автозавантаження {} · програм знайдено {}", f.pagefile_mb, f.startup_count, f.apps.len()));
    v
}

impl App {
    pub(super) fn open_setup_wiz(&mut self) {
        self.sw = Some(SetupWiz::new());
    }

    /// Картка-вхід у майстер (Головна й «Система»).
    pub(super) fn setup_wiz_entry(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            ui.label(RichText::new("Майстер налаштування системи").size(14.0).strong());
            ui.label(RichText::new("Для першого запуску на чистій Windows: аналіз вашого ПК, поради з поясненням і вибір програм. Спершу лише огляд, зміни тільки після вашого підтвердження.").size(12.0).color(c_muted()));
            ui.add_space(6.0);
            if accent_outline(ui, "Відкрити майстер").clicked() {
                self.open_setup_wiz();
            }
        });
    }

    fn sw_analyze(&mut self, ctx: &egui::Context) {
        if let Some(w) = &mut self.sw {
            w.busy = true;
        }
        self.spawn(ctx, move |tx| {
            let out = hide(Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", FACTS_PS]).stdout(Stdio::piped()).stderr(Stdio::null())).output();
            let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
            let _ = tx.send(Msg::Facts(adv::parse_facts(&text)));
        });
    }

    fn sw_run(&mut self, w: &SetupWiz, dry: bool) {
        let Some(script) = setup_script_path() else {
            self.say("Майстер: не знайдено Setup\\WindowsSetup.ps1");
            return;
        };
        let _ = fs::create_dir_all(user_dir());
        let cfg = user_dir().join("wizard_config.json");
        if let Err(e) = fs::write(&cfg, w.config(dry)) {
            self.say(format!("Майстер: не вдалося записати налаштування: {e}"));
            return;
        }
        let arg = format!("\"{}\"", cfg.display());
        let mut extra = vec!["-ConfigFile", arg.as_str(), "-InstallApps", "No"];
        if dry {
            extra.push("-DryRun");
        }
        let r = run_elevated_ps(&script, &extra);
        self.say(match r {
            Ok(()) => format!("Майстер: {} у вікні PowerShell", if dry { "огляд змін (нічого не застосовується)" } else { "застосування" }),
            Err(e) => format!("Майстер: помилка запуску: {e}"),
        });
    }

    fn sw_install(&mut self, w: &SetupWiz) {
        let Some(script) = apps_script_path() else {
            self.say("Майстер: не знайдено Setup\\Install-Apps.ps1");
            return;
        };
        let ids: Vec<String> = w.apps.iter().zip(&w.app_sel).filter(|(a, s)| **s && !a.installed).map(|(a, _)| format!("'{}'", a.id)).collect();
        if ids.is_empty() {
            self.say("Майстер: жодної програми не вибрано");
            return;
        }
        let _ = fs::create_dir_all(user_dir());
        let wrapper = user_dir().join("wizard_install.ps1");
        let body = format!("& '{}' -Only @({})\n", script.display().to_string().replace('\'', "''"), ids.join(","));
        if let Err(e) = fs::write(&wrapper, body) {
            self.say(format!("Майстер: не вдалося записати скрипт: {e}"));
            return;
        }
        let r = Command::new("powershell.exe").args(["-NoExit", "-ExecutionPolicy", "Bypass", "-File"]).arg(&wrapper).spawn();
        self.say(match r {
            Ok(_) => format!("Майстер: встановлення {} програм у вікні PowerShell", ids.len()),
            Err(e) => format!("Майстер: помилка запуску: {e}"),
        });
    }

    pub(super) fn sw_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(mut w) = self.sw.take() else { return };
        let mut act = Act::None;
        title(ui, Tab::System, "Майстер налаштування", "Аналіз нічого не змінює");
        ui.horizontal(|ui| {
            for (i, n) in ["1 Аналіз", "2 Рекомендації", "3 Програми", "4 Підсумок"].iter().enumerate() {
                let on = w.step as usize == i;
                let t = RichText::new(*n).size(13.0).color(if on { c_accent() } else { c_faint() });
                ui.label(if on { t.strong() } else { t });
                ui.add_space(10.0);
            }
        });
        ui.add_space(6.0);
        let has = w.facts.is_some();
        // Навігація знизу, щоб кнопки завжди були на виду.
        egui::TopBottomPanel::bottom("sw_nav").frame(Frame::NONE).show_inside(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if outline(ui, "Закрити майстер").clicked() {
                    act = Act::Close;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if w.step < 3 && has && primary(ui, "Далі").clicked() {
                        w.step += 1;
                    }
                    if w.step > 0 && outline(ui, "Назад").clicked() {
                        w.step -= 1;
                    }
                });
            });
        });
        egui::ScrollArea::vertical().id_salt("sw_scroll").auto_shrink([false, false]).show(ui, |ui| match w.step {
            0 => {
                card(ui, |ui| {
                    ui.label(RichText::new("Для чого цей ПК?").size(14.0).strong());
                    ui.label(RichText::new("Від цього залежать рекомендації. Потім їх можна змінити вручну.").size(12.0).color(c_muted()));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for p in [Purpose::Gaming, Purpose::Office, Purpose::Minimal] {
                            if ui.selectable_label(w.purpose == p, p.label()).clicked() {
                                w.purpose = p;
                                w.rebuild();
                            }
                        }
                    });
                });
                card(ui, |ui| {
                    ui.label(RichText::new("Аналіз системи").size(14.0).strong());
                    ui.label(RichText::new("Читаємо залізо, диски, Windows, автозавантаження й встановлені програми. Нічого не змінюється й не надсилається.").size(12.0).color(c_muted()));
                    ui.add_space(6.0);
                    if ui.add_enabled(!w.busy, egui::Button::new(if w.busy { "Аналізую…" } else { "Проаналізувати ПК" })).clicked() {
                        act = Act::Analyze;
                    }
                });
            }
            1 => {
                if let Some(f) = &w.facts {
                    card(ui, |ui| {
                        ui.label(RichText::new("Ваш ПК").size(14.0).strong());
                        for l in facts_line(f) {
                            ui.label(RichText::new(l).size(12.5));
                        }
                        if !w.hints.is_empty() {
                            ui.add_space(6.0);
                            ui.label(RichText::new("Поради щодо заліза").size(13.0).strong());
                            for h in &w.hints {
                                ui.label(RichText::new(format!("• {h}")).size(12.5).color(c_muted()));
                            }
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Мета: {}. ★ — рекомендовано.", w.purpose.label())).size(12.0).color(c_muted()));
                    if outline(ui, "Скинути до рекомендацій").clicked() {
                        w.rebuild();
                    }
                });
                let mut groups: Vec<&str> = Vec::new();
                for d in adv::DEFS {
                    if !groups.contains(&d.group) {
                        groups.push(d.group);
                    }
                }
                for (gi, g) in groups.iter().enumerate() {
                    let n = adv::DEFS.iter().filter(|d| d.group == *g && w.choices.get(d.key).map_or(false, |v| SetupWiz::active(v))).count();
                    egui::CollapsingHeader::new(RichText::new(format!("{g} · змін: {n}")).size(14.0).strong()).id_salt(("sw_group", gi)).default_open(gi < 2).show(ui, |ui| {
                        for d in adv::DEFS.iter().filter(|d| d.group == *g) {
                            let cur = w.choices.get(d.key).copied().unwrap_or("None");
                            let rec = w.recs.iter().find(|r| r.key == d.key).cloned();
                            card(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let rk = adv::risk(d.key, cur);
                                    ui.label(RichText::new("●").color(risk_color(rk))).on_hover_text(rk.label());
                                    ui.label(RichText::new(d.title).size(13.5).strong());
                                });
                                ui.label(RichText::new(d.what).size(12.0).color(c_muted()));
                                ui.horizontal_wrapped(|ui| {
                                    for (v, label) in d.opts {
                                        let star = rec.as_ref().map_or(false, |r| r.value == *v);
                                        let text = if star { format!("★ {label}") } else { label.to_string() };
                                        if ui.selectable_label(cur == *v, text).on_hover_text(format!("Ризик: {}", adv::risk(d.key, v).label())).clicked() {
                                            w.choices.insert(d.key, *v);
                                        }
                                    }
                                });
                                if let Some(r) = &rec {
                                    ui.label(RichText::new(format!("Чому: {}", r.why)).size(12.0));
                                    ui.label(RichText::new(format!("Вплив: {}", r.impact)).size(12.0).color(c_faint()));
                                }
                            });
                        }
                    });
                }
            }
            2 => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Позначено рекомендовані. Вже встановлені пропускаються.").size(12.0).color(c_muted()));
                    if outline(ui, "Лише рекомендовані").clicked() {
                        w.app_sel = w.apps.iter().map(|a| a.recommended).collect();
                    }
                    if outline(ui, "Зняти все").clicked() {
                        w.app_sel = vec![false; w.apps.len()];
                    }
                });
                let mut groups: Vec<&str> = Vec::new();
                for a in &w.apps {
                    if !groups.contains(&a.group) {
                        groups.push(a.group);
                    }
                }
                for (gi, g) in groups.iter().enumerate() {
                    egui::CollapsingHeader::new(RichText::new(*g).size(14.0).strong()).id_salt(("sw_apps", gi)).default_open(true).show(ui, |ui| {
                        for i in 0..w.apps.len() {
                            if w.apps[i].group != *g {
                                continue;
                            }
                            let a = w.apps[i].clone();
                            card(ui, |ui| {
                                let label = format!("{}{}{}", a.name, if a.recommended { "  ★" } else { "" }, if a.installed { "  ✓ встановлено" } else { "" });
                                ui.add_enabled(!a.installed, egui::Checkbox::new(&mut w.app_sel[i], RichText::new(label).strong()));
                                ui.label(RichText::new(a.what).size(12.0).color(c_muted()));
                                if !a.why.is_empty() {
                                    ui.label(RichText::new(format!("Чому: {}", a.why)).size(12.0));
                                }
                                if let Some(n) = a.note {
                                    ui.label(RichText::new(format!("Зауваження: {n}")).size(12.0).color(Color32::from_rgb(0xE5, 0xB1, 0x3A)));
                                }
                            });
                        }
                    });
                }
            }
            _ => {
                let changes: Vec<(&adv::Def, &str)> = adv::DEFS.iter().filter_map(|d| w.choices.get(d.key).map(|v| (d, *v))).filter(|(_, v)| SetupWiz::active(v)).collect();
                let n_apps = w.apps.iter().zip(&w.app_sel).filter(|(a, s)| **s && !a.installed).count();
                let high = changes.iter().any(|(d, v)| adv::risk(d.key, v) == Risk::High);
                card(ui, |ui| {
                    ui.label(RichText::new(format!("Налаштувань до застосування: {}", changes.len())).size(14.0).strong());
                    if changes.is_empty() {
                        ui.label(RichText::new("Нічого не обрано: Windows не зміниться.").size(12.5).color(c_muted()));
                    }
                    for (d, v) in &changes {
                        let label = d.opts.iter().find(|(o, _)| o == v).map(|(_, l)| *l).unwrap_or(*v);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("●").color(risk_color(adv::risk(d.key, v))));
                            ui.label(RichText::new(format!("{} — {}", d.title, label)).size(12.5));
                        });
                    }
                    if high {
                        ui.add_space(4.0);
                        ui.label(RichText::new("Є ризикові пункти. Перевірте їх ще раз у кроці 2.").size(12.5).color(c_red()));
                    }
                });
                card(ui, |ui| {
                    ui.label(RichText::new(format!("Програм до встановлення: {n_apps}")).size(14.0).strong());
                    for (a, s) in w.apps.iter().zip(&w.app_sel) {
                        if *s && !a.installed {
                            ui.label(RichText::new(format!("• {}", a.name)).size(12.5));
                        }
                    }
                });
                card(ui, |ui| {
                    ui.label(RichText::new("Що робити далі").size(14.0).strong());
                    ui.label(RichText::new("1) «Огляд змін» покаже, що саме зміниться, нічого не застосовуючи. 2) «Застосувати» змінює систему (запит UAC), зміни записуються в журнал і відкочуються. 3) Програми встановлюються окремо через winget.").size(12.0).color(c_muted()));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if accent_outline(ui, "Огляд змін (нічого не змінює)").clicked() {
                            act = Act::Run(true);
                        }
                        if primary(ui, "Застосувати налаштування").clicked() {
                            act = Act::Run(false);
                        }
                        if ui.add_enabled(n_apps > 0, egui::Button::new("Встановити програми")).clicked() {
                            act = Act::Install;
                        }
                    });
                });
            }
        });
        match act {
            Act::None => {}
            Act::Analyze => self.sw_analyze(ctx),
            Act::Run(dry) => self.sw_run(&w, dry),
            Act::Install => self.sw_install(&w),
            Act::Close => return,
        }
        self.sw = Some(w);
    }
}
