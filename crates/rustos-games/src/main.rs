//! rustos_games: автоматичний пошук ігор і запуск.
//!   rustos_games scan [--custom-dir D]...   знайти ігри й оновити кеш
//!   rustos_games list [запит]               показати (з пошуком)
//!   rustos_games launch <id|назва>          запустити й запам'ятати час запуску
//! Власні теки також можна записати в %LOCALAPPDATA%\RustOS\games-dirs.txt (по одній на рядок).
use rustos_games::*;
use rustos_games_core::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("RustOS")).unwrap_or_else(std::env::temp_dir)
}

fn reg_export(key: &str) -> Vec<(String, HashMap<String, String>)> {
    let tmp = std::env::temp_dir().join(format!("rustos_reg_{}.reg", std::process::id()));
    let mut c = Command::new("reg");
    c.arg("export").arg(key).arg(&tmp).arg("/y");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let ok = c.output().map(|o| o.status.success()).unwrap_or(false);
    if !ok {
        return Vec::new();
    }
    let bytes = fs::read(&tmp).unwrap_or_default();
    let _ = fs::remove_file(&tmp);
    parse_reg_export(&decode_reg_file(&bytes))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn scan_all(extra_dirs: &[String]) -> Vec<Game> {
    let mut launcher: Vec<Game> = Vec::new();

    let steam_root = steam_path_from_reg(&reg_export(r"HKCU\Software\Valve\Steam"))
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .or_else(|| Some(PathBuf::from(r"C:\Program Files (x86)\Steam")).filter(|p| p.exists()));
    match &steam_root {
        Some(r) => {
            let g = scan_steam(r);
            eprintln!("Steam: {} ({} ігор)", r.display(), g.len());
            launcher.extend(g);
        }
        None => eprintln!("Steam: не знайдено"),
    }

    let pd = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let epic_dir = pd.join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests");
    let g = scan_epic(&epic_dir);
    eprintln!("Epic: {} ігор", g.len());
    launcher.extend(g);

    let g = gog_from_reg(&reg_export(r"HKLM\SOFTWARE\WOW6432Node\GOG.com\Games"));
    eprintln!("GOG: {} ігор", g.len());
    launcher.extend(g);

    let mut dirs: Vec<String> = fs::read_to_string(data_dir().join("games-dirs.txt"))
        .map(|t| t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect())
        .unwrap_or_default();
    dirs.extend(extra_dirs.iter().cloned());
    let mut custom = Vec::new();
    for d in &dirs {
        let c = scan_custom(Path::new(d));
        eprintln!("Власна тека {d}: {} exe", c.len());
        custom.extend(c);
    }
    let custom = drop_custom_inside_launcher_games(&launcher, custom);

    let mut all = launcher;
    all.extend(custom);
    let mut all = merge(all);
    let hist = history_from_text(&fs::read_to_string(data_dir().join("games-history.txt")).unwrap_or_default());
    apply_launch_history(&mut all, &hist);
    sort_games(&mut all, SortBy::Name);
    all
}

fn cache_path() -> PathBuf {
    data_dir().join("games.cache")
}

fn save_cache(games: &[Game]) {
    let _ = fs::create_dir_all(data_dir());
    let tmp = cache_path().with_extension("tmp");
    if fs::write(&tmp, cache_to_text(games)).is_ok() {
        let _ = fs::rename(&tmp, cache_path());
    }
}

fn load_cache() -> Vec<Game> {
    match fs::read_to_string(cache_path()) {
        Ok(t) => cache_from_text(&t).0,
        Err(_) => Vec::new(),
    }
}

fn start(t: &LaunchTarget) -> Result<(), String> {
    match t {
        LaunchTarget::Url(u) => Command::new("explorer.exe").arg(u).spawn().map(|_| ()).map_err(|e| e.to_string()),
        LaunchTarget::Exe { path, args } => {
            let mut c = Command::new(path);
            c.args(args.split_whitespace());
            if let Some(dir) = Path::new(path).parent() {
                c.current_dir(dir);
            }
            c.spawn().map(|_| ()).map_err(|e| e.to_string())
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(|s| s.as_str()) {
        Some("scan") => {
            let mut extra = Vec::new();
            let mut it = args.iter().skip(1);
            while let Some(a) = it.next() {
                if a == "--custom-dir" {
                    match it.next() {
                        Some(d) => extra.push(d.clone()),
                        None => {
                            eprintln!("--custom-dir потребує значення");
                            std::process::exit(2);
                        }
                    }
                }
            }
            let g = scan_all(&extra);
            save_cache(&g);
            println!("Знайдено ігор: {}. Кеш: {}", g.len(), cache_path().display());
            0
        }
        Some("list") => {
            let mut g = load_cache();
            if g.is_empty() {
                g = scan_all(&[]);
                save_cache(&g);
            }
            let q = args[1..].join(" ");
            for x in search(&g, &q) {
                println!("{}\t{}\t{}\t{}", x.source.as_str(), x.id, x.name, x.install_dir.as_deref().unwrap_or(""));
            }
            0
        }
        Some("launch") if args.len() >= 2 => {
            let q = args[1..].join(" ");
            let mut g = load_cache();
            if g.is_empty() {
                g = scan_all(&[]);
                save_cache(&g);
            }
            let found: Option<Game> = g.iter().find(|x| x.id == q).cloned().or_else(|| {
                let hits = search(&g, &q);
                if hits.len() == 1 {
                    Some(hits[0].clone())
                } else {
                    None
                }
            });
            match found {
                None => {
                    eprintln!("Гру '{q}' не знайдено або збігів кілька. Подивіться: rustos_games list {q}");
                    1
                }
                Some(game) => {
                    let mut res = start(&game.launch);
                    if res.is_err() {
                        if let Some(fb) = &game.fallback {
                            res = start(fb);
                        }
                    }
                    match res {
                        Ok(()) => {
                            let hp = data_dir().join("games-history.txt");
                            let mut h = history_from_text(&fs::read_to_string(&hp).unwrap_or_default());
                            h.insert(game.id.clone(), now());
                            let _ = fs::create_dir_all(data_dir());
                            let _ = fs::write(&hp, history_to_text(&h));
                            apply_launch_history(&mut g, &h);
                            save_cache(&g);
                            println!("Запущено: {}", game.name);
                            0
                        }
                        Err(e) => {
                            eprintln!("Не вдалося запустити {}: {e}", game.name);
                            1
                        }
                    }
                }
            }
        }
        _ => {
            eprintln!("Використання: rustos_games <scan [--custom-dir D]|list [запит]|launch <id|назва>>");
            2
        }
    };
    std::process::exit(code);
}
