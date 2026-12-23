//! Die Hände: Tasten oder Controller, wie lange ein Druck dauert, wie genau der Stick steht.
use glam::Vec2;
use skald_core::{
    input::{Actions, Bits, Device, Input},
    scene::Rng,
};
use std::sync::Arc;

pub struct Hands {
    pub acts: Arc<Actions>,
    /// Tastatur statt Controller
    pub keys: bool,
    down: Vec<(Bits, f32)>,
    stick: Vec2,
    next: f32,
}
impl Hands {
    pub fn new(acts: Arc<Actions>, keys: bool) -> Self {
        Self { acts, keys, down: vec![], stick: Vec2::ZERO, next: 0.0 }
    }
    /// Alles, was dieselbe Taste noch auslöst. So fallen doppelt belegte Tasten auf
    fn bits(&self, action: &str, r: &mut Rng) -> Bits {
        let d = if self.keys { Device::Keys } else { Device::Pad };
        let Some(own) = self.acts.index(action) else { return 0 };
        let on = self.acts.list[own].on(d);
        if on.is_empty() {
            return 1 << own;
        }
        let b = &on[(r.f() * on.len() as f32) as usize % on.len()];
        self.acts.list.iter().enumerate().filter(|(_, a)| a.on(d).contains(b)).fold(0, |s, (k, _)| s | 1 << k)
    }
    /// Kurz antippen. Während die Taste noch unten ist, geschieht nichts
    pub fn tap(&mut self, action: &str, t: f32, r: &mut Rng) {
        let b = self.bits(action, r);
        if self.down.iter().all(|d| d.0 & b == 0) {
            self.down.push((b, t + r.range(0.06, 0.12)));
        }
    }
    /// Gedrückt halten, solange das in jedem Bild gerufen wird
    pub fn hold(&mut self, action: &str, t: f32) {
        // Beim Halten immer dieselbe Taste
        let b = self.bits(action, &mut Rng(1));
        match self.down.iter_mut().find(|d| d.0 == b) {
            Some(d) => d.1 = t + 0.03,
            None => self.down.push((b, t + 0.03)),
        }
    }
    /// Stick stellen. Tasten kennen nur acht Richtungen, und niemand wechselt sie in jedem Bild
    pub fn steer(&mut self, want: Vec2, t: f32) {
        if !self.keys {
            self.stick += (want - self.stick) * 0.35;
        } else if t >= self.next || want == Vec2::ZERO {
            self.next = t + 0.13;
            let step = |v: f32| if v.abs() > 0.38 { v.signum() } else { 0.0 };
            let w = want.normalize_or_zero();
            self.stick = Vec2::new(step(w.x), step(w.y)).normalize_or_zero();
        }
    }
    pub fn input(&mut self, dt: f32, look: Vec2, t: f32) -> Input {
        self.down.retain(|d| d.1 > t);
        let down = self.down.iter().fold(0, |s, d| s | d.0);
        let mv = if self.stick.length() < 0.05 { Vec2::ZERO } else { self.stick };
        Input { dt, mv, look, down, pad: !self.keys, ..Default::default() }
    }
}
