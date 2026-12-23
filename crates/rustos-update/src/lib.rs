//! Онлайн-оновлення Apolon-boost через GitHub Releases.
//! Нічого не завантажує сам: готує скрипти й перевіряє дані. Мережею займається PowerShell, виклик робить Центр лише за натисканням кнопки.

/// Ім'я файлу інсталятора у релізі. Поруч має лежати `<ім'я>.sha256`.
pub const ASSET: &str = "Apolon-boost-Setup.exe";

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Release {
    pub tag: String,
    pub notes: String,
    pub url: String,
    pub sha_url: String,
}

/// Номер збірки з тега: `v127`, `127`, `v1.2.127` дають 127 (останнє число).
pub fn parse_build(tag: &str) -> Option<u32> {
    let t = tag.trim().trim_start_matches(['v', 'V']);
    let last = t.rsplit('.').next()?;
    if last.is_empty() || !last.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    last.parse().ok()
}

pub fn is_newer(current: u32, tag: &str) -> bool {
    parse_build(tag).map_or(false, |b| b > current)
}

/// `власник/репозиторій`: лише букви, цифри, `.`, `_`, `-`.
pub fn valid_repo(s: &str) -> bool {
    let Some((o, r)) = s.split_once('/') else { return false };
    let ok = |p: &str| !p.is_empty() && p.len() <= 100 && p != "." && p != ".." && p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    ok(o) && ok(r)
}

/// Дозволяємо лише завантаження з релізів саме цього репозиторію.
pub fn valid_download_url(repo: &str, url: &str) -> bool {
    if !valid_repo(repo) {
        return false;
    }
    let prefix = format!("https://github.com/{repo}/releases/download/");
    url.starts_with(&prefix) && !url.contains("..") && url.len() < 400 && url.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'\'' | b'"' | b'`' | b'$' | b';' | b'&' | b'|' | b'<' | b'>' | b'^' | b'%'))
}

pub fn valid_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Файл `.sha256`: перше слово має бути 64 hex-символи (формат `хеш  ім'я` теж підходить).
pub fn parse_sha_file(text: &str) -> Option<String> {
    let w = text.split_whitespace().next()?.trim_start_matches('\u{feff}');
    valid_sha256(w).then(|| w.to_ascii_lowercase())
}

/// Розбирає вивід скрипта перевірки (`key=value` по рядках).
pub fn parse_check(text: &str) -> Result<Release, String> {
    let mut r = Release::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let v = v.trim();
        match k.trim() {
            "error" => return Err(v.to_string()),
            "tag" => r.tag = v.to_string(),
            "notes" => r.notes = v.chars().take(600).collect(),
            "url" => r.url = v.to_string(),
            "sha_url" => r.sha_url = v.to_string(),
            _ => {}
        }
    }
    if r.tag.is_empty() {
        return Err("Реліз не знайдено або відповідь порожня".into());
    }
    Ok(r)
}

fn q(s: &str) -> String {
    s.replace('\'', "''")
}

/// PowerShell, що читає останній реліз. Репозиторій має бути перевірений `valid_repo`.
pub fn check_script(repo: &str) -> Option<String> {
    if !valid_repo(repo) {
        return None;
    }
    Some(format!(
        "$ErrorActionPreference='Stop'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; [Console]::OutputEncoding=[Text.Encoding]::UTF8; \
try {{ $r = Invoke-RestMethod -Uri 'https://api.github.com/repos/{repo}/releases/latest' -Headers @{{'User-Agent'='Apolon-boost'}} -TimeoutSec 20; \
'tag=' + $r.tag_name; 'notes=' + (($r.body -replace '\\s+',' ').Trim()); \
$a = $r.assets | Where-Object {{ $_.name -eq '{asset}' }} | Select-Object -First 1; 'url=' + $a.browser_download_url; \
$s = $r.assets | Where-Object {{ $_.name -eq '{asset}.sha256' }} | Select-Object -First 1; 'sha_url=' + $s.browser_download_url }} \
catch {{ 'error=' + $_.Exception.Message }}",
        repo = repo,
        asset = ASSET
    ))
}

