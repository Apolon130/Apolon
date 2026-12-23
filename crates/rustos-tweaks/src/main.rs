//! rustos_tweaks: профіль оптимізацій із відкатом.
//!   rustos_tweaks list
//!   rustos_tweaks plan   [--groups safe,ui,input,system,svc,exp]
//!   rustos_tweaks apply  [--groups ...]
//!   rustos_tweaks revert
//!   rustos_tweaks status

use rustos_tweaks::regexe::RegExe;
use rustos_tweaks::{apply, catalog, revert, Group, Journal, Registry, Report};
use std::path::PathBuf;

fn journal_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("RustOS").join("tweaks-journal.txt")
}

fn load(p: &PathBuf) -> Journal {
    std::fs::read_to_string(p).map(|t| Journal::from_text(&t)).unwrap_or_default()
}

fn save(p: &PathBuf, j: &Journal) {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    // Спершу пишемо поруч, потім підміняємо: обрив на півслові не псує журнал.
    let tmp = p.with_extension("tmp");
    if std::fs::write(&tmp, j.to_text()).is_ok() {
        let _ = std::fs::rename(&tmp, p);
    }
}

fn parse_groups(args: &[String]) -> Result<Vec<Group>, String> {
    let mut it = args.iter();
    let mut groups = vec![Group::Safe];
    while let Some(a) = it.next() {
        match a.as_str() {
            "--groups" => {
                let v = it.next().ok_or("--groups потребує значення")?;
                groups.clear();
                for part in v.split(',') {
                    groups.push(Group::parse(part).ok_or(format!("невідома група «{part}» (safe, ui, input, system, svc, exp)"))?);
                }
            }
            other => return Err(format!("невідомий параметр {other}")),
        }
    }
    Ok(groups)
}

fn print_report(r: &Report, verb: &str) {
    for c in &r.changed {
        println!("  [{verb}] {c}");
    }
    for a in &r.already {
        println!("  [вже так] {a}");
    }
    for (t, e) in &r.failed {
        println!("  [ПОМИЛКА] {t}: {e}");
    }
}

fn run() -> Result<i32, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };
    let jp = journal_path();
    match cmd {
        "list" => {
            for t in catalog() {
                println!("{:<8} {:<14} {}", t.group.name(), t.id, t.title);
            }
            Ok(0)
        }
        "plan" => {
            let groups = parse_groups(rest)?;
            let reg = RegExe;
            println!("ПЛАН (нічого не змінено):");
            for t in catalog().iter().filter(|t| groups.contains(&t.group)) {
                let cur = reg.get(t.hive, t.key, t.name).ok().flatten();
                let now = cur.map(|v| v.to_string()).unwrap_or_else(|| "(немає)".into());
                let mark = if now == t.value.to_string() { "вже так" } else { "змінить" };
                println!("  [{mark}] {}: {} -> {}", t.title, now, t.value);
            }
            Ok(0)
        }
        "apply" => {
            let groups = parse_groups(rest)?;
            let mut reg = RegExe;
            let mut j = load(&jp);
            let p = jp.clone();
            let r = apply(&mut reg, &groups, &mut j, &mut |j| save(&p, j));
            print_report(&r, "змінено");
            println!("Журнал відкату: {}", jp.display());
            Ok(if r.failed.is_empty() { 0 } else { 2 })
        }
        "revert" => {
            let mut reg = RegExe;
            let mut j = load(&jp);
            if j.entries.is_empty() {
                println!("Нічого відкочувати: журнал порожній.");
                return Ok(0);
            }
            let p = jp.clone();
            let r = revert(&mut reg, &mut j, &mut |j| save(&p, j));
            print_report(&r, "повернено");
            if !r.failed.is_empty() {
                println!("Частину не повернуто (ймовірно, потрібні права адміністратора). Запустіть ще раз від імені адміністратора.");
            }
            Ok(if r.failed.is_empty() { 0 } else { 2 })
        }
        "status" => {
            let j = load(&jp);
            println!("Застосовано змін, які можна відкотити: {}", j.entries.len());
            for e in &j.entries {
                println!("  {} ({}\\{} \\ {})", e.id, e.hive.tag(), e.key, e.name);
            }
            Ok(0)
        }
        _ => Err("Використання: rustos_tweaks <list|plan|apply|revert|status> [--groups safe,ui,input,system,svc,exp]".into()),
    }
}

fn main() {
    match run() {
        Ok(c) => std::process::exit(c),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
