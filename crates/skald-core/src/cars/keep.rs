//! Den Stand aller Autos festhalten und zurückholen, wie `world/keep.rs` den der Welt. Klang und Reifenspuren gehören
//! nicht dazu: Sie waren schon zu hören und zu sehen.
use super::{Garage, Vehicle};
use crate::world::AudioCmd;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Kept {
    cars: BTreeMap<u32, Vehicle>,
    known: BTreeMap<u32, u8>,
    help: f32,
    seed: u64,
}
impl Garage {
    pub fn keep(&self) -> Kept {
        Kept { cars: self.cars.clone(), known: self.known.clone(), help: self.help, seed: self.seed }
    }
    pub fn go_back(&mut self, k: &Kept, out: &mut Vec<AudioCmd>) {
        let mut now = std::mem::replace(&mut self.cars, k.cars.clone());
        for (id, v) in &mut self.cars {
            v.noise = now.remove(id).map(|v| v.noise).unwrap_or_default();
        }
        // Die gab es damals noch nicht
        now.iter().for_each(|(id, v)| v.noise.silence(*id, out));
        (self.known, self.help, self.seed) = (k.known.clone(), k.help, k.seed);
    }
}
