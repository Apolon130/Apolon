//! Ядро ігрового лаунчера: розбір бібліотек Steam/Epic/GOG, об'єднання без дублікатів,
//! пошук, кеш. Лише чиста логіка над текстами файлів; читання диска і реєстру робить окремий шар.
//!
//! Формати Epic/GOG/URL-схеми відтворено з пам'яті, не з документації: їх треба
//! звірити на реальних даних (див. scripts/Diagnose-GameLaunchers.ps1).

use std::collections::{HashMap, HashSet};

// ======================================================================= модель

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    Steam,
    Epic,
    Gog,
    Custom,
}

impl Source {
    fn priority(self) -> u8 {
        match self {
            Source::Steam => 0,
            Source::Epic => 1,
            Source::Gog => 2,
            Source::Custom => 3,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Steam => "steam",
            Source::Epic => "epic",
            Source::Gog => "gog",
            Source::Custom => "custom",
        }
    }
    pub fn parse(s: &str) -> Option<Source> {
        Some(match s {
            "steam" => Source::Steam,
            "epic" => Source::Epic,
            "gog" => Source::Gog,
            "custom" => Source::Custom,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchTarget {
    Url(String),
    Exe { path: String, args: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    /// Стабільний ідентифікатор: "steam:730", "epic:AppName", "gog:123", "custom:<шлях>".
    pub id: String,
    pub name: String,
    pub source: Source,
    pub install_dir: Option<String>,
    pub launch: LaunchTarget,
    /// Запасний спосіб запуску, якщо URL-схема лаунчера не спрацює.
    pub fallback: Option<LaunchTarget>,
    /// Unix-час останнього запуску (з даних лаунчера та/або власної історії).
    pub last_played: Option<u64>,
}

// ======================================================================= VDF (Steam)

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Vdf {
    Str(String),
    Obj(Vec<(String, Vdf)>),
}

impl Vdf {
    /// Пошук ключа без урахування регістру (Steam не завжди послідовний у регістрі).
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Obj(v) => v.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Vdf::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(|v| v.as_str())
    }
    pub fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Obj(v) => v,
            _ => &[],
        }
    }
}

#[derive(Debug, PartialEq)]
enum Tok {
    Open,
    Close,
    Text(String),
}

fn vdf_tokens(src: &str) -> Result<Vec<Tok>, String> {
    let ch: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < ch.len() {
        let c = ch[i];
        if c.is_whitespace() || c == '\u{feff}' {
            i += 1;
        } else if c == '/' && ch.get(i + 1) == Some(&'/') {
            while i < ch.len() && ch[i] != '\n' {
                i += 1;
            }
        } else if c == '{' {
            out.push(Tok::Open);
            i += 1;
        } else if c == '}' {
            out.push(Tok::Close);
            i += 1;
        } else if c == '"' {
            i += 1;
            let mut s = String::new();
            loop {
                match ch.get(i) {
                    None => return Err("незакритий рядок у VDF".into()),
                    Some('"') => {
                        i += 1;
                        break;
                    }
                    Some('\\') => {
                        match ch.get(i + 1) {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('"') => s.push('"'),
                            Some('\\') => s.push('\\'),
                            Some(o) => {
                                s.push('\\');
                                s.push(*o)
                            }
                            None => return Err("обірваний escape у VDF".into()),
                        }
                        i += 2;
                    }
                    Some(o) => {
                        s.push(*o);
                        i += 1;
                    }
                }
            }
            out.push(Tok::Text(s));
        } else {
            let mut s = String::new();
            while i < ch.len() && !ch[i].is_whitespace() && !matches!(ch[i], '{' | '}' | '"') {
                s.push(ch[i]);
                i += 1;
            }
            out.push(Tok::Text(s));
        }
    }
    Ok(out)
}

fn vdf_obj(toks: &[Tok], pos: &mut usize, top: bool) -> Result<Vdf, String> {
    let mut items = Vec::new();
    loop {
        match toks.get(*pos) {
            None => {
                return if top { Ok(Vdf::Obj(items)) } else { Err("не закрито '{' у VDF".into()) };
            }
            Some(Tok::Close) => {
                if top {
                    return Err("зайва '}' у VDF".into());
                }
                *pos += 1;
                return Ok(Vdf::Obj(items));
            }
            Some(Tok::Open) => return Err("неочікувана '{' без ключа".into()),
            Some(Tok::Text(k)) => {
                let key = k.clone();
                *pos += 1;
                match toks.get(*pos) {
                    Some(Tok::Text(v)) => {
                        items.push((key, Vdf::Str(v.clone())));
                        *pos += 1;
                    }
                    Some(Tok::Open) => {
                        *pos += 1;
                        let sub = vdf_obj(toks, pos, false)?;
                        items.push((key, sub));
                    }
                    _ => return Err(format!("ключ '{key}' без значення")),
                }
            }
        }
    }
}

pub fn parse_vdf(text: &str) -> Result<Vdf, String> {
    let toks = vdf_tokens(text)?;
    let mut pos = 0;
    vdf_obj(&toks, &mut pos, true)
}

// ======================================================================= Steam

fn trim_sep(p: &str) -> &str {
    p.trim_end_matches(['\\', '/'])
}

/// Корені бібліотек Steam з libraryfolders.vdf (підтримує старий і новий формат) + сам каталог Steam.
pub fn steam_library_paths(libraryfolders_text: &str, steam_root: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut push = |p: &str, out: &mut Vec<String>| {
        let p = trim_sep(p).to_string();
        if p.is_empty() {
            return;
        }
        if seen.insert(p.to_lowercase().replace('/', "\\")) {
            out.push(p);
        }
    };
    if !steam_root.is_empty() {
        push(steam_root, &mut out);
    }
    if let Ok(root) = parse_vdf(libraryfolders_text) {
        if let Some(lf) = root.get("libraryfolders") {
            for (k, v) in lf.entries() {
                if k.parse::<u32>().is_err() {
                    continue; // службові ключі на кшталт "contentstatsid"
                }
                match v {
                    Vdf::Str(p) => push(p, &mut out), // старий формат: "1" "D:\\SteamLibrary"
                    Vdf::Obj(_) => {
                        if let Some(p) = v.get_str("path") {
                            push(p, &mut out);
                        }
                    }
                }
            }
        }
    }
    out
}

/// Службові «програми» Steam, які не є іграми (евристика за назвою).
fn is_steam_tool(name: &str) -> bool {
    let l = name.to_lowercase();
    l.starts_with("steamworks common redistributables")
        || l.starts_with("proton ")
        || l == "proton"
        || l.starts_with("steam linux runtime")
        || l.starts_with("steamvr")
        || l == "steam controller configs"
}

pub fn steam_game_from_acf(text: &str, library_root: &str) -> Option<Game> {
    let root = parse_vdf(text).ok()?;
    let st = root.get("AppState")?;
    let appid = st.get_str("appid")?.trim();
    let name = st.get_str("name")?.trim();
    if appid.is_empty() || name.is_empty() || appid.parse::<u64>().is_err() || is_steam_tool(name) {
        return None;
    }
    if let Some(flags) = st.get_str("StateFlags").and_then(|f| f.parse::<u64>().ok()) {
        if flags & 4 == 0 {
            return None; // не повністю встановлено (завантажується, оновлюється, видалено)
        }
    }
    let install_dir = st
        .get_str("installdir")
        .filter(|d| !d.is_empty())
        .map(|d| format!("{}\\steamapps\\common\\{}", trim_sep(library_root), d));
    let last_played = st.get_str("LastPlayed").and_then(|v| v.parse::<u64>().ok()).filter(|v| *v > 0);
    Some(Game {
        id: format!("steam:{appid}"),
        name: name.to_string(),
        source: Source::Steam,
        install_dir,
        launch: LaunchTarget::Url(format!("steam://rungameid/{appid}")),
        fallback: None,
        last_played,
    })
}

/// Тека кешу обкладинок гри: <Steam>\\appcache\\librarycache\\<appid>.
/// Структуру звірено зі звітом реальної системи: усередині лежать library_600x900.jpg,
/// library_hero.jpg, logo.png, а header.jpg може бути у підтеці з хеш-назвою.
pub fn steam_cover_dir(steam_root: &str, appid: &str) -> String {
    format!("{}\\appcache\\librarycache\\{}", trim_sep(steam_root), appid)
}

/// Вибирає найкращу обкладинку зі списку шляхів усередині теки гри (відносних; регістр і роздільники
/// `\\` або `/` не важливі). Перевага: портретна 600x900, далі header, далі hero. Серед однакових
/// імен береться найменш вкладений шлях. Повертає None, якщо підходящого файлу немає.
pub fn pick_cover(rel_paths: &[String]) -> Option<String> {
    const PREFERRED: [&str; 3] = ["library_600x900.jpg", "header.jpg", "library_hero.jpg"];
    for pref in PREFERRED {
        let best = rel_paths
            .iter()
            .filter(|p| {
                let n = p.replace('/', "\\");
                n.rsplit('\\').next().map_or(false, |f| f.eq_ignore_ascii_case(pref))
            })
            .min_by_key(|p| (p.matches(|c| c == '\\' || c == '/').count(), p.len()));
        if let Some(p) = best {
            return Some(p.clone());
        }
    }
    None
}

// ======================================================================= JSON (Epic)

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(v) => v.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Json::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        if let Json::Bool(b) = self {
            Some(*b)
        } else {
            None
        }
    }
    pub fn str_of(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(|v| v.as_str())
    }
}

