//! rustos_startup: менеджер автозапуску.
//!   rustos_startup list [--tsv]        показати записи
//!   rustos_startup disable <id>        вимкнути (id = джерело|назва, наприклад hkcu|OneDrive)
//!   rustos_startup enable  <id>        увімкнути знову
//! Нічого не видаляє: як у Диспетчері завдань, змінюється лише позначка «вимкнено».
use rustos_startup::*;
use std::collections::HashMap;

fn tasklist_mem() -> HashMap<String, f32> {
    match std::process::Command::new("tasklist").args(["/fo", "csv", "/nh"]).output() {
        Ok(o) => parse_tasklist_csv(&String::from_utf8_lossy(&o.stdout)),
        Err(_) => HashMap::new(),
    }
}

fn clean(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("list") => {
            let tsv = args.iter().any(|a| a == "--tsv");
            let mut entries = list(&RegExe, &tasklist_mem());
            entries.sort_by(|a, b| b.mem_mb.unwrap_or(0.0).partial_cmp(&a.mem_mb.unwrap_or(0.0)).unwrap_or(std::cmp::Ordering::Equal));
            for e in &entries {
                if tsv {
                    println!(
                        "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        clean(&e.id()),
                        e.enabled as u8,
                        clean(&e.name),
                        clean(&e.command),
                        e.mem_mb.map(|m| format!("{m:.0}")).unwrap_or_default(),
                        e.hint.key(),
                        clean(&e.note)
                    );
                } else {
                    let mem = e.mem_mb.map(|m| format!("{m:.0} МБ")).unwrap_or_else(|| "не запущено".into());
                    println!("[{}] {:<28} {:>10}  {}", if e.enabled { "увімкн." } else { "вимкн. " }, e.name, mem, e.note);
                }
            }
            0
        }
        Some(cmd @ ("enable" | "disable")) => match args.get(1) {
            Some(id) => match set_enabled(&RegExe, id, cmd == "enable") {
                Ok(m) => {
                    println!("{m}");
                    0
                }
                Err(e) => {
                    eprintln!("Помилка: {e}");
                    1
                }
            },
            None => {
                eprintln!("Потрібен ідентифікатор: {cmd} <джерело|назва>");
                2
            }
        },
        _ => {
            eprintln!("Команди: list [--tsv] | enable <id> | disable <id>");
            2
        }
    };
    std::process::exit(code);
}
