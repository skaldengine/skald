//! `[[decal]]` und `fx:decal`: Aufkleber auf dem, was da ist.
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use skald_render::{Decal, FOREVER};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct DecalDesc {
    /// Material mit `decal = { … }`
    pub material: String,
    pub pos: Vec3,
    /// In diese Richtung wird er geworfen
    pub dir: Vec3,
    /// Drehung um die Wurfrichtung in Grad
    pub spin: f32,
    /// Breite, Höhe und Tiefe des Quaders in Metern
    pub size: Vec3,
    pub cell: u32,
    pub alpha: f32,
    pub tint: [f32; 3],
    /// Stärke von `emissive`
    pub glow: f32,
    /// Sekunden, die er bleibt, 0 = für immer. Dann vergeht er in `fade` Sekunden
    pub life: f32,
    pub fade: f32,
    /// Sekunden, in denen er erscheint
    pub fade_in: f32,
}
impl Default for DecalDesc {
    fn default() -> Self {
        Self {
            material: String::new(),
            pos: Vec3::ZERO,
            dir: Vec3::NEG_Y,
            spin: 0.0,
            size: Vec3::new(1.0, 1.0, 0.5),
            cell: 0,
            alpha: 1.0,
            tint: [1.0; 3],
            glow: 1.0,
            life: 0.0,
            fade: 2.0,
            fade_in: 0.0,
        }
    }
}
impl DecalDesc {
    /// Derselbe Aufkleber in einem gedrehten und vergrößerten Prefab
    pub fn moved(&self, pos: Vec3, turn: Quat, scale: f32) -> Self {
        let dir = turn * self.dir;
        let x = turn * Decal::place(Vec3::ZERO, self.dir, self.spin, Vec3::ONE).x_axis.truncate();
        let m = Decal::place(Vec3::ZERO, dir, 0.0, Vec3::ONE);
        let spin = x.dot(m.y_axis.truncate()).atan2(x.dot(m.x_axis.truncate())).to_degrees();
        Self { pos, dir, spin, size: self.size * scale, ..self.clone() }
    }
    /// Wie der Renderer ihn braucht. `now`: Uhrzeit, zu der er entsteht
    pub fn build(&self, now: f32) -> Decal {
        let seed = (self.pos.dot(Vec3::new(12.99, 78.23, 37.72)) + self.spin).sin() * 43758.547;
        Decal {
            material: self.material.as_str().into(),
            at: Decal::place(self.pos, self.dir, self.spin, self.size),
            cell: self.cell,
            alpha: self.alpha,
            tint: self.tint,
            glow: self.glow,
            // Ein wenig früher: Sonst fehlte er im ersten Bild. Shader des Spiels zählen ab hier sein Alter
            born: if self.fade_in > 0.0 { now } else { now - 0.05 },
            ends: if self.life > 0.0 { now + self.life + self.fade } else { FOREVER },
            fade_in: self.fade_in,
            fade: self.fade,
            seed: seed.rem_euclid(1.0),
            wipe: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decal_turns_with_its_prefab() {
        let d = DecalDesc { spin: 25.0, dir: Vec3::new(0.2, -1.0, 0.1), ..Default::default() };
        let q = Quat::from_euler(glam::EulerRot::YXZ, 0.7, 1.1, -0.3);
        let (a, b) = (d.build(0.0).at, d.moved(Vec3::ZERO, q, 2.0).build(0.0).at);
        for p in [Vec3::X, Vec3::Y, Vec3::Z] {
            assert!((q * a.transform_vector3(p) * 2.0 - b.transform_vector3(p)).length() < 1e-4);
        }
    }
}
