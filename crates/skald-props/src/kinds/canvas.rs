//! Tuch über Holz: Zelt, Marktstand, Banner.
use crate::{
    cut::Cut,
    form::arc,
    kit::{Kit, Solid, row, times},
};
use glam::{Affine3A, Vec3};
use skald_asset::make::{fbm, st};
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Dünnes Tuch ohne Kerben und Fasern
fn cloth(k: &Kit, cell: f32) -> Cut {
    Cut { round: 0.002, rough: 0.0, chip: 0.0, bare: 0.0, cell: k.cell.min(cell), ..k.wood().dull() }
}
/// Zelt aus zwei Tuchbahnen über einer Firststange, vorn offen
pub fn tent(k: &mut Kit) {
    let (h, tall, c) = (k.size * 0.5, k.size.y, k.wood());
    let (seed, x) = (k.seed(), h.x - 0.12);
    for s in [-1.0, 1.0] {
        let z = s * (h.z - 0.12);
        for e in [-1.0, 1.0] {
            k.pole("timber", V(e * x * 0.96, 0.0, z), V(-e * 0.09, tall, z), 0.026, c);
        }
    }
    k.pole("timber", V(0.0, tall - 0.12, -h.z), V(0.0, tall - 0.12, h.z), 0.03, c);
    let cloth = cloth(k, 0.06);
    let long = x.hypot(tall - 0.12);
    for s in [-1.0, 1.0] {
        k.body("canvas", V(long * 0.5, 0.003, h.z - 0.05), cloth, Affine3A::IDENTITY, |p| {
            let t = p.x / long + 0.5;
            // Zwischen den Stangen hängt das Tuch durch, am Boden liegt es auf
            let sag = 0.16 * (t * PI).sin().max(0.0) * (1.0 - (p.z / h.z).powi(2) * 0.7);
            let fold = 0.02 * fbm(t * 3.0, p.z * 2.5 + s, 3, seed) + 0.012 * t * (p.z * 9.0).sin();
            let (dx, dy) = ((tall - 0.12) / long, x / long);
            let q = V(s * x * t, (tall - 0.09) * (1.0 - t) + 0.008, p.z);
            q + V(-s * dx, -dy, 0.0) * (sag * 0.6 + fold - p.y)
        });
        // Schnüre und Heringe
        for z in [-h.z + 0.15, 0.0, h.z - 0.15] {
            let (a, b) = (V(s * x * 0.97, 0.10, z), V(s * (h.x + 0.05), 0.03, z));
            k.pole("rope", a, b, 0.005, c.dull());
            k.pole("timber", b + V(s * 0.03, 0.07, 0.0), b - V(s * 0.03, 0.15, 0.0), 0.012, c);
        }
    }
    // Rückwand
    k.body("canvas", V(x * 0.98, (tall - 0.12) * 0.5, 0.003), cloth, Affine3A::IDENTITY, |p| {
        let t = p.y / (tall - 0.12) + 0.5;
        let fold = 0.03 * fbm(p.x * 2.5, t * 2.0, 3, seed + 5);
        V(p.x * (1.0 - t * 0.985), (tall - 0.12) * t, h.z - 0.09 + p.z + fold)
    });
    let ring = arc(V(0.0, tall - 0.10, -h.z + 0.12), 0.055, 0.0, 360.0, 0.008, 20);
    k.rod("rope", &ring, c.dull());
    k.solid(Solid::Mesh);
}
/// Marktstand: Tresen und Tuch in Streifen über vier Stangen, der Käufer steht bei −z
pub fn stall(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.wood());
    let (front, back, table) = (k.size.y * 0.86, k.size.y, (k.size.y * 0.4).min(0.88));
    for s in [-1.0, 1.0] {
        let x = s * (h.x - 0.05);
        for (z, top) in [(-h.z + 0.05, front), (h.z - 0.05, back)] {
            k.pole("timber", V(x, 0.0, z), V(x, top - 0.03, z), 0.035, c);
        }
        k.beam("timber", V(x, front - 0.06, -h.z + 0.02), V(x, back - 0.06, h.z - 0.02), 0.04, 0.05, c);
        k.bar("timber", V(s * (h.x - 0.09), table - 0.05, -h.z * 0.3), V(0.02, 0.03, h.z * 0.62), c);
    }
    let n = times(h.z * 1.3, 0.2);
    for z in row(n, h.z * 0.62) {
        let (turn, half) = (k.lean(0.3), V(h.x - 0.04, 0.015, h.z * 0.62 / n as f32 - 0.002));
        k.tilt("timber", V(0.0, table, z - h.z * 0.3), half, turn, c);
    }
    let boards = times(k.size.x, 0.2);
    for x in row(boards, h.x - 0.06) {
        let (turn, dy) = (k.lean(0.5), 0.02 * k.r());
        let half = V((h.x - 0.06) / boards as f32 - 0.003, table * 0.5 - 0.05, 0.011);
        k.tilt("timber", V(x, table * 0.5 + dy, -h.z * 0.92), half, turn, c);
    }
    // Das Tuch hängt zwischen den Stangen durch und fällt vorn herunter
    let cloth = cloth(k, 0.06);
    let (wide, seed) = (h.x + 0.1, k.seed());
    let stripes = times(wide * 2.0, 0.28);
    for (i, mid) in row(stripes, wide).enumerate() {
        let mat = if i % 2 == 0 { "canvas" } else { "awning" };
        let half = V(wide / stripes as f32, 0.0025, h.z + 0.22);
        k.body(mat, half, cloth, Affine3A::IDENTITY, |p| {
            let (x, z, over) = (mid + p.x, p.z.max(-h.z), (-p.z - h.z).max(0.0));
            let t = ((z + h.z) / (h.z * 2.0)).min(1.05);
            let sag = 0.07 * (t * PI).sin().max(0.0) * (1.0 - (x / wide).powi(2) * 0.6);
            let wave = 0.012 * fbm(x * 3.0, p.z * 3.0, 3, seed) + 0.02 * st(0.0, 0.1, over) * (x * 11.0).sin();
            V(x, front + (back - front) * t - sag - over * 0.92 + p.y + 0.01, z - over * 0.25 + wave)
        });
    }
    k.solid_box(V(0.0, table * 0.5, -h.z * 0.3), V(h.x, table * 0.5, h.z * 0.66));
}
/// Banner an einer Stange, das Tuch weht nach +x
pub fn banner(k: &mut Kit) {
    let (tall, c) = (k.size.y, k.wood());
    let x = -k.size.x * 0.5 + 0.04;
    k.rod("timber", &[(V(x, -0.3, 0.0), 0.034), (V(x, tall - 0.05, 0.0), 0.024)], c);
    let i = k.iron().cell(0.015);
    k.moved(V(x, tall - 0.06, 0.0), |k| {
        k.spin("iron", &[(0.0, 0.0), (0.028, 0.0), (0.034, 0.03), (0.0, 0.06)], i);
    });
    let (long, high) = (k.size.x - 0.08, (tall * 0.34).min(k.size.x * 0.62));
    let cloth = cloth(k, 0.04);
    let turn = k.r() * TAU;
    let at = Affine3A::from_translation(V(x + 0.03, tall - 0.14 - high * 0.5, 0.0));
    k.body("awning", V(long * 0.5, high * 0.5, 0.002), cloth, at, |p| {
        let t = p.x / long + 0.5;
        let wave = 0.08 * long * t * (t * 9.0 + turn + p.y * 1.5).sin();
        // Schwalbenschwanz
        let notch = 1.0 - 0.22 * t.max(0.0).powi(6) * (1.0 - (p.y / high * 2.0).abs());
        V(t * long * notch, p.y - 0.10 * t * t * long, p.z + wave)
    });
    k.solid(Solid::Round(V(x, tall * 0.5, 0.0), 0.04, tall * 0.5));
}
