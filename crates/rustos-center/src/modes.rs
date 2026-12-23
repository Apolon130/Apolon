//! «Який режим вам підходить»: порівнює середні показники сеансів у різних режимах BOOST і називає найкращий, коли дані це дозволяють.

use super::*;

/// Мінімум сеансів у режимі, щоб його можна було порівнювати.
const MIN_SESSIONS: usize = 3;

#[derive(Debug)]
pub(super) struct Pick {
    pub name: &'static str,
    pub reasons: Vec<&'static str>,
}

/// Рядок `Err` пояснює, чому висновку поки немає.
pub(super) fn pick_mode(groups: &[(&'static str, Agg)]) -> Result<Pick, String> {
    let g: Vec<&(&'static str, Agg)> = groups.iter().filter(|(_, a)| a.n >= MIN_SESSIONS).collect();
    if g.len() < 2 {
        let need: Vec<String> = groups.iter().filter(|(_, a)| a.n < MIN_SESSIONS).map(|(n, a)| format!("{n}: ще {}", MIN_SESSIONS - a.n)).collect();
        return Err(if groups.len() < 2 {
            format!("Для порівняння потрібні сеанси хоча б у двох режимах (по {MIN_SESSIONS}+ від двох хвилин).")
        } else {
            format!("Замало сеансів для висновку ({}).", need.join(", "))
        });
    }
    let mut pts = vec![0u32; g.len()];
    let mut why: Vec<Vec<&'static str>> = vec![Vec::new(); g.len()];
    // (назва, значення, більше = краще, мінімальна відчутна різниця відносно, вага)
    let metrics: [(&'static str, Vec<Option<f32>>, bool, f32, u32); 6] = [
        ("рідше фризи", g.iter().map(|(_, a)| a.freezes_known.then_some(a.freezes_per_10min)).collect(), false, 0.0, 3),
        ("вищий 1% FPS", g.iter().map(|(_, a)| a.low1).collect(), true, 0.05, 3),
        ("вищий середній FPS", g.iter().map(|(_, a)| a.fps).collect(), true, 0.05, 2),
        ("більше вільної пам'яті", g.iter().map(|(_, a)| Some(a.mem_min)).collect(), true, 0.15, 2),
        ("менше підвантажень з диска", g.iter().map(|(_, a)| a.faults).collect(), false, 0.2, 1),
        ("менше навантаження на процесор", g.iter().map(|(_, a)| Some(a.cpu)).collect(), false, 0.05, 1),
    ];
    for (label, vals, higher, rel, w) in metrics {
        if vals.iter().any(|v| v.is_none()) {
            continue;
        }
        let v: Vec<f32> = vals.iter().map(|x| x.unwrap()).collect();
        let (mut best, mut worst) = (0, 0);
        for i in 0..v.len() {
            if (higher && v[i] > v[best]) || (!higher && v[i] < v[best]) {
                best = i;
            }
            if (higher && v[i] < v[worst]) || (!higher && v[i] > v[worst]) {
                worst = i;
            }
        }
        let diff = (v[best] - v[worst]).abs();
        let base = v[worst].abs().max(1.0);
        let big = if label == "рідше фризи" { diff >= 0.5 } else { diff / base >= rel };
        if big {
            pts[best] += w;
            why[best].push(label);
        }
    }
    let mut order: Vec<usize> = (0..g.len()).collect();
    order.sort_by(|a, b| pts[*b].cmp(&pts[*a]));
    let (top, second) = (order[0], order[1]);
    if pts[top] < 3 || pts[top] == pts[second] {
        return Err("Різниця між режимами за вашими записами не видна: лишайте найпростіший (або «Без BOOST»).".into());
    }
    Ok(Pick { name: g[top].0, reasons: why[top].clone() })
}

impl App {
    pub(super) fn pick_mode_line(&self, game: &str) -> String {
        let table = mode_table(&self.sessions, game);
        match pick_mode(&table) {
            Ok(p) => format!("Найкраще за вашими записами: {} ({}).", p.name, p.reasons.join(", ")),
            Err(e) => e,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agg(n: usize, mem_min: f32, cpu: f32, freezes: f32, low1: f32) -> Agg {
        Agg { n, mem_min, mem_avg: mem_min * 2.0, cpu, freezes_per_10min: freezes, freezes_known: true, fps: Some(low1 * 2.0), low1: Some(low1), faults: Some(50.0), disk_ms: None }
    }

    #[test]
    fn needs_enough_sessions() {
        assert!(pick_mode(&[("Без BOOST", agg(5, 500.0, 80.0, 3.0, 30.0))]).is_err());
        let e = pick_mode(&[("Без BOOST", agg(5, 500.0, 80.0, 3.0, 30.0)), ("Ультра", agg(1, 900.0, 70.0, 1.0, 45.0))]).unwrap_err();
        assert!(e.contains("Ультра: ще 2"), "{e}");
    }

    #[test]
    fn picks_clearly_better_mode() {
        let p = pick_mode(&[("Без BOOST", agg(4, 300.0, 90.0, 4.0, 30.0)), ("Максимум", agg(3, 700.0, 80.0, 1.0, 42.0)), ("Ультра", agg(3, 650.0, 78.0, 2.0, 38.0))]).unwrap();
        assert_eq!(p.name, "Максимум");
        assert!(p.reasons.contains(&"рідше фризи"));
    }

    #[test]
    fn says_no_difference_when_close() {
        let r = pick_mode(&[("Без BOOST", agg(4, 500.0, 80.0, 1.0, 40.0)), ("Максимум", agg(4, 510.0, 80.0, 1.2, 41.0))]);
        assert!(r.is_err());
    }
}
