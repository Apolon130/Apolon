//! Вердикт «Що гальмувало» за останнім сеансом: причини за серйозністю й що з цим робити. Лише висновки з виміряних даних.

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Cause {
    pub label: &'static str,
    /// 2 = точно впливало, 1 = можливо.
    pub level: u8,
    pub text: String,
    pub advice: &'static str,
}

/// Причини, найсерйозніші першими. Порожній список: явного вузького місця за даними немає.
pub(super) fn verdict(m: &SessionMeta) -> Vec<Cause> {
    let mut v = Vec::new();
    if m.dur < MIN_SESSION_S {
        return v;
    }
    if let Some(t) = pressure_note(m) {
        v.push(Cause { label: "Не вистачало оперативної пам'яті", level: 2, text: t, advice: "Закрийте зайве перед грою (режим «Ультра» робить це сам); найбільше допоможе друга планка ОЗП." });
    } else if m.mem_avg > 0.0 && m.mem_avg < 700.0 {
        v.push(Cause { label: "Пам'яті було мало", level: 1, text: format!("У середньому вільно {:.0} МБ (мінімум {:.0}).", m.mem_avg, m.mem_min), advice: "Закрийте браузер і зайві програми перед грою." });
    }
    if m.cpu >= 90.0 {
        v.push(Cause { label: "Процесор працював на межі", level: 2, text: format!("Середнє завантаження {:.0}%.", m.cpu), advice: "Знижуйте налаштування, що навантажують CPU: дальність промальовування, кількість об'єктів, ефекти; закрийте фонові програми." });
    } else if m.cpu >= 75.0 {
        v.push(Cause { label: "Процесор був сильно завантажений", level: 1, text: format!("Середнє завантаження {:.0}%.", m.cpu), advice: "Закрийте фонові програми; режим «Максимум» чи «Ультра» звільнить частину потужності." });
    }
    if m.disk_ms >= 25.0 && m.faults < 200.0 {
        v.push(Cause { label: "Диск відповідав повільно", level: 2, text: format!("Середня затримка диска {:.0} мс.", m.disk_ms), advice: "Тримайте гру на швидшому SSD, перевірте диск у CrystalDiskInfo, звільніть місце." });
    }
    if m.ping > 100.0 || m.jitter > 30.0 || m.loss >= 1.0 {
        let lvl = if m.ping > 150.0 || m.jitter > 50.0 || m.loss >= 3.0 { 2 } else { 1 };
        v.push(Cause { label: "Мережа", level: lvl, text: format!("Пінг {:.0} мс, джитер {:.0} мс, втрати {:.1}%.", m.ping, m.jitter, m.loss), advice: "Підключіться кабелем, закрийте завантаження й оновлення, спробуйте інший DNS (майстер налаштування)." });
    }
    if m.vram >= 95.0 {
        v.push(Cause { label: "Відеопам'ять заповнена", level: 1, text: format!("Пік {:.0}%.", m.vram), advice: "Знизьте якість текстур або роздільну здатність." });
    }
    if v.is_empty() && m.fps > 0.0 && m.low1 > 0.0 && m.low1 / m.fps < 0.5 {
        v.push(Cause { label: "Нерівний кадровий час", level: 1, text: format!("Середній FPS {:.0}, а 1% найгірших кадрів {:.0}.", m.fps, m.low1), advice: "Поставте обмеження FPS трохи нижче середнього й перевірте температури CPU та GPU." });
    }
    if m.freezes > 0 && v.is_empty() {
        v.push(Cause { label: "Були фризи без очевидної причини", level: 1, text: format!("Позначок фризів: {}.", m.freezes), advice: "Запишіть ще кілька сеансів із позначками F9, тоді причину буде видно краще." });
    }
    v.sort_by(|a, b| b.level.cmp(&a.level));
    v
}

