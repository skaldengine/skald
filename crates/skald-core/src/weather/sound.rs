//! Dauerklänge des Wetters. Welche es sind, steht in `[weather.sounds]`, wie laut, bestimmt das Wetter.
use super::{Weather, WeatherDesc};
use crate::world::{AudioCmd, World};

impl Weather {
    pub(super) fn sounds(&self, w: &mut World, d: &WeatherDesc) {
        if self.tick % 15 != 2 {
            return;
        }
        // Unter einem Dach klingt es gedämpft
        let near = 0.35 + 0.65 * self.open;
        let gale = ((self.wind.length() - 1.5) / 14.0).clamp(0.0, 1.0);
        let all = [
            ("weather rain", &d.sounds.rain, self.now.rain.min(1.0).sqrt() * near),
            ("weather hail", &d.sounds.hail, self.now.hail.min(1.0) * near),
            ("weather wind", &d.sounds.wind, gale * (0.6 + 0.4 * self.open)),
        ];
        for (key, name, vol) in all.into_iter().filter(|a| !a.1.is_empty()) {
            let vol = if vol < 0.01 { 0.0 } else { vol };
            let (key, name) = (key.to_string(), name.clone());
            w.audio.push(AudioCmd::Loop { key, name, vol, fade: 0.8, pos: None, range: 20.0 });
        }
    }
}
