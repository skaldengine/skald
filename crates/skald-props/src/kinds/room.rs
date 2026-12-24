//! Möbel: Tisch, Stuhl, Hocker, Bank, Bett, Regal, Schrank.
use super::store::lid;
use crate::{
    cut::Cut,
    form::curve,
    kit::{Kit, Solid, row, times},
};
use glam::{Affine3A, Quat, Vec3};
use skald_asset::make::fbm;
use std::f32::consts::FRAC_PI_2;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
const CORNERS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// Platte aus Brettern längs x, Oberkante bei `y`
fn top(k: &mut Kit, x: f32, z: f32, y: f32, thick: f32, wide: f32) {
    let n = times(z * 2.0, wide);
    for at in row(n, z) {
        let (dx, dy, turn) = (k.s() * 0.004, k.s() * 0.001, k.lean(0.15));
        let half = V(x, thick * 0.5, z / n as f32 - 0.0008);
        k.tilt("timber", V(dx, y - thick * 0.5 + dy, at), half, turn, k.wood().round(0.006));
    }
}
pub fn table(k: &mut Kit) {
    let (h, y, c) = (k.size * 0.5, k.size.y, k.wood());
    let (thick, leg) = (0.036, 0.034 + 0.008 * k.size.x);
    top(k, h.x, h.z, y, thick, 0.19);
    let (x, z, high) = (h.x - 0.09 - leg, h.z - 0.07 - leg, y - thick);
    for (sx, sz) in CORNERS {
        let at = Affine3A::from_translation(V(sx * x, high * 0.5, sz * z));
        // Unten sind die Beine schlanker
        k.body("timber", V(leg, high * 0.5, leg), c, at, |p| {
            let w = 0.80 + 0.20 * ((p.y / high + 0.5) * 1.6).min(1.0);
            V(p.x * w, p.y, p.z * w)
        });
        k.solid_box(V(sx * x, (y - 0.12) * 0.5, sz * z), V(leg, (y - 0.12) * 0.5, leg));
    }
    for s in [-1.0, 1.0] {
        k.bar("timber", V(0.0, high - 0.05, s * z), V(x - leg, 0.05, 0.012), c);
        k.bar("timber", V(s * x, high - 0.05, 0.0), V(0.012, 0.05, z - leg), c);
        k.bar("timber", V(s * x, 0.16, 0.0), V(0.018, 0.028, z - leg * 0.8), c);
    }
    k.bar("timber", V(0.0, 0.165, 0.0), V(x, 0.022, 0.03), c);
    k.solid_box(V(0.0, y - 0.06, 0.0), V(h.x, 0.06, h.z));
}
/// Runder Tisch auf einem gedrehten Fuß
pub fn table_round(k: &mut Kit) {
    let (r, y, c) = (k.size.x * 0.5, k.size.y, k.wood().round(0.006));
    let n = times(r * 2.0, 0.17).max(3);
    lid(k, "timber", y, r, 0.034, n);
    k.bar("timber", V(0.0, y - 0.05, 0.0), V(r * 0.72, 0.018, 0.04), c);
    let line =
        [(0.0, 0.10), (0.055, 0.10), (0.075, 0.18), (0.05, 0.26), (0.038, 0.5), (0.06, 0.72), (0.05, 0.9), (0.0, 0.9)];
    k.spin("timber", &line.map(|(a, t)| (a, t * (y - 0.03))), c.rough(0.001).cell(0.03));
    for i in 0..3 {
        k.turned(i as f32 * 120.0 + 30.0, |k| {
            let (a, b) = (V(0.03, y * 0.22, 0.0), V(r * 0.30, y * 0.17, 0.0));
            k.rod("timber", &curve(&[(a, 0.032), (b, 0.028), (V(r * 0.66, 0.026, 0.0), 0.026)], 6), c);
        });
    }
    k.solid(Solid::Round(V(0.0, y - 0.02, 0.0), r, 0.02));
    k.solid(Solid::Round(V(0.0, y * 0.5, 0.0), 0.08, y * 0.5));
}
/// Stuhl mit Sprossenlehne, er schaut nach −z
pub fn chair(k: &mut Kit) {
    let (h, c, leg) = (k.size * 0.5, k.wood(), 0.019);
    let seat = k.size.y * 0.5;
    let (x, z) = (h.x - leg - 0.006, h.z - leg - 0.01);
    top(k, h.x, h.z, seat, 0.024, 0.15);
    for s in [-1.0, 1.0] {
        k.pole("timber", V(s * x * 0.97, 0.0, -z), V(s * x, seat - 0.02, -z), leg, c);
        // Hinten laufen die Beine in die Lehne weiter und biegen sich zurück
        let back = [
            (V(s * x * 0.97, 0.0, z + 0.03), leg),
            (V(s * x, seat, z - 0.012), leg * 1.05),
            (V(s * x, k.size.y, z + 0.035), leg * 0.85),
        ];
        k.rod("timber", &curve(&back, 7), c);
        for y in [0.32, 0.52] {
            k.pole("timber", V(s * x, seat * y, -z), V(s * x, seat * y, z), 0.011, c);
        }
    }
    k.pole("timber", V(-x, seat * 0.42, 0.0), V(x, seat * 0.42, 0.0), 0.011, c);
    for t in [0.36, 0.64, 0.92] {
        let (y, dz) = (seat + (k.size.y - seat) * t, 0.04 * t * t);
        let at = Affine3A::from_translation(V(0.0, y, z - 0.008 + dz));
        k.body("timber", V(x, 0.032, 0.007), c, at, |p| {
            let u = p.x / x;
            V(p.x, p.y * (1.0 + 0.25 * (1.0 - u * u)), p.z + 0.028 * (1.0 - u * u))
        });
    }
    k.solid_box(V(0.0, seat * 0.5, 0.0), V(h.x, seat * 0.5, h.z));
    k.solid_box(V(0.0, seat + (k.size.y - seat) * 0.5, z + 0.01), V(h.x, (k.size.y - seat) * 0.5, 0.03));
}
/// Dreibeiniger Hocker
pub fn stool(k: &mut Kit) {
    let (r, y) = (k.size.x * 0.5, k.size.y);
    lid(k, "timber", y, r, 0.036, 2);
    for i in 0..3 {
        let c = k.wood();
        k.turned(i as f32 * 120.0, |k| {
            k.rod("timber", &[(V(r * 0.95, 0.0, 0.0), 0.014), (V(r * 0.5, y - 0.02, 0.0), 0.021)], c);
        });
    }
    k.solid(Solid::Round(V(0.0, y * 0.5, 0.0), r, y * 0.5));
}
/// Bank aus einer dicken Bohle
pub fn bench(k: &mut Kit) {
    let (h, y, c) = (k.size * 0.5, k.size.y, k.wood());
    let turn = k.lean(0.3);
    k.tilt("timber", V(0.0, y - 0.025, 0.0), V(h.x, 0.025, h.z), turn, c.round(0.010));
    for s in [-1.0, 1.0] {
        let x = s * (h.x - 0.22);
        for e in [-1.0, 1.0] {
            let (foot, head) = (V(x + s * 0.06, 0.0, e * (h.z - 0.02)), V(x, y - 0.045, e * h.z * 0.45));
            k.beam("timber", foot, head, 0.055, 0.05, c);
        }
        k.bar("timber", V(x, y - 0.075, 0.0), V(0.03, 0.026, h.z * 0.8), c);
    }
    k.beam("timber", V(-h.x + 0.2, y * 0.42, 0.0), V(h.x - 0.2, y * 0.42, 0.0), 0.022, 0.06, c);
    k.solid_box(V(0.0, h.y, 0.0), h);
}
/// Tuch und Polster: ohne Kerben und Fasern
fn cloth(k: &Kit, round: f32) -> Cut {
    Cut { round, rough: 0.0, chip: 0.0, bare: 0.0, cell: k.cell.min(0.035), ..k.wood().dull() }
}
/// Weiches Polster: Kissen, Matratze
fn soft(k: &mut Kit, at: Vec3, half: Vec3, plump: f32) {
    let (seed, c) = (k.seed(), cloth(k, half.y * 0.8));
    k.body("linen", half, c, Affine3A::from_translation(at), |p| {
        let (u, v) = (p.x / half.x, p.z / half.z);
        // In der Mitte prall, an den Rändern eingezogen, dazu Falten
        let full = 1.0 + plump * ((1.0 - u * u) * (1.0 - v * v) - 0.25);
        let fold = 0.010 * fbm(p.x * 6.0 + at.z * 3.0, p.z * 6.0, 3, seed);
        V(p.x, p.y * full + fold, p.z)
    });
}
/// Bett mit Matratze, Kissen und Decke, das Kopfende steht bei +z
pub fn bed(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.wood());
    let (p, seat) = (0.04, k.size.y * 0.42);
    for s in [-1.0, 1.0] {
        for (z, top) in [(h.z - p, k.size.y), (-h.z + p, k.size.y * 0.68)] {
            k.bar("timber", V(s * (h.x - p), top * 0.5, z), V(p, top * 0.5, p), c.round(0.01));
        }
        k.bar("timber", V(s * (h.x - 0.02), seat - 0.06, 0.0), V(0.016, 0.09, h.z - 2.0 * p), c);
    }
    for (z, top) in [(h.z - p, k.size.y * 0.94), (-h.z + p, k.size.y * 0.62)] {
        let half = (top - seat * 0.55) * 0.5;
        let n = times(half * 2.0, 0.14);
        for y in row(n, half) {
            let at = V(0.0, seat * 0.55 + half + y, z);
            k.bar("timber", at, V(h.x - 2.0 * p + 0.004, half / n as f32 - 0.001, 0.013), c);
        }
    }
    k.bar("timber", V(0.0, seat - 0.07, 0.0), V(h.x - 0.04, 0.012, h.z - 2.0 * p), c);
    let (x, z) = (h.x - 0.05, h.z - 2.0 * p - 0.01);
    soft(k, V(0.0, seat + 0.035, 0.0), V(x, 0.085, z), 0.12);
    soft(k, V(0.0, seat + 0.17, z - 0.24), V(x * 0.72, 0.075, 0.20), 0.9);
    // Die Decke hängt an den Seiten herunter
    let (seed, c) = (k.seed(), cloth(k, 0.012));
    k.body("wool", V(x + 0.16, 0.016, z * 0.66), c, Affine3A::IDENTITY, |p| {
        let over = (p.x.abs() - x).max(0.0);
        let fold = 0.018 * fbm(p.x * 4.0, p.z * 5.0, 3, seed) + 0.012 * (over * 6.0).min(1.0) * (p.z * 19.0).sin();
        let y = seat + 0.145 + fold.abs() - over * 0.96;
        let out = p.x.signum() * (0.028 * (over * 25.0).min(1.0) + fold.abs());
        V(p.x.clamp(-x, x) + out, y + p.y, p.z - z * 0.32)
    });
    k.solid_box(V(0.0, seat * 0.5 + 0.06, 0.0), V(h.x, seat * 0.5 + 0.06, h.z));
    k.solid_box(V(0.0, h.y, h.z - p), V(h.x, h.y, p));
}
/// Offenes Regal mit Rückwand
pub fn shelf(k: &mut Kit) {
    let (h, c, t) = (k.size * 0.5, k.wood(), 0.014);
    for s in [-1.0, 1.0] {
        k.bar("timber", V(s * (h.x - t), h.y, 0.0), V(t, h.y, h.z), c);
    }
    let n = times(k.size.y - 0.1, 0.38);
    for i in 0..=n {
        let y = 0.09 + (k.size.y - 0.09 - t) * i as f32 / n as f32;
        // Alte Böden hängen durch
        let sag = if i == 0 || i == n { 0.0 } else { 0.012 * k.wear * k.r() };
        let at = Affine3A::from_translation(V(0.0, y, -0.006));
        k.body("timber", V(h.x - 2.0 * t + 0.002, t, h.z - 0.008), c, at, |p| {
            let u = p.x / h.x;
            V(p.x, p.y - sag * (1.0 - u * u), p.z)
        });
    }
    let boards = times(k.size.x, 0.2);
    for x in row(boards, h.x - 2.0 * t) {
        let half = V((h.x - 2.0 * t) / boards as f32 - 0.001, h.y - 0.05, 0.006);
        k.bar("timber", V(x, h.y + 0.04, h.z - 0.01), half, c);
    }
    k.solid_box(V(0.0, h.y, 0.0), h);
}
/// Schrank mit zwei Türen und Gesims
pub fn cupboard(k: &mut Kit) {
    let (h, c, t) = (k.size * 0.5, k.wood(), 0.014);
    let (lo, hi) = (0.10, k.size.y - 0.07);
    let (y, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    for s in [-1.0, 1.0] {
        k.bar("timber", V(s * (h.x - 0.03 - t), y, 0.01), V(t, half, h.z - 0.03), c);
        for z in [-h.z + 0.045, h.z - 0.045] {
            k.bar("timber", V(s * (h.x - 0.05), lo * 0.5, z), V(0.028, lo * 0.5, 0.028), c);
        }
    }
    k.bar("timber", V(0.0, y, h.z - 0.03), V(h.x - 0.05, half, 0.008), c);
    k.bar("timber", V(0.0, lo + t, 0.0), V(h.x - 0.012, 0.02, h.z - 0.008), c);
    k.bar("timber", V(0.0, hi + 0.010, 0.0), V(h.x - 0.014, 0.018, h.z - 0.010), c.round(0.008));
    k.bar("timber", V(0.0, hi + 0.048, 0.0), V(h.x, 0.021, h.z), c.round(0.012));
    let wide = (h.x - 0.05) * 0.5;
    for s in [-1.0, 1.0] {
        let (x, z, rim) = (s * (wide + 0.001), -h.z + 0.024, 0.045);
        let high = half - 0.022;
        for e in [-1.0, 1.0] {
            k.bar("timber", V(x + e * (wide - rim), y, z), V(rim, high, 0.011), c);
            k.bar("timber", V(x, y + e * (high - rim), z), V(wide - 2.0 * rim, rim, 0.0107), c);
        }
        k.bar("timber", V(x, y, z + 0.003), V(wide - 2.0 * rim + 0.003, high - 2.0 * rim + 0.003, 0.006), c);
        let turn = Quat::from_rotation_x(-FRAC_PI_2);
        let i = k.iron().cell(0.012);
        k.inside(Affine3A::from_rotation_translation(turn, V(s * 0.045, y, z - 0.010)), |k| {
            let knob = [(0.0, 0.0), (0.006, 0.0), (0.006, 0.012), (0.014, 0.020), (0.010, 0.028), (0.0, 0.030)];
            k.spin("brass", &knob, i);
        });
    }
    k.solid_box(V(0.0, h.y, 0.0), h);
}