impl App {
    /// Головна: короткий підсумок сеансу, що завершився до 6 годин тому: головна причина і один крок.
    pub(super) fn post_session_card(&self, ui: &mut egui::Ui) {
        let Some(m) = last_session(&self.sessions) else { return };
        let end_ms = m.start_ms + (m.dur * 1000.0) as u64;
        if self.boost_on || now_ms() < end_ms || now_ms() - end_ms > 6 * 3600 * 1000 {
            return;
        }
        card(ui, |ui| {
            head(ui, Tab::Home, &format!("Після гри: {}", m.game));
            ui.label(RichText::new(format!("{} · {}", session_caption(m), self.pick_mode_line(&m.game))).size(12.0).color(c_muted()));
            match verdict(m).first() {
                Some(c) => {
                    ui.label(RichText::new(format!("{}: {}", c.label, c.text)).size(13.0));
                    ui.label(RichText::new(format!("Один крок: {}", c.advice)).size(13.0).strong());
                }
                None => {
                    ui.label(RichText::new("Явного вузького місця не знайдено: пам'ять, процесор, диск і мережа були в нормі.").size(13.0));
                }
            }
            ui.label(RichText::new("Докладніше: Діагностика → Звіт.").size(12.0).color(c_faint()));
        });
        ui.add_space(8.0);
    }

    pub(super) fn verdict_card(&self, ui: &mut egui::Ui) {
        let Some(m) = last_session(&self.sessions) else { return };
        card(ui, |ui| {
            ui.label(RichText::new(format!("Що гальмувало: {}", m.game)).size(15.0).strong());
            let causes = verdict(m);
            if m.dur < MIN_SESSION_S {
                ui.label(RichText::new("Останній сеанс закороткий для висновків.").size(12.5).color(c_muted()));
            } else if causes.is_empty() {
                ui.label(RichText::new("Явного вузького місця за записом не знайдено: пам'ять, процесор, диск і мережа були в нормі.").size(12.5));
            }
            for c in &causes {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("●").color(if c.level >= 2 { c_red() } else { Color32::from_rgb(0xE5, 0xB1, 0x3A) }));
                    ui.label(RichText::new(c.label).size(13.5).strong());
                });
                ui.label(RichText::new(&c.text).size(12.5));
                ui.label(RichText::new(format!("Що робити: {}", c.advice)).size(12.0).color(c_muted()));
            }
        });
        ui.add_space(6.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(extra: &str) -> SessionMeta {
        parse_meta(&format!("start_ms=1\ngame=TslGame.exe\nduration_s=600\nmem_min_mb=1500\nmem_avg_mb=2500\ncpu_avg=40\n{extra}")).unwrap()
    }

    #[test]
    fn healthy_session_has_no_causes() {
        assert!(verdict(&meta("faults_avg=5\ndisk_ms_avg=3\nping_avg_ms=30\njitter_ms=5\nloss_pct=0\n")).is_empty());
    }

    #[test]
    fn memory_starvation_comes_first() {
        let m = parse_meta("start_ms=1\ngame=TslGame.exe\nduration_s=600\nmem_min_mb=57\nmem_avg_mb=300\ncpu_avg=96\nfaults_avg=900\n").unwrap();
        let v = verdict(&m);
        assert!(v.len() >= 2);
        assert_eq!(v[0].label, "Не вистачало оперативної пам'яті");
        assert!(v.iter().any(|c| c.label.starts_with("Процесор")));
    }

    #[test]
    fn network_disk_and_short_sessions() {
        let v = verdict(&meta("ping_avg_ms=180\njitter_ms=20\nloss_pct=0\n"));
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].label, "Мережа");
        assert_eq!(v[0].level, 2);
        assert_eq!(verdict(&meta("disk_ms_avg=40\nfaults_avg=10\n"))[0].label, "Диск відповідав повільно");
        let short = parse_meta("start_ms=1\ngame=x\nduration_s=30\nmem_min_mb=10\nmem_avg_mb=20\ncpu_avg=99\n").unwrap();
        assert!(verdict(&short).is_empty());
    }

    #[test]
    fn uneven_frametime_only_when_nothing_else() {
        let v = verdict(&meta("avg_fps=90\nlow1_fps=30\n"));
        assert_eq!(v[0].label, "Нерівний кадровий час");
        assert!(verdict(&meta("avg_fps=90\nlow1_fps=70\n")).is_empty());
    }
}
