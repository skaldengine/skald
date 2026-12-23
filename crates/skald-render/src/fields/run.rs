//! Blöcke von Pflanzen auf der Karte und auf dem Weg dorthin.
use super::{BLOCK, Seed};
use anyhow::Result;
use skald_gpu::{Buffer, Cmd, Gpu};

/// Hier liegt nichts
pub(super) const NOTHING: [f32; 4] = [0.0, 0.0, 0.0, -1e9];

/// Was auf der Karte liegt, Platz für `room` Blöcke
pub(super) struct Card {
    pub seeds: Buffer,
    /// Kugel um jeden Block
    pub balls: Buffer,
    /// Wie weit man etwas daraus sieht, siehe `Soil::far`, und seit wann es ihn gibt
    pub marks: Buffer,
    pub room: u32,
}
impl Card {
    /// Platz für wenigstens so viele. Was `old` hatte, zieht mit um: Sonst wären alle Pflanzen für einen Moment fort
    pub fn new(cmd: &Cmd, gpu: &Gpu, old: Option<Self>, least: u32) -> Result<Self> {
        let room = least.next_power_of_two().max(1024);
        let some = |name: &str, each: usize| gpu.gpu_buffer(name, room as u64 * each as u64);
        let new = Self {
            seeds: some("plants", BLOCK * size_of::<Seed>())?,
            balls: some("plant blocks", size_of::<[f32; 4]>())?,
            marks: some("plant marks", size_of::<[f32; 2]>())?,
            room,
        };
        // Plätze, auf denen noch nichts liegt, sind unsichtbar
        let first = old.as_ref().map_or(0, |o| o.room);
        let empty = vec![NOTHING; (room - first) as usize];
        cmd.upload(&new.balls, first as u64 * size_of::<[f32; 4]>() as u64, &empty);
        if let Some(o) = old {
            cmd.barrier();
            for (a, b) in [(&o.seeds, &new.seeds), (&o.balls, &new.balls), (&o.marks, &new.marks)] {
                cmd.copy_buffer(a, 0, b, 0, a.size);
            }
        }
        Ok(new)
    }
}
/// Aufeinanderfolgende Plätze gehen in einem Stück auf die Karte
#[derive(Default)]
pub(super) struct Run {
    first: u32,
    /// Diese Plätze werden nur geräumt, dafür genügt die Kugel
    empty: bool,
    seeds: Vec<Seed>,
    balls: Vec<[f32; 4]>,
    marks: Vec<[f32; 2]>,
}
impl Run {
    /// Der nächste Block. `what`: seine Pflanzen, Kugel und Marken, `None` = der Platz ist frei
    pub fn push(&mut self, cmd: &Cmd, card: &Card, slot: u32, what: Option<(&[Seed], [f32; 4], [f32; 2])>) {
        if self.first + self.balls.len() as u32 != slot || self.empty != what.is_none() {
            self.write(cmd, card);
            (self.first, self.empty) = (slot, what.is_none());
        }
        let Some((seeds, ball, marks)) = what else { return self.balls.push(NOTHING) };
        self.seeds.extend_from_slice(seeds);
        self.balls.push(ball);
        self.marks.push(marks);
        self.seeds.resize(self.balls.len() * BLOCK, bytemuck::Zeroable::zeroed());
    }
    pub fn write(&mut self, cmd: &Cmd, card: &Card) {
        let at = |each: usize| self.first as u64 * each as u64;
        cmd.upload(&card.seeds, at(BLOCK * size_of::<Seed>()), &self.seeds);
        cmd.upload(&card.balls, at(size_of::<[f32; 4]>()), &self.balls);
        cmd.upload(&card.marks, at(size_of::<[f32; 2]>()), &self.marks);
        self.seeds.clear();
        self.balls.clear();
        self.marks.clear();
    }
}
