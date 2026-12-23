//! rustos_clean: безпечний очисник.
//!   rustos_clean list                          категорії, які вміє чистити
//!   rustos_clean scan  [--cats a,b | --all]    скільки звільниться (нічого не видаляє)
//!   rustos_clean clean [--cats a,b | --all] --yes   видаляє; без --yes працює як scan
//! Додатково `--tsv`: машинний вивід `id<TAB>файлів<TAB>байтів<TAB>пропущено_зайнятих<TAB>назва` для Центру.

use rustos_clean::{catalog, fmt_bytes, run_category, Category, Stats};
use std::path::PathBuf;

fn log(line: &str) {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("RustOS");
    let _ = std::fs::create_dir_all(&base);
    let p = base.join("clean.log");
    if std::fs::metadata(&p).map(|m| m.len() > 100_000).unwrap_or(false) {
        let _ = std::fs::remove_file(&p);
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "[{secs}] {line}");
    }
}

struct Opts {
    cats: Option<Vec<String>>,
    all: bool,
    yes: bool,
    tsv: bool,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts { cats: None, all: false, yes: false, tsv: false };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--cats" => o.cats = Some(it.next().ok_or("--cats потребує значення")?.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()),
            "--all" => o.all = true,
            "--yes" => o.yes = true,
            "--tsv" => o.tsv = true,
            other => return Err(format!("невідомий параметр {other}")),
        }
    }
    Ok(o)
}

fn select(o: &Opts) -> Result<Vec<Category>, String> {
    let all = catalog();
    if let Some(ids) = &o.cats {
        let mut out = Vec::new();
        for id in ids {
            match all.iter().find(|c| c.id == id) {
                Some(c) => out.push(c.clone()),
                None => return Err(format!("невідома категорія «{id}». Дивіться: rustos_clean list")),
            }
        }
        return Ok(out);
    }
    Ok(all.into_iter().filter(|c| o.all || c.default_on).collect())
}

fn run() -> Result<i32, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };
    match cmd {
        "list" => {
            for c in catalog() {
                println!(
                    "{:<10} {} {}{}\n           {}",
                    c.id,
                    if c.default_on { "[типово]" } else { "[вручну]" },
                    c.title,
                    if c.needs_admin { " (потрібен адміністратор)" } else { "" },
                    c.note
                );
            }
            Ok(0)
        }
        "scan" | "clean" => {
            let o = parse(rest)?;
            let cats = select(&o)?;
            let really = cmd == "clean" && o.yes;
            if cmd == "clean" && !o.yes && !o.tsv {
                println!("Це лише перегляд: нічого не видалено. Щоб видалити, додайте --yes.");
            }
            let mut total = Stats::default();
            for c in &cats {
                let st = run_category(c, !really);
                if o.tsv {
                    println!("{}\t{}\t{}\t{}\t{}", c.id, st.files, st.bytes, st.failed + st.young, c.title);
                } else {
                    println!(
                        "{:<10} {:>7} файлів  {:>10}{}  {}",
                        c.id,
                        st.files,
                        fmt_bytes(st.bytes),
                        if st.failed + st.young > 0 { format!("  (пропущено: {})", st.failed + st.young) } else { String::new() },
                        c.title
                    );
                }
                total.files += st.files;
                total.bytes += st.bytes;
                total.failed += st.failed;
                total.young += st.young;
            }
            if !o.tsv {
                println!("{}", "-".repeat(60));
                println!("{} {} файлів, {}", if really { "Видалено:" } else { "Можна звільнити:" }, total.files, fmt_bytes(total.bytes));
            }
            if really {
                let names: Vec<&str> = cats.iter().map(|c| c.id).collect();
                log(&format!("видалено {} файлів, {} ({})", total.files, fmt_bytes(total.bytes), names.join(",")));
            }
            Ok(0)
        }
        _ => Err("Використання: rustos_clean <list|scan|clean> [--cats a,b | --all] [--yes] [--tsv]".into()),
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
