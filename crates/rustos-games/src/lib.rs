//! Пошук встановлених ігор: Steam, Epic, GOG, власні теки. Усе на std, тож перевіряється тестами.
use rustos_games_core::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

// ------------------------------------------------------------ реєстр (файл reg export)

/// reg export пише UTF-16LE з BOM; на всяк випадок приймаємо й UTF-8.
pub fn decode_reg_file(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let u: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&u)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn reg_unescape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('\\') => o.push('\\'),
                Some('"') => o.push('"'),
                Some(x) => {
                    o.push('\\');
                    o.push(x);
                }
                None => o.push('\\'),
            }
        } else {
            o.push(c);
        }
    }
    o
}

/// Розбір .reg: повертає (ключ, рядкові значення). Числові й бінарні значення пропускаються.
pub fn parse_reg_export(text: &str) -> Vec<(String, HashMap<String, String>)> {
    let mut out: Vec<(String, HashMap<String, String>)> = Vec::new();
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.starts_with('[') && line.ends_with(']') {
            out.push((line[1..line.len() - 1].to_string(), HashMap::new()));
        } else if line.starts_with('"') {
            let Some(cur) = out.last_mut() else { continue };
            // "name"="value"  (значення в лапках)
            let bytes: Vec<char> = line.chars().collect();
            let mut i = 1;
            let mut name = String::new();
            while i < bytes.len() {
                if bytes[i] == '\\' && i + 1 < bytes.len() {
                    name.push(bytes[i]);
                    name.push(bytes[i + 1]);
                    i += 2;
                } else if bytes[i] == '"' {
                    break;
                } else {
                    name.push(bytes[i]);
                    i += 1;
                }
            }
            let rest: String = bytes.get(i + 1..).map(|r| r.iter().collect()).unwrap_or_default();
            if let Some(v) = rest.strip_prefix("=\"") {
                if let Some(v) = v.strip_suffix('"') {
                    cur.1.insert(reg_unescape(&name), reg_unescape(v));
                }
            }
        }
    }
    out
}

fn val<'a>(m: &'a HashMap<String, String>, k: &str) -> Option<&'a String> {
    m.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|(_, v)| v)
}

pub fn steam_path_from_reg(entries: &[(String, HashMap<String, String>)]) -> Option<String> {
    for (_, m) in entries {
        if let Some(p) = val(m, "SteamPath") {
            if !p.trim().is_empty() {
                return Some(p.replace('/', "\\"));
            }
        }
    }
    None
}

pub fn gog_from_reg(entries: &[(String, HashMap<String, String>)]) -> Vec<Game> {
    let mut out = Vec::new();
    for (_, m) in entries {
        let (Some(id), Some(name), Some(path)) = (val(m, "gameID"), val(m, "gameName"), val(m, "path")) else {
            continue;
        };
        let exe = val(m, "exe").or_else(|| val(m, "launchCommand")).map(|s| s.as_str()).unwrap_or("");
        out.extend(gog_game(id, name, path, exe));
    }
    out
}

// ------------------------------------------------------------ файлові сканери

fn read_text(p: &Path) -> Option<String> {
    let b = fs::read(p).ok()?;
    // VDF і JSON від Steam/Epic: UTF-8 (можливий BOM).
    let s = String::from_utf8_lossy(&b).into_owned();
    Some(s.trim_start_matches('\u{feff}').to_string())
}

/// `steam_root`: тека Steam (з реєстру або типова). Читає всі бібліотеки з libraryfolders.vdf.
pub fn scan_steam(steam_root: &Path) -> Vec<Game> {
    let root_s = steam_root.to_string_lossy().to_string();
    let mut libs: Vec<String> = vec![root_s.clone()];
    if let Some(t) = read_text(&steam_root.join("steamapps").join("libraryfolders.vdf")) {
        for l in steam_library_paths(&t, &root_s) {
            if !libs.iter().any(|x| x.eq_ignore_ascii_case(&l)) {
                libs.push(l);
            }
        }
    }
    let mut games = Vec::new();
    for lib in &libs {
        let apps = Path::new(lib).join("steamapps");
        let Ok(rd) = fs::read_dir(&apps) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if n.starts_with("appmanifest_") && n.ends_with(".acf") {
                if let Some(t) = read_text(&e.path()) {
                    games.extend(steam_game_from_acf(&t, lib));
                }
            }
        }
    }
    games
}

