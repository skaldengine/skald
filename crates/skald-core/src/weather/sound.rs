//! Dauerklänge des Wetters. Welche es sind, steht in `[weather.sounds]`, wie laut, bestimmt das Wetter.
use super::{Weather, WeatherDesc};
use crate::world::{AudioCmd, Ring, World};

impl Weather {
    pub(super) fn sounds(&self, w: &mut World, d: &WeatherDesc) {
        if self.tick % 15 != 2 {
            return;
        }
        // Misst die Szene ihren Raum, kommt der Regen drinnen aus den Öffnungen. Sonst klingt er dort nur gedämpft
        let near = if w.acoustics.is_some() { 1.0 } else { 0.35 + 0.65 * self.open };
        let gale = ((self.wind.length() - 1.5) / 14.0).clamp(0.0, 1.0);
        // Über den Wolken bleibt nur der Wind
        let below = d.below(w.cam.pos.y);
        let (rain, hail) = (self.now.rain.min(1.0) * below, self.now.hail.min(1.0) * below);
        // Werte für gerechnete Klänge: Stärke, Klangfarbe, einzelne Tropfen, Boden
        let all = [
            ("weather rain", &d.sounds.rain, rain.sqrt() * near, [rain, 1.0, 1.0 - 0.6 * rain, 0.4]),
            ("weather hail", &d.sounds.hail, hail * near, [hail, 1.6, 0.9, 1.0]),
            ("weather wind", &d.sounds.wind, gale * (0.6 + 0.4 * near), [gale, 1.0, 0.6, 0.3 * gale]),
        ];
        for (key, name, vol, values) in all.into_iter().filter(|a| !a.1.is_empty()) {
            let vol = if vol < 0.01 { 0.0 } else { vol };
            let how = Ring { outside: true, values: Some(values), ..Ring::default() };
            w.audio.push(AudioCmd::Loop { key: key.into(), name: name.clone(), vol, fade: 0.8, how });
        }
    }
}
