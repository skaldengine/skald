//! Merkmale eines Augenblicks: wo die Füße sind, wie schnell sie und die Hüfte sich bewegen, und wohin es weitergeht.
use super::{AHEAD, BODY, WIDTH};
use crate::anim::motion::{BoneClip, ball};
use glam::Vec3;
use skald_asset::motion::{BonePose, Spot};

pub type Row = [f32; WIDTH];

/// Stelle und Blickrichtung zu den Zeitpunkten aus [`AHEAD`] eintragen
pub fn write_path(r: &mut Row, at: [Spot; 3]) {
    for (k, s) in at.iter().enumerate() {
        (r[BODY + k * 2], r[BODY + k * 2 + 1]) = (s.pos.x, s.pos.z);
        (r[BODY + 6 + k * 2], r[BODY + 7 + k * 2]) = (-s.yaw.sin(), -s.yaw.cos());
    }
}
/// Alle Augenblicke einer Aufnahme
pub fn rows(c: &BoneClip) -> Vec<Row> {
    let (n, dt) = (c.take.frames, 1.0 / c.take.rate);
    let last = c.len();
    let mut p = BonePose::default();
    // Füße und Hüfte, gesehen von der Stelle der Figur
    let mut at = |t: f32| {
        c.sample(t, &mut p);
        [ball(&c.skel, &p, 0), ball(&c.skel, &p, 1), p.root]
    };
    (0..n)
        .map(|i| {
            let t = i as f32 * dt;
            // Am Ende einer einmaligen Aufnahme rückwärts messen
            let back = !c.take.looped && i + 1 >= n;
            let (a, b) = if back { (t - dt, t) } else { (t, t + dt) };
            let (now, x, y) = (at(t), at(a), at(b));
            let way = c.travel(a, b);
            let speed = |k: usize| (way.pos + way.turn() * y[k] - x[k]) / dt;
            let mut r = [0.0; WIDTH];
            let mut put = |k: usize, v: Vec3| r[k..k + 3].copy_from_slice(&v.to_array());
            for (k, v) in [now[0], now[1], speed(0), speed(1), speed(2)].into_iter().enumerate() {
                put(k * 3, v);
            }
            write_path(&mut r, AHEAD.map(|h| ahead(c, t, h, last)));
            r
        })
        .collect()
}
/// Stelle in `h` Sekunden. Hinter dem Ende einer einmaligen Aufnahme geht es mit dem letzten Tempo geradeaus weiter.
fn ahead(c: &BoneClip, t: f32, h: f32, last: f32) -> Spot {
    if c.take.looped || t + h <= last {
        return c.travel(t, t + h);
    }
    let s = c.travel(t, last);
    let end = c.travel((last - 0.1).max(0.0), last);
    let speed = end.pos / 0.1f32.min(last).max(1e-3);
    s.then(Spot { pos: speed * (t + h - last), yaw: 0.0 })
}
