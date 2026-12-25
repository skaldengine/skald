//! `[fire]`: Feuer. Lampen stehen in `lamp`, Dunst in `mist`.
use crate::lamp::bits;
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FireDesc {
    pub pos: Vec3,
    pub scale: f32,
    /// Breite und Höhe der Flamme, beides mal `scale`
    pub wide: f32,
    pub tall: f32,
    /// Form: 0 = wie aufgenommen, 1 = läuft oben spitz zu
    pub taper: f32,
    /// So weit bläst Wind sie zur Seite, je Meter Höhe, in x und z der Welt. Sie bleibt so lang, wie sie ist
    pub lean: [f32; 2],
    /// Eigene Aufnahme aus `volumes/<name>.vol`, leer = die der Engine
    pub volume: String,
    /// Helligkeit der Flamme. Ohne Angabe folgt sie aus `power`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bright: Option<f32>,
    /// [1,1,1] = echte Flammenfarbe, sonst Geisterfeuer in dieser Farbe
    pub tint: [f32; 3],
    /// Leuchtkraft, 0 = aus
    pub power: f32,
    /// Farbe des Lichts. Ohne Angabe folgt sie aus `tint`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[f32; 3]>,
    /// So hoch über `pos` sitzt es, mal `scale` und `tall`
    pub light_at: f32,
    /// So weit reicht das Licht, in Metern
    pub range: f32,
    /// Wie sehr es den Nebel erhellt, 1 = wie alles andere
    pub fog: f32,
    /// Welche Lichtkanäle es erhellt, leer = alle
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
    /// So hell ist die Flamme selbst, 0 bis 1 und darüber
    pub fn heat(&self) -> f32 {
        self.bright.unwrap_or((self.power / 6.0).min(1.0)).max(0.0)
    }
    pub fn mask(&self) -> u8 {
        if self.channels.is_empty() { u8::MAX } else { bits(&self.channels) }
    }
    /// Farbe des Lichts, das sie wirft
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
