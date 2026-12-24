//! Wie die Hände geschlossen sind: aus der Haltung, vom Skript verlangt, um etwas herum oder Finger für Finger aus
//! einer Aufnahme.
use super::{LOOSE, fingers};
use crate::anim::math::damp;
use glam::Quat;
use skald_asset::motion::Hands;

/// Was eine Hand gerade umfasst
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grasp {
    /// So weit geschlossen, 1 = Faust
    Fist(f32),
    /// Etwas Rundes mit diesem Radius, Meter bei Größe 1: Die Finger legen sich darum
    Round(f32),
}
/// Wie weit die Hände geschlossen sind: 0 = gestreckt, 0,35 = locker, 1 = Faust. Links und rechts
#[derive(Clone, Debug)]
pub struct Fists {
    /// Vom Skript verlangt, geht vor
    pub own: [Option<f32>; 2],
    /// Hält das, und wie viele Bilder das noch gilt
    held: [(Option<Grasp>, u8); 2],
    /// Wie sehr die Finger um etwas Rundes liegen, 0..1, und dessen Radius
    pub(in crate::anim) wrap: [(f32, f32); 2],
    /// Aus der Haltung
    pub(in crate::anim) pose: [f32; 2],
    pub(in crate::anim) now: [f32; 2],
    /// Wie sehr das Skript gerade den einen Knochen für alle Finger führt, 0..1
    pub(in crate::anim) led: [f32; 2],
    /// Einzelne Finger der Haltung in den Achsen dieser Figur, und wie sie gezeigt werden
    pub(in crate::anim) taken: Hands,
    shown: Hands,
}
impl Default for Fists {
    fn default() -> Self {
        Self {
            own: [None; 2],
            held: Default::default(),
            wrap: Default::default(),
            pose: [LOOSE; 2],
            now: [LOOSE; 2],
            led: [0.0; 2],
            taken: Hands::default(),
            shown: Hands::default(),
        }
    }
}
impl Fists {
    /// Etwas liegt in der Hand. Gilt für die nächsten Haltungen, danach wieder sagen
    pub fn hold(&mut self, k: usize, what: Grasp) {
        self.held[k] = (Some(what), 3);
    }
    /// Radius dessen, was sie gerade hält, Meter bei Größe 1
    pub(in crate::anim) fn round(&self, k: usize) -> Option<f32> {
        match self.held[k] {
            (Some(Grasp::Round(r)), 1..) => Some(r),
            _ => None,
        }
    }
    /// Krümmung des einen Knochens für alle Finger um etwas mit Radius `r` bei Größe 1, Bogenmaß
    pub(in crate::anim) fn around(r: f32) -> f32 {
        (fingers::shut(r) - LOOSE) * 1.2
    }
    /// Krümmung der Finger einer Haltung in Bogenmaß als Schluss der Hand
    pub(in crate::anim) fn from_bend(rad: f32) -> f32 {
        (LOOSE + rad / 1.2).clamp(0.0, 1.0)
    }
    /// Krümmung der Finger, wie Aufnahmen sie kennen, Bogenmaß
    pub(in crate::anim) fn bent(&self, k: usize) -> f32 {
        (self.pose[k] - LOOSE) * 1.2
    }
    /// Aus der Aufnahme, soweit sie diese Hand kennt, sonst `bent`
    pub(in crate::anim) fn taken(&self, bent: Quat, k: usize, own: impl Fn(&[Quat]) -> Quat) -> Quat {
        match self.shown.known[k] {
            w if w > 0.001 => bent.slerp(own(&self.shown.rot), w),
            _ => bent,
        }
    }
    pub(in crate::anim) fn busy(&self) -> bool {
        self.own.iter().any(Option::is_some) || self.led.iter().any(|l| *l > 0.0)
    }
    /// `u`: Größe der Figur gegen einen Menschen von 1,80 m
    pub(in crate::anim) fn step(&mut self, dt: f32, u: f32) {
        // Ein Wechsel der Aufnahme springt nicht, eine schnelle Hand bleibt schnell
        let near = damp(38.0, dt);
        let on = [0, 1].map(|k| if self.own[k].is_some() { 0.0 } else { self.taken.known[k] });
        let last = self.shown.known;
        self.taken.known = [1.0; 2];
        self.shown.blend(&self.taken, on.map(|w| w * near));
        // Gilt für ein Bild
        self.taken.known = [0.0; 2];
        self.shown.known = [0, 1].map(|k| last[k] + (on[k] - last[k]) * near);
        for k in 0..2 {
            let to = if self.own[k].is_some() { dt } else { -dt };
            self.led[k] = (self.led[k] + to / 0.15).clamp(0.0, 1.0);
            let (held, left) = &mut self.held[k];
            *left = left.saturating_sub(1);
            let held = held.filter(|_| *left > 0 && self.own[k].is_none());
            let (much, round) = match held {
                Some(Grasp::Fist(c)) => (Some(c), None),
                Some(Grasp::Round(r)) => (Some(fingers::shut(r / u.max(1e-3))), Some(r)),
                None => (self.own[k], None),
            };
            let goal = much.unwrap_or(self.pose[k]);
            self.now[k] += (goal - self.now[k]) * damp(14.0, dt);
            let (w, r) = &mut self.wrap[k];
            if let Some(to) = round {
                *r = if *w < 0.01 { to } else { *r + (to - *r) * damp(14.0, dt) };
            }
            let on = if round.is_some() { 1.0 } else { 0.0 };
            *w += (on - *w) * damp(14.0, dt);
        }
    }
}