struct JP<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> JP<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("очікувалось '{}' на позиції {}", c as char, self.i))
        }
    }
    fn lit(&mut self, word: &str, v: Json) -> Result<Json, String> {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Ok(v)
        } else {
            Err(format!("невідомий токен на позиції {}", self.i))
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.i + 4 > self.b.len() {
            return Err("обірваний \\u".into());
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "некоректний \\u")?;
        self.i += 4;
        u32::from_str_radix(s, 16).map_err(|_| "некоректний \\u".to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.eat(b'"')?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = *self.b.get(self.i).ok_or("незакритий рядок")?;
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("обірваний escape")?;
                    self.i += 1;
                    match e {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp) {
                                if self.b.get(self.i) == Some(&b'\\') && self.b.get(self.i + 1) == Some(&b'u') {
                                    self.i += 2;
                                    let lo = self.hex4()?;
                                    if !(0xDC00..0xE000).contains(&lo) {
                                        return Err("некоректна сурогатна пара".into());
                                    }
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                } else {
                                    return Err("одинокий сурогат".into());
                                }
                            }
                            let ch = char::from_u32(cp).ok_or("некоректний символ")?;
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        _ => return Err("невідомий escape".into()),
                    }
                }
                _ => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|_| "некоректний UTF-8".to_string())
    }
    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 64 {
            return Err("занадто глибока вкладеність".into());
        }
        self.ws();
        match self.b.get(self.i).copied() {
            None => Err("несподіваний кінець".into()),
            Some(b'{') => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Obj(items));
                }
                loop {
                    let k = self.string()?;
                    self.eat(b':')?;
                    let v = self.value(depth + 1)?;
                    items.push((k, v));
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Json::Obj(items));
                        }
                        _ => return Err(format!("очікувалось ',' або '}}' на позиції {}", self.i)),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Json::Arr(items));
                        }
                        _ => return Err(format!("очікувалось ',' або ']' на позиції {}", self.i)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => self.lit("true", Json::Bool(true)),
            Some(b'f') => self.lit("false", Json::Bool(false)),
            Some(b'n') => self.lit("null", Json::Null),
            Some(c) if c == b'-' || c.is_ascii_digit() => {
                let st = self.i;
                self.i += 1;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                    self.i += 1;
                }
                let t = std::str::from_utf8(&self.b[st..self.i]).map_err(|_| "число")?;
                t.parse::<f64>().map(Json::Num).map_err(|_| format!("некоректне число '{t}'"))
            }
            Some(_) => Err(format!("несподіваний символ на позиції {}", self.i)),
        }
    }
}

