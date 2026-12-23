//! Оновлення Apolon-boost онлайн: лише за кнопкою. Перевірка читає останній реліз GitHub, встановлення завантажує інсталятор,
//! звіряє SHA-256 і запускає його. Нічого не відбувається саме.

use super::*;
use rustos_update as up;

#[derive(Clone)]
pub enum UpdState {
    Idle,
    Busy(&'static str),
    Latest,
    Available(up::Release),
    Error(String),
}

fn repo_file() -> PathBuf {
    user_dir().join("update_repo.txt")
}

/// Репозиторій оновлень за замовчуванням (можна змінити в Налаштуваннях).
const DEFAULT_REPO: &str = "Apolon130/Boost";

pub fn load_repo() -> String {
    fs::read_to_string(repo_file()).map(|s| s.trim().to_string()).ok().filter(|s| !s.is_empty()).unwrap_or_else(|| DEFAULT_REPO.to_string())
}

fn run_ps(script: &str) -> String {
    hide(Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", script]).stdout(Stdio::piped()).stderr(Stdio::null()))
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

impl App {
    /// Обробка результатів фонових задач.
    pub(super) fn upd_checked(&mut self, r: Result<up::Release, String>) {
        self.upd = match r {
            Ok(rel) => {
                if !up::is_newer(APP_BUILD, &rel.tag) {
                    UpdState::Latest
                } else if !up::valid_download_url(&self.upd_repo, &rel.url) || !up::valid_download_url(&self.upd_repo, &rel.sha_url) {
                    UpdState::Error(format!("У релізі {} немає файлів {} і {}.sha256", rel.tag, up::ASSET, up::ASSET))
                } else {
                    UpdState::Available(rel)
                }
            }
            Err(e) => UpdState::Error(e),
        };
    }

    pub(super) fn upd_downloaded(&mut self, r: Result<String, String>) {
        match r {
            Ok(path) => match Command::new(&path).spawn() {
                Ok(_) => {
                    let _ = backup_settings();
                    // Інсталятор замінить файли Центру, тому Центр закривається.
                    std::process::exit(0);
                }
                Err(e) => self.upd = UpdState::Error(format!("Не вдалося запустити інсталятор: {e}")),
            },
            Err(e) => self.upd = UpdState::Error(e),
        }
    }

    fn upd_check(&mut self, ctx: &egui::Context) {
        let Some(script) = up::check_script(&self.upd_repo) else {
            self.upd = UpdState::Error("Вкажіть репозиторій у вигляді власник/назва".into());
            return;
        };
        self.upd = UpdState::Busy("Перевіряю…");
        self.spawn(ctx, move |tx| {
            let _ = tx.send(Msg::UpdChecked(up::parse_check(&run_ps(&script))));
        });
    }

    fn upd_install(&mut self, ctx: &egui::Context, rel: up::Release) {
        let dest = env::temp_dir().join(format!("Apolon-boost-Setup-{}.exe", rel.tag.trim_start_matches(['v', 'V']).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect::<String>()));
        let Some(script) = up::download_script(&self.upd_repo, &rel, &dest.display().to_string()) else {
            self.upd = UpdState::Error("Адреса завантаження не пройшла перевірку".into());
            return;
        };
        self.upd = UpdState::Busy("Завантажую й перевіряю контрольну суму…");
        let dest_s = dest.display().to_string();
        self.spawn(ctx, move |tx| {
            let out = run_ps(&script);
            let res = if out.lines().any(|l| l.trim() == "ok=1") {
                Ok(dest_s)
            } else {
                Err(out.lines().find_map(|l| l.strip_prefix("error=")).map(str::to_string).unwrap_or_else(|| "Не вдалося завантажити оновлення".into()))
            };
            let _ = tx.send(Msg::UpdDownloaded(res));
        });
    }

    pub(super) fn update_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        section(ui, Tab::Settings, "Оновлення", true, |ui| {
            ui.label(RichText::new(format!("Поточна збірка: {APP_BUILD}. Оновлення перевіряються лише за кнопкою.")).size(12.0).color(c_muted()));
            ui.horizontal(|ui| {
                ui.label(RichText::new("Репозиторій GitHub").size(12.0).color(c_muted()));
                ui.add(egui::TextEdit::singleline(&mut self.upd_repo).hint_text("власник/назва").desired_width(220.0));
                if outline(ui, "Зберегти").clicked() {
                    self.upd_repo = self.upd_repo.trim().to_string();
                    if up::valid_repo(&self.upd_repo) {
                        let _ = fs::create_dir_all(user_dir());
                        let _ = fs::write(repo_file(), &self.upd_repo);
                        self.say("Репозиторій оновлень збережено");
                    } else {
                        self.upd = UpdState::Error("Репозиторій має вигляд власник/назва (літери, цифри, . _ -)".into());
                    }
                }
            });
            let busy = matches!(self.upd, UpdState::Busy(_));
            ui.horizontal(|ui| {
                if ui.add_enabled(!busy && up::valid_repo(&self.upd_repo), egui::Button::new("Перевірити оновлення")).clicked() {
                    self.upd_check(ctx);
                }
                if let UpdState::Busy(t) = &self.upd {
                    ui.label(RichText::new(*t).size(12.0).color(c_muted()));
                }
            });
            match self.upd.clone() {
                UpdState::Idle | UpdState::Busy(_) => {}
                UpdState::Latest => {
                    ui.label(RichText::new("У вас остання версія.").size(12.5));
                }
                UpdState::Error(e) => {
                    ui.label(RichText::new(e).size(12.5).color(c_red()));
                }
                UpdState::Available(rel) => {
                    ui.label(RichText::new(format!("Доступна нова версія: {}", rel.tag)).size(13.0).strong());
                    if !rel.notes.is_empty() {
                        ui.label(RichText::new(&rel.notes).size(12.0).color(c_muted()));
                    }
                    ui.label(RichText::new("Центр закриється, а інсталятор оновить програму; налаштування зберігаються. Перед оновленням вимкніть BOOST.").size(12.0).color(c_muted()));
                    if primary(ui, "Завантажити й встановити").clicked() {
                        self.upd_install(ctx, rel);
                    }
                }
            }
        });
    }
}

/// Копія невеликих файлів налаштувань (`user_dir()`, без підпапок) у `Backup/before-update-<час>` перед запуском інсталятора.
/// Повертає кількість скопійованих файлів.
fn backup_settings() -> std::io::Result<usize> {
    let src = user_dir();
    let dst = src.join("Backup").join(format!("before-update-{}", now_ms() / 1000));
    std::fs::create_dir_all(&dst)?;
    let mut n = 0;
    for e in std::fs::read_dir(&src)?.flatten() {
        let Ok(md) = e.metadata() else { continue };
        if md.is_file() && md.len() <= 2 * 1024 * 1024 {
            if std::fs::copy(e.path(), dst.join(e.file_name())).is_ok() {
                n += 1;
            }
        }
    }
    Ok(n)
}
