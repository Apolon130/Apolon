//! Кільце стану BOOST для Головної (малюється painter-ом, без зовнішніх залежностей).

use super::*;
use eframe::egui::{Align2, FontId, Pos2, Sense, Shape};

const CYAN: Color32 = Color32::from_rgb(0x5E, 0xE6, 0xD8);

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// Точки дуги: `n` сегментів від кута `a0` на `sweep` радіан (0 = праворуч, за годинниковою стрілкою).
pub(super) fn arc_points(c: Pos2, r: f32, a0: f32, sweep: f32, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let a = a0 + sweep * i as f32 / n as f32;
            Pos2::new(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

/// Кільце діаметром `size`; усередині `title` і `sub`. Повертає відгук для кліку по всьому кільцю.
pub(super) fn boost_ring(ui: &mut egui::Ui, on: bool, title: &str, sub: &str, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let k = ui.ctx().animate_bool_with_time(resp.id.with("ring"), on, 0.5);
    let c = rect.center();
    let r = size * 0.5 - 14.0;
    let p = ui.painter();
    let acc = c_accent();
    // Свічення навколо кільця: кілька напівпрозорих товстих ліній.
    for i in 0..6 {
        let w = 6.0 + i as f32 * 5.0;
        let a = (22.0 * k / (1.0 + i as f32 * 0.7)) as u8;
        p.add(Shape::circle_stroke(c, r, Stroke::new(w, acc.gamma_multiply(a as f32 / 255.0))));
    }
    // Тло кільця.
    p.add(Shape::circle_stroke(c, r, Stroke::new(8.0, c_border())));
    // Дуга: градієнт акцент → бірюзовий, довжина росте при вмиканні.
    let sweep = std::f32::consts::TAU * (0.04 + 0.96 * k);
    let n = 90;
    let start = -std::f32::consts::FRAC_PI_2;
    let pts = arc_points(c, r, start, sweep, n);
    for (i, w) in pts.windows(2).enumerate() {
        let t = i as f32 / n as f32;
        let col = mix(mix(c_faint(), acc, k), mix(c_faint(), CYAN, k), t);
        p.add(Shape::line_segment([w[0], w[1]], Stroke::new(8.0, col)));
    }
    // Крапка стану й тексти.
    let dot = if on { Color32::from_rgb(0x4A, 0xDE, 0x80) } else { OFF_DOT };
    p.circle_filled(Pos2::new(c.x, c.y - size * 0.22), 5.0, dot);
    p.text(Pos2::new(c.x, c.y - 4.0), Align2::CENTER_CENTER, title, FontId::proportional(size * 0.085), if on { c_text() } else { c_muted() });
    p.text(Pos2::new(c.x, c.y + size * 0.1), Align2::CENTER_CENTER, sub, FontId::proportional(12.0), c_faint());
    if k > 0.0 && k < 1.0 {
        ui.ctx().request_repaint();
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Кільце-показник: заповнена частка `frac` (0..1) з градієнтною дугою; усередині `title` (великий) і `sub`.
pub(super) fn gauge(ui: &mut egui::Ui, frac: f32, title: &str, sub: &str, size: f32) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let k = ui.ctx().animate_value_with_time(resp.id.with("gauge"), frac.clamp(0.0, 1.0), 0.4);
    let c = rect.center();
    let r = size * 0.5 - 12.0;
    let p = ui.painter();
    p.add(Shape::circle_stroke(c, r, Stroke::new(10.0, c_border())));
    if k > 0.005 {
        let n = 90;
        let pts = arc_points(c, r, -std::f32::consts::FRAC_PI_2, std::f32::consts::TAU * k.min(0.9999), n);
        for (i, w) in pts.windows(2).enumerate() {
            let col = mix(c_accent(), CYAN, i as f32 / n as f32);
            p.add(Shape::line_segment([w[0], w[1]], Stroke::new(10.0, col)));
        }
    }
    p.text(Pos2::new(c.x, c.y - 6.0), Align2::CENTER_CENTER, title, FontId::proportional(size * 0.17), c_text());
    p.text(Pos2::new(c.x, c.y + size * 0.13), Align2::CENTER_CENTER, sub, FontId::proportional(12.0), c_faint());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arc_has_n_plus_one_points_on_radius() {
        let pts = arc_points(Pos2::new(10.0, 10.0), 5.0, 0.0, std::f32::consts::PI, 8);
        assert_eq!(pts.len(), 9);
        for q in pts {
            let d = ((q.x - 10.0).powi(2) + (q.y - 10.0).powi(2)).sqrt();
            assert!((d - 5.0).abs() < 1e-3);
        }
    }
}