pub fn parse_json(text: &str) -> Result<Json, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut p = JP { b: text.as_bytes(), i: 0 };
    let v = p.value(0)?;
    p.ws();
    if p.i != p.b.len() {
        return Err("зайві дані після JSON".into());
    }
    Ok(v)
}

// ======================================================================= Epic / GOG

pub fn epic_game_from_item(json_text: &str) -> Option<Game> {
    let j = parse_json(json_text).ok()?;
    let name = j.str_of("DisplayName")?.trim();
    let app = j.str_of("AppName").unwrap_or("").trim();
    if name.is_empty() || app.is_empty() {
        return None;
    }
    if j.get("bIsIncompleteInstall").and_then(|v| v.as_bool()) == Some(true) {
        return None;
    }
    let dir = j.str_of("InstallLocation").unwrap_or("").trim();
    let exe = j.str_of("LaunchExecutable").unwrap_or("").trim();
    if exe.is_empty() {
        return None; // DLC або компонент без запуску
    }
    let ns = j.str_of("CatalogNamespace").unwrap_or("").trim();
    let item = j.str_of("CatalogItemId").unwrap_or("").trim();
    let exe_target = if dir.is_empty() {
        None
    } else {
        Some(LaunchTarget::Exe { path: format!("{}\\{}", trim_sep(dir), exe.replace('/', "\\")), args: String::new() })
    };
    let url = if !ns.is_empty() && !item.is_empty() {
        Some(LaunchTarget::Url(format!(
            "com.epicgames.launcher://apps/{ns}%3A{item}%3A{app}?action=launch&silent=true"
        )))
    } else {
        None
    };
    let (launch, fallback) = match (url, exe_target) {
        (Some(u), e) => (u, e),
        (None, Some(e)) => (e, None),
        (None, None) => return None,
    };
    Some(Game {
        id: format!("epic:{app}"),
        name: name.to_string(),
        source: Source::Epic,
        install_dir: if dir.is_empty() { None } else { Some(trim_sep(dir).to_string()) },
        launch,
        fallback,
        last_played: None,
    })
}

