//! Behälter: Kiste, Truhe, Fass, Sack, Palette.
use crate::{
    form::arc,
    kit::{Kit, Solid, row, times},
};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Runder Boden aus `n` Brettern, oben bei `y`
pub fn lid(k: &mut Kit, mat: &str, y: f32, r: f32, thick: f32, n: usize) {
    let half = r / n as f32;
    for x in row(n, r) {
        let (c, dy) = (k.wood(), k.s() * 0.002);
        let at = Affine3A::from_translation(V(0.0, y - thick * 0.5 + dy, 0.0));
        k.body(mat, V(half * 0.985, thick * 0.5, r), c, at, |p| {
            let wide = (r * r - (x + p.x).powi(2)).max(1e-5).sqrt();
            V(x + p.x, p.y, p.z * wide / r)
        });
    }
}
/// Reifen aus Bandeisen: Halbmesser innen, Höhe der Mitte, Breite, Dicke
pub fn hoop(k: &mut Kit, r: f32, y: f32, wide: f32, thick: f32) {
    let (h, c) = (wide * 0.5, k.iron());
    k.spin("iron", &[(r, y - h), (r + thick, y - h), (r + thick, y + h), (r, y + h), (r, y - h)], c);
}
/// Kiste aus Brettern mit Rahmen an jeder Seite
pub fn crate_(k: &mut Kit) {
    let (h, t) = (k.size * 0.5, 0.012 + 0.008 * k.size.min_element());
    let rim = (h.min_element() * 0.17).clamp(0.02, 0.09);
    let mid = Affine3A::from_translation(V(0.0, h.y, 0.0));
    for side in 0..6 {
        let turn = match side {
            4 => Quat::from_rotation_x(-FRAC_PI_2),
            5 => Quat::from_rotation_x(FRAC_PI_2),
            s => Quat::from_rotation_y(s as f32 * FRAC_PI_2),
        };
        let (a, b, d) = match side {
            0 | 2 => (h.x, h.y, h.z),
            1 | 3 => (h.z - 2.0 * t, h.y, h.x),
            _ => (h.x - 2.0 * t, h.z - 2.0 * t, h.y),
        };
        k.inside(mid * Affine3A::from_quat(turn), |k| {
            let (c, n) = (k.wood(), times(b * 2.0, 0.17).max(2));
            for y in row(n, b) {
                let (z, turn) = (d - 3.0 * t + k.s() * 0.002, k.lean(0.4));
                k.tilt("timber", V(0.0, y, z), V(a - 0.004, b / n as f32 * 0.965, t * 0.9), turn, c);
            }
            for s in [-1.0, 1.0] {
                k.bar("timber", V(0.0, s * (b - rim), d - t), V(a, rim, t), c);
                k.bar("timber", V(s * (a - rim), 0.0, d - t), V(rim, b - 2.0 * rim, t * 0.97), c);
            }
            if side < 4 {
                let (x, y) = (a - 2.0 * rim, b - 2.0 * rim);
                k.beam("timber", V(-x, -y, d - 1.15 * t), V(x, y, d - 1.15 * t), 1.6 * t, rim * 1.8, c);
            }
        });
    }
    k.solid_box(V(0.0, h.y, 0.0), h);
}
/// Truhe mit gewölbtem Deckel und Eisenbändern
pub fn chest(k: &mut Kit) {
    let (h, t) = (k.size * 0.5, 0.022);
    // Der Deckel ist ein flacher Bogen über der Tiefe
    let (rise, c) = ((h.z * 0.55).min(h.y * 0.7), k.wood());
    let body = k.size.y - rise;
    let big = (h.z * h.z + rise * rise) / (2.0 * rise);
    let (half, low) = ((h.z / big).asin(), body - (big - rise));
    for s in [-1.0, 1.0] {
        let n = times(body, 0.14).max(2);
        for i in 0..n {
            let y = body * (i as f32 + 0.5) / n as f32;
            let high = body * 0.5 / n as f32 * 0.98;
            k.bar("timber", V(0.0, y, s * (h.z - t)), V(h.x - 0.01, high, t), c);
            k.bar("timber", V(s * (h.x - t - 0.01), y, 0.0), V(t, high, h.z - 2.0 * t), c);
        }
        // Stirn des Deckels, oben rund geschnitten
        let at = Affine3A::from_translation(V(s * (h.x - t - 0.012), 0.0, 0.0));
        k.body("timber", V(t, rise * 0.5, h.z - 0.02), c, at, |p| {
            let top = (big * big - p.z * p.z).sqrt() + low - t - body;
            V(p.x, body + (p.y / rise + 0.5) * top.max(0.004), p.z)
        });
    }
    k.bar("timber", V(0.0, t, 0.0), V(h.x - 0.03, t, h.z - 0.03), c);
    let n = times(half * 2.0 * big, 0.10).max(5);
    for a in row(n, half) {
        let wide = half * big / n as f32 * 0.98;
        k.body("timber", V(h.x, t * 0.8, wide), c, Affine3A::IDENTITY, |p| {
            let (s, c) = (a + p.z / big).sin_cos();
            V(p.x, low + c * (big + p.y), s * (big + p.y))
        });
    }
    let i = k.iron();
    for x in [-0.62, 0.62].map(|x| x * h.x) {
        for s in [-1.0, 1.0] {
            k.bar("iron", V(x, body * 0.5, s * (h.z + 0.003)), V(0.024, body * 0.5, 0.004), i);
        }
        k.body("iron", V(0.024, 0.004, half * big), i, Affine3A::IDENTITY, |p| {
            let (s, c) = (p.z / big).sin_cos();
            V(x + p.x, low + c * (big + t + p.y), s * (big + t + p.y))
        });
    }
    // Schloss vorne, Griffe an den Seiten
    k.bar("iron", V(0.0, body - 0.05, -h.z - 0.008), V(0.05, 0.065, 0.01), i);
    for s in [-90.0, 90.0] {
        k.turned(s, |k| {
            let path = arc(V(0.0, body * 0.62, h.x + 0.004), 0.06, 180.0, 360.0, 0.007, 12);
            k.rod("iron", &path, i);
        });
    }
    k.solid_box(V(0.0, h.y, 0.0), h);
}
/// Fass: gebogene Dauben, Böden, vier Reifen
pub fn barrel(k: &mut Kit) {
    let (big, tall, t) = (k.size.x * 0.5 - 0.006, k.size.y, 0.014 + 0.012 * k.size.x);
    let at = move |y: f32| big * (1.0 - 0.17 * (2.0 * y / tall - 1.0).powi(2));
    let n = times(TAU * big, 0.115).clamp(10, 28);
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let (c, dy, half) = (k.wood(), k.s() * 0.004, PI / n as f32 * 0.99);
        k.body("timber", V(half * big, tall * 0.5 - 0.004, t * 0.5), c, Affine3A::IDENTITY, |p| {
            let y = p.y + tall * 0.5;
            let ((s, c), r) = ((a + p.x / big).sin_cos(), at(y) - t * 0.5 + p.z);
            V(s * r, y + dy, c * r)
        });
    }
    for y in [tall - 0.035, 0.035 + t] {
        lid(k, "timber", y, at(y) - t * 0.8, t, 5);
    }
    for f in [0.05, 0.25, 0.75, 0.95] {
        hoop(k, at(f * tall) - 0.003, f * tall, 0.045, 0.006);
    }
    k.solid(Solid::Round(V(0.0, tall * 0.5, 0.0), big, tall * 0.5));
}
/// Sack aus grobem Leinen, oben zugebunden
pub fn sack(k: &mut Kit) {
    let (r, h) = (k.size.x * 0.5, k.size.y);
    let line: Vec<_> = [
        (0.0, 0.0),
        (0.72, 0.0),
        (0.93, 0.06),
        (1.0, 0.24),
        (0.95, 0.45),
        (0.78, 0.63),
        (0.42, 0.76),
        (0.17, 0.82),
        (0.17, 0.85),
        (0.34, 0.95),
        (0.30, 1.0),
        (0.08, 0.93),
        (0.0, 0.92),
    ]
    .map(|(a, b)| (a * r, b * h))
    .to_vec();
    let (flat, turn) = (k.size.z / k.size.x, k.r() * TAU);
    let c = k.wood().dull().rough(0.05 * r).cell(k.cell.min(r * 0.1));
    k.wheel("burlap", &line, c, |a, y| {
        // Falten laufen zum Knoten zusammen, unten drückt das Korn den Stoff glatt
        let fold = (y / h - 0.35).max(0.0) * 0.30;
        let oval = 1.0 / (a.cos().powi(2) + (a.sin() / flat).powi(2)).sqrt();
        oval * (1.0 + fold * ((a * 9.0 + turn).sin() * 0.6 + (a * 5.0 + 2.0 * turn).sin() * 0.4))
    });
    let c = k.wood().dull();
    let tie: Vec<_> = (0..=26).map(|i| {
        let (s, co) = (i as f32 / 26.0 * TAU * 2.0).sin_cos();
        (V(co * r * 0.19, h * (0.822 + 0.028 * i as f32 / 26.0), s * r * 0.19 * flat), 0.006)
    });
    k.rod("rope", &tie.collect::<Vec<_>>(), c);
    k.solid(Solid::Round(V(0.0, h * 0.4, 0.0), r * 0.92, h * 0.4));
}
/// Palette: drei Kufen, Klötze, Decklage
pub fn pallet(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.wood());
    let (t, y) = (k.size.y * 0.075, k.size.y);
    let block = (y - 6.0 * t) * 0.5;
    for x in [-1.0, 0.0, 1.0].map(|s| s * (h.x - 0.07)) {
        k.bar("timber", V(x, t, 0.0), V(0.05, t, h.z), c);
        for z in [-1.0, 0.0, 1.0].map(|s| s * (h.z - 0.075)) {
            k.bar("timber", V(x, 2.0 * t + block, z), V(0.07, block, 0.07), c);
        }
    }
    for z in [-1.0, 0.0, 1.0].map(|s| s * (h.z - 0.07)) {
        k.bar("timber", V(0.0, y - 3.0 * t, z), V(h.x, t, 0.06), c);
    }
    let n = times(k.size.z, 0.16);
    for z in row(n, h.z - 0.05) {
        let (wide, dx, turn) = (k.vary(0.052, 0.12), k.s() * 0.004, k.lean(0.5));
        k.tilt("timber", V(dx, y - t, z), V(h.x, t, wide), turn, c);
    }
    k.solid_box(V(0.0, h.y, 0.0), h);
}
