use crate::lamp::bits;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FireDesc {
    pub pos: Vec3,
    pub scale: f32,
    pub wide: f32,
    pub tall: f32,
    pub taper: f32,
    pub lean: [f32; 2],
    pub volume: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bright: Option<f32>,
    pub tint: [f32; 3],
    pub power: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[f32; 3]>,
    pub light_at: f32,
    pub range: f32,
    pub fog: f32,
    pub channels: Vec<u8>,
}
impl Default for FireDesc {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            scale: 1.0,
            wide: 1.0,
            tall: 1.0,
            taper: 0.0,
            lean: [0.0; 2],
            volume: String::new(),
            bright: None,
            tint: [1.0; 3],
            power: 14.0,
            color: None,
            light_at: 0.42,
            range: 24.0,
            fog: 1.0,
            channels: vec![],
        }
    }
}
impl FireDesc {
    pub fn heat(&self) -> f32 {
        self.bright.unwrap_or((self.power / 6.0).min(1.0)).max(0.0)
    }
    pub fn mask(&self) -> u8 {
        if self.channels.is_empty() { u8::MAX } else { bits(&self.channels) }
    }
    pub fn light(&self) -> [f32; 3] {
        self.color.unwrap_or(if self.tint == [1.0; 3] { [1.0, 0.42, 0.12] } else { self.tint })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fire_can_burn_bright_and_light_little() {
        let f: FireDesc = toml::from_str("power = 3\n").unwrap();
        assert_eq!((f.heat(), f.light()), (0.5, [1.0, 0.42, 0.12]));
        let f: FireDesc = toml::from_str("power = 0.4\nbright = 1.0\ncolor = [1, 0.3, 0.1]\ntall = 1.5").unwrap();
        assert_eq!((f.heat(), f.light(), f.tall), (1.0, [1.0, 0.3, 0.1], 1.5));
        let ghost: FireDesc = toml::from_str("tint = [0.2, 0.5, 1]").unwrap();
        assert_eq!(ghost.light(), [0.2, 0.5, 1.0]);
        let warm: FireDesc = toml::from_str("channels = [1, 3]").unwrap();
        assert_eq!((warm.mask(), ghost.mask()), (0b101, 255));
    }
}
