//! Безпечний очисник: фіксований білий список тек, пріоритет перегляду над видаленням.
//! Правила безпеки:
//!  * чистимо лише теки з каталогу `catalog()`; шляхів від користувача програма не приймає;
//!  * символічні посилання і точки повторного розбору (junction) не розкриваємо: не заходимо всередину;
//!  * свіжі файли (за замовчуванням молодші за добу) пропускаємо: імовірно, вони зараз використовуються;
//!  * файл, який не вдалося видалити (зайнятий), просто рахується як пропущений;
//!  * якщо змінна середовища порожня, категорія пропускається: порожній шлях ніколи не стає поточною текою.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Що саме чистить категорія. `patterns`: шляхи, де один сегмент може бути `*` (одна тека).
#[derive(Debug, Clone)]
pub struct Category {
    pub id: &'static str,
    pub title: &'static str,
    /// Пояснення ціни: що користувач відчує після очищення.
    pub note: &'static str,
    pub patterns: Vec<String>,
    /// Якщо задано: чіпаємо лише файли, ім'я яких починається з цього префікса.
    pub name_prefix: Option<&'static str>,
    pub min_age_days: u64,
    pub default_on: bool,
    pub needs_admin: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stats {
    pub files: u64,
    pub bytes: u64,
    /// Не вдалося видалити (зайняті, немає прав).
    pub failed: u64,
    /// Пропущено, бо надто свіжі.
    pub young: u64,
}

impl Stats {
    fn add(&mut self, o: &Stats) {
        self.files += o.files;
        self.bytes += o.bytes;
        self.failed += o.failed;
        self.young += o.young;
    }
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn p(base: &str, rest: &str) -> String {
    format!("{}\\{}", base.trim_end_matches('\\'), rest)
}

/// Каталог категорій для Windows. Змінні середовища, яких немає, дають порожній список шляхів.
pub fn catalog() -> Vec<Category> {
    let local = env("LOCALAPPDATA");
    let windir = env("WINDIR");
    let temp = env("TEMP");
    let pdata = env("ProgramData");
    let l = |rest: &str| local.as_ref().map(|b| p(b, rest));
    let w = |rest: &str| windir.as_ref().map(|b| p(b, rest));
    let v = |xs: Vec<Option<String>>| xs.into_iter().flatten().collect::<Vec<_>>();
    vec![
        Category {
            id: "user_temp",
            title: "Тимчасові файли користувача",
            note: "Безпечно. Свіжі файли (молодші за добу) не чіпаємо.",
            patterns: v(vec![temp.clone()]),
            name_prefix: None,
            min_age_days: 1,
            default_on: true,
            needs_admin: false,
        },
        Category {
            id: "win_temp",
            title: "Тимчасові файли Windows",
            note: "Безпечно. Потрібні права адміністратора.",
            patterns: v(vec![w("Temp")]),
            name_prefix: None,
            min_age_days: 1,
            default_on: true,
            needs_admin: true,
        },
        Category {
            id: "crash",
            title: "Звіти про збої і дампи",
            note: "Безпечно. Знадобляться лише для розбору збоїв.",
            patterns: v(vec![l("CrashDumps"), l("Microsoft\\Windows\\WER"), pdata.as_ref().map(|b| p(b, "Microsoft\\Windows\\WER"))]),
            name_prefix: None,
            min_age_days: 1,
            default_on: true,
            needs_admin: false,
        },
        Category {
            id: "thumbs",
            title: "Кеш мініатюр Провідника",
            note: "Безпечно. Мініатюри перебудуються самі; частина файлів зайнята Провідником і буде пропущена.",
            patterns: v(vec![l("Microsoft\\Windows\\Explorer")]),
            name_prefix: Some("thumbcache_"),
            min_age_days: 0,
            default_on: true,
            needs_admin: false,
        },
        Category {
            id: "browser",
            title: "Кеш браузерів (Chrome, Edge, Brave, Firefox)",
            note: "Безпечно, але сайти спершу завантажуватимуться повільніше. Закрийте браузери перед очищенням. Паролі й історія не чіпаються.",
            patterns: v(vec![
                l("Google\\Chrome\\User Data\\Default\\Cache"),
                l("Google\\Chrome\\User Data\\Default\\Code Cache"),
                l("Microsoft\\Edge\\User Data\\Default\\Cache"),
                l("Microsoft\\Edge\\User Data\\Default\\Code Cache"),
                l("BraveSoftware\\Brave-Browser\\User Data\\Default\\Cache"),
                l("BraveSoftware\\Brave-Browser\\User Data\\Default\\Code Cache"),
                l("Mozilla\\Firefox\\Profiles\\*\\cache2"),
            ]),
            name_prefix: None,
            min_age_days: 0,
            default_on: false,
            needs_admin: false,
        },
        Category {
            id: "shaders",
            title: "Кеш шейдерів (DirectX, NVIDIA, AMD)",
            note: "УВАГА: після очищення перший запуск ігор буде з підлагами, поки шейдери компілюються знову. Чистіть, лише якщо кеш пошкоджений або потрібне місце.",
            patterns: v(vec![l("D3DSCache"), l("NVIDIA\\DXCache"), l("NVIDIA\\GLCache"), l("AMD\\DxCache"), l("AMD\\GLCache")]),
            name_prefix: None,
            min_age_days: 0,
            default_on: false,
            needs_admin: false,
        },
        Category {
            id: "wu",
            title: "Завантажені оновлення Windows (кеш)",
            note: "Безпечно, коли оновлення не встановлюються просто зараз. Потрібні права адміністратора.",
            patterns: v(vec![w("SoftwareDistribution\\Download")]),
            name_prefix: None,
            min_age_days: 1,
            default_on: false,
            needs_admin: true,
        },
    ]
}

/// Розкриває шаблон із `*` в один сегмент у список наявних тек.
pub fn expand(pattern: &str) -> Vec<PathBuf> {
    // Розділяємо і за "\\", і за "/": у тестах на Linux шляхи йдуть зі "/", на Windows зі "\\".
    let rooted_unix = pattern.starts_with('/');
    let mut parts = pattern.split(|c| c == '\\' || c == '/').filter(|s| !s.is_empty());
    let mut cur: Vec<PathBuf> = if rooted_unix {
        vec![PathBuf::from("/")]
    } else {
        match parts.next() {
            Some(f) if f.ends_with(':') => vec![PathBuf::from(format!("{f}\\"))],
            Some(f) => vec![PathBuf::from(f)],
            None => return Vec::new(),
        }
    };
    for seg in parts {
        let mut next = Vec::new();
        for base in &cur {
            if seg == "*" {
                if let Ok(rd) = fs::read_dir(base) {
                    for e in rd.flatten() {
                        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                            next.push(e.path());
                        }
                    }
                }
            } else {
                next.push(base.join(seg));
            }
        }
        cur = next;
    }
    cur.into_iter().filter(|p| p.is_dir()).collect()
}

/// Теку не можна чистити, якщо вона надто коротка: це захист від порожніх і кореневих шляхів.
pub fn is_safe_root(path: &Path) -> bool {
    path.components().count() >= 3 && path.file_name().is_some()
}

#[cfg(windows)]
fn is_reparse(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
}

#[cfg(not(windows))]
fn is_reparse(_meta: &fs::Metadata) -> bool {
    false
}

fn skip_link(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink() || is_reparse(meta)
}

fn walk(dir: &Path, cat: &Category, cutoff: SystemTime, dry: bool, st: &mut Stats) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let path = e.path();
        let Ok(meta) = fs::symlink_metadata(&path) else { continue };
        if skip_link(&meta) {
            continue; // посилання й junction не розкриваємо
        }
        if meta.is_dir() {
            walk(&path, cat, cutoff, dry, st);
            if !dry {
                let _ = fs::remove_dir(&path); // лише порожні; непорожню тека лишається
            }
        } else if meta.is_file() {
            if let Some(prefix) = cat.name_prefix {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !name.to_ascii_lowercase().starts_with(prefix) {
                    continue;
                }
            }
            let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            if cat.min_age_days > 0 && modified > cutoff {
                st.young += 1;
                continue;
            }
            if dry {
                st.files += 1;
                st.bytes += meta.len();
            } else {
                match fs::remove_file(&path) {
                    Ok(()) => {
                        st.files += 1;
                        st.bytes += meta.len();
                    }
                    Err(_) => st.failed += 1,
                }
            }
        }
    }
}

