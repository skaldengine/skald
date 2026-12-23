//! Sechseckiger Kristall mit flachen Flächen.
use super::mesh::vert;
use glam::Vec3;
use skald_asset::{RawMesh, make::rnd};
use std::f32::consts::TAU;

pub fn crystal() -> RawMesh {
    let mut m = RawMesh::default();
    let mat = m.material("crystal");
    let ring = |y: f32, r: f32, k: i32| {
        let (s, c) = ((k % 6) as f32 / 6.0 * TAU + 0.2).sin_cos();
        Vec3::new(c * r * (1.0 + 0.12 * (k % 2) as f32), y + 0.03 * rnd(k % 6, 0, 3), s * r)
    };
    let (lo, hi) = (Vec3::Y * -0.42, Vec3::Y * 0.52);
    for k in 0..6 {
        let (a, b, c, d) =
            (ring(-0.16, 0.13, k), ring(-0.16, 0.13, k + 1), ring(0.20, 0.15, k + 1), ring(0.20, 0.15, k));
        for t in [[lo, a, b], [a, c, b], [a, d, c], [d, hi, c]] {
            // Flache Flächen: jede bekommt eigene Ecken
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize();
            let from = m.vertices.len() as u32;
            m.vertices.extend(t.map(|p| vert(p, n, [1.0, 0.0, 0.30 + 0.6 * rnd(k, (n.y * 9.0) as i32, 5), 0.0])));
            m.indices.extend([from, from + 1, from + 2]);
            m.tri_material.push(mat);
        }
    }
    m
}
