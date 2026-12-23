//! Sprechen: die beim Aufbereiten berechneten Lippen eines Klangs abspielen.
use skald_asset::speech::{LIPS, Lips, STRESS};
use std::sync::Arc;

/// Lippen eilen dem Klang voraus: man formt den Laut, bevor man ihn hört. Sekunden
const AHEAD: f32 = 0.045;
/// So lange klingt die Bewegung danach aus
const TAIL: f32 = 0.18;

/// Eine laufende Äußerung
#[derive(Clone)]
pub struct Talk {
    pub name: String,
    lips: Arc<Lips>,
    t: f32,
    speed: f32,
}

/// Was in diesem Bild zu sehen ist
#[derive(Default)]
pub(super) struct Said {
    pub lips: [f32; 8],
    pub stress: f32,
    /// 1, solange sie spricht
    pub on: f32,
}

impl Talk {
    pub fn new(name: &str, lips: Arc<Lips>, speed: f32) -> Self {
        Self { name: name.into(), lips, t: 0.0, speed: speed.max(0.05) }
    }
    pub fn over(&self) -> bool {
        self.t > self.lips.len() + TAIL
    }
    pub(super) fn step(&mut self, dt: f32) -> Said {
        self.t += dt * self.speed;
        let v = self.lips.at(self.t + AHEAD);
        let on = (self.t / 0.12).min((self.lips.len() + TAIL - self.t) / TAIL).clamp(0.0, 1.0);
        let lips: [f32; LIPS] = std::array::from_fn(|k| v[k] * on);
        Said { lips, stress: v[STRESS] * on, on }
    }
}
