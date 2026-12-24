//! `[[volume]]`: Raum, der meldet, wer hinein- und hinausgeht, und in dem andere Schwerkraft oder Wind herrscht.
use super::super::quat_deg;
use anyhow::{Result, ensure};
use glam::{EulerRot, Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct VolumeDesc {
    pub name: String,
    /// "box" (halbe Kanten) oder "sphere" (Radius)
    pub shape: String,
    pub size: Vec<f32>,
    pub pos: Vec3,
    pub rot: [f32; 3],
    /// Nur Dinge mit einem dieser Schlagworte lösen aus, leer = alle Figuren und losen Dinge
    pub only: Vec<String>,
    /// Schwerkraft in m/s² statt der der Szene
    pub gravity: Option<Vec3>,
    /// Wind in m/s in den Achsen der Welt
    pub wind: Vec3,
    /// Zug zur Mitte (positiv) oder von ihr weg, m/s²
    pub pull: f32,
    /// Drehung um die Hochachse des Raums, m/s: ein Wirbel
    pub swirl: f32,
    /// Bremst alles darin, je Sekunde
    pub drag: f32,
    /// Anteil des Randes, auf dem die Wirkung ausläuft, 0 bis 1
    pub fade: f32,
    pub on: bool,
}
impl Default for VolumeDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            shape: "box".into(),
            size: vec![],
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            only: vec![],
            gravity: None,
            wind: Vec3::ZERO,
            pull: 0.0,
            swirl: 0.0,
            drag: 0.0,
            fade: 0.2,
            on: true,
        }
    }
}
impl VolumeDesc {
    pub fn check(&self) -> Result<()> {
        let want = match &self.shape[..] {
            "box" => 3,
            "sphere" => 1,
            s => anyhow::bail!("volume '{}': unknown shape '{s}'. Allowed: box, sphere", self.name),
        };
        ensure!(
            self.size.len() == want && self.size.iter().all(|s| *s > 0.0),
            "volume '{}': a {} needs {want} positive value(s) in size",
            self.name,
            self.shape
        );
        Ok(())
    }
    pub fn quat(&self) -> Quat {
        quat_deg(self.rot)
    }
    /// Zieht mit dem um, was ihn trägt. Unten bleibt dabei unten, wie beim Aufstellen
    pub fn carry(&mut self, from: (Vec3, Quat), to: (Vec3, Quat)) {
        if from.1 == to.1 {
            self.pos += to.0 - from.0;
            return;
        }
        let turn = to.1 * from.1.inverse();
        self.pos = to.0 + turn * (self.pos - from.0);
        let (y, x, z) = (turn * self.quat()).to_euler(EulerRot::YXZ);
        self.rot = [y, x, z].map(f32::to_degrees);
        let level = Quat::from_rotation_y(turn.to_euler(EulerRot::YXZ).0);
        (self.wind, self.gravity) = (level * self.wind, self.gravity.map(|g| level * g));
    }
    /// Wie tief ein Punkt im Raum liegt: 0 = am Rand oder draußen, 1 = in der Mitte
    pub fn depth(&self, p: Vec3) -> f32 {
        let l = self.quat().inverse() * (p - self.pos);
        match self.shape == "sphere" {
            true => (1.0 - l.length() / self.size[0]).max(0.0),
            false => {
                let h = Vec3::new(self.size[0], self.size[1], self.size[2]);
                (1.0 - (l / h).abs().max_element()).max(0.0)
            }
        }
    }
    /// Anteil der Wirkung an einem Punkt
    pub fn share(&self, p: Vec3) -> f32 {
        let d = self.depth(p);
        if d <= 0.0 { 0.0 } else { (d / self.fade.max(1e-3)).min(1.0) }
    }
    /// Wirkt der Raum auf Körper, oder meldet er nur?
    pub fn acts(&self) -> bool {
        self.gravity.is_some()
            || self.wind != Vec3::ZERO
            || [self.pull, self.swirl, self.drag].iter().any(|v| *v != 0.0)
    }
    /// Bewegung der Luft an einer Stelle
    pub fn air(&self, p: Vec3) -> Vec3 {
        if self.wind == Vec3::ZERO && self.swirl == 0.0 {
            return Vec3::ZERO;
        }
        let up = self.quat() * Vec3::Y;
        let r = p - self.pos;
        (self.wind + up.cross(r - up * r.dot(up)).normalize_or_zero() * self.swirl) * self.share(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_room_goes_where_its_carrier_goes() {
        let pull = Some(Vec3::new(1.0, -5.0, 0.0));
        let mut v =
            VolumeDesc { size: vec![3.0, 1.0, 1.0], pos: Vec3::X, wind: Vec3::X, gravity: pull, ..Default::default() };
        let (from, to) = ((Vec3::ZERO, Quat::IDENTITY), (Vec3::Y, Quat::from_rotation_y(90f32.to_radians())));
        v.carry(from, to);
        let near = |a: Vec3, b: Vec3| assert!(a.distance(b) < 1e-4, "{a} is not {b}");
        near(v.pos, Vec3::new(0.0, 1.0, -1.0));
        near(v.wind, Vec3::NEG_Z);
        near(v.gravity.unwrap(), Vec3::new(0.0, -5.0, -1.0));
        assert!(v.depth(v.pos + Vec3::Z * 2.0) > 0.0 && v.depth(v.pos + Vec3::X * 2.0) == 0.0);
        v.carry(to, (Vec3::ZERO, to.1));
        near(v.pos, Vec3::NEG_Z);
    }
}
