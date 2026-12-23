//! Die letzten Sekunden des fertigen Tons, damit ein Test ihn ausmessen kann.
use serde::Serialize;
use skald_sound::{
    RATE,
    look::{self, Facts},
};

/// So viele Sekunden bleiben
const KEEP: usize = 20;

#[derive(Default)]
pub struct Tape(Vec<f32>);

#[derive(Serialize)]
pub struct Measured {
    #[serde(flatten)]
    pub facts: Facts,
    /// Nachhallzeit unter 400 Hz, dazwischen, über 3500 Hz
    pub decays: [Option<f32>; 3],
}
impl Tape {
    /// Stereo, links und rechts im Wechsel
    pub fn add(&mut self, x: &[f32]) {
        self.0.extend_from_slice(x);
        let most = KEEP * 2 * RATE as usize;
        if self.0.len() > most * 2 {
            self.0.drain(..self.0.len() - most);
        }
    }
    pub fn last(&self, secs: f32) -> &[f32] {
        let n = ((secs.max(0.0) * RATE as f32) as usize * 2).min(self.0.len());
        &self.0[self.0.len() - n..]
    }
    pub fn measure(&self, secs: f32) -> Measured {
        let x = self.last(secs);
        let m = look::mono(x, 2);
        let decays = [(80.0, 400.0), (400.0, 3500.0), (3500.0, 12000.0)].map(|(a, b)| look::decay_in(&m, a, b));
        Measured { facts: look::facts(x, 2), decays }
    }
}
