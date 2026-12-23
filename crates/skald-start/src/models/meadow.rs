//! Wiesenstück: Grasbüschel und Blumen.
use super::mesh::vert;
use glam::Vec3;
use skald_asset::{
    RawMesh,
    make::{fbm3, rnd},
};
use std::f32::consts::TAU;

/// So weit wandert eine Halmspitze im Wind (m)
const SWAY: f32 = 0.09;
/// Halm aus drei Stücken, der sich zur Spitze neigt
#[allow(clippy::too_many_arguments)]
fn blade(m: &mut RawMesh, mat: u32, root: Vec3, lean: Vec3, len: f32, w: f32, tone: f32, up: f32) {
    let side = lean.cross(Vec3::Y).normalize_or(Vec3::X) * w * 0.5;
    let from = m.vertices.len() as u32;
    for k in 0..=3 {
        let t = k as f32 / 3.0;
        let p = root + Vec3::Y * len * (t - 0.22 * t * t * lean.length()) + lean * len * t * t;
        let n = (Vec3::Y * up + side.cross(Vec3::Y).normalize_or(Vec3::Z) * 0.35 + lean * 0.3).normalize();
        let c = [0.62 + 0.38 * t, 0.0, tone, SWAY * t * t];
        m.vertices.push(vert(p - side * (1.0 - t), n, c));
        if k < 3 {
            m.vertices.push(vert(p + side * (1.0 - t), n, c));
        }
    }
    m.indices.extend([0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4, 4, 5, 6].map(|i| from + i));
    m.tri_material.extend([mat; 5]);
}
pub fn meadow(seed: u32, flowers: usize) -> RawMesh {
    let mut m = RawMesh::default();
    let (g, r) = (m.material("grass_blade"), |k: i32, l: i32| rnd(k, l, seed));
    for k in 0..330 {
        let (a, d) = (r(k, 0) * TAU, r(k, 1).sqrt());
        let root = Vec3::new(a.cos(), 0.0, a.sin()) * d * 0.95 - Vec3::Y * 0.02;
        // Wächst in Büscheln, am Rand kürzer
        let tuft = 0.55 + 0.9 * fbm3(root * 3.1 + seed as f32, 2, seed).max(-0.3);
        let b = r(k, 2) * TAU;
        blade(
            &mut m,
            g,
            root,
            Vec3::new(b.cos(), 0.0, b.sin()) * (0.2 + 0.6 * r(k, 3)),
            (0.20 + 0.32 * r(k, 4)) * tuft * (1.15 - 0.5 * d * d),
            0.011 + 0.008 * r(k, 5),
            0.35 + 0.65 * r(k, 6),
            1.0,
        );
    }
    for k in 0..flowers as i32 {
        let k = k + 1000;
        let (a, d, h) = (r(k, 0) * TAU, r(k, 1).sqrt() * 0.8, 0.24 + 0.16 * r(k, 2));
        let p = Vec3::new(a.cos() * d, 0.0, a.sin() * d);
        blade(&mut m, g, p, Vec3::new(0.05, 0.0, 0.05), h, 0.005, 0.4, 1.0);
        let (mat, from, top) = (m.material("blossom"), m.vertices.len() as u32, p + Vec3::Y * h);
        m.vertices.push(vert(top - Vec3::Y * 0.004, Vec3::Y, [0.7, 0.0, 0.1, SWAY]));
        for i in 0..10 {
            let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
            let q = if i % 2 == 0 { 0.021 } else { 0.010 };
            m.vertices.push(vert(top + Vec3::new(c * q, 0.004, s * q), Vec3::Y, [1.0, 0.0, 0.6, SWAY]));
            m.indices.extend([from, from + 1 + (i + 1) % 10, from + 1 + i]);
            m.tri_material.push(mat);
        }
    }
    m
}
