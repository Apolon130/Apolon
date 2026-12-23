//! Реєстр через reg.exe: без залежностей і без unsafe. Англійські імена типів (REG_DWORD,
//! REG_SZ) у виводі reg.exe не локалізуються.

use crate::{Hive, RegVal, Registry};
use std::process::Command;

pub struct RegExe;

fn full(hive: Hive, key: &str) -> String {
    format!("{}\\{}", hive.tag(), key)
}

fn run(args: &[&str]) -> Result<std::process::Output, String> {
    let mut c = Command::new("reg");
    c.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.output().map_err(|e| format!("reg.exe: {e}"))
}

fn fail(o: &std::process::Output) -> String {
    let t = format!("{} {}", String::from_utf8_lossy(&o.stdout).trim(), String::from_utf8_lossy(&o.stderr).trim());
    format!("reg.exe код {:?}: {}", o.status.code(), t.chars().take(160).collect::<String>())
}

/// Розбирає вивід `reg query <key> /v <name>`; None, якщо значення не знайдено.
pub fn parse_query(out: &str) -> Option<RegVal> {
    for line in out.lines() {
        let l = line.trim_start();
        let Some(pos) = l.find("    REG_") else { continue };
        let rest = &l[pos + 4..];
        let (ty, data) = match rest.find("    ") {
            Some(i) => (&rest[..i], rest[i..].trim()),
            None => (rest.trim(), ""),
        };
        return match ty {
            "REG_DWORD" => {
                let h = data.trim_start_matches("0x").trim_start_matches("0X");
                u32::from_str_radix(h, 16).ok().map(RegVal::Dword)
            }
            "REG_SZ" => Some(RegVal::Sz(data.to_string())),
            _ => None,
        };
    }
    None
}

impl Registry for RegExe {
    fn get(&self, hive: Hive, key: &str, name: &str) -> Result<Option<RegVal>, String> {
        let o = run(&["query", &full(hive, key), "/v", name])?;
        if !o.status.success() {
            // Код 1: значення чи ключа немає (так reg.exe повідомляє й про відсутність).
            return Ok(None);
        }
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        match parse_query(&text) {
            Some(v) => Ok(Some(v)),
            None => Err("тип значення не підтримується (не DWORD/SZ)".into()),
        }
    }

    fn set(&mut self, hive: Hive, key: &str, name: &str, v: &RegVal) -> Result<(), String> {
        let (ty, data) = match v {
            RegVal::Dword(n) => ("REG_DWORD", n.to_string()),
            RegVal::Sz(s) => ("REG_SZ", s.clone()),
        };
        let o = run(&["add", &full(hive, key), "/v", name, "/t", ty, "/d", &data, "/f"])?;
        if o.status.success() { Ok(()) } else { Err(fail(&o)) }
    }

    fn delete(&mut self, hive: Hive, key: &str, name: &str) -> Result<(), String> {
        let o = run(&["delete", &full(hive, key), "/v", name, "/f"])?;
        // Значення вже немає: для відкату це успіх.
        if o.status.success() || self.get(hive, key, name).map(|v| v.is_none()).unwrap_or(false) { Ok(()) } else { Err(fail(&o)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dword_sz_and_names_with_spaces() {
        assert_eq!(parse_query("\r\nHKEY_X\\Y\r\n    GPU Priority    REG_DWORD    0x8\r\n\r\n"), Some(RegVal::Dword(8)));
        assert_eq!(parse_query("    NetworkThrottlingIndex    REG_DWORD    0xffffffff"), Some(RegVal::Dword(u32::MAX)));
        assert_eq!(parse_query("    MenuShowDelay    REG_SZ    400"), Some(RegVal::Sz("400".into())));
        assert_eq!(parse_query("    Scheduling Category    REG_SZ    High"), Some(RegVal::Sz("High".into())));
        assert_eq!(parse_query("    Empty    REG_SZ    "), Some(RegVal::Sz(String::new())));
        assert_eq!(parse_query("    Bin    REG_BINARY    0102"), None);
        assert_eq!(parse_query(""), None);
    }
}