/// GOG: значення з ключа реєстру HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\<id>.
pub fn gog_game(id: &str, name: &str, path: &str, exe: &str) -> Option<Game> {
    if id.trim().is_empty() || name.trim().is_empty() || path.trim().is_empty() {
        return None;
    }
    let full = if exe.trim().is_empty() {
        return None;
    } else if exe.contains(':') || exe.starts_with("\\\\") {
        exe.to_string() // вже повний шлях
    } else {
        format!("{}\\{}", trim_sep(path), exe)
    };
    Some(Game {
        id: format!("gog:{}", id.trim()),
        name: name.trim().to_string(),
        source: Source::Gog,
        install_dir: Some(trim_sep(path).to_string()),
        launch: LaunchTarget::Exe { path: full, args: String::new() },
        fallback: None,
        last_played: None,
    })
}

/// Гра зі «своєї» теки: запуск exe напряму.
pub fn custom_game(exe_path: &str) -> Option<Game> {
    let norm = exe_path.replace('/', "\\");
    let (dir, file) = norm.rsplit_once('\\')?;
    let stem = file.rsplit_once('.').map(|(s, _)| s).unwrap_or(file);
    if stem.is_empty() {
        return None;
    }
    Some(Game {
        id: format!("custom:{}", norm.to_lowercase()),
        name: stem.to_string(),
        source: Source::Custom,
        install_dir: Some(dir.to_string()),
        launch: LaunchTarget::Exe { path: norm.clone(), args: String::new() },
        fallback: None,
        last_played: None,
    })
}

// ======================================================================= об'єднання, пошук

fn norm_name(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
}

fn norm_dir(s: &str) -> String {
    trim_sep(&s.replace('/', "\\")).to_lowercase()
}

/// Прибирає дублікати (одна гра з лаунчера і зі «своєї» теки): перевага у лаунчера
/// за пріоритетом Steam > Epic > GOG > власні. Дублікат визначається за текою встановлення або назвою.
pub fn merge(mut games: Vec<Game>) -> Vec<Game> {
    games.sort_by(|a, b| a.source.priority().cmp(&b.source.priority()).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let mut dirs: HashSet<String> = HashSet::new();
    let mut names: HashSet<String> = HashSet::new();
    let mut ids: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for g in games {
        if !ids.insert(g.id.clone()) {
            continue;
        }
        let dk = g.install_dir.as_deref().map(norm_dir);
        let nk = norm_name(&g.name);
        let dup = dk.as_ref().map_or(false, |d| dirs.contains(d)) || (!nk.is_empty() && names.contains(&nk));
        if dup {
            continue;
        }
        if let Some(d) = dk {
            dirs.insert(d);
        }
        if !nk.is_empty() {
            names.insert(nk);
        }
        out.push(g);
    }
    out
}

/// Додає власну історію запусків (id -> unix-час); береться більший із двох часів.
pub fn apply_launch_history(games: &mut [Game], history: &HashMap<String, u64>) {
    for g in games.iter_mut() {
        if let Some(&t) = history.get(&g.id) {
            g.last_played = Some(g.last_played.map_or(t, |old| old.max(t)));
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Name,
    LastPlayed,
}

pub fn sort_games(games: &mut [Game], by: SortBy) {
    match by {
        SortBy::Name => games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        SortBy::LastPlayed => games.sort_by(|a, b| {
            b.last_played.unwrap_or(0).cmp(&a.last_played.unwrap_or(0)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        }),
    }
}

fn token_score(name_l: &str, tok: &str) -> Option<u8> {
    if name_l == tok {
        Some(0)
    } else if name_l.starts_with(tok) {
        Some(1)
    } else if name_l.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(tok)) {
        Some(2)
    } else if name_l.contains(tok) {
        Some(3)
    } else {
        None
    }
}

/// Пошук: усі слова запиту мають зустрічатись у назві (без урахування регістру, працює і з кирилицею).
/// Порядок: точний збіг, початок назви, початок слова, довільний збіг; далі за алфавітом.
pub fn search<'a>(games: &'a [Game], query: &str) -> Vec<&'a Game> {
    let toks: Vec<String> = query.split_whitespace().map(|t| t.to_lowercase()).collect();
    if toks.is_empty() {
        let mut all: Vec<&Game> = games.iter().collect();
        all.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        return all;
    }
    let mut scored: Vec<(u8, &Game)> = games
        .iter()
        .filter_map(|g| {
            let n = g.name.to_lowercase();
            let mut worst = 0u8;
            for t in &toks {
                worst = worst.max(token_score(&n, t)?);
            }
            Some((worst, g))
        })
        .collect();
    scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase())));
    scored.into_iter().map(|(_, g)| g).collect()
}

