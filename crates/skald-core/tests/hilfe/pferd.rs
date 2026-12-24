//! Ein Pferd aus wenigen Knochen und ein Mensch, der darauf passt.
use glam::Vec3;
use skald_asset::{Bone, MeshInfo};
use skald_core::assets::Assets;
use std::sync::Arc;

/// Widerrist bei 1,5 m
const HIGH: f32 = 1.5;
const TRUNK: [(&str, &str, [f32; 3]); 9] = [
    ("root", "", [0.0; 3]),
    ("pelvis", "root", [0.0, 0.92, 0.50]),
    ("loin", "pelvis", [0.0, 0.93, 0.20]),
    ("ribs", "loin", [0.0, 0.92, -0.12]),
    ("withers", "ribs", [0.0, 0.90, -0.42]),
    ("neck1", "withers", [0.0, 0.96, -0.62]),
    ("neck2", "neck1", [0.0, 1.06, -0.78]),
    ("head", "neck2", [0.0, 1.14, -0.92]),
    ("jaw", "head", [0.0, 1.08, -0.96]),
];
const LEGS: [(&str, &str, [f32; 3]); 9] = [
    ("scapula", "withers", [0.09, 0.92, -0.36]),
    ("humerus", "scapula", [0.12, 0.66, -0.54]),
    ("radius", "humerus", [0.12, 0.50, -0.40]),
    ("carpus", "radius", [0.12, 0.19, -0.44]),
    ("hoof", "carpus", [0.12, 0.05, -0.47]),
    ("femur", "pelvis", [0.10, 0.80, 0.50]),
    ("tibia", "femur", [0.11, 0.50, 0.40]),
    ("tarsus", "tibia", [0.11, 0.25, 0.66]),
    ("hind", "tarsus", [0.11, 0.05, 0.60]),
];
fn bones() -> Vec<Bone> {
    let mut all: Vec<(String, String, Vec3)> =
        TRUNK.iter().map(|(n, p, at)| (n.to_string(), p.to_string(), Vec3::from(*at))).collect();
    for (s, x) in [("l", -1.0), ("r", 1.0)] {
        for (n, p, at) in LEGS {
            let p = if ["withers", "pelvis"].contains(&p) { p.into() } else { format!("{p}_{s}") };
            all.push((format!("{n}_{s}"), p, Vec3::from(at) * Vec3::new(x, 1.0, 1.0)));
        }
    }
    let find = |n: &str| all.iter().position(|b| b.0 == n);
    all.iter()
        .map(|(n, p, at)| Bone {
            name: n.clone(),
            parent: find(p).map_or(-1, |i| i as i32),
            pos: (*at - find(p).map_or(Vec3::ZERO, |i| all[i].2)) * HIGH,
            rot: Default::default(),
        })
        .collect()
}
/// `characters/pferd.toml` und seine Ruhe in `anims/pferd.toml`
pub const WHO: &str = r#"
model = "pferd"
anims = "pferd"
idle = "ruhe"
radius = 0.36
height = 1.65
weight = 520
accel = 7
[beast]
kind = "horse"
[beast.seat]
bone = "ribs"
at = [0, 0.2, 0]
"#;
pub const REST: &str = "[ruhe]\nloop = true\nkey = [{ t = 0 }, { t = 2 }]\n";
pub fn bring(a: &mut Assets) {
    let mut m = MeshInfo::default();
    m.bones = bones();
    a.models.insert("pferd".into(), Arc::new(m));
}
