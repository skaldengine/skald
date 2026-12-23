//! Findlinge, Menhire, Säulen und was sonst aus Stein ist.
use super::{
    mesh::vert,
    solid::{block, cube, lathe},
};
use glam::{Quat, Vec3};
use skald_asset::{
    RawMesh,
    make::{fbm, fbm3, rnd, st},
};

/// Findling: Kugel, von zufälligen Ebenen beschnitten
pub fn rock(seed: u32, size: Vec3, n: usize) -> RawMesh {
    let r = |k: i32, l: i32| rnd(k, l, seed);
    let planes: Vec<(Vec3, f32)> = (0..15)
        .map(|k| (Vec3::new(r(k, 0) - 0.5, r(k, 1) - 0.5, r(k, 2) - 0.5).normalize_or(Vec3::Y), 0.62 + 0.36 * r(k, 3)))
        .collect();
    let mut m = RawMesh::default();
    cube(&mut m, "rock", n, |c| {
        let d = (c * Vec3::new(1.0 - c.y * c.y * 0.3, 1.0 - c.z * c.z * 0.3, 1.0 - c.x * c.x * 0.3)).normalize();
        let sum: f32 =
            planes.iter().map(|(n, k)| (-(k / d.dot(*n).max(0.05)) * 16.0).exp()).sum::<f32>() + (-16.0f32).exp();
        let (a, b) = (fbm3(d * 2.6 + seed as f32, 3, seed), fbm3(d * 9.0, 4, seed + 5));
        let p = d * (-sum.ln() / 16.0 + 0.07 * a + 0.030 * b) * size;
        let moss = st(0.35, 0.85, d.y + 0.45 * a) * st(-0.25, 0.25, fbm3(p * 1.7 + 5.0, 4, seed + 9));
        vert(p, d, [0.75 + 0.25 * st(-0.5, 0.2, b) - 0.25 * st(0.0, -0.5, d.y), 0.0, 0.5 + 0.35 * a, moss])
    });
    m
}
pub fn menhir(seed: u32, half: Vec3) -> RawMesh {
    let mut m = RawMesh::default();
    let r = |k| rnd(k, 3, seed) - 0.5;
    block(&mut m, "stone", half, 0.14, 56, seed, 1.0, |p| {
        let t = (p.y + half.y) / (2.0 * half.y);
        let w = 1.0 - 0.34 * t * t + 0.10 * (t * 5.0 + r(0) * 6.0).sin() * (1.0 - t);
        let q = Quat::from_rotation_y((t - 0.5) * r(1) * 0.7) * Vec3::new(p.x * w, 0.0, p.z * (1.0 - 0.2 * t));
        // Oben schräg abgebrochen, unten steckt der Stein in der Erde
        Vec3::new(
            q.x + r(2) * 0.3 * t * t,
            p.y + half.y - 0.35 + t * t * (p.x * r(3) * 0.9 + 0.12 * r(4)),
            q.z + r(5) * 0.24 * t,
        )
    });
    m
}
/// Säule mit Kanneluren auf einer Platte. `broken`: in dieser Höhe abgebrochen
pub fn column(seed: u32, broken: Option<f32>) -> RawMesh {
    let mut m = RawMesh::default();
    let top = broken.unwrap_or(3.3);
    block(&mut m, "stone", Vec3::new(0.52, 0.16, 0.52), 0.05, 26, seed, 1.0, |p| p + Vec3::Y * 0.10);
    lathe(&mut m, "stone", 180, 90, seed, |a, t| {
        // Erst außen hinauf, dann oben zur Mitte
        let y = 0.22 + (top - 0.22) * (t / 0.9).min(1.0);
        let foot = 0.10 * st(0.42, 0.36, y) + 0.05 * st(0.52, 0.48, y);
        let flute = 0.030 * ((a * 9.0).sin().abs().powf(0.7) - 1.0) * st(0.50, 0.62, y) * st(3.18, 3.10, y);
        let r = 0.345 - 0.05 * (y / 3.3) + foot + flute;
        let edge = if broken.is_some() { 0.55 * fbm(a.cos() * 1.3 + seed as f32, a.sin() * 1.3, 4, seed) } else { 0.0 };
        let q = ((t - 0.9) / 0.1).max(0.0);
        let rough = if broken.is_some() {
            0.20 * fbm3(Vec3::new(a.cos() * (1.0 - q), a.sin() * (1.0 - q), 0.0) * 2.4, 4, seed + 1) * st(0.0, 0.4, q)
        } else {
            0.0
        };
        (r * (1.0 - q), y + edge * st(top - 1.2, top, y) * (1.0 - q * q) + rough)
    });
    if broken.is_none() {
        block(&mut m, "stone", Vec3::new(0.50, 0.17, 0.50), 0.05, 26, seed + 1, 0.6, |p| {
            let w = 0.82 + 0.18 * st(-0.17, 0.05, p.y);
            Vec3::new(p.x * w, p.y + 3.42, p.z * w)
        });
    }
    m
}
/// Deckstein, der auf zwei Menhiren liegt
pub fn lintel() -> RawMesh {
    let mut m = RawMesh::default();
    block(&mut m, "stone", Vec3::new(2.05, 0.24, 0.42), 0.06, 60, 4, 0.8, |p| p + Vec3::Y * 0.24);
    m
}
/// Sockel für den Kristall
pub fn pedestal() -> RawMesh {
    let (mut m, v) = (RawMesh::default(), Vec3::new);
    block(&mut m, "stone", v(0.85, 0.15, 0.85), 0.05, 34, 21, 1.0, |p| p + Vec3::Y * 0.08);
    block(&mut m, "stone", v(0.40, 0.42, 0.40), 0.05, 34, 22, 0.7, |p| {
        v(p.x * (1.0 - 0.22 * p.y), p.y + 0.60, p.z * (1.0 - 0.22 * p.y))
    });
    m
}
