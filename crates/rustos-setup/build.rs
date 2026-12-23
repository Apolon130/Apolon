// Збирає пакет із готових файлів RustOS, щоб вшити його в RustOS-Setup.exe.
// Теку проєкту (де лежить RustOS\ після Stage-RustOS.ps1) задає змінна RUSTOS_PAYLOAD_DIR.
// Без неї пакет порожній: `cargo build --workspace` усе одно проходить, але інсталятор нічого не поставить.
#[path = "src/payload.rs"]
mod payload;

use std::fs;
use std::path::{Path, PathBuf};

const EXES: &[&str] = &[
    "rust_win_shell.exe",
    "rustos_init.exe",
    "rustos_boost.exe",
    "rustos_games.exe",
    "rustos_diag.exe",
    "rustos_tweaks.exe",
    "rustos_center.exe",
    "rustos_hotkey.exe",
    "rustos_clean.exe",
    "rustos_startup.exe",
    "rustos_pagefile.exe",
];
const SCRIPTS: &[&str] = &["Install-RustOS.ps1", "Uninstall-RustOS.ps1", "Harden-RustOS-Acl.ps1", "Install-PresentMon.ps1", "Stop-RustOS.ps1", "Unlock-RustOS-Folder.ps1", "Update-Apolon.ps1"];

fn add_file(files: &mut Vec<(String, Vec<u8>)>, name: String, path: &Path) {
    match fs::read(path) {
        Ok(d) => files.push((name, d)),
        Err(e) => println!("cargo:warning=пропущено {}: {e}", path.display()),
    }
}

fn add_dir(files: &mut Vec<(String, Vec<u8>)>, prefix: &str, dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = format!("{prefix}/{}", e.file_name().to_string_lossy());
        if p.is_dir() {
            add_dir(files, &name, &p);
        } else {
            add_file(files, name, &p);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=RUSTOS_PAYLOAD_DIR");
    println!("cargo:rerun-if-changed=build.rs");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    if let Some(root) = std::env::var_os("RUSTOS_PAYLOAD_DIR").map(PathBuf::from) {
        let stage = root.join("RustOS");
        for e in EXES {
            let p = stage.join(e);
            println!("cargo:rerun-if-changed={}", p.display());
            if p.exists() {
                add_file(&mut files, format!("RustOS/{e}"), &p);
            } else {
                println!("cargo:warning=немає {} (запустіть Stage-RustOS.ps1)", p.display());
            }
        }
        add_file(&mut files, "RustOS/apolon.ico".to_string(), &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/apolon.ico"));
        add_dir(&mut files, "RustOS/fonts", &stage.join("fonts"));
        add_dir(&mut files, "RustOS/Setup", &stage.join("Setup"));
        for s in SCRIPTS {
            add_file(&mut files, format!("scripts/{s}"), &root.join("scripts").join(s));
        }
        add_file(&mut files, "setup/WindowsSetup.ps1".to_string(), &root.join("setup").join("WindowsSetup.ps1"));
        add_file(&mut files, "setup/Install-Apps.ps1".to_string(), &root.join("setup").join("Install-Apps.ps1"));
    }
    files.retain(|(n, _)| payload::safe_rel_path(n));
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("payload.bin");
    fs::write(out, payload::pack(&files)).expect("запис payload.bin");
}
