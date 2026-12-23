//! Lager im Wald: Feuerstelle, Palisade, Tor, Spieße, Steinblock, Stumpf und Axt. Was gebaut wird, füllt ein Feld von
//! 1,2 m und schließt an jeder Seite an das nächste an.
use super::{
    parts::{ring, slab, tube},
    solid::block,
    town::site,
};
use glam::{Mat3, Vec3};
use skald_asset::{RawMesh, make::rnd};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Pfahl, `tall` bis zum Beginn der Spitze
fn stake(m: &mut RawMesh, at: Vec3, tall: f32, r: f32) {
    let top = at + Vec3::Y * tall;
    tube(m, "log", at - Vec3::Y * 0.2, top, r * 1.04, r, 16);
    tube(m, "log", top - Vec3::Y * 0.01, top + Vec3::Y * r * 1.9, r * 0.98, 0.02, 16);
}
/// Neun Pfähle, von Balken in beide Richtungen gehalten
pub fn palisade() -> RawMesh {
    site(|s| {
        for k in 0..9 {
            let (x, z) = ((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0);
            let (a, b) = (rnd(k, 1, 31) - 0.5, rnd(k, 2, 31) - 0.5);
            stake(s.m, V(x * 0.40 + 0.03 * a, 0.0, z * 0.40 + 0.03 * b), 1.55 + 0.34 * rnd(k, 3, 31), 0.185);
        }
        for (e, y) in [(-1.0, 0.55), (1.0, 1.18)] {
            s.put("timber", V(0.0, y, 0.585 * e), V(0.60, 0.075, 0.035));
            s.put("timber", V(0.585 * e, y + 0.16, 0.0), V(0.035, 0.075, 0.60));
        }
    })
}
/// Tor, versinkt im Boden, sobald einer von uns davorsteht
pub fn wicket() -> RawMesh {
    site(|s| {
        for k in 0..5 {
            let x = -0.48 + 0.24 * k as f32;
            s.put("timber", V(x, 0.86, 0.0), V(0.112, 0.86 + 0.05 * rnd(k, 1, 33), 0.05));
        }
        for z in [-0.085, 0.085] {
            for y in [0.38, 1.36] {
                s.put("log", V(0.0, y, z), V(0.58, 0.075, 0.035));
            }
            s.tilt("log", V(0.0, 0.87, z), V(0.60, 0.07, 0.03), Mat3::from_rotation_z(0.70));
            for (x, y) in [(-0.48, 0.38), (0.48, 0.38), (-0.48, 1.36), (0.48, 1.36)] {
                s.put("iron", V(x, y, z * 1.42), V(0.03, 0.03, 0.015));
            }
        }
        for x in [-0.56, 0.56] {
            stake(s.m, V(x, 0.0, 0.0), 1.70, 0.075);
        }
    })
}
/// Spieße, die in alle Richtungen aus dem Boden ragen
pub fn stakes() -> RawMesh {
    site(|s| {
        for k in 0..9 {
            let (a, lean) = (k as f32 * 2.399 + rnd(k, 1, 35), 0.25 + 0.35 * rnd(k, 2, 35));
            let foot = V(a.cos(), 0.0, a.sin()) * 0.40 * (k as f32 / 8.0).sqrt();
            let tip = foot + V(a.cos() * lean, 0.55 + 0.30 * rnd(k, 3, 35), a.sin() * lean);
            let mid = foot.lerp(tip, 0.72);
            tube(s.m, "log", foot - (tip - foot) * 0.15, mid, 0.048, 0.040, 12);
            tube(s.m, "log", mid, tip, 0.040, 0.012, 12);
        }
    })
}
/// Zwei Lagen grob behauener Steine
pub fn bulwark() -> RawMesh {
    site(|s| {
        for (k, (x, y, z, half)) in [
            (-0.30, 0.36, 0.0, V(0.31, 0.40, 0.60)),
            (0.30, 0.33, -0.28, V(0.31, 0.37, 0.33)),
            (0.30, 0.38, 0.30, V(0.31, 0.42, 0.31)),
            (0.0, 1.05, -0.31, V(0.60, 0.36, 0.30)),
            (-0.28, 1.02, 0.30, V(0.33, 0.33, 0.31)),
            (0.32, 1.08, 0.30, V(0.29, 0.34, 0.31)),
        ]
        .into_iter()
        .enumerate()
        {
            let at = V(x, y, z);
            block(s.m, "stone", half, 0.09, 18, 40 + k as u32, 0.5, |p| p + at);
        }
    })
}
/// Feuerstelle: Steine im Kreis, darin Scheite, oben aneinandergelehnt
pub fn hearth() -> RawMesh {
    site(|s| {
        tube(s.m, "ash", V(0.0, -0.05, 0.0), V(0.0, 0.05, 0.0), 0.62, 0.56, 28);
        for k in 0..10 {
            let (sin, cos) = (k as f32 * TAU / 10.0).sin_cos();
            let at = V(cos * 0.74, 0.12, sin * 0.74);
            let half = V(0.20, 0.17 + 0.05 * rnd(k, 1, 37), 0.19);
            block(s.m, "stone", half, 0.09, 12, 60 + k as u32, 0.2, |p| p + at);
        }
        for k in 0..6 {
            let (sin, cos) = (k as f32 * TAU / 6.0 + 0.3 * rnd(k, 2, 37)).sin_cos();
            s.pole("ash", V(cos * 0.44, 0.04, sin * 0.44), V(-cos * 0.05, 0.55 + 0.02 * k as f32, -sin * 0.05), 0.055);
        }
    })
}
/// Was von einem gefällten Baum bleibt
pub fn stump() -> RawMesh {
    site(|s| {
        tube(s.m, "bark", V(0.0, -0.15, 0.0), V(0.0, 0.34, 0.0), 0.24, 0.19, 24);
        tube(s.m, "log", V(0.0, 0.30, 0.0), V(0.0, 0.36, 0.0), 0.175, 0.17, 24);
        for k in 0..5 {
            let (sin, cos) = (k as f32 * TAU / 5.0 + rnd(k, 1, 39)).sin_cos();
            tube(s.m, "bark", V(cos * 0.14, 0.14, sin * 0.14), V(cos * 0.44, -0.06, sin * 0.44), 0.075, 0.03, 12);
        }
    })
}
/// Axt, 0,8 m, auf der anderen Seite eine Hacke. Die Faust liegt um den Ursprung, der Kopf bei +x
pub fn axe() -> RawMesh {
    let mut m = RawMesh::default();
    tube(&mut m, "grip", V(-0.13, 0.0, 0.0), V(0.64, 0.0, 0.0), 0.019, 0.016, 18);
    ring(&mut m, "iron", V(-0.10, 0.0, 0.0), Vec3::X, 0.019, 0.004, 24);
    slab(&mut m, "iron", V(0.58, 0.0, 0.0), V(0.045, 0.040, 0.024), 0.008);
    // Das Blatt wird nach außen breiter und dünner, die Schneide ist blank
    for (k, (wide, thick)) in [(0.042, 0.017), (0.056, 0.012), (0.072, 0.008)].into_iter().enumerate() {
        slab(&mut m, "iron", V(0.58, 0.055 + 0.036 * k as f32, 0.0), V(wide, 0.020, thick), 0.004);
    }
    slab(&mut m, "steel", V(0.58, 0.158, 0.0), V(0.084, 0.014, 0.0045), 0.004);
    tube(&mut m, "iron", V(0.58, -0.03, 0.0), V(0.565, -0.19, 0.0), 0.022, 0.005, 14);
    m
}
