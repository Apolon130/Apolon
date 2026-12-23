//! Демонстрація на синтетичних даних: cargo run --example demo
use rustos_diag_core::*;

fn main() {
    // 5 хвилин гри на ~60 FPS, 12 фризів
    let spikes: Vec<f64> = (1..=12).map(|i| i as f64 * 23.0).collect();
    let (mut frames, mut t, mut i) = (Vec::new(), 0.0f64, 0usize);
    while t < 300.0 {
        let ms = if i < spikes.len() && t >= spikes[i] { i += 1; 140.0 } else { 16.7 };
        frames.push(Frame { t, ms });
        t += ms as f64 / 1000.0;
    }
    let mut samples: Vec<Sample> = (0..=300).map(|t| Sample::idle(t as f64)).collect();
    for s in samples.iter_mut() {
        s.top_cpu = vec![("Game.exe".into(), 70.0)];
        s.ping_ms = Some(25.0);
    }
    // 9 із 12 фризів збігаються зі скануванням Defender, 2 з вкладкою браузера
    for (k, sp) in spikes.iter().enumerate() {
        let s = &mut samples[(*sp - 1.0) as usize];
        if k < 9 {
            s.disk_latency_ms = 180.0;
            s.top_disk = vec![("MsMpEng.exe".into(), 90.0)];
        } else if k < 11 {
            s.top_cpu.push(("chrome.exe".into(), 55.0));
        }
    }
    let rep = analyze(&samples, &frames, &[spikes[11] + 0.7], Some("game.exe"), &Config::default());
    println!("{}", render_text(&rep));
}