/// Рахує (dry = true) або видаляє (dry = false). Повертає підсумок по всій категорії.
pub fn run_category(cat: &Category, dry: bool) -> Stats {
    let mut total = Stats::default();
    let cutoff = SystemTime::now().checked_sub(Duration::from_secs(cat.min_age_days * 86_400)).unwrap_or(SystemTime::UNIX_EPOCH);
    for pat in &cat.patterns {
        for root in expand(pat) {
            if !is_safe_root(&root) {
                continue;
            }
            let mut st = Stats::default();
            walk(&root, cat, cutoff, dry, &mut st);
            total.add(&st);
        }
    }
    total
}

pub fn fmt_bytes(b: u64) -> String {
    let mb = b as f64 / 1_048_576.0;
    if mb >= 1024.0 {
        format!("{:.2} ГБ", mb / 1024.0)
    } else {
        format!("{:.1} МБ", mb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rustos-clean-test-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write(path: &Path, size: usize) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::File::create(path).unwrap().write_all(&vec![b'x'; size]).unwrap();
    }

    fn cat(root: &Path, prefix: Option<&'static str>, age: u64) -> Category {
        Category {
            id: "t",
            title: "t",
            note: "",
            patterns: vec![root.to_string_lossy().to_string()],
            name_prefix: prefix,
            min_age_days: age,
            default_on: true,
            needs_admin: false,
        }
    }

    #[test]
    fn dry_run_counts_but_deletes_nothing() {
        let d = tmp("dry");
        write(&d.join("a.tmp"), 1000);
        write(&d.join("sub/b.tmp"), 2000);
        let st = run_category(&cat(&d, None, 0), true);
        assert_eq!((st.files, st.bytes), (2, 3000));
        assert!(d.join("a.tmp").exists() && d.join("sub/b.tmp").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn clean_removes_files_and_empty_dirs_but_keeps_root() {
        let d = tmp("clean");
        write(&d.join("a.tmp"), 10);
        write(&d.join("x/y/b.tmp"), 20);
        let st = run_category(&cat(&d, None, 0), false);
        assert_eq!((st.files, st.bytes, st.failed), (2, 30, 0));
        assert!(d.exists(), "корінь не видаляємо");
        assert_eq!(fs::read_dir(&d).unwrap().count(), 0, "порожні підтеки прибрано");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn young_files_are_skipped() {
        let d = tmp("young");
        write(&d.join("fresh.tmp"), 10);
        let st = run_category(&cat(&d, None, 1), false);
        assert_eq!((st.files, st.young), (0, 1));
        assert!(d.join("fresh.tmp").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn name_prefix_limits_what_is_touched() {
        let d = tmp("prefix");
        write(&d.join("thumbcache_32.db"), 5);
        write(&d.join("ThumbCache_96.db"), 5);
        write(&d.join("iconcache.db"), 5);
        let st = run_category(&cat(&d, Some("thumbcache_"), 0), false);
        assert_eq!(st.files, 2);
        assert!(d.join("iconcache.db").exists(), "чужі файли не чіпаємо");
        let _ = fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_dirs_are_not_followed() {
        let outside = tmp("outside");
        write(&outside.join("precious.txt"), 50);
        let d = tmp("links");
        std::os::unix::fs::symlink(&outside, d.join("link")).unwrap();
        let st = run_category(&cat(&d, None, 0), false);
        assert_eq!(st.files, 0);
        assert!(outside.join("precious.txt").exists(), "файл за посиланням має вціліти");
        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn star_segment_expands_one_level() {
        let d = tmp("glob");
        write(&d.join("p1/cache2/a"), 1);
        write(&d.join("p2/cache2/b"), 1);
        write(&d.join("p3/other/c"), 1);
        let pat = format!("{}/*/cache2", d.to_string_lossy());
        let mut got = expand(&pat);
        got.sort();
        assert_eq!(got.len(), 2);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn safe_root_rejects_short_or_empty_paths() {
        assert!(!is_safe_root(Path::new("")));
        assert!(!is_safe_root(Path::new("/")));
        assert!(!is_safe_root(Path::new("C:\\")));
        assert!(is_safe_root(Path::new("/home/user/cache")));
    }

    #[test]
    fn catalog_has_no_empty_patterns_and_safe_defaults() {
        for c in catalog() {
            assert!(c.patterns.iter().all(|p| !p.trim().is_empty()), "{}", c.id);
        }
        let shaders = catalog().into_iter().find(|c| c.id == "shaders").unwrap();
        assert!(!shaders.default_on, "кеш шейдерів не можна чистити за замовчуванням");
    }

    #[test]
    fn bytes_formatting() {
        assert_eq!(fmt_bytes(1_048_576), "1.0 МБ");
        assert_eq!(fmt_bytes(3 * 1_073_741_824), "3.00 ГБ");
    }
}