/// PowerShell: завантажує інсталятор, звіряє SHA-256 з файлом `.sha256` із того ж релізу, друкує `ok=1` або `error=...`.
/// Адреси мають бути перевірені `valid_download_url`.
pub fn download_script(repo: &str, rel: &Release, dest: &str) -> Option<String> {
    if !valid_download_url(repo, &rel.url) || !valid_download_url(repo, &rel.sha_url) || dest.contains('\0') || dest.contains('\n') {
        return None;
    }
    Some(format!(
        "$ErrorActionPreference='Stop'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; \
try {{ $d = '{dest}'; Invoke-WebRequest -Uri '{url}' -OutFile $d -UseBasicParsing -TimeoutSec 600; \
$t = (Invoke-WebRequest -Uri '{sha}' -UseBasicParsing -TimeoutSec 30).Content; if ($t -is [byte[]]) {{ $t = [Text.Encoding]::UTF8.GetString($t) }}; \
$h = (($t -split '\\s+') | Where-Object {{ $_ }} | Select-Object -First 1).TrimStart([char]0xFEFF); \
$f = (Get-FileHash -LiteralPath $d -Algorithm SHA256).Hash; \
if ($h -ieq $f) {{ 'ok=1'; 'sha=' + $f }} else {{ Remove-Item -LiteralPath $d -Force; 'error=Контрольна сума не збігається, файл видалено' }} }} \
catch {{ 'error=' + $_.Exception.Message }}",
        dest = q(dest),
        url = rel.url,
        sha = rel.sha_url
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_versions() {
        assert_eq!(parse_build("v127"), Some(127));
        assert_eq!(parse_build("127"), Some(127));
        assert_eq!(parse_build("v1.2.130"), Some(130));
        assert_eq!(parse_build("latest"), None);
        assert_eq!(parse_build("v12a"), None);
        assert!(is_newer(127, "v128"));
        assert!(!is_newer(127, "v127"));
        assert!(!is_newer(127, "v100"));
        assert!(!is_newer(127, "beta"));
    }

    #[test]
    fn repo_and_url_validation() {
        assert!(valid_repo("apolon/apolon-boost"));
        for bad in ["", "a", "a/", "/b", "a/b/c", "a b/c", "a/b;c", "../x", "a/..", "a/b'c"] {
            assert!(!valid_repo(bad), "{bad}");
        }
        let repo = "apolon/boost";
        let ok = "https://github.com/apolon/boost/releases/download/v128/Apolon-boost-Setup.exe";
        assert!(valid_download_url(repo, ok));
        for bad in [
            "http://github.com/apolon/boost/releases/download/v1/x.exe",
            "https://evil.com/apolon/boost/releases/download/v1/x.exe",
            "https://github.com/other/boost/releases/download/v1/x.exe",
            "https://github.com/apolon/boost/releases/download/../x.exe",
            "https://github.com/apolon/boost/releases/download/v1/x'.exe",
            "https://github.com/apolon/boost/releases/download/v1/x y.exe",
            "https://github.com/apolon/boost/releases/download/v1/x$(calc).exe",
            "https://github.com/apolon/boost-extra/releases/download/v1/x.exe",
        ] {
            assert!(!valid_download_url(repo, bad), "{bad}");
        }
    }

    #[test]
    fn sha_files() {
        let h = "a".repeat(64);
        assert_eq!(parse_sha_file(&format!("{h}  Apolon-boost-Setup.exe\n")), Some(h.clone()));
        assert_eq!(parse_sha_file(&format!("\u{feff}{}", h.to_uppercase())), Some(h));
        assert_eq!(parse_sha_file("zzzz"), None);
        assert_eq!(parse_sha_file(""), None);
    }

    #[test]
    fn check_output() {
        let t = "tag=v128\nnotes=Нове: майстер\nurl=https://github.com/a/b/releases/download/v128/Apolon-boost-Setup.exe\nsha_url=https://github.com/a/b/releases/download/v128/Apolon-boost-Setup.exe.sha256\n";
        let r = parse_check(t).unwrap();
        assert_eq!(r.tag, "v128");
        assert!(r.url.ends_with("Setup.exe"));
        assert_eq!(parse_check("error=Not Found").unwrap_err(), "Not Found");
        assert!(parse_check("").is_err());
        assert_eq!(parse_check(&format!("tag=v1\nnotes={}", "ж".repeat(900))).unwrap().notes.chars().count(), 600);
    }

    #[test]
    fn scripts_are_built_only_from_valid_input() {
        assert!(check_script("bad repo").is_none());
        let s = check_script("a/b").unwrap();
        assert!(s.contains("repos/a/b/releases/latest") && s.contains(ASSET));
        let rel = Release { tag: "v2".into(), notes: String::new(), url: "https://github.com/a/b/releases/download/v2/Apolon-boost-Setup.exe".into(), sha_url: "https://github.com/a/b/releases/download/v2/Apolon-boost-Setup.exe.sha256".into() };
        let d = download_script("a/b", &rel, r"C:\Users\O'Neil\AppData\Local\Temp\x.exe").unwrap();
        assert!(d.contains("O''Neil") && d.contains("Get-FileHash"));
        let evil = Release { url: "https://evil.com/x.exe".into(), ..rel.clone() };
        assert!(download_script("a/b", &evil, "x").is_none());
        assert!(download_script("a/b", &rel, "x\ny").is_none());
    }
}
