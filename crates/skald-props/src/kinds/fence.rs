//! Was abgrenzt: Zaun, Lattenzaun, Palisade, Geländer, Tor. Alles läuft an x entlang.
use crate::{
    form::curve,
    kit::{Kit, row, times},
};
use glam::{Quat, Vec3};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Runder Pfahl im Boden, oben angeschrägt
fn stake(k: &mut Kit, x: f32, z: f32, r: f32, top: f32, deep: f32) {
    let (c, dx, dz, r) = (k.wood(), k.s() * 0.02, k.s() * 0.02, k.vary(r, 0.12));
    let path = [
        (V(x, -deep, z), r * 1.05),
        (V(x + dx * 0.4, top * 0.5, z + dz * 0.4), r),
        (V(x + dx, top - r * 0.7, z + dz), r * 0.94),
        (V(x + dx, top, z + dz), r * 0.45),
    ];
    k.rod("timber", &path, c.round(0.008));
}
/// Weidezaun: Pfähle und gespaltene Riegel
pub fn fence(k: &mut Kit) {
    let (h, bays) = (k.size * 0.5, times(k.size.x, 2.0));
    let r = (k.size.z * 0.42).clamp(0.03, 0.12);
    for i in 0..=bays {
        // Der äußere Pfahl gehört zur Hälfte dem nächsten Stück, deshalb steht er genau am Ende
        let (x, top) = (h.x * (2.0 * i as f32 / bays as f32 - 1.0), k.vary(k.size.y, 0.03));
        let top = top.min(k.size.y);
        stake(k, x, 0.0, r, top, 0.45);
    }
    let rails = times(k.size.y - 0.3, 0.38).min(4);
    let bay = k.size.x / bays as f32;
    for x in row(bays, h.x) {
        for j in 0..rails {
            let y = k.size.y * (0.86 - 0.62 * j as f32 / rails as f32);
            let sag = 0.05 * k.wear * k.r();
            let (a, b) = (y + k.s() * 0.025, y + k.s() * 0.025);
            let (ra, rb, z) = (k.vary(0.042, 0.2), k.vary(0.040, 0.2), r * 0.35 * k.s());
            let mid = (V(x, (a + b) * 0.5 - sag, z), (ra + rb) * 0.52);
            let ends = [(V(x - bay * 0.52, a, z), ra * 0.7), (V(x + bay * 0.52, b, z), rb * 0.7)];
            let path = curve(&[ends[0], mid, ends[1]], 4);
            let (c, turn) = (k.wood(), k.r() * 3.0);
            // Gespalten, nicht gedreht: ein stumpfes Dreieck
            k.shaft("timber", &path, c, |a, _| 1.0 + 0.16 * (a * 3.0 + turn).cos());
        }
    }
    k.solid_box(V(0.0, h.y, 0.0), V(h.x, h.y, r));
}
/// Latten mit Spitzen auf zwei Riegeln
pub fn picket(k: &mut Kit) {
    let (h, c, t) = (k.size * 0.5, k.wood(), 0.011);
    let bays = times(k.size.x, 2.0);
    for i in 0..=bays {
        let x = h.x * (2.0 * i as f32 / bays as f32 - 1.0);
        k.bar("painted", V(x, h.y - 0.24, 0.025), V(0.04, h.y + 0.2, 0.04), c);
    }
    for y in [0.24, 0.76].map(|f| f * k.size.y) {
        k.bar("painted", V(0.0, y, -0.03), V(h.x, 0.035, 0.016), c);
    }
    let n = times(k.size.x, 0.135);
    for x in row(n, h.x) {
        // Hier und da fehlt eine
        if k.r() < 0.07 * k.wear {
            continue;
        }
        let (high, turn) = (k.vary(h.y - 0.035, 0.015), k.lean(1.6));
        let at = glam::Affine3A::from_rotation_translation(turn, V(x, high + 0.05, -0.047 - t));
        k.body("painted", V(0.036, high, t), c, at, |p| {
            let tip = ((p.y - high + 0.055) / 0.055).max(0.0);
            V(p.x * (1.0 - 0.86 * tip), p.y, p.z)
        });
    }
    k.solid_box(V(0.0, h.y, 0.0), V(h.x, h.y, 0.06));
}
/// Angespitzte Stämme, dicht an dicht
pub fn palisade(k: &mut Kit) {
    let (h, r) = (k.size * 0.5, (k.size.z * 0.5).clamp(0.05, 0.3));
    let n = times(k.size.x, r * 1.9);
    for x in row(n, h.x) {
        let (own, top) = (k.vary(r, 0.10), k.size.y * (1.0 - 0.07 * k.r()));
        let (dx, dz) = (k.s() * 0.05, k.s() * 0.05);
        let tip = own * 2.6;
        let path = [
            (V(x, -0.5, 0.0), own * 1.04),
            (V(x + dx * 0.4, top * 0.45, dz * 0.4), own),
            (V(x + dx, top - tip, dz), own * 0.95),
            (V(x + dx, top, dz), own * 0.07),
        ];
        let c = k.wood().rough(0.012 + 0.012 * k.wear);
        k.rod("timber", &path, c);
    }
    for y in [0.28, 0.72].map(|f| f * k.size.y) {
        let c = k.wood();
        k.pole("timber", V(-h.x, y, r + 0.045), V(h.x, y, r + 0.045), 0.055, c);
    }
    k.solid_box(V(0.0, h.y, 0.0), V(h.x, h.y, r));
}
/// Holzgeländer mit gedrehten Stäben
pub fn balustrade(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.wood());
    let (top, w) = (k.size.y, (k.size.z * 0.5).max(0.03));
    k.bar("timber", V(0.0, top - 0.03, 0.0), V(h.x, 0.03, w), c.round(0.014));
    k.bar("timber", V(0.0, 0.09, 0.0), V(h.x, 0.025, w * 0.8), c);
    let posts = times(k.size.x, 1.8);
    for i in 0..=posts {
        let x = (h.x - w) * (2.0 * i as f32 / posts as f32 - 1.0);
        k.bar("timber", V(x, h.y + 0.02, 0.0), V(w * 1.05, h.y + 0.02, w * 1.05), c.round(0.01));
    }
    let (lo, hi) = (0.115, top - 0.06);
    let n = times(k.size.x, 0.14);
    let line = [(0.0, 0.0), (0.022, 0.0), (0.022, 0.12), (0.013, 0.16), (0.025, 0.24), (0.027, 0.32), (0.015, 0.60)];
    let line = line.into_iter().chain([(0.012, 0.80), (0.022, 0.86), (0.022, 1.0), (0.0, 1.0)]);
    let line: Vec<_> = line.map(|(r, t)| (r, lo + (hi - lo) * t)).collect();
    for x in row(n, h.x - w) {
        let c = k.wood().round(0.002).rough(0.0008).cell(k.cell.min(0.04));
        k.moved(V(x, 0.0, 0.0), |k| k.spin("timber", &line, c));
    }
    k.solid_box(V(0.0, h.y, 0.0), V(h.x, h.y, w));
}
/// Hoftor: zwei Pfosten, ein Flügel aus Riegeln und Strebe, der sich drehen lässt
pub fn gate(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.wood());
    let p = (k.size.z * 0.5).clamp(0.05, 0.2);
    for s in [-1.0, 1.0] {
        k.bar("timber", V(s * (h.x - p), h.y - 0.2, 0.0), V(p, h.y + 0.2, p), c.round(0.015));
        k.solid_box(V(s * (h.x - p), h.y, 0.0), V(p, h.y, p));
    }
    let (wide, high) = (k.size.x - 4.0 * p - 0.05, k.size.y * 0.86);
    k.next_part("leaf", V(-h.x + 2.0 * p + 0.02, 0.0, 0.0));
    let (lo, t) = (0.12, 0.028);
    let half = (high - lo) * 0.5;
    for x in [0.045, wide * 0.5, wide - 0.045] {
        k.bar("timber", V(x, lo + half, 0.0), V(0.045, half, t), c);
    }
    let n = times(half * 2.0, 0.24).max(3);
    for y in row(n, half - 0.02) {
        let turn = k.lean(0.4);
        k.tilt("timber", V(wide * 0.5, lo + half + y, -t - 0.014), V(wide * 0.5, 0.05, 0.014), turn, c);
    }
    k.beam("timber", V(0.09, lo + 0.05, t + 0.014), V(wide - 0.09, high - 0.05, t + 0.014), 0.028, 0.09, c);
    let i = k.iron();
    for y in [lo + half * 0.3, lo + half * 1.7] {
        k.bar("iron", V(wide * 0.17, y, -t - 0.032), V(wide * 0.18, 0.022, 0.004), i);
        k.pole("iron", V(-0.012, y - 0.05, -t), V(-0.012, y + 0.05, -t), 0.013, i);
    }
    let bolt = V(wide - 0.12, lo + half, -t - 0.045);
    k.beam("iron", bolt, bolt + V(0.2, 0.0, 0.0), 0.012, 0.03, i);
    k.solid_box(V(wide * 0.5, lo + half, 0.0), V(wide * 0.5, half, 0.05));
    k.key("parts.door = { turn = 95, use = \"Open\" }");
}
/// Wegweiser: Pfahl mit angespitzten Brettern
pub fn signpost(k: &mut Kit) {
    let (tall, c) = (k.size.y, k.wood());
    let r = (k.size.x * 0.05).clamp(0.03, 0.09);
    stake(k, 0.0, 0.0, r, tall, 0.4);
    let long = k.size.x * 0.92;
    for (i, way) in [8.0, -160.0, 70.0].into_iter().enumerate() {
        let deg = way + 14.0 * k.s();
        let (y, turn) = (tall * (0.88 - 0.13 * i as f32), k.lean(2.5));
        k.turned(deg, |k| {
            let at = glam::Affine3A::from_rotation_translation(turn, V(long * 0.36, y, -0.06));
            k.body("timber", V(long * 0.5, tall * 0.045, 0.012), c, at, |p| {
                let tip = ((p.x - long * 0.40) / (long * 0.10)).max(0.0);
                V(p.x, p.y * (1.0 - 0.92 * tip), p.z)
            });
        });
    }
    k.solid(crate::kit::Solid::Round(V(0.0, tall * 0.5, 0.0), r, tall * 0.5));
}
/// Leiter aus zwei Holmen, angelehnt wird sie mit ihrer Neigung in der Szene
pub fn ladder(k: &mut Kit) {
    let (h, c, step) = (k.size.x * 0.5 - 0.022, k.wood(), 0.3);
    let r = 0.024;
    for s in [-1.0, 1.0] {
        let d = k.s() * 0.008;
        let path =
            [(V(s * h, 0.0, 0.0), r * 1.1), (V(s * h + d, k.size.y * 0.5, 0.0), r), (V(s * h, k.size.y, 0.0), r)];
        k.rod("timber", &path, c);
    }
    let n = ((k.size.y - 0.25) / step).floor() as usize;
    for i in 1..=n {
        let (y, thick) = (i as f32 * step, 0.016);
        let turn = Quat::from_rotation_z(k.s() * 0.012);
        let half = turn * V(h + 0.014, 0.0, 0.0);
        k.pole("timber", V(0.0, y, 0.0) - half, V(0.0, y, 0.0) + half, thick, c);
    }
    let (high, wide) = (k.size.y, h * 2.0 - 0.06);
    k.key(&format!("ladder = {{ height = {high:.2}, width = {wide:.2}, step = 0.3, first = 0.3, round = 0.016 }}"));
}
