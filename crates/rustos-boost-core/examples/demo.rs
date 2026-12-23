//! Демонстрація планування (без реальної системи): cargo run --example demo
use rustos_boost_core::*;

fn main() {
    let mk = |pid: u32, name: &str, start: u64| Proc {
        pid, name: name.into(), start, priority: Priority::Normal, eco: false, path: format!("C:\\Apps\\{name}"), affinity: 0b1111,
    };
    let procs = vec![
        mk(10, "chrome.exe", 1), mk(11, "chrome.exe", 2), mk(12, "chrome.exe", 3),
        mk(20, "Discord.exe", 4), mk(30, "Game.exe", 5), mk(40, "OneDrive.exe", 6), mk(50, "EasyAntiCheat.exe", 7),
    ];
    let svcs = vec![Svc { name: "wuauserv".into(), running: true }, Svc { name: "WSearch".into(), running: true }];
    for cfg in [ModeConfig::social(), ModeConfig::max()] {
        let p = plan(&cfg, &procs, &svcs, "balanced", "high-perf", Some("game.exe"));
        println!("--- режим «{}»: дій {}, пропущено {}", cfg.name, p.actions.len(), p.skipped.len());
        for a in &p.actions { println!("  {}", describe(a)); }
        for s in &p.skipped { println!("  пропущено: {} ({})", s.name, s.reason); }
    }
}
