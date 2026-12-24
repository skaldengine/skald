//! Hof: Karren, Ziehbrunnen, Eimer, Trog, Heu, Holzstapel.
use super::store::{hoop, lid};
use crate::{
    form::{arc, curve, upright},
    kit::{Kit, Solid, row, times},
};
use glam::{Affine3A, Quat, Vec3};
use skald_asset::make::fbm;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Speichenrad um die Achse x, Mitte bei `at`
fn wheel(k: &mut Kit, at: Vec3, r: f32, wide: f32) {
    let (h, n) = (wide * 0.5, 10);
    let turn = Quat::from_rotation_z(-FRAC_PI_2);
    k.inside(Affine3A::from_rotation_translation(turn, at), |k| {
        // Felgen aus einzelnen Bögen, darum ein Eisenreif
        let rim = 0.075 * r.max(0.5);
        for i in 0..n / 2 {
            let (a, each, c) = (TAU * i as f32 / (n / 2) as f32, TAU / n as f32, k.wood());
            let mid = r - 0.008 - rim * 0.5;
            k.body("timber", V(each * mid * 0.995, h * 0.9, rim * 0.5), c, Affine3A::IDENTITY, |p| {
                let ((s, co), r) = ((a + p.x / mid).sin_cos(), mid + p.z);
                V(s * r, p.y, co * r)
            });
        }
        hoop(k, r - 0.008, 0.0, wide, 0.008);
        let (thin, fat, out) = (0.05 * (0.5 + r), 0.085 * (0.5 + r), wide * 1.3);
        let c = k.wood().round(0.004);
        k.spin("timber", &[(0.0, -out), (thin, -out), (fat, -h), (fat, h), (thin, out), (0.0, out)], c);
        for i in 0..n {
            let (a, c) = (TAU * i as f32 / n as f32 + 0.1, k.wood());
            let way = V(a.cos(), 0.0, a.sin());
            k.rod("timber", &[(way * 0.05, 0.026), (way * r * 0.5, 0.019), (way * (r - rim), 0.021)], c);
        }
    });
}
/// Zweirädriger Karren, die Deichseln zeigen nach −z
pub fn cart(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.wood());
    let r = (k.size.y * 0.42).min(0.7);
    let (floor, x) = (r + 0.10, h.x - 0.20);
    // Gut ein Drittel der Länge sind die Deichseln
    let (bed, mid) = (k.size.z * 0.32, k.size.z * 0.18);
    for s in [-1.0, 1.0] {
        wheel(k, V(s * (h.x - 0.05), r, mid), r, 0.07);
        let shaft = [
            (V(s * x * 0.86, floor - 0.05, h.z), 0.040),
            (V(s * x * 0.80, floor - 0.03, -h.z * 0.4), 0.038),
            (V(s * x * 0.66, floor + 0.05, -h.z), 0.026),
        ];
        k.rod("timber", &curve(&shaft, 8), c);
    }
    k.beam("timber", V(-h.x + 0.05, r, mid), V(h.x - 0.05, r, mid), 0.08, 0.08, c);
    k.bar("timber", V(0.0, (r + floor) * 0.5, mid), V(x * 0.9, 0.05, 0.05), c);
    let n = times(x * 2.0, 0.19);
    for at in row(n, x) {
        let turn = k.lean(0.3);
        k.tilt("timber", V(at, floor, mid), V(x / n as f32 - 0.003, 0.014, bed), turn, c);
    }
    let high = k.size.y - floor;
    let boards = times(high, 0.19);
    for y in row(boards, high * 0.5) {
        let (at, half) = (floor + high * 0.5 + y, high * 0.5 / boards as f32 - 0.005);
        for s in [-1.0, 1.0] {
            let turn = k.lean(0.5);
            k.tilt("timber", V(s * x, at, mid), V(0.013, half, bed), turn, c);
            k.bar("timber", V(0.0, at, mid + s * bed), V(x - 0.014, half, 0.013), c);
        }
    }
    for z in [mid - bed + 0.1, mid, mid + bed - 0.1] {
        for s in [-1.0, 1.0] {
            k.bar("timber", V(s * (x + 0.036), floor + high * 0.47, z), V(0.022, high * 0.53, 0.03), c);
        }
    }
    k.solid_box(V(0.0, (floor + k.size.y) * 0.5, mid), V(x + 0.03, high * 0.5 + 0.05, bed));
    k.solid_box(V(0.0, r, mid), V(h.x, r, 0.18));
}
/// Ziehbrunnen: gemauerter Ring, Pfosten, Welle mit Seil, Dach
pub fn well(k: &mut Kit) {
    let (r, tall, wall) = (k.size.x * 0.5 - 0.06, k.size.y, 0.24);
    let high = (tall * 0.32).min(0.95);
    let (rows, n) = (times(high - 0.09, 0.2), times(TAU * r, 0.42));
    let (rise, each) = ((high - 0.09) / rows as f32, PI / n as f32);
    for j in 0..rows {
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5 * (j % 2) as f32) / n as f32;
            curb(k, a, each * r, V(0.0, (j as f32 + 0.5) * rise, r - wall * 0.5), rise * 0.5, wall * 0.5);
        }
    }
    let caps = times(TAU * r, 0.6);
    for i in 0..caps {
        let a = TAU * i as f32 / caps as f32;
        let mid = V(0.0, high - 0.045, r - wall * 0.5);
        curb(k, a, PI / caps as f32 * r, mid, 0.045, wall * 0.5 + 0.045);
    }
    // Der Mörtelring schließt die Fugen, das Wasser steht tief
    let (a, b, top) = (r - wall + 0.03, r - 0.04, high - 0.1);
    let c = k.stone().moss(0.0);
    k.spin("mortar", &[(a, 0.0), (b, 0.0), (b, top), (a, top), (a, 0.0)], c);
    k.spin("water", &[(0.0, 0.10), (a + 0.02, 0.10), (a + 0.02, 0.12), (0.0, 0.12)], c.rough(0.0));
    let (w, eave, x) = (k.wood(), tall * 0.78, r - wall * 0.5);
    for s in [-1.0, 1.0] {
        let half = V(0.055, (eave - high) * 0.5 + 0.1, 0.055);
        k.bar("timber", V(s * x, (high + eave) * 0.5 - 0.1, 0.0), half, w);
        k.solid_box(V(s * x, (high + eave) * 0.5, 0.0), half);
    }
    winch(k, x, high + (eave - high) * 0.52, high);
    // Dach aus Brettern, die sich überlappen
    let (long, deep, rise) = (x + 0.28, r + 0.10, tall - eave - 0.03);
    let len = rise.hypot(deep);
    for s in [-1.0, 1.0] {
        let slope = Quat::from_rotation_x(s * rise.atan2(deep));
        let n = times(len, 0.2);
        for j in 0..n {
            let out = slope * V(0.0, 0.0, s * len * (j as f32 + 0.5) / n as f32);
            let at = V(0.0, tall - 0.03 + 0.014 * (j % 2) as f32, 0.0) + out;
            let turn = slope * k.lean(0.4);
            k.tilt("timber", at, V(long, 0.013, len * 0.5 / n as f32 + 0.022), turn, w);
        }
        for e in [-1.0, 1.0] {
            let (a, b) = (V(e * x, tall - 0.06, 0.0), V(e * x, eave - 0.02, s * deep * 0.94));
            k.beam("timber", a, b, 0.05, 0.07, w);
        }
    }
    k.beam("timber", V(-long - 0.02, tall - 0.01, 0.0), V(long + 0.02, tall - 0.01, 0.0), 0.09, 0.035, w);
    k.solid(Solid::Round(V(0.0, high * 0.5, 0.0), r + 0.04, high * 0.5));
}
/// Ein Stein eines Rings um y: Winkel, halbe Breite, Mitte (y, Halbmesser in z), halbe Höhe und Tiefe
fn curb(k: &mut Kit, a: f32, wide: f32, mid: Vec3, high: f32, deep: f32) {
    let (a, out, dy, c) = (a + 0.02 * k.s(), mid.z + k.s() * 0.012, k.s() * 0.004, k.stone());
    let r = mid.z + deep;
    k.body("stone", V(wide * 0.99, high - 0.002, deep), c, Affine3A::IDENTITY, |p| {
        let ((s, co), r) = ((a + p.x / r).sin_cos(), out + p.z);
        V(s * r, mid.y + dy + p.y, co * r)
    });
}
/// Welle mit aufgewickeltem Seil, Kurbel und Eimer. `x`: halber Abstand der Pfosten, `rim`: Höhe des Rands
fn winch(k: &mut Kit, x: f32, y: f32, rim: f32) {
    let (w, i) = (k.wood(), k.iron());
    k.pole("timber", V(-x - 0.09, y, 0.0), V(x + 0.09, y, 0.0), 0.05, w);
    let crank = [(x + 0.08, y, 0.011), (x + 0.18, y, 0.011), (x + 0.18, y - 0.22, 0.011), (x + 0.32, y - 0.22, 0.013)];
    k.rod("iron", &crank.map(|(x, y, r)| (V(x, y, 0.0), r)), i);
    let turns = 9;
    let rope: Vec<_> = (0..=turns * 14)
        .map(|i| {
            let t = i as f32 / 14.0;
            let (s, co) = (t * TAU).sin_cos();
            (V(-0.10 + 0.022 * t, y + s * 0.06, co * 0.06), 0.010)
        })
        .collect();
    k.rod("rope", &rope, w.dull());
    let x = -0.10 + 0.022 * turns as f32;
    k.pole("rope", V(x, y, 0.06), V(x, rim + 0.30, 0.05), 0.010, w.dull());
    bucket(k, V(x, rim + 0.02, 0.05), 0.11, 0.22);
}
/// Eimer aus Dauben, unten bei `at`
fn bucket(k: &mut Kit, at: Vec3, r: f32, high: f32) {
    k.moved(at, |k| {
        let n = 14;
        for i in 0..n {
            let (a, c) = (TAU * i as f32 / n as f32, k.wood().cell(0.05));
            k.body("timber", V(PI / n as f32 * r * 0.99, high * 0.5, 0.006), c, Affine3A::IDENTITY, |p| {
                let wide = r * (0.80 + 0.20 * (p.y / high + 0.5)) + p.z;
                let (s, co) = (a + p.x / r).sin_cos();
                V(s * wide, p.y + high * 0.5, co * wide)
            });
        }
        lid(k, "timber", 0.035, r * 0.80, 0.014, 3);
        hoop(k, r * 0.85, high * 0.22, 0.018, 0.003);
        hoop(k, r * 0.96, high * 0.82, 0.018, 0.003);
        let c = k.iron().cell(0.02);
        k.rod("iron", &arc(V(0.0, high * 0.92, 0.0), r, 0.0, 180.0, 0.004, 16), c);
    });
}
/// Eimer für sich
pub fn pail(k: &mut Kit) {
    let (r, y) = (k.size.x * 0.5 - 0.008, k.size.y * 0.72);
    bucket(k, Vec3::ZERO, r, y);
    k.solid(Solid::Round(V(0.0, y * 0.5, 0.0), r, y * 0.5));
}
/// Tränke aus dicken Bohlen
pub fn trough(k: &mut Kit) {
    let (h, c, t) = (k.size * 0.5, k.wood(), 0.035);
    let legs = k.size.y * 0.22;
    for s in [-1.0, 1.0] {
        k.bar("timber", V(s * (h.x * 0.68), legs * 0.6, 0.0), V(0.05, legs * 0.6, h.z * 0.95), c);
        let (lean, side) = (Quat::from_rotation_x(s * 0.13), V(h.x, h.y - legs * 0.5, t));
        k.tilt("timber", V(0.0, h.y + legs * 0.5, s * (h.z - t - 0.02)), side, lean, c);
        let end = V(t, h.y - legs * 0.55, h.z - 2.0 * t);
        k.bar("timber", V(s * (h.x - t - 0.05), h.y + legs * 0.45, 0.0), end, c);
    }
    k.bar("timber", V(0.0, legs + t, 0.0), V(h.x - 0.04, t, h.z - t), c);
    let water = V(h.x - 0.1, 0.004, h.z - 2.0 * t);
    k.bar("water", V(0.0, k.size.y * 0.80, 0.0), water, c.dull().rough(0.0));
    k.solid_box(V(0.0, h.y, 0.0), h);
}
/// Heuhaufen um eine Stange
pub fn haystack(k: &mut Kit) {
    let (r, tall, seed) = (k.size.x * 0.5, k.size.y - 0.25, k.seed());
    let line =
        [(0.0, 0.0), (0.90, 0.0), (1.0, 0.12), (0.97, 0.30), (0.80, 0.55), (0.52, 0.78), (0.22, 0.94), (0.0, 1.0)];
    let line = line.map(|(a, y)| (a * r, y * tall));
    let c = k.wood().dull().rough(0.09).tight(0.8, 0.8, 1.0);
    k.wheel("hay", &line, c, |a, y| {
        let hang = 0.05 * (y * 9.0 + 3.0 * fbm(a.cos() * 2.0, a.sin() * 2.0, 2, seed)).sin();
        1.0 + hang + 0.10 * fbm(a.cos() * 1.5 + 7.0, a.sin() * 1.5 + y, 3, seed + 1)
    });
    // Einzelne Büschel stehen heraus
    for _ in 0..(r * tall * 260.0).min(4000.0) as usize {
        let (a, y) = (k.r() * TAU, k.r().powf(1.3) * tall * 0.96);
        let wide = line.windows(2).skip(1).find(|w| y <= w[1].1).map_or(0.0, |w| {
            let f = (y - w[0].1) / (w[1].1 - w[0].1).max(1e-4);
            w[0].0 + (w[1].0 - w[0].0) * f
        });
        let out = V(a.cos(), 0.0, a.sin());
        let way = out * (0.5 + 0.5 * k.r()) + V(k.s() * 0.5, -0.9 - 0.4 * k.r(), k.s() * 0.5);
        let long = 0.10 + 0.16 * k.r();
        k.blade("hay", out * (wide * 0.99) + V(0.0, y, 0.0), way.normalize(), out, (long, 0.010), 0.0);
    }
    k.pole("timber", V(0.0, 0.0, 0.0), V(0.02, k.size.y, 0.01), 0.035, k.wood());
    k.solid(Solid::Round(V(0.0, tall * 0.35, 0.0), r * 0.92, tall * 0.35));
}
/// Holzstapel: Scheite zwischen zwei Pfosten
pub fn woodpile(k: &mut Kit) {
    let (h, r) = (k.size * 0.5, 0.075);
    for s in [-1.0, 1.0] {
        k.pole("timber", V(s * (h.x - 0.04), -0.2, 0.0), V(s * (h.x - 0.02), k.size.y, 0.0), 0.04, k.wood());
    }
    let (n, rows) = (times(k.size.x - 0.18, r * 1.9), times(k.size.y - 0.08, r * 1.72));
    for j in 0..rows {
        // Jede zweite Lage liegt in den Mulden und hat ein Scheit weniger
        for x in row(n, h.x - 0.09).take(n - j % 2) {
            let (own, dz, turn) = (k.vary(r * 0.93, 0.14), k.s() * 0.03, k.r() * TAU);
            let at = V(x + r * 0.95 * (j % 2) as f32, r + j as f32 * r * 1.70, dz);
            let half = upright(V(k.s() * 0.02, k.s() * 0.02, 1.0)) * V(0.0, h.z * 0.94, 0.0);
            let c = k.wood().rough(0.006).round(0.004).cell(0.05);
            // Rinde ist ab, die meisten sind gespalten
            let flat = if k.r() < 0.6 { 0.42 } else { 0.0 };
            k.shaft("timber", &[(at - half, own), (at + half, own * 0.97)], c, |a, _| {
                1.0 - flat * (a + turn).cos().max(0.0).powf(1.5)
            });
        }
    }
    k.solid_box(V(0.0, h.y * 0.97, 0.0), V(h.x, h.y * 0.97, h.z));
}
