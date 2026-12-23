//! `[[mood]]`: ein Bereich mit eigener Stimmung. Die Stimmung selbst steht in `moods/<name>.toml` und nennt nur die
//! Schlüssel aus `[env]`, die sie ändert.
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct MoodDesc {
    /// Datei in `moods/`
    pub mood: String,
    /// Mitte und Kanten des Quaders, in dem sie ganz gilt
    #[serde(default)]
    pub pos: Vec3,
    pub size: Vec3,
    /// So weit reicht der Übergang nach außen, in Metern
    #[serde(default = "soft")]
    pub soft: f32,
}
fn soft() -> f32 {
    4.0
}
impl MoodDesc {
    /// 1 = darin, 0 = weiter weg als `soft`
    pub fn weight(&self, p: Vec3) -> f32 {
        let d = ((p - self.pos).abs() - self.size * 0.5).max(Vec3::ZERO).length();
        let k = 1.0 - (d / self.soft.max(0.01)).min(1.0);
        k * k * (3.0 - 2.0 * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fades_outside_the_box() {
        let m = MoodDesc { mood: String::new(), pos: Vec3::X * 10.0, size: Vec3::splat(4.0), soft: 2.0 };
        assert_eq!(m.weight(Vec3::X * 11.9), 1.0);
        assert_eq!(m.weight(Vec3::X * 13.0), 0.5);
        assert_eq!(m.weight(Vec3::X * 14.1), 0.0);
    }
}