// ======================================================================= кеш

fn esc(x: &str) -> String {
    let mut o = String::new();
    for c in x.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            _ => o.push(c),
        }
    }
    o
}

fn unesc(x: &str) -> String {
    let mut o = String::new();
    let mut it = x.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('t') => o.push('\t'),
                Some('n') => o.push('\n'),
                Some('r') => o.push('\r'),
                Some('\\') => o.push('\\'),
                Some(other) => {
                    o.push('\\');
                    o.push(other)
                }
                None => o.push('\\'),
            }
        } else {
            o.push(c);
        }
    }
    o
}

fn target_fields(t: &Option<LaunchTarget>) -> String {
    match t {
        None => "-\t\t".to_string(),
        Some(LaunchTarget::Url(u)) => format!("U\t{}\t", esc(u)),
        Some(LaunchTarget::Exe { path, args }) => format!("X\t{}\t{}", esc(path), esc(args)),
    }
}

fn parse_target(kind: &str, a: &str, b: &str) -> Option<Option<LaunchTarget>> {
    match kind {
        "-" => Some(None),
        "U" => Some(Some(LaunchTarget::Url(unesc(a)))),
        "X" => Some(Some(LaunchTarget::Exe { path: unesc(a), args: unesc(b) })),
        _ => None,
    }
}

pub fn cache_to_text(games: &[Game]) -> String {
    let mut t = String::from("RUSTOS-GAMES-CACHE\t1\n");
    for g in games {
        t.push_str(&format!(
            "G\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            esc(&g.id),
            esc(&g.name),
            g.source.as_str(),
            g.install_dir.as_deref().map(esc).unwrap_or_default(),
            g.last_played.map(|v| v.to_string()).unwrap_or_default(),
            target_fields(&Some(g.launch.clone())),
            target_fields(&g.fallback),
        ));
    }
    t
}

/// Повертає ігри та кількість пошкоджених рядків.
pub fn cache_from_text(text: &str) -> (Vec<Game>, usize) {
    let mut games = Vec::new();
    let mut bad = 0;
    let mut lines = text.lines();
    match lines.next() {
        Some(h) if h.starts_with("RUSTOS-GAMES-CACHE") => {}
        Some(_) => return (games, 1),
        None => return (games, 0),
    }
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let g: Option<Game> = (|| {
            if f.len() != 12 || f[0] != "G" {
                return None;
            }
            let launch = parse_target(f[6], f[7], f[8])??;
            let fallback = parse_target(f[9], f[10], f[11])?;
            Some(Game {
                id: unesc(f[1]),
                name: unesc(f[2]),
                source: Source::parse(f[3])?,
                install_dir: if f[4].is_empty() { None } else { Some(unesc(f[4])) },
                last_played: if f[5].is_empty() { None } else { Some(f[5].parse().ok()?) },
                launch,
                fallback,
            })
        })();
        match g {
            Some(g) => games.push(g),
            None => bad += 1,
        }
    }
    (games, bad)
}

// ======================================================================= тести

#[cfg(test)]
mod tests {
    use super::*;

