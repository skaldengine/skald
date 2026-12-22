//! Umhang und Kragen. Knochen namens `cape_<spalte>_<reihe>` bewegt die Engine als Stoff.
use super::{
    super::mesh::{close, grid, vert},
    skeleton::Skeleton,
};
use crate::skin::weights;
use glam::Vec3;
use skald_asset::{RawMesh, Skin, unpack_normal};
use std::f32::consts::TAU;

/// 5 Bahnen zu 6 Knochen
const COLS: usize = 5;
const ROWS: usize = 6;

/// Ort auf dem Umhang: `u` von einer Seite zur anderen, `t` von der Schulter zum Saum
fn place(u: f32, t: f32) -> Vec3 {
    let a = (u - 0.5) * (2.5 + 0.35 * t);
    let (rx, rz) =
        (0.205 + 0.13 * t + 0.02 * (u * 19.0).sin() * t, 0.135 + 0.13 * t + 0.022 * (u * 24.0 + 1.0).sin() * t);
    Vec3::new(a.sin() * rx, 1.485 - 0.035 * (a.sin().abs()).powi(2) - 0.98 * t, 0.02 + a.cos() * rz)
}
pub fn bones(s: &mut Skeleton) {
    for c in 0..COLS {
        for r in 0..ROWS {
            let p = if r == 0 { "chest".into() } else { format!("cape_{c}_{}", r - 1) };
            s.add(format!("cape_{c}_{r}"), &p, place(c as f32 / (COLS - 1) as f32, r as f32 / ROWS as f32));
        }
    }
}
pub fn collar(m: &mut RawMesh, s: &Skeleton) {
    let v = Vec3::new;
    let from = grid(m, "cloak", 48, 14, true, |u, t| {
        let ((s, c), (b, a)) = ((u * TAU).sin_cos(), (t * TAU).sin_cos());
        let r = 0.034 + 0.006 * (u * TAU * 5.0).sin();
        let p = v(
            c * (0.112 + r * a),
            1.490 + 0.012 * (u * TAU * 3.0).cos() + 0.020 * s + r * b * 0.9,
            0.020 + s * (0.090 + r * a),
        );
        vert(p, Vec3::Y, [0.8 + 0.2 * b, 0.0, 0.5, 0.0])
    });
    close(m, from);
    s.hang(m, "chest");
}
/// Das Tuch, jede Ecke hängt an den vier nächsten Knochen
pub fn sheet(m: &mut RawMesh, s: &Skeleton) {
    let first = s.id("cape_0_0") as usize;
    let (nu, nv) = (72, 90);
    let from = grid(m, "cloak", nu, nv, false, |u, t| vert(place(u, t), Vec3::Z, [1.0, 0.0, 0.5 - 0.25 * t, 0.0]));
    // Außen ist hinten: Dreiecke so drehen, dass die Normale vom Rücken weg zeigt
    m.smooth(from);
    if unpack_normal(m.vertices[from + (nv / 2) * (nu + 1) + nu / 2].normal).z < 0.0 {
        m.indices.chunks_exact_mut(3).filter(|t| t[0] as usize >= from).for_each(|t| t.swap(1, 2));
        m.smooth(from);
    }
    for i in 0..(nu + 1) * (nv + 1) {
        let (a, b) = (
            (i % (nu + 1)) as f32 / nu as f32 * (COLS - 1) as f32,
            ((i / (nu + 1)) as f32 / nv as f32 * ROWS as f32 - 0.5).clamp(0.0, (ROWS - 1) as f32),
        );
        let (a0, b0) = ((a as usize).min(COLS - 2), (b as usize).min(ROWS - 2));
        let (fa, fb) = (a - a0 as f32, b - b0 as f32);
        let j = |c: usize, r: usize| (first + c * ROWS + r) as u8;
        m.skin.push(Skin {
            joints: [j(a0, b0), j(a0 + 1, b0), j(a0, b0 + 1), j(a0 + 1, b0 + 1)],
            weights: weights([(1.0 - fa) * (1.0 - fb), fa * (1.0 - fb), (1.0 - fa) * fb, fa * fb]),
        });
    }
}
