//! Zimmermannsarbeit zum Betreten: Treppe, Brücke, Steg, Gerüst.
use crate::kit::{Kit, Solid, row, times};
use glam::Vec3;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Bohlen quer zu z, jede ein wenig anders. `wide`: halbe Länge, `y`: Oberkante
fn deck(k: &mut Kit, wide: f32, half: f32, y: f32, thick: f32) {
    let n = times(half * 2.0, 0.19);
    for z in row(n, half) {
        let (dx, dy, turn) = (k.s() * 0.03 * k.wear, k.s() * 0.004, k.lean(0.8));
        let (own, c) = (k.vary(half / n as f32 * 0.95, 0.03), k.wood());
        k.tilt("timber", V(dx, y - thick * 0.5 + dy, z), V(wide, thick * 0.5, own), turn, c);
        for s in [-1.0, 1.0] {
            nail(k, V(dx + s * (wide - 0.12), y + dy, z));
        }
    }
}
/// Nagelkopf auf einer Fläche, die nach oben zeigt
fn nail(k: &mut Kit, at: Vec3) {
    let c = k.iron().cell(0.02);
    k.moved(at, |k| k.spin("iron", &[(0.0, -0.004), (0.009, -0.002), (0.007, 0.004), (0.0, 0.005)], c));
}
/// Geländer an z entlang: Pfosten, Handlauf, Knielauf
fn rail(k: &mut Kit, x: f32, half: f32, y: f32, high: f32) {
    let (c, posts) = (k.wood(), times(half * 2.0, 1.7));
    for i in 0..=posts {
        let (z, turn) = ((half - 0.06) * (2.0 * i as f32 / posts as f32 - 1.0), k.lean(1.2));
        k.tilt("timber", V(x, y + high * 0.5 - 0.15, z), V(0.045, high * 0.5 + 0.12, 0.045), turn, c);
    }
    k.bar("timber", V(x, y + high, 0.0), V(0.055, 0.028, half), c.round(0.012));
    let s = -x.signum();
    k.bar("timber", V(x + s * 0.058, y + high * 0.52, 0.0), V(0.016, 0.05, half), c);
}
/// Hölzerne Treppe, hinauf nach −z: Wangen, Stufen, ein Handlauf rechts
pub fn stairs(k: &mut Kit) {
    let (h, n, c) = (k.size * 0.5, times(k.size.y, 0.18), k.wood());
    let (rise, run) = (k.size.y / n as f32, k.size.z / n as f32);
    let (foot, head) = (V(0.0, 0.02, h.z - run * 0.3), V(0.0, k.size.y - rise * 0.75, -h.z + run * 0.5));
    for s in [-1.0, 1.0] {
        let x = V(s * (h.x - 0.03), 0.0, 0.0);
        k.beam("timber", foot + x, head + x, 0.05, 0.24, c);
    }
    for i in 0..n {
        let (y, z) = ((i + 1) as f32 * rise, h.z - (i as f32 + 0.5) * run);
        let turn = k.lean(0.5);
        k.tilt("timber", V(0.0, y - 0.02, z), V(h.x - 0.005, 0.02, run * 0.5 + 0.015), turn, c.round(0.008));
    }
    let up = V(h.x - 0.03, 0.92, 0.0);
    k.beam("timber", foot + up, head + up + V(0.0, rise * 0.5, 0.0), 0.06, 0.05, c.round(0.014));
    let posts = times(k.size.z, 1.0).max(1);
    for i in 0..=posts {
        let t = 0.04 + 0.92 * i as f32 / posts as f32;
        let p = foot.lerp(head, t) + V(h.x - 0.03, 0.0, 0.0);
        k.bar("timber", p + V(0.0, 0.44, 0.0), V(0.032, 0.46, 0.032), c);
    }
    k.solid(Solid::Mesh);
}
/// Balkenbrücke über z mit Geländern
pub fn bridge(k: &mut Kit) {
    let h = k.size * 0.5;
    let (rail_high, thick) = (1.0f32.min(k.size.y * 0.7), 0.06);
    let (y, c) = (k.size.y - rail_high, k.wood());
    for x in row(3, h.x - 0.1) {
        // Unbesäumte Stämme tragen die Bohlen
        let r = (y * 0.4).clamp(0.09, 0.19);
        let path = [
            (V(x, y - thick - r, -h.z), r * 0.92),
            (V(x, y - thick - r * 0.97, 0.0), r),
            (V(x, y - thick - r, h.z), r),
        ];
        k.rod("timber", &path, c.rough(0.008));
    }
    // Liegen die Stämme nicht selbst auf, dann auf einer Schwelle an jedem Ende
    let gap = y - thick - 2.0 * (y * 0.4).clamp(0.09, 0.19);
    for s in [-1.0, 1.0].into_iter().filter(|_| gap > 0.01) {
        let high = gap * 0.5 + 0.01;
        k.bar("timber", V(0.0, high, s * (h.z - 0.2)), V(h.x - 0.04, high, 0.12), c);
    }
    deck(k, h.x, h.z, y, thick);
    for s in [-1.0, 1.0] {
        rail(k, s * (h.x - 0.08), h.z, y, rail_high - 0.03);
    }
    k.solid_box(V(0.0, y * 0.5, 0.0), V(h.x, y * 0.5, h.z));
    for s in [-1.0, 1.0] {
        k.solid_box(V(s * (h.x - 0.08), y + rail_high * 0.5, 0.0), V(0.06, rail_high * 0.5, h.z));
    }
}
/// Bootssteg auf Pfählen, sein Deck liegt oben bei der bestellten Höhe
pub fn jetty(k: &mut Kit) {
    let (h, y, c) = (k.size * 0.5, k.size.y, k.wood());
    for x in [-1.0, 1.0].map(|s| s * (h.x - 0.2)) {
        k.bar("timber", V(x, y - 0.13, 0.0), V(0.06, 0.08, h.z - 0.02), c);
    }
    let n = times(k.size.z, 2.2);
    for i in 0..=n {
        let z = (h.z - 0.14) * (2.0 * i as f32 / n as f32 - 1.0);
        for s in [-1.0, 1.0] {
            // Jeder zweite Pfahl ragt heraus, dort macht man fest
            let top = if i % 2 == 0 { y + 0.35 + 0.1 * k.r() } else { y - 0.05 };
            let (r, dx, x) = (k.vary(0.10, 0.12), k.s() * 0.05, s * (h.x + 0.02));
            let path = [(V(x + dx, -1.2, z), r * 1.05), (V(x, top - 0.06, z), r), (V(x, top, z), r * 0.8)];
            k.rod("timber", &path, c.rough(0.008).round(0.012));
        }
        k.bar("timber", V(0.0, y - 0.27, z), V(h.x + 0.08, 0.07, 0.05), c);
    }
    deck(k, h.x, h.z, y, 0.05);
    k.solid_box(V(0.0, y - 0.12, 0.0), V(h.x, 0.12, h.z));
}
/// Baugerüst: Ständer, Riegel, Kreuze, zwei Lagen Bohlen
pub fn scaffold(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.wood());
    let floors = times(k.size.y, 2.0);
    let r = 0.05;
    for x in [-1.0, 1.0].map(|s| s * (h.x - r)) {
        for z in [-1.0, 1.0].map(|s| s * (h.z - r)) {
            let (dx, dz) = (k.s() * 0.03, k.s() * 0.03);
            k.pole("timber", V(x, -0.05, z), V(x + dx, k.size.y, z + dz), r, c.rough(0.006));
        }
    }
    for f in 1..=floors {
        let y = (k.size.y - 0.9) * f as f32 / floors as f32;
        for z in [-1.0, 1.0].map(|s| s * (h.z - 0.14)) {
            k.pole("timber", V(-h.x - 0.12, y - 0.10, z), V(h.x + 0.12, y - 0.10, z), 0.042, c.rough(0.005));
        }
        let n = times(k.size.z - 0.2, 0.24);
        for z in row(n, h.z - 0.1) {
            let (dx, turn) = (k.s() * 0.06, k.lean(0.8));
            let half = V(h.x + 0.05, 0.02, (h.z - 0.1) / n as f32 * 0.96);
            k.tilt("timber", V(dx, y - 0.035, z), half, turn, c);
        }
        k.solid_box(V(0.0, y - 0.04, 0.0), V(h.x + 0.1, 0.04, h.z));
        let (low, s) = (y - (k.size.y - 0.9) / floors as f32, if f % 2 == 0 { 1.0 } else { -1.0 });
        k.pole("timber", V(-h.x * s, low + 0.15, h.z), V(h.x * s, y - 0.2, h.z), 0.035, c);
    }
}