    const ACF: &str = "\"AppState\"\n{\n\t\"appid\"\t\t\"730\"\n\t\"Universe\"\t\t\"1\"\n\t\"name\"\t\t\"Counter-Strike 2\"\n\t\"StateFlags\"\t\t\"4\"\n\t\"installdir\"\t\t\"Counter-Strike Global Offensive\"\n\t\"LastPlayed\"\t\t\"1700000000\"\n\t\"UserConfig\"\n\t{\n\t\t\"language\"\t\t\"english\"\n\t}\n}\n";

    #[test]
    fn vdf_basic_nested_and_case_insensitive() {
        let v = parse_vdf(ACF).unwrap();
        let st = v.get("appstate").unwrap();
        assert_eq!(st.get_str("APPID"), Some("730"));
        assert_eq!(st.get("UserConfig").unwrap().get_str("language"), Some("english"));
    }

    #[test]
    fn vdf_escapes_comments_unquoted_and_bom() {
        let t = "\u{feff}// коментар\n\"root\" { \"path\" \"C:\\\\Games\\\\A\" // хвіст\n key value \"q\" \"a\\\"b\\nc\" }";
        let v = parse_vdf(t).unwrap();
        let r = v.get("root").unwrap();
        assert_eq!(r.get_str("path"), Some("C:\\Games\\A"));
        assert_eq!(r.get_str("key"), Some("value"));
        assert_eq!(r.get_str("q"), Some("a\"b\nc"));
    }

    #[test]
    fn vdf_errors() {
        assert!(parse_vdf("\"a\" {").is_err());
        assert!(parse_vdf("}").is_err());
        assert!(parse_vdf("\"a\" \"b").is_err());
        assert!(parse_vdf("\"a\"").is_err());
        assert!(parse_vdf("").unwrap().entries().is_empty());
    }

    #[test]
    fn steam_libraries_new_format() {
        let t = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"apps\" { \"228980\" \"1\" }\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n\t\"contentstatsid\" \"123\"\n}";
        let p = steam_library_paths(t, "C:\\Program Files (x86)\\Steam\\");
        assert_eq!(p, vec!["C:\\Program Files (x86)\\Steam", "D:\\SteamLibrary"]);
    }

    #[test]
    fn steam_libraries_old_format_and_garbage() {
        let t = "\"LibraryFolders\"\n{\n\t\"TimeNextStatsReport\" \"1\"\n\t\"1\" \"E:\\\\Games\\\\Steam\"\n}";
        let p = steam_library_paths(t, "C:\\Steam");
        assert_eq!(p, vec!["C:\\Steam", "E:\\Games\\Steam"]);
        // пошкоджений файл не ламає: лишається каталог Steam
        assert_eq!(steam_library_paths("{{{{", "C:\\Steam"), vec!["C:\\Steam"]);
    }

    #[test]
    fn steam_game_parsed() {
        let g = steam_game_from_acf(ACF, "D:\\SteamLibrary\\").unwrap();
        assert_eq!(g.id, "steam:730");
        assert_eq!(g.name, "Counter-Strike 2");
        assert_eq!(g.install_dir.as_deref(), Some("D:\\SteamLibrary\\steamapps\\common\\Counter-Strike Global Offensive"));
        assert_eq!(g.launch, LaunchTarget::Url("steam://rungameid/730".into()));
        assert_eq!(g.last_played, Some(1_700_000_000));
    }

    #[test]
    fn steam_filters_tools_and_incomplete() {
        let tool = ACF.replace("Counter-Strike 2", "Steamworks Common Redistributables").replace("730", "228980");
        assert!(steam_game_from_acf(&tool, "C:\\S").is_none());
        let updating = ACF.replace("\"StateFlags\"\t\t\"4\"", "\"StateFlags\"\t\t\"1026\"");
        assert!(steam_game_from_acf(&updating, "C:\\S").is_none());
        assert!(steam_game_from_acf("мотлох", "C:\\S").is_none());
        let no_flags = ACF.replace("\t\"StateFlags\"\t\t\"4\"\n", "");
        assert!(steam_game_from_acf(&no_flags, "C:\\S").is_some());
        let zero_lp = ACF.replace("1700000000", "0");
        assert_eq!(steam_game_from_acf(&zero_lp, "C:\\S").unwrap().last_played, None);
    }

    #[test]
    fn json_parses_values_escapes_and_unicode() {
        let j = parse_json("\u{feff} {\"a\": [1, 2.5, -3e2, true, false, null], \"s\": \"x\\ty\\u0416\\ud83d\\ude00\\\\\", \"o\": {}} ").unwrap();
        assert_eq!(j.get("s").unwrap().as_str(), Some("x\tyЖ😀\\"));
        if let Some(Json::Arr(a)) = j.get("a") {
            assert_eq!(a.len(), 6);
            assert_eq!(a[2], Json::Num(-300.0));
        } else {
            panic!("масив");
        }
    }

