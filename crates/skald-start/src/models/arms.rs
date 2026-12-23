//! Waffen für die Puppe. Alle liegen gleich in der Hand: die Faust um den Ursprung, die Spitze nach +x.
use super::parts::{ring, slab, tube};
use glam::Vec3;
use skald_asset::RawMesh;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
/// Schwert, 1,15 m, mit Hohlkehle, Parierstange und Knauf
pub fn sword() -> RawMesh {
    mesh(|m| {
        tube(m, "grip", V(-0.10, 0.0, 0.0), V(0.075, 0.0, 0.0), 0.014, 0.016, 18);
        for x in [-0.07, -0.02, 0.03] {
            ring(m, "iron", V(x, 0.0, 0.0), Vec3::X, 0.0155, 0.0025, 20);
        }
        tube(m, "iron", V(-0.10, 0.0, 0.0), V(-0.145, 0.0, 0.0), 0.020, 0.027, 24);
        slab(m, "iron", V(0.088, 0.0, 0.0), V(0.013, 0.105, 0.015), 0.006);
        slab(m, "steel", V(0.49, 0.0, 0.0), V(0.40, 0.026, 0.0045), 0.004);
        // Die Rinne: ein dunkler Streifen auf beiden Seiten
        slab(m, "iron", V(0.36, 0.0, 0.0), V(0.24, 0.006, 0.0052), 0.002);
        // Die Spitze wird in Stufen schmaler, so bleibt sie flach
        for (k, half) in [0.0225, 0.0175, 0.0115, 0.005].into_iter().enumerate() {
            let x = 0.905 + k as f32 * 0.028;
            slab(m, "steel", V(x, 0.0, 0.0), V(0.017, half, 0.004), 0.0035);
        }
    })
}
/// Stab, 1,75 m, oben ein leuchtender Kristall in einem Ring
pub fn staff() -> RawMesh {
    mesh(|m| {
        tube(m, "grip", V(-0.92, 0.0, 0.0), V(0.70, 0.0, 0.0), 0.016, 0.021, 20);
        tube(m, "iron", V(-0.93, 0.0, 0.0), V(-0.84, 0.0, 0.0), 0.012, 0.020, 20);
        tube(m, "iron", V(0.66, 0.0, 0.0), V(0.72, 0.0, 0.0), 0.024, 0.032, 24);
        ring(m, "iron", V(0.80, 0.0, 0.0), Vec3::Z, 0.085, 0.009, 40);
        tube(m, "lit", V(0.735, 0.0, 0.0), V(0.795, 0.0, 0.0), 0.006, 0.036, 6);
        tube(m, "lit", V(0.795, 0.0, 0.0), V(0.870, 0.0, 0.0), 0.036, 0.006, 6);
    })
}
/// Keule, 0,85 m, mit zwei Reifen
pub fn club() -> RawMesh {
    mesh(|m| {
        tube(m, "grip", V(-0.12, 0.0, 0.0), V(0.30, 0.0, 0.0), 0.018, 0.028, 20);
        tube(m, "grip", V(0.28, 0.0, 0.0), V(0.73, 0.0, 0.0), 0.028, 0.066, 24);
        ring(m, "iron", V(0.46, 0.0, 0.0), Vec3::X, 0.046, 0.008, 32);
        ring(m, "iron", V(0.64, 0.0, 0.0), Vec3::X, 0.061, 0.009, 32);
        for k in 0..5 {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 5.0).sin_cos();
            let at = V(0.55, 0.050 * c, 0.050 * s);
            tube(m, "iron", at, at + V(0.0, 0.034 * c, 0.034 * s), 0.011, 0.003, 10);
        }
    })
}
