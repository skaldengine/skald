//! Blöcke von Pflanzen auf dem Weg zur Karte.
use super::{BLOCK, Seed};
use skald_gpu::{Buffer, Cmd};

/// Aufeinanderfolgende Plätze gehen in einem Stück auf die Karte
#[derive(Default)]
pub(super) struct Run {
    pub first: u32,
    pub seeds: Vec<Seed>,
    pub balls: Vec<[f32; 4]>,
    pub fars: Vec<f32>,
}
impl Run {
    pub fn write(&mut self, cmd: &Cmd, seeds: &Buffer, balls: &Buffer, fars: &Buffer) {
        cmd.upload(seeds, self.first as u64 * (BLOCK * size_of::<Seed>()) as u64, &self.seeds);
        cmd.upload(balls, self.first as u64 * size_of::<[f32; 4]>() as u64, &self.balls);
        cmd.upload(fars, self.first as u64 * size_of::<f32>() as u64, &self.fars);
        self.seeds.clear();
        self.balls.clear();
        self.fars.clear();
    }
}