/// `manifests`: C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests
pub fn scan_epic(manifests: &Path) -> Vec<Game> {
    let mut games = Vec::new();
    let Ok(rd) = fs::read_dir(manifests) else { return games };
    for e in rd.flatten() {
        if e.path().extension().map(|x| x.eq_ignore_ascii_case("item")).unwrap_or(false) {
            if let Some(t) = read_text(&e.path()) {
                games.extend(epic_game_from_item(&t));
            }
        }
    }
    games
}

fn is_junk_exe(stem_lower: &str) -> bool {
    const BAD: &[&str] = &[
        "unins", "setup", "install", "redist", "vc_redist", "dxsetup", "dotnet", "crashhandler", "crashreport",
        "crashpad", "updater", "uninstall", "cleanup", "notification_helper",
    ];
    BAD.iter().any(|b| stem_lower.contains(b))
}

/// Власна тека: exe у самій теці та в її прямих підтеках (глибина 2).
pub fn scan_custom(dir: &Path) -> Vec<Game> {
    let mut exes: Vec<PathBuf> = Vec::new();
    let visit = |d: &Path, sub: bool, exes: &mut Vec<PathBuf>, subs: &mut Vec<PathBuf>| {
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if sub {
                    subs.push(p);
                }
            } else if p.extension().map(|x| x.eq_ignore_ascii_case("exe")).unwrap_or(false) {
                let stem = p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
                if !is_junk_exe(&stem) {
                    exes.push(p);
                }
            }
        }
    };
    let mut subs = Vec::new();
    visit(dir, true, &mut exes, &mut subs);
    for s in subs {
        let mut none = Vec::new();
        visit(&s, false, &mut exes, &mut none);
    }
    exes.sort();
    exes.iter().filter_map(|p| custom_game(&p.to_string_lossy())).collect()
}

/// Прибирає «власні» exe, що лежать усередині теки гри з лаунчера (це дублікати).
pub fn drop_custom_inside_launcher_games(launcher: &[Game], custom: Vec<Game>) -> Vec<Game> {
    let dirs: Vec<String> = launcher
        .iter()
        .filter_map(|g| g.install_dir.as_ref())
        .map(|d| format!("{}\\", d.replace('/', "\\").trim_end_matches('\\').to_lowercase()))
        .collect();
    custom
        .into_iter()
        .filter(|g| {
            let d = g.install_dir.clone().unwrap_or_default().replace('/', "\\").to_lowercase();
            let d = format!("{}\\", d.trim_end_matches('\\'));
            !dirs.iter().any(|x| d.starts_with(x.as_str()))
        })
        .collect()
}

// ------------------------------------------------------------ історія запусків

pub fn history_from_text(t: &str) -> HashMap<String, u64> {
    let mut m = HashMap::new();
    for l in t.lines() {
        if let Some((id, ts)) = l.rsplit_once('\t') {
            if let Ok(v) = ts.trim().parse::<u64>() {
                m.insert(id.to_string(), v);
            }
        }
    }
    m
}

