//! Dauerklänge des Wetters. Welche es sind, steht in `[weather.sounds]`, wie laut, bestimmt das Wetter.
use super::{Weather, WeatherDesc};
use crate::world::{AudioCmd, MOST, Ring, World};

impl Weather {
    pub(super) fn sounds(&self, w: &mut World, d: &WeatherDesc) {
        if self.tick % 15 != 2 {
            return;
        }
        // Alle hören dasselbe: bei geteiltem Bildschirm das lauteste
        let mut all = self.heard(w, d, 0);
        for k in 1..w.panes.count().min(MOST) {
            for (a, b) in all.iter_mut().zip(self.heard(w, d, k)) {
                if b.0 > a.0 {
                    *a = b;
                }
            }
        }
        let names =
            [("weather rain", &d.sounds.rain), ("weather hail", &d.sounds.hail), ("weather wind", &d.sounds.wind)];
        for ((key, name), (vol, values)) in names.into_iter().zip(all).filter(|a| !a.0.1.is_empty()) {
            let vol = if vol < 0.01 { 0.0 } else { vol };
            let how = Ring { outside: true, values: Some(values), ..Ring::default() };
            w.audio.push(AudioCmd::Loop { key: key.into(), name: name.clone(), vol, fade: 0.8, how });
        }
    }
    /// Regen, Hagel und Wind bei der Kamera `k`: Lautstärke und Werte für gerechnete Klänge, das sind Stärke, Klangfarbe,
    /// einzelne Tropfen und Boden
    fn heard(&self, w: &World, d: &WeatherDesc, k: usize) -> [(f32, [f32; 4]); 3] {
        let here = self.of(k);
        // Misst die Szene ihren Raum, kommt der Regen drinnen aus den Öffnungen. Sonst klingt er dort nur gedämpft
        let near = if w.acoustics.is_some() { 1.0 } else { 0.35 + 0.65 * self.above[k] };
        let gale = ((here.wind.length() - 1.5) / 14.0).clamp(0.0, 1.0);
        // Über den Wolken bleibt nur der Wind
        let below = d.below(w.eye_of(k).pos.y);
        let (rain, hail) = (here.now.rain.min(1.0) * below, here.now.hail.min(1.0) * below);
        [
            (rain.sqrt() * near, [rain, 1.0, 1.0 - 0.6 * rain, 0.4]),
            (hail * near, [hail, 1.6, 0.9, 1.0]),
            (gale * (0.6 + 0.4 * near), [gale, 1.0, 0.6, 0.3 * gale]),
        ]
    }
}
