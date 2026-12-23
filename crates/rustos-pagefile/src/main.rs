//! rustos_pagefile: помічник із файлом підкачки.
//!   rustos_pagefile status                 показати поточні налаштування й рекомендацію
//!   rustos_pagefile apply [--size МБ]      виставити фіксований розмір (адміністратор, діє після перезавантаження)
//!   rustos_pagefile revert                 повернути те, що було до apply
//! `--pause` у кінці чекає Enter (для вікна, яке відкрито з Центру).
use rustos_pagefile::*;
use std::path::PathBuf;

fn journal_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("RustOS");
    let _ = std::fs::create_dir_all(&base);
    base.join("pagefile-prev.txt")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pause = args.iter().any(|a| a == "--pause");
    let size = args.iter().position(|a| a == "--size").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<u32>().ok());
    let code = match args.first().map(String::as_str) {
        Some("status") => {
            print!("{}", status_text(&RealSys));
            0
        }
        Some("apply") => match apply(&RealSys, &journal_path(), size) {
            Ok(m) => {
                println!("{m}");
                0
            }
            Err(e) => {
                eprintln!("Помилка: {e}");
                1
            }
        },
        Some("revert") => match revert(&RealSys, &journal_path()) {
            Ok(m) => {
                println!("{m}");
                0
            }
            Err(e) => {
                eprintln!("Помилка: {e}");
                1
            }
        },
        _ => {
            eprintln!("Команди: status | apply [--size МБ] | revert  (додайте --pause, щоб вікно не закривалось)");
            2
        }
    };
    if pause {
        println!("\nНатисніть Enter, щоб закрити…");
        let mut s = String::new();
        let _ = std::io::stdin().read_line(&mut s);
    }
    std::process::exit(code);
}
