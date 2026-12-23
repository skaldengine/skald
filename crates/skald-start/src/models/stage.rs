//! Bühne für Spiele im Takt: eine Bahn mit vier Spuren und der Stein, der darauf kommt.
use super::parts::{ring, slab, tube};
use glam::Vec3;
use skald_asset::RawMesh;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Bahn, 4 m breit, Oberkante bei 0. Sie kommt von z = −19, bei 0 ist die Linie, an der es zählt
pub fn track() -> RawMesh {
    let mut m = RawMesh::default();
    slab(&mut m, "stage", V(0.0, -0.14, -8.5), V(2.10, 0.14, 10.5), 0.03);
    for s in [-1.0, 1.0] {
        tube(&mut m, "steel", V(2.12 * s, 0.03, -19.0), V(2.12 * s, 0.03, 2.0), 0.05, 0.05, 20);
        for k in 0..8 {
            // Klammern, die Rohr und Platte halten
            slab(&mut m, "steel", V(2.12 * s, -0.05, 1.4 - 2.7 * k as f32), V(0.075, 0.13, 0.09), 0.02);
        }
    }
    for x in [-1.0, 0.0, 1.0] {
        slab(&mut m, "line", V(x, 0.0, -8.5), V(0.010, 0.004, 10.4), 0.002);
    }
    slab(&mut m, "line", V(0.0, 0.0, 0.0), V(2.04, 0.005, 0.022), 0.002);
    m
}
/// Note: eine flache Scheibe mit leuchtendem Ring
pub fn puck() -> RawMesh {
    let mut m = RawMesh::default();
    tube(&mut m, "iron", V(0.0, 0.0, 0.0), V(0.0, 0.11, 0.0), 0.37, 0.33, 56);
    ring(&mut m, "lit", V(0.0, 0.11, 0.0), Vec3::Y, 0.255, 0.022, 56);
    tube(&mut m, "lit", V(0.0, 0.09, 0.0), V(0.0, 0.125, 0.0), 0.12, 0.10, 36);
    m
}
