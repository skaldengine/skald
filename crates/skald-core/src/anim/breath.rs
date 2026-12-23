//! Außer Atem: Wer lange rennt, dessen Brust und Schultern heben sich schneller und tiefer, und wer dann stehen bleibt,
//! beugt sich vor und keucht, bis er wieder zu Atem kommt. Liegt auf jeder Haltung, gerechnet wie aufgenommen. In Ruhe
//! tut es nichts, denn das ruhige Atmen steckt in den Bewegungen selbst.
use super::{
    animator::{Animator, Frame},
    math::{damp, smooth},
};
use crate::scene::quat_deg;
use glam::Quat;

#[derive(Clone, Debug)]
pub struct Breath {
    /// 0 = dieses Wesen atmet nicht, 1 = wie ein Mensch
    pub deep: f32,
    /// Wie sehr außer Atem, 0..1
    pub effort: f32,
    phase: f32,
    /// So viel Raum lässt eine Handlung dem Atem gerade
    room: f32,
}
impl Default for Breath {
    fn default() -> Self {
        Self { deep: 1.0, effort: 0.0, phase: 0.0, room: 1.0 }
    }
}
/// Drehungen gegen den Elternknochen
#[derive(Clone, Copy, Debug)]
pub(super) struct Heave {
    pub spine: Quat,
    pub chest: Quat,
    pub head: Quat,
    /// Linkes und rechtes Schlüsselbein
    pub clav: [Quat; 2],
}
impl Breath {
    /// `pace`: Tempo in m/s bei 1,80 m, bergauf zählt mehr. `busy`: Eine Handlung oder ein Halt führt den Oberkörper
    fn step(&mut self, dt: f32, pace: f32, busy: bool) -> Option<Heave> {
        let want = ((pace - 2.6) / 3.6).clamp(0.0, 1.0);
        // Nach einer Viertelminute Rennen ist man außer Atem, wieder ruhig wird man langsamer
        let rate = if want > self.effort { 1.0 / 12.0 } else { 1.0 / 18.0 };
        self.effort += (want - self.effort) * damp(rate, dt);
        self.phase = (self.phase + (0.25 + 0.55 * self.effort) * dt).fract();
        self.room += (if busy { 0.0 } else { 1.0 } - self.room) * damp(6.0, dt);
        let w = self.deep * self.effort.clamp(0.0, 1.0) * self.room;
        if w < 0.02 {
            return None;
        }
        // Ein geht es schneller als aus
        let p = self.phase;
        let full = if p < 0.4 { smooth(p / 0.4) } else { 1.0 - smooth((p - 0.4) / 0.6) } - 0.5;
        let stoop = w * (1.0 - pace / 2.5).clamp(0.0, 1.0);
        let lift = full * 4.0 * w;
        Some(Heave {
            spine: quat_deg([0.0, full * 1.5 * w - 7.0 * stoop, 0.0]),
            chest: quat_deg([0.0, full * 5.0 * w - 4.0 * stoop, 0.0]),
            // Der Blick bleibt, wo er war
            head: quat_deg([0.0, full * -4.0 * w + 8.0 * stoop, 0.0]),
            clav: [quat_deg([0.0, 0.0, -lift]), quat_deg([0.0, 0.0, lift])],
        })
    }
}
impl Animator {
    pub(super) fn breathe(&mut self, f: &Frame) -> Option<Heave> {
        let pace = f.i.vel.length() / f.u + 2.0 * (f.i.go.up / f.u).max(0.0);
        let busy = !self.layers.is_empty() || self.aim.is_some() || f.i.hold.is_some();
        self.breath.step(f.dt, if f.i.airborne { 0.0 } else { pace }, busy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    fn run(b: &mut Breath, secs: f32, pace: f32, busy: bool) -> Option<Heave> {
        (0..(secs * 60.0) as usize).fold(None, |_, _| b.step(1.0 / 60.0, pace, busy))
    }
    #[test]
    fn running_costs_breath_and_standing_gives_it_back() {
        let mut b = Breath::default();
        assert!(run(&mut b, 30.0, 1.4, false).is_none(), "walking is no effort");
        assert!(run(&mut b, 20.0, 6.0, false).is_some() && b.effort > 0.7, "{}", b.effort);
        // Vorgebeugt stehen: Der Scheitel wandert nach −z
        let h = run(&mut b, 1.0, 0.0, false).unwrap();
        assert!((h.spine * h.chest * Vec3::Y).z < -0.05);
        assert!(run(&mut b, 2.0, 0.0, true).is_none(), "a blow is not out of breath");
        assert!(run(&mut b, 90.0, 0.0, false).is_none(), "{}", b.effort);
    }
    #[test]
    fn who_does_not_breathe_stands_still() {
        let mut b = Breath { deep: 0.0, ..Default::default() };
        assert!(run(&mut b, 20.0, 6.0, false).is_none());
    }
}
