//! Detailstufen wechseln weich. Gewählt werden sie von zwei Orten aus: dort, wo die Kamera zu Beginn eines kurzen
//! Zeitraums war, und dort, wo sie an seinem Ende sein wird. Cluster, die nur von einem der beiden aus gelten, lösen
//! sich in Punkte auf und gehen nach und nach auf die anderen über, siehe shaders/levels.slang. Steht die Kamera,
//! sind beide Orte gleich und nichts wird doppelt gezeichnet.
use super::{eye::Eye, sieve::Counts};
use crate::gpu_types::FrameGpu;
use glam::Vec3;

/// Von hier aus gilt eine Stufe: Ort und Maßstab, siehe [`Eye::lod_px`]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Spot {
    pos: Vec3,
    px: f32,
}
/// Was dieses Bild für den laufenden Übergang bedeutet
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Turn {
    /// Alles gilt sofort: nach einem Schnitt oder ohne weiche Wechsel
    #[default]
    Now,
    /// Ein neuer Übergang beginnt
    Start,
    /// Er läuft weiter
    On,
}
#[derive(Default)]
pub struct Levels {
    /// Anfang und Ende des laufenden Übergangs
    now: [Spot; 2],
    /// So viel davon ist um, 0 bis 1
    mix: f32,
    pub turn: Turn,
    /// Länge des laufenden Übergangs in Sekunden
    long: f32,
    last: Vec3,
    /// Gruppen, die kleiner sind als so viele Bildpunkte, wechseln auf einmal
    least: f32,
}
/// Weiter kommt keine Kamera in einem Bild, ohne dass es ein Sprung ist
const JUMP: f32 = 3.0;
/// Grenzen von [`Levels::least`]
const LEAST: [f32; 2] = [8.0, 512.0];

impl Levels {
    /// `fade`: Dauer eines Übergangs in Sekunden, `cut`: Bild ohne Vorgeschichte, `c`: was zuletzt gezeichnet wurde
    pub fn step(&mut self, eye: &Eye, dt: f32, fade: f32, cut: bool, c: &Counts) {
        self.advance(Spot { pos: eye.pos, px: eye.lod_px }, dt, fade, cut);
        // Doppelt gezeichnet wird höchstens etwa jeder dreißigste Cluster. Die Grenze gilt für einen ganzen Übergang
        if self.turn == Turn::Start {
            let share = c.leaving as f32 / c.clusters.max(1) as f32;
            // Weit darüber gleich in großen Schritten: Sonst zahlen die ersten Bilder eines schnellen Laufs
            let k = if share > 0.03 {
                (share / 0.03).sqrt().clamp(1.5, 4.0)
            } else if share < 0.015 {
                0.9
            } else {
                1.0
            };
            self.least = (self.least * k).clamp(LEAST[0], LEAST[1]);
        }
    }
    fn advance(&mut self, here: Spot, dt: f32, fade: f32, cut: bool) {
        // In der Pause steht die Uhr, aber die Kamera darf fliegen
        let dt = if dt < 1e-3 { 1.0 / 60.0 } else { dt };
        let way = here.pos - std::mem::replace(&mut self.last, here.pos);
        let zoom = here.px / self.now[1].px.max(1e-6);
        if cut || fade <= 0.0 || way.length() > JUMP || !(0.5..2.0).contains(&zoom) {
            (self.now, self.mix, self.long, self.turn) = ([here; 2], 1.0, 0.0, Turn::Now);
            return;
        }
        self.mix = if self.long > 0.0 { self.mix + dt / self.long } else { 1.0 };
        self.turn = Turn::On;
        if self.mix >= 1.0 {
            // Das neue Ende liegt dort, wo die Kamera ankommt, wenn sie so weiterfährt
            let ahead = Spot { pos: here.pos + way / dt * fade, ..here };
            (self.now, self.mix, self.long, self.turn) = ([self.now[1], ahead], 0.0, fade, Turn::Start);
        }
    }
    /// Die Welt ist umgezogen, siehe `Renderer::shift`
    pub fn shift(&mut self, by: Vec3) {
        self.now.iter_mut().for_each(|s| s.pos += by);
        self.last += by;
    }
    pub fn fill(&self, d: &mut FrameGpu) {
        let [a, b] = self.now;
        (d.level_a, d.level_b, d.level_px) = (a.pos.into(), b.pos.into(), [a.px, b.px]);
        (d.level_mix, d.level_min) = (self.mix, self.least.max(LEAST[0]));
        // Wie lange der Anfang her ist und wie lange es bis zum Ende dauert: für Dinge, die sich selbst bewegen
        d.level_time = [self.mix * self.long, (1.0 - self.mix) * self.long];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(z: f32) -> Spot {
        Spot { pos: Vec3::new(0.0, 0.0, z), px: 500.0 }
    }
    #[test]
    fn a_change_takes_its_time_and_ends_where_the_camera_is() {
        let mut l = Levels::default();
        let dt = 1.0 / 60.0;
        l.advance(at(0.0), dt, 0.25, true);
        assert_eq!((l.now[0], l.mix, l.turn), (l.now[1], 1.0, Turn::Now));
        for k in 1..=120 {
            let before = (l.now, l.mix);
            l.advance(at(k as f32 * 0.05), dt, 0.25, false);
            if l.turn == Turn::Start {
                // Ohne Sprung: Der Anfang des neuen Übergangs ist das Ende des alten
                assert_eq!(l.now[0], before.0[1]);
            } else {
                assert!(l.mix > before.1 && l.now == before.0);
            }
        }
        // Gleichmäßige Fahrt: Zwischen beiden Orten liegt die Kamera
        let z = l.now[0].pos.z + (l.now[1].pos.z - l.now[0].pos.z) * l.mix;
        assert!((z - 6.0).abs() < 0.1, "{z}");
    }
    #[test]
    fn a_jump_is_no_change() {
        let mut l = Levels::default();
        l.advance(at(0.0), 0.016, 0.25, true);
        l.advance(at(0.1), 0.016, 0.25, false);
        l.advance(at(50.0), 0.016, 0.25, false);
        assert_eq!((l.now[0].pos.z, l.now[1].pos.z, l.turn), (50.0, 50.0, Turn::Now));
    }
    #[test]
    fn a_standing_camera_draws_nothing_twice() {
        let mut l = Levels::default();
        (0..60).for_each(|k| l.advance(at(1.0), 0.016, 0.25, k == 0));
        assert_eq!(l.now[0], l.now[1]);
    }
}
