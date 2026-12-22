//! Der Klettergarten des Startspiels: Treppe, Brücke und die Steinplatte, die auf und ab schwebt.
use super::{
    mesh::vert,
    solid::{block, cube},
};
use glam::Vec3;
use skald_asset::{RawMesh, make::fbm3};

/// Stufen: Anzahl, Höhe, Tiefe in Metern. Oben schließt die Brücke an.
const STEPS: usize = 13;
const RISE: f32 = 0.18;
const TREAD: f32 = 0.34;
/// Oberkante der Brücke
const DECK: f32 = STEPS as f32 * RISE;
const LONG: f32 = 6.2;

/// Treppe entlang +x, die unterste Stufe beginnt bei 0
pub fn stairs() -> RawMesh {
    let mut m = RawMesh::default();
    for k in 0..STEPS {
        // Jede Stufe reicht bis in die Erde
        let top = (k + 1) as f32 * RISE;
        let half = Vec3::new(TREAD * 0.5 + 0.02, (top + 0.3) * 0.5, 0.9 + 0.03 * (k as f32 * 2.4).sin());
        let at = Vec3::new((k as f32 + 0.5) * TREAD, top - half.y, 0.0);
        block(&mut m, "stone", half, 0.03, 24, 31 + k as u32, 0.7, |p| p + at);
    }
    m
}
/// Balken oder Brett mit leicht gebrochenen Kanten
fn beam(m: &mut RawMesh, at: Vec3, half: Vec3, n: usize, seed: u32) {
    const ROUND: f32 = 0.012;
    cube(m, "plank", n, |c| {
        let p = c * half;
        let q = p.clamp(-(half - ROUND), half - ROUND);
        let d = (p - q).normalize_or(c);
        let a = fbm3(p * Vec3::new(9.0, 9.0, 3.0) + seed as f32 * 1.7, 3, seed);
        vert(at + q + d * (ROUND + 0.006 * a), d, [0.9 + 0.1 * a, 0.0, 0.5 + 0.4 * a, 0.0])
    });
}
/// Brücke entlang +x auf zwei Balken, am Ende trägt sie ein Pfeiler
pub fn bridge() -> RawMesh {
    let (mut m, v) = (RawMesh::default(), Vec3::new);
    for k in 0..25 {
        let x = (k as f32 + 0.5) * LONG / 25.0;
        beam(&mut m, v(x, DECK - 0.03, 0.0), v(0.117, 0.03, 0.92), 10, k);
    }
    for (s, z) in [(40, -0.6), (50, 0.6)] {
        beam(&mut m, v(LONG * 0.5, DECK - 0.17, z), v(LONG * 0.5, 0.11, 0.08), 12, s);
    }
    for (s, z) in [(60, -0.86), (80, 0.86)] {
        for k in 0..5 {
            beam(&mut m, v(0.12 + k as f32 * (LONG - 0.24) / 4.0, DECK + 0.42, z), v(0.045, 0.44, 0.045), 6, s + k);
        }
        beam(&mut m, v(LONG * 0.5, DECK + 0.88, z), v(LONG * 0.5, 0.045, 0.06), 12, s + 9);
    }
    let half = v(0.24, (DECK + 0.1) * 0.5, 0.78);
    let at = v(LONG - 0.4, DECK - 0.28 - half.y, 0.0);
    block(&mut m, "stone", half, 0.05, 40, 77, 0.9, |p| p + at);
    m
}
/// Schwebende Platte, die Oberseite liegt bei 0
pub fn slab() -> RawMesh {
    let mut m = RawMesh::default();
    block(&mut m, "stone", Vec3::new(0.95, 0.13, 0.95), 0.04, 40, 91, 0.5, |p| p - Vec3::Y * 0.13);
    m
}
