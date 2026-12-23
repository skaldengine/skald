//! Musterbogen: jede Oberfläche als kleine beleuchtete Fläche, ohne Grafikkarte. Zum Aussuchen.
use crate::Surface;
use glam::{Vec2, Vec3};
use skald_asset::make::st;

/// Farbe einer Stelle unter schrägem Licht von links oben, `n`: Kante des Ausschnitts in Punkten. Zeigt eine Kachel
pub fn sheet(s: &Surface, n: usize) -> Vec<[u8; 3]> {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    s.px.iter().for_each(|t| (lo, hi) = (lo.min(t.h), hi.max(t.h)));
    let deep = if hi > lo { s.depth / (hi - lo) } else { 0.0 };
    let at = |x: i64, y: i64| {
        let m = s.n as i64;
        &s.px[(y.rem_euclid(m) * m + x.rem_euclid(m)) as usize]
    };
    let step = s.size / s.n as f32;
    let light = Vec3::new(-0.55, -0.50, 0.67).normalize();
    let shade = |x: i64, y: i64, view: Vec3| {
        let t = at(x, y);
        let g = Vec2::new(at(x + 1, y).h - at(x - 1, y).h, at(x, y + 1).h - at(x, y - 1).h) * deep / (2.0 * step);
        let n = Vec3::new(-g.x, -g.y, 1.0).normalize();
        // Schatten in Vertiefungen, grob über drei Weiten
        let far = [3i64, 9, 24].map(|r| {
            let r = (r * s.n as i64 / 512).max(1);
            let round = [(r, 0), (-r, 0), (0, r), (0, -r)].map(|(a, b)| at(x + a, y + b).h);
            ((round.iter().sum::<f32>() / 4.0 - t.h) * deep / (r as f32 * step)).clamp(0.0, 1.0)
        });
        let open = 1.0 - 0.7 * (far[0] + far[1] + far[2]).min(1.0);
        let (nl, h) = (n.dot(light).max(0.0), (light + view).normalize());
        let a = (t.rough * t.rough).max(0.02);
        let d = n.dot(h).max(0.0).powi(2) * (a * a - 1.0) + 1.0;
        let gloss = (a * a / (std::f32::consts::PI * d * d)).min(14.0) * 0.25;
        let f0 = Vec3::splat(0.04).lerp(t.col, t.metal);
        // Umgebung: hell oben, dunkel unten
        let up = (view - 2.0 * view.dot(n) * n).y;
        let sky = 0.25 + 0.75 * st(-0.8 - a, 0.6 + a, up);
        let body = t.col * (1.0 - t.metal) * (nl * 0.95 + 0.30 * open);
        body + f0 * (gloss * nl * 2.2 + sky * open * 0.9) + Vec3::new(1.0, 0.45, 0.12) * t.mask * 0.8
    };
    // Vier Proben je Punkt
    let (k, m) = (s.n as f32 / n as f32, n as f32);
    let one = |i: usize| {
        let (x, y) = ((i % n) as f32, (i / n) as f32);
        let view = Vec3::new((0.5 - x / m) * 0.7, (0.5 - y / m) * 0.7, 1.0).normalize();
        let c = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
            .map(|(a, b)| shade(((x + a) * k) as i64, ((y + b) * k) as i64, view).min(Vec3::splat(2.0)));
        let c = c.iter().sum::<Vec3>() / 4.0;
        // Weiche Schulter statt ausgebrannter Stellen
        let c = c * 1.25 / (Vec3::ONE + c * 0.35);
        c.to_array().map(|v| (skald_asset::make::srgb(v.clamp(0.0, 1.0)) * 255.0 + 0.5) as u8)
    };
    (0..n * n).map(one).collect()
}
