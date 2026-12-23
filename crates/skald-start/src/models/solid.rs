//! Steinerne Grundkörper: Würfelhülle, behauener Block, Drehkörper.
use super::mesh::{close, grid, vert};
use glam::Vec3;
use skald_asset::{
    RawMesh, Vertex,
    make::{fbm3, st},
};
use std::f32::consts::TAU;

/// Würfelhülle aus sechs Gittern, `f` macht aus einem Punkt auf [−1, 1]³ die Ecke
pub fn cube(m: &mut RawMesh, mat: &str, n: usize, f: impl Fn(Vec3) -> Vertex + Sync) {
    let from = m.vertices.len();
    for k in 0..6 {
        let (a, s) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
        // Mehr Ecken an den Kanten, dort liegt die Rundung
        let q = |t: f32| (t * 2.0 - 1.0) * (1.45 - 0.45 * (t * 2.0 - 1.0).powi(2));
        grid(m, mat, n, n, false, |u, v| {
            let mut p = Vec3::ZERO;
            (p[a], p[(a + 1) % 3], p[(a + 2) % 3]) = (s, q(u) * s, q(v));
            f(p)
        });
    }
    close(m, from);
}
/// Behauener Block mit runden, ausgebrochenen Kanten. `bend` verformt die Form am Ende.
#[allow(clippy::too_many_arguments)]
pub fn block(
    m: &mut RawMesh,
    mat: &str,
    half: Vec3,
    round: f32,
    n: usize,
    seed: u32,
    moss: f32,
    bend: impl Fn(Vec3) -> Vec3 + Sync,
) {
    cube(m, mat, n, |c| {
        let p = c * half;
        let q = p.clamp(-(half - round), half - round);
        let d = (p - q).normalize_or(c);
        let edge = 1.0 - (d.abs().max_element() - 0.58).max(0.0) / 0.42;
        let (a, b) = (fbm3(p * 2.2 + seed as f32 * 3.7, 3, seed), fbm3(p * 8.0, 4, seed + 3));
        let chip = edge * st(0.0, 0.55, fbm3(p * 4.5 + 9.0, 3, seed + 7));
        let v = q + d * (round + 0.035 * a + 0.014 * b - 0.075 * chip);
        let low = st(0.35, 0.0, (v.y + half.y) / (2.0 * half.y));
        let green = moss * st(0.25, 0.75, d.y.max(0.0) * 0.8 + low * 0.55 + 0.5 * fbm3(v * 2.4, 4, seed + 11));
        vert(bend(v), d, [0.8 + 0.2 * st(-0.4, 0.1, b) - 0.3 * low, 0.0, 0.5 + 0.3 * a + 0.35 * chip, green])
    });
}
/// Drehkörper um y. `f`: Winkel und Höhe 0..1 → Radius und Höhe in Metern
pub fn lathe(m: &mut RawMesh, mat: &str, nu: usize, nv: usize, seed: u32, f: impl Fn(f32, f32) -> (f32, f32) + Sync) {
    let from = grid(m, mat, nu, nv, true, |a, t| {
        let (r, y) = f(a * TAU, t);
        let (s, c) = (a * TAU).sin_cos();
        let p = Vec3::new(c * r, y, s * r);
        let b = fbm3(p * 7.0, 4, seed);
        let k = if r > 0.0 { 1.0 + 0.02 * b / r.max(0.1) } else { 1.0 };
        let moss = 0.9 * st(0.3, 0.8, st(0.7, 0.0, y) * 0.7 + 0.55 * fbm3(p * 2.1, 4, seed + 3));
        vert(
            Vec3::new(p.x * k, y + if r > 0.0 { 0.012 * b } else { 0.0 }, p.z * k),
            Vec3::Y,
            [0.85 + 0.15 * st(-0.4, 0.2, b), 0.0, 0.5 + 0.3 * b, moss],
        )
    });
    close(m, from);
}