    #[test]
    fn json_rejects_bad_input() {
        for bad in ["", "{", "{\"a\":}", "{\"a\" 1}", "[1,]", "{\"a\":1} x", "\"abc", "{\"a\":\"\\q\"}", "[\"\\ud800\"]", "tru"] {
            assert!(parse_json(bad).is_err(), "мало бути помилкою: {bad:?}");
        }
        let deep = "[".repeat(100) + &"]".repeat(100);
        assert!(parse_json(&deep).is_err());
    }

    const EPIC: &str = r#"{
        "FormatVersion": 0, "bIsIncompleteInstall": false,
        "DisplayName": "Fortnite", "AppName": "Fortnite",
        "CatalogNamespace": "fn", "CatalogItemId": "4fe75bbc5a674f4f9b356b5c90567da5",
        "InstallLocation": "C:/Program Files/Epic Games/Fortnite",
        "LaunchExecutable": "FortniteGame/Binaries/Win64/FortniteClient-Win64-Shipping.exe"
    }"#;

    #[test]
    fn epic_item_parsed_with_url_and_fallback() {
        let g = epic_game_from_item(EPIC).unwrap();
        assert_eq!(g.id, "epic:Fortnite");
        assert!(matches!(&g.launch, LaunchTarget::Url(u) if u.starts_with("com.epicgames.launcher://apps/fn%3A4fe7")));
        match g.fallback {
            Some(LaunchTarget::Exe { path, .. }) => {
                assert_eq!(path, "C:/Program Files/Epic Games/Fortnite\\FortniteGame\\Binaries\\Win64\\FortniteClient-Win64-Shipping.exe")
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn epic_filters_incomplete_and_dlc() {
        assert!(epic_game_from_item(&EPIC.replace("\"bIsIncompleteInstall\": false", "\"bIsIncompleteInstall\": true")).is_none());
        assert!(epic_game_from_item(&EPIC.replace("FortniteGame/Binaries/Win64/FortniteClient-Win64-Shipping.exe", "")).is_none());
        assert!(epic_game_from_item("{ зламано").is_none());
        // без namespace/item: запуск напряму
        let no_ids = EPIC.replace("\"fn\"", "\"\"");
        let g = epic_game_from_item(&no_ids).unwrap();
        assert!(matches!(g.launch, LaunchTarget::Exe { .. }) && g.fallback.is_none());
    }

    #[test]
    fn gog_and_custom() {
        let g = gog_game("1207658924", "The Witcher", "C:\\GOG Games\\Witcher\\", "witcher.exe").unwrap();
        assert_eq!(g.launch, LaunchTarget::Exe { path: "C:\\GOG Games\\Witcher\\witcher.exe".into(), args: String::new() });
        assert!(gog_game("1", "n", "p", "").is_none());
        assert!(gog_game("", "n", "p", "e.exe").is_none());
        let c = custom_game("D:/Games/Hades/Hades.exe").unwrap();
        assert_eq!((c.name.as_str(), c.install_dir.as_deref()), ("Hades", Some("D:\\Games\\Hades")));
        assert!(custom_game("noslash.exe").is_none());
    }

    fn g(id: &str, name: &str, src: Source, dir: Option<&str>) -> Game {
        Game {
            id: id.into(),
            name: name.into(),
            source: src,
            install_dir: dir.map(|d| d.to_string()),
            launch: LaunchTarget::Url("x".into()),
            fallback: None,
            last_played: None,
        }
    }

    #[test]
    fn merge_prefers_launcher_and_dedupes_by_dir_and_name() {
        let v = vec![
            g("custom:a", "Hades", Source::Custom, Some("D:\\Games\\Hades")),
            g("steam:1145360", "Hades", Source::Steam, Some("D:\\SteamLibrary\\steamapps\\common\\Hades")),
            g("custom:b", "Some Game", Source::Custom, Some("D:/SteamLibrary/steamapps/common/Hades/")), // та сама тека
            g("epic:x", "Unique Epic", Source::Epic, None),
            g("custom:c", "Unique-Epic", Source::Custom, None), // та сама назва без розділових знаків
            g("steam:1145360", "Hades", Source::Steam, None),   // той самий id
        ];
        let m = merge(v);
        let ids: Vec<&str> = m.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, vec!["steam:1145360", "epic:x"]);
    }

    #[test]
    fn search_ranking_and_cyrillic() {
        let games = vec![
            g("1", "Counter-Strike 2", Source::Steam, None),
            g("2", "Strike Force", Source::Steam, None),
            g("3", "Mobile Strike", Source::Steam, None),
            g("4", "Ґеральт: Відьмак", Source::Gog, None),
            g("5", "Doom", Source::Steam, None),
        ];
        let r: Vec<&str> = search(&games, "strike").iter().map(|x| x.name.as_str()).collect();
        assert_eq!(r, vec!["Strike Force", "Counter-Strike 2", "Mobile Strike"]); // початок назви, початок слова, слово
        assert_eq!(search(&games, "ВІДЬМАК")[0].id, "4");
        assert_eq!(search(&games, "counter 2").len(), 1);
        assert!(search(&games, "zzz").is_empty());
        assert_eq!(search(&games, "  ").len(), 5);
    }

    #[test]
    fn history_and_sorting() {
        let mut games = vec![g("a", "Alpha", Source::Steam, None), g("b", "Beta", Source::Steam, None), g("c", "Gamma", Source::Steam, None)];
        games[0].last_played = Some(100);
        let mut h = HashMap::new();
        h.insert("a".to_string(), 50u64); // менше за дані Steam: лишається 100
        h.insert("c".to_string(), 500u64);
        apply_launch_history(&mut games, &h);
        assert_eq!(games[0].last_played, Some(100));
        sort_games(&mut games, SortBy::LastPlayed);
        assert_eq!(games.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), vec!["c", "a", "b"]);
        sort_games(&mut games, SortBy::Name);
        assert_eq!(games[0].id, "a");
    }

    #[test]
    fn cache_roundtrip_and_corruption() {
        let mut a = g("steam:1", "Назва\twith\ttabs", Source::Steam, Some("D:\\a\\b"));
        a.launch = LaunchTarget::Url("steam://rungameid/1".into());
        a.last_played = Some(42);
        let mut b = g("epic:x", "Epic", Source::Epic, None);
        b.launch = LaunchTarget::Url("com.epicgames.launcher://apps/x".into());
        b.fallback = Some(LaunchTarget::Exe { path: "C:\\e\\e.exe".into(), args: "-a -b\n".into() });
        let text = cache_to_text(&[a.clone(), b.clone()]);
        let (back, bad) = cache_from_text(&text);
        assert_eq!(bad, 0);
        assert_eq!(back, vec![a, b]);
        let broken = format!("{text}G\tне\tтой\tформат\n");
        let (back2, bad2) = cache_from_text(&broken);
        assert_eq!((back2.len(), bad2), (2, 1));
        assert_eq!(cache_from_text("не кеш").1, 1);
    }

    #[test]
    fn cover_dir_and_pick_cover_on_real_layout() {
        assert_eq!(steam_cover_dir("C:\\Steam\\", "730"), "C:\\Steam\\appcache\\librarycache\\730");
        // структура з реального звіту (CS2)
        let real: Vec<String> = [
            "\\0eeacc724c77e1f5abeeba4fb542f45bad894470\\markers.svg",
            "\\162664aa5da85f418105350c5d67ca565f6c3713\\header.jpg",
            "\\8dbc71957312bbd3baea65848b545be9eae2a355.jpg",
            "\\library_600x900.jpg",
            "\\library_hero.jpg",
            "\\logo.png",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(pick_cover(&real).as_deref(), Some("\\library_600x900.jpg"));
        // портретної немає: береться header із підтеки
        let no_portrait: Vec<String> = real.iter().filter(|p| !p.contains("600x900")).cloned().collect();
        assert_eq!(pick_cover(&no_portrait).as_deref(), Some("\\162664aa5da85f418105350c5d67ca565f6c3713\\header.jpg"));
        // найменш вкладена перемагає, регістр і роздільники не важливі
        let nested = vec!["a/b/Library_600x900.JPG".to_string(), "x/library_600x900.jpg".to_string()];
        assert_eq!(pick_cover(&nested).as_deref(), Some("x/library_600x900.jpg"));
        // невідомі зображення та порожній список
        assert_eq!(pick_cover(&["\\8dbc.jpg".to_string(), "\\logo.png".to_string()]), None);
        assert_eq!(pick_cover(&[]), None);
    }
}
