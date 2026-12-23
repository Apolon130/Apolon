//! Екран «Відновлення»: відкривається з розділу «Система» або запуском `rustos_center.exe --recovery`.
//! Нічого не виконується без натискання «Відкотити вибране». Кроки ті самі, що в розділі «Усе як було».

use super::*;

pub(super) struct Recovery {
    pub boost: bool,
    pub tweaks: bool,
    pub script: bool,
}

impl Default for Recovery {
    fn default() -> Self {
        Self { boost: true, tweaks: true, script: false }
    }
}

/// Назви вибраних кроків (для підсумку й тесту).
pub(super) fn chosen(r: &Recovery) -> Vec<&'static str> {
    let mut v = Vec::new();
    if r.boost {
        v.push("відновлення після BOOST");
    }
    if r.tweaks {
        v.push("твіки реєстру");
    }
    if r.script {
        v.push("скрипт налаштування Windows");
    }
    v
}

impl App {
    pub(super) fn rec_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(mut r) = self.rec.take() else { return };
        let mut run = false;
        let mut close = false;
        let undo_ok = Path::new(r"C:\Support\Scripts\Undo.ps1").exists();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(10.0);
            card_with(ui, c_red(), c_red().gamma_multiply(0.2), 16, |ui| {
                ui.label(RichText::new("Відновлення").size(22.0).strong());
                ui.label(RichText::new("Тут можна повернути зміни Apolon-boost, якщо щось пішло не так. Нічого не видаляється з ваших файлів, і нічого не виконується, поки ви не натиснете кнопку.").size(13.0).color(c_muted()));
            });
            ui.add_space(8.0);
            card(ui, |ui| {
                ui.checkbox(&mut r.boost, "Повернути все після BOOST");
                ui.label(RichText::new("Пріоритети процесів, служби й схема живлення повертаються як були (rustos_boost recover).").size(12.0).color(c_faint()));
                ui.add_space(4.0);
                ui.checkbox(&mut r.tweaks, "Повернути твіки реєстру");
                ui.label(RichText::new("За журналом відкату (rustos_tweaks revert).").size(12.0).color(c_faint()));
                ui.add_space(4.0);
                ui.add_enabled_ui(undo_ok, |ui| {
                    ui.checkbox(&mut r.script, "Відкотити скрипт налаштування Windows");
                });
                ui.label(RichText::new(if undo_ok { "Запускає Undo.ps1 від адміністратора (з'явиться запит UAC)." } else { "Недоступно: скрипт налаштування ще не застосовувався." }).size(12.0).color(c_faint()));
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if outline(ui, "Закрити й працювати звичайно").clicked() {
                    close = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let n = chosen(&r).len();
                    ui.add_enabled_ui(n > 0, |ui| {
                        if primary(ui, "Відкотити вибране").clicked() {
                            run = true;
                        }
                    });
                });
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Перезавантажувати комп'ютер після відновлення не потрібно. Якщо Центр не відкривається, запустіть його з параметром --recovery.").size(12.0).color(c_faint()));
        });
        if run {
            self.rec_run(ctx, &r);
        }
        if !close {
            self.rec = Some(r);
        }
    }

    fn rec_run(&mut self, ctx: &egui::Context, r: &Recovery) {
        let (boost, tweaks, script) = (r.boost, r.tweaks, r.script);
        if script {
            self.run_undo();
        }
        let boost_exe = tool_path("rustos_boost.exe");
        let tweaks_exe = tool_path("rustos_tweaks.exe");
        self.say("Відновлення: виконую вибране…");
        self.spawn(ctx, move |tx| {
            let mut notes: Vec<String> = Vec::new();
            if boost {
                match &boost_exe {
                    Some(e) => {
                        let o = run_tool(e, &["recover"]);
                        notes.push(if o.ok { format!("BOOST: {}", o.last_line()) } else { format!("BOOST: помилка: {}", o.last_line()) });
                    }
                    None => notes.push("BOOST: не знайдено rustos_boost.exe".into()),
                }
            }
            if tweaks {
                match &tweaks_exe {
                    Some(e) => {
                        let o = run_tool(e, &["revert"]);
                        notes.push(if o.ok { format!("твіки: {}", o.last_line()) } else { format!("твіки: помилка: {}", o.last_line()) });
                    }
                    None => notes.push("твіки: не знайдено rustos_tweaks.exe".into()),
                }
            }
            let _ = tx.send(Msg::Status(format!("Відновлення завершено. {}", notes.join("; "))));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_selects_boost_and_tweaks_only() {
        assert_eq!(chosen(&Recovery::default()), vec!["відновлення після BOOST", "твіки реєстру"]);
        assert!(chosen(&Recovery { boost: false, tweaks: false, script: false }).is_empty());
    }
}
