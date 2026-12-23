//! Boden und Dinge: nass werden und trocknen, Pfützen, Schnee, Schutz unter Dächern.
use super::{Weather, WeatherDesc, astro};
use crate::world::{CHAR, MOST, World};
use glam::Vec3;

/// So weit nach oben sucht der Schutz
const REACH: f32 = 40.0;

/// Weich zu einem Ziel, unabhängig von der Bildrate. `rate`: aufwärts und abwärts, je Sekunde
fn near(v: &mut f32, to: f32, dt: f32, rate: [f32; 2]) {
    let k = if to > *v { rate[0] } else { rate[1] };
    *v += (to - *v) * (1.0 - (-dt * k).exp());
}

impl Weather {
    pub(super) fn settle(&mut self, w: &World, d: &WeatherDesc, dt: f32) {
        let n = &self.now;
        let (dt, sun) = (dt * d.pace, warmth(w) * (1.0 - n.clouds));
        // Trocknet mit Sonne und Wind schneller
        let dry = (0.25 + 0.75 * sun + 0.03 * self.wind.length()) * dt;
        let falls = n.rain + n.hail * 0.4;
        let thaws = n.snow < 0.05 && self.snow_depth > 0.0;
        self.melt = if thaws { d.melt * (0.4 + 0.9 * sun + n.rain) } else { 0.0 };
        self.snow_depth = (self.snow_depth + (n.snow * 0.0022 - self.melt * 0.0016) * dt).clamp(0.0, 0.6);
        let soak = (falls * 0.16 + self.melt.min(1.0) * 0.05) * dt;
        self.wet = (self.wet + soak - if falls < 0.02 { dry / 75.0 } else { 0.0 }).clamp(0.0, 1.0);
        let level = (falls * 1.15).min(1.0);
        if level > self.puddles {
            self.puddles = (self.puddles + falls * 0.022 * dt).min(level);
        } else {
            self.puddles = (self.puddles - dry / 160.0 + self.melt * 0.004 * dt).clamp(0.0, 1.0);
        }
        // Von Kanten tropft es, solange oben noch Wasser steht
        let target = if falls > 0.05 || self.melt > 0.0 { ((self.wet - 0.4) * 1.7).clamp(0.0, 1.0) } else { 0.0 };
        near(&mut self.drip, target, dt, [0.4, 0.045]);
        near(&mut self.veil, falls.min(1.0), dt, [0.8, 0.035]);
    }

    /// Wer steht unter einem Dach? Reihum ein Strahl gegen den Regen je Figur und einer je Kamera
    pub(super) fn shelter(&mut self, w: &mut World, d: &WeatherDesc, dt: f32) {
        let up = -self.rain_dir();
        let free = |w: &World, p: Vec3| w.phys.ray(p, up, REACH, None).is_none();
        for k in 0..w.panes.count().min(MOST) {
            let (cam, cut) = if k == 0 { (w.cam, w.cut) } else { w.panes.more[k - 1] };
            let n = self.of(k).now;
            let above = &mut self.above[k];
            if (self.tick + k as u32) % 6 == 1 {
                let o = free(w, cam.pos) as u8 as f32;
                // Ein Schnitt braucht kein Überblenden
                *above = if cut || self.tick == 1 { o } else { *above + (o - *above) * 0.35 };
            }
            let into = (cam.target - cam.pos).normalize_or_zero().dot(up) * 0.5 + 0.55;
            let drops = ((n.rain + n.hail * 0.4) * into.clamp(0.15, 1.0) + n.snow * 0.12) * *above;
            near(&mut self.lens[k], drops.min(1.0), dt, [0.7, 0.22]);
        }
        self.open = self.above[0];
        let falls = self.now.rain + self.now.hail * 0.4;
        let mut from = 0;
        while let Some(k) = w.entities.next(from, CHAR) {
            from = k + 1;
            let e = &w.entities[k];
            let Some(c) = e.char.as_ref().filter(|_| (self.tick + e.id).is_multiple_of(10)) else { continue };
            let tall = c.desc.height * e.scale.x;
            let rain = if free(w, e.pos + Vec3::Y * (tall + 0.15)) { falls * 0.22 + self.now.snow * 0.02 } else { 0.0 };
            let dry = if rain == 0.0 { (0.2 + 0.03 * self.wind.length()) / 45.0 } else { 0.0 };
            let e = &mut w.entities[k];
            e.wet = (e.wet + (rain - dry) * dt * d.pace * 10.0).clamp(0.0, 1.0);
        }
    }
}
/// 0 Nacht bis 1 hoch stehende Sonne
fn warmth(w: &World) -> f32 {
    let sun = w.scene.sky.as_ref().map(|s| astro::bodies(s).sun.y);
    sun.unwrap_or_else(|| w.scene.env.sun_height.to_radians().sin()).clamp(0.0, 1.0)
}
