//! Netze des Geländes: begehbarer Boden und ferne Berge.
use super::mesh::{grid, vert};
use crate::new::terrain::{height, slope, way};
use glam::Vec3;
use skald_asset::{
    RawMesh,
    make::{fbm, st},
    unpack_normal,
};
use std::f32::consts::TAU;

pub fn terrain() -> RawMesh {
    let mut m = RawMesh::default();
    // Innen alle 20 cm eine Ecke, am Rand alle 1,5 m
    let warp = |t: f32| {
        let s = t * 2.0 - 1.0;
        120.0 * s * (0.28 + 0.72 * s * s)
    };
    grid(&mut m, "ground", 340, 340, false, |v, u| {
        let (x, z) = (warp(u), warp(v));
        let d = way(x, z) + 0.9 * fbm(x * 0.5, z * 0.5, 4, 11);
        let ring = st(2.7, 2.4, x.hypot(z) + 0.8 * fbm(x * 0.7, z * 0.7, 4, 12));
        let bare = 0.8 * st(0.52, 0.56, fbm(x * 0.13 + 31.0, z * 0.13, 5, 13));
        let soil = st(1.25, 0.95, d).max(ring).max(bare);
        vert(Vec3::new(x, height(x, z), z), slope(x, z, 0.12), [1.0, soil, 0.0, 0.0])
    });
    m
}
pub fn mountains() -> RawMesh {
    let mut m = RawMesh::default();
    grid(&mut m, "mountain", 720, 150, true, |a, t| {
        let (r, (s, c)) = (104.0 * (t * 2.2).exp(), (a * TAU).sin_cos());
        let (x, z) = (c * r, s * r);
        let (y, n) = (height(x, z) - 1.6 * st(119.0, 106.0, r), slope(x, z, r * 0.004));
        let green = st(0.74, 0.90, n.y + 0.12 * fbm(x * 0.03, z * 0.03, 4, 21))
            * st(150.0, 70.0, y + 25.0 * fbm(x * 0.01, z * 0.01, 3, 22));
        vert(Vec3::new(x, y, z), n, [1.0, 0.0, 0.5, green])
    });
    // Ansicht von oben: linksherum in x/z läuft hier andersherum
    if m.vertices.iter().map(|v| unpack_normal(v.normal).y).sum::<f32>() > 0.0 {
        let t = [m.indices[0], m.indices[1], m.indices[2]].map(|i| Vec3::from(m.vertices[i as usize].pos));
        if (t[1] - t[0]).cross(t[2] - t[0]).y < 0.0 {
            m.indices.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        }
    }
    m
}
