//! Gelenke der Puppe. Die Knochennamen erwartet die Engine genau so.
use glam::{Quat, Vec3};
use skald_asset::{Bone, RawMesh, Skin};

/// Gelenke der rechten Seite, links ist gespiegelt
pub struct Marks {
    /// Richtung des hängenden Arms, dazu quer nach innen
    pub down: Vec3,
    pub inward: Vec3,
    pub shoulder: Vec3,
    pub elbow: Vec3,
    pub wrist: Vec3,
    pub hip: Vec3,
    pub knee: Vec3,
    pub foot: Vec3,
    pub toe: Vec3,
}
impl Marks {
    pub fn new() -> Self {
        let v = Vec3::new;
        let (down, shoulder) = (v(0.60, -0.80, 0.0), v(0.185, 1.455, 0.02));
        let elbow = shoulder + down * 0.29;
        Self {
            down,
            inward: v(-0.80, -0.60, 0.0),
            shoulder,
            elbow,
            wrist: elbow + down * 0.265,
            hip: v(0.095, 0.93, 0.0),
            knee: v(0.10, 0.50, -0.005),
            foot: v(0.105, 0.085, 0.02),
            toe: v(0.11, 0.03, -0.12),
        }
    }
}
/// Name, Stelle des Elternknochens (−1 = keiner), Ort in der Figur
#[derive(Default)]
pub struct Skeleton(Vec<(String, i32, Vec3)>);
impl Skeleton {
    /// Rumpf, Arme und Beine
    pub fn body(k: &Marks) -> Self {
        let (mut s, v) = (Self::default(), Vec3::new);
        for (n, p, at) in [
            ("hips", "", v(0.0, 0.96, 0.0)),
            ("spine", "hips", v(0.0, 1.08, 0.01)),
            ("chest", "spine", v(0.0, 1.26, 0.02)),
            ("neck", "chest", v(0.0, 1.50, 0.025)),
            ("head", "neck", v(0.0, 1.585, 0.01)),
        ] {
            s.add(n.into(), p, at);
        }
        for (side, x) in [("l", -1.0), ("r", 1.0)] {
            for (n, p, at) in [
                ("clav", "chest", v(0.03, 1.44, 0.01)),
                ("arm", "clav", k.shoulder),
                ("fore", "arm", k.elbow),
                ("hand", "fore", k.wrist),
                ("fingers", "hand", k.wrist + k.down * 0.09 - k.inward * 0.012),
                ("leg", "hips", k.hip),
                ("shin", "leg", k.knee),
                ("foot", "shin", k.foot),
                ("toe", "foot", k.toe),
            ] {
                let p = if p == "chest" || p == "hips" { p.to_string() } else { format!("{p}_{side}") };
                s.add(format!("{n}_{side}"), &p, at * v(x, 1.0, 1.0));
            }
        }
        s
    }
    pub fn add(&mut self, name: String, parent: &str, at: Vec3) {
        let i = self.0.iter().position(|x| x.0 == parent).map_or(-1, |i| i as i32);
        self.0.push((name, i, at));
    }
    pub fn id(&self, name: &str) -> u8 {
        self.0.iter().position(|b| b.0 == name).unwrap() as u8
    }
    /// Alle Ecken, die noch keinen Knochen haben, fest an diesen hängen
    pub fn hang(&self, m: &mut RawMesh, bone: &str) {
        m.skin.resize(m.vertices.len(), Skin { joints: [self.id(bone), 0, 0, 0], weights: [255, 0, 0, 0] });
    }
    pub fn bones(&self) -> Vec<Bone> {
        let b = &self.0;
        b.iter()
            .map(|(n, p, at)| Bone {
                name: n.clone(),
                parent: *p,
                pos: *at - if *p >= 0 { b[*p as usize].2 } else { Vec3::ZERO },
                rot: Quat::IDENTITY,
            })
            .collect()
    }
}
