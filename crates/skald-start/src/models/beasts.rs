//! Tiere der Wiese in stehenden Posen, wie `skald sim bake` sie schreibt: Hase und Fuchs, beide sehen nach −z. Einfach
//! gebaut, denn man sieht sie zu Hunderten von oben.
use super::{
    mesh::{close, grid, vert},
    parts::tube,
};
use glam::{Mat3, Vec3};
use skald_asset::RawMesh;
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
/// Posen eines Sprungs oder Doppelschritts
const STEPS: f32 = 6.0;

/// Eiförmiger Körper um `at` mit den Halbmessern `half`
fn egg(m: &mut RawMesh, mat: &str, at: Vec3, half: Vec3, turn: Mat3) {
    let from = grid(m, mat, 18, 10, true, |a, t| {
        let ((s, c), (r, y)) = ((a * TAU).sin_cos(), (t * PI).sin_cos());
        let d = V(c * r, y, s * r);
        vert(at + turn * (d * half), turn * d, [1.0, 0.0, 0.5, 0.0])
    });
    close(m, from);
}
/// Hase, 60 cm lang. `step`: Pose des Sprungs, `None` = sitzt
pub fn hare(step: Option<u32>) -> RawMesh {
    let mut m = RawMesh::default();
    // Vom Abdruck bis zur Landung, dazwischen sitzt er kurz
    let air = step.map_or(0.0, |k| ((k as f32 / STEPS - 0.1) / 0.7).clamp(0.0, 1.0));
    let long = (air * PI).sin();
    let nose = if long > 0.0 { 0.32 * (air * PI).cos() } else { 0.0 };
    let turn = Mat3::from_rotation_x(nose);
    let p = |x: f32, y: f32, z: f32| V(0.0, 0.19 + 0.17 * long, 0.0) + turn * V(x, y, z);
    egg(&mut m, "fur", p(0.0, 0.02, 0.09), V(0.105, 0.125, 0.15), turn);
    egg(&mut m, "fur", p(0.0, 0.0, -0.10 - 0.03 * long), V(0.08, 0.095, 0.15), turn);
    egg(&mut m, "fur", p(0.0, 0.11, -0.27 - 0.04 * long), V(0.05, 0.058, 0.085), turn);
    egg(&mut m, "fur_white", p(0.0, 0.07, 0.235), Vec3::splat(0.035), turn);
    for s in [-1.0, 1.0] {
        egg(&mut m, "eye", p(0.041 * s, 0.125, -0.30 - 0.04 * long), Vec3::splat(0.011), turn);
        // Im Sprung liegen die Ohren an
        let ear = p(0.022 * s, 0.155, -0.25 - 0.04 * long);
        let tip = ear + turn * V(0.02 * s, 0.15 - 0.07 * long, 0.05 + 0.09 * long);
        tube(&mut m, "fur", ear, tip, 0.018, 0.009, 8);
        egg(&mut m, "fur", p(0.085 * s, -0.03, 0.10), V(0.045, 0.09, 0.10), turn);
        let heel = V(0.085 * s, 0.025, 0.13).lerp(p(0.085 * s, -0.10, 0.14), long);
        let toes = V(0.085 * s, 0.020, -0.03).lerp(p(0.085 * s, -0.15, 0.30), long);
        tube(&mut m, "fur", heel, toes, 0.024, 0.018, 8);
        let paw = V(0.045 * s, 0.012, -0.17).lerp(p(0.045 * s, -0.13, -0.33), long);
        tube(&mut m, "fur", p(0.045 * s, -0.05, -0.14), paw, 0.028, 0.016, 8);
    }
    m
}
/// Fuchs, 1,3 m lang mit Schwanz. `step`: Pose im Trab, `None` = steht
pub fn fox(step: Option<u32>) -> RawMesh {
    let mut m = RawMesh::default();
    let at = step.map(|k| k as f32 / STEPS * TAU);
    let up = at.map_or(0.0, |a| 0.012 * (2.0 * a).cos());
    let (p, flat) = (|x: f32, y: f32, z: f32| V(x, y + up, z), Mat3::IDENTITY);
    egg(&mut m, "fox", p(0.0, 0.36, 0.20), V(0.085, 0.100, 0.20), flat);
    egg(&mut m, "fox", p(0.0, 0.36, -0.10), V(0.090, 0.112, 0.22), flat);
    egg(&mut m, "fur_white", p(0.0, 0.41, -0.29), V(0.056, 0.075, 0.062), flat);
    tube(&mut m, "fox", p(0.0, 0.42, -0.23), p(0.0, 0.51, -0.39), 0.072, 0.055, 14);
    egg(&mut m, "fox", p(0.0, 0.525, -0.42), V(0.064, 0.060, 0.085), flat);
    tube(&mut m, "fox", p(0.0, 0.510, -0.47), p(0.0, 0.488, -0.60), 0.038, 0.016, 10);
    egg(&mut m, "eye", p(0.0, 0.492, -0.602), Vec3::splat(0.013), flat);
    // Der Schwanz hängt schräg nach hinten
    let hang = Mat3::from_rotation_x(0.35);
    egg(&mut m, "fox", p(0.0, 0.31, 0.54), V(0.056, 0.056, 0.20), hang);
    egg(&mut m, "fur_white", p(0.0, 0.245, 0.72), V(0.038, 0.038, 0.075), hang);
    for s in [-1.0, 1.0] {
        egg(&mut m, "eye", p(0.040 * s, 0.540, -0.480), Vec3::splat(0.010), flat);
        tube(&mut m, "fox_dark", p(0.038 * s, 0.560, -0.40), p(0.050 * s, 0.655, -0.39), 0.028, 0.007, 8);
        for front in [true, false] {
            // Im Trab gehen die Beine über Kreuz zusammen
            let a = at.map(|a| a + if (s > 0.0) == front { 0.0 } else { PI });
            let (ahead, lift) = a.map_or((0.0, 0.0), |a| (0.13 * a.sin(), 0.06 * a.cos().max(0.0)));
            let (z, bend) = if front { (-0.18, 0.02) } else { (0.25, 0.05) };
            let (hip, foot) = (p(0.055 * s, 0.33, z), V(0.055 * s, 0.022 + lift, z - ahead));
            let knee = hip.lerp(foot, 0.5) + V(0.0, 0.0, bend);
            tube(&mut m, "fox", hip, knee, 0.044, 0.027, 8);
            tube(&mut m, "fox_dark", knee, foot, 0.025, 0.018, 8);
            egg(&mut m, "fox_dark", foot + V(0.0, -0.003, -0.015), V(0.022, 0.018, 0.036), flat);
        }
    }
    m
}