pub fn history_to_text(h: &HashMap<String, u64>) -> String {
    let mut v: Vec<_> = h.iter().collect();
    v.sort();
    v.iter().map(|(k, t)| format!("{k}\t{t}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rustos_games_{}_{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn reg_export_parsing_and_unicode() {
        let text = "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\GOG.com\\Games\\123]\r\n\"gameID\"=\"123\"\r\n\"gameName\"=\"Відьмак 3: \\\"Дикий\\\" Полювання\"\r\n\"path\"=\"C:\\\\GOG Games\\\\W3\"\r\n\"exe\"=\"C:\\\\GOG Games\\\\W3\\\\witcher3.exe\"\r\n\"dword\"=dword:00000001\r\n\r\n[HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\GOG.com\\Games\\999]\r\n\"gameID\"=\"999\"\r\n";
        let e = parse_reg_export(text);
        assert_eq!(e.len(), 2);
        let g = gog_from_reg(&e);
        assert_eq!(g.len(), 1, "друга без назви/шляху відкидається");
        assert_eq!(g[0].name, "Відьмак 3: \"Дикий\" Полювання");
        assert_eq!(g[0].install_dir.as_deref(), Some("C:\\GOG Games\\W3"));
    }

    #[test]
    fn utf16_with_bom_decodes() {
        let s = "[HKEY_CURRENT_USER\\Software\\Valve\\Steam]\r\n\"SteamPath\"=\"d:/games/steam\"\r\n";
        let mut bytes = vec![0xFF, 0xFE];
        for u in s.encode_utf16() {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        let e = parse_reg_export(&decode_reg_file(&bytes));
        assert_eq!(steam_path_from_reg(&e).as_deref(), Some("d:\\games\\steam"));
    }

    #[test]
    fn steam_scan_across_libraries() {
        let root = tmp("steam");
        let lib2 = tmp("steamlib2");
        fs::create_dir_all(root.join("steamapps")).unwrap();
        fs::create_dir_all(lib2.join("steamapps")).unwrap();
        let vdf = format!(
            "\"libraryfolders\" {{ \"0\" {{ \"path\" \"{}\" }} \"1\" {{ \"path\" \"{}\" }} }}",
            root.to_string_lossy().replace('\\', "\\\\"),
            lib2.to_string_lossy().replace('\\', "\\\\")
        );
        fs::write(root.join("steamapps/libraryfolders.vdf"), vdf).unwrap();
        let acf = |id: &str, name: &str, flags: &str| {
            format!("\"AppState\" {{ \"appid\" \"{id}\" \"name\" \"{name}\" \"StateFlags\" \"{flags}\" \"installdir\" \"{name}\" \"LastPlayed\" \"17000000\" }}")
        };
        fs::write(root.join("steamapps/appmanifest_730.acf"), acf("730", "Counter-Strike 2", "4")).unwrap();
        fs::write(lib2.join("steamapps/appmanifest_1145360.acf"), acf("1145360", "Hades", "4")).unwrap();
        fs::write(lib2.join("steamapps/appmanifest_5.acf"), acf("5", "Half installed", "1026")).unwrap();
        fs::write(lib2.join("steamapps/appmanifest_228980.acf"), acf("228980", "Steamworks Common Redistributables", "4")).unwrap();
        let g = scan_steam(&root);
        let mut names: Vec<_> = g.iter().map(|x| x.name.clone()).collect();
        names.sort();
        assert_eq!(names, vec!["Counter-Strike 2", "Hades"], "{names:?}");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&lib2);
    }

    #[test]
    fn epic_scan_reads_only_item_files() {
        let d = tmp("epic");
        let item = r#"{"FormatVersion":0,"bIsApplication":true,"DisplayName":"Fortnite","InstallLocation":"C:\\Epic\\Fortnite","LaunchExecutable":"FortniteGame.exe","AppName":"Fortnite","CatalogNamespace":"fn","CatalogItemId":"4fe7","MainGameAppName":"Fortnite"}"#;
        fs::write(d.join("A.item"), item).unwrap();
        fs::write(d.join("junk.txt"), "x").unwrap();
        fs::write(d.join("broken.item"), "{not json").unwrap();
        let g = scan_epic(&d);
        assert_eq!(g.len(), 1, "{g:?}");
        assert_eq!(g[0].name, "Fortnite");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn custom_scan_skips_junk_and_dedupes_launcher_dirs() {
        let d = tmp("custom");
        fs::create_dir_all(d.join("MyGame/bin")).unwrap();
        fs::write(d.join("Solo.exe"), "").unwrap();
        fs::write(d.join("unins000.exe"), "").unwrap();
        fs::write(d.join("MyGame/MyGame.exe"), "").unwrap();
        fs::write(d.join("MyGame/UnityCrashHandler64.exe"), "").unwrap();
        fs::write(d.join("MyGame/bin/deep.exe"), "").unwrap(); // глибина 3, не береться
        fs::write(d.join("readme.txt"), "").unwrap();
        let c = scan_custom(&d);
        let mut names: Vec<_> = c.iter().map(|g| g.name.clone()).collect();
        names.sort();
        assert_eq!(names, vec!["MyGame", "Solo"], "{names:?}");

        let steam_like = vec![Game {
            id: "steam:1".into(),
            name: "X".into(),
            source: Source::Steam,
            install_dir: Some(d.join("MyGame").to_string_lossy().to_string()),
            launch: LaunchTarget::Url("steam://rungameid/1".into()),
            fallback: None,
            last_played: None,
        }];
        let left = drop_custom_inside_launcher_games(&steam_like, c);
        let names: Vec<_> = left.iter().map(|g| g.name.clone()).collect();
        assert_eq!(names, vec!["Solo"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn history_roundtrip() {
        let mut h = HashMap::new();
        h.insert("steam:730".to_string(), 1700000000u64);
        h.insert("custom:d:\\a b\\x.exe".to_string(), 5);
        let t = history_to_text(&h);
        assert_eq!(history_from_text(&t), h);
        assert!(history_from_text("garbage\nid\tnotnum\n").is_empty());
    }
}
