//! Wer in einer kleinen Stadt unterwegs ist: Leute in stehenden Posen, wie `skald sim bake` sie schreibt, und
//! Ochsenkarren. Einfach gebaut, denn man sieht sie zu Hunderten von oben.
use super::{
    parts::{ring, slab, tube, turned},
    solid::lathe,
};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
/// Posen eines Doppelschritts
const STEPS: f32 = 6.0;

/// Mensch, 1,7 m, sieht nach −z. `step`: Pose des Gehens, `None` = steht
fn folk(coat: &str, step: Option<u32>) -> RawMesh {
    let mut m = RawMesh::default();
    let at = step.map(|k| k as f32 / STEPS * TAU);
    // Beim Stehen auf beiden Beinen ist er am tiefsten
    let up = at.map_or(0.0, |a| 0.025 * (2.0 * a).cos() - 0.02);
    for s in [-1.0, 1.0] {
        let a = at.map(|a| a + if s > 0.0 { PI } else { 0.0 });
        // Winkel nach vorn: Oberschenkel, und wie weit das Knie gebeugt ist
        let (hip, knee) = a.map_or((0.02, 0.02), |a| (0.46 * a.sin(), 0.12 + 0.55 * (a.cos()).max(0.0)));
        let down = |t: f32| V(0.0, -t.cos(), -t.sin());
        let (a0, a1) = (V(0.095 * s, 0.86 + up, 0.0), V(0.095 * s, 0.86 + up, 0.0) + down(hip) * 0.42);
        let a2 = a1 + down(hip - knee) * 0.40;
        tube(&mut m, "trousers", a0, a1, 0.085, 0.065, 10);
        tube(&mut m, "trousers", a1, a2, 0.062, 0.045, 10);
        turned(
            &mut m,
            "timber",
            a2 + V(0.0, -0.01, -0.05),
            V(0.045, 0.035, 0.12),
            0.02,
            Mat3::from_rotation_x((hip - knee) * 0.7),
        );
        // Arme gehen gegen die Beine
        let arm = a.map_or(0.05, |a| -0.50 * a.sin());
        let (b0, b1) = (V(0.21 * s, 1.38 + up, 0.0), V(0.24 * s, 1.38 + up, 0.0) + down(arm) * 0.28);
        let b2 = b1 + down(arm + 0.35) * 0.26;
        tube(&mut m, coat, b0, b1, 0.058, 0.048, 10);
        tube(&mut m, coat, b1, b2, 0.047, 0.038, 10);
        slab(&mut m, "skin", b2 + V(0.0, -0.03, -0.01), V(0.03, 0.05, 0.035), 0.02);
    }
    // Rock bis übers Gesäß, Gürtel, Schultern
    tube(&mut m, coat, V(0.0, 0.70 + up, 0.0), V(0.0, 1.02 + up, 0.0), 0.215, 0.165, 18);
    tube(&mut m, coat, V(0.0, 1.00 + up, 0.0), V(0.0, 1.40 + up, 0.0), 0.165, 0.205, 18);
    tube(&mut m, coat, V(0.0, 1.38 + up, 0.0), V(0.0, 1.47 + up, 0.0), 0.205, 0.090, 18);
    ring(&mut m, "timber", V(0.0, 1.01 + up, 0.0), Vec3::Y, 0.168, 0.018, 18);
    tube(&mut m, "skin", V(0.0, 1.44 + up, 0.0), V(0.0, 1.54 + up, -0.01), 0.052, 0.050, 12);
    let from = m.vertices.len();
    lathe(&mut m, "skin", 18, 12, 5, |_, t| {
        let (s, c) = (t * PI).sin_cos();
        (0.098 * s, 1.625 + up - 0.120 * c)
    });
    m.vertices[from..].iter_mut().for_each(|v| v.pos[2] -= 0.015);
    // Mütze
    tube(&mut m, coat, V(0.0, 1.645 + up, 0.005), V(0.0, 1.765 + up, 0.03), 0.112, 0.060, 16);
    ring(&mut m, coat, V(0.0, 1.655 + up, 0.0), Vec3::Y, 0.108, 0.022, 16);
    m
}
pub fn blue(step: Option<u32>) -> RawMesh {
    folk("coat_blue", step)
}
pub fn red(step: Option<u32>) -> RawMesh {
    folk("coat_red", step)
}
/// Ochsenkarren, 4,6 m lang, fährt nach −z
pub fn oxcart(full: bool) -> RawMesh {
    let mut m = RawMesh::default();
    slab(&mut m, "timber", V(0.0, 0.82, 0.95), V(0.62, 0.05, 1.15), 0.02);
    for s in [-1.0, 1.0] {
        slab(&mut m, "timber", V(0.62 * s, 1.05, 0.95), V(0.03, 0.22, 1.15), 0.015);
        slab(&mut m, "timber", V(0.45 * s, 0.80, -1.0), V(0.035, 0.04, 0.95), 0.015);
        ring(&mut m, "timber", V(0.78 * s, 0.56, 1.0), Vec3::X, 0.50, 0.055, 32);
        tube(&mut m, "timber", V(0.70 * s, 0.56, 1.0), V(0.88 * s, 0.56, 1.0), 0.11, 0.11, 16);
        for k in 0..6 {
            let (y, z) = (k as f32 * TAU / 6.0).sin_cos();
            let hub = V(0.78 * s, 0.56, 1.0);
            tube(&mut m, "timber", hub, hub + V(0.0, 0.48 * y, 0.48 * z), 0.028, 0.024, 8);
        }
        // Beine des Ochsen
        for (z, lean) in [(-0.95, 0.06), (-2.02, -0.05)] {
            tube(&mut m, "hide", V(0.20 * s, 0.75, z), V(0.21 * s, 0.0, z + lean * s), 0.105, 0.065, 12);
        }
        let horn = V(0.10 * s, 1.50, -2.55);
        tube(&mut m, "skin", horn, horn + V(0.17 * s, 0.10, -0.05), 0.030, 0.010, 8);
    }
    for z in [-0.18, 2.08] {
        slab(&mut m, "timber", V(0.0, 1.05, z), V(0.62, 0.22, 0.03), 0.015);
    }
    tube(&mut m, "hide", V(0.0, 1.02, -0.72), V(0.0, 1.05, -1.50), 0.34, 0.37, 20);
    tube(&mut m, "hide", V(0.0, 1.05, -1.48), V(0.0, 1.10, -2.15), 0.37, 0.30, 20);
    tube(&mut m, "hide", V(0.0, 1.12, -2.05), V(0.0, 1.36, -2.50), 0.24, 0.17, 16);
    tube(&mut m, "hide", V(0.0, 1.42, -2.42), V(0.0, 1.22, -2.86), 0.16, 0.095, 16);
    slab(&mut m, "timber", V(0.0, 1.44, -2.02), V(0.50, 0.05, 0.06), 0.02);
    if full {
        // Säcke
        let low = [(-0.30, 0.25), (0.30, 0.30), (-0.30, 0.95), (0.30, 1.0), (-0.28, 1.65), (0.30, 1.7)];
        for (k, (x, z)) in low.into_iter().chain([(0.0, 0.65), (0.0, 1.35)]).enumerate() {
            let y = if k >= low.len() { 1.36 } else { 1.04 };
            turned(&mut m, "sail", V(x, y, z), V(0.27, 0.18, 0.31), 0.13, Mat3::from_rotation_y(k as f32 * 0.7));
        }
    }
    m
}
